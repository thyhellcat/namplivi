//! What Namplivi comes with, through the engine, on recorded playing: the example amplifiers, and the
//! presets of the blocks' lists.

use namplivi_core::chain::{Chain, Node, Processor};
use namplivi_core::examples::{self, Example};
use namplivi_core::folders::UserFolders;
use namplivi_core::levels::Levels;
use namplivi_core::loudness::{FILE_NAME, Measurements};
use namplivi_core::model::{Admission, Consents};
use namplivi_core::output_level::OutputLevel;
use namplivi_core::parameters::{
    AMBIENT_WASH, COMPRESSOR_PRESET, LIGHT, LISTS, REVERB_PRESET, SQUASH, SUSTAIN,
};
use namplivi_core::session::{ParameterAddress, Session};
use namplivi_core::supplied::MODELS;
use namplivi_core::text::with_locale;

use super::contract_suite::{BLOCK, RATE, db, rms};
use super::{Contract, Engine, LevelReader, Loudness};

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

pub(super) fn guitar() -> Vec<f32> {
    recording("engine/reference/guitar-di.wav").expect("the engine's reference recording")
}

/// The engine on its offline bench, and the documents that hold the examples.
struct Bench {
    engine: std::sync::Arc<Engine>,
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
        examples::at_start(&folder);
        Some(Bench { engine, folder })
    }

    /// `input` through `blocks`, its first half second set aside: the chain before fades there.
    fn play(&self, blocks: Vec<Node>, input: &[f32]) -> Heard {
        self.play_chain(&Chain::new(blocks).unwrap(), input, |_| {})
    }

    /// As [`Bench::play`], `read` given the engine's levels as the playing goes.
    fn play_chain(&self, chain: &Chain, input: &[f32], mut read: impl FnMut(&Levels)) -> Heard {
        self.engine.publish(chain).unwrap();
        self.engine.let_in().unwrap();
        let mut heard = Vec::new();
        for (at, input) in input.chunks(8192).enumerate() {
            let (left, right) = self.engine.process_stereo(input).unwrap();
            if at >= 3 {
                heard.extend(left);
                heard.extend(right);
                read(&self.engine.levels(LevelReader::LOG).unwrap());
            }
        }
        let peak = heard.iter().fold(0f32, |peak, s| peak.max(s.abs()));
        Heard {
            level: db(rms(&heard)),
            peak: db(f64::from(peak)),
        }
    }

    /// Where `example` is among the models of this bench's documents.
    fn example(&self, example: &Example) -> std::path::PathBuf {
        let models = UserFolders::in_documents(&self.folder).models;
        examples::folder_in(&models).join(example.name)
    }
}

/// The presets that bring this guitar out louder than the others: the output gain of these
/// compressors makes up for more than they take from it, and the long, strong reverb piles up.
const LOUDER: [(&str, f64); 4] = [
    (COMPRESSOR_PRESET, LIGHT),
    (COMPRESSOR_PRESET, SUSTAIN),
    (COMPRESSOR_PRESET, SQUASH),
    (REVERB_PRESET, AMBIENT_WASH),
];

/// A block on each preset of each block type's list but the [`LOUDER`] ones, named after it.
fn listed() -> Vec<Node> {
    let mut blocks = Vec::new();
    for list in LISTS {
        for place in 1..=list.presets.len() {
            let place = place as f64;
            if LOUDER.contains(&(list.id, place)) {
                continue;
            }
            let name = with_locale("en", || list.choice_name(place));
            let mut block = Node::block_of(list.processor, &name);
            list.apply(&mut block, place);
            blocks.push(block);
        }
    }
    blocks
}

/// Plays each example amplifier whose name `chosen` takes, alone and as choosing its file sets it,
/// on `input`: it is heard, and one correction of the general volume keeps the same playing whole.
fn heard_whole_once_corrected(bench: &Bench, chosen: impl Fn(&str) -> bool, input: &[f32]) {
    let mut wrong = Vec::new();
    for example in MODELS.iter().filter(|example| chosen(example.name)) {
        let model = crate::nam_file::inspect(&bench.example(example)).unwrap();
        let Admission::Admitted(asset) = model.admit(&Consents::default()) else {
            panic!("{}: not admitted", example.name);
        };
        let block = Node::block(example.name);
        let id = block.id;
        let mut session = Session::new(Chain::new(vec![block]).unwrap());
        assert!(session.set_model(id, asset, model.gear_type.as_deref()));

        let mut output = OutputLevel::default();
        let first = bench.play_chain(session.chain(), input, |levels| {
            output.read(&session, levels, true, false);
        });
        let mut heard = first;
        if let Some(volume) = output.correction(&session) {
            session
                .set_parameter(ParameterAddress::VOLUME, volume)
                .unwrap();
            heard = bench.play_chain(session.chain(), input, |_| {});
        }
        if first.level < -30.0 || heard.peak >= UNCUT {
            wrong.push(format!("{}: {first:?}, then {heard:?}", example.name));
        }
    }
    assert_eq!(wrong, [] as [String; 0]);
}

#[test]
fn the_example_guitar_amplifiers_are_heard_and_one_correction_keeps_the_playing_whole() {
    let Some(bench) = Bench::open("guitar") else {
        return;
    };
    heard_whole_once_corrected(&bench, |name| !name.contains("Bass"), &guitar());
}

#[test]
fn the_example_bass_amplifiers_are_heard_and_one_correction_keeps_the_playing_whole() {
    let Some(bench) = Bench::open("bass") else {
        return;
    };
    // One open low string of each bass, the loudest recorded.
    for name in [
        "BS_1_EQ_2_FS_NO_1_0",
        "BS_2_EQ_2_FS_NO_1_0",
        "BS_3_EQ_1_FS_NO_1_0",
    ] {
        match recording(&format!("fixtures/tuner/idmt-smt-bass/{name}.wav")) {
            Some(bass) => heard_whole_once_corrected(&bench, |name| name.contains("Bass"), &bass),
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
    let mut outside = Vec::new();
    for block in listed() {
        let (name, processor) = (block.name.clone(), block.processor);
        let heard = bench.play(vec![block], &guitar);
        let change = heard.level - dry.level;
        let expected = match processor {
            Processor::Gain => 3.0..6.0,
            _ => -3.6..3.6,
        };
        if !expected.contains(&change) || heard.peak >= UNCUT {
            outside.push(format!("{name}, {processor:?}: {change:.1} dB, {heard:?}"));
        }
    }
    assert_eq!(outside, [] as [String; 0]);
}
