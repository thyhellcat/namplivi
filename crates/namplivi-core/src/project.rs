//! The project file: the chain, in a JSON document, and from version 8 on the models and impulse
//! responses it plays ([`container`]). Namplivi writes one version of it, reads that one and
//! those published before it, and refuses every other. The audio configuration belongs to the machine, not
//! to a project.
//!
//! The document alone also goes into an instance's state package and into the rescue, which hold no
//! file of it: [`to_value`] writes it, [`from_value`] reads it. [`load`] reads a project file's
//! document and leaves its files; [`open`] reads the whole.
//!
//! Reading validates all it reads before anything is returned: a damaged file never
//! replaces the open chain. Reading touches no audio device.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::chain::{Chain, Node, NodeId, NodeKind, Processor};
use crate::examples;
use crate::flush;
use crate::impulse::ImpulseResponseAsset;
use crate::kept_files::{KeptFiles, read_unchanged};
use crate::meter::told_apart;
use crate::model::{Consents, ModelAsset};
use crate::parameters::{self, Parameters};
use crate::paths::same_name;
use crate::state_package;
use crate::text::{fill, system_words, t};

mod container;
pub mod search;

pub use search::Missing;

/// The version this application writes.
pub const VERSION: i64 = 8;
/// The versions that open.
const READ: [i64; 4] = [5, 6, 7, VERSION];
/// Whether the user chose the block's output mode, Raw or Normalized.
pub(crate) const OUTPUT_MODE_CHOSEN: &str = "outputModeChosen";
/// What stood there before: whether the user chose Raw. Normalized chosen by hand was not told from
/// Normalized by default, so `false` says no more than that nothing is known to be chosen.
pub(crate) const RAW_OUTPUT_CHOSEN: &str = "rawOutputChosen";
/// The limits of a project's document, the files beside it aside: a larger one is refused before it
/// is parsed.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_NODES: usize = 4096;
pub const MAX_DEPTH: usize = 32;
/// The longest asset path a project file may hold, in UTF-16 units.
const MAX_PATH: usize = 32_760;
const NODE_FIELDS: [&str; 10] = [
    "id",
    "kind",
    "name",
    "bypassed",
    OUTPUT_MODE_CHOSEN,
    "children",
    "model",
    "processor",
    "parameters",
    "impulseResponse",
];
/// The fields of [`NODE_FIELDS`] that [`written_block`] writes.
pub(crate) const BLOCK_FIELDS: [&str; 5] = [
    OUTPUT_MODE_CHOSEN,
    "model",
    "processor",
    "parameters",
    "impulseResponse",
];

/// The project as a file holds it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Project {
    pub chain: Chain,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectError {
    /// The file could not be read: the system's error in full, for the log.
    Read(String),
    TooLarge,
    /// The chain to write exceeds what a file may hold.
    TooLargeToSave,
    /// A version before [`READ`]'s.
    TooOld,
    /// A version after [`VERSION`].
    LaterVersion,
    /// Not a project, or a damaged one: what was wrong, for the log.
    Damaged(String),
    /// A model or an impulse response the project holds is not the one it was saved with: its
    /// name.
    DamagedFile(String),
    /// A file the project holds could not be copied out of it: the system's error, for the log.
    Copy(String),
    /// The file could not be written: the system's error in full, for the log.
    Write(String),
}

impl ProjectError {
    /// What went wrong, for the user. A damaged file's details go to the log only.
    pub fn text(&self) -> String {
        match self {
            ProjectError::Read(error) => fill(
                &t("The file could not be read: {0}"),
                &[&system_words(error)],
            ),
            ProjectError::TooLarge => t("The chain's settings exceed the size limit of 8 MB."),
            ProjectError::TooLargeToSave => t(
                "The chain was not saved: its settings exceed the size limit of 8 MB. Remove some blocks, then try again.",
            ),
            ProjectError::TooOld => {
                t("This chain is too old: this version of Namplivi can no longer read it.")
            }
            ProjectError::LaterVersion => {
                t("This chain comes from a later version of Namplivi. Update Namplivi to open it.")
            }
            ProjectError::Damaged(_) => t("This file is damaged or is not a Namplivi chain."),
            ProjectError::DamagedFile(name) => fill(
                // TRANSLATORS: {0} is the file name of a model or of an impulse response.
                &t("This file is damaged: its copy of {0} has changed since it was saved."),
                &[name],
            ),
            ProjectError::Copy(error) => fill(
                &t(
                    "The models and impulse responses of this chain could not be copied to this computer: {0}",
                ),
                &[&system_words(error)],
            ),
            ProjectError::Write(error) => {
                fill(&t("The chain was not saved: {0}"), &[&system_words(error)])
            }
        }
    }
}

/// Why a project did not open, and that nothing changed.
pub fn refused_text(error: &ProjectError) -> String {
    fill(&t("Chain not opened. {0}"), &[&error.text()])
}

/// `reloading`: the sound plays, and the opened chain is being published in its place; the start
/// announcement follows, or the engine's refusal.
pub fn opened_text(reloading: bool) -> String {
    if reloading {
        t("Chain opened.")
    } else {
        t("Chain opened, without sound for now.")
    }
}

/// What the application says once Ctrl+N has emptied the chain, in any tab.
pub fn new_chain_text() -> String {
    t("New chain.")
}

pub fn saved_text(path: &Path) -> String {
    fill(&t("Chain saved: {0}."), &[&path.display().to_string()])
}

/// What a save says when the project does not hold every file its chain plays: those at `missing`
/// are no longer in their place, or hold something else.
pub fn saved_without_text(path: &Path, missing: &[String]) -> String {
    let names: Vec<&str> = missing.iter().map(|path| file_name(path)).collect();
    fill(
        // TRANSLATORS: {1} is the file names of models and impulse responses, separated by commas.
        &t(
            "Chain saved: {0}. These files are missing or have changed, so they were not saved with it: {1}.",
        ),
        &[&path.display().to_string(), &names.join(", ")],
    )
}

/// The file name of `path`, written by any system.
pub fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Asked before what would lose the changes: closing, opening another project.
pub fn unsaved_question() -> String {
    t("Save changes to the chain before continuing?")
}

/// The extension a project is saved with.
pub const EXTENSION: &str = "namplivi";

/// The open and save dialogs' filter, in wxWidgets' form.
pub fn filter() -> String {
    t("Namplivi chain (*.namplivi)|*.namplivi|All files (*.*)|*.*")
}

/// Whether a save of `path` writes elsewhere: a name without an extension.
pub fn needs_new_name(path: &Path) -> bool {
    path.extension().is_none()
}

/// Where a save of `path` writes: a name without an extension gets the project's; any other
/// extension is the user's choice.
pub fn save_path(path: &Path) -> PathBuf {
    if needs_new_name(path) {
        path.with_extension(EXTENSION)
    } else {
        path.to_path_buf()
    }
}

/// Asked before a save writes over `path`, a file the user did not name as such: the dialog's own
/// question was about the name typed.
pub fn replace_question(path: &Path) -> String {
    fill(
        &t("{0} already exists. Replace it?"),
        &[&path.display().to_string()],
    )
}

/// The project open, where it was opened from or saved to, and its state then: what tells
/// whether there are changes to protect.
#[derive(Clone, Debug, Default)]
pub struct Document {
    path: Option<PathBuf>,
    saved: Project,
    /// Changes restored from before an update: modified until the next save, whatever the chain
    /// holds.
    restored: bool,
}

impl Document {
    pub fn opened(path: PathBuf, project: Project) -> Document {
        Document {
            path: Some(path),
            saved: project,
            restored: false,
        }
    }

    /// Unsaved changes restored from before an update, attached to the project they came from,
    /// if any. Its file, read again, is what was saved last; one that cannot be read leaves nothing
    /// to compare with.
    pub fn restored(path: Option<PathBuf>) -> Document {
        let saved = path.as_deref().and_then(|path| load(path).ok());
        Document {
            path,
            saved: saved.unwrap_or_default(),
            restored: true,
        }
    }

    /// Where Ctrl+S writes; none until the project is saved or opened.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// The file a save rewrites without asking where. None before the first save; none either for a
    /// name without an extension, whose save goes elsewhere, for another chain made in place of the
    /// one saved, nor for an example of `chains`, the user's folder for chains.
    pub fn to_rewrite(&self, current: &Project, chains: &Path) -> Option<&Path> {
        self.path().filter(|path| {
            !needs_new_name(path)
                && !self.is_another_chain(current)
                && !examples::is_among(chains, path)
        })
    }

    /// Whether `current` differs from the last save or opening. A change undone is no change.
    pub fn is_modified(&self, current: &Project) -> bool {
        self.restored || *current != self.saved
    }

    /// Whether nothing of the last save or opening is left in `current`, no block, section or lane:
    /// a save would replace in its file a chain the user made another in place of. A chain saved
    /// empty has nothing to lose.
    pub fn is_another_chain(&self, current: &Project) -> bool {
        let saved = &self.saved.chain;
        !saved.is_empty()
            && saved
                .nodes()
                .iter()
                .all(|node| current.chain.node(node.id).is_none())
    }

    /// Whether losing `current` asks first: it is modified and holds a block, section or lane. An
    /// empty chain has nothing to lose, whatever its general volume; its file, if it has one, keeps
    /// what was saved.
    pub fn has_changes_to_protect(&self, current: &Project) -> bool {
        !current.chain.is_empty() && self.is_modified(current)
    }

    pub fn saved(&mut self, path: PathBuf, project: Project) {
        self.path = Some(path);
        self.saved = project;
        self.restored = false;
    }
}

/// Which kind of file a block plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AssetKind {
    Model,
    Response,
}

impl AssetKind {
    fn extension(self) -> &'static str {
        match self {
            AssetKind::Model => "nam",
            AssetKind::Response => "wav",
        }
    }
}

impl Project {
    /// The files its chain plays, each path and fingerprint once, in the chain's order.
    fn files(&self) -> Vec<(&str, &str)> {
        let mut seen = HashSet::new();
        self.chain
            .nodes()
            .into_iter()
            .flat_map(state_package::assets)
            .filter(|file| seen.insert(*file))
            .collect()
    }

    /// The files its chain plays whose fingerprint is not `found`, each content once with its
    /// blocks.
    fn without(&self, found: &dyn Fn(&str) -> bool) -> Vec<Missing> {
        let mut missing: Vec<Missing> = Vec::new();
        let mut blocks = self.chain.nodes();
        blocks.retain(|node| node.kind == NodeKind::Block);
        for &node in &blocks {
            let model = node
                .model
                .iter()
                .map(|m| (&m.path, &m.sha256, AssetKind::Model));
            let response = node.impulse_response.iter();
            let response = response.map(|r| (&r.path, &r.sha256, AssetKind::Response));
            for (path, sha256, kind) in model.chain(response) {
                if found(sha256) {
                    continue;
                }
                let at = missing
                    .iter()
                    .position(|m| m.sha256 == *sha256)
                    .unwrap_or_else(|| {
                        missing.push(Missing {
                            path: path.clone(),
                            sha256: sha256.clone(),
                            kind,
                            blocks: Vec::new(),
                        });
                        missing.len() - 1
                    });
                missing[at]
                    .blocks
                    .push(told_apart(node, &blocks, &self.chain));
            }
        }
        missing
    }

    /// The same project, each file its chain plays where `place` says, given its path, its
    /// fingerprint and its kind; `None` leaves it where it is.
    fn placed(self, place: &mut dyn FnMut(&str, &str, AssetKind) -> Option<String>) -> Project {
        fn visit(
            nodes: &mut [Node],
            place: &mut dyn FnMut(&str, &str, AssetKind) -> Option<String>,
        ) {
            for node in nodes {
                if let Some(model) = &mut node.model
                    && let Some(path) = place(&model.path, &model.sha256, AssetKind::Model)
                {
                    model.path = path;
                }
                if let Some(response) = &mut node.impulse_response
                    && let Some(path) = place(&response.path, &response.sha256, AssetKind::Response)
                {
                    response.path = path;
                }
                visit(&mut node.children, place);
            }
        }
        let mut roots = self.chain.roots().to_vec();
        visit(&mut roots, place);
        match Chain::new(roots) {
            Ok(chain) => Project {
                chain: chain.with_volume(self.chain.volume()),
            },
            // Where a file is changes nothing a chain is validated on.
            Err(_) => self,
        }
    }

    /// The same project once files have moved: `now` gives where each path is now.
    pub(crate) fn follow(self, now: &dyn Fn(&Path) -> PathBuf) -> Project {
        self.placed(&mut |path, _, _| {
            let moved = now(Path::new(path));
            (moved != Path::new(path)).then(|| moved.display().to_string())
        })
    }

    /// The models of unknown rate this project plays at a rate its user has not agreed to: the path,
    /// the fingerprint and the rate of each content, once. A project keeps the rate its author
    /// agreed to, never the agreement: it is asked of each user.
    pub fn rates_to_agree(&self, consents: &Consents) -> Vec<(String, String, u32)> {
        let mut seen = HashSet::new();
        self.chain
            .nodes()
            .into_iter()
            .filter_map(|node| node.model.as_ref())
            .filter_map(|model| Some((model, model.assumed_sample_rate?)))
            .filter(|(model, rate)| !consents.has(&model.sha256, *rate))
            .filter(|(model, rate)| seen.insert((&model.sha256, *rate)))
            .map(|(model, rate)| (model.path.clone(), model.sha256.clone(), rate))
            .collect()
    }
}

