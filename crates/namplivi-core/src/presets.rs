//! Block presets: the sound of one block, kept in a file of its own, `.namplivi-preset`, to load on
//! a block of the same type or to add as a new block. A preset holds what a project writes of a
//! block, and is written and read by the same code ([`project::written_block`],
//! [`project::read_block`]), less what belongs to the block in its chain: its identity, its name,
//! its bypass and its children.
//!
//! The presets folder holds one subfolder per type of block, named in English whatever the
//! language: a change of language would otherwise leave the presets in the old one's folders.
//!
//! The lists also give the presets Namplivi comes with ([`supplied`]), after the user's. They are in
//! no folder, so saving under the name of one replaces nothing.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::block_types::type_label;
use crate::chain::{Chain, Node, NodeKind, Processor, checked_name};
use crate::impulse::ImpulseResponseAsset;
use crate::kept_files::{KeptFiles, read_unchanged};
use crate::model::{Admission, CHAIN_SAMPLE_RATE, Consents, ModelAsset, ModelInfo, decimal};
use crate::parameters::Parameters;
use crate::project::{self, ProjectError};
use crate::text::{fill, system_words, t};

pub mod supplied;

use supplied::Supplied;

/// The extension of a preset file.
pub const EXTENSION: &str = "namplivi-preset";
/// The format this application writes. It reads the one before too, whose
/// [`project::RAW_OUTPUT_CHOSEN`] said whether the user chose Raw.
pub const VERSION: i64 = 2;
const PREVIOUS: i64 = 1;
/// A larger file is refused before it is parsed: a preset holds one block.
pub const MAX_BYTES: usize = 1024 * 1024;
/// Characters a file name cannot hold on one system or the other.
const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// The sound of a block: its type, its settings, its model and its impulse response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preset {
    pub processor: Processor,
    pub parameters: Parameters,
    pub output_mode_chosen: bool,
    pub model: Option<ModelAsset>,
    pub impulse_response: Option<ImpulseResponseAsset>,
}

impl Preset {
    /// The preset of `node`; `None` for a section or a lane.
    pub fn of(node: &Node) -> Option<Preset> {
        (node.kind == NodeKind::Block).then(|| Preset {
            processor: node.processor,
            parameters: node.parameters.clone(),
            output_mode_chosen: node.output_mode_chosen,
            model: node.model.clone(),
            impulse_response: node.impulse_response.clone(),
        })
    }

