//! The main window: the menu bar built from the command registry, the chain, the selected
//! node's settings, the keyboard help, the Journal's window, and the pulse that hands
//! announcements to the speech channel.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::sync::atomic::Ordering;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use namplivi_core::about;
use namplivi_core::announcements::{
    Announcement, AnnouncementPolicy, CheckToggle, DropReason, Event, EventKey, Front, Priority,
    QuietKey, SpeechGate, Trace, Utterance, Verbosity, check_state_said, due,
};
use namplivi_core::audio::first;
use namplivi_core::audio::history::History;
use namplivi_core::audio::{
    AudioConfiguration, ChordEffect, Outcome, Registration, Request, Say, State, Transport, Work,
    absent_driver_text, driver_reset_text, system_chord_effect,
};
use namplivi_core::availability::{Hindrance, Situation};
use namplivi_core::block_types::{addable, added_processor, name_from_file, proposed_name};
use namplivi_core::chain::{Chain, NameError, NodeKind, Processor};
use namplivi_core::channel;
use namplivi_core::chord::{Chord, Key};
use namplivi_core::commands::{
    Command, CommandId, Menu as MenuId, MenuEntry, MenuKind, Registry, Role, Scope,
};
use namplivi_core::dialog_keys::DialogKey;
use namplivi_core::emergency::{EmergencyMute, Press};
use namplivi_core::features::Features;
use namplivi_core::help::{HelpPress, HelpPresses, block_help, help_text};
use namplivi_core::impulse::{self, ImpulseResponseAsset};
use namplivi_core::journal::{self, entry_text, technical_text};
use namplivi_core::kept_files::KeptFiles;
use namplivi_core::key_fate::{self, Fate, Focus, Place};
use namplivi_core::lane_levels;
use namplivi_core::log::LogKind;
use namplivi_core::manual;
use namplivi_core::meter::{Accepted, Context, Meter, Notice, StatusMemory};
use namplivi_core::model::Facts;
use namplivi_core::model::{
    Admission, Consents, ModelAsset, ModelInfo, chosen_text, consent_question, refusal_text,
};
use namplivi_core::palette::{self, Target};
use namplivi_core::parameters;
use namplivi_core::platform::Platform;
use namplivi_core::preview::Choices;
use namplivi_core::session::{ParameterAddress, Session};
use namplivi_core::settings::{NotSaved, Settings};
use namplivi_core::sound_settings::SoundSettings;
use namplivi_core::state_package::InputMode;
use namplivi_core::tabs::{InstanceId, TabKind, project_name, window_title};
use namplivi_core::text::t;
use namplivi_core::text::{
    LanguageInfo, command_help, command_label, fill, language_name, languages, menu_title, plain,
    submenu_title,
};
use namplivi_core::voiceover::Unsaid;
use wxdragon::prelude::*;
use wxdragon::timer::Timer;

use crate::add_dialog::{self, NewBlock};
use crate::app_log;
use crate::audio_dialog;
use crate::audio_status_window::AudioStatusWindow;
#[cfg(target_os = "macos")]
use crate::chain_outline::ChainTree;
#[cfg(not(target_os = "macos"))]
use crate::chain_tree::ChainTree;
use crate::compact_row::CompactRow;
use crate::engine::remote::{Incoming, Listener, Refusal, Remote, RemoteEvent, RemoteWorker};
use crate::engine::{self, Contract, DeviceEvent, Devices, Engine, Job, Loudness, Reply, Worker};
use crate::file_browser::{self, FileKind};
use crate::journal_window::{self, JournalWindow};
use crate::nam_meter::{Action, MeterWindow};
use crate::palette_dialog;
use crate::parameter_pane::{PaneEvent, ParameterPane};
use crate::platform::{self, AlertButton, KeyFate};
use crate::speech::{FAKE_VOICE, Speech, Voice};
use crate::value_field::ValueField;

mod compact_settings;
mod focus_return;
mod folders;
mod global_settings;
mod help;
mod language;
mod listening;
mod meter;
mod models_beside;
mod pan;
mod presets;
mod preview;
mod project_files;
mod projects;
mod remote_commands;
mod sound;
mod start;
mod startup;
#[cfg(target_os = "macos")]
mod tab_strip;
mod tabs;
pub mod tone3000;
mod tuner;
mod updates;
mod volume;
mod welcome;

use focus_return::Origin;
use global_settings::{Global, GlobalSettings, input_mode_label_text};
pub(crate) use help::TextHelp;
use preview::BrowsedBlock;
use tabs::TabbedSession;

const PULSE_MS: i32 = 50;
/// How often the counters of the engines that play are read, the local one's and the instances'.
const TELEMETRY_MS: u64 = 250;
/// How often the meter's report is read while a measurement collects.
const METER_POLL_MS: u64 = 150;
/// How long closing the window waits for the engine to close the device.
const SHUTDOWN_LIMIT: Duration = Duration::from_secs(3);
const FIRST_COMMAND_ID: i32 = ID_HIGHEST + 1;
/// The chain's height in pixels, whatever the settings pane below it takes.
const TREE_MIN_HEIGHT: i32 = 150;

pub struct MainWindow {
    frame: Frame,
    /// The code of the language the interface speaks.
    language: RefCell<String>,
    languages: Vec<LanguageInfo>,
    registry: Registry,
    /// The tabs, through which `session` reaches the current tab's session.
    session: TabbedSession,
    /// The tabs as the window shows them: one page per tab, in the same order.
    notebook: Notebook,
    /// Each tab's page, in the tabs' order.
    pages: RefCell<Vec<Rc<Page>>>,
    settings: RefCell<Settings>,
    settings_path: Option<PathBuf>,
    /// The compact settings are on: every tab shows the compact row in place of the pane.
    compact: Cell<bool>,
    policy: RefCell<AnnouncementPolicy>,
    /// The Journal's window while it is open, kept in step with the policy's journal on every
    /// pulse, and where the focus goes back as it closes.
    journal: RefCell<Option<(Rc<JournalWindow>, Origin)>>,
    journal_active: Cell<bool>,
    /// The diagnostic log, which "Open the log folder" selects; `None`: no data folder.
    log_path: Option<PathBuf>,
    /// Where Help > Manual writes the manual; `None`: no data folder.
    data_folder: Option<PathBuf>,
    rescue_path: Option<PathBuf>,
    session_path: Option<PathBuf>,
    /// What this run keeps for the next start.
    kept: startup::Kept,
    gate: RefCell<SpeechGate>,
    voice: RefCell<Option<Voice>>,
    /// `--fake-voice`: announcements go to the fake voice, and the interface sound stays off.
    fake_voice: bool,
    no_system_shortcut: bool,
    /// `--no-first-launch`: nothing is shown by itself for the first time either (`shown_once`).
    no_first_launch: bool,
    clock: Instant,
    active: Cell<bool>,
    menu_open: Cell<bool>,
    /// The menu bar greys what cannot act: a menu is open, or was when it last changed.
    greyed: Cell<bool>,
    /// The menus open in the menus' loop, a submenu counting apart: the last one closing ends
    /// the greying, still inside the loop.
    menus_open: Cell<u32>,
    modal_depth: Cell<u32>,
    /// A start of the sound waits for the user's answer to macOS about the audio input.
    start_awaits_access: Cell<bool>,
    /// When an announcement was last handed to the voice.
    last_said: Cell<u64>,
    /// The window closes once its last questions are answered.
    closing: Cell<bool>,
    /// While a file browser's command runs, from its opening to its file applied: the browser's
    /// tab stays in front, as the file chosen goes to the block of that tab.
    browsing: Cell<u32>,
    /// Instances linked while a dialog or a browser's command ran, whose tabs come to the front
    /// once it ends.
    held_fronts: RefCell<Vec<InstanceId>>,
    /// The general volume moves while one of its keys is held: its release ends the gesture.
    volume_key_held: Cell<Option<CommandId>>,
    /// The command of the output's level whose key is still down since the press it answered.
    output_key_held: Cell<Option<CommandId>>,
    pulse_timer: Timer<Frame>,
    /// Namplivi's own update: the question of the start, and the flow while it runs.
    updates: RefCell<namplivi_core::updates::Updates>,
    /// The installation of the plugins the application carries, until its outcomes arrive.
    plugins: RefCell<Option<Receiver<Vec<platform::plugins::Outcome>>>>,
    /// The configuration applied in "Audio configuration…", kept in the settings.
    audio: RefCell<AudioConfiguration>,
    /// Whether `audio` was applied, at this run or before it: otherwise it is what a first launch
    /// proposes, and nothing plays on it.
    applied: Cell<bool>,
    /// "Audio configuration…" stands in for a start of the sound: applying it starts it.
    starts_once_applied: Cell<bool>,
    /// The machine's sound settings, kept in the settings and shared with every linked instance: the
    /// channel's threads say them in each welcome.
    sound: Arc<Mutex<SoundSettings>>,
    /// The project open: where Ctrl+S writes, and whether there are changes to protect.
    document: RefCell<namplivi_core::project::Document>,
    /// The project opened as a neighbour whose name is still to be said, once its chain is loaded.
    to_name: Cell<Option<PathBuf>>,
    refused_neighbour: RefCell<Option<project_files::RefusedNeighbour>>,
    transport: RefCell<Transport>,
    /// The emergency mute's chord, its delays and whether it holds the linked instances cut,
    /// which the channel's welcomes say to a new instance.
    emergency: RefCell<EmergencyMute>,
    /// Loaded on the first audio command or device look-up, never at start.
    engine: RefCell<Option<Arc<Engine>>>,
    worker: RefCell<Option<Worker>>,
    /// The device list asked for by F4, until it arrives and the dialog opens.
    devices: RefCell<Option<Receiver<Result<Devices, String>>>>,
    last_telemetry: Cell<u64>,
    /// What each tab's sound did, the local one `None`, while its engine is read.
    sounds: RefCell<HashMap<Option<InstanceId>, sound::TabSound>>,
    /// The listening under way, while a command listens to the user playing.
    listening: RefCell<Option<listening::Underway>>,
    /// Device arrivals Windows announced, as last counted.
    arrivals: Cell<u64>,
    /// Why the last try at opening the device lost failed.
    try_error: RefCell<String>,
    /// The agreements to try a model of unknown rate, for this session.
    consents: RefCell<Consents>,
    consents_path: Option<PathBuf>,
    /// The files that came inside a project and are nowhere else on this computer.
    kept_files: KeptFiles,
    /// The folder of the TONE3000 files listened to and not kept, and of the files of the chains
    /// listened to.
    listened_tones: PathBuf,
    /// When the arrows came on the chain listened to, until the engine plays it.
    chain_awaited: Cell<Option<std::time::Instant>>,
    /// The folder of the selected block's model, as it was read last.
    models_beside: RefCell<models_beside::Beside>,
    /// Measures the loudness of the models listed, downloaded and played.
    loudness: Loudness,
    /// The blocks the user knows Normalized cannot correct, for each tab, the local one `None`.
    told_uncorrected: RefCell<HashMap<Option<InstanceId>, namplivi_core::loudness::Told>>,
    /// The user's documents, where the user's folders are (`folders`).
    documents: PathBuf,
    /// The chords registered with the system; dropping them gives them back.
    system_chords: RefCell<Option<platform::SystemChords>>,
    /// Runs the chords of the commands outside the menu bar, the tabs', from any control.
    key_watch: RefCell<Option<platform::KeyWatch>>,
    /// The engine's last load failed: the commands that need it say so.
    engine_missing: Cell<bool>,
    /// The presses of F1, to tell a second press from a first.
    help_presses: RefCell<HelpPresses>,
    help_button: Button,
    /// The NAM numeric meter's window, while it is open.
    meter: RefCell<Option<MeterView>>,
    /// The audio status, while its window is open.
    audio_status: RefCell<Option<StatusView>>,
    tone3000: tone3000::Setup,
    /// The TONE3000 dialog's search, kept from one opening to the next.
    tone3000_search: Rc<RefCell<namplivi_core::tone3000::tones::SearchMemory>>,
    /// The TONE3000 dialog's list, kept from one opening to the next while the application runs.
    tone3000_list: Cell<namplivi_core::tone3000::tones::List>,
    /// The meter's window is the active one: announcements are heard there.
    meter_active: Cell<bool>,
    /// The application's end of the channel to the plugin's instances; `None` when it could not
    /// listen.
    listener: RefCell<Option<Listener>>,
    /// Each remote tab's link, by its instance.
    remotes: RefCell<HashMap<InstanceId, RemoteWorker>>,
    /// What the linked instances send unasked, and the end their links send it through.
    remote_events: Receiver<RemoteEvent>,
    /// Those that wait for the end of a dialog.
    held_events: RefCell<std::collections::VecDeque<RemoteEvent>>,
    remote_sender: std::sync::mpsc::Sender<RemoteEvent>,
    /// The window itself, for the handlers of a page added later.
    me: RefCell<Weak<MainWindow>>,
}

/// One tab's page: its chain and the selected node's settings, between the chain and the journal.
/// The global settings are above the chain, with a remote tab's input mode. The settings show in
/// the parameters pane, or in the compact row when the compact settings are on: the other is hidden,
/// and both follow the selection.
struct Page {
    panel: Panel,
    global: GlobalSettings,
    chain_label: StaticText,
    chain: ChainTree,
    /// Matches the lanes of the selected one's section: shown on a lane alone, the first control
    /// after the chain, with the pane as with the compact row.
    match_lanes: Button,
    pane: Rc<ParameterPane>,
    compact: Rc<CompactRow>,
    /// Resets the selected block's settings: shown on a block alone, the last control of its
    /// settings, after the pane as after the compact row. The row stays one control, each of whose
    /// items is a setting.
    reset_settings: Button,
}

/// What Namplivi says of a model set on a block.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Said {
    Chosen,
    /// Only a refusal or a failure: the screen reader read the choice in its list.
    Nothing,
}

/// What the window asks of the view of the settings a page shows, the parameters pane or the
/// compact row.
trait SettingsView {
    /// Whether one of its settings has the focus.
    fn setting_has_focus(&self) -> bool;
    /// Whether text typed in the setting that has the focus waits to be accepted.
    fn has_typed(&self) -> bool;
    /// The text typed in a setting that waits to be accepted, and that setting, wherever the focus
    /// is: the window may have lost it.
    fn typed(&self) -> Option<(ParameterAddress, String)>;
    /// Gives that text up, the value in force shown in its place.
    fn give_up_typed(&self);
    /// Accepts that text, if any: `false` when it is refused, which is said. `commit` takes a typed
    /// text for a setting, and gives whether it was accepted, where the view does not itself.
    fn accept_typed(&self, commit: &dyn Fn(ParameterAddress, &str) -> bool) -> bool;
    /// The setting that has the focus.
    fn focused_setting(&self) -> Option<ParameterAddress>;
    /// Gives the focus to the setting of `address`: `false` when the view does not show it, or
    /// shows it greyed.
    fn focus_setting(&self, address: ParameterAddress) -> bool;
    /// Gives the focus to the setting last used on the selection: `false` when it has none.
    fn focus_settings(&self) -> bool;
    /// The window is no longer the active one.
    fn window_left(&self);
    /// The window is active again: whether the setting that had the focus as it was left can no
    /// longer take it, an instance's chain having changed meanwhile.
    fn left_setting_gone(&self) -> bool;
}

impl SettingsView for ParameterPane {
    fn setting_has_focus(&self) -> bool {
        self.has_focus()
    }

    fn has_typed(&self) -> bool {
        ParameterPane::has_typed(self)
    }

    fn typed(&self) -> Option<(ParameterAddress, String)> {
        ParameterPane::typed(self)
    }

    fn give_up_typed(&self) {
        ParameterPane::give_up_typed(self);
    }

    fn accept_typed(&self, commit: &dyn Fn(ParameterAddress, &str) -> bool) -> bool {
        ParameterPane::typed(self).is_none_or(|(address, text)| commit(address, &text))
    }

    /// The hidden pane may still hold the row it had before a switch: only while it has the
    /// focus.
    fn focused_setting(&self) -> Option<ParameterAddress> {
        self.focused_address().filter(|_| self.has_focus())
    }

    fn focus_setting(&self, address: ParameterAddress) -> bool {
        self.focus_row(address)
    }

    fn focus_settings(&self) -> bool {
        self.focus_current()
    }

    fn window_left(&self) {
        ParameterPane::window_left(self);
    }

    fn left_setting_gone(&self) -> bool {
        self.left_row_gone()
    }
}

impl SettingsView for CompactRow {
    fn setting_has_focus(&self) -> bool {
        self.has_focus()
    }

    fn has_typed(&self) -> bool {
        CompactRow::has_typed(self)
    }

    fn typed(&self) -> Option<(ParameterAddress, String)> {
        CompactRow::typed(self)
    }

    fn give_up_typed(&self) {
        CompactRow::give_up_typed(self);
    }

    fn accept_typed(&self, _commit: &dyn Fn(ParameterAddress, &str) -> bool) -> bool {
        CompactRow::accept_typed(self)
    }

    fn focused_setting(&self) -> Option<ParameterAddress> {
        self.focused_address()
    }

    fn focus_setting(&self, address: ParameterAddress) -> bool {
        CompactRow::focus_setting(self, address)
    }

    fn focus_settings(&self) -> bool {
        self.focus_current()
    }

    fn window_left(&self) {
        CompactRow::window_left(self);
    }

    fn left_setting_gone(&self) -> bool {
        CompactRow::left_setting_gone(self)
    }
}

impl Page {
    /// A page added to `notebook` under `name`, not shown yet; `remote`: with the input mode.
    fn add(
        notebook: &Notebook,
        name: &str,
        registry: &Registry,
        remote: bool,
        compact: bool,
    ) -> Rc<Page> {
        let panel = Panel::builder(notebook).build();
        panel.set_label("");
        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        // Creation order is tab order.
        let global = GlobalSettings::new(&panel, &sizer, registry, remote);
        let chain_label = StaticText::builder(&panel)
            .with_label(&chain_label_text())
            .build();
        let chain = ChainTree::new(&panel);
        chain.set_label(&plain(&chain_label_text()));
        // The tab's page is as tall as its content asks, and the window shares only what remains:
        // without a height of its own, the tree would shrink to a few rows under a long pane.
        chain.tree.set_min_size(Size::new(-1, TREE_MIN_HEIGHT));
        let match_lanes = Button::builder(&panel)
            .with_label(&lane_levels::button_text())
            .build();
        match_lanes.hide();
        let pane = ParameterPane::new(&panel);
        let compact_row = CompactRow::new(&panel);
        let reset_settings = Button::builder(&panel)
            .with_label(&reset_settings_text())
            .build();
        reset_settings.hide();
        sizer.add(&chain_label, 0, SizerFlag::All, 8);
        sizer.add(
            &chain.tree,
            1,
            SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right,
            8,
        );
        sizer.add(&match_lanes, 0, SizerFlag::All, 8);
        // The pane shares the height with the tree and scrolls what it cannot show; the compact
        // row is one line.
        for (settings, proportion) in [(&pane.panel, 1), (&compact_row.panel, 0)] {
            sizer.add(
                settings,
                proportion,
                SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right,
                8,
            );
        }
        sizer.add(&reset_settings, 0, SizerFlag::All, 8);
        panel.set_sizer(sizer, true);
        notebook.add_page(&panel, name, false, None);
        let page = Rc::new(Page {
            panel,
            global,
            chain_label,
            chain,
            match_lanes,
            pane,
            compact: compact_row,
            reset_settings,
        });
        page.show_settings(compact);
        page
    }