/// Reads a project's document from `bytes`; relative asset paths are taken from `folder`, the
/// project's.
pub fn parse(bytes: &[u8], folder: &Path) -> Result<Project, ProjectError> {
    if bytes.len() > MAX_BYTES {
        return Err(ProjectError::TooLarge);
    }
    let root: Value = serde_json::from_slice(bytes).map_err(|e| damaged(e.to_string()))?;
    from_value(&root, folder)
}

/// Reads a project from its JSON document, validated in full; relative asset paths are taken
/// from `folder`.
pub(crate) fn from_value(root: &Value, folder: &Path) -> Result<Project, ProjectError> {
    // The version before the other properties: which ones a project holds depends on it.
    let map = root
        .as_object()
        .filter(|map| map.contains_key("version"))
        .ok_or_else(|| damaged("no version"))?;
    let version = integer(map, "version")?;
    if version > VERSION {
        return Err(ProjectError::LaterVersion);
    }
    if !READ.contains(&version) {
        return Err(ProjectError::TooOld);
    }
    // The chain had no volume before version 8.
    let with_volume = version >= 8;
    let properties = ["version", "board", "volumeDb"];
    let root = object(root, &properties[..if with_volume { 3 } else { 2 }])?;
    let volume = if with_volume {
        number(&root["volumeDb"], "volumeDb")?
    } else {
        parameters::VOLUME.default
    };
    if !parameters::VOLUME.is_valid(volume) {
        return Err(damaged(format!("volumeDb = {volume}")));
    }
    let board = object(&root["board"], &["roots"])?;
    let mut count = 0;
    let roots = nodes(&board["roots"], folder, version, 1, &mut count)?;
    let chain = Chain::new(roots)
        .map_err(|e| damaged(format!("{e:?}")))?
        .with_volume(volume);
    Ok(Project { chain })
}

/// Reads and validates the document of the project at `path`, without the models and impulse
/// responses the file holds, which are neither read nor checked: the paths are those its document
/// gives, found from its folder, whether anything is there or not.
pub fn load(path: &Path) -> Result<Project, ProjectError> {
    document_of(path).map(|(project, _, _)| project)
}

/// As [`load`], with the fingerprints of the models and impulse responses the file says it holds.
pub(crate) fn describe(path: &Path) -> Result<(Project, HashSet<String>), ProjectError> {
    let (project, head, _) = document_of(path)?;
    Ok((project, head.files.into_iter().map(|f| f.sha256).collect()))
}

/// The document of the project at `path`, the rest of its head, and the file, open.
fn document_of(path: &Path) -> Result<(Project, container::Head, std::fs::File), ProjectError> {
    let read = |e: std::io::Error| ProjectError::Read(e.to_string());
    let path = std::path::absolute(path).map_err(read)?;
    let mut file = std::fs::File::open(&path).map_err(read)?;
    let head = container::head(&mut file)?;
    let project = parse(&head.document, path.parent().unwrap_or(Path::new("")))?;
    Ok((project, head, file))
}

/// A project read in full, and the files its chain plays that are nowhere it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    pub project: Project,
    /// Each content once. [`search::find`] may find them elsewhere; one that stays here fails once
    /// the sound starts.
    pub missing: Vec<Missing>,
}

/// Reads and validates the whole project at `path`, the files it holds included, then gives each
/// file its chain plays a place on this computer: its own path while it still has the right
/// fingerprint there; otherwise the project's copy, put among `kept`, or the one already there. One
/// that is nowhere keeps its path and is told missing.
pub fn open(path: &Path, kept: &KeptFiles) -> Result<Opened, ProjectError> {
    let (project, head, mut file) = document_of(path)?;
    let names: HashMap<&str, &str> = project
        .files()
        .into_iter()
        .map(|(path, sha256)| (sha256, path))
        .collect();
    if let Some(stray) = head.files.iter().find(|f| !names.contains_key(&*f.sha256)) {
        return Err(damaged(format!("file {} of no block", stray.sha256)));
    }
    if let Some(sha256) = container::check(&head, &mut file)? {
        return Err(ProjectError::DamagedFile(file_name(names[&*sha256]).into()));
    }
    drop(file);
    let held = head.files.into_iter().map(|f| f.sha256).collect();
    place(project, &held, path, kept)
}

/// Gives each file the chain of `project` plays a place on this computer, as [`open`] does, for a
/// chain that comes from no project file. `source`: the project file it was opened from or saved
/// to, if any, which may hold them.
pub fn settle(
    project: Project,
    source: Option<&Path>,
    kept: &KeptFiles,
) -> Result<Opened, ProjectError> {
    let source = source.unwrap_or(Path::new(""));
    let held = document_of(source)
        .map(|(_, head, _)| head.files.into_iter().map(|f| f.sha256).collect())
        .unwrap_or_default();
    place(project, &held, source, kept)
}

/// `held`: the fingerprints of what the project file at `path` holds.
fn place(
    project: Project,
    held: &HashSet<String>,
    path: &Path,
    kept: &KeptFiles,
) -> Result<Opened, ProjectError> {
    // Where each content is, whichever block names the place.
    let mut places: HashMap<String, PathBuf> = HashMap::new();
    let mut gone: HashMap<(String, String), AssetKind> = HashMap::new();
    let mut read = HashSet::new();
    let project = project.placed(&mut |named, sha256, kind| {
        if read.insert((named.to_string(), sha256.to_string())) {
            if read_unchanged(Path::new(named), sha256).is_some() {
                places.insert(sha256.into(), named.into());
            } else {
                gone.insert((named.into(), sha256.into()), kind);
            }
        }
        None
    });
    for ((named, sha256), kind) in &gone {
        if places.contains_key(sha256) {
            continue;
        }
        let copy = if held.contains(sha256) {
            kept.keep(sha256, named, kind.extension(), || {
                container::content(path, sha256)
            })
            .map(Some)
            .map_err(|error| ProjectError::Copy(error.to_string()))?
        } else {
            kept.place(sha256)
        };
        if let Some(copy) = copy {
            places.insert(sha256.clone(), copy);
        }
    }
    let project = project.placed(&mut |named, sha256, _| {
        gone.get(&(named.to_string(), sha256.to_string()))?;
        Some(places.get(sha256)?.display().to_string())
    });
    let missing = project.without(&|sha256| places.contains_key(sha256));
    Ok(Opened { project, missing })
}

/// The content of the file of fingerprint `sha256` that the project at `path` holds, if it does.
pub fn held_content(path: &Path, sha256: &str) -> Option<Vec<u8>> {
    container::content(path, sha256)
}

/// Writes the project at `path` with the files its chain plays, through a temporary file beside it,
/// then keeps the previous save, if any, as `<name>.bak`. A file that already holds exactly this is
/// left as it is, and the `.bak` with it: it still holds the version before the last change. A
/// failure leaves the previous save where it was.
///
/// Each file is taken from its path while it still has the right fingerprint there, otherwise from
/// the save being replaced, otherwise from `elsewhere`, given the fingerprint. One found nowhere
/// stops nothing: the project keeps its path and its settings, and its path is returned.
pub fn save(
    path: &Path,
    project: &Project,
    elsewhere: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<Vec<String>, ProjectError> {
    let write = |e: std::io::Error| ProjectError::Write(e.to_string());
    let path = std::path::absolute(path).map_err(write)?;
    let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(ProjectError::Write(path.display().to_string()));
    };
    let document = to_json(project, folder);
    if document.len() > MAX_BYTES {
        return Err(ProjectError::TooLargeToSave);
    }
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut missing: Vec<(&str, &str)> = Vec::new();
    for (asset, sha256) in project.files() {
        if files.iter().any(|(held, _)| held == sha256) {
            continue;
        }
        let content = read_unchanged(Path::new(asset), sha256)
            .or_else(|| container::content(&path, sha256))
            .or_else(|| elsewhere(sha256));
        match content {
            Some(content) => files.push((sha256.to_string(), content)),
            None => missing.push((asset, sha256)),
        }
    }
    // A content can be gone from one path and found at another.
    missing.retain(|(_, sha256)| !files.iter().any(|(held, _)| held == sha256));
    let missing = missing.iter().map(|(path, _)| path.to_string()).collect();
    let bytes = container::write(&document, &files);
    if holds(&path, &bytes) {
        return Ok(missing);
    }
    let name = name.to_string_lossy();
    let temporary = folder.join(format!(".{name}.{}.tmp", NodeId::new()));
    write_through(&temporary, &bytes, |temporary| {
        if path.exists() {
            let backup = folder.join(format!("{name}.bak"));
            std::fs::rename(&path, &backup)?;
            if let Err(error) = std::fs::rename(temporary, &path) {
                let _ = std::fs::rename(&backup, &path);
                return Err(error);
            }
            Ok(())
        } else {
            std::fs::rename(temporary, &path)
        }
    })
    .map_err(write)?;
    Ok(missing)
}

/// Whether the file at `path` holds exactly `bytes`: not when it is missing or cannot be read.
pub(crate) fn holds(path: &Path, bytes: &[u8]) -> bool {
    std::fs::metadata(path).is_ok_and(|found| found.len() == bytes.len() as u64)
        && std::fs::read(path).is_ok_and(|found| found == bytes)
}

/// Writes `bytes` into `temporary`, a file it creates, and onto the disk before `place` moves it
/// where it belongs: no file is ever seen half written. On a failure, `temporary` is removed.
pub(crate) fn write_through(
    temporary: &Path,
    bytes: &[u8],
    place: impl FnOnce(&Path) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let result = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(temporary)?;
        file.write_all(bytes)?;
        flush::to_disk(&file)?;
        drop(file);
        place(temporary)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(temporary);
    }
    result
}

/// The project's document as [`VERSION`] writes it, indented; asset paths on the same drive as `folder`
/// are written relative to it, so that a project and its models can move together.
pub fn to_json(project: &Project, folder: &Path) -> Vec<u8> {
    let document = to_value(project, Some(folder));
    let mut bytes = serde_json::to_vec_pretty(&document).expect("a JSON value always writes");
    bytes.push(b'\n');
    bytes
}

/// The project's JSON document; asset paths relative to `folder` as [`to_json`] writes them, or
/// whole without a folder.
pub(crate) fn to_value(project: &Project, folder: Option<&Path>) -> Value {
    json!({
        "version": VERSION,
        "volumeDb": written_number(project.chain.volume()),
        "board": { "roots": written_nodes(project.chain.roots(), folder) },
    })
}

fn written_nodes(nodes: &[Node], folder: Option<&Path>) -> Value {
    Value::Array(nodes.iter().map(|n| written_node(n, folder)).collect())
}

fn written_node(node: &Node, folder: Option<&Path>) -> Value {
    let mut map = Map::new();
    map.insert("id".into(), json!(node.id.to_string()));
    map.insert(
        "kind".into(),
        json!(match node.kind {
            NodeKind::Block => "block",
            NodeKind::Section => "split",
            NodeKind::Lane => "lane",
        }),
    );
    map.insert("name".into(), json!(node.name));
    map.insert("bypassed".into(), json!(node.bypassed));
    map.insert("children".into(), written_nodes(&node.children, folder));
    map.extend(written_block(node, folder));
    Value::Object(map)
}

/// What a block's sound depends on, as a project writes it and a preset too: its processor, its
/// settings by stable identifier, its model and its impulse response, and whether the user chose its
/// output mode.
pub(crate) fn written_block(node: &Node, folder: Option<&Path>) -> Map<String, Value> {
    let values: Map<String, Value> = node
        .parameters
        .iter()
        .map(|(id, value)| (id.to_string(), written_number(value)))
        .collect();
    let model = node.model.as_ref().map(|m| {
        json!({
            "path": written_path(&m.path, folder),
            "sha256": m.sha256,
            "assumedSampleRate": m.assumed_sample_rate,
            "submodel": m.submodel,
        })
    });
    let impulse_response = node.impulse_response.as_ref().map(|ir| {
        json!({
            "path": written_path(&ir.path, folder),
            "sha256": ir.sha256,
            "sampleRate": ir.sample_rate,
            "channels": ir.channels,
            "frames": ir.frames,
            "cabinet": ir.cabinet,
        })
    });
    let mut map = Map::new();
    map.insert(OUTPUT_MODE_CHOSEN.into(), json!(node.output_mode_chosen));
    map.insert("processor".into(), json!(node.processor.key()));
    map.insert("parameters".into(), Value::Object(values));
    map.insert("model".into(), json!(model));
    map.insert("impulseResponse".into(), json!(impulse_response));
    map
}

/// A whole value without a fraction, written as an integer.
fn written_number(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 2f64.powi(53) {
        json!(value as i64)
    } else {
        json!(value)
    }
}

fn written_path(path: &str, folder: Option<&Path>) -> String {
    folder.map_or_else(|| path.to_string(), |folder| relative(path, folder))
}