    /// A block named `name` with this preset's sound.
    fn block(&self, name: &str) -> Node {
        Node {
            parameters: self.parameters.clone(),
            output_mode_chosen: self.output_mode_chosen,
            model: self.model.clone(),
            impulse_response: self.impulse_response.clone(),
            ..Node::block_of(self.processor, name)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PresetError {
    /// The file could not be read: the system's error in full, for the log.
    Read(String),
    TooLarge,
    /// A format before [`PREVIOUS`].
    TooOld,
    /// A format after [`VERSION`].
    LaterVersion,
    /// Not a preset, or a damaged one: what was wrong, for the log.
    Damaged(String),
    /// The file could not be written: the system's error in full, for the log.
    Write(String),
}

impl PresetError {
    /// What went wrong, for the user. A damaged file's details go to the log only.
    pub fn text(&self) -> String {
        match self {
            PresetError::Read(error) => fill(
                &t("The preset could not be read: {0}"),
                &[&system_words(error)],
            ),
            PresetError::TooLarge => t("The preset exceeds the size limit of 1 MB."),
            PresetError::TooOld => t(
                "This preset is in a format too old for this version of Namplivi, which no longer reads it.",
            ),
            PresetError::LaterVersion => t(
                "This preset comes from a later version of Namplivi, whose format this one does not know.",
            ),
            PresetError::Damaged(_) => t("This file is damaged or is not a Namplivi preset."),
            PresetError::Write(error) => {
                fill(&t("The preset was not saved: {0}"), &[&system_words(error)])
            }
        }
    }
}

impl From<ProjectError> for PresetError {
    fn from(error: ProjectError) -> PresetError {
        match error {
            ProjectError::Read(e) => PresetError::Read(e),
            ProjectError::TooLarge => PresetError::TooLarge,
            ProjectError::TooOld => PresetError::TooOld,
            ProjectError::LaterVersion => PresetError::LaterVersion,
            // A preset holds no file: no reading of one gives the two last.
            ProjectError::Damaged(e) | ProjectError::DamagedFile(e) | ProjectError::Copy(e) => {
                PresetError::Damaged(e)
            }
            ProjectError::Write(e) => PresetError::Write(e),
        }
    }
}

/// The preset as the file holds it, indented; asset paths relative to `folder`, the preset's, when
/// they can be, as a project writes them.
pub fn to_json(preset: &Preset, folder: &Path) -> Vec<u8> {
    let mut map = Map::new();
    map.insert("version".into(), json!(VERSION));
    map.extend(project::written_block(&preset.block(""), Some(folder)));
    let mut bytes =
        serde_json::to_vec_pretty(&Value::Object(map)).expect("a JSON value always writes");
    bytes.push(b'\n');
    bytes
}

/// Reads a preset from `bytes`, validated in full; relative asset paths are taken from `folder`.
pub fn parse(bytes: &[u8], folder: &Path) -> Result<Preset, PresetError> {
    if bytes.len() > MAX_BYTES {
        return Err(PresetError::TooLarge);
    }
    let root: Value =
        serde_json::from_slice(bytes).map_err(|e| PresetError::Damaged(e.to_string()))?;
    let map = root
        .as_object()
        .filter(|map| map.contains_key("version"))
        .ok_or_else(|| PresetError::Damaged("no version".into()))?;
    let chosen = match project::integer(map, "version")? {
        PREVIOUS => project::RAW_OUTPUT_CHOSEN,
        VERSION => project::OUTPUT_MODE_CHOSEN,
        version if version > VERSION => return Err(PresetError::LaterVersion),
        _ => return Err(PresetError::TooOld),
    };
    let mut fields = project::fields(&project::BLOCK_FIELDS, Some(chosen));
    fields.push("version");
    let map = project::object(&root, &fields)?;
    let mut block = Node::block("preset");
    project::read_block(map, &mut block, folder, Some(chosen))?;
    // The chain's own rules: a model only where a block takes one, a convolution with its file.
    let chain = Chain::new(vec![block]).map_err(|e| PresetError::Damaged(format!("{e:?}")))?;
    Ok(Preset::of(&chain.roots()[0]).expect("a block"))
}

/// Reads and validates the preset at `path`; its assets are found from its folder.
pub fn load(path: &Path) -> Result<Preset, PresetError> {
    let read = |e: std::io::Error| PresetError::Read(e.to_string());
    let path = std::path::absolute(path).map_err(read)?;
    let file = std::fs::File::open(&path).map_err(read)?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(read)?;
    parse(&bytes, path.parent().unwrap_or(Path::new("")))
}

/// Writes `preset` as `name` in its type's folder of `root`, made if missing, in place of a preset
/// of that name if there is one: the caller asked first. Through a temporary file, so that no
/// preset is ever seen half written. The file written.
pub fn save(root: &Path, name: &str, preset: &Preset) -> Result<PathBuf, PresetError> {
    let write = |e: std::io::Error| PresetError::Write(e.to_string());
    let path = std::path::absolute(path_of(root, preset.processor, name)).map_err(write)?;
    let folder = path.parent().expect("a preset is in its type's folder");
    std::fs::create_dir_all(folder).map_err(write)?;
    let temporary = folder.join(format!(".{name}.{}.tmp", crate::chain::NodeId::new()));
    project::write_through(&temporary, &to_json(preset, folder), |temporary| {
        std::fs::rename(temporary, &path)
    })
    .map_err(write)?;
    Ok(path)
}

/// The subfolder of the presets folder that holds the presets of `processor`.
pub fn folder_of(root: &Path, processor: Processor) -> PathBuf {
    root.join(match processor {
        Processor::Nam => "NAM",
        Processor::Gain => "Boost",
        Processor::Delay => "Delay",
        Processor::Reverb => "Reverb",
        Processor::Modulation => "Modulation",
        Processor::Compressor => "Compressor",
        Processor::NoiseGate => "Noise gate",
        Processor::Convolution => "Convolution",
        Processor::Equalizer => "Equalizer",
        Processor::StereoWidener => "Stereo widener",
        Processor::Pitch => "Pitch",
    })
}

/// Where the preset `name` of `processor` is, or would be written.
pub fn path_of(root: &Path, processor: Processor, name: &str) -> PathBuf {
    folder_of(root, processor).join(format!("{name}.{EXTENSION}"))
}

/// The name the user typed, trimmed, if it may name a preset: a block's name that a file name can
/// hold. The refusal says what a name must be.
pub fn checked_preset_name(name: &str) -> Result<String, String> {
    checked_name(name)
        .ok()
        .filter(|n| !n.contains(FORBIDDEN) && !n.ends_with('.'))
        .ok_or_else(|| {
            fill(
                &t(
                    "Enter a name with 1 to 120 characters, without line breaks, without these characters: {0}, and not ending with a full stop.",
                ),
                &[&FORBIDDEN.iter().collect::<String>()],
            )
        })
}

/// A preset of the lists: its type, its name and where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub processor: Processor,
    pub name: String,
    pub source: Source,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// The user's, in this file of the presets folder, whose subfolder says its type.
    File(PathBuf),
    /// One Namplivi comes with.
    Supplied(&'static Supplied),
}

impl Entry {
    /// The preset, read and validated in full. The model of a supplied one is copied among `kept`.
    pub fn read(&self, kept: &KeptFiles) -> Result<Preset, PresetError> {
        match &self.source {
            Source::File(path) => load(path),
            Source::Supplied(supplied) => supplied.preset(kept),
        }
    }

    /// Which preset this is, for the log.
    pub fn described(&self) -> String {
        match &self.source {
            Source::File(path) => path.display().to_string(),
            Source::Supplied(supplied) => format!("{supplied:?}"),
        }
    }

    /// Its name as a list says it: a supplied one is marked.
    fn marked(&self, text: String) -> String {
        match self.source {
            Source::File(_) => text,
            // TRANSLATORS: A preset that comes with Namplivi, in the list of presets: {0} is its
            // name, with its type of block when the list has every type.
            Source::Supplied(_) => fill(&t("{0}, supplied"), &[&text]),
        }
    }
}

/// Every preset of `root`, then every supplied one, each by type in the order of the add dialog's
/// list, then by name, case ignored. A folder that cannot be read has none.
pub fn list(root: &Path) -> Vec<Entry> {
    let each = |of: &dyn Fn(Processor) -> Vec<Entry>| -> Vec<Entry> {
        Processor::ALL.into_iter().flat_map(of).collect()
    };
    let mut entries = each(&|processor| saved_of(root, processor));
    entries.extend(each(&supplied_of));
    entries
}

/// The presets of `processor` in `root`, then the supplied ones, each by name, case ignored.
pub fn of_type(root: &Path, processor: Processor) -> Vec<Entry> {
    let mut entries = saved_of(root, processor);
    entries.extend(supplied_of(processor));
    entries
}

fn by_name(mut entries: Vec<Entry>) -> Vec<Entry> {
    entries.sort_by_key(|e| e.name.to_lowercase());
    entries
}

fn supplied_of(processor: Processor) -> Vec<Entry> {
    by_name(
        supplied::all()
            .filter(|supplied| supplied.processor == processor)
            .map(|supplied| Entry {
                processor,
                name: supplied.name(),
                source: Source::Supplied(supplied),
            })
            .collect(),
    )
}

fn saved_of(root: &Path, processor: Processor) -> Vec<Entry> {
    let Ok(read) = std::fs::read_dir(folder_of(root, processor)) else {
        return Vec::new();
    };
    by_name(
        read.flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == EXTENSION))
            .filter_map(|path| {
                let name = path.file_stem()?.to_string_lossy().into_owned();
                Some(Entry {
                    processor,
                    name,
                    source: Source::File(path),
                })
            })
            .collect(),
    )
}

/// The types of block there is a preset of, supplied or in `root`, in the add dialog's order.
pub fn kinds(root: &Path) -> Vec<Processor> {
    Processor::ALL
        .into_iter()
        .filter(|p| {
            supplied::all().any(|supplied| supplied.processor == *p)
                || !saved_of(root, *p).is_empty()
        })
        .collect()
}

/// A file a preset names, the model or the impulse response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    Model,
    ImpulseResponse,
}