    /// Shows the compact row in place of the pane, or the pane in place of the row.
    fn show_settings(&self, compact: bool) {
        self.compact.panel.show(compact);
        self.pane.panel.show(!compact);
        self.panel.layout();
    }

    /// The view of the settings shown, the pane or the compact row.
    fn settings(&self) -> &dyn SettingsView {
        if self.compact.panel.is_shown() {
            &*self.compact
        } else {
            &*self.pane
        }
    }

    /// The general volume's field, when `address` is the volume's: it stands apart from the settings.
    fn volume_at(&self, address: ParameterAddress) -> Option<&ValueField> {
        (address == ParameterAddress::VOLUME).then(|| self.global.volume_field())
    }

    /// The text typed in a setting or in the general volume that waits to be accepted, and where.
    fn typed(&self) -> Option<(ParameterAddress, String)> {
        let volume = self.global.typed_volume();
        volume
            .map(|text| (ParameterAddress::VOLUME, text))
            .or_else(|| self.settings().typed())
    }

    /// Shows the button that matches the lanes, or hides it: its focus then goes to the chain.
    fn show_match_lanes(&self, shown: bool) {
        if self.match_lanes.is_shown() == shown {
            return;
        }
        if !shown && self.match_lanes.has_focus() {
            self.chain.tree.set_focus();
        }
        self.match_lanes.show(shown);
        self.panel.layout();
    }

    /// Shows the button that resets the block's settings, or hides it: its focus then goes to the
    /// chain.
    fn show_reset_settings(&self, shown: bool) {
        if self.reset_settings.is_shown() == shown {
            return;
        }
        if !shown && self.reset_settings.has_focus() {
            self.chain.tree.set_focus();
        }
        self.reset_settings.show(shown);
        self.panel.layout();
    }
}

/// The name of the button that resets the block's settings: its command's.
fn reset_settings_text() -> String {
    plain(&command_label(CommandId::ResetSettings))
}

impl crate::relabel::Relabel for Page {
    fn relabel(&self) {
        use crate::relabel::relabel_control;
        relabel_control(&self.chain_label, &chain_label_text());
        self.chain.set_label(&plain(&chain_label_text()));
        self.global.relabel();
        relabel_control(&self.match_lanes, &lane_levels::button_text());
        relabel_control(&self.reset_settings, &reset_settings_text());
        self.pane.relabel();
        self.compact.relabel();
        self.panel.layout();
    }
}

/// The meter's window, its request, and where the focus goes back when it closes.
struct MeterView {
    window: Rc<MeterWindow>,
    meter: Meter,
    /// The instance the request was made to, `None` for the local engine: its report and its
    /// cancellation are that engine's, whichever tab is in front since.
    instance: Option<InstanceId>,
    origin: Origin,
    last_poll: u64,
}

/// The audio status's window, and what its measurements hold from one reading to the next.
struct StatusView {
    window: Rc<AudioStatusWindow>,
    memory: StatusMemory,
    last_read: u64,
}

pub struct Startup {
    pub language: String,
    pub settings: Settings,
    pub settings_path: Option<PathBuf>,
    pub log_path: Option<PathBuf>,
    pub data_folder: Option<PathBuf>,
    /// Whether the run starts with the Detailed journal on: its setting, or `--detailed-journal`.
    pub detailed: bool,
    /// The agreements to try a model of unknown rate, read at start, and the file they are kept
    /// in; `None`: no data folder, they last this run only.
    pub consents: Consents,
    pub consents_path: Option<PathBuf>,
    pub kept_files: KeptFiles,
    /// The folder of the TONE3000 files listened to and not kept (`launch::LISTENING`).
    pub listening: PathBuf,
    /// What measures the loudness of the models, with the measurements of the runs before.
    pub loudness: Loudness,
    /// Where unsaved changes are kept when Namplivi leaves for an installation, and found again at
    /// the next start; `None`: no data folder, they are asked about as at any exit.
    pub rescue_path: Option<PathBuf>,
    /// Where the local chain is kept while Namplivi runs, for a start after an unexpected stop;
    /// `None`: no data folder, it is not.
    pub session_path: Option<PathBuf>,
    /// `--fake-voice`: announcements go to the fake voice instead of Prism.
    pub fake_voice: bool,
    /// `--no-system-shortcut`: nothing is registered with the system.
    pub no_system_shortcut: bool,
    /// `--no-first-launch`: nothing of a first launch is done, and nothing is shown by itself for
    /// the first time (`shown_once`).
    pub no_first_launch: bool,
    /// The channel's discovery file, where the plugin finds this application; `None`: no channel.
    pub channel: Option<PathBuf>,
    /// Where TONE3000 is reached, and where its session is kept.
    pub tone3000: tone3000::Setup,
    /// The user's documents, or the folder `--documents-dir` names.
    pub documents: PathBuf,
    /// What this start moved in them, before anything reads a file there.
    pub moves: namplivi_core::folders::Moves,
    /// Where this run looks for Namplivi's own updates; `None`: it looks for none.
    pub updates: Option<Box<dyn namplivi_core::updates::UpdatePort>>,
    /// Where the outcomes of the plugins' installation arrive; `None`: nothing is installed.
    pub plugins: Option<Receiver<Vec<platform::plugins::Outcome>>>,
}

impl MainWindow {
    pub fn open(startup: Startup) -> Rc<MainWindow> {
        let languages = languages();
        let registry = Registry::standard(languages.len(), platform::current());
        registry.set_recent_projects(
            namplivi_core::project_files::RecentProjects::read(&startup.settings).labels(),
        );
        let frame = Frame::builder()
            .with_title(&window_title(&project_name(None)))
            // The tab strip takes the height of one row of the tree: the window gives it back.
            .with_size(Size::new(900, 740))
            .build();
        wxdragon::app::set_top_window(&frame);
        let verbosity = Verbosity::read(&startup.settings);
        let compact = namplivi_core::compact_settings::enabled(&startup.settings);
        frame.set_menu_bar(menu_bar(
            &registry,
            &languages,
            &startup.language,
            verbosity,
            startup.detailed,
            compact,
            namplivi_core::clipping::announced(&startup.settings),
        ));
        project_files::name_recent_projects(&frame, &registry);

        #[cfg(target_os = "macos")]
        platform::keep_the_focus_in_read_only_texts();
        let panel = Panel::builder(&frame).build();
        // Otherwise the panel is exposed with its internal name, "panel".
        panel.set_label("");
        let session = TabbedSession::new();
        let notebook = Notebook::builder(&panel).build();
        // Its name when it has the focus; each tab is named after its own content.
        notebook.set_label(&tabs_label_text());
        platform::name_by_its_label(&notebook, &tabs_label_text());
        let local_name = session.tabs().borrow().current().name().to_string();
        let page = Page::add(&notebook, &local_name, &registry, false, compact);
        notebook.change_selection(0);
        let help_button = Button::builder(&panel)
            .with_label(&command_label(CommandId::Help))
            .build();

        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        sizer.add(&notebook, 1, SizerFlag::Expand, 0);
        sizer.add(&help_button, 0, SizerFlag::All, 8);
        panel.set_sizer(sizer, true);
        let frame_sizer = BoxSizer::builder(Orientation::Vertical).build();
        frame_sizer.add(&panel, 1, SizerFlag::Expand, 0);
        frame.set_sizer(frame_sizer, true);

        let voice = if startup.fake_voice {
            Some(Voice::Fake)
        } else {
            match Speech::new() {
                Ok(speech) => Some(Voice::Prism(speech)),
                Err(error) => {
                    app_log::write(LogKind::Error, &format!("speech: {error}"));
                    None
                }
            }
        };
        // Before an instance links: it is told then whether the emergency mute holds it.
        let emergency =
            EmergencyMute::left(namplivi_core::last_session::Sound::read(&startup.settings).cut);
        let sound = Arc::new(Mutex::new(SoundSettings::from_settings(&startup.settings)));
        let listener = startup.channel.as_deref().and_then(|path| {
            let (muted, sound) = (emergency.shared(), sound.clone());
            let held = move || channel::Held {
                muted: muted.load(Ordering::Acquire),
                sound: *lock_sound(&sound),
            };
            Listener::start(path, held)
                .inspect(|listener| {
                    app_log::write(
                        LogKind::Event,
                        &format!("channel on port {} ({})", listener.port(), path.display()),
                    );
                })
                .inspect_err(|error| {
                    app_log::write(LogKind::Error, &format!("channel: {error}"));
                })
                .ok()
        });
        let (remote_sender, remote_events) = std::sync::mpsc::channel();
        // The machine's, kept in the settings. A first launch proposes the likeliest of the ASIO
        // drivers the system lists, or on macOS of the devices that record and play. Only the
        // system's lists are read: no driver is loaded, nothing opens here. F5 opens the device,
        // and says then whether it is absent.
        let applied = AudioConfiguration::from_settings(&startup.settings, platform::current());
        let configured = applied.is_some();
        let absent_driver = applied.as_ref().and_then(|applied| {
            let (outputs, inputs) = (platform::asio_drivers(), platform::recording_devices());
            applied.absent_device(&outputs, &inputs).map(str::to_string)
        });
        let audio = applied.unwrap_or_else(startup::proposed_configuration);
        let window = Rc::new(MainWindow {
            frame,
            language: RefCell::new(startup.language),
            languages,
            registry,
            session,
            notebook,
            pages: RefCell::new(vec![page.clone()]),
            audio: RefCell::new(audio),
            applied: Cell::new(configured),
            starts_once_applied: Cell::new(false),
            sound,
            tone3000_search: Rc::new(RefCell::new(
                namplivi_core::tone3000::tones::SearchMemory::from_settings(&startup.settings),
            )),
            tone3000_list: Cell::new(namplivi_core::tone3000::tones::List::default()),
            settings: RefCell::new(startup.settings),
            settings_path: startup.settings_path,
            compact: Cell::new(compact),
            policy: RefCell::new(AnnouncementPolicy::new(verbosity)),
            journal: RefCell::new(None),
            journal_active: Cell::new(false),
            log_path: startup.log_path,
            data_folder: startup.data_folder,
            rescue_path: startup.rescue_path,
            session_path: startup.session_path,
            kept: startup::Kept::default(),
            gate: RefCell::new(SpeechGate::default()),
            voice: RefCell::new(voice),
            fake_voice: startup.fake_voice,
            no_system_shortcut: startup.no_system_shortcut,
            no_first_launch: startup.no_first_launch,
            tone3000: startup.tone3000,
            clock: Instant::now(),
            active: Cell::new(false),
            menu_open: Cell::new(false),
            greyed: Cell::new(false),
            menus_open: Cell::new(0),
            modal_depth: Cell::new(0),
            start_awaits_access: Cell::new(false),
            last_said: Cell::new(0),
            closing: Cell::new(false),
            browsing: Cell::new(0),
            held_fronts: RefCell::new(Vec::new()),
            volume_key_held: Cell::new(None),
            output_key_held: Cell::new(None),
            pulse_timer: Timer::new(&frame),
            updates: RefCell::new(namplivi_core::updates::Updates::new(startup.updates)),
            plugins: RefCell::new(startup.plugins),
            document: RefCell::new(namplivi_core::project::Document::default()),
            to_name: Cell::new(None),
            refused_neighbour: RefCell::new(None),
            transport: RefCell::new(Transport::default()),
            emergency: RefCell::new(emergency),
            engine: RefCell::new(None),
            worker: RefCell::new(None),
            devices: RefCell::new(None),
            last_telemetry: Cell::new(0),
            sounds: RefCell::new(HashMap::new()),
            listening: RefCell::new(None),
            arrivals: Cell::new(0),
            try_error: RefCell::new(String::new()),
            consents: RefCell::new(startup.consents),
            consents_path: startup.consents_path,
            kept_files: startup.kept_files,
            listened_tones: startup.listening,
            models_beside: RefCell::default(),
            chain_awaited: Cell::new(None),
            loudness: startup.loudness,
            told_uncorrected: RefCell::default(),
            documents: startup.documents,
            system_chords: RefCell::new(None),
            key_watch: RefCell::new(None),
            engine_missing: Cell::new(false),
            help_presses: RefCell::new(HelpPresses::default()),
            help_button,
            meter: RefCell::new(None),
            audio_status: RefCell::new(None),
            meter_active: Cell::new(false),
            listener: RefCell::new(listener),
            remotes: RefCell::new(HashMap::new()),
            remote_events,
            held_events: RefCell::default(),
            remote_sender,
            me: RefCell::new(Weak::new()),
        });
        *window.me.borrow_mut() = Rc::downgrade(&window);
        let registry = window.registry.clone();
        let frame_root = frame.get_handle() as usize;
        let escape = Chord::parse("Escape").expect("a key");
        let copy = DialogKey::Copy.chord(platform::current());
        *window.key_watch.borrow_mut() = platform::KeyWatch::install(move |chord, root| {
            let place = if root == frame_root {
                Place::Main(crate::with_window(|w| w.key_focus()).unwrap_or(Focus::Elsewhere))
            } else if crate::help_keys::has(root) {
                if crate::with_window(|w| w.dialog_open()) == Some(false) {
                    Place::Beside
                } else {
                    Place::WithHelp {
                        tabs: crate::dialog_tabs::has(root),
                        from_any_control: crate::any_control_keys::reach(root),
                    }
                }
            } else {
                Place::Other
            };
            if matches!(place, Place::Main(_))
                && chord == escape
                && !platform::in_menu_mode()
                && crate::with_window(|w| w.listening.borrow().is_some()) == Some(true)
            {
                call_after(Box::new(|| {
                    crate::with_window(|w| w.stop_listening());
                }));
                wake_up_idle();
                return KeyFate::Taken;
            }
            // Answered here, before the focused control: on a Mac, no control but a text receives it.
            if chord == copy
                && crate::with_window(|w| w.audio_status_at(root).is_some()) == Some(true)
            {
                call_after(Box::new(move || {
                    crate::with_window(|w| w.copy_audio_status(root));
                }));
                wake_up_idle();
                return KeyFate::Taken;
            }
            let fate = key_fate::fate(&registry, chord, place);
            match fate {
                Fate::Pass => KeyFate::Pass,
                Fate::ToControl => KeyFate::ToControl,
                Fate::Help => {
                    let at = Instant::now();
                    call_after(Box::new(move || {
                        crate::with_window(|w| w.help_key(root, at));
                    }));
                    wake_up_idle();
                    KeyFate::Taken
                }
                Fate::Turn { forward } => {
                    call_after(Box::new(move || crate::dialog_tabs::turn(root, forward)));
                    wake_up_idle();
                    KeyFate::Taken
                }
                // Run once the key's message is done with, as a menu accelerator's command is.
                Fate::Run(id) => {
                    call_after(Box::new(move || {
                        crate::with_window(|w| w.run(id));
                    }));
                    wake_up_idle();
                    KeyFate::Taken
                }
            }
        });
        if let Some(name) = absent_driver {
            window.journal(&absent_driver_text(&name, platform::current()));
        }

        let w = window.clone();
        frame.on_menu_selected(move |event| {
            if let Some(id) = command_for_menu_id(&w.registry, event.get_id()) {
                if w.typing_holds(id) {
                    app_log::write(LogKind::Event, &format!("{id:?} ignored: typing"));
                    return;
                }
                w.run(id);
            }
        });
        let w = window.clone();
        frame.on_menu_opened(move |_| {
            // An accelerator sends this opening outside the loop, with no closing to match: no menu
            // is open then, and announcements must not wait for one to close.
            if platform::in_menu_mode() {
                w.menu_open.set(true);
                w.menus_open.set(w.menus_open.get() + 1);
            }
            w.refresh_menu();
        });
        let w = window.clone();
        frame.on_menu_closed(move |_| {
            w.menu_open.set(false);
            w.gate.borrow_mut().focus_changed(w.now());
            w.menus_open.set(w.menus_open.get().saturating_sub(1));
            w.refresh_menu();
        });
        let w = window.clone();
        platform::keep_focus_through_minimizing(frame.get_handle());
        // Not consumed: wxWidgets puts the focus back on the control the user left. Gone, it would
        // give it to the window's first one.
        frame.on_activate(move |event| {
            if let WindowEventData::Activate(data) = &event {
                w.active.set(data.is_active());
                w.gate.borrow_mut().focus_changed(w.now());
                // Coming back from minimized, Windows can deactivate the window a second time, when
                // none of its controls has the focus: wxWidgets would then forget the one it saved.
                if cfg!(windows) && !data.is_active() && !platform::focus_within(frame.get_handle())
                {
                    event.skip(false);
                    return;
                }
                if !data.is_active() {
                    w.page().settings().window_left();
                } else if w.page().settings().left_setting_gone() {
                    w.page().chain.tree.set_focus();
                    event.skip(false);
                }
            }
        });
        let w = window.clone();
        window.help_button.on_click(move |_| w.run(CommandId::Help));
        MainWindow::bind_page(&window, &page);
        let w = window.clone();
        frame.on_close(move |event| {
            // Over a dialog the close is refused and that dialog comes to the front: it is
            // answered first. Closing with unsaved changes asks first, as it cannot be undone.
            let vetoable = matches!(&event, WindowEventData::General(e) if e.can_veto());
            if vetoable && w.dialog_open() {
                if let WindowEventData::General(e) = &event {
                    e.veto();
                }
                app_log::write(LogKind::Event, "close refused: a dialog is open");
                w.come_to_front();
                return;
            }
            w.closing.set(true);
            if vetoable && !w.protect_changes() {
                w.closing.set(false);
                if let WindowEventData::General(e) = &event {
                    e.veto();
                }
                return;
            }
            w.end_backup(vetoable);
            // Hidden first, so the screen reader does not follow the focus through the teardown.
            frame.show(false);
            w.close_meter(false);
            w.close_journal(false);
            w.system_chords.borrow_mut().take();
            w.key_watch.borrow_mut().take();
            w.shut_down_audio();
            w.end_remote_previews();
            w.loudness.close(SHUTDOWN_LIMIT);
            // No instance links to a window that goes; those linked go on playing what they have.
            w.listener.borrow_mut().take();
            w.remotes.borrow_mut().clear();
            // No pulse into a frame being destroyed; the window itself goes with wxWidgets alive.
            w.pulse_timer.stop();
            crate::release_window();
            app_log::write(LogKind::Event, "closed");
        });
        let w = window.clone();
        // Before the strip shows another tab: a refused value keeps this one, its field focused.
        window.notebook.on_page_changing(move |event| {
            if !w.accept_typed() {
                event.base.veto();
            }
        });
        let w = window.clone();
        // A tab chosen on the strip itself, by its arrows or a click: the strip says its name.
        window.notebook.on_page_changed(move |event| {
            if let Some(index) = event.get_selection().and_then(|i| usize::try_from(i).ok()) {
                w.tab_chosen_on_strip(index);
            }
        });
        #[cfg(target_os = "macos")]
        MainWindow::bind_tab_strip(&window, &panel);
        let w = window.clone();
        window.pulse_timer.on_tick(move |_| w.pulse());
        window.pulse_timer.start(PULSE_MS, false);

        window.journal(&fill(
            &t("Namplivi started, interface in {0}."),
            &[&language_name(&window.language.borrow())],
        ));
        if window.fake_voice {
            window.journal(&fill(&t("Announcements spoken by: {0}."), &[FAKE_VOICE]));
        }
        window.refresh_speech();
        let start = window.reopen(&startup.moves, startup.no_first_launch);
        window.show_chain();
        frame.centre();
        frame.show(true);
        window.page().chain.tree.set_focus();
        // Once the event loop runs and the window is held: a failed installation is said in a
        // dialog.
        call_after(Box::new(move || {
            crate::with_window(|w| w.after_the_window(start));
        }));
        window
    }

