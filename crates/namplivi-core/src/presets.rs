//! Block presets: the sound of one block, kept in a file of its own, `.namplivi-preset`, to load on
//! a block of the same type or to add as a new block. A preset holds what a project writes of a
//! block, and is written and read by the same code ([`project::written_block`],
//! [`project::read_block`]), less what belongs to the block in its chain: its identity, its name,
//! its bypass and its children.
//!
//! The presets folder holds one subfolder per type of block, named in English whatever the
//! language: a change of language would otherwise leave the presets in the old one's folders.
//!
//! A preset is a file like a model or a chain: it may be saved in any folder, and loads from any.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::block_types::type_label;
use crate::chain::{Chain, Node, NodeKind, Processor};
use crate::impulse::ImpulseResponseAsset;
use crate::kept_files::{read_unchanged, safe_name};
use crate::model::{Admission, CHAIN_SAMPLE_RATE, Consents, ModelAsset, ModelInfo, decimal};
use crate::parameters::Parameters;
use crate::project::{self, ProjectError, file_name};
use crate::text::{fill, system_words, t};

/// The extension of a preset file.
pub const EXTENSION: &str = "namplivi-preset";
/// The format this application writes. It reads the one before too, whose
/// [`project::RAW_OUTPUT_CHOSEN`] said whether the user chose Raw.
pub const VERSION: i64 = 2;
const PREVIOUS: i64 = 1;
/// A larger file is refused before it is parsed: a preset holds one block.
pub const MAX_BYTES: usize = 1024 * 1024;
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

/// Writes `preset` at `path`, in a folder made if missing, in place of the file there if there is
/// one: the caller asked first. Through a temporary file, so that no preset is ever seen half
/// written.
pub fn save(path: &Path, preset: &Preset) -> Result<(), PresetError> {
    let write = |e: std::io::Error| PresetError::Write(e.to_string());
    let path = std::path::absolute(path).map_err(write)?;
    let folder = path.parent().unwrap_or(Path::new(""));
    std::fs::create_dir_all(folder).map_err(write)?;
    let temporary = folder.join(format!(".{}.tmp", crate::chain::NodeId::new()));
    project::write_through(&temporary, &to_json(preset, folder), |temporary| {
        std::fs::rename(temporary, &path)
    })
    .map_err(write)
}

/// What the file dialogs show: the presets, or every file.
pub fn filter() -> String {
    t("Namplivi preset (*.namplivi-preset)|*.namplivi-preset|All files (*.*)|*.*")
}

/// The file name proposed for the preset of the block `name`.
pub fn proposed_file(name: &str) -> String {
    safe_name(&name.replace(['/', '\\'], "_"), EXTENSION)
}

/// Where a save under the name `path` writes: with the presets' extension, added after any other,
/// since the browser lists no file without it and a name may hold a point.
pub fn save_path(path: &Path) -> PathBuf {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
    {
        return path.to_path_buf();
    }
    let mut name = path.as_os_str().to_os_string();
    name.push(".");
    name.push(EXTENSION);
    PathBuf::from(name)
}

/// The name of the preset at `path`: its file's, without the extension.
pub fn name_of(path: &Path) -> String {
    path.file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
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
        Processor::Harmonizer => "Harmonizer",
    })
}

/// A preset file the browser listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetInfo {
    pub path: String,
    pub preset: Preset,
}

impl PresetInfo {
    /// What the preset at `path` says, read and validated in full. The model and the impulse
    /// response it names are not read: listing a folder of presets would be slow.
    pub fn read(path: &Path) -> Result<PresetInfo, PresetError> {
        Ok(PresetInfo {
            path: path.display().to_string(),
            preset: load(path)?,
        })
    }

    /// The details, one fact a line: the type of block, then the files the preset loads.
    pub fn details(&self) -> String {
        let model = self.preset.model.as_ref().map(|m| &m.path);
        let response = self.preset.impulse_response.as_ref().map(|r| &r.path);
        [
            Some(fill(
                &t("Block type: {0}"),
                &[&type_label(self.preset.processor)],
            )),
            model.map(|path| fill(&t("Model: {0}"), &[file_name(path)])),
            response.map(|path| fill(&t("Impulse response: {0}"), &[file_name(path)])),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n")
    }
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

/// A preset of the type `processor`, another than the selected block's.
pub fn other_type_text(processor: Processor) -> String {
    fill(
        &t("This preset is for a block of the type {0}: the chain is unchanged."),
        &[&type_label(processor)],
    )
}

/// A preset of a type of block the engine does not play adds nothing.
pub fn unplayable_text(processor: Processor) -> String {
    fill(
        &t("The audio engine cannot play a block of the type {0}: the chain is unchanged."),
        &[&type_label(processor)],
    )
}

/// A convolution preset whose impulse response is set aside adds nothing.
pub fn no_convolution_text() -> String {
    t(
        "The preset's impulse response is missing or has changed: a convolution block cannot play without one, and none was added.",
    )
}

#[cfg(test)]
mod tests;