/// A file of the preset set aside: missing or no longer the one saved, or a model the sample-rate
/// rule keeps out of the chain.
#[derive(Clone, Debug, PartialEq)]
pub struct SetAside {
    pub resource: Resource,
    pub path: String,
    pub why: Why,
}

/// Why a file of a preset was set aside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    /// Missing, unreadable, or its content differs from the one saved.
    MissingOrChanged,
    /// A model that declares this rate, not the chain's.
    OtherRate(f64),
    /// A model that declares no rate, which the user did not agree to try at the chain's.
    RateNotAgreed,
}

impl SetAside {
    /// What the application says of it.
    pub fn text(&self) -> String {
        let file = Path::new(&self.path)
            .file_name()
            .map_or_else(|| self.path.clone(), |f| f.to_string_lossy().into_owned());
        match (self.resource, self.why) {
            (Resource::Model, Why::OtherRate(rate)) => fill(
                &t(
                    "The preset's model {0} declares {1} Hz, not the chain's {2} Hz: it was set aside.",
                ),
                &[&file, &decimal(rate), &CHAIN_SAMPLE_RATE.to_string()],
            ),
            (Resource::Model, Why::RateNotAgreed) => fill(
                &t(
                    "The preset's model {0} does not declare its sample rate, which was not agreed to: it was set aside.",
                ),
                &[&file],
            ),
            (Resource::Model, _) => fill(
                &t("The preset's model {0} is missing or has changed: it was set aside."),
                &[&file],
            ),
            (Resource::ImpulseResponse, _) => fill(
                &t(
                    "The preset's impulse response {0} is missing or has changed: it was set aside.",
                ),
                &[&file],
            ),
        }
    }
}