    /// Binds the handlers of a tab's page: its input mode, its global settings, its chain and its
    /// settings pane.
    fn bind_page(window: &Rc<MainWindow>, page: &Rc<Page>) {
        let w = Rc::downgrade(window);
        page.global.on_input_mode(move |mode| {
            if let Some(w) = w.upgrade() {
                w.choose_input_mode(mode);
            }
        });
        let w = Rc::downgrade(window);
        let entered = w.clone();
        page.global.on_press(
            move |id| {
                if let Some(w) = w.upgrade() {
                    w.run(id);
                }
            },
            move || {
                if let Some(w) = entered.upgrade() {
                    w.show_global_commands();
                }
            },
        );
        let w = Rc::downgrade(window);
        page.global.on_volume_event(move |event| {
            if let Some(w) = w.upgrade() {
                w.parameter_event(event);
            }
        });
        let w = Rc::downgrade(window);
        page.match_lanes.on_click(move |_| {
            if let Some(w) = w.upgrade() {
                w.run(CommandId::MatchLanes);
            }
        });
        let tree = page.chain.tree;
        // Escape goes back to the chain, as from the settings after it.
        page.match_lanes.on_key_down(move |event| {
            let escape = matches!(&event, WindowEventData::Keyboard(key)
                if key.event.get_key_code() == Some(WXK_ESCAPE));
            if escape {
                tree.set_focus();
            }
            event.skip(!escape);
        });
        let w = Rc::downgrade(window);
        page.reset_settings.on_click(move |_| {
            if let Some(w) = w.upgrade() {
                w.run(CommandId::ResetSettings);
            }
        });
        page.reset_settings.on_key_down(move |event| {
            let escape = matches!(&event, WindowEventData::Keyboard(key)
                if key.event.get_key_code() == Some(WXK_ESCAPE));
            if escape {
                tree.set_focus();
            }
            event.skip(!escape);
        });
        let (w, this) = (window.clone(), page.clone());
        page.chain.tree.on_selection_changed(move |_| {
            if !this.chain.syncing() {
                w.session.borrow_mut().select(this.chain.selected());
                w.sync_pane();
                w.refresh_menu();
            }
        });
        let this = page.clone();
        // Enter on a block: its settings.
        page.chain.tree.on_item_activated(move |_| {
            this.settings().focus_settings();
        });
        let w = Rc::downgrade(window);
        page.compact
            .on_event(move |change| w.upgrade().and_then(|w| w.compact_event(change)));
        let w = Rc::downgrade(window);
        page.pane.on_event(move |event| {
            if let Some(w) = w.upgrade() {
                w.parameter_event(event);
            }
        });
        let w = window.clone();
        // The chord of a chain command outside the menu bar, Space for the bypass, is no menu
        // accelerator: the tree answers it itself.
        page.chain.tree.on_key_down(move |event| {
            if let WindowEventData::Keyboard(key) = &event {
                let key = &key.event;
                let chord = chord_of(key);
                let command = chord
                    .and_then(|chord| w.registry.unlisted_chord(chord))
                    .filter(|c| c.scope == Scope::Chain)
                    .map(|c| c.id);
                if let Some(id) = command {
                    event.skip(false);
                    match id {
                        CommandId::Bypass => w.toggle_selected_box(),
                        _ => w.run(id),
                    }
                    return;
                }
                if chord.is_some_and(|chord| w.page().chain.tab_away(chord)) {
                    event.skip(false);
                }
            }
        });
        let w = Rc::downgrade(window);
        // A pan chord held in the chain is one gesture, one undo step: the release of a key ends
        // it.
        page.chain.tree.on_key_up(move |event| {
            if let Some(w) = w.upgrade()
                && w.session.borrow().gesture().is_some()
            {
                let plan = engine::snapshot(w.session.borrow().chain());
                w.session.borrow_mut().end_gesture(true);
                w.reload_if_changed(&plan);
                w.refresh_menu();
            }
            event.skip(true);
        });
        MainWindow::bind_chain_mouse(window, page);
    }

    /// A click on a check box is the bypass command; a right click on an item selects it before
    /// its context menu opens, which then shows under the pointer; from the keys it shows beside
    /// the selected item.
    #[cfg(not(target_os = "macos"))]
    fn bind_chain_mouse(window: &Rc<MainWindow>, page: &Rc<Page>) {
        let (w, this) = (window.clone(), page.clone());
        // A click on a check box is the bypass command, not a native toggle.
        page.chain.tree.on_mouse_left_down(move |event| {
            if let WindowEventData::MouseButton(mouse) = &event
                && let Some(point) = mouse.get_position()
            {
                let (item, flags) = this.chain.tree.hit_test(point);
                let node = item.and_then(|item| this.chain.node_of(&item));
                let on_box = flags.contains(TreeHitTestFlags::ON_ITEM_STATE_ICON);
                if let Some(id) = node.filter(|_| on_box) {
                    event.skip(false);
                    w.session.borrow_mut().select(Some(id));
                    w.run(CommandId::Bypass);
                }
            }
        });
        // A right click on an item selects it before its context menu opens, which then shows
        // under the pointer; from the keys it shows beside the selected item.
        let clicked = Rc::new(Cell::new(false));
        let (this, on_item) = (page.clone(), clicked.clone());
        page.chain.tree.on_item_right_click(move |event| {
            if let Some(item) = event.get_item() {
                this.chain.tree.select_item(&item);
                on_item.set(true);
            }
        });
        let (w, this) = (Rc::downgrade(window), page.clone());
        // Applications, Shift+F10 and a right click, on an item or on the empty chain.
        page.chain
            .tree
            .bind_internal(EventType::CONTEXT_MENU, move |_| {
                if let Some(w) = w.upgrade() {
                    w.show_context_menu(&this, clicked.replace(false));
                }
            });
    }

    /// A press on a box, by a click or by VoiceOver, is the bypass command on its node, which
    /// VoiceOver then reads itself. A right click on a row selects it before its context menu
    /// opens under the pointer; VoiceOver's request opens it beside the selected row.
    #[cfg(target_os = "macos")]
    fn bind_chain_mouse(window: &Rc<MainWindow>, page: &Rc<Page>) {
        page.chain.on_box_pressed(move |id, active| {
            // Not from inside the native press: the command reloads the outline.
            call_after(Box::new(move || {
                crate::with_window(|w| {
                    w.session.borrow_mut().select(Some(id));
                    let now = w.session.borrow().selected().map(|n| !n.bypassed);
                    if now != Some(active) {
                        w.run(CommandId::Bypass);
                    }
                    // A refused command puts the box back.
                    w.show_chain();
                });
            }));
        });
        // Space on the selected item, when VoiceOver presses the list as a whole: it says nothing
        // of the box itself then.
        page.chain.on_list_pressed(|| {
            call_after(Box::new(|| {
                crate::with_window(|w| {
                    if w.session.borrow().selected().is_some() {
                        w.toggle_selected_box();
                    }
                });
            }));
        });
        let (w, this) = (Rc::downgrade(window), page.clone());
        page.chain.on_menu_asked(move |at_pointer| {
            let Some(w) = w.upgrade() else { return };
            if at_pointer && let Some(id) = this.chain.node_under_pointer() {
                w.session.borrow_mut().select(Some(id));
                w.show_chain();
            }
            w.show_context_menu(&this, at_pointer);
        });
    }

    /// The chain's context menu, built from the registry, what cannot act greyed by the same
    /// decision as in the menu bar. A command chosen in it reaches the frame's menu handler, as
    /// from the menu bar, and acts on the selection. Nothing is announced while it is open.
    fn show_context_menu(&self, page: &Page, at_pointer: bool) {
        app_log::write(LogKind::Event, "context menu");
        let mut menu = self.with_situation(|situation| context_menu(&self.registry, situation));
        let tree = &page.chain.tree;
        let beside_item = if at_pointer {
            None
        } else {
            page.chain.beside_selected()
        };
        self.menu_open.set(true);
        tree.popup_menu(&mut menu, beside_item);
        self.menu_open.set(false);
        self.gate.borrow_mut().focus_changed(self.now());
    }

    /// The page of the tab in front.
    fn page(&self) -> Rc<Page> {
        let index = self.session.tabs().borrow().current_index();
        self.pages.borrow()[index].clone()
    }

