//! The file browser of a block: a folder and its subfolders, searched by file and folder names and
//! by what each file says, its details readable before it is chosen. It reads the subfolders,
//! where TONE3000 puts each tone's files. One [`FileKind`] lists NAM models (Ctrl+M), another
//! impulse response WAV files (Ctrl+R, and a convolution block being added), another the projects,
//! each by its chain (Ctrl+O), the last the block presets ("Load preset…" and "Add from preset…").
//!
//! Controls are created in reading order, each label just before the control it names. The line
//! that counts the results names the list.
//!
//! While it is open, the selection is heard at once (`namplivi_core::preview`): the window plays
//! what the browser asks through its [`Previewer`], and the details say first why a file plays
//! silence, or plays without a declared sample rate.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

use namplivi_core::announcements::{Announcement, Priority};
use namplivi_core::chain::Chain;
use namplivi_core::chain_details::ChainInfo;
use namplivi_core::chord::Chord;
use namplivi_core::commands::CommandId;
use namplivi_core::dialog_keys::DialogKey;
use namplivi_core::folders::Kind as FolderKind;
use namplivi_core::impulse::invalid_text;
use namplivi_core::log::LogKind;
use namplivi_core::loudness::to_measure;
use namplivi_core::model::{
    CatalogEntry, Facts, chain_count_text, count_text, preset_count_text, response_count_text,
    search,
};
use namplivi_core::paths::same_path;
use namplivi_core::presets::{self, PresetInfo};
use namplivi_core::preview::{Choices, Trial, model_trial, response_trial};
use namplivi_core::project;
use namplivi_core::text::{command_label, plain};
use namplivi_core::text::{fill, t};
use wxdragon::prelude::*;
use wxdragon::timer::Timer;

use crate::app_log;
use crate::engine::Loudness;
use crate::folder_tree::{FolderPicker, READING_SAID_AFTER};
use crate::ir_file;
use crate::nam_file::{self, Scan};
use crate::window::{answer_audio_chord, chord_of};

const POLL_MS: i32 = 50;

/// A scan that finished, or `None` when it was cancelled.
type ScanResult = Option<Result<Scan, String>>;

/// The kind of file a browser lists, reads and lets the user hear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// NAM models, each offering its sizes.
    Model,
    /// Impulse response WAV files, held to the engine's WAV rules.
    ImpulseResponse,
    /// Project files. Listing them reads none of the files they hold.
    Chain,
    /// Block presets. Listing them reads none of the files they name.
    Preset,
}

impl FileKind {
    /// Everything the browser says and does differently for this kind.
    pub fn description(self) -> &'static Description {
        match self {
            FileKind::Model => &MODEL,
            FileKind::ImpulseResponse => &IMPULSE_RESPONSE,
            FileKind::Chain => &CHAIN,
            FileKind::Preset => &PRESET,
        }
    }
}

/// What differs between the kinds of file a browser lists, the texts as functions so that each is
/// translated when it is shown.
pub struct Description {
    title: fn() -> String,
    /// The user's folder the browser starts in.
    pub folder_kind: FolderKind,
    extension: &'static str,
    /// What the file at a path says about itself, or why it cannot be read.
    read: fn(&Path) -> Result<Facts, String>,
    /// What the preview plays of an entry at a size, or why it plays nothing.
    trial: fn(&CatalogEntry, Option<usize>) -> Trial,
    /// The list's name until a reading gives it files to count.
    files: fn() -> String,
    reading: fn() -> String,
    count: fn(usize) -> String,
    folder_label: fn() -> String,
    details_label: fn() -> String,
    /// The button that takes the selected file.
    load_label: fn() -> String,
    /// The title of the folder picker.
    picker: fn() -> String,
    /// The message and the wildcard of the file dialog.
    open: fn() -> (String, String),
    /// Whether the selection can be heard alone: "Listen alone" is there.
    alone: bool,
    /// Whether "Listen alone" needs a model before the block: a model is heard alone by itself.
    pub alone_needs_a_model: bool,
    helps: Helps,
}

static MODEL: Description = Description {
    title: || t("NAM model browser"),
    folder_kind: FolderKind::Model,
    extension: "nam",
    read: |path| nam_file::inspect(path).map(Facts::Model),
    trial: |entry, size| {
        let info = entry
            .info
            .as_ref()
            .map_err(String::clone)
            .map(|facts| facts.model().cloned().unwrap_or_default());
        match (&info, size) {
            (Ok(info), Some(size)) => match info.at_size(size) {
                Some(sized) => model_trial(&Ok(sized)),
                None => Trial::Silent {
                    reason: t("Unknown NAM model size."),
                },
            },
            (info, _) => model_trial(info),
        }
    },
    files: || t("NAM models"),
    reading: || t("Reading the NAM files…"),
    count: count_text,
    folder_label: || t("Models &folder; Enter reads it"),
    details_label: || t("Model &details"),
    load_label: || t("&Load"),
    picker: || t("Models folder"),
    open: || {
        (
            t("Open a NAM model"),
            t("NAM model (*.nam)|*.nam|All files (*.*)|*.*"),
        )
    },
    alone: true,
    alone_needs_a_model: false,
    helps: Helps {
        folder: || {
            fill(
                &t(
                    "The folder whose NAM files, and those of its subfolders, are listed: type it, then Enter reads it. {0} comes back here from anywhere in the window.",
                ),
                &[&key(DialogKey::FolderField)],
            )
        },
        choose: || {
            t("Chooses the models folder in a folder picker, reads it and goes to the list.")
        },
        query: || {
            fill(
                &t(
                    "Narrows the list as you type: the search ignores accents and case, requires every word, and also looks in the folder names. Down goes to the list; Enter loads the selected model. {0} comes back here.",
                ),
                &[&key(DialogKey::Search)],
            )
        },
        list: || {
            t(
                "The models found: the arrows move through them without loading them, and the details follow the selection. Enter loads the selected model.",
            )
        },
        details: || {
            t(
                "The selected model's metadata. Missing metadata stays unknown. Reading the metadata does not prove that the engine can play the model.",
            )
        },
        preview: Choices::preview_help,
        alone: Choices::alone_help,
        open: || t("Loads a NAM file chosen in a file dialog, without going through the list."),
        load: || t("Loads the selected model and closes the window."),
        window: || {
            let browsing = fill(
                &t(
                    "Type a folder then press Enter, or choose a folder. Its NAM files and those of its subfolders are read. {0} goes to the folder, {1} to the search, {2} reads the folder again; F5 starts or stops the sound, as everywhere. The search ignores accents and case, requires every word, and also looks in the folder names. Down from the search goes to the list; its arrows move through the models without loading them. Tab reaches the details. Enter from the list or the search loads the selected model; Escape cancels. Missing metadata stays unknown. Reading the metadata does not prove that the engine can play the model.",
                ),
                &browsing_keys().each_ref().map(String::as_str),
            );
            format!(
                "{} {} {browsing} {}",
                opening_help(),
                tree_sentence(),
                sizes_help()
            )
        },
    },
};

