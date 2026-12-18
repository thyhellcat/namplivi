//! The loudness of each NAM model on the engine's reference recording, by which Normalized corrects
//! it, kept from one run to the next. It belongs to a content, not to a file: a model renamed or
//! moved is not measured again, and each size of a container has its own.
//!
//! The file is a cache: what it lacks, or holds in a form this build does not know, is measured
//! again. One line per measurement, added at the end as it is made, under a first line that names
//! the format.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::chain::{Chain, Node, NodeKind, Processor};
use crate::model::{CHAIN_SAMPLE_RATE, ModelAsset, ModelInfo};
use crate::parameters;

/// The file the measurements are kept in, in the data folder (`launch::data_folder`).
pub const FILE_NAME: &str = "loudness.txt";

/// The file's first line: its format and the format's version.
const HEADER: &str = "namplivi-loudness 1";

/// What a measurement belongs to: a file's content, and the size played of a container.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ModelKey {
    /// SHA-256 of the file's content, in lower-case hexadecimal.
    sha256: String,
    size: Option<u8>,
}

impl ModelKey {
    pub fn of(asset: &ModelAsset) -> ModelKey {
        ModelKey {
            sha256: asset.sha256.to_ascii_lowercase(),
            size: asset.submodel,
        }
    }
}

/// What playing the reference recording through a model gave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// Its loudness, in the engine's decibels.
    Loudness(f64),
    /// The model is silent on the recording: it has no loudness to correct.
    Silent,
    /// Its output on the recording is not finite.
    NotFinite,
}

impl Outcome {
    /// The failure and the loudness, as `engine/api.h` gives them: a failure of 0 is none, and the
    /// loudness of a failure is 0.
    pub fn codes(self) -> (u32, f64) {
        match self {
            Outcome::Loudness(decibels) => (0, decibels),
            Outcome::Silent => (1, 0.0),
            Outcome::NotFinite => (2, 0.0),
        }
    }

    /// The outcome of those codes; none for a failure this build does not know.
    pub fn from_codes(failure: u32, loudness: f64) -> Option<Outcome> {
        match failure {
            0 => Some(Outcome::Loudness(loudness)),
            1 => Some(Outcome::Silent),
            2 => Some(Outcome::NotFinite),
            _ => None,
        }
    }
}

/// What is known of a model's loudness, for the plan that carries it.
pub type Known<'a> = dyn Fn(&ModelAsset) -> Option<Measurement> + 'a;

/// An outcome, and the version of the recording and of the method that gave it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measurement {
    pub reference: u32,
    pub outcome: Outcome,
}

/// The measurements known, and the file they are kept in.
#[derive(Debug, Default)]
pub struct Measurements {
    known: HashMap<ModelKey, Measurement>,
    path: Option<PathBuf>,
    /// The file holds only whole lines of this format: a measurement is added at its end. Otherwise
    /// the next one writes the file anew.
    sound: bool,
}