    fn now(&self) -> u64 {
        u64::try_from(self.clock.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// The bypass command on the selected item, and its box's new state said if the core decides
    /// it is.
    fn toggle_selected_box(&self) {
        let active = || self.session.borrow().selected().map(|n| !n.bypassed);
        let before = active();
        self.run(CommandId::Bypass);
        if let Some(now) = active().filter(|now| Some(*now) != before) {
            self.announce_check_state(CheckToggle::Space, now);
        }
    }

    fn run(&self, id: CommandId) {
        if self.output_key_repeated(id) {
            return;
        }
        app_log::write(LogKind::Command, &format!("{id:?}"));
        if let Some(hindrance) = self.hindrance(id)
            && let Some(refusal) = hindrance.refusal()
            && let Some(said) = hindrance.announcement()
        {
            app_log::write(LogKind::Event, &format!("{id:?} refused: {hindrance:?}"));
            self.announce(said, &refusal, self.answer_priority(id, Priority::Ordinary));
            return;
        }
        if self.run_in_remote(id) {
            return;
        }
        match id {
            CommandId::NewChain => self.new_chain(),
            CommandId::OpenProject => self.open_project(),
            CommandId::RecentProject(place) => self.open_recent(place),
            CommandId::NextProject | CommandId::PreviousProject => self.open_neighbour(id),
            CommandId::SaveProject => {
                self.save_project(false);
            }
            CommandId::SaveAs => {
                self.save_project(true);
            }
            CommandId::BrowseTone3000 => self.browse_tone3000(),
            CommandId::SignOutTone3000 => self.sign_out_of_tone3000(),
            CommandId::OpenNampliviFolder => self.open_namplivi_folder(),
            CommandId::OpenChainsFolder => self.open_user_folder(folders::Kind::Project),
            CommandId::OpenModelsFolder => self.open_user_folder(folders::Kind::Model),
            CommandId::OpenImpulseResponsesFolder => {
                self.open_user_folder(folders::Kind::ImpulseResponse)
            }
            CommandId::Exit => {
                self.frame.close(false);
            }
            CommandId::Help => self.show_help(),
            CommandId::Palette => self.show_palette(),
            CommandId::Journal => self.go_to_journal(),
            CommandId::DetailedJournal => self.switch_detailed_journal(),
            CommandId::OpenLogFolder => self.open_log_folder(),
            CommandId::CheckForUpdate => self.check_for_update(),
            CommandId::About => self.show_about(),
            CommandId::Manual => self.open_manual(),
            CommandId::Welcome => self.show_welcome(),
            CommandId::NextTab
            | CommandId::PreviousTab
            | CommandId::GoToTab(_)
            | CommandId::CloseTab => self.tab_command(id),
            CommandId::Verbosity(level) => {
                let answer = fill(&t("{0}."), &[&plain(&command_label(id))]);
                self.take_written();
                app_log::event(&answer);
                self.policy.borrow_mut().set_verbosity(
                    level,
                    &answer,
                    self.now(),
                    app_log::local_now(),
                );
                self.write_traces();
                self.check_settings();
                level.write(&mut self.settings.borrow_mut());
                if let Err(error) = self.save_settings() {
                    self.settings_not_saved(&error);
                }
            }
            CommandId::AudioSettings => self.ask_for_devices(),
            CommandId::AudioToggle => self.audio_toggle(),
            CommandId::Tuner => self.open_tuner(),
            CommandId::CheckInputLevel => self.check_input_level(),
            CommandId::MatchLanes => self.match_lanes(),
            CommandId::TonicByEar => self.tonic_by_ear(),
            CommandId::LoadModel => self.choose_model(),
            CommandId::ImpulseResponse => self.choose_impulse_response(),
            CommandId::RemoveImpulseResponse => self.remove_impulse_response(),
            CommandId::RemoveLoopModel => self.remove_loop_model(),
            CommandId::ResetSettings => self.reset_settings(),
            CommandId::SaveBlockPreset => self.save_block_preset(),
            CommandId::LoadBlockPreset => self.load_block_preset(),
            CommandId::AddFromPreset => self.add_from_preset(),
            CommandId::OpenPresetsFolder => self.open_presets_folder(),
            CommandId::OpenNamMeter => self.open_meter(),
            CommandId::CompactSettings => self.switch_compact_settings(),
            CommandId::AnnounceClipping => self.switch_clipping_announcements(),
            CommandId::PanLeft | CommandId::PanRight | CommandId::CentrePan => self.pan(id),
            CommandId::LowerVolume | CommandId::RaiseVolume => self.move_volume(id),
            CommandId::CheckOutputLevel => self.check_output_level(),
            CommandId::CorrectOutput => self.correct_output(),
            CommandId::AudioStatus => self.show_audio_status(),
            CommandId::EmergencyMute => self.emergency_key(),
            CommandId::Add
            | CommandId::AddGain
            | CommandId::AddDelay
            | CommandId::AddReverb
            | CommandId::AddModulation
            | CommandId::AddCompressor
            | CommandId::AddNoiseGate
            | CommandId::AddConvolution
            | CommandId::AddEqualizer
            | CommandId::AddStereoWidener
            | CommandId::AddPitch
            | CommandId::AddHarmonizer
            | CommandId::AddParallel
            | CommandId::Rename
            | CommandId::MoveUp
            | CommandId::MoveDown
            | CommandId::MoveLeft
            | CommandId::MoveRight
            | CommandId::Duplicate
            | CommandId::Bypass
            | CommandId::Delete
            | CommandId::Undo
            | CommandId::Redo
            | CommandId::Copy
            | CommandId::Cut
            | CommandId::Paste => self.edit(id),
            CommandId::Language(index) => {
                if let Some(language) = self.languages.get(usize::from(index)) {
                    self.choose_language(&language.code);
                }
            }
        }
    }

    /// The priority of what `id` answers, `usual` in the main window. A dialog says at once only what
    /// is urgent: in one where the chords that act from any control act, they are answered at once
    /// too. Any other dialog in front was not where they were pressed.
    fn answer_priority(&self, id: CommandId, usual: Priority) -> Priority {
        if self.registry.get(id).from_any_control.is_some() && crate::any_control_keys::in_front() {
            Priority::Urgent
        } else {
            usual
        }
    }

    /// A chord registered with the system was pressed, in any application. Runs on the UI
    /// thread: the chords' own thread only posts it here.
    pub fn run_from_system(&self, id: CommandId) {
        app_log::write(LogKind::Event, &format!("system chord {id:?}"));
        self.run(id);
    }

    /// A chord pressed in one of the window's dialogs, which the frame's accelerators do not
    /// reach. The audio commands answer there as everywhere, start or stop (F5) and the
    /// emergency mute, which stays within reach of the keyboard; the dialogs' other keys, F4 in
    /// a list included, stay theirs. Whether it was run.
    fn answer_in_dialog(&self, chord: Chord) -> bool {
        let answering = [CommandId::AudioToggle, CommandId::EmergencyMute];
        let Some(id) = answering
            .into_iter()
            .find(|&id| self.registry.get(id).chord == Some(chord))
        else {
            return false;
        };
        self.run(id);
        true
    }

    /// Registers the registry's system chords, unless the command line said not to. `post` is
    /// called on the chords' own thread and must only hand the command to the UI thread. A chord
    /// that could not be registered is said and logged.
    pub fn register_system_chords(&self, post: impl Fn(CommandId) + Send + 'static) {
        let chords: Vec<(Chord, CommandId)> = self.registry.system_chords().collect();
        let platform = self.registry.platform();
        if self.no_system_shortcut {
            if let Some(&(chord, _)) = chords.first() {
                self.follow_registration(chord, Registration::NotAsked, platform);
            }
            return;
        }
        if chords.is_empty() {
            return;
        }
        let (registered, failed) = platform::register_system_chords(chords.clone(), post);
        *self.system_chords.borrow_mut() = registered;
        for (chord, _) in chords {
            let registration = if failed.contains(&chord) {
                app_log::write(
                    LogKind::Error,
                    &format!("system chord {} not registered", chord.accelerator()),
                );
                Registration::Failed
            } else {
                Registration::Registered
            };
            self.follow_registration(chord, registration, platform);
        }
    }

    fn follow_registration(&self, chord: Chord, registration: Registration, platform: Platform) {
        match system_chord_effect(chord, registration, platform) {
            ChordEffect::Journal(line) => self.journal(&line),
            ChordEffect::Say(say) => self.say(say),
        }
    }

    /// The emergency mute's chord, or its menu item: cuts the local tab first, its own output,
    /// then every linked instance, or brings the sound back to all of them (`EmergencyMute`). A start
    /// the user asked for that still waits is given up. The sound of the run before comes back all the
    /// same, cut or not as the chord leaves it, and is said then.
    fn emergency_key(&self) {
        let coming_back = self.sound_is_coming_back();
        self.give_up_a_waiting_start();
        let local_cut = self.transport.borrow().is_cut();
        let press = self.emergency.borrow_mut().press(self.now(), local_cut);
        app_log::write(LogKind::Event, &format!("emergency {press:?}"));
        let configured = self.audio.borrow().has_driver();
        match press {
            Press::Nothing => {}
            Press::Cut { said } => {
                let mut outcome = self
                    .transport
                    .borrow_mut()
                    .request(Request::Mute, configured);
                if !said {
                    outcome.say = None;
                }
                self.follow(outcome);
                self.mute_instances(true);
            }
            Press::Restore => {
                self.audio_request(Request::Restore);
                self.mute_instances(false);
                if !coming_back {
                    self.say(Say::Restored);
                }
            }
        }
        self.keep_emergency();
    }

    /// Gives up a start the user asked for that still waits, not the sound of the run before.
    fn give_up_a_waiting_start(&self) {
        if !self.sound_is_coming_back() {
            self.start_awaits_access.set(false);
        }
    }

    /// Sets the emergency mute of every linked instance, as `emergency` holds it for those that
    /// link from now on.
    fn mute_instances(&self, muted: bool) {
        for worker in self.remotes.borrow().values() {
            worker.remote().set_muted(muted);
        }
    }

    /// F5: starts or stops the sound. A start the user is told of or gives up (`may_start`) leaves
    /// everything as it was, the emergency mute of the linked instances included.
    fn audio_toggle(&self) {
        if self.current_instance().is_some() {
            self.restore_from_an_instance();
            return;
        }
        self.sound_taken_over();
        if self.sound_awaits_a_configuration() {
            self.configure_then_start();
            return;
        }
        if self.f5_opens_the_device() {
            self.once_input_access_is_known(|w| {
                let configuration = w.audio.borrow().clone();
                if w.f5_opens_the_device() && w.may_start(&configuration) {
                    w.toggle_sound();
                }
            });
        } else {
            self.toggle_sound();
        }
    }

    /// F5 in an instance's tab, where it runs under the emergency mute alone
    /// (`Situation::hindrance`): what sounded before the mute sounds again, as by the mute's chord.
    /// The local sound, stopped before, stays so: the guitar would be heard twice.
    fn restore_from_an_instance(&self) {
        self.give_up_a_waiting_start();
        self.audio_request(Request::Restore);
        self.lift_emergency();
        if !self.sound_is_coming_back() {
            self.say(Say::Restored);
        }
    }

    /// Whether the sound is stopped, with a device to open.
    fn f5_opens_the_device(&self) -> bool {
        self.transport.borrow().state() == State::Stopped
            && self.applied.get()
            && self.audio.borrow().has_driver()
    }

    /// Whether the sound is stopped, no configuration was ever applied, and there is a device to
    /// propose: nothing plays before one is applied, and "Audio configuration…" opens in place of a
    /// start. With no device, the start says what to install or connect.
    fn sound_awaits_a_configuration(&self) -> bool {
        if self.transport.borrow().state() != State::Stopped || self.applied.get() {
            return false;
        }
        self.propose_again();
        self.audio.borrow().has_driver()
    }

    /// "Audio configuration…" opens, and the sound starts once it is applied.
    fn configure_then_start(&self) {
        self.ask_for_devices();
        self.starts_once_applied.set(true);
    }

    /// While none was applied, proposes a configuration for the devices there are now.
    fn propose_again(&self) {
        if !self.applied.get() {
            *self.audio.borrow_mut() = startup::proposed_configuration();
        }
    }

    /// F5 once nothing stands in its way. Under the emergency mute, it lifts it whole: the linked
    /// instances' sound comes back with the local tab's.
    fn toggle_sound(&self) {
        self.audio_request(Request::Toggle);
        self.lift_emergency();
    }

    /// Lifts the emergency mute, if it is on, from the linked instances.
    fn lift_emergency(&self) {
        if self.emergency.borrow_mut().lift() {
            app_log::write(LogKind::Event, "emergency lifted by F5");
            self.mute_instances(false);
            self.keep_emergency();
        }
    }

    fn audio_request(&self, request: Request) {
        let configured = self.audio.borrow().has_driver();
        let outcome = self.transport.borrow_mut().request(request, configured);
        self.follow(outcome);
    }

    /// Hands the transport's work to the engine's worker, makes the emergency cut itself at once,
    /// and says what the transport says.
    fn follow(&self, outcome: Outcome) {
        // The local tab's, whichever tab is in front: the work is the local engine's.
        let heard = || {
            let tabs = self.session.tabs().borrow();
            tabs.local().session().heard().into_owned()
        };
        // The user stops the sound: one that fails by itself comes back at the next start.
        if outcome.work == Some(Work::Stop) {
            self.keep_sound(false);
        }
        if outcome.work == Some(Work::Cut) {
            // At once, from here: the worker may be busy. With no engine loaded, nothing plays.
            let engine = self.engine.borrow().clone();
            if let Some(engine) = engine {
                app_log::write(
                    LogKind::Event,
                    &format!("audio Cut #{}", outcome.generation),
                );
                if let Err(error) = engine.emergency_cut(outcome.generation) {
                    app_log::write(LogKind::Error, &format!("audio: {error}"));
                }
            }
        } else if outcome.work == Some(Work::Parameters) {
            // Behind the work already queued: nothing is cancelled, nothing reloads.
            if let Some(worker) = self.worker.borrow().as_ref() {
                worker.update_parameters(heard());
            }
        } else if let Some(work) = outcome.work {
            let generation = outcome.generation;
            if let Err(error) = self.engine() {
                self.transport.borrow_mut().failed(generation, &error);
                self.say(Say::EngineUnavailable(error));
                return;
            }
            // Each try at reopening a device lost is not logged: its failure is, when its reason
            // changes.
            if !matches!(work, Work::Reopen { .. }) {
                app_log::write(LogKind::Event, &format!("audio {work:?} #{generation}"));
            }
            let job = match work {
                Work::Open { let_in } | Work::Reopen { let_in } => Job::Open {
                    generation,
                    configuration: self.audio.borrow().clone(),
                    chain: heard(),
                    let_in,
                },
                Work::Resume { let_in } => Job::Resume {
                    generation,
                    chain: heard(),
                    let_in,
                },
                Work::Stop => Job::Stop { generation },
                Work::Cut => unreachable!("done above"),
                Work::Parameters => unreachable!("sent above"),
            };
            if let Some(worker) = self.worker.borrow().as_ref() {
                worker.submit(job);
            }
        }
        if let Some(say) = outcome.say {
            self.say(say);
        }
    }

    fn say(&self, say: Say) {
        if let Say::Error(error) | Say::EngineUnavailable(error) | Say::DevicesUnavailable(error) =
            &say
        {
            app_log::write(LogKind::Error, &format!("audio: {error}"));
        }
        self.announce(
            say.announcement(),
            &say.text(platform::current()),
            say.priority(),
        );
    }

    /// The engine, loaded with its worker on first use, on the worker's thread: JUCE takes it
    /// for its messages.
    fn engine(&self) -> Result<Arc<Engine>, String> {
        if let Some(engine) = self.engine.borrow().as_ref() {
            return Ok(engine.clone());
        }
        let loaded = engine::dll_path()
            .and_then(|path| Ok((Worker::load(path.clone(), self.loudness.clone())?, path)));
        self.engine_missing.set(loaded.is_err());
        let (worker, path) = loaded?;
        let engine = worker.engine().clone();
        // Counted from now: a device that comes back is tried at once.
        self.arrivals.set(platform::device_arrivals());
        app_log::write(
            LogKind::Event,
            &format!(
                "engine {} (features {:#x})",
                path.display(),
                engine.features()
            ),
        );
        worker.set_sound_settings(self.sound());
        *self.worker.borrow_mut() = Some(worker);
        *self.engine.borrow_mut() = Some(engine.clone());
        // An effect the engine cannot play is no longer offered.
        self.refresh_menu();
        Ok(engine)
    }

    /// The engine contract of the tab in front: its instance for a remote tab, otherwise the
    /// loaded engine, `None` before it is loaded. Everything but the local audio driver goes
    /// through it.
    fn connection(&self) -> Option<Arc<dyn Contract>> {
        self.connection_of(self.current_instance().as_ref())
    }

    /// The engine contract of `instance`, or of the local tab for `None`.
    fn connection_of(&self, instance: Option<&InstanceId>) -> Option<Arc<dyn Contract>> {
        if let Some(instance) = instance {
            return self
                .remotes
                .borrow()
                .get(instance)
                .map(|worker| worker.remote().clone() as Arc<dyn Contract>);
        }
        self.engine
            .borrow()
            .clone()
            .map(|engine| engine as Arc<dyn Contract>)
    }

    /// What the loaded engine says it plays; nothing is known, so nothing denied, before it is
    /// loaded.
    fn features(&self) -> Option<Features> {
        self.connection()
            .map(|connection| Features(connection.features()))
    }

    /// What decides whether a command can act, read now, handed to `read`.
    fn with_situation<R>(&self, read: impl FnOnce(&Situation<'_, Origin>) -> R) -> R {
        let features = self.features();
        let tabs = self.session.tabs().borrow();
        let instance = self.current_instance();
        // An instance is cut by the emergency mute alone; the local tab also by an engine fault.
        let output_cut = match instance {
            None => self.transport.borrow().is_cut(),
            Some(_) => self.emergency.borrow().is_on(),
        };
        read(&Situation {
            tabs: &tabs,
            signed_in: self.tone3000.signed_in(),
            meter_open: self.meter.borrow().is_some(),
            features,
            update: self.update_state(),
            engine_missing: self.engine_missing.get(),
            sound: self.meter_sound(instance.as_ref()),
            output_cut,
            neighbours: &|| self.neighbours_of(tabs.current()),
        })
    }

    /// Why `id` cannot act now; `None` when it can.
    fn hindrance(&self, id: CommandId) -> Option<Hindrance> {
        self.with_situation(|situation| situation.hindrance(id))
    }

    fn available(&self, id: CommandId) -> bool {
        self.hindrance(id).is_none()
    }

    /// The machine's sound settings.
    fn sound(&self) -> SoundSettings {
        *lock_sound(&self.sound)
    }

    /// F4: the device list first, on the engine's worker; the dialog opens when it arrives. In an
    /// instance's tab, where the devices cannot be set, at once: listing them would load every ASIO
    /// driver while the DAW plays through one.
    fn ask_for_devices(&self) {
        if self.current_instance().is_some() {
            self.show_audio_settings(None);
            return;
        }
        if self.devices.borrow().is_some() {
            return;
        }
        self.starts_once_applied.set(false);
        self.propose_again();
        match self.lister() {
            Ok(lister) => *self.devices.borrow_mut() = Some(lister.list()),
            Err(error) => self.say(Say::EngineUnavailable(error)),
        }
    }

    /// What asks the engine's worker for the device list, the engine loaded if it is not yet.
    fn lister(&self) -> Result<engine::Lister, String> {
        self.engine()?;
        let worker = self.worker.borrow();
        Ok(worker.as_ref().expect("loaded with the engine").lister())
    }

    /// `devices`: those listed, or none in an instance's tab, whose sound settings alone are set.
    fn show_audio_settings(&self, devices: Option<Devices>) {
        let listed = match devices {
            Some(devices) => match self.lister() {
                Ok(lister) => Some((lister, devices)),
                Err(_) => return,
            },
            None => None,
        };
        let local = listed.is_some();
        let current = audio_dialog::Choices {
            configuration: self.audio.borrow().clone(),
            sound: self.sound(),
        };
        let history = History::from_settings(&self.settings.borrow(), platform::current());
        let origin = self.origin();
        let applied = self.modal(|| audio_dialog::show(&self.frame, &current, history, listed));
        self.restore(origin);
        let starts = self.starts_once_applied.take();
        if local && first::keep_opened(&mut self.settings.borrow_mut()) {
            self.save_unsaid();
        }
        let Some(applied) = applied else { return };
        let sound = applied.sound;
        app_log::write(
            LogKind::Event,
            &format!("sound settings {}", sound.to_json()),
        );
        // A first launch's configuration was never applied: it is now, even if the sound settings
        // alone changed.
        let applied_before = self.applied.get();
        let sound_alone = !local
            || (applied_before
                && sound != current.sound
                && applied.configuration == current.configuration);
        *lock_sound(&self.sound) = sound;
        if let Some(worker) = self.worker.borrow().as_ref() {
            worker.set_sound_settings(sound);
        }
        for worker in self.remotes.borrow().values() {
            worker.remote().set_sound_settings(sound);
        }
        if sound != current.sound {
            self.session.tabs().borrow_mut().outputs_changed();
            self.refresh_menu();
        }
        if sound_alone {
            // The device goes on as it is.
            SoundSettings::keep(&sound, &mut self.settings.borrow_mut(), platform::current());
            if let Err(error) = self.save_settings() {
                self.settings_not_saved(&error);
            }
            self.say(Say::Configured);
            // The instances publish theirs themselves; the local chain does not wait for its tab.
            if sound.oversampling != current.sound.oversampling {
                let outcome = self.transport.borrow_mut().chain_changed();
                self.follow(outcome);
            }
            return;
        }
        let applied = applied.configuration;
        app_log::write(
            LogKind::Event,
            &format!(
                "audio configuration {}",
                engine::configuration_json(&applied)
            ),
        );
        // Other devices while the sound passes, or will again by itself: they start with it.
        let opens = !matches!(
            self.transport.borrow().state(),
            State::Stopped | State::Stopping
        );
        let others = {
            let current = &current.configuration;
            (applied.input(), &applied.driver) != (current.input(), &current.driver)
        };
        let heard = !(opens && others) || self.may_start(&applied);
        // The machine's, not the project's: written at once, and no change to the chain.
        *self.audio.borrow_mut() = applied;
        self.applied.set(true);
        self.keep_audio_configuration();
        let outcome = {
            let mut transport = self.transport.borrow_mut();
            if heard {
                transport.configured()
            } else {
                transport.configured_unheard()
            }
        };
        self.follow(outcome);
        // Under the emergency mute, F5 alone brings the sound.
        if starts && self.f5_opens_the_device() && !self.emergency.borrow().is_on() {
            self.audio_toggle();
        }
    }

    /// The worker's replies, the device list F4 asked for, and the engine's counters.
    fn pulse_audio(&self) {
        loop {
            let reply = self.worker.borrow().as_ref().and_then(Worker::try_reply);
            let Some(reply) = reply else { break };
            let started = matches!(reply, Reply::Started { .. });
            let waiting = self.transport.borrow().state() == State::Waiting;
            match &reply {
                Reply::Device(event) => {
                    self.device_event(event.clone());
                    continue;
                }
                // A try at reopening the device lost: logged when its reason changes.
                Reply::Failed { error, .. } if waiting => {
                    if *self.try_error.borrow() != *error {
                        app_log::write(LogKind::Event, &format!("audio retry failed: {error}"));
                        *self.try_error.borrow_mut() = error.clone();
                    }
                }
                _ => app_log::write(LogKind::Event, &format!("audio {reply:?}")),
            }
            let say = {
                let mut transport = self.transport.borrow_mut();
                match reply {
                    Reply::Started { generation, faults } => transport.started(generation, faults),
                    Reply::Failed { generation, error } => {
                        drop(transport);
                        if self.preview_refused(generation, &error) {
                            continue;
                        }
                        self.transport.borrow_mut().failed(generation, &error)
                    }
                    Reply::DriverAbsent { generation, driver } => {
                        transport.driver_absent(generation, driver)
                    }
                    Reply::Stopped { generation } => transport.stopped(generation),
                    Reply::Cancelled { generation } => {
                        transport.cancelled(generation);
                        None
                    }
                    Reply::ParametersRefused { error } => {
                        app_log::write(LogKind::Error, &format!("parameters: {error}"));
                        Some(Say::Error(error))
                    }
                    Reply::Device(_) => unreachable!("followed above"),
                }
            };
            if let Some(say) = say {
                self.say(say);
            }
            if started {
                self.chain_heard();
                if !matches!(
                    self.transport.borrow().state(),
                    State::Stopped | State::Stopping
                ) {
                    self.keep_sound(true);
                }
                self.say_uncorrected();
            }
        }
        self.name_opened_project();
        let arrived = self
            .devices
            .borrow()
            .as_ref()
            .and_then(|r| r.try_recv().ok());
        if let Some(arrived) = arrived {
            self.devices.borrow_mut().take();
            match arrived {
                // Not over another dialog: F4 there was meant for it. Opened after this pulse,
                // not within it: the pulse, and the announcements it says, would stop for as long
                // as the dialog stays open.
                Ok(devices) if self.modal_depth.get() == 0 => {
                    call_after(Box::new(move || {
                        crate::with_window(|w| {
                            if w.modal_depth.get() == 0 {
                                w.show_audio_settings(Some(devices));
                            }
                        });
                    }));
                }
                Ok(_) => {}
                Err(error) => self.say(Say::DevicesUnavailable(error)),
            }
        }
        let now = self.now();
        self.retry_device(now);
        let open = matches!(
            self.transport.borrow().state(),
            State::Running | State::Muted
        );
        if now.saturating_sub(self.last_telemetry.get()) >= TELEMETRY_MS {
            self.last_telemetry.set(now);
            self.read_sounds(open, now);
            self.pulse_listening(now);
        }
    }

    /// While waiting for a device lost: a try as the transport says, at once, at each device
    /// Windows announces arriving, and at its interval.
    fn retry_device(&self, now: u64) {
        if self.transport.borrow().state() != State::Waiting {
            return;
        }
        let arrivals = platform::device_arrivals();
        let arrived = arrivals != self.arrivals.replace(arrivals);
        let outcome = self.transport.borrow_mut().retry(now, arrived);
        self.follow(outcome);
    }

    /// What the device did by itself, written to `namplivi.log` with the driver's reason.
    fn device_event(&self, event: DeviceEvent) {
        app_log::write(LogKind::Event, &format!("audio device {event:?}"));
        if let Some(restart) = event.restarted {
            let (rate, frames) = restart.after;
            let changed = restart.after != restart.before;
            if self.audio.borrow_mut().follow_device(rate, frames) {
                self.keep_audio_configuration();
            }
            if changed {
                self.say(Say::DriverSettings { rate, frames });
            } else {
                self.journal(&driver_reset_text(platform::current()));
            }
            let outcome = self.transport.borrow_mut().device_restarted(restart.replan);
            self.follow(outcome);
        }
        if let Some(reason) = event.lost {
            self.try_error.borrow_mut().clear();
            let outcome = self.transport.borrow_mut().device_lost(&reason);
            self.follow(outcome);
        }
    }

    /// Writes the audio configuration to the settings and saves them; a failure is said.
    fn keep_audio_configuration(&self) {
        self.audio.borrow().keep(
            &self.sound(),
            &mut self.settings.borrow_mut(),
            platform::current(),
        );
        if let Err(error) = self.save_settings() {
            self.settings_not_saved(&error);
        }
    }

    /// Cuts the sound at once, then lets the worker close the device and destroy the engine.
    fn shut_down_audio(&self) {
        if let Some(engine) = self.engine.borrow_mut().take() {
            let _ = engine.cut();
        }
        let worker = self.worker.borrow_mut().take();
        if let Some(worker) = worker
            && !worker.shut_down(SHUTDOWN_LIMIT)
        {
            app_log::write(LogKind::Error, "audio: the engine did not close in time");
        }
    }

    /// Runs a command that changes the chain, then shows the result in the tree and gives the
    /// focus back to it, unless an undo or a redo came from a setting that is still there. Given up
    /// or without effect, it gives the focus back where it was.
    fn edit(&self, id: CommandId) {
        if !self.available(id) {
            return;
        }
        // Adding answers from a setting: the text typed there is accepted first, as the block
        // it belongs to leaves the pane. A refused text keeps the focus.
        if matches!(id, CommandId::Add | CommandId::AddParallel) && !self.accept_typed() {
            return;
        }
        let selected_name = || self.session.borrow().selected().map(|n| n.name.clone());
        let before = selected_name().unwrap_or_else(|| t("Empty chain."));
        let plan = engine::snapshot(&self.session.borrow().heard());
        // Ctrl+Z and Ctrl+Y from a setting stay on it, as long as it is still there.
        let in_setting = || {
            let page = self.page();
            page.settings().setting_has_focus() || page.global.focused().is_some()
        };
        let origin = self.origin();
        let from_pane = in_setting() && matches!(id, CommandId::Undo | CommandId::Redo);
        let chain_before = self.session.borrow().chain().clone();
        let done = match id {
            CommandId::AddConvolution => {
                self.add_with_file(Processor::Convolution, None, add_in_series)
            }
            id if let Some(processor) = added_processor(id) => self
                .ask_new_block(&t("Add a block"), processor)
                .is_some_and(|block| self.add_chosen(block, add_in_series)),
            CommandId::AddParallel => self
                .ask_new_block(&t("Add a block in parallel"), Processor::Nam)
                .is_some_and(|block| self.add_chosen(block, add_in_parallel)),
            CommandId::MoveLeft => self.session.borrow_mut().move_left(),
            CommandId::MoveRight => self.session.borrow_mut().move_right(),
            CommandId::Rename => {
                let selected = self.session.borrow().selection();
                let opened = self.session.borrow().clone();
                // Against the chain as it is then: an instance's host may change it meanwhile.
                self.ask_name(&t("Rename"), &before, move |name| {
                    crate::with_window(|w| w.session.borrow().check_rename(name))
                        .unwrap_or_else(|| opened.check_rename(name))
                })
                .is_some_and(|name| {
                    !selected.is_some_and(|id| self.block_gone(id))
                        && self.session.borrow_mut().rename(&name) == Ok(true)
                })
            }
            CommandId::Bypass => self.session.borrow_mut().toggle_bypass(),
            CommandId::MoveUp => self.session.borrow_mut().move_up(),
            CommandId::MoveDown => self.session.borrow_mut().move_down(),
            CommandId::Duplicate => self
                .session
                .borrow_mut()
                .duplicate(&t("Parallel"), &t("Lane")),
            CommandId::Delete => self.session.borrow_mut().delete(),
            CommandId::Undo => self.session.borrow_mut().undo(),
            CommandId::Redo => self.session.borrow_mut().redo(),
            CommandId::Copy => self.session.borrow_mut().copy(),
            CommandId::Cut => self.session.borrow_mut().cut(),
            CommandId::Paste => self.session.borrow_mut().paste(),
            _ => false,
        };
        if done {
            self.show_chain();
            self.reload_if_changed(&plan);
            match id {
                CommandId::Undo => self.announce(
                    Announcement::Undone,
                    &t("Action undone."),
                    Priority::Ordinary,
                ),
                CommandId::Redo => self.announce(
                    Announcement::Redone,
                    &t("Action redone."),
                    Priority::Ordinary,
                ),
                // Nothing changes in the tree: the reader would say nothing.
                CommandId::Copy => {
                    let lane =
                        self.session.borrow().selected().map(|n| n.kind) == Some(NodeKind::Lane);
                    let text = if lane {
                        t("Lane copied.")
                    } else {
                        t("Block copied.")
                    };
                    self.announce(Announcement::BlockCopied, &text, Priority::Ordinary);
                }
                _ => {
                    // The tree already says what changed: the journal and the log only.
                    let target = match id {
                        id if added_processor(id).is_some() => selected_name().unwrap_or_default(),
                        CommandId::AddParallel
                        | CommandId::Rename
                        | CommandId::Duplicate
                        | CommandId::Paste => selected_name().unwrap_or_default(),
                        _ => before,
                    };
                    self.journal(&fill(
                        &t("{0}: {1}."),
                        &[&plain(&command_label(id)), &target],
                    ));
                    // An empty tree gives the reader nothing to say.
                    if matches!(id, CommandId::Delete | CommandId::Cut)
                        && self.session.borrow().chain().is_empty()
                    {
                        self.announce(
                            Announcement::EmptyChain,
                            &t("Empty chain."),
                            Priority::Ordinary,
                        );
                    }
                }
            }
        }
        if done && matches!(id, CommandId::Undo | CommandId::Redo) {
            self.say_brought_back_missing(&chain_before);
        }
        if !done {
            self.restore(origin);
        } else if !(from_pane && in_setting()) {
            self.page().chain.tree.set_focus();
        }
    }

    /// The input mode chosen in a remote tab: one undo step, and the instance hears it at once.
    fn choose_input_mode(&self, mode: InputMode) {
        let plan = engine::snapshot(&self.session.borrow().heard());
        if !self.session.borrow_mut().set_input_mode(mode) {
            return;
        }
        self.refresh_menu();
        self.reload_if_changed(&plan);
        self.journal(&fill(
            &t("{0}: {1}."),
            &[&plain(&input_mode_label_text()), &mode.label()],
        ));
    }

    /// Publishes the chain again if what the engine plays changed since `plan`: a name does not
    /// count, a bypass or a model does. Changed parameter values only are sent in place.
    fn reload_if_changed(&self, plan: &engine::PlanSnapshot) {
        self.reload(plan, Transport::chain_changed);
    }

    /// [`MainWindow::reload_if_changed`], another chain being loaded as `chain_changed` says.
    fn reload(
        &self,
        plan: &engine::PlanSnapshot,
        chain_changed: impl FnOnce(&mut Transport) -> Outcome,
    ) {
        let tabs = self.session.tabs();
        tabs.borrow_mut().current_mut().follow_output();
        let now = engine::snapshot(&self.session.borrow().heard());
        if let Some(instance) = self.current_instance() {
            // A remote tab's instance hears every change at once: the host holds the sound.
            let chain = self.session.borrow().heard().into_owned();
            let own = self.session.borrow().chain().clone();
            let mode = self.session.borrow().input_mode();
            // Whatever is tried, a file alone or a whole chain, the host saves the tab's own.
            let listened = chain != own;
            if let Some(worker) = self.remotes.borrow().get(&instance) {
                // Another input mode is another plan for the instance's engine.
                let another_mode = worker.remote().input_mode() != mode;
                worker.remote().set_input_mode(mode);
                let whole = another_mode || now.structure != plan.structure;
                // The host keeps the chain listened to as such until it gets the tab's own, even one
                // that sounds the same.
                let ended = worker.listened() && !listened;
                if whole || ended || now.parameters != plan.parameters {
                    if listened {
                        worker.listen(chain, &own, whole);
                    } else if whole {
                        worker.publish(chain, &own);
                    } else {
                        worker.update_parameters(chain, &own);
                    }
                }
            }
            self.say_uncorrected();
            return;
        }
        let outcome = if now.structure != plan.structure {
            Some(chain_changed(&mut self.transport.borrow_mut()))
        } else if now.parameters != plan.parameters {
            Some(self.transport.borrow_mut().parameters_changed())
        } else {
            None
        };
        if let Some(outcome) = outcome {
            self.follow(outcome);
        }
        self.say_uncorrected();
    }

    /// Ctrl+M: the model browser for the selected block, then the sample-rate rule, then the
    /// model set on the block and heard if the sound passes. `run` refuses it without a block
    /// that takes a model. The focus then goes back where it was, as
    /// [`MainWindow::focus_after_choice`] says.
    fn choose_model(&self) {
        self.browsing(|| self.choose_model_browsing());
    }

    fn choose_model_browsing(&self) {
        let selected = self.session.borrow().selected().map(|n| n.id);
        let Some(id) = selected else {
            return;
        };
        let origin = self.origin();
        let (chosen, tab) = self.browse(FileKind::Model, BrowsedBlock::InChain(id));
        // Chosen while the trial still plays: the model heard is the one set, and the chain
        // loads again only where the project's differs from what was heard.
        let set = match chosen {
            Some(Facts::Model(info)) => self.admit_model(id, info, Said::Chosen),
            _ => false,
        };
        self.end_preview(&tab);
        self.focus_after_choice(set, origin);
    }

    /// The browser of `kind` for `target`, heard on the tab in front, its list on the block's own
    /// file when the folder read lists it. Its folder read and its boxes are remembered. The file
    /// chosen, if any, and the tab whose preview the caller ends.
    fn browse(&self, kind: FileKind, target: BrowsedBlock) -> (Option<Facts>, Option<InstanceId>) {
        let folder_kind = kind.description().folder_kind;
        // The browser reads a folder and its subfolders: starting in the folder of the block's
        // file would narrow the next read to that subfolder.
        let initial = self.start_folder(folder_kind, None);
        let block = match &target {
            BrowsedBlock::InChain(id) => self.session.borrow().chain().node(*id).cloned(),
            BrowsedBlock::BeingAdded(_) => None,
        };
        let block_file = block.and_then(|node| match kind {
            FileKind::Model => node.model.as_ref().map(|m| PathBuf::from(&m.path)),
            FileKind::ImpulseResponse => node
                .impulse_response
                .as_ref()
                .map(|r| PathBuf::from(&r.path)),
            // No block plays a chain, or remembers its preset.
            FileKind::Chain | FileKind::Preset => None,
        });
        let tab = self.current_instance();
        let previewer = Rc::new(preview::WindowPreview {
            tab: tab.clone(),
            target,
            kind,
        });
        let choices = Choices::from_settings(&self.settings.borrow());
        let chosen = self.modal(|| {
            file_browser::show(
                &self.frame,
                kind,
                &initial.display().to_string(),
                block_file.as_deref(),
                choices,
                previewer,
                self.loudness.clone(),
            )
        });
        if let Some(folder) = &chosen.folder_read {
            self.remember_folder(folder_kind, folder);
        }
        self.keep_choices(choices, chosen.choices);
        (chosen.file, tab)
    }

    /// Remembers the boxes of a browser, opened on `before` and left as `chosen`.
    fn keep_choices(&self, before: Choices, chosen: Choices) {
        if chosen != before {
            chosen.write_to(&mut self.settings.borrow_mut());
            if let Err(error) = self.save_settings() {
                self.settings_not_saved(&error);
            }
        }
    }

    /// Whether the block `id` a dialog was opened for went from the chain meanwhile, which is said:
    /// what the dialog chose is for no other. The host of an instance may do it, by an undo.
    pub(super) fn block_gone(&self, id: namplivi_core::chain::NodeId) -> bool {
        let gone = self.session.borrow().chain().node(id).is_none();
        if gone {
            self.announce(
                Announcement::BlockGone,
                &channel::block_gone_text(),
                Priority::Ordinary,
            );
        }
        gone
    }

    /// The model `info` chosen for the block `id`, set on it if the sample-rate rule lets it in:
    /// whether it did.
    fn admit_model(&self, id: namplivi_core::chain::NodeId, info: ModelInfo, said: Said) -> bool {
        let Some(asset) = self.admitted(&info) else {
            return false;
        };
        if self.block_gone(id) {
            return false;
        }
        let plan = engine::snapshot(&self.session.borrow().heard());
        let file = std::path::Path::new(&asset.path)
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default();
        let text = chosen_text(&file, &asset, info.sizes.len());
        if self
            .session
            .borrow_mut()
            .set_model(id, asset, info.gear_type.as_deref())
        {
            self.show_chain();
            match said {
                Said::Chosen => {
                    self.announce(Announcement::ModelChosen, &text, Priority::Ordinary);
                    self.reload_if_changed(&plan);
                }
                Said::Nothing => {
                    self.journal(&text);
                    self.reload(&plan, Transport::chain_changed_quietly);
                }
            }
        }
        true
    }

    /// The sample-rate rule on the model `info` chosen: what a block then plays, the user asked
    /// about a file of unknown rate. `None` when the rule refuses it, which is said, or the user
    /// does.
    fn admitted(&self, info: &ModelInfo) -> Option<ModelAsset> {
        let mut admission = info.admit(&self.consents.borrow());
        if let Admission::NeedsConsent { chain_rate } = admission {
            let question = consent_question(chain_rate);
            if !self.agree_to_rate(&question, &info.path, &info.sha256, chain_rate) {
                return None;
            }
            admission = info.admit(&self.consents.borrow());
        }
        match admission {
            Admission::Admitted(asset) => {
                let size = asset
                    .submodel
                    .map(|s| format!(", size {} of {}", s + 1, info.sizes.len()))
                    .unwrap_or_default();
                app_log::write(
                    LogKind::Event,
                    &format!("model {} ({}){size}", asset.path, asset.sha256),
                );
                Some(asset)
            }
            Admission::Refused { model_rate } => {
                let text = refusal_text(model_rate);
                app_log::write(
                    LogKind::Error,
                    &format!("model refused: {}: {text}", info.path),
                );
                self.modal(|| {
                    MessageDialog::builder(&self.frame, &text, "Namplivi")
                        .with_style(MessageDialogStyle::OK | MessageDialogStyle::IconWarning)
                        .build()
                        .show_modal()
                });
                None
            }
            Admission::NeedsConsent { .. } => None,
        }
    }

    /// Asks by `question` whether the model at `path`, of unknown rate, may be tried at `chain_rate`;
    /// the agreement is kept for its content `sha256`. Whether the user agreed.
    pub(super) fn agree_to_rate(
        &self,
        question: &str,
        path: &str,
        sha256: &str,
        chain_rate: u32,
    ) -> bool {
        let answer = self.modal(|| {
            MessageDialog::builder(&self.frame, question, "Namplivi")
                .with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
                .build()
                .show_modal()
        });
        if answer != ID_YES {
            return false;
        }
        self.consents.borrow_mut().grant(sha256, chain_rate);
        app_log::write(
            LogKind::Event,
            &format!("model rate agreed: {path} at {chain_rate} Hz ({sha256})"),
        );
        // The agreement holds for this run even when it cannot be kept for the next.
        if let Err(error) = self.save_consents() {
            app_log::write(
                LogKind::Error,
                &match &error {
                    NotSaved::NoFolder => "model rate agreement not kept: no data folder".into(),
                    NotSaved::Write { .. } => {
                        format!("model rate agreement not kept: {}", error.log_text())
                    }
                },
            );
            self.announce(
                Announcement::AgreementNotSaved,
                &error.agreement_text(),
                Priority::Urgent,
            );
        }
        true
    }

    /// Ctrl+R: the impulse response browser for the selected block, then the WAV file chosen set
    /// on the block and heard if the sound passes. Cancelling leaves the block as it was; a
    /// convolution block keeps its name. The focus as for a model.
    fn choose_impulse_response(&self) {
        self.browsing(|| self.choose_impulse_response_browsing());
    }

    fn choose_impulse_response_browsing(&self) {
        let Some(id) = self.session.borrow().selected().map(|n| n.id) else {
            return;
        };
        let origin = self.origin();
        let (chosen, tab) = self.browse(FileKind::ImpulseResponse, BrowsedBlock::InChain(id));
        // Chosen while the trial still plays: the response heard is the one set.
        let set = match chosen {
            Some(Facts::Response(asset)) => self.set_response(id, asset),
            _ => false,
        };
        self.end_preview(&tab);
        self.focus_after_choice(set, origin);
    }

    /// The impulse response `asset` chosen for the block `id`, set on it: whether the block is
    /// still there.
    fn set_response(&self, id: namplivi_core::chain::NodeId, asset: ImpulseResponseAsset) -> bool {
        app_log::write(
            LogKind::Event,
            &format!("impulse response {} ({})", asset.path, asset.sha256),
        );
        if self.block_gone(id) {
            return false;
        }
        let plan = engine::snapshot(&self.session.borrow().heard());
        let text = impulse::chosen_text(&asset);
        if self
            .session
            .borrow_mut()
            .set_impulse_response(id, Some(asset))
        {
            self.show_chain();
            self.announce(
                Announcement::ImpulseResponseChosen,
                &text,
                Priority::Ordinary,
            );
            self.reload_if_changed(&plan);
        }
        true
    }

    /// Adds the block chosen in the add dialog, `block`, by `add`. A NAM block first asks for its
    /// model and a convolution for its impulse response, and neither is added without it.
    fn add_chosen(&self, block: NewBlock, add: AddBlock) -> bool {
        match block.processor {
            Processor::Nam | Processor::Convolution => {
                self.add_with_file(block.processor, Some(block.name), add)
            }
            _ => add(&mut self.session.borrow_mut(), &block, None),
        }
    }

    /// A block of the kind `processor`, NAM or convolution, added by `add` with the file chosen in
    /// its browser, the model one or the impulse response one, and named `name`, or after its
    /// file when `None` or when it is still the name the add dialog proposed. The browser hears
    /// the block where `add` puts it. Nothing is added when the browser is cancelled, nor when
    /// the sample-rate rule keeps the model out.
    fn add_with_file(&self, processor: Processor, name: Option<String>, add: AddBlock) -> bool {
        self.browsing(|| self.add_with_file_browsing(processor, name, add))
    }

    fn add_with_file_browsing(
        &self,
        processor: Processor,
        name: Option<String>,
        add: AddBlock,
    ) -> bool {
        let proposed = proposed_name(processor);
        let kind = match processor {
            Processor::Convolution => FileKind::ImpulseResponse,
            _ => FileKind::Model,
        };
        let added = preview::Added::of(&self.session.borrow(), processor, add);
        let Some(added) = added else {
            return false;
        };
        let (chosen, tab) = self.browse(kind, BrowsedBlock::BeingAdded(added));
        // Chosen while the trial still plays, as on a block of the chain.
        let file = match chosen {
            Some(Facts::Response(asset)) => {
                app_log::write(
                    LogKind::Event,
                    &format!("impulse response {} ({})", asset.path, asset.sha256),
                );
                Some((impulse::block_name(&asset.path), AddedFile::Response(asset)))
            }
            Some(Facts::Model(info)) => self.admitted(&info).map(|asset| {
                let named = name_from_file(&asset.path, Processor::Nam);
                let gear_type = info.gear_type;
                (named, AddedFile::Model { asset, gear_type })
            }),
            _ => None,
        };
        let added = file.is_some_and(|(named, file)| {
            let block = NewBlock {
                processor,
                preset: parameters::CUSTOM,
                name: name.filter(|n| *n != proposed).unwrap_or(named),
            };
            add(&mut self.session.borrow_mut(), &block, Some(file))
        });
        if added && self.current_instance() == tab {
            // The caller publishes the project, the block added, once: going back to the chain
            // without it first would load twice.
            self.session.borrow_mut().set_preview(None);
        } else {
            self.end_preview(&tab);
        }
        added
    }

    /// Ctrl+Shift+I on a NAM block that has an impulse response: it is taken off, as one undo
    /// step. `Situation` refuses it anywhere else, a convolution block included.
    fn remove_impulse_response(&self) {
        let Some(id) = self
            .session
            .borrow()
            .selected()
            .filter(|n| n.impulse_response.is_some())
            .map(|n| n.id)
        else {
            return;
        };
        let plan = engine::snapshot(&self.session.borrow().heard());
        if self.session.borrow_mut().set_impulse_response(id, None) {
            app_log::write(LogKind::Event, "impulse response removed");
            self.show_chain();
            self.announce(
                Announcement::ImpulseResponseRemoved,
                &impulse::removed_text(),
                Priority::Ordinary,
            );
            self.reload_if_changed(&plan);
        }
    }

    /// Takes the selected delay's loop model off: its repeats no longer pass through a model.
    fn remove_loop_model(&self) {
        let Some(id) = self.session.borrow().selected().map(|n| n.id) else {
            return;
        };
        let plan = engine::snapshot(&self.session.borrow().heard());
        if self.session.borrow_mut().remove_loop_model(id) {
            app_log::write(LogKind::Event, "delay loop model removed");
            self.show_chain();
            self.announce(
                Announcement::LoopModelRemoved,
                &namplivi_core::model::loop_model_removed_text(),
                Priority::Ordinary,
            );
            self.reload_if_changed(&plan);
        }
    }

    /// Puts back the selected block's settings, in one undo step; the focus stays where it is. A
    /// harmonizer whose song settings moved first asks whether they go back too: No keeps them,
    /// Cancel does nothing. With No and its other settings already at their start, the refusal
    /// of the command is said.
    fn reset_settings(&self) {
        let Some((id, asked, preset)) = self.session.borrow().selected().map(|n| {
            (
                n.id,
                parameters::song_changed(n),
                parameters::on_a_preset(n),
            )
        }) else {
            return;
        };
        let song = if asked {
            let origin = self.origin();
            app_log::write(LogKind::Event, "song settings reset: asked");
            let answer = self.modal(|| self.ask_song_reset());
            self.restore(origin);
            app_log::write(
                LogKind::Event,
                &format!("song settings reset: answer {answer:?}"),
            );
            let Some(song) = answer else {
                return;
            };
            song
        } else {
            parameters::Song::Reset
        };
        let plan = engine::snapshot(&self.session.borrow().heard());
        self.page().settings().give_up_typed();
        if self.session.borrow_mut().reset_settings(id, song) {
            app_log::write(LogKind::Event, "block settings reset");
            self.show_chain();
            self.announce(
                Announcement::SettingsReset,
                &parameters::reset_text(),
                Priority::Ordinary,
            );
            self.reload_if_changed(&plan);
        } else {
            let hindrance = Hindrance::AlreadyReset { preset };
            if let (Some(refusal), Some(said)) = (hindrance.refusal(), hindrance.announcement()) {
                self.announce(said, &refusal, Priority::Ordinary);
            }
        }
    }

    /// Asks whether a harmonizer's song settings are reset with the others, No by default and
    /// Escape cancelling: `None` when cancelled.
    fn ask_song_reset(&self) -> Option<parameters::Song> {
        let question = parameters::song_reset_question();
        if platform::current() == Platform::Mac {
            // The first button answers Return: No comes first, as the default.
            let titles = [plain(&t("&No")), plain(&t("&Yes")), t("Cancel")];
            let titles = titles.each_ref().map(String::as_str);
            return match platform::alert_escaped(
                &question,
                &titles,
                AlertButton::First,
                AlertButton::Third,
            ) {
                AlertButton::First => Some(parameters::Song::Kept),
                AlertButton::Second => Some(parameters::Song::Reset),
                AlertButton::Third => None,
            };
        }
        let answer = MessageDialog::builder(&self.frame, &question, "Namplivi")
            .with_style(
                MessageDialogStyle::YesNo
                    | MessageDialogStyle::Cancel
                    | MessageDialogStyle::NoDefault
                    | MessageDialogStyle::IconQuestion,
            )
            .build()
            .show_modal();
        match answer {
            ID_YES => Some(parameters::Song::Reset),
            ID_NO => Some(parameters::Song::Kept),
            _ => None,
        }
    }

    /// The tree and the parameters pane brought up to the session, and the menu's commands
    /// enabled as they may run.
    fn show_chain(&self) {
        {
            let session = self.session.borrow();
            self.page().chain.sync(session.chain(), session.selection());
            self.page().global.show_input_mode(session.input_mode());
        }
        self.sync_pane();
        self.refresh_menu();
        self.show_global_commands();
    }

    /// Whether each command of the global settings can act, as the screen readers read it on its
    /// button.
    fn show_global_commands(&self) {
        self.with_situation(|situation| {
            self.page()
                .global
                .show_available(&|id| situation.available(id));
        });
    }

    /// The parameters pane brought up to the selection. A focus left on a row that went goes to
    /// the tree; one on a row now greyed stays in the pane, on a neighbour that acts.
    fn sync_pane(&self) {
        self.read_models_beside();
        let kept = {
            let session = self.session.borrow();
            let page = self.page();
            page.global.show_volume(session.chain().volume());
            let models = session.selected().and_then(|node| self.models_beside(node));
            let on_lane = session.selected().is_some_and(|n| n.kind == NodeKind::Lane);
            page.show_match_lanes(on_lane);
            let on_block = session
                .selected()
                .is_some_and(|n| n.kind == NodeKind::Block);
            page.show_reset_settings(on_block);
            let (chain, selection) = (session.chain(), session.selection());
            let pane = page.pane.sync(chain, selection, models.as_ref());
            let compact = page.compact.sync(chain, selection, models.as_ref());
            pane && compact
        };
        // The page's height follows the settings shown: the window shares the room again.
        if let Some(panel) = self.notebook.get_parent() {
            panel.layout();
        }
        if !kept {
            self.page().chain.tree.set_focus();
        }
    }

    /// A chord that changes the chain does nothing from the parameters pane except Ctrl+Z and
    /// Ctrl+Y while no text waits to be accepted. Chosen in the menu, it runs: what tells them
    /// apart is whether the chord is held as the command arrives.
    fn typing_holds(&self, id: CommandId) -> bool {
        let command = self.registry.get(id);
        self.typing_takes(id)
            && command
                .chord
                .into_iter()
                .chain(command.aliases.iter().copied())
                .any(platform::chord_held)
    }

    /// Whether a setting of the pane has the focus and keeps `id`'s chord from the chain: Ctrl+Z
    /// and Ctrl+Y still undo a parameter's step there while no text is typed.
    fn typing_takes(&self, id: CommandId) -> bool {
        key_fate::typing_takes(&self.registry, id, self.key_focus())
    }

    /// What has the focus in the window, as the fate of a key depends on it.
    fn key_focus(&self) -> Focus {
        let page = self.page();
        if page.global.focused() == Some(Global::Volume) {
            Focus::Setting {
                typed: page.global.typed_volume().is_some(),
            }
        } else if page.settings().setting_has_focus() {
            Focus::Setting {
                typed: self.page().settings().has_typed(),
            }
        } else {
            Focus::Elsewhere
        }
    }

    /// Accepts the text typed in a setting, if any: `false` when it is refused, which is said and
    /// gives that setting the focus.
    fn accept_typed(&self) -> bool {
        let page = self.page();
        if let Some(text) = page.global.typed_volume()
            && !self.commit_parameter(ParameterAddress::VOLUME, &text)
        {
            return false;
        }
        page.settings()
            .accept_typed(&|address, text| self.commit_parameter(address, text))
    }

    /// Accepts the text typed in a setting when it is a value the setting takes, and gives it up
    /// otherwise, without a word: for a departure, or a tab that comes by itself, which cannot wait
    /// for a correction.
    fn settle_typed(&self) {
        let page = self.page();
        let Some((address, text)) = page.typed() else {
            return;
        };
        if self
            .described(address)
            .is_some_and(|descriptor| descriptor.parse(&text).is_ok())
        {
            self.accept_typed();
        } else {
            self.give_up_typed_at(address);
            self.sync_pane();
        }
    }

    /// Gives up the text typed for the setting at `address`.
    fn give_up_typed_at(&self, address: ParameterAddress) {
        let page = self.page();
        match page.volume_at(address) {
            Some(volume) => volume.give_up_typed(),
            None => page.settings().give_up_typed(),
        }
    }

    /// The setting at `address` of the tab in front, if its chain holds it.
    fn described(&self, address: ParameterAddress) -> Option<&'static parameters::Descriptor> {
        let session = self.session.borrow();
        session
            .chain()
            .setting(address)
            .map(|(descriptor, _)| descriptor)
    }

    /// What a key or a choice asks of a setting, in the pane or in the general volume's field.
    fn parameter_event(&self, event: PaneEvent) {
        self.end_the_volume_keys_gesture();
        // The text typed, accepted first.
        let accepted = |address: ParameterAddress, text: &str| {
            let page = self.page();
            let typed = match page.volume_at(address) {
                Some(volume) => volume.has_typed(),
                None => page.pane.has_typed(),
            };
            !typed || self.commit_parameter(address, text)
        };
        match event {
            PaneEvent::Step {
                address,
                text,
                direction,
                coarse,
            } => {
                if accepted(address, &text) {
                    self.step_parameter(address, direction, coarse);
                }
            }
            PaneEvent::StepReleased => self.session.borrow_mut().end_gesture(true),
            PaneEvent::Commit {
                address,
                text,
                then,
            } => {
                if accepted(address, &text) {
                    let page = self.page();
                    match page.volume_at(address) {
                        Some(volume) => volume.navigate(then),
                        None => page.pane.navigate(then),
                    }
                }
            }
            PaneEvent::Choose { address, value } => self.choose_parameter(address, value),
            PaneEvent::Leave(address) => {
                // A gesture still held is taken back; text typed is given up.
                let plan = engine::snapshot(&self.session.borrow().heard());
                self.session.borrow_mut().end_gesture(false);
                self.give_up_typed_at(address);
                self.sync_pane();
                self.reload_if_changed(&plan);
                self.page().chain.tree.set_focus();
            }
        }
        self.refresh_menu();
    }

    /// Sets `address` to `value` through the session, one undo step, or the gesture's within a
    /// gesture, then shows it and sends it to the engine in place.
    fn set_parameter(&self, address: ParameterAddress, value: f64) {
        let plan = engine::snapshot(&self.session.borrow().heard());
        let changed = self.session.borrow_mut().set_parameter(address, value);
        if let Err(error) = changed {
            app_log::write(LogKind::Error, &format!("parameter {address:?}: {error:?}"));
        }
        self.sync_pane();
        self.reload_if_changed(&plan);
    }

    /// Up or Down, Page Up or Page Down in a field: one step, fine or coarse, within the gesture
    /// of a held key.
    fn step_parameter(&self, address: ParameterAddress, direction: i32, coarse: bool) {
        let next = {
            let session = self.session.borrow();
            let Some((descriptor, value)) = session.chain().setting(address) else {
                return;
            };
            let next = descriptor.step(value, direction, coarse);
            if next == value {
                return;
            }
            next
        };
        {
            let mut session = self.session.borrow_mut();
            if !session.gesture_active() {
                session.begin_gesture(address);
            }
        }
        self.set_parameter(address, next);
    }

    /// Enter, Tab, Up, Down or a save, with text typed in a field: the text, accepted or
    /// refused with the limits said.
    fn commit_parameter(&self, address: ParameterAddress, text: &str) -> bool {
        let Some(descriptor) = self.described(address) else {
            return true;
        };
        match descriptor.parse(text) {
            Ok(value) => {
                self.session.borrow_mut().end_gesture(true);
                self.give_up_typed_at(address);
                self.set_parameter(address, value);
                true
            }
            Err(_) => {
                self.modal(|| refuse_typed_value(&self.frame, descriptor, text));
                let page = self.page();
                match page.volume_at(address) {
                    Some(volume) => volume.focus(),
                    None => {
                        page.pane.focus_row(address);
                    }
                }
                false
            }
        }
    }

    /// A box ticked or a choice made. A refused Normalized leaves the list on the mode in force, and
    /// a refused model on the block's.
    fn choose_parameter(&self, address: ParameterAddress, value: f64) {
        if self.chosen_beside(address, value) {
            return;
        }
        if self.normalized_refused(address, value) {
            self.sync_pane();
            return;
        }
        self.session.borrow_mut().end_gesture(true);
        self.set_parameter(address, value);
    }

    /// Says, once for each, why Normalized cannot correct the model of a block that asks for it:
    /// the block plays Raw. A file only tried is not spoken of. Asked at each change too, since a
    /// model chosen as it was tried already plays, and a mode may come back by an undo.
    fn say_uncorrected(&self) {
        let Some(found) = self.connection().map(|c| c.uncorrected()) else {
            return;
        };
        let reasons = {
            let session = self.session.borrow();
            if session.preview().is_some() {
                return;
            }
            self.told_uncorrected
                .borrow_mut()
                .entry(self.current_instance())
                .or_default()
                .news(found, session.chain())
        };
        for reason in reasons {
            self.say_normalized_unavailable(&reason);
        }
    }

    fn say_normalized_unavailable(&self, reason: &str) {
        app_log::write(LogKind::Event, reason);
        self.announce(
            Announcement::NormalizedUnavailable,
            reason,
            Priority::Ordinary,
        );
    }

    /// Whether setting `value` at `address` is Normalized on a block without a model, or on one
    /// whose model plays and cannot be corrected: then the reason is said, and nothing is set.
    fn normalized_refused(&self, address: ParameterAddress, value: f64) -> bool {
        if address.id != parameters::OUTPUT_MODE || value != parameters::NORMALIZED {
            return false;
        }
        let refusal = {
            let session = self.session.borrow();
            let node = session.chain().node(address.node);
            let has_model = node.is_some_and(|n| n.model.is_some());
            parameters::normalized_refusal(has_model).or_else(|| {
                let (node, found) = (node?, self.connection()?.uncorrected());
                let block = found.into_iter().find(|block| block.is(node));
                block.map(|block| block.reason)
            })
        };
        let Some(refusal) = refusal else {
            return false;
        };
        self.say_normalized_unavailable(&refusal);
        true
    }

    /// Greys, while a menu is open, what cannot act now, and enables every item again as the last
    /// menu closes: Windows drops the accelerator of a greyed item, and the shortcut of a command
    /// that cannot act still says why it refuses.
    fn refresh_menu(&self) {
        let Some(bar) = self.frame.get_menu_bar() else {
            return;
        };
        let open = self.menus_open.get() > 0 && platform::in_menu_mode();
        if !open && !self.greyed.get() {
            return;
        }
        self.greyed.set(open);
        if open {
            language::name_placed_keys(&bar, &self.registry);
        }
        self.with_situation(|situation| {
            for command in self.registry.listed().filter(|c| c.menu.is_some()) {
                bar.enable_item(
                    menu_id(&self.registry, command.id),
                    !open || situation.available(command.id),
                );
            }
        });
    }

    /// Asks for the type, the preset and the name of a new block, `initial` the type selected:
    /// every type the engine plays is offered.
    fn ask_new_block(&self, title: &str, initial: Processor) -> Option<NewBlock> {
        let types = addable(self.features());
        self.modal(|| add_dialog::ask(&self.frame, title, &types, initial))
    }

    /// Asks for a name in a dialog, `initial` selected, until `validate` accepts it or the user
    /// cancels. A refused name is said in a message over the dialog, which stays open. Characters
    /// typed in the field are text, never the buttons' mnemonics.
    fn ask_name(
        &self,
        title: &str,
        initial: &str,
        validate: impl Fn(&str) -> Result<String, NameError> + 'static,
    ) -> Option<String> {
        self.ask_text(title, &name_label_text(), initial, move |name| {
            validate(name).map_err(NameError::text)
        })
    }

    /// Asks for a name as [`MainWindow::ask_name`] does, in a field labelled `label`, `validate`
    /// giving the name kept or the refusal said over the dialog.
    fn ask_text(
        &self,
        title: &str,
        label: &str,
        initial: &str,
        validate: impl Fn(&str) -> Result<String, String> + 'static,
    ) -> Option<String> {
        self.modal(|| {
            let dialog = Dialog::builder(&self.frame, title).build();
            answer_emergency_mute(&dialog);
            let panel = Panel::builder(&dialog).build();
            panel.set_label("");
            let caption = StaticText::builder(&panel).with_label(label).build();
            let field = TextCtrl::builder(&panel).with_value(initial).build();
            field.set_max_length(namplivi_core::chain::MAX_NAME);
            let ok = Button::builder(&panel)
                .with_id(ID_OK)
                .with_label(&t("&OK"))
                .build();
            let cancel = Button::builder(&panel)
                .with_id(ID_CANCEL)
                .with_label(&t("&Cancel"))
                .build();
            ok.set_default();
            dialog.set_escape_id(ID_CANCEL);

            let buttons = BoxSizer::builder(Orientation::Horizontal).build();
            buttons.add(&ok, 0, SizerFlag::All, 8);
            buttons.add(&cancel, 0, SizerFlag::All, 8);
            let sizer = BoxSizer::builder(Orientation::Vertical).build();
            sizer.add(&caption, 0, SizerFlag::All, 8);
            sizer.add(
                &field,
                0,
                SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right,
                8,
            );
            sizer.add_sizer(&buttons, 0, SizerFlag::AlignRight, 0);
            panel.set_sizer(sizer, true);
            let dialog_sizer = BoxSizer::builder(Orientation::Vertical).build();
            dialog_sizer.add(&panel, 1, SizerFlag::Expand, 0);
            dialog.set_sizer_and_fit(dialog_sizer, true);
            dialog.centre();

            let accepted = Rc::new(RefCell::new(None));
            let chosen = accepted.clone();
            let caption_text = title.to_string();
            // Enter in the field presses this default button too.
            ok.on_click(move |event| {
                // Consumed: the dialog's own OK handler would close it whatever the name.
                event.event.skip(false);
                match validate(&field.get_value()) {
                    Ok(name) => {
                        *chosen.borrow_mut() = Some(name);
                        dialog.end_modal(ID_OK);
                    }
                    Err(refusal) => {
                        MessageDialog::builder(&dialog, &refusal, &caption_text)
                            .with_style(MessageDialogStyle::OK | MessageDialogStyle::IconWarning)
                            .build()
                            .show_modal();
                        field.set_focus();
                        field.select_all();
                    }
                }
            });
            field.set_focus();
            field.select_all();
            let shown = dialog.show_modal();
            dialog.destroy();
            let name = accepted.borrow_mut().take();
            name.filter(|_| shown == ID_OK)
        })
    }

    fn save_settings(&self) -> Result<(), NotSaved> {
        let path = self.settings_path.as_ref().ok_or(NotSaved::NoFolder)?;
        let failed = |path: &std::path::Path, error| NotSaved::Write {
            path: path.to_path_buf(),
            error,
        };
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| failed(dir, e))?;
        }
        std::fs::write(path, self.settings.borrow().to_text()).map_err(|e| failed(path, e))
    }