static IMPULSE_RESPONSE: Description = Description {
    title: || t("Impulse response browser"),
    folder_kind: FolderKind::ImpulseResponse,
    extension: "wav",
    read: |path| ir_file::inspect(path).map(Facts::Response),
    trial: |entry, _| {
        response_trial(
            &entry
                .info
                .as_ref()
                .map_err(String::clone)
                .and_then(|facts| match facts {
                    Facts::Response(asset) => Ok(asset.clone()),
                    Facts::Model(_) | Facts::Chain(_) | Facts::Preset(_) => Err(invalid_text()),
                }),
        )
    },
    files: || t("Impulse responses"),
    reading: || t("Reading the WAV files…"),
    count: response_count_text,
    folder_label: || t("Impulse responses &folder; Enter reads it"),
    details_label: || t("Impulse response &details"),
    load_label: || t("&Load"),
    picker: || t("Impulse responses folder"),
    open: || {
        (
            plain(&command_label(CommandId::ImpulseResponse)),
            t("Impulse response WAV (*.wav)|*.wav|All files (*.*)|*.*"),
        )
    },
    alone: true,
    alone_needs_a_model: true,
    helps: Helps {
        folder: || {
            fill(
                &t(
                    "The folder whose WAV files, and those of its subfolders, are listed: type it, then Enter reads it. {0} comes back here from anywhere in the window.",
                ),
                &[&key(DialogKey::FolderField)],
            )
        },
        choose: || {
            t(
                "Chooses the impulse responses folder in a folder picker, reads it and goes to the list.",
            )
        },
        query: || {
            fill(
                &t(
                    "Narrows the list as you type: the search ignores accents and case, requires every word, and also looks in the folder names. Down goes to the list; Enter loads the selected impulse response. {0} comes back here.",
                ),
                &[&key(DialogKey::Search)],
            )
        },
        list: || {
            t(
                "The impulse responses found: the arrows move through them without loading them, and the details follow the selection. Enter loads the selected impulse response.",
            )
        },
        details: || {
            t(
                "The selected impulse response's sound: its sample rate, its channels and its duration, or why the engine cannot play it.",
            )
        },
        preview: Choices::preview_help,
        alone: || {
            t(
                "When checked, the impulse response tried is heard after a model alone, without the rest of the chain: the block's own model, or, for a convolution block, the nearest NAM block with a model before it. Unchecked, the whole chain is heard.",
            )
        },
        open: || t("Loads a WAV file chosen in a file dialog, without going through the list."),
        load: || t("Loads the selected impulse response and closes the window."),
        window: || {
            let browsing = fill(
                &t(
                    "Type a folder then press Enter, or choose a folder. Its WAV files and those of its subfolders are read. {0} goes to the folder, {1} to the search, {2} reads the folder again; F5 starts or stops the sound, as everywhere. The search ignores accents and case, requires every word, and also looks in the folder names. Down from the search goes to the list; its arrows move through the impulse responses without loading them. Tab reaches the details. Enter from the list or the search loads the selected impulse response; Escape cancels.",
                ),
                &browsing_keys().each_ref().map(String::as_str),
            );
            format!("{} {} {browsing}", opening_help(), tree_sentence())
        },
    },
};

static CHAIN: Description = Description {
    title: || t("Open a chain"),
    folder_kind: FolderKind::Project,
    extension: project::EXTENSION,
    read: |path| {
        let changed = std::fs::metadata(path).and_then(|facts| facts.modified());
        ChainInfo::read(path, changed.ok().and_then(crate::platform::local_time))
            .map(Facts::Chain)
            .map_err(|error| error.text())
    },
    trial: |entry, _| match &entry.info {
        Ok(Facts::Chain(info)) => Trial::Chain {
            path: info.path.clone(),
            chain: info.chain.clone(),
        },
        Ok(_) => Trial::Unheard {
            reason: invalid_text(),
        },
        Err(reason) => Trial::Unheard {
            reason: reason.clone(),
        },
    },
    files: || t("Chains"),
    reading: || t("Reading the chains…"),
    count: chain_count_text,
    folder_label: || t("Chains &folder; Enter reads it"),
    details_label: || t("Chain &details"),
    load_label: || t("Ope&n"),
    picker: || t("Chains folder"),
    open: || {
        (
            plain(&command_label(CommandId::OpenProject)),
            project::filter(),
        )
    },
    alone: false,
    alone_needs_a_model: false,
    helps: Helps {
        folder: || {
            fill(
                &t(
                    "The folder whose chains, and those of its subfolders, are listed: type it, then Enter reads it. {0} comes back here from anywhere in the window.",
                ),
                &[&key(DialogKey::FolderField)],
            )
        },
        choose: || {
            t("Chooses the chains folder in a folder picker, reads it and goes to the list.")
        },
        query: || {
            fill(
                &t(
                    "Narrows the list as you type: the search ignores accents and case, requires every word, and also looks in the folder names and the details, so that a model's name finds the chains that play it. Down goes to the list; Enter opens the selected chain. {0} comes back here.",
                ),
                &[&key(DialogKey::Search)],
            )
        },
        list: || {
            t(
                "The chains found: the arrows move through them without opening them, and the details follow the selection. Enter opens the selected chain.",
            )
        },
        details: || {
            t(
                "The selected chain, as its file describes it: its blocks in order, with the lanes of its parallel sections, the models and impulse responses it plays, those that are not found, and when the file was last changed; or why the file cannot be opened.",
            )
        },
        preview: Choices::chain_preview_help,
        alone: Choices::alone_help,
        open: || t("Opens a chain chosen in a file dialog, without going through the list."),
        load: || t("Opens the selected chain and closes the window."),
        window: || {
            let browsing = fill(
                &t(
                    "The window opens on the list, on the open chain when it is there, otherwise on the first. It lists the chains of the folder and of its subfolders: the arrows move through them without opening them, and Tab reaches the details. {0} goes to the folder, {1} to the search, {2} reads the folder again. A model's name in the search finds the chains that play it. Enter opens the selected chain; Escape leaves the chain as it is.",
                ),
                &browsing_keys().each_ref().map(String::as_str),
            );
            format!("{browsing} {}", tree_sentence())
        },
    },
};