impl Measurements {
    /// The measurements kept in `path`; none when there is no file yet. `None`: they last this run
    /// only. Also why the file, or some of its lines, were left aside, for the log.
    pub fn open(path: Option<PathBuf>) -> (Measurements, Option<String>) {
        let mut measurements = Measurements {
            path,
            ..Measurements::default()
        };
        let Some(path) = &measurements.path else {
            return (measurements, None);
        };
        let text = match std::fs::read(path) {
            // A byte that is not UTF-8 spoils its own line only.
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return (measurements, None);
            }
            Err(error) => {
                let reason = format!("{}: {error}", path.display());
                return (measurements, Some(reason));
            }
        };
        let mut lines = text.lines();
        if lines.next() != Some(HEADER) {
            let reason = format!("{}: not of the format {HEADER}", path.display());
            return (measurements, Some(reason));
        }
        let mut aside = 0;
        for line in lines {
            match parse(line) {
                Some((key, measurement)) => {
                    measurements.known.insert(key, measurement);
                }
                None => aside += 1,
            }
        }
        measurements.sound = aside == 0 && text.ends_with('\n');
        let reason = (aside > 0).then(|| format!("{}: {aside} lines unread", path.display()));
        (measurements, reason)
    }

    /// The measurement of `key` made with the version `reference`; one made with another is none.
    pub fn get(&self, key: &ModelKey, reference: u32) -> Option<Measurement> {
        self.known
            .get(key)
            .copied()
            .filter(|m| m.reference == reference)
    }

    /// Keeps `measurement`, in the file too when there is one. It is known for this run even when
    /// the file could not be written.
    pub fn insert(&mut self, key: ModelKey, measurement: Measurement) -> std::io::Result<()> {
        let added = line(&key, &measurement);
        self.known.insert(key, measurement);
        let Some(path) = &self.path else {
            return Ok(());
        };
        if self.sound && path.is_file() {
            // Until the line is whole, the file is not.
            self.sound = false;
            let mut file = std::fs::OpenOptions::new().append(true).open(path)?;
            file.write_all(added.as_bytes())?;
        } else {
            self.write(path)?;
        }
        self.sound = true;
        Ok(())
    }

    /// Writes every measurement to `path`, creating its folder, through a file beside it, so that a
    /// run stopped while writing leaves the previous ones.
    fn write(&self, path: &Path) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut text = format!("{HEADER}\n");
        for (key, measurement) in &self.known {
            text.push_str(&line(key, measurement));
        }
        let mut beside = path.as_os_str().to_owned();
        beside.push(".new");
        std::fs::write(&beside, text)?;
        std::fs::rename(&beside, path)
    }
}

/// `<sha256> <size, or -> <reference> <decibels, silent or not-finite>`.
fn line(key: &ModelKey, measurement: &Measurement) -> String {
    let size = key.size.map_or("-".to_string(), |size| size.to_string());
    let outcome = match measurement.outcome {
        Outcome::Loudness(decibels) => decibels.to_string(),
        Outcome::Silent => "silent".into(),
        Outcome::NotFinite => "not-finite".into(),
    };
    format!(
        "{} {size} {} {outcome}\n",
        key.sha256, measurement.reference
    )
}

fn parse(line: &str) -> Option<(ModelKey, Measurement)> {
    let [sha256, size, reference, outcome] = line.split(' ').collect::<Vec<_>>()[..] else {
        return None;
    };
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let key = ModelKey {
        sha256: sha256.to_ascii_lowercase(),
        size: match size {
            "-" => None,
            size => Some(size.parse().ok()?),
        },
    };
    let outcome = match outcome {
        "silent" => Outcome::Silent,
        "not-finite" => Outcome::NotFinite,
        decibels => Outcome::Loudness(decibels.parse().ok().filter(|d: &f64| d.is_finite())?),
    };
    let reference = reference.parse().ok()?;
    Some((key, Measurement { reference, outcome }))
}

/// The models the engine loads when it plays `chain`: those of the NAM blocks that nothing
/// bypasses. A delay's loop model is levelled another way and has no measurement.
pub fn played_models(chain: &Chain) -> Vec<&ModelAsset> {
    fn visit<'a>(nodes: &'a [Node], found: &mut Vec<&'a ModelAsset>) {
        for node in nodes.iter().filter(|node| !node.bypassed) {
            if node.kind == NodeKind::Block && node.processor == Processor::Nam {
                found.extend(&node.model);
            }
            visit(&node.children, found);
        }
    }
    let mut found = Vec::new();
    visit(chain.roots(), &mut found);
    found
}

/// What there is to measure in the file `info` describes: the model, or each size of a container,
/// the one offered first at the head. A model made for another rate than the chain's never plays,
/// so it has nothing to measure; one that does not say its rate is measured at the chain's.
pub fn to_measure(info: &ModelInfo) -> Vec<ModelAsset> {
    let mut sizes: Vec<ModelInfo> = (0..info.sizes.len())
        .filter_map(|size| info.at_size(size))
        .collect();
    if sizes.is_empty() {
        sizes.push(info.clone());
    }
    sizes.sort_by_key(|size| size.submodel.map(usize::from) != info.default_size());
    sizes
        .into_iter()
        .filter(|size| {
            size.sample_rate
                .is_none_or(|rate| rate == f64::from(CHAIN_SAMPLE_RATE))
        })
        .map(|size| ModelAsset {
            path: size.path,
            sha256: size.sha256,
            assumed_sample_rate: None,
            submodel: size.submodel,
        })
        .collect()
}