    fn save_consents(&self) -> Result<(), NotSaved> {
        let path = self.consents_path.as_ref().ok_or(NotSaved::NoFolder)?;
        self.consents
            .borrow()
            .write(path)
            .map_err(|error| NotSaved::Write {
                path: path.clone(),
                error,
            })
    }

    /// The path goes to the log only; the user hears the reason.
    fn settings_not_saved(&self, error: &NotSaved) {
        app_log::write(LogKind::Error, &error.log_text());
        self.announce(
            Announcement::SettingsNotSaved,
            &error.text(),
            Priority::Urgent,
        );
    }

    /// Ticks the menu items of the announcement settings as the policy has them, whichever way
    /// the command came: menu, chord or palette.
    fn check_settings(&self) {
        let Some(bar) = self.frame.get_menu_bar() else {
            return;
        };
        let policy = self.policy.borrow();
        let level = CommandId::Verbosity(policy.verbosity());
        bar.check_item(menu_id(&self.registry, level), true);
        bar.check_item(
            menu_id(&self.registry, CommandId::DetailedJournal),
            app_log::detailed(),
        );
        bar.check_item(
            menu_id(&self.registry, CommandId::CompactSettings),
            self.compact.get(),
        );
        bar.check_item(
            menu_id(&self.registry, CommandId::AnnounceClipping),
            namplivi_core::clipping::announced(&self.settings.borrow()),
        );
    }