static PRESET: Description = Description {
    title: || t("Block preset browser"),
    folder_kind: FolderKind::Preset,
    extension: presets::EXTENSION,
    read: |path| {
        PresetInfo::read(path)
            .map(Facts::Preset)
            .map_err(|error| error.text())
    },
    // The chain with the preset in it is known once the previewer has read the preset's files.
    trial: |entry, _| match &entry.info {
        Ok(facts) => Trial::Preset {
            path: facts.path().to_string(),
            chain: Chain::empty(),
            note: None,
        },
        Err(reason) => Trial::Unheard {
            reason: reason.clone(),
        },
    },
    files: || t("Presets"),
    reading: || t("Reading the presets…"),
    count: preset_count_text,
    folder_label: || t("Presets &folder; Enter reads it"),
    details_label: || t("Preset &details"),
    load_label: || t("&Load"),
    picker: || t("Presets folder"),
    open: || (t("Open a preset"), presets::filter()),
    alone: false,
    alone_needs_a_model: false,
    helps: Helps {
        folder: || {
            fill(
                &t(
                    "The folder whose presets, and those of its subfolders, are listed: type it, then Enter reads it. {0} comes back here from anywhere in the window.",
                ),
                &[&key(DialogKey::FolderField)],
            )
        },
        choose: || {
            t("Chooses the presets folder in a folder picker, reads it and goes to the list.")
        },
        query: || {
            fill(
                &t(
                    "Narrows the list as you type: the search ignores accents and case, requires every word, and also looks in the folder names and the details, so that a type of block finds its presets. Down goes to the list; Enter loads the selected preset. {0} comes back here.",
                ),
                &[&key(DialogKey::Search)],
            )
        },
        list: || {
            t(
                "The presets found: the arrows move through them without loading them, and the details follow the selection. Enter loads the selected preset.",
            )
        },
        details: || {
            t(
                "The selected preset's type of block, and the model or the impulse response it loads; or why the file cannot be read.",
            )
        },
        preview: Choices::preset_preview_help,
        alone: Choices::alone_help,
        open: || t("Loads a preset chosen in a file dialog, without going through the list."),
        load: || t("Loads the selected preset and closes the window."),
        window: || {
            let browsing = fill(
                &t(
                    "The window opens on the list of the presets of the folder and of its subfolders: the arrows move through them without loading them, and Tab reaches the details. {0} goes to the folder, {1} to the search, {2} reads the folder again. A preset loads only on a block of its type. Enter loads the selected preset; Escape leaves the chain as it is.",
                ),
                &browsing_keys().each_ref().map(String::as_str),
            );
            format!("{browsing} {}", tree_sentence())
        },
    },
};

/// The helps of the controls whose text depends on the kind of file listed.
struct Helps {
    folder: fn() -> String,
    choose: fn() -> String,
    query: fn() -> String,
    list: fn() -> String,
    details: fn() -> String,
    preview: fn() -> String,
    alone: fn() -> String,
    open: fn() -> String,
    load: fn() -> String,
    window: fn() -> String,
}

/// The window's side of the preview: what the browser asks to hear on the block it was opened
/// for.
pub trait Previewer {
    /// Hears `trial`, read from the file at `file`, on the block, `alone` or in the chain; `None`
    /// gives the project's chain back.
    fn hear(&self, trial: Option<Trial>, file: &str, alone: bool);
    /// The trial heard now: the one asked for, or the silence the engine's refusal put in its
    /// place, with the engine's reason.
    fn in_force(&self) -> Option<Trial>;
    /// Why the block cannot be heard alone with the file tried, if it cannot.
    fn alone_hindrance(&self) -> Option<String>;
    /// Whether the tab the browser hears on is going: its instance closed its link. The preview
    /// stops with it, the browser closing as if cancelled.
    fn gone(&self) -> bool;
}

/// The labels with a mnemonic, each named after the control it names.
struct Labels {
    folder: String,
    choose: String,
    refresh: String,
    query: String,
    tree: String,
    details: String,
    open: String,
    load: String,
    size: String,
    preview: String,
    alone: String,
}

impl Labels {
    fn new(kind: &Description) -> Labels {
        Labels {
            folder: (kind.folder_label)(),
            choose: t("C&hoose a folder…"),
            refresh: t("&Refresh"),
            query: t("&Search names, folders and metadata"),
            tree: t("Folder &tree"),
            details: (kind.details_label)(),
            open: t("&Open a file…"),
            load: (kind.load_label)(),
            size: t("&Model size to load"),
            preview: Choices::preview_label(),
            alone: Choices::alone_label(),
        }
    }

    /// Every label with a mnemonic, in reading order.
    #[cfg(test)]
    fn all(&self) -> [&str; 11] {
        [
            &self.folder,
            &self.choose,
            &self.refresh,
            &self.query,
            &self.tree,
            &self.details,
            &self.size,
            &self.preview,
            &self.alone,
            &self.open,
            &self.load,
        ]
    }
}

/// Where the window opens, whatever it lists.
fn opening_help() -> String {
    t(
        "The window opens on the list, on the block's own file when it is there, otherwise on the first. A folder that takes a while to read is announced.",
    )
}

/// How the folder is chosen in the tree, whatever the window lists.
fn tree_sentence() -> String {
    t(
        "The folder is also chosen in the tree of the computer's folders, just before the list: leaving the tree on another folder reads it.",
    )
}