/// A block whose model Normalized cannot correct: it plays Raw, whatever mode it asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uncorrected {
    /// The block's identifier.
    pub node: String,
    /// Its model, the size played included.
    pub model: ModelKey,
    /// Why, in the engine's words, translated.
    pub reason: String,
}

impl Uncorrected {
    /// The blocks among `nodes`, as `namplivi_nam_output_info` gives them, whose model has a reason
    /// not to be corrected; none when there is no list. A plugin gives its reasons in its
    /// instance's language, which stay as they are.
    pub fn listed(nodes: Option<&Value>) -> Vec<Uncorrected> {
        let listed = nodes.and_then(Value::as_array);
        listed
            .into_iter()
            .flatten()
            .filter_map(|node| {
                let text = |key: &str| node.get(key).and_then(Value::as_str);
                let size = node.get("modelSubmodel").and_then(Value::as_u64);
                let reason = node.pointer("/normalization/reason")?.as_str()?;
                Some(Uncorrected {
                    node: text("nodeId")?.to_string(),
                    model: ModelKey {
                        sha256: text("modelSha256")?.to_ascii_lowercase(),
                        size: size.map(u8::try_from).transpose().ok()?,
                    },
                    reason: crate::text::native(reason, &[]),
                })
            })
            .collect()
    }

    /// Whether it is `node`, still with the same model at the same size.
    pub fn is(&self, node: &Node) -> bool {
        node.model.as_ref().map(ModelKey::of).as_ref() == Some(&self.model)
            && node.id.to_string() == self.node
    }
}

/// The blocks whose refused Normalized the user was told of, so that each is said once while it
/// lasts.
#[derive(Debug, Default)]
pub struct Told(Vec<Uncorrected>);