/// `path` relative to `folder` when both are on the same drive, with `..` steps where they
/// part; the whole path otherwise.
fn relative(path: &str, folder: &Path) -> String {
    let path = Path::new(path);
    let same = |(a, b): &(&Component, &Component)| same_name(a.as_os_str(), b.as_os_str());
    let mine: Vec<Component> = path.components().collect();
    let folder = normalized(folder);
    let base: Vec<Component> = folder.components().collect();
    let anchored = |c: &[Component]| {
        c.iter()
            .take_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir))
            .count()
    };
    let roots = anchored(&mine);
    if roots == 0
        || roots != anchored(&base)
        || !mine[..roots].iter().zip(&base).all(|pair| same(&pair))
    {
        return path.display().to_string();
    }
    let common = mine.iter().zip(&base).take_while(same).count();
    // Joined by slashes on every system: a file written on one opens on the other, where a slash
    // also separates folders, and a backslash a Mac name holds stays in that name.
    let ups = std::iter::repeat_n(String::from(".."), base.len() - common);
    let steps = mine[common..]
        .iter()
        .map(|c| c.as_os_str().to_string_lossy().into_owned());
    ups.chain(steps).collect::<Vec<_>>().join("/")
}

fn damaged(reason: impl Into<String>) -> ProjectError {
    ProjectError::Damaged(reason.into())
}

/// `value` as an object with exactly `fields`: an unknown or missing property is refused.
pub(crate) fn object<'a>(
    value: &'a Value,
    fields: &[&str],
) -> Result<&'a Map<String, Value>, ProjectError> {
    let map = value
        .as_object()
        .ok_or_else(|| damaged("expected an object"))?;
    if let Some(unknown) = map.keys().find(|k| !fields.contains(&k.as_str())) {
        return Err(damaged(format!("unknown property {unknown:?}")));
    }
    if let Some(missing) = fields.iter().find(|f| !map.contains_key(**f)) {
        return Err(damaged(format!("missing property {missing:?}")));
    }
    Ok(map)
}

fn text<'a>(map: &'a Map<String, Value>, key: &str) -> Result<&'a str, ProjectError> {
    map[key]
        .as_str()
        .ok_or_else(|| damaged(format!("{key}: expected a string")))
}

fn boolean(map: &Map<String, Value>, key: &str) -> Result<bool, ProjectError> {
    map[key]
        .as_bool()
        .ok_or_else(|| damaged(format!("{key}: expected true or false")))
}

fn number(value: &Value, key: &str) -> Result<f64, ProjectError> {
    value
        .as_f64()
        .filter(|n| n.is_finite())
        .ok_or_else(|| damaged(format!("{key}: expected a number")))
}

/// A whole number, written with or without a fraction of zero.
pub(crate) fn integer(map: &Map<String, Value>, key: &str) -> Result<i64, ProjectError> {
    let value = &map[key];
    if let Some(n) = value.as_i64() {
        return Ok(n);
    }
    let n = number(value, key)?;
    if n.fract() == 0.0 && n.abs() < 2f64.powi(53) {
        Ok(n as i64)
    } else {
        Err(damaged(format!("{key}: expected a whole number")))
    }
}

fn bounded<T: TryFrom<i64>>(map: &Map<String, Value>, key: &str) -> Result<T, ProjectError> {
    T::try_from(integer(map, key)?).map_err(|_| damaged(format!("{key}: out of range")))
}

/// `null`, or what `read` makes of the value.
fn optional<T>(
    value: &Value,
    read: impl FnOnce(&Value) -> Result<T, ProjectError>,
) -> Result<Option<T>, ProjectError> {
    if value.is_null() {
        Ok(None)
    } else {
        read(value).map(Some)
    }
}

fn nodes(
    value: &Value,
    folder: &Path,
    version: i64,
    depth: usize,
    count: &mut usize,
) -> Result<Vec<Node>, ProjectError> {
    let array = value
        .as_array()
        .ok_or_else(|| damaged("expected an array of nodes"))?;
    array
        .iter()
        .map(|item| {
            *count += 1;
            if *count > MAX_NODES || depth > MAX_DEPTH {
                return Err(damaged("node limits exceeded"));
            }
            node(item, folder, version, depth, count)
        })
        .collect()
}

fn node(
    value: &Value,
    folder: &Path,
    version: i64,
    depth: usize,
    count: &mut usize,
) -> Result<Node, ProjectError> {
    let chosen = match version {
        5 => None,
        6 => Some(RAW_OUTPUT_CHOSEN),
        _ => Some(OUTPUT_MODE_CHOSEN),
    };
    let map = object(value, &fields(&NODE_FIELDS, chosen))?;
    let id = identity(text(map, "id")?)?;
    let kind = match text(map, "kind")? {
        "block" => NodeKind::Block,
        "split" => NodeKind::Section,
        "lane" => NodeKind::Lane,
        other => return Err(damaged(format!("unknown node kind {other:?}"))),
    };
    let mut node = Node {
        id,
        kind,
        name: text(map, "name")?.to_string(),
        bypassed: boolean(map, "bypassed")?,
        children: nodes(&map["children"], folder, version, depth + 1, count)?,
        ..Node::block("")
    };
    read_block(map, &mut node, folder, chosen)?;
    if version < 8 {
        keep_inversions(&mut node);
    }
    Ok(node)
}

/// Before version 8, a section aligned none of what its models do to the sound: a lane inverted by
/// hand, often to cure a hollow sum, would be corrected twice. Its section keeps the sound it had.
/// The plugin does the same to the plan of such a project (`plugin/state_package.cpp`).
fn keep_inversions(node: &mut Node) {
    let inverted = |lane: &Node| {
        parameters::find(lane, parameters::INVERT)
            .is_some_and(|invert| lane.parameters.value(invert) != 0.0)
    };
    if node.kind == NodeKind::Section
        && node.children.iter().any(inverted)
        && let Some(compensate) = parameters::find(node, parameters::COMPENSATE)
    {
        node.parameters.set(compensate, 0.0);
    }
}

/// `current`, the fields this version writes, as an earlier one had them: `chosen` stands for
/// whether the user chose the output mode, `None` when it was not written.
pub(crate) fn fields<'a>(current: &[&'a str], chosen: Option<&'a str>) -> Vec<&'a str> {
    let others = current.iter().copied().filter(|f| *f != OUTPUT_MODE_CHOSEN);
    others.chain(chosen).collect()
}

/// Reads into `node` the fields [`written_block`] writes, whether the output mode was chosen under
/// the key `chosen`, not chosen without one: the processor first, since the settings a node holds
/// follow it.
pub(crate) fn read_block(
    map: &Map<String, Value>,
    node: &mut Node,
    folder: &Path,
    chosen: Option<&str>,
) -> Result<(), ProjectError> {
    let key = text(map, "processor")?;
    node.processor =
        Processor::from_key(key).ok_or_else(|| damaged(format!("unknown processor {key:?}")))?;
    node.model = optional(&map["model"], |v| model(v, folder))?;
    node.impulse_response = optional(&map["impulseResponse"], |v| impulse_response(v, folder))?;
    node.output_mode_chosen = match chosen {
        Some(key) => boolean(map, key)?,
        None => false,
    };
    node.parameters = Parameters::default();
    let values = map["parameters"]
        .as_object()
        .ok_or_else(|| damaged("parameters: expected an object"))?;
    for (key, value) in values {
        let value = number(value, key)?;
        let descriptor = parameters::find(node, key)
            .filter(|d| d.is_valid(value))
            .ok_or_else(|| damaged(format!("parameter {key:?} = {value}")))?;
        node.parameters.set(descriptor, value);
    }
    parameters::settle(node);
    Ok(())
}

/// A GUID in its `D` form: 8-4-4-4-12 hexadecimal digits.
fn identity(text: &str) -> Result<NodeId, ProjectError> {
    let groups: Vec<&str> = text.split('-').collect();
    let shaped = groups.iter().map(|g| g.len()).eq([8, 4, 4, 4, 12])
        && groups
            .iter()
            .all(|g| g.chars().all(|c| c.is_ascii_hexdigit()));
    shaped
        .then(|| u128::from_str_radix(&groups.concat(), 16).ok())
        .flatten()
        .and_then(NodeId::from_value)
        .ok_or_else(|| damaged(format!("invalid node identity {text:?}")))
}

fn sha256(map: &Map<String, Value>) -> Result<String, ProjectError> {
    let digest = text(map, "sha256")?;
    if digest.len() == 64 && digest.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(digest.to_ascii_lowercase())
    } else {
        Err(damaged("sha256: expected 64 hexadecimal digits"))
    }
}

fn model(value: &Value, folder: &Path) -> Result<ModelAsset, ProjectError> {
    let map = object(value, &["path", "sha256", "assumedSampleRate", "submodel"])?;
    let assumed_sample_rate = optional(&map["assumedSampleRate"], |v| {
        let rate = number(v, "assumedSampleRate")?;
        let valid = rate.fract() == 0.0 && (8_000.0..=192_000.0).contains(&rate);
        valid
            .then_some(rate as u32)
            .ok_or_else(|| damaged("assumedSampleRate: out of range"))
    })?;
    let submodel = optional(&map["submodel"], |_| bounded::<u8>(map, "submodel"))?;
    if submodel.is_some_and(|size| size >= 16) {
        return Err(damaged("submodel: out of range"));
    }
    Ok(ModelAsset {
        path: resolve(text(map, "path")?, folder)?,
        sha256: sha256(map)?,
        assumed_sample_rate,
        submodel,
    })
}

fn impulse_response(value: &Value, folder: &Path) -> Result<ImpulseResponseAsset, ProjectError> {
    let map = object(
        value,
        &[
            "path",
            "sha256",
            "sampleRate",
            "channels",
            "frames",
            "cabinet",
        ],
    )?;
    let sample_rate: u32 = bounded(map, "sampleRate")?;
    let channels: u32 = bounded(map, "channels")?;
    let frames: u32 = bounded(map, "frames")?;
    if !crate::impulse::admitted(sample_rate, channels, frames) {
        return Err(damaged("impulse response: out of range"));
    }
    let cabinet = map
        .get("cabinet")
        .and_then(Value::as_bool)
        .ok_or_else(|| damaged("impulse response: cabinet"))?;
    Ok(ImpulseResponseAsset {
        path: resolve(text(map, "path")?, folder)?,
        sha256: sha256(map)?,
        sample_rate,
        channels,
        frames,
        cabinet,
    })
}

/// An asset's path as the file writes it, made whole against the project's folder. A path whose
/// meaning hangs on the current drive or folder ("\models\a.nam", "C:a.nam") is refused.
fn resolve(written: &str, folder: &Path) -> Result<String, ProjectError> {
    if written.trim().is_empty()
        || written.encode_utf16().count() > MAX_PATH
        || written.contains('\0')
    {
        return Err(damaged("invalid asset path"));
    }
    let path = Path::new(written);
    if !path.is_absolute()
        && (path.has_root() || matches!(path.components().next(), Some(Component::Prefix(_))))
    {
        return Err(damaged(format!("ambiguous asset path {written:?}")));
    }
    Ok(normalized(&folder.join(path)).display().to_string())
}