fn tree_help() -> String {
    t(
        "The computer's folders, from its drives down: the arrows move through them without reading any file. Leaving the tree on another folder reads it, and Enter reads it and goes to the list. A whole drive is read by Enter alone, since that takes long.",
    )
}

fn refresh_help() -> String {
    fill(
        &t("Reads the folder again, as {0} does, and goes to the list."),
        &[&key(DialogKey::ReadAgain)],
    )
}

/// Keeps `list`, a list box, from selecting the next item that starts with a letter or a digit
/// pressed with Ctrl, Control on a Mac, as it does with the key alone: a chord nothing answers
/// there, Ctrl+T in a file browser or the Mac's Control-M, would change what is selected, and
/// heard. Windows's list box takes the character Ctrl types; the Mac's takes the key-down, which
/// it answers only once Namplivi let it go. Windows's list view, tree view and drop-down list,
/// and the Mac's list with Command, take neither.
pub(crate) fn keep_chords_from_selecting(list: &ListBox) {
    if cfg!(windows) {
        // With Alt too it is AltGr, which types the character itself; the arrows and the other
        // keys that type nothing come here too, and go on.
        list.on_char(|event| {
            let chord = matches!(&event, WindowEventData::Keyboard(key)
                if key.event.control_down()
                    && !key.event.alt_down()
                    && key.get_key_code().is_some_and(|code| code < WXK_START));
            event.skip(!chord);
        });
    } else {
        list.on_key_down(|event| {
            let chord = matches!(&event, WindowEventData::Keyboard(key)
            if crate::platform::mac_control_down(key.event.get_raw_key_flags())
                && !key.event.control_down()
                && !key.event.alt_down()
                && key.get_key_code().is_some_and(|code| {
                    u8::try_from(code).is_ok_and(|code| code.is_ascii_alphanumeric())
                }));
            event.skip(!chord);
        });
    }
}

/// `dialog_key` as this system writes it.
fn key(dialog_key: DialogKey) -> String {
    dialog_key.written(crate::platform::current())
}

/// The browser's keys to the folder, to the search and to read the folder again, as its help
/// names them.
fn browsing_keys() -> [String; 3] {
    DialogKey::BROWSER.map(key)
}

/// What a model of the recent format offers: several sizes, one chosen at load time.
fn sizes_help() -> String {
    t(
        "A model published in the recent format holds several sizes: the list “Model size to load” offers them, the largest chosen by default. A reduced size costs less computation and sounds slightly less close. The size is fixed at load time: the engine never changes it while the sound plays.",
    )
}

/// What the user chose: the file to load, if any, the last folder the browser read, chosen
/// or not, where it opens next, and the preview's two boxes as they were left.
pub struct Chosen {
    pub file: Option<Facts>,
    pub folder_read: Option<PathBuf>,
    pub choices: Choices,
}

/// A folder being read, off the UI thread.
struct Reading {
    cancelled: Arc<AtomicBool>,
    result: Receiver<ScanResult>,
    folder: PathBuf,
    /// Set once the folder is known to be there.
    found: Arc<AtomicBool>,
    since: Instant,
    /// Whether the user was told of it.
    said: bool,
    /// Whether the list is named by it.
    named: bool,
}

#[derive(Default)]
struct State {
    catalog: Vec<CatalogEntry>,
    /// Indexes into `catalog` of the entries the search finds, in list order.
    matches: Vec<usize>,
    reading: Option<Reading>,
    /// The folder `catalog` was read in, or the one the browser opened on.
    folder: String,
    /// The last folder a read found; a read left unfinished still counts.
    read: Option<PathBuf>,
    chosen: Option<Facts>,
    /// The trial the details were written for: they are written again when the window puts
    /// another in force.
    heard: Option<Trial>,
    /// Closing as if cancelled, its tab gone.
    cancelled: bool,
    /// The block's own file, selected when the first folder read lists it.
    block_file: Option<PathBuf>,
}

impl State {
    /// Stops the reading under way, if there is one.
    fn stop_reading(&mut self) {
        if let Some(reading) = self.reading.take() {
            reading.cancelled.store(true, Ordering::Relaxed);
            if reading.found.load(Ordering::Relaxed) {
                self.read = Some(reading.folder);
            }
        }
    }
}

struct Controls {
    dialog: Dialog,
    panel: Panel,
    folder: TextCtrl,
    query: TextCtrl,
    tree: Rc<FolderPicker>,
    count: StaticText,
    list: ListBox,
    details: TextCtrl,
    size_caption: StaticText,
    /// Shown only for a container that offers several sizes.
    size: Choice,
    /// The path of the model the size list was filled for: it is filled again only when the
    /// selected model changes, so a size already chosen is never lost.
    sizes_of: RefCell<String>,
    preview: CheckBox,
    alone: CheckBox,
    load: Button,
    kind: &'static Description,
    previewer: Rc<dyn Previewer>,
    /// Measures the models listed.
    loudness: Loudness,
    /// Why "Listen alone" is greyed, when it is: the details of a file say it first, checked or
    /// not, since a greyed box is skipped by Tab.
    alone_hindrance: Option<String>,
}