impl Told {
    /// The reasons to say now, `found` being the blocks of `chain` the engine cannot correct: those
    /// of the blocks that ask for Normalized and were not said yet.
    pub fn news(&mut self, found: Vec<Uncorrected>, chain: &Chain) -> Vec<String> {
        let asks = |node: &Node| {
            parameters::find(node, parameters::OUTPUT_MODE)
                .is_some_and(|mode| node.parameters.value(mode) == parameters::NORMALIZED)
        };
        let nodes = chain.nodes();
        let refused: Vec<Uncorrected> = found
            .into_iter()
            .filter(|block| nodes.iter().any(|node| block.is(node) && asks(node)))
            .collect();
        let said = std::mem::replace(&mut self.0, refused.clone());
        refused
            .into_iter()
            .filter(|block| !said.contains(block))
            .map(|block| block.reason)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ModelSize;

    fn asset(path: &str, digit: &str, size: Option<u8>) -> ModelAsset {
        ModelAsset {
            path: path.into(),
            sha256: digit.repeat(64),
            assumed_sample_rate: None,
            submodel: size,
        }
    }

    fn at(decibels: f64) -> Measurement {
        Measurement {
            reference: 1,
            outcome: Outcome::Loudness(decibels),
        }
    }

    /// A file of its own for the test `name`, absent at first.
    fn file(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("namplivi-loudness-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder.join(FILE_NAME)
    }

    #[test]
    fn a_measurement_is_found_again_by_content_size_and_reference_in_a_later_run() {
        let path = file("kept");
        let (mut first, reason) = Measurements::open(Some(path.clone()));
        assert_eq!(reason, None, "no file yet is nothing to report");
        let silent = Measurement {
            reference: 1,
            outcome: Outcome::Silent,
        };
        let broken = Measurement {
            reference: 1,
            outcome: Outcome::NotFinite,
        };
        let key = |path, digit, size| ModelKey::of(&asset(path, digit, size));
        first
            .insert(key("C:/a.nam", "a", None), at(-34.343_210_987))
            .unwrap();
        first
            .insert(key("C:/b.nam", "b", Some(0)), at(-20.0))
            .unwrap();
        first.insert(key("C:/b.nam", "b", Some(1)), silent).unwrap();
        first.insert(key("C:/c.nam", "c", None), broken).unwrap();

        let (later, reason) = Measurements::open(Some(path));
        assert_eq!(reason, None);
        // The file renamed, its fingerprint in the other case.
        assert_eq!(
            later.get(&key("D:/elsewhere/renamed.nam", "A", None), 1),
            Some(at(-34.343_210_987))
        );
        assert_eq!(later.get(&key("", "b", Some(0)), 1), Some(at(-20.0)));
        assert_eq!(later.get(&key("", "b", Some(1)), 1), Some(silent));
        assert_eq!(later.get(&key("", "c", None), 1), Some(broken));
        assert_eq!(later.get(&key("", "b", None), 1), None, "another size");
        assert_eq!(
            later.get(&key("", "a", None), 2),
            None,
            "another reference: to be measured again"
        );
    }

    #[test]
    fn the_first_format_stays_readable() {
        let path = file("first-format");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let (a, b) = ("a".repeat(64), "b".repeat(64));
        std::fs::write(
            &path,
            format!("namplivi-loudness 1\n{a} - 1 -34.34\n{b} 2 1 silent\n{b} 1 1 not-finite\n"),
        )
        .unwrap();
        let (read, reason) = Measurements::open(Some(path));
        assert_eq!(reason, None);
        let outcome = |digit, size| {
            read.get(&ModelKey::of(&asset("", digit, size)), 1)
                .map(|m| m.outcome)
        };
        assert_eq!(outcome("a", None), Some(Outcome::Loudness(-34.34)));
        assert_eq!(outcome("b", Some(2)), Some(Outcome::Silent));
        assert_eq!(outcome("b", Some(1)), Some(Outcome::NotFinite));
    }

    #[test]
    fn a_line_cut_short_costs_only_itself_and_the_next_measurement_repairs_the_file() {
        let path = file("cut");
        let (mut first, _) = Measurements::open(Some(path.clone()));
        let key = |digit| ModelKey::of(&asset("", digit, None));
        first.insert(key("a"), at(-30.0)).unwrap();
        let mut bytes = std::fs::read(&path).unwrap();
        bytes.extend_from_slice("b".repeat(40).as_bytes());
        std::fs::write(&path, bytes).unwrap();

        let (mut second, reason) = Measurements::open(Some(path.clone()));
        assert!(reason.unwrap().contains("1 lines unread"));
        assert_eq!(second.get(&key("a"), 1), Some(at(-30.0)));
        second.insert(key("c"), at(-10.0)).unwrap();

        let (third, reason) = Measurements::open(Some(path));
        assert_eq!(reason, None);
        assert_eq!(third.get(&key("a"), 1), Some(at(-30.0)));
        assert_eq!(third.get(&key("c"), 1), Some(at(-10.0)));
    }

    #[test]
    fn a_file_of_an_unknown_format_is_left_aside_whole() {
        let path = file("unknown");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let a = "a".repeat(64);
        std::fs::write(&path, format!("namplivi-loudness 9\n{a} - 1 -34.34\n")).unwrap();
        let (read, reason) = Measurements::open(Some(path));
        assert!(reason.is_some());
        assert_eq!(read.get(&ModelKey::of(&asset("", "a", None)), 1), None);
    }

    #[test]
    fn without_a_data_folder_the_measurements_last_the_run() {
        let (mut measurements, reason) = Measurements::open(None);
        assert_eq!(reason, None);
        let key = ModelKey::of(&asset("", "a", None));
        measurements.insert(key.clone(), at(-30.0)).unwrap();
        assert_eq!(measurements.get(&key, 1), Some(at(-30.0)));
    }

    #[test]
    fn the_models_played_are_those_of_the_nam_blocks_nothing_bypasses() {
        let block = |digit, bypassed| {
            let mut node = Node::block(digit);
            node.model = Some(asset(digit, digit, None));
            node.bypassed = bypassed;
            node
        };
        let mut delay = Node::block_of(Processor::Delay, "delay");
        delay.model = Some(asset("loop", "f", None));
        let mut lane = Node::lane("off", vec![block("c", false)]);
        lane.bypassed = true;
        let other = Node::lane("on", vec![block("d", false)]);
        let section = Node::section("section", vec![lane, other]);
        let chain = Chain::new(vec![block("a", false), block("b", true), delay, section]).unwrap();
        let played: Vec<&str> = played_models(&chain)
            .iter()
            .map(|model| model.path.as_str())
            .collect();
        assert_eq!(played, ["a", "d"]);
    }

    #[test]
    fn a_refused_normalized_is_said_once_for_each_model_of_a_block_that_asks_for_it() {
        let block = |digit: &str, mode| {
            let mut node = Node::block(digit);
            node.model = Some(asset(digit, digit, None));
            let output = parameters::find(&node, parameters::OUTPUT_MODE).unwrap();
            node.parameters.set(output, mode);
            node
        };
        let (silent, raw) = (
            block("a", parameters::NORMALIZED),
            block("b", parameters::RAW),
        );
        let refusal = |node: &Node, digit: &str| Uncorrected {
            node: node.id.to_string(),
            model: ModelKey::of(&asset("", digit, None)),
            reason: format!("{digit} is silent"),
        };
        let found = vec![refusal(&silent, "a"), refusal(&raw, "b")];
        let mut chain = Chain::new(vec![silent.clone(), raw]).unwrap();
        let mut told = Told::default();
        assert_eq!(told.news(found.clone(), &chain), ["a is silent"]);
        assert!(told.news(found.clone(), &chain).is_empty(), "once");

        // Another model on the block, and the first one again: a new refusal.
        chain.node_mut(silent.id).unwrap().model = Some(asset("c", "c", None));
        assert!(told.news(found.clone(), &chain).is_empty(), "stale");
        chain.node_mut(silent.id).unwrap().model = Some(asset("a", "a", None));
        assert_eq!(told.news(found, &chain), ["a is silent"]);
    }

    #[test]
    fn a_size_refused_says_nothing_of_another_size_and_each_is_said_of_its_own() {
        let mut block = Node::block("amp");
        let output = parameters::find(&block, parameters::OUTPUT_MODE).unwrap();
        block.parameters.set(output, parameters::NORMALIZED);
        block.model = Some(asset("a.nam", "a", Some(0)));
        let found = |size: u8| {
            Uncorrected::listed(Some(&serde_json::json!([{
                "nodeId": block.id.to_string(),
                "modelSha256": "a".repeat(64),
                "modelSubmodel": size,
                "normalization": { "reason": "silent" },
            }])))
        };
        let chain = |size| {
            let mut block = block.clone();
            block.model = Some(asset("a.nam", "a", Some(size)));
            Chain::new(vec![block]).unwrap()
        };
        let mut told = Told::default();
        assert_eq!(told.news(found(0), &chain(0)), ["silent"]);
        assert!(!found(0)[0].is(&chain(1).roots()[0]), "another size plays");
        assert_eq!(
            told.news(found(1), &chain(1)),
            ["silent"],
            "said of its own"
        );
    }

    #[test]
    fn each_size_of_a_container_is_measured_the_one_offered_first_before_the_others() {
        let size = |rate| ModelSize {
            sample_rate: rate,
            ..ModelSize::default()
        };
        let container = ModelInfo {
            sha256: "a".repeat(64),
            sizes: vec![size(Some(48_000.0)), size(Some(44_100.0)), size(None)],
            submodel: Some(2),
            ..ModelInfo::default()
        };
        let sizes: Vec<_> = to_measure(&container).iter().map(|a| a.submodel).collect();
        assert_eq!(sizes, [Some(2), Some(0)], "never the size at another rate");

        let plain = |rate| ModelInfo {
            sample_rate: rate,
            ..ModelInfo::default()
        };
        assert_eq!(to_measure(&plain(None)).len(), 1);
        assert_eq!(to_measure(&plain(Some(48_000.0))).len(), 1);
        assert!(to_measure(&plain(Some(44_100.0))).is_empty());
    }
}