/// `path` without its `.` and `..` steps; `..` never climbs above the root.
fn normalized(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !matches!(
                    out.components().next_back(),
                    Some(Component::RootDir | Component::Prefix(_)) | None
                ) {
                    out.pop();
                }
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod files_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::{NodeId, NodeKind};
    use crate::session::{ParameterAddress, Session};
    use std::path::PathBuf;

    const PROJECT: &[u8] = include_bytes!("../tests/fixtures/project.json");

    fn folder() -> PathBuf {
        std::env::temp_dir().join("namplivi-project-tests")
    }

    fn id(text: &str) -> NodeId {
        NodeId::from_value(u128::from_str_radix(&text.replace('-', ""), 16).unwrap()).unwrap()
    }

    #[test]
    fn a_delays_loop_model_and_settings_are_saved_and_opened_again() {
        let mut echo = Node::block_of(crate::chain::Processor::Delay, "echo");
        let cut = parameters::find(&echo, parameters::DELAY_HIGH_CUT).unwrap();
        echo.parameters.set(cut, 3000.0);
        echo.model = Some(crate::model::ModelAsset {
            path: folder()
                .join("models")
                .join("Tape.nam")
                .display()
                .to_string(),
            sha256: "3".repeat(64),
            assumed_sample_rate: None,
            submodel: None,
        });
        let project = Project {
            chain: Chain::new(vec![echo]).unwrap(),
        };
        let written = to_json(&project, &folder());
        let text = String::from_utf8(written.clone()).unwrap();
        assert!(
            text.contains(r#""models/Tape.nam""#),
            "the loop model's path written relative, with /: {text}"
        );
        let reread = parse(&written, &folder()).unwrap();
        assert_eq!(reread, project);
        assert_eq!(
            reread.chain.roots()[0].processor,
            crate::chain::Processor::Delay
        );
    }

    #[test]
    fn a_project_opens_as_it_was_written() {
        let project = parse(PROJECT, &folder()).expect("the project opens");
        let roots = project.chain.roots();
        assert_eq!(roots.len(), 2);

        let amp = &roots[0];
        assert_eq!(amp.id, id("2f1c6a0e-8b7d-4c3a-9e21-5d4f6a7b8c90"));
        assert_eq!(amp.id.to_string(), "2f1c6a0e-8b7d-4c3a-9e21-5d4f6a7b8c90");
        assert_eq!(amp.kind, NodeKind::Block);
        assert_eq!(amp.name, "Ampli été");
        assert!(!amp.bypassed);
        let model = amp.model.as_ref().expect("a model");
        assert_eq!(
            PathBuf::from(&model.path),
            folder().join("models").join("Clean amp.nam")
        );
        assert_eq!(
            model.sha256,
            "ae92a8f3a2f243debfa070f38dc9651677b2694839be50747bc16174f3e97678"
        );
        assert_eq!(model.assumed_sample_rate, None);
        assert_eq!(model.submodel, Some(1));
        let ir = amp.impulse_response.as_ref().expect("an impulse response");
        assert_eq!(
            PathBuf::from(&ir.path),
            folder().join("ir").join("Cab 4x12.wav")
        );
        assert_eq!((ir.sample_rate, ir.channels, ir.frames), (48_000, 1, 4096));
        let gain = parameters::find(amp, parameters::GAIN).unwrap();
        let mode = parameters::find(amp, parameters::OUTPUT_MODE).unwrap();
        assert_eq!(amp.parameters.value(gain), -6.5);
        assert_eq!(amp.parameters.value(mode), parameters::NORMALIZED);
        assert_eq!(amp.parameters.iter().count(), 2);

        let section = &roots[1];
        assert_eq!(section.kind, NodeKind::Section);
        assert_eq!(section.name, "Parallèle");
        let right = &section.children[0];
        assert_eq!(right.kind, NodeKind::Lane);
        assert_eq!(right.name, "droite");
        assert!(right.bypassed);
        let lead = &right.children[0];
        assert_eq!(lead.id, id("631e079a-8992-43de-aa20-25049ccad6b1"));
        assert!(lead.bypassed);
        let model = lead.model.as_ref().unwrap();
        let lead_path = if cfg!(windows) {
            PathBuf::from(r"D:\Tones\Lead.nam")
        } else {
            folder().join(r"D:\Tones\Lead.nam")
        };
        assert_eq!(PathBuf::from(&model.path), lead_path);
        assert_eq!(model.assumed_sample_rate, Some(48_000));
        assert_eq!(model.submodel, None);
        assert!(section.children[1].children.is_empty());
    }

    #[test]
    fn a_project_of_version_6_keeps_a_raw_chosen_by_hand_and_takes_no_other_mode_as_chosen() {
        let older = |chosen: &str| {
            let text = std::str::from_utf8(PROJECT)
                .unwrap()
                .replacen("\"version\": 7", "\"version\": 6", 1)
                .replace("outputModeChosen", "rawOutputChosen")
                .replacen(
                    "\"rawOutputChosen\": false",
                    &format!("\"rawOutputChosen\": {chosen}"),
                    1,
                );
            parse(text.as_bytes(), &folder()).expect("the project opens")
        };
        // The block's mode in the file is Normalized: nothing says who chose it.
        let project = older("false");
        let amp = &project.chain.roots()[0];
        assert_eq!(
            setting(amp, parameters::OUTPUT_MODE),
            parameters::NORMALIZED
        );
        assert!(!amp.output_mode_chosen);
        let chosen = older("true");
        assert!(chosen.chain.roots()[0].output_mode_chosen);
        // Saved again, in this version.
        let written = to_json(&chosen, &folder());
        let document: Value = serde_json::from_slice(&written).unwrap();
        assert_eq!(document["version"], 8);
        assert_eq!(document["board"]["roots"][0]["outputModeChosen"], true);
        assert_eq!(parse(&written, &folder()).unwrap(), chosen);
        // Neither version takes the other's key.
        let mixed = edited("\"version\": 7", "\"version\": 6");
        assert!(matches!(
            parse(&mixed, &folder()),
            Err(ProjectError::Damaged(_))
        ));
    }

    #[test]
    fn a_project_of_version_5_opens_without_an_output_mode_chosen() {
        let text = std::str::from_utf8(PROJECT)
            .unwrap()
            .replacen("\"version\": 7", "\"version\": 5", 1)
            .replace("\"outputModeChosen\": false,", "");
        let project = parse(text.as_bytes(), &folder()).expect("the project opens");
        assert!(!project.chain.roots()[0].output_mode_chosen);
        let reread = parse(&to_json(&project, &folder()), &folder()).unwrap();
        assert_eq!(reread, project);
        // A missing field is still refused in the current version.
        let missing = edited("\"outputModeChosen\": false,", "");
        assert!(matches!(
            parse(&missing, &folder()),
            Err(ProjectError::Damaged(_))
        ));
    }

    #[test]
    fn a_section_with_a_lane_inverted_by_hand_opens_unaligned_from_a_version_before_8() {
        let invert = |lane: &mut Node| {
            let descriptor = parameters::find(lane, parameters::INVERT).unwrap();
            lane.parameters.set(descriptor, 1.0);
        };
        let lanes = || vec![Node::lane("a", vec![]), Node::lane("b", vec![])];
        let plain = Node::section("plain", lanes());
        let mut lanes = lanes();
        invert(&mut lanes[1]);
        let project = Project {
            chain: Chain::new(vec![plain, Node::section("inverted", lanes)]).unwrap(),
        };
        let current = String::from_utf8(to_json(&project, &folder())).unwrap();
        assert_eq!(parse(current.as_bytes(), &folder()).unwrap(), project);
        for version in [5, 6, 7] {
            let text = current.replacen("\"version\": 8", &format!("\"version\": {version}"), 1);
            let text = without_volume(&text);
            let text = match version {
                5 => text.replace("\"outputModeChosen\": false,", ""),
                6 => text.replace("outputModeChosen", "rawOutputChosen"),
                _ => text,
            };
            let opened = parse(text.as_bytes(), &folder()).unwrap();
            let boxes: Vec<f64> = opened
                .chain
                .roots()
                .iter()
                .map(|section| setting(section, parameters::COMPENSATE))
                .collect();
            assert_eq!(boxes, [1.0, 0.0], "version {version}");
            let lane = &opened.chain.roots()[1].children[1];
            assert_eq!(setting(lane, parameters::INVERT), 1.0);
            // Saved, it stays so.
            let saved = parse(&to_json(&opened, &folder()), &folder()).unwrap();
            assert_eq!(saved, opened);
        }
    }

    #[test]
    fn a_band_and_an_output_mode_chosen_by_hand_are_written_and_read_back() {
        let mut amp = Node::block("amp");
        let off = Node {
            output_mode_chosen: true,
            ..Node::block("clean")
        };
        let bass = parameters::find(&amp, parameters::TONE_BASS).unwrap();
        amp.parameters.set(bass, 7.5);
        let project = Project {
            chain: Chain::new(vec![amp, off, Node::block("fresh")]).unwrap(),
        };
        let written = to_json(&project, &folder());
        let reread = parse(&written, &folder()).unwrap();
        assert_eq!(reread, project);
        let roots = reread.chain.roots();
        assert_eq!(setting(&roots[0], parameters::TONE_BASS), 7.5);
        assert_eq!(setting(&roots[2], parameters::TONE_BASS), 5.0);
        assert!(roots[1].output_mode_chosen);
        let document: Value = serde_json::from_slice(&written).unwrap();
        assert_eq!(document["board"]["roots"][1]["outputModeChosen"], true);
    }

    #[test]
    fn normalized_chosen_by_hand_for_a_pedal_survives_saving_then_a_change_of_model() {
        let mut session = Session::new(Chain::empty());
        let pedal = session.add("ts9").unwrap();
        let asset = |file: &str| ModelAsset {
            path: folder().join(file).display().to_string(),
            sha256: "0".repeat(64),
            assumed_sample_rate: None,
            submodel: None,
        };
        assert!(session.set_model(pedal, asset("ts9.nam"), Some("pedal")));
        let mode = ParameterAddress {
            node: pedal,
            id: parameters::OUTPUT_MODE,
        };
        assert_eq!(
            session.set_parameter(mode, parameters::NORMALIZED),
            Ok(true)
        );
        let project = Project {
            chain: session.chain().clone(),
        };
        let reread = parse(&to_json(&project, &folder()), &folder()).unwrap();
        let mut reopened = Session::new(reread.chain);
        assert!(reopened.set_model(pedal, asset("muff.nam"), Some("pedal")));
        let block = reopened.chain().node(pedal).unwrap();
        assert_eq!(
            setting(block, parameters::OUTPUT_MODE),
            parameters::NORMALIZED
        );
    }

    /// The project with `from` replaced by `to`, once.
    /// The document `text` as written without the general volume.
    fn without_volume(text: &str) -> String {
        let mut document: Value = serde_json::from_str(text).unwrap();
        document
            .as_object_mut()
            .unwrap()
            .remove("volumeDb")
            .unwrap();
        serde_json::to_string_pretty(&document).unwrap()
    }

    #[test]
    fn the_general_volume_is_saved_and_a_version_before_8_opens_at_0_db() {
        let project = Project {
            chain: Chain::new(vec![Node::block("amp")])
                .unwrap()
                .with_volume(-7.5),
        };
        let written = String::from_utf8(to_json(&project, &folder())).unwrap();
        assert!(written.contains("\"volumeDb\": -7.5"), "{written}");
        let opened = parse(written.as_bytes(), &folder()).unwrap();
        assert_eq!(opened, project);
        assert_eq!(opened.chain.volume(), -7.5);
        // A file that follows its models keeps it.
        let moved = opened.follow(&|path| path.join("elsewhere"));
        assert_eq!(moved.chain.volume(), -7.5);
        // The document of version 7 has none.
        assert_eq!(parse(PROJECT, &folder()).unwrap().chain.volume(), 0.0);
        for wrong in ["600", "\"loud\"", "null"] {
            let text = written.replacen("-7.5", wrong, 1);
            assert!(
                matches!(
                    parse(text.as_bytes(), &folder()),
                    Err(ProjectError::Damaged(_))
                ),
                "{wrong}"
            );
        }
        let without = without_volume(&written);
        assert!(matches!(
            parse(without.as_bytes(), &folder()),
            Err(ProjectError::Damaged(_))
        ));
    }

    #[test]
    fn a_change_of_the_general_volume_is_a_change_to_save() {
        let mut document = Document::default();
        let at = |volume| Project {
            chain: Chain::empty().with_volume(volume),
        };
        assert!(document.is_modified(&at(-3.0)));
        document.saved(PathBuf::from("a"), at(-3.0));
        assert!(!document.is_modified(&at(-3.0)));
        assert!(document.is_modified(&at(0.0)));
    }

    fn edited(from: &str, to: &str) -> Vec<u8> {
        let text = std::str::from_utf8(PROJECT).unwrap();
        assert!(text.contains(from), "{from:?}");
        text.replacen(from, to, 1).into_bytes()
    }

    #[test]
    fn a_version_this_one_does_not_read_is_refused_as_too_old_or_as_later() {
        let said = |version: i64, section: &str| {
            let file = edited(
                "\"version\": 7,",
                &format!("\"version\": {version},{section}"),
            );
            let error = parse(&file, &folder()).expect_err("refused");
            crate::text::with_locale("en", || refused_text(&error))
        };
        let old = "Chain not opened. This chain is too old: this version of Namplivi can no longer read it.";
        let later = "Chain not opened. This chain comes from a later version of Namplivi. Update Namplivi to open it.";
        for (version, text) in [(0, old), (1, old), (4, old), (9, later)] {
            assert_eq!(said(version, ""), text, "version {version}");
            // Formats differ by their sections too: versions 1 to 4 hold the audio devices.
            assert_eq!(said(version, " \"audio\": {},"), text, "version {version}");
        }
    }

    #[test]
    fn a_damaged_document_is_refused() {
        let mut cases: Vec<(&str, Vec<u8>)> = vec![
            ("empty", Vec::new()),
            ("cut short", PROJECT[..PROJECT.len() / 2].to_vec()),
            ("not JSON", b"Mon projet".to_vec()),
            (
                "an unknown section",
                edited("\"version\": 7,", "\"version\": 7, \"sound\": {},"),
            ),
            (
                "unknown property",
                edited(
                    "\"bypassed\": false,",
                    "\"bypassed\": false, \"colour\": 1,",
                ),
            ),
            ("unknown kind", edited("\"split\"", "\"group\"")),
            ("bad identity", edited("2f1c6a0e-8b7d", "2f1c6a0e8b7d")),
            (
                "same identity twice",
                edited(
                    "631e079a-8992-43de-aa20-25049ccad6b1",
                    "2f1c6a0e-8b7d-4c3a-9e21-5d4f6a7b8c90",
                ),
            ),
            (
                "a value out of its limits",
                edited("\"gain.db\": -6.5", "\"gain.db\": 600"),
            ),
            (
                "an unknown setting",
                edited("\"gain.db\": -6.5", "\"gain.wet\": 1"),
            ),
            ("a short fingerprint", edited("ae92a8f3", "ae92")),
            (
                "a block with a lane",
                edited("\"name\": \"amp\"", "\"name\": \"amp\", \"kind\": \"lane\""),
            ),
            ("an empty name", edited("\"droite\"", "\"  \"")),
            ("no board", edited("\"board\"", "\"sound\"")),
        ];
        // On Windows a rooted path without its drive, or a drive without its root, hangs on the
        // current drive or folder; elsewhere the first is whole and the second a plain name.
        if cfg!(windows) {
            cases.extend([
                (
                    "a path on the current drive",
                    edited("\"models/Clean", "\"/models/Clean"),
                ),
                (
                    "a path on the current drive, with a backslash",
                    edited("\"models/Clean", "\"\\\\models/Clean"),
                ),
                (
                    "a drive-relative path",
                    edited("\"models/Clean", "\"C:models/Clean"),
                ),
            ]);
        }
        for (case, file) in cases {
            assert!(
                matches!(parse(&file, &folder()), Err(ProjectError::Damaged(_))),
                "{case}: {:?}",
                parse(&file, &folder())
            );
        }
    }

    #[test]
    fn a_project_with_the_nam_blocks_old_gate_is_refused_as_damaged() {
        for (key, value) in [
            ("nam.gate.enabled", "1"),
            ("nam.gate.enabled", "0"),
            ("nam.gate.threshold.db", "-60"),
        ] {
            for version in [5, 6, 7] {
                let text = std::str::from_utf8(PROJECT)
                    .unwrap()
                    .replacen("\"version\": 7", &format!("\"version\": {version}"), 1)
                    .replacen(
                        "\"gain.db\": -6.5",
                        &format!("\"gain.db\": -6.5, \"{key}\": {value}"),
                        1,
                    );
                let text = match version {
                    5 => text.replace("\"outputModeChosen\": false,", ""),
                    6 => text.replace("outputModeChosen", "rawOutputChosen"),
                    _ => text,
                };
                assert!(
                    matches!(
                        parse(text.as_bytes(), &folder()),
                        Err(ProjectError::Damaged(_))
                    ),
                    "{key} in version {version}"
                );
            }
        }
    }

    #[test]
    fn a_chain_too_large_to_save_says_it_was_not_saved_and_writes_nothing() {
        let dir = std::env::temp_dir().join(format!("namplivi-{}", NodeId::new()));
        std::fs::create_dir_all(&dir).unwrap();
        // Each block refers to its model by a long path.
        let blocks = (0..300)
            .map(|index| {
                let mut block = Node::block(&format!("amp {index}"));
                block.model = Some(ModelAsset {
                    path: format!("/{}/{index}.nam", "a".repeat(32_000)),
                    sha256: "ab".repeat(32),
                    assumed_sample_rate: None,
                    submodel: None,
                });
                block
            })
            .collect();
        let project = Project {
            chain: Chain::new(blocks).unwrap(),
        };
        let path = dir.join("large.namplivi");
        let error = save(&path, &project, &|_| None).unwrap_err();
        assert_eq!(error, ProjectError::TooLargeToSave);
        assert!(!path.exists());
        crate::text::with_locale("fr", || {
            assert_eq!(
                error.text(),
                "La chaîne n’a pas été enregistrée : ses réglages dépassent la taille limite de 8 Mo. Supprimez des blocs, puis recommencez."
            );
        });
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_document_over_the_size_limit_is_refused_unread() {
        let mut file = PROJECT.to_vec();
        file.resize(MAX_BYTES + 1, b' ');
        assert_eq!(parse(&file, &folder()), Err(ProjectError::TooLarge));
    }

    /// An empty folder of the test's own.
    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("namplivi-project-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn saving_twice_keeps_the_previous_save_in_a_bak_beside_it() {
        let dir = scratch("bak");
        let path = dir.join("Chaîne.namplivi");
        let first = parse(PROJECT, &dir).unwrap();
        save(&path, &first, &|_| None).unwrap();
        assert_eq!(load(&path), Ok(first.clone()));
        assert!(!dir.join("Chaîne.namplivi.bak").exists());

        let second = Project {
            chain: Chain::empty(),
        };
        save(&path, &second, &|_| None).unwrap();
        assert_eq!(load(&path), Ok(second));
        assert_eq!(load(&dir.join("Chaîne.namplivi.bak")), Ok(first));
        // Nothing else is left behind.
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["Chaîne.namplivi", "Chaîne.namplivi.bak"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Every type of block and both containers, each setting away from its default, through each
    /// place a chain is written to: a project file, a block's preset and an instance's package.
    #[test]
    fn every_setting_of_every_type_of_block_comes_back_from_each_file_that_holds_it() {
        use crate::chain::Processor;
        use crate::presets::{self, Preset};
        use crate::state_package::{self, InputMode};

        /// Settings a value gives rise to, a compressor's other type's, are set in their turn.
        fn off_default(node: &mut Node) {
            loop {
                let left = parameters::for_node(node)
                    .iter()
                    .find(|d| node.parameters.value(d) == d.default);
                let Some(descriptor) = left else { break };
                let up = descriptor.step(descriptor.default, 1, false);
                let value = if up == descriptor.default {
                    descriptor.step(descriptor.default, -1, false)
                } else {
                    up
                };
                assert!(descriptor.is_valid(value) && value != descriptor.default);
                node.parameters.set(descriptor, value);
            }
            node.bypassed = true;
            node.children.iter_mut().for_each(off_default);
        }

        let dir = scratch("every-setting");
        let blocks = Processor::ALL.map(|processor| {
            let mut block = Node::block_of(processor, processor.key());
            block.output_mode_chosen = processor == Processor::Nam;
            // A gain block given a model is a NAM block.
            if processor.takes_model() && processor != Processor::Gain {
                block.model = Some(ModelAsset {
                    path: dir.join("Tape.nam").display().to_string(),
                    sha256: "3".repeat(64),
                    assumed_sample_rate: Some(44_100),
                    submodel: Some(2),
                });
            }
            if processor.takes_impulse_response() {
                block.impulse_response = Some(ImpulseResponseAsset {
                    path: dir.join("Room.wav").display().to_string(),
                    sha256: "ab".repeat(32),
                    sample_rate: 44_100,
                    channels: 2,
                    frames: 22_050,
                    cabinet: true,
                });
            }
            block
        });
        let mut section = Node::section(
            "both",
            vec![
                Node::lane("left", blocks.to_vec()),
                Node::lane("right", vec![Node::block("last")]),
            ],
        );
        off_default(&mut section);
        let project = Project {
            chain: Chain::new(vec![section]).unwrap(),
        };

        let path = dir.join("all.namplivi");
        save(&path, &project, &|_| None).unwrap();
        assert_eq!(load(&path), Ok(project.clone()), "the project file");

        for block in &project.chain.roots()[0].children[0].children {
            let preset = Preset::of(block).unwrap();
            let path = dir.join(presets::proposed_file(&block.name));
            presets::save(&path, &preset).unwrap();
            assert_eq!(presets::load(&path), Ok(preset), "{}", block.name);
        }

        let package = state_package::build(
            &project,
            &dir,
            "all",
            &crate::tabs::InstanceId("instance".into()),
            InputMode::Left,
            &mut |path, _| Ok(path.as_bytes().to_vec()),
        )
        .unwrap();
        let contents = state_package::read(&package).unwrap();
        assert_eq!(
            from_value(&contents.project, &dir),
            Ok(project),
            "the instance's package"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A chain of one block named `name`.
    fn chain_of(name: &str) -> Project {
        Project {
            chain: Chain::new(vec![Node::block(name)]).unwrap(),
        }
    }

    #[test]
    fn saving_without_a_change_keeps_in_the_bak_the_version_before_the_last_change() {
        let dir = scratch("unchanged");
        let (path, backup) = (dir.join("a.namplivi"), dir.join("a.namplivi.bak"));
        let (first, second) = (chain_of("good"), chain_of("mistake"));
        save(&path, &first, &|_| None).unwrap();
        save(&path, &first, &|_| None).unwrap();
        assert!(!backup.exists(), "nothing was replaced");
        save(&path, &second, &|_| None).unwrap();
        save(&path, &second, &|_| None).unwrap();
        assert_eq!(load(&path), Ok(second));
        assert_eq!(load(&backup), Ok(first));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_deleted_since_the_last_save_is_written_again() {
        let dir = scratch("deleted");
        let path = dir.join("a.namplivi");
        let project = chain_of("amp");
        save(&path, &project, &|_| None).unwrap();
        std::fs::remove_file(&path).unwrap();
        save(&path, &project, &|_| None).unwrap();
        assert_eq!(load(&path), Ok(project));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_another_program_changed_is_replaced_and_kept_in_the_bak() {
        let dir = scratch("changed");
        let path = dir.join("a.namplivi");
        let project = chain_of("amp");
        save(&path, &project, &|_| None).unwrap();
        // As long as what was saved, and different in its last byte alone.
        let mut theirs = std::fs::read(&path).unwrap();
        *theirs.last_mut().unwrap() = b' ';
        std::fs::write(&path, &theirs).unwrap();
        save(&path, &project, &|_| None).unwrap();
        assert_eq!(load(&path), Ok(project));
        assert_eq!(std::fs::read(dir.join("a.namplivi.bak")).unwrap(), theirs);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_convolution_block_comes_back_with_its_file_and_settings() {
        let dir = scratch("convolution");
        let response = ImpulseResponseAsset {
            path: dir.join("ir").join("Small Room.wav").display().to_string(),
            sha256: "ab".repeat(32),
            sample_rate: 44_100,
            channels: 2,
            frames: 22_050,
            cabinet: true,
        };
        let mut room = Node::convolution("Small Room", response);
        room.bypassed = true;
        for (id, value) in [
            (parameters::CONVOLUTION_LEVEL, -4.5),
            (parameters::CONVOLUTION_MIX, 30.0),
        ] {
            let descriptor = parameters::find(&room, id).unwrap();
            room.parameters.set(descriptor, value);
        }
        let project = Project {
            chain: Chain::new(vec![room]).unwrap(),
        };
        let path = dir.join("Chaîne.namplivi");
        save(&path, &project, &|_| None).unwrap();
        assert_eq!(load(&path), Ok(project));
        let written = std::fs::read(&path).unwrap();
        let written = String::from_utf8_lossy(&written);
        assert!(
            written.contains(r#""processor": "convolution""#),
            "{written}"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_project_reopens_with_the_longest_impulse_response_a_block_accepts_and_no_longer() {
        let dir = scratch("long-ir");
        let path = dir.join("Chaîne.namplivi");
        let longest = crate::impulse::MAX_SECONDS * 48_000;
        for (frames, reopens) in [(longest, true), (longest + 1, false)] {
            let response = ImpulseResponseAsset {
                path: dir.join("ir").join("Spring.wav").display().to_string(),
                sha256: "ab".repeat(32),
                sample_rate: 48_000,
                channels: 2,
                frames,
                cabinet: true,
            };
            let project = Project {
                chain: Chain::new(vec![Node::convolution("Spring", response)]).unwrap(),
            };
            save(&path, &project, &|_| None).unwrap();
            if reopens {
                assert_eq!(load(&path), Ok(project), "{frames} frames");
            } else {
                assert!(
                    matches!(load(&path), Err(ProjectError::Damaged(_))),
                    "{frames} frames"
                );
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn opening_and_saving_offer_the_projects_extension() {
        crate::text::with_locale("fr", || {
            assert_eq!(
                filter(),
                "Chaîne Namplivi (*.namplivi)|*.namplivi|Tous les fichiers (*.*)|*.*"
            );
        });
    }

    #[test]
    fn a_save_without_an_extension_writes_the_projects() {
        let saved = |path: &str| save_path(Path::new(path));
        assert_eq!(saved("C:\\a"), PathBuf::from("C:\\a.namplivi"));
        assert_eq!(saved("C:\\a.namplivi"), PathBuf::from("C:\\a.namplivi"));
        // Another extension the user typed is theirs.
        assert_eq!(saved("C:\\a.txt"), PathBuf::from("C:\\a.txt"));
    }

    #[test]
    fn only_a_name_without_an_extension_needs_a_new_one() {
        assert!(needs_new_name(Path::new("C:\\a")));
        assert!(!needs_new_name(Path::new("C:\\a.namplivi")));
        assert!(!needs_new_name(Path::new("C:\\a.txt")));
    }

    #[test]
    fn replacing_a_file_the_user_did_not_name_is_asked() {
        crate::text::with_locale("fr", || {
            assert_eq!(
                replace_question(Path::new("C:\\Chaînes\\a.namplivi")),
                "C:\\Chaînes\\a.namplivi existe déjà. Le remplacer ?"
            );
        });
    }

    #[test]
    fn a_file_that_cannot_be_read_or_written_says_so() {
        let dir = scratch("missing");
        let Err(ProjectError::Read(error)) = load(&dir.join("absent.namplivi")) else {
            panic!("an absent file is a read error");
        };
        assert!(
            error.ends_with("(os error 2)"),
            "the log keeps the system's code: {error}"
        );
        let project = Project::default();
        assert!(matches!(
            save(&dir.join("no folder").join("x.namplivi"), &project, &|_| {
                None
            }),
            Err(ProjectError::Write(_))
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_document_is_modified_until_saved_and_not_once_its_changes_are_undone() {
        let mut document = Document::default();
        assert_eq!(document.path(), None);
        let empty = Project::default();
        assert!(!document.is_modified(&empty));

        let mut session = crate::session::Session::new(Chain::empty());
        session.add("Ampli").unwrap();
        let changed = Project {
            chain: session.chain().clone(),
        };
        assert!(document.is_modified(&changed));
        session.undo();
        let undone = Project {
            chain: session.chain().clone(),
        };
        assert!(
            !document.is_modified(&undone),
            "what Ctrl+Z reverses asks nothing"
        );

        document.saved(PathBuf::from("C:\\Chaînes\\a.namplivi"), changed.clone());
        assert!(!document.is_modified(&changed));
        assert_eq!(document.path(), Some(Path::new("C:\\Chaînes\\a.namplivi")));

        let opened_project = parse(PROJECT, &folder()).unwrap();
        let opened = Document::opened(PathBuf::from("C:\\b.namplivi"), opened_project.clone());
        assert!(!opened.is_modified(&opened_project));
        assert_eq!(opened.path(), Some(Path::new("C:\\b.namplivi")));
    }

    #[test]
    fn an_empty_chain_has_no_changes_to_protect_and_a_retouched_setting_has() {
        use crate::session::ParameterAddress;
        // A chain made anew and a chain opened from its file.
        let documents = [
            (Session::new(Chain::empty()), Document::default()),
            saved_chain(),
        ];
        for (mut session, document) in documents {
            assert!(!document.has_changes_to_protect(&held(&session)), "intact");
            let made_anew = session.chain().is_empty();
            if made_anew {
                session.add("amp").unwrap();
                assert!(
                    document.has_changes_to_protect(&held(&session)),
                    "a block added"
                );
            }
            session
                .set_parameter(ParameterAddress::VOLUME, -3.0)
                .unwrap();
            assert!(
                document.has_changes_to_protect(&held(&session)),
                "a retouched setting"
            );
            let mut deleted = 0;
            while session.delete() {
                deleted += 1;
            }
            let emptied = held(&session);
            assert!(emptied.chain.is_empty());
            assert!(
                !document.has_changes_to_protect(&emptied),
                "emptied, its general volume retouched"
            );
            assert!(document.is_modified(&emptied), "still a change to back up");
            for _ in 0..deleted {
                session.undo();
            }
            assert!(
                document.has_changes_to_protect(&held(&session)),
                "the blocks back, the setting still retouched"
            );
            session.undo();
            assert_eq!(
                document.has_changes_to_protect(&held(&session)),
                made_anew,
                "as it was opened, or with the block added"
            );
        }
    }

    #[test]
    fn a_chain_emptied_is_saved_empty() {
        let dir = scratch("emptied");
        let file = dir.join("a.namplivi");
        let (mut session, mut document) = saved_chain();
        save(&file, &held(&session), &|_| None).unwrap();
        while session.delete() {}
        let emptied = held(&session);
        save(&file, &emptied, &|_| None).unwrap();
        document.saved(file.clone(), emptied.clone());
        let read = load(&file).unwrap();
        assert!(read.chain.is_empty(), "{read:?}");
        assert!(!document.is_modified(&emptied));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The session's chain, as a save would write it.
    fn held(session: &Session) -> Project {
        Project {
            chain: session.chain().clone(),
        }
    }

    /// A session on a chain of two blocks, `amp` selected, and its document, just saved.
    fn saved_chain() -> (Session, Document) {
        let mut session = Session::new(Chain::empty());
        session.add("echo").unwrap();
        session.add("amp").unwrap();
        let document = Document::opened(PathBuf::from("a.namplivi"), held(&session));
        (session, document)
    }

    #[test]
    fn a_saved_chain_emptied_then_made_anew_is_another_chain() {
        let (mut session, document) = saved_chain();
        session.delete();
        session.delete();
        assert!(document.is_another_chain(&held(&session)), "emptied");
        // Of the same name and type: its identity is another.
        session.add("amp").unwrap();
        assert!(document.is_another_chain(&held(&session)));
    }

    #[test]
    fn a_chain_that_keeps_one_saved_block_is_the_same_chain() {
        let (mut session, document) = saved_chain();
        assert!(!document.is_another_chain(&held(&session)));
        session.delete();
        session.add("delay").unwrap();
        assert!(!document.is_another_chain(&held(&session)));
    }

    #[test]
    fn a_block_kept_in_a_new_section_is_enough_to_be_the_same_chain() {
        let amp = Node::block("amp");
        let document = Document::opened(
            PathBuf::from("a.namplivi"),
            Project {
                chain: Chain::new(vec![amp.clone()]).unwrap(),
            },
        );
        let section = Node::section(
            "both",
            vec![
                Node::lane("left", vec![amp]),
                Node::lane("right", vec![Node::block("new")]),
            ],
        );
        let current = Project {
            chain: Chain::new(vec![section]).unwrap(),
        };
        assert!(!document.is_another_chain(&current));
    }

    #[test]
    fn a_deletion_undone_gives_the_saved_chain_back() {
        let (mut session, document) = saved_chain();
        session.delete();
        session.delete();
        assert!(document.is_another_chain(&held(&session)));
        session.undo();
        assert!(!document.is_another_chain(&held(&session)));
    }

    /// After a restoration, the file is what was saved last. Without it nothing is known to have been,
    /// as without a file at all.
    #[test]
    fn a_chain_restored_is_compared_with_its_file() {
        let dir = scratch("restored");
        let file = dir.join("a.namplivi");
        let saved = chain_of("amp");
        save(&file, &saved, &|_| None).unwrap();
        let anew = chain_of("amp");
        let document = Document::restored(Some(file.clone()));
        assert!(document.is_another_chain(&anew));
        assert!(!document.is_another_chain(&saved));
        assert!(document.is_modified(&saved), "until the next save");
        std::fs::write(&file, b"{").unwrap();
        assert!(!Document::restored(Some(file.clone())).is_another_chain(&anew));
        std::fs::remove_file(&file).unwrap();
        let gone = Document::restored(Some(file.clone()));
        assert!(!gone.is_another_chain(&anew));
        assert!(gone.is_modified(&anew));
        assert_eq!(gone.path(), Some(file.as_path()));
        assert!(!Document::restored(None).is_another_chain(&anew));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_chain_saved_empty_has_nothing_to_protect() {
        let document = Document::opened(PathBuf::from("a.namplivi"), Project::default());
        assert!(!document.is_another_chain(&chain_of("amp")));
        assert!(!document.is_another_chain(&Project::default()));
    }

    #[test]
    fn each_refusal_is_said_in_the_language_of_the_interface() {
        crate::text::with_locale("fr", || {
            assert_eq!(
                refused_text(&ProjectError::Damaged("missing property".into())),
                "Chaîne non ouverte. Ce fichier est endommagé ou n’est pas une chaîne Namplivi."
            );
            assert_eq!(
                saved_text(Path::new("C:\\Chaînes\\a.namplivi")),
                "Chaîne enregistrée : C:\\Chaînes\\a.namplivi."
            );
        });
    }

    #[test]
    fn an_unreadable_project_gives_the_system_words_without_their_code_and_closed_by_a_full_stop() {
        crate::text::with_locale("fr", || {
            assert_eq!(
                refused_text(&ProjectError::Read("Accès refusé. (os error 5)".into())),
                "Chaîne non ouverte. Le fichier n’a pas pu être lu : Accès refusé."
            );
            assert_eq!(
                refused_text(&ProjectError::Read("Accès refusé (os error 5)".into())),
                "Chaîne non ouverte. Le fichier n’a pas pu être lu : Accès refusé."
            );
            let system = ProjectError::Read(std::io::Error::from_raw_os_error(32).to_string());
            let text = refused_text(&system);
            assert!(!text.contains("(os error"), "{text}");
            assert!(text.starts_with("Chaîne non ouverte. Le fichier n’a pas pu être lu : "));
            assert!(text.ends_with('.') && !text.ends_with(".."), "{text}");
        });
        crate::text::with_locale("en", || {
            assert_eq!(
                refused_text(&ProjectError::Read("Access is denied. (os error 5)".into())),
                "Chain not opened. The file could not be read: Access is denied."
            );
        });
    }

    #[test]
    fn an_unsaved_chain_gives_the_system_words_without_their_code_and_closed_by_a_full_stop() {
        let error = ProjectError::Write(std::io::Error::from_raw_os_error(5).to_string());
        assert!(
            format!("{error:?}").contains("(os error 5)"),
            "the log keeps the system's code: {error:?}"
        );
        crate::text::with_locale("fr", || {
            assert_eq!(
                ProjectError::Write("Accès refusé. (os error 5)".into()).text(),
                "La chaîne n’a pas été enregistrée : Accès refusé."
            );
            assert_eq!(
                ProjectError::Write("Accès refusé (os error 5)".into()).text(),
                "La chaîne n’a pas été enregistrée : Accès refusé."
            );
            let text = error.text();
            assert!(!text.contains("(os error"), "{text}");
            assert!(text.starts_with("La chaîne n’a pas été enregistrée : "));
            assert!(text.ends_with('.') && !text.ends_with(".."), "{text}");
        });
        crate::text::with_locale("en", || {
            assert_eq!(
                ProjectError::Write("Access is denied. (os error 5)".into()).text(),
                "The chain was not saved: Access is denied."
            );
            assert_eq!(
                ProjectError::Write("アクセスが拒否されました。 (os error 5)".into()).text(),
                "The chain was not saved: アクセスが拒否されました。"
            );
        });
    }

    const EFFECTS: &[u8] = include_bytes!("../tests/fixtures/effects.json");

    /// `id`'s value on `node`, read through the node's own descriptors.
    fn setting(node: &Node, id: &str) -> f64 {
        node.parameters
            .value(parameters::find(node, id).unwrap_or_else(|| panic!("{id} on {}", node.name)))
    }

    /// A saved reverb names its type and its preset by their places: each keeps the one it had.
    #[test]
    fn a_saved_reverb_keeps_its_type_and_its_preset() {
        let text = String::from_utf8(EFFECTS.to_vec()).unwrap();
        let saved = |settings: &str| {
            let file = text.replacen("\"reverb.type\": 2", settings, 1);
            assert_ne!(file, text);
            let project = parse(file.as_bytes(), &folder()).unwrap();
            let reverb = &project.chain.roots()[2];
            [parameters::REVERB_TYPE, parameters::REVERB_PRESET]
                .map(|id| parameters::find(reverb, id).unwrap())
                .map(|d| {
                    crate::text::with_locale("en", || d.choice_label(reverb.parameters.value(d)))
                })
        };
        for (settings, expected) in [
            ("\"reverb.type\": 0", ["Digital", "Custom settings"]),
            (
                "\"reverb.type\": 1, \"reverb.preset\": 1",
                ["Room", "Small room"],
            ),
            (
                "\"reverb.type\": 3, \"reverb.preset\": 2",
                ["Spring", "Surf spring"],
            ),
            (
                "\"reverb.type\": 2, \"reverb.preset\": 3",
                ["Plate", "Large plate"],
            ),
            (
                "\"reverb.type\": 3, \"reverb.preset\": 4",
                ["Spring", "Amp spring"],
            ),
            (
                "\"reverb.type\": 2, \"reverb.preset\": 5",
                ["Plate", "Short plate"],
            ),
            (
                "\"reverb.type\": 0, \"reverb.preset\": 6",
                ["Digital", "Ambient wash"],
            ),
        ] {
            assert_eq!(saved(settings), expected);
        }
    }

    #[test]
    fn a_gain_block_saved_before_the_boost_opens_as_a_clean_boost_and_a_type_is_kept() {
        let project = parse(EFFECTS, &folder()).expect("the project opens");
        let boost = &project.chain.roots()[0];
        assert_eq!(boost.processor, crate::chain::Processor::Gain);
        assert_eq!(setting(boost, parameters::BOOST_TYPE), parameters::CLEAN);
        assert_eq!(setting(boost, parameters::GAIN), 3.5);
        // Written back, it says no more than it said: a Clean boost is the gain block it was.
        let written: Value = serde_json::from_slice(&to_json(&project, &folder())).unwrap();
        let saved = &written["board"]["roots"][0];
        assert_eq!(saved["processor"], "gain");
        assert_eq!(saved["parameters"], serde_json::json!({ "gain.db": 3.5 }));

        let mut treble = project.clone();
        let mut roots = treble.chain.roots().to_vec();
        let descriptor = parameters::find(&roots[0], parameters::BOOST_TYPE).unwrap();
        roots[0].parameters.set(descriptor, parameters::TREBLE);
        treble.chain = crate::chain::Chain::new(roots).unwrap();
        let reread = parse(&to_json(&treble, &folder()), &folder()).unwrap();
        assert_eq!(
            setting(&reread.chain.roots()[0], parameters::BOOST_TYPE),
            parameters::TREBLE
        );
    }

    /// A delay on Tape echo and a studio compressor on Sustain, as a chain records them.
    const PRESETS: &[u8] = include_bytes!("../tests/fixtures/presets.json");

    #[test]
    fn a_chain_saved_with_a_delay_or_compressor_preset_reopens_on_it_with_its_values() {
        let project = parse(PRESETS, &folder()).expect("the project opens");
        let roots = project.chain.roots();
        let delay = &roots[0];
        assert_eq!(
            setting(delay, parameters::DELAY_PRESET),
            parameters::TAPE_ECHO
        );
        assert_eq!(setting(delay, parameters::DELAY_TIME), 330.0);
        assert_eq!(setting(delay, parameters::DELAY_MID_GAIN), 3.0);
        let compressor = &roots[1];
        assert_eq!(
            setting(compressor, parameters::COMPRESSOR_PRESET),
            parameters::SUSTAIN
        );
        assert_eq!(setting(compressor, parameters::COMPRESSOR_THRESHOLD), -30.0);
        assert_eq!(setting(compressor, parameters::COMPRESSOR_RELEASE), 500.0);
        let names = crate::text::with_locale("en", || {
            [
                (delay, parameters::DELAY_PRESET),
                (compressor, parameters::COMPRESSOR_PRESET),
            ]
            .map(|(node, id)| {
                parameters::find(node, id)
                    .unwrap()
                    .choice_label(setting(node, id))
            })
        });
        assert_eq!(names, ["Tape echo", "Sustain"]);
    }

    /// A compressor put on Studio, on Sustain, then back on Pedal by Namplivi 0.2.0, whose list
    /// concerned the studio's settings alone: the list opens on Custom settings, every value kept, and
    /// choosing Sustain then gives Sustain.
    #[test]
    fn a_compressor_whose_preset_is_of_the_other_type_opens_on_custom_settings_with_its_values() {
        let file = include_bytes!("../tests/fixtures/compressor-0.2.0.json");
        let project = parse(file, &folder()).expect("the project opens");
        let mut compressor = project.chain.roots()[0].clone();
        for (id, value) in [
            (parameters::COMPRESSOR_PRESET, parameters::CUSTOM),
            (parameters::COMPRESSOR_TYPE, parameters::PEDAL),
            (parameters::PEDAL_SUSTAIN, 6.0),
            (parameters::COMPRESSOR_THRESHOLD, -30.0),
            (parameters::COMPRESSOR_RELEASE, 500.0),
        ] {
            assert_eq!(setting(&compressor, id), value, "{id}");
        }
        let list = parameters::preset_list(Processor::Compressor).unwrap();
        list.apply(&mut compressor, parameters::SUSTAIN);
        assert_eq!(
            setting(&compressor, parameters::COMPRESSOR_TYPE),
            parameters::STUDIO
        );
    }

    /// A chain saved before the boost, the noise gate and the others had a list opens them on
    /// Custom settings, with their values.
    #[test]
    fn a_chain_saved_before_a_types_list_existed_opens_it_on_custom_settings_with_its_values() {
        let project = parse(EFFECTS, &folder()).expect("the project opens");
        let roots = project.chain.roots();
        let boost = &roots[0];
        assert_eq!(setting(boost, parameters::BOOST_PRESET), parameters::CUSTOM);
        assert_eq!(setting(boost, parameters::GAIN), 3.5);
        let lane_boost = &roots[4].children[0].children[0];
        assert_eq!(
            setting(lane_boost, parameters::BOOST_PRESET),
            parameters::CUSTOM
        );
        assert_eq!(setting(lane_boost, parameters::GAIN), -2.0);
        let gate = &roots[5];
        assert_eq!(setting(gate, parameters::GATE_PRESET), parameters::CUSTOM);
        assert_eq!(setting(gate, parameters::GATE_THRESHOLD), -62.5);
        let pedal = &roots[6];
        assert_eq!(
            setting(pedal, parameters::COMPRESSOR_PRESET),
            parameters::CUSTOM
        );
        assert_eq!(setting(pedal, parameters::PEDAL_SUSTAIN), 7.5);
        // Written back, the lists say nothing they did not.
        let written: Value = serde_json::from_slice(&to_json(&project, &folder())).unwrap();
        assert_eq!(
            written["board"]["roots"][0]["parameters"],
            serde_json::json!({ "gain.db": 3.5 })
        );
    }

    /// The reverb of a chain saved before the reverb had its list of presets.
    #[test]
    fn a_reverb_saved_before_its_list_of_presets_reopens_on_custom_settings_with_its_values() {
        let project = parse(EFFECTS, &folder()).expect("the project opens");
        let reverb = &project.chain.roots()[2];
        assert_eq!(
            setting(reverb, parameters::REVERB_PRESET),
            parameters::CUSTOM
        );
        assert_eq!(setting(reverb, parameters::REVERB_TYPE), parameters::PLATE);
        assert_eq!(setting(reverb, parameters::REVERB_DECAY), 72.5);
        assert_eq!(setting(reverb, parameters::REVERB_DAMPING), 30.0);
        assert_eq!(setting(reverb, parameters::REVERB_MIX), 20.0);
        assert_eq!(setting(reverb, parameters::REVERB_WIDTH), 35.0);
        let name = crate::text::with_locale("en", || {
            parameters::find(reverb, parameters::REVERB_PRESET)
                .unwrap()
                .choice_label(setting(reverb, parameters::REVERB_PRESET))
        });
        assert_eq!(name, "Custom settings");
    }

    /// A chain saved before the pitch shifter had its list: a block named by the type's former
    /// name, on the values of the "Low octave doubling" preset.
    const PITCH: &[u8] = include_bytes!("../tests/fixtures/pitch.json");

    #[test]
    fn a_pitch_block_saved_before_its_preset_list_reopens_on_custom_settings_with_its_values() {
        let project = parse(PITCH, &folder()).expect("the project opens");
        let pitch = &project.chain.roots()[0];
        assert_eq!(pitch.processor, crate::chain::Processor::Pitch);
        assert_eq!(pitch.name, "Hauteur");
        assert_eq!(setting(pitch, parameters::PITCH_PRESET), 0.0);
        assert_eq!(setting(pitch, parameters::PITCH_SHIFT), -12.0);
        assert_eq!(setting(pitch, parameters::PITCH_WINDOW), 40.0);
        assert_eq!(setting(pitch, parameters::PITCH_MIX), 40.0);
    }

    /// A chain holding an equalizer on Custom settings, each of its six bands away from its default.
    const EQUALIZER: &[u8] = include_bytes!("../tests/fixtures/equalizer.json");

    /// A chain's equalizer reopens with the values of all its bands, its low and high shelves
    /// included: the shelves' names are not saved, the bands' identifiers are.
    #[test]
    fn a_chains_equalizer_reopens_with_its_values_under_its_shelves_names() {
        let project = parse(EQUALIZER, &folder()).expect("the project opens");
        let equalizer = &project.chain.roots()[0];
        assert_eq!(equalizer.processor, crate::chain::Processor::Equalizer);
        assert_eq!(
            setting(equalizer, parameters::EQUALIZER_PRESET),
            parameters::CUSTOM
        );
        let saved = [
            ("equalizer.band1.hz", 120.0),
            ("equalizer.band1.db", 2.0),
            ("equalizer.band2.hz", 300.0),
            ("equalizer.band2.db", -3.0),
            ("equalizer.band2.q", 0.7),
            ("equalizer.band3.hz", 700.0),
            ("equalizer.band3.db", 1.5),
            ("equalizer.band3.q", 2.0),
            ("equalizer.band4.hz", 1800.0),
            ("equalizer.band4.db", -1.0),
            ("equalizer.band4.q", 1.5),
            ("equalizer.band5.hz", 4000.0),
            ("equalizer.band5.db", 4.0),
            ("equalizer.band5.q", 3.0),
            ("equalizer.band6.hz", 9000.0),
            ("equalizer.band6.db", -2.5),
        ];
        for (id, value) in saved {
            assert_eq!(setting(equalizer, id), value, "{id}");
        }
        let names = crate::text::with_locale("en", || {
            ["equalizer.band1.db", "equalizer.band6.db"].map(|id| {
                parameters::find(equalizer, id)
                    .unwrap()
                    .name_on(&equalizer.parameters)
            })
        });
        assert_eq!(
            names,
            ["Gain, low shelf 120 Hz", "Gain, high shelf 9000 Hz"]
        );
    }

    #[test]
    fn a_harmonizer_saved_before_its_preset_list_reopens_on_custom_settings_with_its_values() {
        use crate::chain::{Chain, Node, Processor};
        let mut block = Node::block_of(Processor::Harmonizer, "Sixte");
        let values = [
            (parameters::HARMONIZER_TONIC, 9.0),
            (parameters::HARMONIZER_INTERVAL, 6.0),
            (parameters::HARMONIZER_MIX, 35.5),
        ];
        for (id, value) in values {
            block
                .parameters
                .set(parameters::find(&block, id).unwrap(), value);
        }
        let project = Project {
            chain: Chain::new(vec![block]).unwrap(),
        };
        let mut document: Value = serde_json::from_slice(&to_json(&project, &folder())).unwrap();
        let written = &mut document["board"]["roots"][0]["parameters"];
        assert_eq!(written[parameters::HARMONIZER_INTERVAL], 6);
        written
            .as_object_mut()
            .unwrap()
            .remove(parameters::HARMONIZER_PRESET);
        let reopened = parse(document.to_string().as_bytes(), &folder()).expect("it reopens");
        let block = &reopened.chain.roots()[0];
        assert_eq!(
            setting(block, parameters::HARMONIZER_PRESET),
            parameters::CUSTOM
        );
        for (id, value) in values {
            assert_eq!(setting(block, id), value, "{id}");
        }
    }

    /// A harmonizer saved with its first five settings and its preset reopens with them, and the
    /// settings added since at their defaults, under which it sounds as it did.
    #[test]
    fn a_harmonizer_saved_before_its_later_settings_reopens_with_them_at_their_defaults() {
        use crate::chain::{Chain, Node, Processor};
        let mut block = Node::block_of(Processor::Harmonizer, "Tierce");
        let first = [
            (parameters::HARMONIZER_TONIC, 9.0),
            (parameters::HARMONIZER_SCALE, parameters::MAJOR),
            (parameters::HARMONIZER_INTERVAL, 6.0),
            (parameters::HARMONIZER_DIRECTION, parameters::BELOW),
            (parameters::HARMONIZER_MIX, 35.5),
        ];
        for (id, value) in first {
            block
                .parameters
                .set(parameters::find(&block, id).unwrap(), value);
        }
        let project = Project {
            chain: Chain::new(vec![block]).unwrap(),
        };
        let mut document: Value = serde_json::from_slice(&to_json(&project, &folder())).unwrap();
        let written = document["board"]["roots"][0]["parameters"]
            .as_object_mut()
            .unwrap();
        written.retain(|id, _| {
            id == parameters::HARMONIZER_PRESET || first.iter().any(|(kept, _)| kept == id)
        });
        let reopened = parse(document.to_string().as_bytes(), &folder()).expect("it reopens");
        let block = &reopened.chain.roots()[0];
        for (id, value) in first {
            assert_eq!(setting(block, id), value, "{id}");
        }
        let later: Vec<_> = parameters::for_node(block)
            .iter()
            .filter(|d| {
                d.id != parameters::HARMONIZER_PRESET && !first.iter().any(|(id, _)| *id == d.id)
            })
            .collect();
        assert!(!later.is_empty());
        for descriptor in later {
            assert_eq!(
                setting(block, descriptor.id),
                descriptor.default,
                "{}",
                descriptor.id
            );
        }
    }

    #[test]
    fn a_chain_with_a_harmonizer_is_saved_and_reopens_with_its_settings() {
        use crate::chain::{Chain, Node, Processor};
        let settings = [
            (parameters::HARMONIZER_TONIC, 9.0),
            (parameters::HARMONIZER_SCALE, parameters::MAJOR),
            (parameters::HARMONIZER_INTERVAL, 6.0),
            (parameters::HARMONIZER_DIRECTION, parameters::BELOW),
            (parameters::HARMONIZER_MIX, 35.5),
            (parameters::HARMONIZER_GLIDE, 120.0),
            (parameters::HARMONIZER_TONE, -4.5),
            (parameters::HARMONIZER_FORMANTS, 1.0),
            (parameters::HARMONIZER_DETECT_CLEAN, 1.0),
        ];
        let mut block = Node::block_of(Processor::Harmonizer, "Tierce");
        for (id, value) in settings {
            let descriptor = parameters::find(&block, id).unwrap();
            block.parameters.set(descriptor, value);
        }
        let project = Project {
            chain: Chain::new(vec![block]).unwrap(),
        };
        let reopened = parse(&to_json(&project, &folder()), &folder()).expect("it reopens");
        let block = &reopened.chain.roots()[0];
        assert_eq!(block.processor, Processor::Harmonizer);
        assert_eq!(block.name, "Tierce");
        for (id, value) in settings {
            assert_eq!(setting(block, id), value, "{id}");
        }
    }

    #[test]
    fn every_block_kind_and_lane_setting_opens_and_writes_back() {
        use crate::chain::Processor;
        let project = parse(EFFECTS, &folder()).expect("the project opens");
        let roots = project.chain.roots();
        let processors: Vec<Processor> = roots.iter().map(|n| n.processor).collect();
        assert_eq!(
            processors,
            [
                Processor::Gain,
                Processor::Delay,
                Processor::Reverb,
                Processor::Compressor,
                Processor::Nam,
                Processor::NoiseGate,
                Processor::Compressor,
            ]
        );
        assert_eq!(setting(&roots[0], parameters::GAIN), 3.5);
        assert!(roots[1].bypassed);
        assert_eq!(setting(&roots[1], parameters::DELAY_TIME), 350.0);
        assert_eq!(setting(&roots[1], parameters::DELAY_FEEDBACK), 40.0);
        assert_eq!(setting(&roots[1], parameters::DELAY_MIX), 25.0);
        assert_eq!(
            setting(&roots[1], parameters::DELAY_MODE),
            parameters::OFFSET
        );
        assert_eq!(setting(&roots[1], parameters::DELAY_WIDTH), 60.0);
        assert_eq!(setting(&roots[1], parameters::DELAY_RIGHT_FIRST), 1.0);
        assert_eq!(setting(&roots[1], parameters::DELAY_SPREAD), 35.0);
        assert_eq!(setting(&roots[1], parameters::DELAY_RIGHT_AHEAD), 1.0);
        assert_eq!(setting(&roots[2], parameters::REVERB_DECAY), 72.5);
        assert_eq!(setting(&roots[2], parameters::REVERB_DAMPING), 30.0);
        assert_eq!(setting(&roots[2], parameters::REVERB_MIX), 20.0);
        assert_eq!(setting(&roots[2], parameters::REVERB_WIDTH), 35.0);
        assert_eq!(
            setting(&roots[2], parameters::REVERB_TYPE),
            parameters::PLATE
        );
        assert_eq!(setting(&roots[3], parameters::COMPRESSOR_THRESHOLD), -24.0);
        assert_eq!(setting(&roots[3], parameters::COMPRESSOR_RATIO), 6.0);
        assert_eq!(setting(&roots[3], parameters::COMPRESSOR_ATTACK), 5.0);
        assert_eq!(setting(&roots[3], parameters::COMPRESSOR_RELEASE), 150.0);
        assert_eq!(setting(&roots[3], parameters::COMPRESSOR_OUTPUT_GAIN), 2.5);
        // A Studio compressor keeps the value its Pedal type was left with.
        assert_eq!(
            setting(&roots[3], parameters::COMPRESSOR_TYPE),
            parameters::STUDIO
        );
        assert_eq!(setting(&roots[3], parameters::PEDAL_SUSTAIN), 2.5);
        assert_eq!(
            setting(&roots[6], parameters::COMPRESSOR_TYPE),
            parameters::PEDAL
        );
        assert_eq!(setting(&roots[5], parameters::GATE_THRESHOLD), -62.5);
        assert_eq!(setting(&roots[5], parameters::GATE_RELEASE), 15.0);
        assert_eq!(setting(&roots[5], parameters::GATE_HOLD), 120.0);
        assert_eq!(setting(&roots[5], parameters::GATE_RANGE), 35.5);
        assert_eq!(setting(&roots[6], parameters::PEDAL_SUSTAIN), 7.5);
        assert_eq!(
            setting(&roots[6], parameters::PEDAL_ATTACK),
            parameters::SLOW
        );
        assert_eq!(setting(&roots[6], parameters::PEDAL_MIX), 60.0);
        assert_eq!(setting(&roots[6], parameters::PEDAL_LEVEL), -3.5);

        let section = &roots[4];
        assert_eq!(section.kind, NodeKind::Section);
        assert_eq!(setting(section, parameters::COMPENSATE), 0.0);
        let (first, second) = (&section.children[0], &section.children[1]);
        assert_eq!(setting(first, parameters::GAIN), -3.0);
        assert_eq!(setting(first, parameters::PAN), -0.5);
        assert_eq!(setting(first, parameters::INVERT), 1.0);
        assert_eq!(setting(first, parameters::LANE_DELAY), 1.5);
        assert_eq!(setting(first, parameters::MUTE), 0.0);
        assert_eq!(first.children[0].processor, Processor::Gain);
        assert_eq!(setting(&first.children[0], parameters::GAIN), -2.0);
        assert_eq!(setting(second, parameters::MUTE), 1.0);
        assert_eq!(setting(second, parameters::SOLO), 1.0);
        assert_eq!(setting(second, parameters::PAN), 0.25);

        let written = to_json(&project, &folder());
        assert_eq!(parse(&written, &folder()), Ok(project.clone()));
        let document: Value = serde_json::from_slice(&written).unwrap();
        let roots = &document["board"]["roots"];
        let keys: Vec<Option<&str>> = (0..7).map(|i| roots[i]["processor"].as_str()).collect();
        assert_eq!(
            keys,
            [
                "gain",
                "delay",
                "reverb",
                "compressor",
                "nam",
                "noise-gate",
                "compressor"
            ]
            .map(Some)
        );
        assert_eq!(roots[2]["parameters"]["reverb.width.percent"], 35.0);
        assert_eq!(roots[6]["parameters"]["pedal.compressor.sustain"], 7.5);
        assert_eq!(roots[6]["parameters"]["pedal.compressor.attack"], 1.0);
        assert_eq!(roots[3]["parameters"]["compressor.type"], 1.0);
        assert_eq!(roots[3]["parameters"]["pedal.compressor.sustain"], 2.5);
        assert_eq!(roots[5]["parameters"]["gate.threshold.db"], -62.5);
        assert_eq!(roots[2]["parameters"]["reverb.type"], 2.0);
        assert_eq!(roots[1]["parameters"]["delay.mode"], 2.0);
        assert_eq!(roots[1]["parameters"]["delay.width.percent"], 60.0);
        assert_eq!(roots[1]["parameters"]["delay.right.first"], 1.0);
        assert_eq!(roots[1]["parameters"]["delay.spread.ms"], 35.0);
        assert_eq!(roots[1]["parameters"]["delay.right.ahead"], 1.0);
        assert_eq!(roots[4]["parameters"]["parallel.compensate"], 0);
        assert_eq!(roots[4]["children"][0]["processor"], "nam");
        assert_eq!(roots[4]["children"][0]["parameters"]["lane.pan"], -0.5);
        assert_eq!(roots[4]["children"][0]["parameters"]["lane.delay.ms"], 1.5);
        assert_eq!(roots[4]["children"][1]["parameters"]["lane.solo"], 1);
    }

    #[test]
    fn a_written_project_reads_back_the_same_with_its_identities() {
        let project = parse(PROJECT, &folder()).unwrap();
        let written = to_json(&project, &folder());
        assert_eq!(parse(&written, &folder()), Ok(project.clone()));
        // Elsewhere, the assets are found where they were.
        let other = folder().join("elsewhere");
        let moved = parse(&to_json(&project, &other), &other).unwrap();
        assert_eq!(moved, project);
    }

    #[test]
    fn the_written_document_has_the_shape_namplivi_reads() {
        let project = parse(PROJECT, &folder()).unwrap();
        let written: Value = serde_json::from_slice(&to_json(&project, &folder())).unwrap();
        assert_eq!(written["version"], 8);
        let mut sections: Vec<&str> = written
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        sections.sort_unstable();
        assert_eq!(sections, ["board", "version", "volumeDb"]);
        assert_eq!(written["volumeDb"], 0);
        let amp = &written["board"]["roots"][0];
        let mut fields: Vec<&str> = amp
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        fields.sort_unstable();
        let mut expected = NODE_FIELDS.to_vec();
        expected.sort_unstable();
        assert_eq!(fields, expected);
        assert_eq!(amp["id"], "2f1c6a0e-8b7d-4c3a-9e21-5d4f6a7b8c90");
        assert_eq!(amp["processor"], "nam");
        // Relative to the project's folder, its steps joined by slashes on every system.
        assert_eq!(amp["model"]["path"], "models/Clean amp.nam");
        assert_eq!(amp["model"]["assumedSampleRate"], Value::Null);
        assert_eq!(
            amp["parameters"],
            json!({ "gain.db": -6.5, "nam.output.mode": 1 })
        );
        let section = &written["board"]["roots"][1];
        assert_eq!(section["kind"], "split");
        assert_eq!(section["children"][0]["kind"], "lane");
        assert_eq!(section["children"][0]["parameters"], serde_json::json!({}));
        // Another drive: the whole path.
        assert_eq!(
            section["children"][0]["children"][0]["model"]["path"],
            "D:\\Tones\\Lead.nam"
        );
    }

    /// The document with its first model at `path`, a whole path.
    fn with_model_at(path: &Path) -> Vec<u8> {
        let written = serde_json::to_string(&path.display().to_string()).unwrap();
        edited("\"models/Clean amp.nam\"", &written)
    }

    /// The first model's path once the project is written in `folder` and read back from there.
    fn written_and_read_back(project: &Project) -> String {
        let read = parse(&to_json(project, &folder()), &folder()).unwrap();
        assert_eq!(&read, project);
        read.chain.roots()[0].model.as_ref().unwrap().path.clone()
    }

    /// Windows and macOS write the same document and read it the same way: a relative path,
    /// written with slashes, opens on the other system with the same assets.
    #[test]
    fn a_project_written_on_one_system_opens_on_the_other() {
        let project = parse(PROJECT, &folder()).unwrap();
        let written: Value = serde_json::from_slice(&to_json(&project, &folder())).unwrap();
        assert_eq!(
            written["board"]["roots"][0]["model"]["path"],
            "models/Clean amp.nam"
        );
        let nested = folder().join("tones").join("live").join("Clean amp.nam");
        let project = parse(&with_model_at(&nested), &folder()).unwrap();
        let written: Value = serde_json::from_slice(&to_json(&project, &folder())).unwrap();
        assert_eq!(
            written["board"]["roots"][0]["model"]["path"],
            "tones/live/Clean amp.nam"
        );
        let above = folder()
            .parent()
            .unwrap()
            .join("shared")
            .join("Clean amp.nam");
        let project = parse(&with_model_at(&above), &folder()).unwrap();
        let written: Value = serde_json::from_slice(&to_json(&project, &folder())).unwrap();
        assert_eq!(
            written["board"]["roots"][0]["model"]["path"],
            "../shared/Clean amp.nam"
        );
        let read = parse(PROJECT, &folder()).unwrap();
        let model = read.chain.roots()[0].model.as_ref().unwrap();
        assert_eq!(
            PathBuf::from(&model.path),
            folder().join("models").join("Clean amp.nam")
        );
    }

    /// A project as Namplivi writes it on Windows: three models on the project's drive, one on
    /// another drive.
    const WRITTEN_ON_WINDOWS: &[u8] =
        include_bytes!("../tests/fixtures/project-written-on-windows.json");
    /// A project as Namplivi writes it on macOS: every model is on the folder's root, the last one
    /// on another volume.
    const WRITTEN_ON_MACOS: &[u8] =
        include_bytes!("../tests/fixtures/project-written-on-macos.json");

    /// The models' paths of `project`, block by block.
    fn model_paths(project: &Project) -> Vec<PathBuf> {
        project
            .chain
            .roots()
            .iter()
            .map(|block| PathBuf::from(&block.model.as_ref().unwrap().path))
            .collect()
    }

    /// The paths both systems write alike, as they open on this machine.
    fn shared_paths() -> Vec<PathBuf> {
        vec![
            folder().join("models").join("Clean amp.nam"),
            folder().join("tones").join("live").join("Lead.nam"),
            folder().parent().unwrap().join("shared").join("Crunch.nam"),
        ]
    }

    #[test]
    fn a_project_written_on_windows_opens_on_either_system_with_the_same_models() {
        let project = parse(WRITTEN_ON_WINDOWS, &folder()).expect("the project opens");
        let paths = model_paths(&project);
        assert_eq!(paths[..3], shared_paths());
        // Another drive is a whole path on Windows, and on macOS a name no file of the folder
        // has: the model is missing there, and the project opens all the same.
        let other_drive = PathBuf::from(r"D:\Tones\Solo.nam");
        if cfg!(windows) {
            assert_eq!(paths[3], other_drive);
        } else {
            assert_eq!(paths[3], folder().join(other_drive));
        }
    }

    #[test]
    fn a_project_written_on_macos_opens_on_either_system_with_the_same_models() {
        let project = parse(WRITTEN_ON_MACOS, &folder()).expect("the project opens");
        let paths = model_paths(&project);
        assert_eq!(paths[..3], shared_paths());
        let volumes = folder().ancestors().nth(3).unwrap().join("Volumes");
        assert_eq!(paths[3], volumes.join("Tones").join("Solo.nam"));
    }

    /// What either system writes for a project read from the other's document is that document, in
    /// this version.
    #[test]
    fn a_project_from_either_system_is_written_back_as_it_came() {
        for document in [WRITTEN_ON_WINDOWS, WRITTEN_ON_MACOS] {
            let project = parse(document, &folder()).unwrap();
            let written: Value = serde_json::from_slice(&to_json(&project, &folder())).unwrap();
            let mut expected: Value = serde_json::from_slice(document).unwrap();
            expected["version"] = json!(VERSION);
            expected["volumeDb"] = json!(0);
            assert_eq!(written, expected);
        }
    }

    /// On macOS a backslash is a character of a name: the model comes back with that name, not in
    /// a folder. On Windows it separates folders, and the model comes back in them.
    #[test]
    fn a_model_whose_name_holds_a_backslash_comes_back_as_it_was() {
        let path = folder().join(r"models\Clean amp.nam");
        let project = parse(&with_model_at(&path), &folder()).unwrap();
        assert_eq!(written_and_read_back(&project), path.display().to_string());
    }

    /// A name that starts with a backslash, which only macOS allows, is no path on the current
    /// drive there: the project macOS writes for it opens there with that name. On Windows the same
    /// text is a path on the current drive, which no project names.
    #[test]
    fn a_model_whose_name_starts_with_a_backslash_comes_back_as_it_was_on_macos() {
        let document = edited("\"models/Clean amp.nam\"", r#""\\Clean amp.nam""#);
        if cfg!(windows) {
            assert!(matches!(
                parse(&document, &folder()),
                Err(ProjectError::Damaged(_))
            ));
            return;
        }
        let project = parse(&document, &folder()).unwrap();
        let written: Value = serde_json::from_slice(&to_json(&project, &folder())).unwrap();
        assert_eq!(
            written["board"]["roots"][0]["model"]["path"],
            r"\Clean amp.nam"
        );
        assert_eq!(
            written_and_read_back(&project),
            format!("{}/\\Clean amp.nam", folder().display())
        );
    }
}