impl Controls {
    fn selected<'a>(&self, state: &'a State) -> Option<&'a CatalogEntry> {
        let index = self.list.get_selection()? as usize;
        state.matches.get(index).map(|&i| &state.catalog[i])
    }

    /// The list brought up to the search, the selection kept when its model is still found.
    fn refresh(&self, state: &mut State) {
        let selected = self.selected(state).map(|e| e.relative.clone());
        self.refresh_on(state, selected);
    }

    /// The list brought up to the search, selected on the entry listed as `selected` when it is
    /// found, on the first otherwise.
    fn refresh_on(&self, state: &mut State, selected: Option<String>) {
        let found: Vec<usize> = search(&state.catalog, &self.query.get_value())
            .into_iter()
            .map(|entry| {
                state
                    .catalog
                    .iter()
                    .position(|e| std::ptr::eq(e, entry))
                    .expect("from the catalog")
            })
            .collect();
        state.matches = found;
        let labels: Vec<String> = state
            .matches
            .iter()
            .map(|&i| state.catalog[i].label())
            .collect();
        let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
        self.list.set_items(&labels);
        if !state.matches.is_empty() {
            let at = state
                .matches
                .iter()
                .position(|&i| Some(&state.catalog[i].relative) == selected.as_ref())
                .unwrap_or(0);
            self.list.set_selection(at as u32, true);
        }
        self.write_count(state);
        self.show_details(state);
    }

    /// The line that names the list: the reading under way, when it names it, or how many files the
    /// search finds. The screen reader says that name as the list takes the focus: a reading that
    /// has just started leaves the files read before counted, and names the list by its kind alone
    /// when there are none.
    fn write_count(&self, state: &State) {
        let count = match &state.reading {
            Some(reading) if reading.named => (self.kind.reading)(),
            Some(_) if state.catalog.is_empty() => (self.kind.files)(),
            _ => (self.kind.count)(state.matches.len()),
        };
        self.count.set_label(&count);
    }

    /// Names the list by the reading once the user was told of it, unless the list has the focus:
    /// JAWS says the new name of a focused list, the same words a second time.
    fn name_by_reading(&self, state: &mut State) {
        if let Some(reading) = &mut state.reading
            && reading.said
            && !reading.named
            && !self.list.has_focus()
        {
            reading.named = true;
            self.write_count(state);
        }
    }

    /// Says that the folder is being read, over the open dialog.
    fn say_reading(&self, state: &mut State) {
        if let Some(reading) = &mut state.reading {
            reading.said = true;
        }
        say(&(self.kind.reading)());
    }

    /// The details of the selection, after the preview has been asked to hear it.
    fn show_details(&self, state: &mut State) {
        let entry = self.selected(state);
        self.fill_sizes(entry);
        let size = self.chosen_size();
        let trial = entry
            .filter(|_| self.preview.get_value())
            .map(|entry| (self.kind.trial)(entry, size));
        let file = entry.map_or("", |e| e.relative.as_str());
        self.previewer
            .hear(trial.clone(), file, self.alone.get_value());
        state.heard = trial;
        self.write_details(state);
    }

    /// The details of the selection, the trial heard first said when there is something to say.
    fn write_details(&self, state: &State) {
        let entry = self.selected(state);
        let model = entry.and_then(|e| e.info.as_ref().ok()?.model());
        let text = match (entry, model, self.chosen_size()) {
            (None, ..) => (self.kind.helps.window)(),
            (Some(_), Some(info), Some(size)) => info
                .at_size(size)
                .map_or_else(|| info.details(), |sized| sized.details()),
            (Some(entry), ..) => entry.details(),
        };
        let notes: Vec<String> = self
            .alone_hindrance
            .clone()
            .into_iter()
            .chain(state.heard.as_ref().and_then(Trial::note))
            .collect();
        let text = if entry.is_some() && !notes.is_empty() {
            format!("{}\n{text}", notes.join("\n"))
        } else {
            text
        };
        self.details.set_value(&text.replace('\n', "\r\n"));
        self.enable_load(
            entry.is_some_and(|e| e.info.is_ok()),
            state.reading.is_some(),
        );
    }

    /// Load available for a `readable` selection. Greyed, it would lose the focus: while a folder
    /// is read it stays available when it has the focus, its press then saying so, and with
    /// nothing to load it hands the focus to the search.
    fn enable_load(&self, readable: bool, reading: bool) {
        let focused = self.load.has_focus();
        if focused && !readable {
            self.query.set_focus();
        }
        self.load.enable(readable && (focused || !reading));
    }

    /// The size list brought to the selected model: shown, filled and on its default size for a
    /// container of several sizes, hidden otherwise.
    fn fill_sizes(&self, entry: Option<&CatalogEntry>) {
        let info = entry.and_then(|e| e.info.as_ref().ok()?.model());
        let path = info.map(|i| i.path.clone()).unwrap_or_default();
        if *self.sizes_of.borrow() == path {
            return;
        }
        *self.sizes_of.borrow_mut() = path;
        self.size.clear();
        let offered = info.filter(|i| i.sizes.len() > 1);
        if let Some(info) = offered {
            for size in (0..info.sizes.len()).filter_map(|i| info.at_size(i)) {
                self.size.append(&size.size_label());
            }
            if let Some(default) = info.default_size() {
                self.size.set_selection(default as u32);
            }
        }
        let shown = offered.is_some();
        if self.size.is_shown() != shown {
            self.size_caption.show(shown);
            self.size.show(shown);
            self.panel.layout();
        }
    }

    /// The size chosen in the list, when it is shown.
    fn chosen_size(&self) -> Option<usize> {
        self.size
            .is_shown()
            .then(|| self.size.get_selection())
            .flatten()
            .map(|i| i as usize)
    }

    /// Reads the folder typed in the field, off the UI thread. What was read before stays until the
    /// result arrives: emptied meanwhile, the list would lose its selection, the size list its
    /// choice and the focus, and the preview would stop.
    fn read_folder(&self, state: &mut State) {
        state.stop_reading();
        let typed = self.folder.get_value();
        let folder = std::path::absolute(&typed).unwrap_or_else(|_| PathBuf::from(&typed));
        app_log::write(
            LogKind::Event,
            &format!("browser reads {}", folder.display()),
        );
        if folder.is_absolute() {
            self.tree.show(&folder);
        }
        let (kind, loudness) = (self.kind, self.loudness.clone());
        let found = Arc::new(AtomicBool::new(false));
        let cancelled = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::channel();
        let (flag, there, read) = (cancelled.clone(), found.clone(), folder.clone());
        std::thread::spawn(move || {
            there.store(read.is_dir(), Ordering::Relaxed);
            let _ = sender.send(read_folder(kind, &read, &loudness, &flag));
        });
        state.reading = Some(Reading {
            cancelled,
            result: receiver,
            folder,
            found,
            since: Instant::now(),
            said: false,
            named: false,
        });
        self.write_count(state);
        self.write_details(state);
    }

    /// As [`Controls::read_folder`], the focus on the list without waiting for the result: the file
    /// selected then is read there, and a focus the user moves meanwhile stays where it went.
    fn read_folder_on_the_list(&self, state: &mut State) {
        self.read_folder(state);
        self.list.set_focus();
    }

    /// Reads the folder chosen in the tree.
    fn read_the_tree(&self, state: &mut State) {
        if let Some(folder) = self.tree.selected() {
            self.folder.set_value(&folder.display().to_string());
            self.read_folder_on_the_list(state);
        }
    }

    /// Reads the folder the user left the tree on, if it is another one. The focus taken by another
    /// window leaves nothing.
    fn read_if_the_tree_is_left(&self, state: &mut State) {
        if !self.tree.has_focus()
            && crate::platform::focus_within(self.dialog.get_handle())
            && let Some(folder) = self.tree.left_on()
        {
            self.folder.set_value(&folder.display().to_string());
            self.read_folder(state);
        }
    }

    /// The file `path`, a model at `size` or at its largest, read again: the file may have changed
    /// since the folder was read. The dialog closes on success; a file that cannot be read, or no
    /// longer offers that size, is explained in the details.
    fn accept(&self, state: &mut State, path: &str, size: Option<usize>) {
        let read = (self.kind.read)(Path::new(path)).and_then(|facts| match (facts, size) {
            (Facts::Model(info), Some(size)) => info
                .at_size(size)
                .map(Facts::Model)
                .ok_or_else(|| t("Unknown NAM model size.")),
            (facts, _) => Ok(facts),
        });
        match read {
            Ok(info) => {
                if let Some(dir) = Path::new(info.path()).parent() {
                    state.folder = dir.display().to_string();
                }
                state.chosen = Some(info);
                self.dialog.end_modal(ID_OK);
            }
            Err(error) => {
                self.count.set_label(&t("Reading failed; see the details."));
                self.details
                    .set_value(&format!("{}\r\n{path}\r\n{error}", t("Unreadable file")));
                self.details.set_focus();
                // JAWS says nothing of the text of the field that takes the focus.
                say(&error);
            }
        }
    }
}

