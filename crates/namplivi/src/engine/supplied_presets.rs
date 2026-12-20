//! Each supplied preset through the engine, on recorded playing: it is heard, as loud as the others,
//! and the output's ceiling never cuts it.

use namplivi_core::chain::{Chain, Node, Processor};
use namplivi_core::kept_files::KeptFiles;
use namplivi_core::loudness::{FILE_NAME, Measurements};
use namplivi_core::presets::{self, Entry};
use namplivi_core::text::with_locale;

use super::contract_suite::{BLOCK, RATE, db, rms};
use super::{Contract, Engine, Loudness};

/// The highest peak that shows no sample was cut: the engine's ceiling is at -0.5 dBFS.
const UNCUT: f64 = -0.55;

/// The first channel of a 24-bit mono WAV file of the repository, `None` without the file: the
/// recordings of basses are not published. One at another rate plays a little higher, which its
/// level does not depend on.
fn recording(path: &str) -> Option<Vec<f32>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    let bytes = std::fs::read(path).ok()?;
    let data = bytes.windows(4).position(|w| w == b"data").unwrap() + 4;
    let size = u32::from_le_bytes(bytes[data..data + 4].try_into().unwrap()) as usize;
    let samples = bytes[data + 4..][..size].as_chunks::<3>().0;
    Some(
        samples
            .iter()
            .map(|b| i32::from_le_bytes([0, b[0], b[1], b[2]]) as f32 / 2f32.powi(31))
            .collect(),
    )
}

fn guitar() -> Vec<f32> {
    recording("engine/reference/guitar-di.wav").expect("the engine's reference recording")
}

/// The engine on its offline bench, and the presets it is given.
struct Bench {
    engine: std::sync::Arc<Engine>,
    kept: KeptFiles,
    folder: std::path::PathBuf,
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// What came out of a chain: its mean level and its peak, in dBFS.
#[derive(Clone, Copy, Debug)]
struct Heard {
    level: f64,
    peak: f64,
}

impl Bench {
    fn open(name: &str) -> Option<Bench> {
        let dll = crate::engine_dll::engine_or_skip()?;
        let folder =
            std::env::temp_dir().join(format!("namplivi-supplied-{name}-{}", std::process::id()));
        let (known, _) = Measurements::open(Some(folder.join(FILE_NAME)));
        let engine = Engine::load_measuring(&dll, Loudness::new(Ok(dll.clone()), known)).unwrap();
        engine.offline(RATE, BLOCK).unwrap();
        Some(Bench {
            engine,
            kept: KeptFiles::new(folder.join("kept")),
            folder,
        })
    }

    /// `input` through `blocks`, its first half second set aside: the chain before fades there.
    fn play(&self, blocks: Vec<Node>, input: &[f32]) -> Heard {
        self.engine.publish(&Chain::new(blocks).unwrap()).unwrap();
        self.engine.let_in().unwrap();
        let mut heard = Vec::new();
        for (at, input) in input.chunks(8192).enumerate() {
            let (left, right) = self.engine.process_stereo(input).unwrap();
            if at >= 3 {
                heard.extend(left);
                heard.extend(right);
            }
        }
        let peak = heard.iter().fold(0f32, |peak, s| peak.max(s.abs()));
        Heard {
            level: db(rms(&heard)),
            peak: db(f64::from(peak)),
        }
    }

    fn block(&self, entry: &Entry) -> Node {
        let preset = with_locale("en", || entry.read(&self.kept)).unwrap();
        presets::check(preset).new_block(&entry.name).unwrap()
    }
}

/// The supplied presets `of` accepts: the presets' folder named is missing.
fn supplied(of: impl Fn(&Entry) -> bool) -> Vec<Entry> {
    let entries = with_locale("en", || presets::list(std::path::Path::new("missing")));
    entries.into_iter().filter(of).collect()
}

/// Plays each of `amplifiers` alone on `input`, none cut and all within `spread` decibels.
fn as_loud(bench: &Bench, amplifiers: &[Entry], input: &[f32], spread: f64) {
    let heard: Vec<(&str, Heard)> = amplifiers
        .iter()
        .map(|entry| (&*entry.name, bench.play(vec![bench.block(entry)], input)))
        .collect();
    let levels = || heard.iter().map(|(_, heard)| heard.level);
    let loudest = levels().fold(f64::MIN, f64::max);
    let quietest = levels().fold(f64::MAX, f64::min);
    assert!(quietest > -30.0, "{heard:?}");
    assert!(loudest - quietest < spread, "{heard:?}");
    assert!(heard.iter().all(|(_, h)| h.peak < UNCUT), "{heard:?}");
}

#[test]
fn the_supplied_guitar_amplifiers_are_as_loud_as_one_another_and_never_cut() {
    let Some(bench) = Bench::open("guitar") else {
        return;
    };
    let amplifiers = supplied(|e| e.processor == Processor::Nam && !e.name.contains("Bass"));
    assert_eq!(amplifiers.len(), 5);
    as_loud(&bench, &amplifiers, &guitar(), 4.0);
}

#[test]
fn the_supplied_bass_amplifiers_are_as_loud_as_one_another_and_never_cut() {
    let Some(bench) = Bench::open("bass") else {
        return;
    };
    let amplifiers = supplied(|e| e.processor == Processor::Nam && e.name.contains("Bass"));
    assert_eq!(amplifiers.len(), 2);
    // One open low string of each bass, the loudest recorded.
    for name in [
        "BS_1_EQ_2_FS_NO_1_0",
        "BS_2_EQ_2_FS_NO_1_0",
        "BS_3_EQ_1_FS_NO_1_0",
    ] {
        match recording(&format!("fixtures/tuner/idmt-smt-bass/{name}.wav")) {
            Some(bass) => as_loud(&bench, &amplifiers, &bass, 3.0),
            None => println!("{name} skipped: the recording is not in this checkout"),
        }
    }
}

/// A boost raises the level, which is its use; any other effect leaves it about where it was.
#[test]
fn a_supplied_effect_keeps_the_guitars_level_but_a_boost_and_is_never_cut() {
    let Some(bench) = Bench::open("effects") else {
        return;
    };
    let guitar = guitar();
    let dry = bench.play(vec![], &guitar);
    for entry in supplied(|e| e.processor != Processor::Nam) {
        let heard = bench.play(vec![bench.block(&entry)], &guitar);
        let change = heard.level - dry.level;
        let expected = match entry.processor {
            Processor::Gain => 3.0..6.0,
            _ => -3.6..3.6,
        };
        assert!(expected.contains(&change), "{entry:?}: {change} dB");
        assert!(heard.peak < UNCUT, "{entry:?}: {heard:?}");
    }
}