/// A preset whose files were checked: those missing or changed are set aside, the rest applies.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    pub preset: Preset,
    pub set_aside: Vec<SetAside>,
}

/// Whether the file at `path` still holds the content whose SHA-256 is `sha256`.
fn unchanged(path: &str, sha256: &str) -> bool {
    read_unchanged(Path::new(path), sha256).is_some()
}

/// Checks the files `preset` names against their fingerprints.
pub fn check(preset: Preset) -> Checked {
    let mut set_aside = Vec::new();
    if let Some(model) = &preset.model
        && !unchanged(&model.path, &model.sha256)
    {
        set_aside.push(SetAside {
            resource: Resource::Model,
            path: model.path.clone(),
            why: Why::MissingOrChanged,
        });
    }
    if let Some(response) = &preset.impulse_response
        && !unchanged(&response.path, &response.sha256)
    {
        set_aside.push(SetAside {
            resource: Resource::ImpulseResponse,
            path: response.path.clone(),
            why: Why::MissingOrChanged,
        });
    }
    Checked { preset, set_aside }
}

impl Checked {
    fn sets_aside(&self, resource: Resource) -> bool {
        self.set_aside.iter().any(|s| s.resource == resource)
    }

    /// The preset's model, unless it is set aside: the file whose facts `admit_model` takes.
    pub fn model_to_admit(&self) -> Option<&ModelAsset> {
        self.preset
            .model
            .as_ref()
            .filter(|_| !self.sets_aside(Resource::Model))
    }

    fn set_model_aside(&mut self, why: Why) {
        if let Some(model) = self.model_to_admit() {
            let path = model.path.clone();
            self.set_aside.push(SetAside {
                resource: Resource::Model,
                path,
                why,
            });
        }
    }

    /// The sample-rate rule on the preset's model, as on a model chosen for a block: `facts` is
    /// what its file says, `None` when it could not be read. A model of the chain's rate, or of
    /// an unknown one the user agreed to, plays at the size the preset names; any other is set
    /// aside. `Some(chain_rate)` when the rate is unknown and not agreed to yet: the user is
    /// asked, then this is called again with the agreement, or [`Checked::model_not_agreed`].
    pub fn admit_model(&mut self, facts: Option<&ModelInfo>, consents: &Consents) -> Option<u32> {
        let model = self.model_to_admit()?.clone();
        let at_size = |facts: &ModelInfo| match model.submodel {
            Some(size) => facts.at_size(usize::from(size)),
            None => facts.sizes.is_empty().then(|| facts.clone()),
        };
        let Some(facts) = facts
            .filter(|f| f.sha256.eq_ignore_ascii_case(&model.sha256))
            .and_then(at_size)
        else {
            self.set_model_aside(Why::MissingOrChanged);
            return None;
        };
        match facts.admit(consents) {
            Admission::Admitted(asset) => {
                self.preset.model = Some(ModelAsset {
                    path: model.path,
                    ..asset
                });
                None
            }
            Admission::Refused { model_rate } => {
                self.set_model_aside(Why::OtherRate(model_rate));
                None
            }
            Admission::NeedsConsent { chain_rate } => Some(chain_rate),
        }
    }