/// Says `text` over the open dialog, whose announcements would otherwise wait for it to close.
fn say(text: &str) {
    crate::with_window(|w| {
        w.announce(Announcement::FolderBeingRead, text, Priority::Urgent);
    });
}

/// Reads the files of `kind` in `folder` and its subfolders; the models found are then measured in
/// the background by `loudness`. `None` once `cancelled` is set.
pub(crate) fn read_folder(
    kind: &Description,
    folder: &Path,
    loudness: &Loudness,
    cancelled: &AtomicBool,
) -> ScanResult {
    let scan = nam_file::scan_files(folder, kind.extension, kind.read, cancelled)?;
    if let Ok(scan) = &scan {
        let found = scan
            .entries
            .iter()
            .filter_map(|e| e.info.as_ref().ok()?.model());
        loudness.measure(&found.flat_map(to_measure).collect::<Vec<_>>());
    }
    Some(scan)
}

/// How `file` is listed in `scan`, when the scan found it.
fn listed_as(scan: &Scan, file: &Path) -> Option<String> {
    let file = std::path::absolute(file).ok()?;
    scan.entries
        .iter()
        .find(|e| same_path(&scan.folder.join(&e.relative), &file))
        .map(|e| e.relative.clone())
}

/// Shows the browser over `parent`, reading the folder `initial` at once unless it is blank, the
/// list on `block_file`, the block's own file, when that first read finds it.
pub fn show(
    parent: &dyn WxWidget,
    kind: FileKind,
    initial: &str,
    block_file: Option<&Path>,
    choices: Choices,
    previewer: Rc<dyn Previewer>,
    loudness: Loudness,
) -> Chosen {
    let kind = kind.description();
    let dialog = Dialog::builder(parent, &(kind.title)())
        .with_size(820, 700)
        .build();
    crate::window::answer_emergency_mute(&dialog);
    let panel = Panel::builder(&dialog).build();
    panel.set_label("");
    let labels = Labels::new(kind);
    let helps = &kind.helps;
    let alone_hindrance = previewer.alone_hindrance();
    let caption = |text: &str| StaticText::builder(&panel).with_label(text).build();
    let sizer = BoxSizer::builder(Orientation::Vertical).build();
    let grow = SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom;

    let folder_caption = caption(&labels.folder);
    let folder = TextCtrl::builder(&panel)
        .with_value(initial)
        .with_style(TextCtrlStyle::ProcessEnter)
        .build();
    let choose = Button::builder(&panel).with_label(&labels.choose).build();
    let refresh = Button::builder(&panel).with_label(&labels.refresh).build();
    let query_caption = caption(&labels.query);
    let query = TextCtrl::builder(&panel).build();
    let tree_caption = caption(&labels.tree);
    let tree = FolderPicker::new(&panel, &plain(&labels.tree));
    let count = caption(&t("Type a folder or open a file."));
    let list = ListBox::builder(&panel).build();
    let details_caption = caption(&labels.details);
    let details = TextCtrl::builder(&panel)
        .with_value(&(helps.window)())
        .with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly)
        .build();
    // A recent model packs several sizes. One is chosen here and never changes afterwards: the
    // engine loads that size and swaps nothing while the sound plays.
    let size_caption = caption(&labels.size);
    let size = Choice::builder(&panel).build();
    crate::platform::keep_drop_down_from_a_still_pointer(size.get_handle());
    size_caption.show(false);
    size.show(false);
    let preview = CheckBox::builder(&panel)
        .with_label(&labels.preview)
        .build();
    preview.set_value(choices.preview);
    let alone = CheckBox::builder(&panel).with_label(&labels.alone).build();
    alone.set_value(choices.alone);
    // Nothing loaded to hear the response with: only the whole chain can be heard.
    alone.enable(alone_hindrance.is_none());
    alone.show(kind.alone);
    let open = Button::builder(&panel).with_label(&labels.open).build();
    let load = Button::builder(&panel)
        .with_id(ID_OK)
        .with_label(&labels.load)
        .build();
    let cancel = Button::builder(&panel)
        .with_id(ID_CANCEL)
        .with_label(&t("Cancel"))
        .build();
    load.set_default();
    load.enable(false);
    dialog.set_escape_id(ID_CANCEL);

    sizer.add(&folder_caption, 0, SizerFlag::All, 8);
    sizer.add(&folder, 0, grow, 8);
    let folder_buttons = BoxSizer::builder(Orientation::Horizontal).build();
    folder_buttons.add(&choose, 0, SizerFlag::All, 4);
    folder_buttons.add(&refresh, 0, SizerFlag::All, 4);
    sizer.add_sizer(&folder_buttons, 0, SizerFlag::AlignRight, 4);
    sizer.add(&query_caption, 0, SizerFlag::All, 8);
    sizer.add(&query, 0, grow, 8);
    sizer.add(&tree_caption, 0, SizerFlag::All, 8);
    sizer.add(tree.control(), 1, grow, 8);
    sizer.add(&count, 0, SizerFlag::All, 8);
    sizer.add(&list, 1, grow, 8);
    sizer.add(&details_caption, 0, SizerFlag::All, 8);
    sizer.add(&details, 1, grow, 8);
    let size_row = BoxSizer::builder(Orientation::Horizontal).build();
    size_row.add(
        &size_caption,
        1,
        SizerFlag::AlignCenterVertical | SizerFlag::Right,
        8,
    );
    size_row.add(&size, 2, SizerFlag::Expand, 0);
    sizer.add_sizer(&size_row, 0, grow, 8);
    let boxes = BoxSizer::builder(Orientation::Horizontal).build();
    boxes.add(&preview, 0, SizerFlag::All, 4);
    boxes.add(&alone, 0, SizerFlag::All, 4);
    sizer.add_sizer(&boxes, 0, grow, 8);
    let buttons = BoxSizer::builder(Orientation::Horizontal).build();
    buttons.add(&open, 0, SizerFlag::All, 4);
    buttons.add(&load, 0, SizerFlag::All, 4);
    buttons.add(&cancel, 0, SizerFlag::All, 4);
    sizer.add_sizer(&buttons, 0, SizerFlag::AlignRight | SizerFlag::All, 4);
    panel.set_sizer(sizer, true);
    let dialog_sizer = BoxSizer::builder(Orientation::Vertical).build();
    dialog_sizer.add(&panel, 1, SizerFlag::Expand, 0);
    dialog.set_sizer(dialog_sizer, true);

    let controls = Rc::new(Controls {
        dialog,
        panel,
        folder,
        query,
        tree,
        count,
        list,
        details,
        size_caption,
        size,
        sizes_of: RefCell::new(String::new()),
        preview,
        alone,
        load,
        kind,
        previewer,
        loudness,
        alone_hindrance,
    });
    let state = Rc::new(RefCell::new(State {
        folder: initial.to_string(),
        block_file: block_file.map(Path::to_path_buf),
        ..State::default()
    }));
    let timer = Timer::new(&dialog);

    macro_rules! with {
        ($($name:ident),*; $body:expr) => {{
            $(let $name = $name.clone();)*
            $body
        }};
    }
    with!(controls, state; folder.on_text_enter(move |event| {
        event.skip(false);
        controls.read_folder(&mut state.borrow_mut());
    }));
    with!(controls, state; refresh.on_click(move |_| {
        controls.read_folder_on_the_list(&mut state.borrow_mut());
    }));
    with!(controls, state; choose.on_click(move |_| {
        let title = (controls.kind.picker)();
        let picker = DirDialog::builder(&controls.dialog, &title, &controls.folder.get_value())
            .build();
        if picker.show_modal() == ID_OK
            && let Some(path) = picker.get_path()
        {
            controls.folder.set_value(&path);
            controls.read_folder_on_the_list(&mut state.borrow_mut());
        }
    }));
    with!(controls, state; open.on_click(move |_| {
        let (message, wildcard) = (controls.kind.open)();
        let picker = FileDialog::builder(&controls.dialog)
            .with_message(&message)
            .with_default_dir(&state.borrow().folder)
            .with_wildcard(&wildcard)
            .with_style(FileDialogStyle::Open | FileDialogStyle::FileMustExist)
            .build();
        if picker.show_modal() == ID_OK
            && let Some(path) = picker.get_path()
        {
            controls.accept(&mut state.borrow_mut(), &path, None);
        }
    }));
    with!(controls, state; query.on_text_changed(move |_| {
        controls.refresh(&mut state.borrow_mut());
    }));
    with!(controls, state; list.on_selection_changed(move |_| {
        controls.show_details(&mut state.borrow_mut());
    }));
    // Another size is another model to hear.
    with!(controls, state; size.on_selection_changed(move |_| {
        controls.show_details(&mut state.borrow_mut());
    }));
    with!(controls, state; preview.on_toggled(move |_| {
        controls.show_details(&mut state.borrow_mut());
    }));
    with!(controls, state; alone.on_toggled(move |_| {
        controls.show_details(&mut state.borrow_mut());
    }));
    {
        let field = controls.folder;
        controls
            .tree
            .on_moved(move |folder| field.set_value(&folder.display().to_string()));
    }
    let accept_selected = {
        let controls = controls.clone();
        let state = state.clone();
        move || {
            // Enter in the tree presses the dialog's default button.
            if controls.tree.has_focus() {
                controls.read_the_tree(&mut state.borrow_mut());
                return;
            }
            controls.read_if_the_tree_is_left(&mut state.borrow_mut());
            if state.borrow().reading.is_some() {
                controls.say_reading(&mut state.borrow_mut());
                return;
            }
            let path = {
                let state = state.borrow();
                controls
                    .selected(&state)
                    .and_then(|e| e.info.as_ref().ok())
                    .map(|info| info.path().to_string())
            };
            if let Some(path) = path {
                let size = controls.chosen_size();
                controls.accept(&mut state.borrow_mut(), &path, size);
            }
        }
    };
    {
        let accept = accept_selected.clone();
        controls.list.on_item_double_clicked(move |_| accept());
    }
    {
        let accept = accept_selected.clone();
        // Consumed: the dialog's own OK handler would close it without a model.
        controls.load.on_click(move |event| {
            event.event.skip(false);
            accept();
        });
    }
    // The browser's own keys, wherever the focus is inside it.
    let keys = {
        let controls = controls.clone();
        let state = state.clone();
        move |chord: Chord| -> bool {
            let platform = crate::platform::current();
            // Ctrl with the key, whatever else is held: Ctrl+Shift+L goes to the folder too.
            let own = DialogKey::BROWSER
                .into_iter()
                .find(|own| chord.ctrl && own.chord(platform).key == chord.key);
            match own {
                Some(DialogKey::FolderField) => {
                    controls.folder.set_focus();
                    controls.folder.select_all();
                }
                Some(DialogKey::Search) => {
                    controls.query.set_focus();
                    controls.query.select_all();
                }
                Some(DialogKey::ReadAgain) => controls.read_folder(&mut state.borrow_mut()),
                // F5 is the sound's, as everywhere.
                _ => return answer_audio_chord(chord),
            }
            true
        }
    };
    let keys = Rc::new(keys);
    let handler = |down_to_list: bool| {
        let keys = keys.clone();
        let controls = controls.clone();
        let state = state.clone();
        move |event: WindowEventData| {
            if let WindowEventData::Keyboard(key) = &event {
                let raw = &key.event;
                let Some(code) = raw.get_key_code() else {
                    return;
                };
                // A Down without the extended-key flag reads as the keypad's, as a posted key
                // or the keypad without Num Lock gives it: both are Down here.
                if down_to_list
                    && (code == WXK_DOWN || code == WXK_NUMPAD_DOWN)
                    && !state.borrow().matches.is_empty()
                {
                    event.skip(false);
                    controls.list.set_focus();
                    return;
                }
                let chord = chord_of(raw);
                if let Some(chord) = chord
                    && keys(chord)
                {
                    event.skip(false);
                }
            }
        }
    };
    controls.folder.on_key_down(handler(false));
    controls.query.on_key_down(handler(true));
    controls.list.on_key_down(handler(false));
    with!(controls, keys; controls.tree.clone().control().on_key_down(move |event| {
        if let WindowEventData::Keyboard(key) = &event
            && let Some(chord) = chord_of(&key.event)
            && (controls.tree.tab_away(chord) || keys(chord))
        {
            event.skip(false);
        }
    }));
    // With the default button greyed, Enter reaches the tree itself.
    with!(controls, state; controls.tree.clone().control().on_key_up(move |event| {
        if let WindowEventData::Keyboard(key) = &event
            && chord_of(&key.event).is_some_and(|chord| chord.accelerator() == "Enter")
        {
            controls.read_the_tree(&mut state.borrow_mut());
        }
    }));
    keep_chords_from_selecting(&controls.list);
    controls.details.on_key_down(handler(false));
    controls.size.on_key_down(handler(false));
    controls.preview.on_key_down(handler(false));
    controls.alone.on_key_down(handler(false));
    // A button that has the focus takes the keys first: without this, Ctrl+F, Ctrl+L, Ctrl+R
    // and F5 do nothing from it.
    for button in [choose, refresh, open, controls.load, cancel] {
        button.on_key_down(handler(false));
    }

    with!(controls, state; timer.on_tick(move |_| {
        if controls.previewer.gone() {
            let mut state = state.borrow_mut();
            if !state.cancelled {
                state.cancelled = true;
                state.chosen = None;
                controls.dialog.end_modal(ID_CANCEL);
            }
            return;
        }
        // The engine may have refused what the selection asked for: the details say why.
        let in_force = controls.previewer.in_force();
        if state.borrow().heard.is_some() && state.borrow().heard != in_force {
            let mut state = state.borrow_mut();
            state.heard = in_force;
            controls.write_details(&state);
        }
        controls.read_if_the_tree_is_left(&mut state.borrow_mut());
        if let Some(told) = controls.tree.pulse() {
            say(&told);
        }
        let (arrived, long) = match &state.borrow().reading {
            Some(reading) => (
                reading.result.try_recv().ok(),
                !reading.said && reading.since.elapsed() >= READING_SAID_AFTER,
            ),
            None => return,
        };
        let Some(arrived) = arrived else {
            if long {
                controls.say_reading(&mut state.borrow_mut());
            }
            controls.name_by_reading(&mut state.borrow_mut());
            return;
        };
        let mut state = state.borrow_mut();
        state.stop_reading();
        match arrived {
            None => {}
            Some(Ok(scan)) => {
                let block_file = state.block_file.take();
                let listed = controls
                    .selected(&state)
                    .map(|entry| Path::new(&state.folder).join(&entry.relative))
                    .or(block_file)
                    .and_then(|file| listed_as(&scan, &file));
                state.folder = scan.folder.display().to_string();
                state.catalog = scan.entries;
                controls.refresh_on(&mut state, listed);
            }
            Some(Err(error)) => {
                state.catalog.clear();
                controls.refresh_on(&mut state, None);
                controls.count.set_label(&t("Reading failed; see the details."));
                controls.details.set_value(&error);
                say(&error);
            }
        }
    }));

    dialog.centre();
    if initial.trim().is_empty() {
        controls.folder.set_focus();
    } else {
        controls.read_folder_on_the_list(&mut state.borrow_mut());
    }
    timer.start(POLL_MS, false);
    let _keys = crate::any_control_keys::register(dialog, {
        let (folder, query) = (controls.folder, controls.query);
        move || folder.has_focus() || query.has_focus()
    });
    let c = controls.clone();
    let _help = crate::help_keys::register(dialog, move || {
        crate::help_keys::of_focused(
            &[
                (&c.folder, helps.folder),
                (&choose, helps.choose),
                (&refresh, refresh_help),
                (&c.query, helps.query),
                (c.tree.control(), tree_help),
                (&c.list, helps.list),
                (&c.details, helps.details),
                (&c.size, sizes_help),
                (&c.preview, helps.preview),
                (&c.alone, helps.alone),
                (&open, helps.open),
                (&c.load, helps.load),
            ],
            helps.window,
        )
    });
    dialog.show_modal();
    timer.stop();
    state.borrow_mut().stop_reading();
    dialog.destroy();
    let mut state = state.borrow_mut();
    Chosen {
        file: state.chosen.take(),
        folder_read: state.read.take(),
        choices: Choices {
            preview: controls.preview.get_value(),
            alone: controls.alone.get_value(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::mnemonics::assert_unique_in_every_language;

    #[test]
    fn the_browser_letters_are_unique_in_every_language() {
        for kind in [
            FileKind::Model,
            FileKind::ImpulseResponse,
            FileKind::Chain,
            FileKind::Preset,
        ] {
            assert_unique_in_every_language(|| {
                Labels::new(kind.description())
                    .all()
                    .map(String::from)
                    .to_vec()
            });
        }
    }
}