    /// Ctrl+J: the Journal's window, on its newest event, the one most likely missed; the one
    /// already open brought forward, its selection kept. Closing it gives the focus back to where
    /// Ctrl+J was last pressed in the main window.
    fn go_to_journal(&self) {
        let origin = self.origin();
        if let Some((window, kept)) = self.journal.borrow_mut().as_mut() {
            *kept = origin;
            window.bring_forward();
            return;
        }
        self.sync_journal();
        let own = self.registry.get(CommandId::Journal).chord;
        let window = JournalWindow::open(&self.frame, own, |action| {
            crate::with_window(|w| w.journal_action(action));
        });
        window.dialog.on_activate(|event| {
            if let WindowEventData::Activate(data) = &event {
                let active = data.is_active();
                crate::with_window(|w| {
                    w.journal_active.set(active);
                    w.gate.borrow_mut().focus_changed(w.now());
                });
            }
            event.skip(true);
        });
        *self.journal.borrow_mut() = Some((window.clone(), origin));
        window.show(self.policy.borrow().journal());
    }

    pub(crate) fn journal_action(&self, action: journal_window::Action) {
        match action {
            journal_window::Action::Close => self.close_journal(true),
            journal_window::Action::ShowEntry => self.show_journal_entry(),
        }
    }

    /// Closes the Journal's window, if open, the focus back where Ctrl+J was pressed if `restore`.
    fn close_journal(&self, restore: bool) {
        let Some((window, origin)) = self.journal.borrow_mut().take() else {
            return;
        };
        window.close();
        self.journal_active.set(false);
        if restore {
            self.restore(origin);
        }
    }