    /// The user did not agree to try the preset's model of unknown rate: it is set aside.
    pub fn model_not_agreed(&mut self) {
        self.set_model_aside(Why::RateNotAgreed);
    }

    /// `block` with the preset's settings and files, its identity, name and bypass kept. A file set
    /// aside leaves the block's own in place. `None` for a node of another type, or not a block.
    pub fn applied_to(&self, block: &Node) -> Option<Node> {
        if block.kind != NodeKind::Block || block.processor != self.preset.processor {
            return None;
        }
        let mut node = Node {
            id: block.id,
            bypassed: block.bypassed,
            ..self.preset.block(&block.name)
        };
        if self.sets_aside(Resource::Model) {
            node.model = block.model.clone();
        }
        if self.sets_aside(Resource::ImpulseResponse) {
            node.impulse_response = block.impulse_response.clone();
        }
        Some(node)
    }

    /// A new active block named `name` with the preset's sound, without the files set aside.
    /// `None` for a convolution whose impulse response is set aside: it cannot play without one.
    pub fn new_block(&self, name: &str) -> Option<Node> {
        let mut node = self.preset.block(name);
        if self.sets_aside(Resource::Model) {
            node.model = None;
        }
        if self.sets_aside(Resource::ImpulseResponse) {
            if node.processor == Processor::Convolution {
                return None;
            }
            node.impulse_response = None;
        }
        Some(node)
    }
}

/// What the application says once a preset is saved.
pub fn saved_text(name: &str) -> String {
    fill(&t("Preset saved: {0}."), &[name])
}

/// What the application says once a preset is loaded on the selected block.
pub fn loaded_text(name: &str) -> String {
    fill(&t("Preset loaded: {0}."), &[name])
}

/// Asked before saving over the preset `name`.
pub fn replace_question(name: &str) -> String {
    fill(
        &t("A preset named {0} already exists for this type of block. Replace it?"),
        &[name],
    )
}

/// Why a preset was neither loaded nor added, and that nothing changed.
pub fn refused_text(error: &PresetError) -> String {
    fill(
        &t("Preset not used: {0} The chain is unchanged."),
        &[&error.text()],
    )
}

/// A preset of another type than the selected block's, found in its folder.
pub fn other_type_text(processor: Processor) -> String {
    fill(
        &t("This preset is for a block of the type {0}: the chain is unchanged."),
        &[&type_label(processor)],
    )
}

/// A convolution preset whose impulse response is set aside adds nothing.
pub fn no_convolution_text() -> String {
    t(
        "The preset's impulse response is missing or has changed: a convolution block cannot play without one, and none was added.",
    )
}

/// An entry of a list of presets of every type: its name, its type, then its mark.
pub fn entry_text(entry: &Entry) -> String {
    entry.marked(fill(
        &t("{0}, {1}"),
        &[&entry.name, &type_label(entry.processor)],
    ))
}

/// The "Type" list of "Add from preset…": "All" (`None`), then each of `playable` by its name in
/// the menu, whether there is a preset of it or not.
pub fn type_choices(playable: &[Processor]) -> Vec<(Option<Processor>, String)> {
    std::iter::once((None, t("All")))
        .chain(playable.iter().map(|p| (Some(*p), type_label(*p))))
        .collect()
}

/// The presets of `entries` that the type `choice` shows, in their order, each with its entry in
/// the list: its name under one type, its name then its type under "All" (`None`), a supplied one marked.
pub fn shown(entries: &[Entry], choice: Option<Processor>) -> Vec<(Entry, String)> {
    entries
        .iter()
        .filter(|e| choice.is_none_or(|p| e.processor == p))
        .map(|e| {
            let text = match choice {
                Some(_) => e.marked(e.name.clone()),
                None => entry_text(e),
            };
            (e.clone(), text)
        })
        .collect()
}

#[cfg(test)]
mod tests;