    fn journal_window(&self) -> Option<Rc<JournalWindow>> {
        self.journal
            .borrow()
            .as_ref()
            .map(|(window, _)| window.clone())
    }

    /// Lists in the Journal what the log took since the last call: the errors, and the technical
    /// entries while the Detailed journal is on. Called before each event is published, so that
    /// the Journal keeps the order they came in.
    fn take_written(&self) {
        let written = app_log::take_for_journal();
        if written.is_empty() {
            return;
        }
        let mut policy = self.policy.borrow_mut();
        for entry in written {
            policy.publish(
                Event::journal_only(EventKey::JOURNAL, &technical_text(entry.kind, &entry.text)),
                self.now(),
                entry.time,
            );
        }
    }

    /// Brings the Journal in step with the log, and its window, if open, with the Journal, its
    /// selection kept.
    pub fn sync_journal(&self) {
        self.take_written();
        if let Some(window) = self.journal_window() {
            window.sync(self.policy.borrow().journal());
        }
    }

    /// Enter in the Journal: the selected event in full, to read, select and copy.
    fn show_journal_entry(&self) {
        let Some(window) = self.journal_window() else {
            return;
        };
        let selected = window.selected().and_then(|sequence| {
            let policy = self.policy.borrow();
            policy
                .journal()
                .find(|e| e.sequence == sequence)
                .map(entry_text)
        });
        let body = selected.unwrap_or_else(|| t("The journal is empty."));
        self.modal(|| {
            show_text(
                &window.dialog,
                &t("Journal event"),
                &t("&Event text"),
                &body,
                &t("&Close"),
                TextHelp::Opens,
            )
        });
        window.focus_list();
    }

    /// The Detailed journal, switched: applied at once to the log and the Journal, kept in the
    /// settings, and said.
    fn switch_detailed_journal(&self) {
        let on = !app_log::detailed();
        app_log::set_detailed(on);
        self.check_settings();
        journal::set_detailed(&mut self.settings.borrow_mut(), on);
        if let Err(error) = self.save_settings() {
            self.settings_not_saved(&error);
        }
        self.announce(
            Announcement::DetailedJournal,
            &journal::detailed_answer(on),
            Priority::Ordinary,
        );
    }

    /// The Explorer on the data folder, the diagnostic log selected.
    fn open_log_folder(&self) {
        let opened = self
            .log_path
            .as_deref()
            .is_some_and(platform::show_in_file_manager);
        if !opened {
            match self.log_path.as_deref().and_then(|log| log.parent()) {
                Some(folder) => self.folder_not_opened(folder),
                None => app_log::write(LogKind::Error, "log folder not opened: no log"),
            }
        }
    }

    /// Help > Manual: the manual of the interface's language, written to the data folder, then
    /// opened in the browser. Written again each time, so that it is always this version's.
    fn open_manual(&self) {
        let language = self.language.borrow().clone();
        let opened = match &self.data_folder {
            None => Err(t("Namplivi has no data folder.")),
            Some(folder) => {
                let path = folder.join(manual::file_name(&language));
                std::fs::write(&path, manual::page(&language))
                    .map_err(|e| e.to_string())
                    .and_then(|()| {
                        if platform::open_in_browser(&path.display().to_string()) {
                            Ok(())
                        } else {
                            Err(t("your web browser did not start."))
                        }
                    })
            }
        };
        if let Err(reason) = opened {
            app_log::write(LogKind::Error, &format!("manual not opened: {reason}"));
            self.announce(
                Announcement::ManualNotOpened,
                &manual::not_opened_text(&reason),
                Priority::Urgent,
            );
        }
    }

    /// The outcomes of the plugins' installation, once they arrive: a failure is said, an
    /// installation goes to the Journal.
    fn pulse_plugins(&self) {
        let arrived = match self.plugins.borrow().as_ref().map(Receiver::try_recv) {
            None | Some(Err(std::sync::mpsc::TryRecvError::Empty)) => return,
            Some(Ok(outcomes)) => outcomes,
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                app_log::write(
                    LogKind::Error,
                    "plugins: their installation ended without an outcome",
                );
                Vec::new()
            }
        };
        *self.plugins.borrow_mut() = None;
        use platform::plugins::Outcome;
        for outcome in arrived {
            match outcome {
                Outcome::Installed(format) => self.journal(&fill(
                    // TRANSLATORS: {0} is the plugin's format, VST3 or Audio Unit, never translated.
                    &t("{0} plugin installed for your music software."),
                    &[format.name()],
                )),
                Outcome::Updated(format) => self.journal(&fill(
                    // TRANSLATORS: {0} is the plugin's format, VST3 or Audio Unit, never translated.
                    &t("{0} plugin updated to this version of Namplivi."),
                    &[format.name()],
                )),
                Outcome::Failed(format, reason) => self.announce(
                    Announcement::PluginsNotInstalled,
                    &fill(
                        // TRANSLATORS: {0} is the plugin's format, VST3 or Audio Unit, never
                        // translated; {1} is the reason the system gave, as it gave it.
                        &t("The {0} plugin could not be installed: {1}"),
                        &[format.name(), reason.as_str()],
                    ),
                    Priority::Urgent,
                ),
                Outcome::PathNotRecorded => self.announce(
                    Announcement::PluginsNotInstalled,
                    &t("The plugin may not be able to open Namplivi. If so, open Namplivi first, then go back to the plugin."),
                    Priority::Urgent,
                ),
            }
        }
    }

    /// Help > About: a read-only text the reading keys work in, closed by Escape.
    fn show_about(&self) {
        let body = about::about_text(platform::current());
        let origin = self.origin();
        self.modal(|| {
            show_text(
                &self.frame,
                &about::title(),
                &t("&About text"),
                &body,
                &t("&Close"),
                TextHelp::Opens,
            )
        });
        self.restore(origin);
    }

    /// Ctrl+Shift+P: the palette, then what was chosen in it, from where the user was. The focus
    /// goes back there first; a block or a setting chosen takes it on.
    fn show_palette(&self) {
        let origin = self.origin();
        let chosen = self.modal(|| {
            palette_dialog::show(&self.frame, |query| {
                crate::with_window(|w| w.palette_search(query)).unwrap_or_default()
            })
        });
        self.restore(origin);
        let Some(entry) = chosen else {
            return;
        };
        app_log::write(LogKind::Command, &format!("palette {:?}", entry.target));
        match entry.target {
            Target::Command(id) => self.run(id),
            Target::Help(_) => {
                self.modal(|| {
                    show_text(
                        &self.frame,
                        &t("Command help"),
                        &t("&Help text"),
                        &entry.detail,
                        &t("&Close"),
                        TextHelp::Opens,
                    )
                });
                self.restore(origin);
            }
            // Text typed in the setting left is accepted first, as Tab does; refused, it keeps the
            // focus.
            Target::Block(id) => {
                if !self.accept_typed() {
                    return;
                }
                if !self.block_gone(id) && self.session.borrow_mut().select(Some(id)) {
                    self.show_chain();
                    self.page().chain.tree.set_focus();
                }
            }
            Target::Parameter(id) => {
                if !self.accept_typed() {
                    return;
                }
                let node = self.session.borrow().selection();
                if let Some(node) = node {
                    let address = ParameterAddress { node, id };
                    self.page().settings().focus_setting(address);
                }
            }
        }
    }

    /// What the palette finds for `query`, from the registry, the chain and the selection now.
    fn palette_search(&self, query: &str) -> Vec<palette::Entry> {
        self.with_situation(|situation| {
            let session = situation.tabs.current().session();
            let available = |id: CommandId| situation.available(id);
            let checked = |id: CommandId| self.checked(id);
            let context = palette::Context {
                registry: &self.registry,
                chain: session.chain(),
                selection: session.selection(),
                available: &available,
                checked: &checked,
            };
            palette::search(&context, query)
        })
    }

    /// Whether a command is ticked in its menu: the announcement level, the language of the next
    /// start.
    fn checked(&self, id: CommandId) -> bool {
        self.registry.get(id).kind != MenuKind::Normal
            && self
                .frame
                .get_menu_bar()
                .is_some_and(|bar| bar.is_item_checked(menu_id(&self.registry, id)))
    }

    /// Runs a file browser's command, `run`, its tab kept in front throughout.
    fn browsing<R>(&self, run: impl FnOnce() -> R) -> R {
        self.browsing.set(self.browsing.get() + 1);
        let result = run();
        self.browsing.set(self.browsing.get() - 1);
        result
    }

    fn modal<R>(&self, show: impl FnOnce() -> R) -> R {
        self.modal_depth.set(self.modal_depth.get() + 1);
        let result = show();
        self.modal_depth.set(self.modal_depth.get() - 1);
        self.gate.borrow_mut().focus_changed(self.now());
        result
    }

    /// Something the application says: the result of a command, a failure, an audio event. The
    /// log records its entry into the queue, then its delivery, as it was worded then, or its drop.
    pub(crate) fn announce(&self, announcement: Announcement, text: &str, priority: Priority) {
        self.take_written();
        app_log::event(text);
        self.policy.borrow_mut().announce(
            announcement,
            text,
            priority,
            self.now(),
            app_log::local_now(),
        );
        self.write_traces();
    }

    /// Says `said` as [`MainWindow::announce`] does, the journal recording `journaled`, which is read
    /// out of its context.
    pub(crate) fn announce_journaled(
        &self,
        announcement: Announcement,
        said: &str,
        journaled: &str,
        priority: Priority,
    ) {
        self.take_written();
        app_log::event(journaled);
        self.policy.borrow_mut().announce_journaled(
            announcement,
            said,
            journaled,
            priority,
            self.now(),
            app_log::local_now(),
        );
        self.write_traces();
    }

    /// Says `event`, the answer to a command, as [`AnnouncementPolicy::answer_event`] does.
    fn answer_event(&self, event: Event) {
        self.take_written();
        app_log::event(&event.text);
        self.policy
            .borrow_mut()
            .answer_event(event, self.now(), app_log::local_now());
        self.write_traces();
    }

    fn publish(&self, event: Event) {
        self.take_written();
        app_log::event(&event.text);
        self.policy
            .borrow_mut()
            .publish(event, self.now(), app_log::local_now());
        self.write_traces();
    }

    /// The new state of a check box of the chain, whatever the level, or of a list of the
    /// TONE3000 dialog, toggled `by`, said once if the core decides it is said.
    fn announce_check_state(&self, by: CheckToggle, active: bool) {
        let Some(text) = check_state_said(platform::current(), by, active) else {
            return;
        };
        self.announce(Announcement::CheckState, &text, Priority::Urgent);
    }

    /// Writes to the log the moments the announcements went through since the last call.
    fn write_traces(&self) {
        let traces = self.policy.borrow_mut().take_traces();
        for trace in traces {
            // One no voice took is not among them: it would be tried again at every reading.
            if let Trace::Dropped {
                key: EventKey::CLIPPING,
                about,
                reason: DropReason::Expired | DropReason::Withdrawn,
                ..
            } = &trace
            {
                self.clipping_unsaid(about);
            }
            let (kind, text) = trace.log_entry();
            app_log::write(kind, &text);
        }
    }

    /// Something the screen reader already covers, or nobody needs to hear: the journal and the
    /// log only.
    fn journal(&self, text: &str) {
        self.take_written();
        app_log::event(text);
        self.policy.borrow_mut().publish(
            Event::journal_only(EventKey::JOURNAL, text),
            self.now(),
            app_log::local_now(),
        );
    }

    fn refresh_speech(&self) {
        let changed = self.voice.borrow_mut().as_mut().and_then(Voice::refresh);
        if let Some(name) = changed {
            let name = name.unwrap_or_else(|| t("no screen reader"));
            self.journal(&fill(&t("Announcements spoken by: {0}."), &[&name]));
        }
    }

    fn pulse(&self) {
        // The menus may close after their last close event, still in their loop.
        if self.greyed.get() && !platform::in_menu_mode() {
            self.menus_open.set(0);
            self.refresh_menu();
        }
        self.refresh_speech();
        self.pulse_volume_key();
        self.sync_journal();
        self.pulse_audio();
        self.pulse_channel();
        self.pulse_meter(self.now());
        self.pulse_audio_status(self.now());
        self.pulse_updates();
        self.pulse_after_the_questions();
        self.pulse_welcome();
        self.pulse_backup(self.now());
        self.pulse_plugins();
        // Read after the meter, which may announce: an announcement published later than the
        // `now` this pulse hands over with would be younger than zero, which the policy's
        // subtractions do not survive.
        let now = self.now();
        let control_down = get_key_state(match SpeechGate::quiet_key(platform::current()) {
            QuietKey::Ctrl => WXK_CONTROL,
            QuietKey::MacControl => WXK_RAW_CONTROL,
        });
        let waits_its_turn = self
            .voice
            .borrow()
            .as_ref()
            .is_some_and(Voice::waits_its_turn_in_background);
        // One utterance per pulse, whichever the voice.
        let gate_open = self.gate.borrow_mut().can_dispatch(now, control_down);
        let Some(lowest) = due(self.front(), waits_its_turn, gate_open) else {
            return;
        };
        self.hand_over(lowest, now);
    }

    fn front(&self) -> Front {
        // The meter's and the Journal's windows leave the main one usable: what is said is heard
        // from them too.
        let usable = self.active.get() || self.meter_active.get() || self.journal_active.get();
        if usable && !self.menu_open.get() && self.modal_depth.get() == 0 {
            Front::Window
        } else if platform::another_application_in_front() {
            Front::OtherApplication
        } else {
            Front::MenuOrDialog
        }
    }

    /// Hands the next utterance of priority `lowest` or above to the voice, and writes its
    /// delivery, or why no voice said it, to the log.
    fn hand_over(&self, lowest: Priority, now: u64) {
        let advice = self.correction_within_reach();
        let message = self
            .policy
            .borrow_mut()
            .take_advising(lowest, now, advice.as_deref());
        // What expired on the way is written before what is said.
        self.write_traces();
        let Some(message) = message else {
            return;
        };
        self.last_said.set(now);
        if message.is_of_the_emergency_mute() {
            // What is still to be said from behind is of the state before.
            platform::withdraw_what_is_behind();
            if self.front() == Front::OtherApplication && self.say_from_behind(&message) {
                return;
            }
        }
        // The voice that said it, or why none did.
        let said = match self.voice.borrow_mut().as_mut() {
            Some(voice) => {
                let name = voice.name().unwrap_or_default();
                voice
                    .say(&message.text, message.priority.interrupts())
                    .map(|()| name)
            }
            None => Err("no speech channel".into()),
        };
        self.conclude(&message, said.map_err(Unsaid::Failed));
    }

    /// Hands `message` to the voices heard from behind another application, which tell later how it
    /// went; `false` when the usual voice is heard from there.
    fn say_from_behind(&self, message: &Utterance) -> bool {
        let handed = message.clone();
        let tell = move |said| {
            crate::with_window(|window| window.conclude(&handed, said));
        };
        self.voice.borrow().as_ref().is_some_and(|voice| {
            voice.say_behind_another_application(&message.text, &self.language.borrow(), tell)
        })
    }

    /// Writes to the log which voice said `message`, or why none did, as far as is known, and then
    /// to the Journal too, unless a newer one took its place.
    fn conclude(&self, message: &Utterance, said: Result<String, Unsaid>) {
        let (reason, error) = match said {
            Ok(voice) => {
                self.policy.borrow_mut().delivered(message, &voice);
                self.write_traces();
                return;
            }
            Err(Unsaid::Superseded) => (DropReason::Replaced, None),
            Err(Unsaid::Unanswered) => {
                let error = "VoiceOver did not answer, and may have said it";
                (DropReason::Unanswered, Some(error.to_string()))
            }
            Err(Unsaid::Failed(error)) => (DropReason::Unspoken, Some(error)),
        };
        self.policy.borrow_mut().unspoken(message, reason);
        self.write_traces();
        if let Some(error) = error {
            app_log::write(LogKind::Error, &format!("speech: {error}"));
            self.journal(&fill(
                &t("Announcement not delivered: {0}"),
                &[&message.text],
            ));
        }
    }
}

/// Under which key a refusal is announced.
/// The chord as wx-utils takes it: the modifiers and the key's English name.
/// wxWidgets' `wxID_PREFERENCES`, which wxdragon does not name.
const ID_PREFERENCES: i32 = 5022;

/// The menu id of `id`: its place in the registry, or on a Mac the stock id of its role, by which
/// wxWidgets moves the item to the application menu and sends it the system's own item.
fn menu_id(registry: &Registry, id: CommandId) -> i32 {
    match registry.app_menu_role(id) {
        Some(Role::About) => ID_ABOUT,
        Some(Role::Preferences) => ID_PREFERENCES,
        Some(Role::Quit) => ID_EXIT,
        None => FIRST_COMMAND_ID + i32::try_from(registry.index_of(id)).expect("few commands"),
    }
}

fn command_for_menu_id(registry: &Registry, menu_id: i32) -> Option<CommandId> {
    let by_role = registry.commands().iter().find(|c| {
        registry.app_menu_role(c.id).is_some() && self::menu_id(registry, c.id) == menu_id
    });
    if let Some(command) = by_role {
        return Some(command.id);
    }
    let index = usize::try_from(menu_id.checked_sub(FIRST_COMMAND_ID)?).ok()?;
    registry
        .at(index)
        .filter(|c| registry.app_menu_role(c.id).is_none())
        .map(|c| c.id)
}

/// How a chosen block is added: in series or in parallel, with the file it plays, if any.
type AddBlock = fn(&mut Session, &NewBlock, Option<AddedFile>) -> bool;

/// The file a block is added with.
#[derive(Clone)]
enum AddedFile {
    /// A convolution's impulse response.
    Response(ImpulseResponseAsset),
    /// A NAM block's model, and the gear type its file declares.
    Model {
        asset: ModelAsset,
        gear_type: Option<String>,
    },
}

/// Adds `block` as [`Session::add_block_on_preset`] does; a convolution or a NAM block plays
/// `file`.
fn add_in_series(session: &mut Session, block: &NewBlock, file: Option<AddedFile>) -> bool {
    match file {
        Some(AddedFile::Response(response)) => {
            session.add_convolution(&block.name, response).is_ok()
        }
        Some(AddedFile::Model { asset, gear_type }) => session
            .add_model(&block.name, asset, gear_type.as_deref())
            .is_ok(),
        None => session
            .add_block_on_preset(block.processor, block.preset, &block.name)
            .is_ok(),
    }
}

/// Adds `block` in a new lane, as [`Session::add_parallel_on_preset`] does; a convolution or a NAM
/// block plays `file`.
fn add_in_parallel(session: &mut Session, block: &NewBlock, file: Option<AddedFile>) -> bool {
    let (parallel, lane) = (t("Parallel"), t("Lane"));
    match file {
        Some(AddedFile::Response(response)) => session
            .add_parallel_convolution(&block.name, response, &parallel, &lane)
            .is_some(),
        Some(AddedFile::Model { asset, gear_type }) => session
            .add_parallel_model(&block.name, asset, gear_type.as_deref(), &parallel, &lane)
            .is_some(),
        None => session
            .add_parallel_on_preset(block.processor, block.preset, &block.name, &parallel, &lane)
            .is_some(),
    }
}

/// The menu bar, built from the registry: one menu per [`MenuId`], each command with its label,
/// its accelerator after the tab, and its help; `language`, the one in use, ticked.
fn menu_bar(
    registry: &Registry,
    languages: &[LanguageInfo],
    language: &str,
    verbosity: Verbosity,
    detailed: bool,
    compact: bool,
    clipping: bool,
) -> MenuBar {
    let mut bar = MenuBar::builder();
    for menu in MenuId::ALL {
        let built = menu_of(registry, registry.menu_entries(menu), None);
        bar = bar.append(built, &menu_title(menu));
    }
    let bar = bar.build();
    project_files::show_recent_projects(&bar, registry);
    if let Some(index) = languages.iter().position(|l| l.code == language) {
        let index = u8::try_from(index).expect("fewer than 256 languages");
        bar.check_item(menu_id(registry, CommandId::Language(index)), true);
    }
    let level = CommandId::Verbosity(verbosity);
    bar.check_item(menu_id(registry, level), true);
    bar.check_item(menu_id(registry, CommandId::DetailedJournal), detailed);
    bar.check_item(menu_id(registry, CommandId::CompactSettings), compact);
    bar.check_item(menu_id(registry, CommandId::AnnounceClipping), clipping);
    bar
}

/// A chain item's context menu: the registry's [`Registry::context_menu`], each menu a submenu
/// under its menu bar title, each command enabled only if `situation` lets it act.
fn context_menu(registry: &Registry, situation: &Situation<'_, Origin>) -> Menu {
    let built = Menu::builder().build();
    for (bar_menu, entries) in registry.context_menu() {
        let inner = menu_of(registry, entries, Some(situation));
        built.append_submenu(inner, &menu_title(bar_menu), "");
    }
    built
}

/// A menu holding `entries`: each command as [`append_command`] puts it, each submenu as a menu
/// of its own under its title, each separator.
fn menu_of(
    registry: &Registry,
    entries: Vec<MenuEntry<'_>>,
    situation: Option<&Situation<'_, Origin>>,
) -> Menu {
    let built = Menu::builder().build();
    for entry in entries {
        match entry {
            MenuEntry::Command(command) => append_command(&built, registry, command, situation),
            MenuEntry::Submenu(submenu, commands) => {
                let inner = Menu::builder().build();
                for command in commands {
                    append_command(&inner, registry, command, situation);
                }
                built.append_submenu(inner, &submenu_title(submenu), "");
            }
            MenuEntry::Separator => built.append_separator(),
        }
    }
    built
}

/// Appends `command` to `menu` with its text, its help and its kind; with a `situation`, enabled
/// only if the situation lets it act. Radio items that follow each other form one group.
fn append_command(
    menu: &Menu,
    registry: &Registry,
    command: &Command,
    situation: Option<&Situation<'_, Origin>>,
) {
    let kind = match command.kind {
        MenuKind::Normal => ItemKind::Normal,
        MenuKind::Radio => ItemKind::Radio,
        MenuKind::Check => ItemKind::Check,
    };
    let id = menu_id(registry, command.id);
    menu.append(
        id,
        &menu_text(&registry.menu_label(command.id), command),
        &command_help(command.id, registry.platform()),
        kind,
    );
    if let Some(situation) = situation {
        menu.enable_item(id, situation.available(command.id));
    }
}

/// A menu item's text: `label`, then the command's chord after a tab, which Windows reads as its
/// accelerator.
fn menu_text(label: &str, command: &Command) -> String {
    match command.chord {
        Some(chord) if is_placed(chord) => placed_menu_text(label, chord),
        Some(chord) => format!("{label}\t{}", chord.accelerator()),
        None => label.to_string(),
    }
}

/// Whether `chord` is a key known by its place.
fn is_placed(chord: Chord) -> bool {
    matches!(chord.key, Key::Placed(_))
}

/// [`menu_text`] for a key known by its place, which the window answers itself: its name alone, in the
/// layout in use. A name of one sign is left out, as wxWidgets would make an accelerator of it, which a
/// Mac answers in every window, in a text field too.
fn placed_menu_text(label: &str, chord: Chord) -> String {
    let name = chord.written(platform::current());
    if name.chars().count() > 1 {
        format!("{label}\t{name}")
    } else {
        label.to_string()
    }
}

fn tabs_label_text() -> String {
    t("Tabs")
}

fn chain_label_text() -> String {
    t("&Chain")
}

pub fn name_label_text() -> String {
    t("&Name (1 to 120 characters)")
}

fn lock_sound(sound: &Mutex<SoundSettings>) -> std::sync::MutexGuard<'_, SoundSettings> {
    sound.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Refuses `text`, typed for `descriptor`: the log records it and a message box over `parent`
/// gives the limits, the same from the pane and from the compact settings.
pub fn refuse_typed_value(parent: &dyn WxWidget, descriptor: &parameters::Descriptor, text: &str) {
    app_log::write(
        LogKind::Event,
        &format!("{}: {text:?} refused", descriptor.id),
    );
    MessageDialog::builder(parent, &descriptor.refusal_text(), "Namplivi")
        .with_style(MessageDialogStyle::OK | MessageDialogStyle::IconWarning)
        .build()
        .show_modal();
}

/// Lets the audio commands' chords answer in `dialog`, a text field's focus included: the
/// frame's accelerators do not reach a modal dialog. Every other key stays the dialog's.
pub fn answer_emergency_mute(dialog: &Dialog) {
    dialog.on_char_hook(|event| {
        let mut handled = false;
        if let WindowEventData::Keyboard(key) = &event {
            let key = &key.event;
            if let Some(chord) = chord_of(key) {
                handled = answer_audio_chord(chord);
            }
        }
        event.skip(!handled);
    });
}

/// Runs the audio command of `chord` from a dialog, if it is one (`answer_in_dialog`). A
/// dialog's own key handler calls it too: a key posted to a control, as a test posts it,
/// never goes through the char hook. Whether it was run.
pub fn answer_audio_chord(chord: Chord) -> bool {
    crate::with_window(|w| w.answer_in_dialog(chord)).unwrap_or(false)
}

/// The chord of a key event, for Space, Delete, Backspace (the Mac's Delete), Enter, Tab, a
/// letter, a digit, a printable sign or F1 to F24; `None` for any other key. On a Mac, Ctrl is
/// Command and the Control key is read from the system's own flags.
pub(crate) fn chord_of(key: &KeyEventData) -> Option<Chord> {
    let code = key.get_key_code()?;
    let key_of = match code {
        WXK_SPACE => Key::Space,
        WXK_DELETE => Key::Delete,
        WXK_BACK => Key::Back,
        WXK_RETURN => Key::Enter,
        WXK_TAB => Key::Tab,
        c @ (0x30..=0x39 | 0x41..=0x5A) => Key::Char(char::from_u32(c as u32)?),
        c if (WXK_F1..=WXK_F24).contains(&c) => Key::F(u8::try_from(c - WXK_F1 + 1).ok()?),
        c => {
            let sign = char::from_u32(u32::try_from(c).ok()?)?;
            if !sign.is_ascii_punctuation() || sign == '+' {
                return None;
            }
            Key::Char(sign)
        }
    };
    Some(Chord {
        ctrl: key.control_down(),
        mac_control: platform::mac_control_down(key.get_raw_key_flags()),
        alt: key.alt_down(),
        shift: key.shift_down(),
        key: key_of,
    })
}

/// A dialog showing `body` in a read-only, multi-line field the reading keys work in, so the
/// text can be read line by line, selected and copied. Escape and the Close button close it; F1
/// does what `help` says, which may add Enter to what closes it.
pub(crate) fn show_text(
    parent: &dyn WxWidget,
    title: &str,
    label: &str,
    body: &str,
    close: &str,
    help: TextHelp,
) {
    let dialog = Dialog::builder(parent, title).with_size(700, 500).build();
    answer_emergency_mute(&dialog);
    let _help = match help {
        TextHelp::Opens => crate::help_keys::register(dialog, help::text_window_help),
        TextHelp::OpensAndEnterCloses => {
            crate::help_keys::register(dialog, help::text_window_that_enter_closes_help)
        }
        TextHelp::SaidOnly => crate::help_keys::register_said_only(dialog, || {
            t("The help you just heard, then the help of every command.")
        }),
    };
    let panel = Panel::builder(&dialog).build();
    panel.set_label("");
    let caption = StaticText::builder(&panel).with_label(label).build();
    let field = TextCtrl::builder(&panel)
        .with_value(body)
        .with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly)
        .build();
    let close_button = Button::builder(&panel)
        .with_id(ID_CANCEL)
        .with_label(close)
        .build();
    dialog.set_escape_id(ID_CANCEL);

    let sizer = BoxSizer::builder(Orientation::Vertical).build();
    sizer.add(&caption, 0, SizerFlag::All, 8);
    sizer.add(
        &field,
        1,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right,
        8,
    );
    sizer.add(&close_button, 0, SizerFlag::AlignRight | SizerFlag::All, 8);
    panel.set_sizer(sizer, true);
    let dialog_sizer = BoxSizer::builder(Orientation::Vertical).build();
    dialog_sizer.add(&panel, 1, SizerFlag::Expand, 0);
    dialog.set_sizer(dialog_sizer, true);

    if help == TextHelp::OpensAndEnterCloses {
        // The field keeps Enter from the dialog's default button.
        field.on_key_down(move |event| {
            if let WindowEventData::Keyboard(key) = &event
                && matches!(
                    key.event.get_key_code(),
                    Some(WXK_RETURN | WXK_NUMPAD_ENTER)
                )
            {
                dialog.end_modal(ID_CANCEL);
                return;
            }
            event.skip(true);
        });
    }

    dialog.centre();
    field.set_insertion_point(0);
    field.set_focus();
    dialog.show_modal();
    dialog.destroy();
}

#[cfg(test)]
mod tests {
    use super::*;
    use namplivi_core::text::menu_label;

    use namplivi_core::text::with_locale;

    #[test]
    fn alt_letters_are_unique_in_every_language() {
        for language in languages() {
            with_locale(&language.code, || {
                // Alt+letter reaches the menu bar and the window's labelled controls alike.
                let mut labels: Vec<String> = MenuId::ALL.into_iter().map(menu_title).collect();
                labels.push(chain_label_text());
                labels.push(command_label(CommandId::Help));
                crate::mnemonics::assert_unique(&language.code, &labels, true);
            });
        }
    }

    #[test]
    fn the_add_dialog_letters_are_unique_in_every_language() {
        for language in languages() {
            with_locale(&language.code, || {
                let labels = [
                    crate::add_dialog::type_label_text(),
                    crate::add_dialog::preset_label_text(),
                    name_label_text(),
                    t("&OK"),
                    t("&Cancel"),
                ];
                crate::mnemonics::assert_unique(&language.code, &labels, true);
            });
        }
    }

    #[test]
    fn alt_letters_are_unique_within_each_menu_in_every_language() {
        let registry = Registry::standard(languages().len(), Platform::Windows);
        for language in languages() {
            with_locale(&language.code, || {
                for menu in MenuId::ALL {
                    let entries = registry.menu_entries(menu);
                    let labels: Vec<String> = entries
                        .iter()
                        .filter_map(|entry| match entry {
                            MenuEntry::Command(c) => Some(menu_label(c.id)),
                            MenuEntry::Submenu(submenu, _) => Some(submenu_title(*submenu)),
                            MenuEntry::Separator => None,
                        })
                        .collect();
                    // A command may go without a letter: it stays reachable by the arrows.
                    crate::mnemonics::assert_unique(&language.code, &labels, false);
                    for entry in &entries {
                        if let MenuEntry::Submenu(submenu, commands) = entry {
                            // A submenu opens by its letter like a menu: it needs one.
                            crate::mnemonics::assert_unique(
                                &language.code,
                                &[submenu_title(*submenu)],
                                true,
                            );
                            // Each language is named in itself, without a letter; every other
                            // item of a submenu has one.
                            let lettered = commands
                                .iter()
                                .all(|c| !matches!(c.id, CommandId::Language(_)));
                            let labels: Vec<String> =
                                commands.iter().map(|c| menu_label(c.id)).collect();
                            crate::mnemonics::assert_unique(&language.code, &labels, lettered);
                        }
                    }
                }
            });
        }
    }

    #[test]
    fn the_context_menus_submenus_have_unique_letters_in_every_language() {
        let registry = Registry::standard(languages().len(), Platform::Windows);
        for language in languages() {
            with_locale(&language.code, || {
                let titles: Vec<String> = registry
                    .context_menu()
                    .into_iter()
                    .map(|(menu, _)| menu_title(menu))
                    .collect();
                crate::mnemonics::assert_unique(&language.code, &titles, true);
            });
        }
    }

    #[test]
    fn the_application_crate_finds_the_shared_catalogue() {
        with_locale("fr", || assert_eq!(menu_title(MenuId::File), "&Fichier"));
    }

    #[test]
    #[should_panic(expected = "with_locale")]
    fn a_string_of_this_crate_read_outside_with_locale_fails_at_once() {
        menu_title(MenuId::File);
    }

    #[test]
    #[should_panic(expected = "with_locale")]
    fn a_string_of_the_core_read_outside_with_locale_fails_at_once() {
        command_label(CommandId::Exit);
    }

    #[test]
    fn menu_ids_map_back_to_their_commands() {
        let registry = Registry::standard(2, Platform::Windows);
        for command in registry.commands() {
            assert_eq!(
                command_for_menu_id(&registry, menu_id(&registry, command.id)),
                Some(command.id)
            );
        }
        assert_eq!(command_for_menu_id(&registry, ID_HIGHEST), None);
        assert_eq!(command_for_menu_id(&registry, FIRST_COMMAND_ID + 100), None);
    }

    #[test]
    fn on_a_mac_about_settings_and_quit_take_the_stock_ids_of_the_application_menu() {
        let registry = Registry::standard(2, Platform::Mac);
        for (id, stock) in [
            (CommandId::About, ID_ABOUT),
            (CommandId::AudioSettings, ID_PREFERENCES),
            (CommandId::Exit, ID_EXIT),
        ] {
            assert_eq!(menu_id(&registry, id), stock, "{id:?}");
            assert_eq!(command_for_menu_id(&registry, stock), Some(id));
        }
        for command in registry.commands() {
            assert_eq!(
                command_for_menu_id(&registry, menu_id(&registry, command.id)),
                Some(command.id)
            );
        }
        let windows = Registry::standard(2, Platform::Windows);
        assert_eq!(command_for_menu_id(&windows, ID_EXIT), None);
        assert_ne!(menu_id(&windows, CommandId::Exit), ID_EXIT);
    }
}
