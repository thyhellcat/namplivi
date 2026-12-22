//! What the application says, and when: every event goes to the journal; an event the screen
//! reader already covers goes nowhere else; the rest is grouped by key, de-duplicated and
//! rate-limited before it is spoken. Times are milliseconds of a monotonic clock the caller
//! passes in, so the policy is tested without waiting.
//!
//! Each announcement leaves a trace at each moment of its life, which the application writes to
//! its log: its entry into the queue, then its delivery or its drop with the reason. The log then
//! tells a key never received from an announcement held back and from one said.
//!
//! Owned by the UI thread.

use std::collections::VecDeque;

use crate::log::{LocalTime, LogKind};
use crate::platform::Platform;
use crate::text::t;

/// The announcement level: Minimal says only the announcements chosen for it, Normal says them all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Verbosity {
    #[default]
    Minimal,
    Normal,
}

impl Verbosity {
    /// Its key in the settings file.
    pub const SETTING: &'static str = "announcements";

    /// The level a settings file keeps, the default when it keeps none or one unknown. A level
    /// removed since, `verbose`, said everything Normal says: it reads as Normal.
    pub fn read(settings: &crate::settings::Settings) -> Verbosity {
        match settings.value(Self::SETTING) {
            Some("normal" | "verbose") => Verbosity::Normal,
            _ => Verbosity::default(),
        }
    }

    pub fn write(self, settings: &mut crate::settings::Settings) {
        let word = match self {
            Verbosity::Minimal => "minimal",
            Verbosity::Normal => "normal",
        };
        settings.set_value(Self::SETTING, word);
    }
}

/// Each thing the application announces. It decides the lowest level it is said at; its urgency,
/// whether it passes the others, is the caller's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Announcement {
    /// The announcement level changed, the answer to its command.
    LevelChanged,
    SettingsNotSaved,
    /// A language chosen for the interface.
    LanguageChosen,
    AudioFault,
    EmergencyMute,
    /// The emergency mute's chord brought the sound back.
    SoundRestored,
    /// The system-wide mute chord could not be registered, said at start.
    ShortcutUnavailable,
    AudioError,
    EngineUnavailable,
    DevicesUnavailable,
    DriverAbsent,
    DriverLost,
    DriverBack,
    DriverAwaited,
    DriverSettings,
    NoDriver,
    AudioLoading,
    AudioReady,
    AudioStopped,
    AudioBusy,
    AudioConfigured,
    Undone,
    Redone,
    BlockCopied,
    EmptyChain,
    ProjectOpened,
    /// The next or previous project of the folder opened, by its name.
    NeighbourOpened,
    /// Going to the next or previous project refused: at an end of the folder, or from no file.
    NoNeighbourProject,
    /// A recent project whose file is gone.
    RecentProjectGone,
    ProjectSaved,
    /// Files the chain just opened plays, which are nowhere.
    ProjectFilesMissing,
    /// Saved without a file its chain plays, which was not found.
    ProjectSavedIncomplete,
    /// The chain of an instance opened in its tab.
    InstanceChainOpened,
    MeterComplete,
    ModelChosen,
    ImpulseResponseChosen,
    ImpulseResponseRemoved,
    NormalizedUnavailable,
    /// The refusals of a command on the selected block.
    NoBlock,
    NotNam,
    NoImpulseResponse,
    /// What a dialog chose for a block the host took out of the chain meanwhile.
    BlockGone,
    /// A command of one kind of block refused on the block selected: a block of another kind, or
    /// a harmonizer bypassed.
    WrongBlock,
    /// Removing a delay's loop model when it has none.
    NoLoopModel,
    /// A delay's loop model taken off.
    LoopModelRemoved,
    /// A block's settings put back by their command.
    SettingsReset,
    /// The compact settings switched on or off, the answer to their command.
    CompactSettings,
    /// A command on a lane refused outside a lane.
    NoLane,
    /// An edit of the chain refused where the selection is: no lane to paste one after, no room for
    /// one more, or nowhere further to move.
    EditRefused,
    /// A lane's pan moved, or left where it was, by its command: the lane and the value.
    LanePanned,
    /// The general volume moved, or left where it was, by its two keys.
    VolumeMoved,
    /// The general volume lowered by as much as the output clipped, or nothing to correct.
    OutputCorrected,
    /// A command of the local audio refused in an instance's tab.
    HeldByTheDaw,
    /// The name of the tab a command went to.
    TabShown,
    TabRefused,
    /// A plugin instance of another protocol refused.
    LinkRefused,
    InstanceKeptItsChain,
    InstanceChainUnreadable,
    /// The host gave an instance a chain the application cannot read: its tab shows another.
    HostChainUnreadable,
    InstanceClosed,
    SignedIn,
    DownloadEnded,
    ToneListLoaded,
    Tone3000Failed,
    /// Signed out of TONE3000, the answer to its command.
    SignedOut,
    /// Signing out refused: no session is kept.
    NotSignedIn,
    /// The sign-in code copied, or not.
    CodeCopied,
    /// The audio status copied, or not.
    StatusCopied,
    /// A tone added to the TONE3000 favorites, or removed from them.
    Favorite,
    /// The chain emptied by Ctrl+N, in any tab.
    NewChain,
    /// The Detailed journal setting switched, the answer to its command.
    DetailedJournal,
    /// A tab's input or output clips.
    Clipping,
    /// The clipping announcements switched, the answer to their command.
    ClippingSwitched,
    /// An agreement to a model's unknown rate that could not be kept for the next run.
    AgreementNotSaved,
    /// The help of the focused element, which F1 asked for.
    Help,
    /// The update command refused: no update looked for in this run, or one already under way.
    UpdateRefused,
    /// The unsaved changes kept as Namplivi left for an installation, opened again at the start.
    ChangesRestored,
    /// The chain of a run that stopped unexpectedly, given back at the start.
    SessionRestored,
    /// The last project, or the chain of a run that stopped unexpectedly, not given back.
    SessionNotReopened,
    /// The manual could not be written or opened in the browser.
    ManualNotOpened,
    /// The note the tuner locked, when "Say notes" is checked, or the reading its button asks for.
    TunerNote,
    /// The tuner refused: no engine that runs it, or an instance's tab.
    NoTuner,
    /// A command that listens to the user asks them to play, says what it found, or that it stopped or
    /// heard too little.
    Listening,
    /// A command that listens refused: no sound plays.
    NoSound,
    /// A block preset saved, or loaded on the selected block.
    PresetSaved,
    PresetLoaded,
    /// A preset applied without a file it names, missing or changed.
    PresetSetAside,
    /// A preset not saved, not read, or of another type: the chain is unchanged.
    PresetRefused,
    /// What a file browser says of a folder: it is being read, and nothing loads yet, or it cannot
    /// be.
    FolderBeingRead,
    /// The new state of a check box of the chain or of a TONE3000 list, after a key the screen
    /// reader does not follow.
    CheckState,
    /// A folder the system did not open in its file manager.
    FolderNotOpened,
    /// A plugin the application carries could not be installed at start, or its path recorded.
    PluginsNotInstalled,
}

impl Announcement {
    pub const ALL: [Announcement; 92] = {
        use Announcement::*;
        [
            LevelChanged,
            SettingsNotSaved,
            LanguageChosen,
            AudioFault,
            EmergencyMute,
            SoundRestored,
            ShortcutUnavailable,
            AudioError,
            EngineUnavailable,
            DevicesUnavailable,
            DriverAbsent,
            DriverLost,
            DriverBack,
            DriverAwaited,
            DriverSettings,
            NoDriver,
            AudioLoading,
            AudioReady,
            AudioStopped,
            AudioBusy,
            AudioConfigured,
            Undone,
            Redone,
            BlockCopied,
            EmptyChain,
            ProjectOpened,
            NeighbourOpened,
            NoNeighbourProject,
            RecentProjectGone,
            ProjectSaved,
            ProjectSavedIncomplete,
            ProjectFilesMissing,
            InstanceChainOpened,
            MeterComplete,
            ModelChosen,
            ImpulseResponseChosen,
            ImpulseResponseRemoved,
            NormalizedUnavailable,
            NoBlock,
            NotNam,
            NoImpulseResponse,
            BlockGone,
            WrongBlock,
            NoLoopModel,
            LoopModelRemoved,
            SettingsReset,
            CompactSettings,
            NoLane,
            EditRefused,
            LanePanned,
            VolumeMoved,
            OutputCorrected,
            HeldByTheDaw,
            TabShown,
            TabRefused,
            LinkRefused,
            InstanceKeptItsChain,
            InstanceChainUnreadable,
            HostChainUnreadable,
            InstanceClosed,
            SignedIn,
            DownloadEnded,
            ToneListLoaded,
            Tone3000Failed,
            SignedOut,
            NotSignedIn,
            CodeCopied,
            StatusCopied,
            Favorite,
            NewChain,
            DetailedJournal,
            Clipping,
            ClippingSwitched,
            AgreementNotSaved,
            Help,
            UpdateRefused,
            ChangesRestored,
            SessionRestored,
            SessionNotReopened,
            ManualNotOpened,
            TunerNote,
            NoTuner,
            Listening,
            NoSound,
            PresetSaved,
            PresetLoaded,
            PresetSetAside,
            PresetRefused,
            FolderBeingRead,
            CheckState,
            FolderNotOpened,
            PluginsNotInstalled,
        ]
    };

    /// The lowest level it is said at.
    pub fn minimum(self) -> Verbosity {
        use Announcement::*;
        match self {
            LanguageChosen
            | ShortcutUnavailable
            | DriverBack
            | DriverAwaited
            | DriverSettings
            | AudioLoading
            | AudioReady
            | AudioStopped
            | AudioConfigured
            | Undone
            | Redone
            | BlockCopied
            | ProjectOpened
            | ProjectSaved
            | InstanceChainOpened
            | NewChain
            | MeterComplete
            | ModelChosen
            | ImpulseResponseChosen
            | InstanceClosed
            | PresetSaved
            | PresetLoaded
            | SignedOut => Verbosity::Normal,
            LevelChanged
            | SettingsNotSaved
            | AudioFault
            | EmergencyMute
            | SoundRestored
            | AudioError
            | EngineUnavailable
            | DevicesUnavailable
            | DriverAbsent
            | DriverLost
            | NoDriver
            | AudioBusy
            | EmptyChain
            | ProjectSavedIncomplete
            | ProjectFilesMissing
            | ImpulseResponseRemoved
            | NormalizedUnavailable
            | NoBlock
            | NotNam
            | NoImpulseResponse
            | BlockGone
            | NeighbourOpened
            | NoNeighbourProject
            | RecentProjectGone
            | WrongBlock
            | NoLoopModel
            | LoopModelRemoved
            | SettingsReset
            | CompactSettings
            | NoLane
            | EditRefused
            | LanePanned
            | VolumeMoved
            | OutputCorrected
            | HeldByTheDaw
            | TabShown
            | TabRefused
            | LinkRefused
            | InstanceKeptItsChain
            | InstanceChainUnreadable
            | HostChainUnreadable
            | SignedIn
            | DownloadEnded
            | ToneListLoaded
            | Tone3000Failed
            | NotSignedIn
            | CodeCopied
            | StatusCopied
            | Favorite
            | DetailedJournal
            | Clipping
            | ClippingSwitched
            | AgreementNotSaved
            | Help
            | UpdateRefused
            | ChangesRestored
            | SessionRestored
            | SessionNotReopened
            | ManualNotOpened
            | TunerNote
            | NoTuner
            | Listening
            | NoSound
            | PresetSetAside
            | PresetRefused
            | FolderBeingRead
            | CheckState
            | FolderNotOpened
            | PluginsNotInstalled => Verbosity::Minimal,
        }
    }

    /// Whether it answers a gesture the user may repeat at once, such as a key refused: each press
    /// then has its answer, in place of the one still waiting, and the repeat interval holds none
    /// back.
    pub fn answers_each_press(self) -> bool {
        use Announcement::*;
        matches!(
            self,
            NoBlock
                | NotNam
                | NoImpulseResponse
                | WrongBlock
                | NoLoopModel
                | NoLane
                | EditRefused
                | NoNeighbourProject
                | HeldByTheDaw
                | TabRefused
                | NotSignedIn
                | UpdateRefused
                | NoTuner
                | Listening
                | NoSound
                | FolderBeingRead
                | NoDriver
                | TabShown
                | LanePanned
                | VolumeMoved
                | OutputCorrected
                | CheckState
                | TunerNote
                | Help
        )
    }

    /// What it is about: announcements of one key are grouped (`EventKey`).
    pub fn key(self) -> EventKey {
        use Announcement::*;
        match self {
            LevelChanged | SettingsNotSaved | DetailedJournal | ClippingSwitched
            | CompactSettings | FolderNotOpened => EventKey::SETTINGS,
            Clipping => EventKey::CLIPPING,
            LanguageChosen => EventKey::LANGUAGE,
            AudioFault => EventKey::AUDIO_FAULT,
            EmergencyMute => EventKey::AUDIO_MUTE,
            SoundRestored => EventKey::AUDIO_RESTORE,
            ShortcutUnavailable => EventKey::AUDIO_HOTKEY,
            AudioError => EventKey::AUDIO_ERROR,
            EngineUnavailable => EventKey::AUDIO_ENGINE,
            DevicesUnavailable => EventKey::AUDIO_DEVICES,
            DriverAbsent => EventKey::AUDIO_ABSENT,
            DriverLost | DriverBack | DriverAwaited => EventKey::AUDIO_DRIVER,
            DriverSettings => EventKey::AUDIO_DRIVER_SETTINGS,
            NoDriver => EventKey::AUDIO_CONFIG,
            AudioLoading => EventKey::AUDIO_LOADING,
            AudioReady => EventKey::AUDIO_READY,
            AudioStopped => EventKey::AUDIO_STOP,
            AudioBusy => EventKey::AUDIO_BUSY,
            AudioConfigured => EventKey::AUDIO_CONFIGURED,
            Undone | Redone | BlockCopied | StatusCopied | EmptyChain | SettingsReset => {
                EventKey::RESULT
            }
            CheckState => EventKey::CHECK_STATE,
            ProjectOpened | NeighbourOpened | NoNeighbourProject | RecentProjectGone
            | InstanceChainOpened | NewChain | ChangesRestored | SessionRestored
            | SessionNotReopened => EventKey::PROJECT_OPEN,
            ProjectSaved | ProjectSavedIncomplete => EventKey::PROJECT_SAVE,
            ProjectFilesMissing => EventKey::PROJECT_FILES,
            MeterComplete => EventKey::METER_COMPLETE,
            ModelChosen => EventKey::MODEL_CHOSEN,
            AgreementNotSaved => EventKey::MODEL_AGREEMENT,
            ImpulseResponseChosen => EventKey::IR_CHOSEN,
            ImpulseResponseRemoved => EventKey::IR_REMOVED,
            LoopModelRemoved => EventKey::MODEL_REMOVED,
            NormalizedUnavailable => EventKey::PARAMETER_REFUSED,
            NoBlock | NotNam | NoImpulseResponse | BlockGone | WrongBlock | NoLoopModel
            | NoLane => EventKey::AUDIO_SELECT,
            EditRefused => EventKey::EDIT_REFUSED,
            LanePanned => EventKey::LANE_PAN,
            VolumeMoved | OutputCorrected => EventKey::VOLUME,
            HeldByTheDaw => EventKey::REMOTE,
            TabShown | TabRefused => EventKey::TAB,
            LinkRefused
            | InstanceKeptItsChain
            | InstanceChainUnreadable
            | HostChainUnreadable
            | InstanceClosed => EventKey::LINK,
            SignedIn | Tone3000Failed | SignedOut | NotSignedIn | CodeCopied => EventKey::TONE3000,
            DownloadEnded => EventKey::TONE3000_DOWNLOAD,
            ToneListLoaded => EventKey::TONE3000_LIST,
            Favorite => EventKey::TONE3000_FAVORITE,
            Help | ManualNotOpened => EventKey::HELP,
            UpdateRefused => EventKey::UPDATE,
            TunerNote => EventKey::TUNER_NOTE,
            Listening => EventKey::LISTENING,
            NoTuner | NoSound | FolderBeingRead => EventKey::AUDIO_SELECT,
            PresetSaved | PresetLoaded | PresetSetAside | PresetRefused => EventKey::PRESET,
            PluginsNotInstalled => EventKey::PLUGINS,
        }
    }
}

/// How far from the window an event is heard, and whether it cuts what the screen reader says. The
/// order is that of where each is still said: [`due`] gives the lowest one that passes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    /// Said in the window alone, after what the screen reader is saying.
    Ordinary,
    /// Said from another application too, after what the screen reader is saying, by a voice that can
    /// (`due`): an ordinary event in all else, whose turn and rate it shares.
    Everywhere,
    /// A failure, an audio event: said wherever the user is, at once. It cuts the screen reader,
    /// passes the others and has its own rate.
    Urgent,
}

impl Priority {
    /// Whether it cuts what the screen reader is saying.
    pub fn interrupts(self) -> bool {
        self == Priority::Urgent
    }

    /// Its fixed English word in the log.
    pub fn word(self) -> &'static str {
        match self {
            Priority::Ordinary => "ordinary",
            Priority::Everywhere => "everywhere",
            Priority::Urgent => "urgent",
        }
    }
}

/// What an event is about. Events of one key and priority are grouped: only the latest text is
/// spoken. Every key is one of the constants below, so that a key mistyped cannot split a group in
/// two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventKey(&'static str);

impl EventKey {
    /// Namplivi's own update.
    pub const UPDATE: EventKey = EventKey("update");
    /// A block preset saved, loaded, applied without a file, or refused.
    pub const PRESET: EventKey = EventKey("preset");
    /// The result of an edit to the chain: undone, redone, copied, a block's settings put back.
    pub const RESULT: EventKey = EventKey("result");
    /// Why an edit to the chain is refused where the selection is.
    pub const EDIT_REFUSED: EventKey = EventKey("chain:refused");
    /// A chain item's check box, checked or unchecked.
    pub const CHECK_STATE: EventKey = EventKey("chain:check");
    /// The interface's language, switched.
    pub const LANGUAGE: EventKey = EventKey("language");
    /// A setting switched, or not saved.
    pub const SETTINGS: EventKey = EventKey("settings");
    /// The note the tuner locked: only the latest is said.
    pub const TUNER_NOTE: EventKey = EventKey("tuner:note");
    /// What a command that listens to the user asks, then answers: only the latest is said.
    pub const LISTENING: EventKey = EventKey("listening");
    /// Why a model, an impulse response or a measurement cannot be chosen now.
    pub const AUDIO_SELECT: EventKey = EventKey("audio:select");
    /// A model given to a block.
    pub const MODEL_CHOSEN: EventKey = EventKey("model:chosen");
    /// An agreement to a model's unknown rate not saved.
    pub const MODEL_AGREEMENT: EventKey = EventKey("model:agreement");
    /// An impulse response given to a block.
    pub const IR_CHOSEN: EventKey = EventKey("ir:chosen");
    /// An impulse response taken off a block.
    pub const IR_REMOVED: EventKey = EventKey("ir:removed");
    /// A delay's loop model taken off.
    pub const MODEL_REMOVED: EventKey = EventKey("model:removed");
    /// A lane's pan moved by its command.
    pub const LANE_PAN: EventKey = EventKey("lane:pan");
    /// The general volume moved by its keys.
    pub const VOLUME: EventKey = EventKey("chain:volume");
    /// A choice a setting refused.
    pub const PARAMETER_REFUSED: EventKey = EventKey("parameter:refused");
    /// A project opened.
    pub const PROJECT_OPEN: EventKey = EventKey("project:open");
    /// The files a project opened does not find: said after its opening, never in its place.
    pub const PROJECT_FILES: EventKey = EventKey("project:files");
    /// A project saved.
    pub const PROJECT_SAVE: EventKey = EventKey("project:save");
    /// A measurement of the NAM meter, finished.
    pub const METER_COMPLETE: EventKey = EventKey("meter:complete");
    /// The tab gone to, by its name, or why a tab command is refused.
    pub const TAB: EventKey = EventKey("tab");
    /// A plugin instance's link: refused, closed with its instance, or its chain refused by the
    /// instance.
    pub const LINK: EventKey = EventKey("link");
    /// A command of the local audio, refused in a remote tab.
    pub const REMOTE: EventKey = EventKey("remote");
    /// The TONE3000 account: signed in, signed out, or why not.
    pub const TONE3000: EventKey = EventKey("tone3000");
    /// A list of TONE3000 tones loaded: how many it holds.
    pub const TONE3000_LIST: EventKey = EventKey("tone3000:list");
    /// A tone added to the TONE3000 favorites, or removed from them.
    pub const TONE3000_FAVORITE: EventKey = EventKey("tone3000:favorite");
    /// A tone downloaded from TONE3000.
    pub const TONE3000_DOWNLOAD: EventKey = EventKey("tone3000:download");
    /// The plugins the application installs at start.
    pub const PLUGINS: EventKey = EventKey("plugins");
    /// A tab's input or output that clips: each side of each tab apart (`Event::about`).
    pub const CLIPPING: EventKey = EventKey("clipping");
    /// The help F1 says.
    pub const HELP: EventKey = EventKey("help");
    /// What only the journal keeps.
    pub const JOURNAL: EventKey = EventKey("journal");
    // The transport's messages (`audio::Say`).
    pub const AUDIO_CONFIG: EventKey = EventKey("audio:config");
    pub const AUDIO_LOADING: EventKey = EventKey("audio:loading");
    pub const AUDIO_READY: EventKey = EventKey("audio:ready");
    pub const AUDIO_STOP: EventKey = EventKey("audio:stop");
    pub const AUDIO_BUSY: EventKey = EventKey("audio:busy");
    pub const AUDIO_CONFIGURED: EventKey = EventKey("audio:configured");
    pub const AUDIO_FAULT: EventKey = EventKey("audio:fault");
    pub const AUDIO_MUTE: EventKey = EventKey("audio:mute");
    pub const AUDIO_RESTORE: EventKey = EventKey("audio:restore");
    pub const AUDIO_HOTKEY: EventKey = EventKey("audio:hotkey");
    pub const AUDIO_ERROR: EventKey = EventKey("audio:error");
    pub const AUDIO_ENGINE: EventKey = EventKey("audio:engine");
    pub const AUDIO_DEVICES: EventKey = EventKey("audio:devices");
    /// The configured devices, absent when F5 opens them.
    pub const AUDIO_ABSENT: EventKey = EventKey("audio:absent");
    pub const AUDIO_DRIVER: EventKey = EventKey("audio:driver");
    pub const AUDIO_DRIVER_SETTINGS: EventKey = EventKey("audio:driver-settings");
    pub const AUDIO_SOUND_TEST: EventKey = EventKey("audio:sound-test");
    pub const AUDIO_SOUND: EventKey = EventKey("audio:sound");

    pub fn as_str(self) -> &'static str {
        self.0
    }

    /// Whether what publishes it only does when it has something new to say: the repeat interval
    /// would only make it late.
    fn paces_itself(self) -> bool {
        self == EventKey::CLIPPING
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub key: EventKey,
    /// Which of several things of one key it is about: each is grouped and said apart.
    pub about: String,
    pub text: String,
    pub priority: Priority,
    /// Spoken only at this verbosity or above.
    pub minimum: Verbosity,
    /// Something the screen reader already says by itself: journal only, never spoken.
    pub journal_only: bool,
    /// The sentence that takes the place of `text` when what it advises can be done as a voice takes
    /// it: the user may leave the window while it waits. The journal then gets its line only as it
    /// leaves the queue, worded as it was said.
    pub advising: Option<String>,
}

impl Event {
    /// An announcement to speak, from the level it decides.
    pub fn spoken(announcement: Announcement, text: &str, priority: Priority) -> Self {
        Event {
            key: announcement.key(),
            about: String::new(),
            text: text.into(),
            priority,
            minimum: announcement.minimum(),
            journal_only: false,
            advising: None,
        }
    }

    /// The same, worded `advising` where its advice can be followed ([`Event::advising`]).
    pub fn advising(self, advising: String) -> Self {
        Event {
            advising: Some(advising),
            ..self
        }
    }

    /// The same, about `what` among the things its key covers.
    pub fn about(self, what: &str) -> Self {
        Event {
            about: what.into(),
            ..self
        }
    }

    /// An event kept in the journal and never spoken: the screen reader already says it, or nobody
    /// needs to hear it.
    pub fn journal_only(key: EventKey, text: &str) -> Self {
        Event {
            key,
            about: String::new(),
            text: text.into(),
            priority: Priority::Ordinary,
            minimum: Verbosity::Normal,
            journal_only: true,
            advising: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalEntry {
    pub sequence: u64,
    /// The local time the event happened, as the journal shows it.
    pub time: LocalTime,
    pub event: Event,
}

/// One utterance, ready for the speech channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Utterance {
    pub text: String,
    pub priority: Priority,
    pub key: EventKey,
    /// What its event was about.
    pub about: String,
}

impl Utterance {
    /// Whether it says that the emergency mute cut the sound, or that the sound is back: a user away
    /// from the window must hear it whatever their screen reader takes from there.
    pub fn is_of_the_emergency_mute(&self) -> bool {
        matches!(self.key, EventKey::AUDIO_MUTE | EventKey::AUDIO_RESTORE)
    }
}

/// Why an announcement left the queue without being said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropReason {
    /// Not said within `EXPIRY_MS`: it would no longer make sense.
    Expired,
    /// A newer event of its key took its place, or a full queue pushed it out for an urgent one.
    Replaced,
    /// The queue was full of events none of which is urgent: it never entered.
    Full,
    /// Taken back before its turn: the verbosity changed, a newer help took its place, or what it
    /// was about closed.
    Withdrawn,
    /// Taken from the queue, but no voice said it: none was there, or it failed.
    Unspoken,
    /// Given to a screen reader that did not answer: it may have said it.
    Unanswered,
}

/// A moment of an announcement's life: its entry into the queue, its delivery to a voice, or its
/// drop with the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trace {
    Queued {
        text: String,
        priority: Priority,
    },
    /// Handed to `voice`, the name of what received it.
    Delivered {
        text: String,
        priority: Priority,
        voice: String,
    },
    Dropped {
        text: String,
        key: EventKey,
        /// What it was about, among the things its key covers.
        about: String,
        reason: DropReason,
    },
}

impl Trace {
    /// Its log entry: a fixed English field in brackets, then the text as it was announced.
    pub fn log_entry(&self) -> (LogKind, String) {
        match self {
            Trace::Queued { text, priority } => {
                (LogKind::Queued, format!("[{}] {text}", priority.word()))
            }
            Trace::Delivered {
                text,
                priority,
                voice,
            } => {
                let kind = if priority.interrupts() {
                    LogKind::UrgentAnnouncement
                } else {
                    LogKind::Announcement
                };
                (kind, format!("[{voice}] {text}"))
            }
            Trace::Dropped { text, reason, .. } => {
                let reason = match reason {
                    DropReason::Expired => "expired",
                    DropReason::Replaced => "replaced",
                    DropReason::Full => "full",
                    DropReason::Withdrawn => "withdrawn",
                    DropReason::Unspoken => "unspoken",
                    DropReason::Unanswered => "unanswered",
                };
                (LogKind::Dropped, format!("[{reason}] {text}"))
            }
        }
    }
}

pub const JOURNAL_CAPACITY: usize = 500;
pub const QUEUE_CAPACITY: usize = 50;
/// An event waits this long for its repeats before it is spoken.
pub const GROUPING_MS: u64 = 150;
/// Each priority speaks at most one utterance per interval: two a second.
pub const RATE_MS: u64 = 500;
/// The same key is not spoken twice within this interval.
pub const REPEAT_MS: u64 = 2000;
/// An event not spoken within this delay is dropped: it would no longer make sense.
pub const EXPIRY_MS: u64 = 10_000;

#[derive(Debug)]
struct Pending {
    event: Event,
    /// When it happened, for its line of the journal.
    time: LocalTime,
    first: u64,
    order: u64,
    /// The answer to the user's own command: spoken whatever the verbosity, and never held back by
    /// the repeat interval.
    answer: bool,
}

#[derive(Debug, Default)]
pub struct AnnouncementPolicy {
    journal: VecDeque<JournalEntry>,
    pending: Vec<Pending>,
    /// The priority, the key and what it was about of each event spoken lately, and when.
    spoken: Vec<((Priority, EventKey, String), u64)>,
    sequence: u64,
    next_ordinary: u64,
    next_urgent: u64,
    verbosity: Verbosity,
    discarded_journal_entries: u64,
    dropped_speech: u64,
    traces: Vec<Trace>,
}

impl AnnouncementPolicy {
    /// A policy that starts at `verbosity`, the level the settings keep.
    pub fn new(verbosity: Verbosity) -> Self {
        AnnouncementPolicy {
            verbosity,
            ..AnnouncementPolicy::default()
        }
    }

    pub fn journal(&self) -> impl Iterator<Item = &JournalEntry> {
        self.journal.iter()
    }

    pub fn discarded_journal_entries(&self) -> u64 {
        self.discarded_journal_entries
    }

    pub fn dropped_speech(&self) -> u64 {
        self.dropped_speech
    }

    /// The traces left since the last call, oldest first.
    pub fn take_traces(&mut self) -> Vec<Trace> {
        std::mem::take(&mut self.traces)
    }

    fn queued(&mut self, event: &Event) {
        self.traces.push(Trace::Queued {
            text: event.text.clone(),
            priority: event.priority,
        });
    }

    /// Records that `utterance`, taken from the queue, was handed to `voice`.
    pub fn delivered(&mut self, utterance: &Utterance, voice: &str) {
        self.traces.push(Trace::Delivered {
            text: utterance.text.clone(),
            priority: utterance.priority,
            voice: voice.to_string(),
        });
    }

    /// Records that `utterance`, taken from the queue, was not said, as far as is known, for
    /// `reason`.
    pub fn unspoken(&mut self, utterance: &Utterance, reason: DropReason) {
        self.traces.push(Trace::Dropped {
            text: utterance.text.clone(),
            key: utterance.key,
            about: utterance.about.clone(),
            reason,
        });
    }

    fn dropped(&mut self, event: &Event, time: LocalTime, reason: DropReason) {
        if event.advising.is_some() {
            self.record(event, time);
        }
        self.traces.push(Trace::Dropped {
            text: event.text.clone(),
            key: event.key,
            about: event.about.clone(),
            reason,
        });
    }

    /// Withdraws every waiting event for which `withdrawn` holds.
    fn withdraw(&mut self, withdrawn: impl Fn(&Pending) -> bool) {
        let (gone, kept) = std::mem::take(&mut self.pending)
            .into_iter()
            .partition::<Vec<_>, _>(|p| withdrawn(p));
        self.pending = kept;
        for p in gone {
            self.dropped(&p.event, p.time, DropReason::Withdrawn);
        }
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// Whether an urgent event waits to be spoken: it goes before anything else.
    pub fn has_pending_urgent(&self) -> bool {
        self.pending
            .iter()
            .any(|p| p.event.priority == Priority::Urgent)
    }

    pub fn verbosity(&self) -> Verbosity {
        self.verbosity
    }

    /// Changing the verbosity forgets what was waiting to be spoken, then says `answer`, at any
    /// verbosity. The journal keeps everything.
    pub fn set_verbosity(&mut self, verbosity: Verbosity, answer: &str, now: u64, time: LocalTime) {
        self.verbosity = verbosity;
        self.withdraw(|_| true);
        self.answer(answer, now, time);
    }

    /// Says `text`, the answer to a command of the user's, whatever the verbosity. The journal keeps it.
    pub fn answer(&mut self, text: &str, now: u64, time: LocalTime) {
        self.answer_as(
            Announcement::LevelChanged,
            text,
            Priority::Urgent,
            now,
            time,
        );
    }

    /// Says `text`, what `announcement` tells, as an answer or as an event
    /// ([`Announcement::answers_each_press`]).
    pub fn announce(
        &mut self,
        announcement: Announcement,
        text: &str,
        priority: Priority,
        now: u64,
        time: LocalTime,
    ) {
        if announcement.answers_each_press() {
            self.answer_in_place(announcement, text, priority, now, time);
        } else {
            self.publish(Event::spoken(announcement, text, priority), now, time);
        }
    }

    /// Says `text`, the help F1 asked for, as an answer: at any level, urgent so that it is heard
    /// over a dialog, and in place of a help still waiting.
    pub fn help(&mut self, text: &str, now: u64, time: LocalTime) {
        self.answer_in_place(Announcement::Help, text, Priority::Urgent, now, time);
    }

    /// Says `text`, the answer to a command of the user's, as [`AnnouncementPolicy::answer`]
    /// does, in place of an answer of the same kind still waiting: a held key's last result is
    /// said once. `priority` says whether it cuts the screen reader: one that comes with a move of
    /// the focus does not, as the reader is then saying the control reached.
    fn answer_in_place(
        &mut self,
        announcement: Announcement,
        text: &str,
        priority: Priority,
        now: u64,
        time: LocalTime,
    ) {
        let key = announcement.key();
        self.withdraw(|p| p.event.key == key);
        self.answer_as(announcement, text, priority, now, time);
    }

    /// Says `said`, the answer to a press the user may repeat at once, as
    /// [`AnnouncementPolicy::announce`] does, where the journal, read out of its context, records
    /// `journaled`.
    pub fn announce_journaled(
        &mut self,
        announcement: Announcement,
        said: &str,
        journaled: &str,
        priority: Priority,
        now: u64,
        time: LocalTime,
    ) {
        debug_assert!(announcement.answers_each_press());
        let key = announcement.key();
        self.withdraw(|p| p.event.key == key);
        self.record(&Event::spoken(announcement, journaled, priority), time);
        self.queue_answer(Event::spoken(announcement, said, priority), now, time);
    }

    fn answer_as(
        &mut self,
        announcement: Announcement,
        text: &str,
        priority: Priority,
        now: u64,
        time: LocalTime,
    ) {
        let event = Event::spoken(announcement, text, priority);
        self.record(&event, time);
        self.queue_answer(event, now, time);
    }

    /// Says `event`, the answer to a command of the user's that has two wordings
    /// ([`Event::advising`]), in place of an answer of the same kind still waiting.
    pub fn answer_event(&mut self, event: Event, now: u64, time: LocalTime) {
        self.withdraw(|p| p.event.key == event.key);
        if event.advising.is_none() {
            self.record(&event, time);
        }
        self.queue_answer(event, now, time);
    }

    fn queue_answer(&mut self, event: Event, now: u64, time: LocalTime) {
        self.queued(&event);
        self.pending.push(Pending {
            event,
            time,
            first: now,
            order: self.sequence,
            answer: true,
        });
    }

    /// Withdraws what is still waiting under `key`, for a presentation that closed. The journal
    /// keeps it.
    pub fn cancel_pending(&mut self, key: EventKey) {
        self.withdraw(|p| p.event.key == key);
    }

    fn record(&mut self, event: &Event, time: LocalTime) {
        assert!(!event.text.trim().is_empty(), "an event needs a text");
        self.sequence += 1;
        self.journal.push_back(JournalEntry {
            sequence: self.sequence,
            time,
            event: event.clone(),
        });
        if self.journal.len() > JOURNAL_CAPACITY {
            self.journal.pop_front();
            self.discarded_journal_entries += 1;
        }
    }

    pub fn publish(&mut self, event: Event, now: u64, time: LocalTime) {
        let unspoken = event.journal_only || event.minimum > self.verbosity;
        if unspoken || event.advising.is_none() {
            self.record(&event, time);
        }
        if unspoken {
            return;
        }
        self.prune(now);
        if let Some(existing) = self.pending.iter_mut().find(|p| {
            !p.answer
                && p.event.priority == event.priority
                && p.event.key == event.key
                && p.event.about == event.about
        }) {
            let replaced = std::mem::replace(&mut existing.event, event);
            let event = existing.event.clone();
            let since = std::mem::replace(&mut existing.time, time);
            self.dropped(&replaced, since, DropReason::Replaced);
            self.queued(&event);
            return;
        }
        if self.pending.len() >= QUEUE_CAPACITY {
            // At saturation, a rare urgent event displaces the oldest of the others.
            let oldest = self
                .pending
                .iter()
                .enumerate()
                .filter(|(_, p)| !p.event.priority.interrupts())
                .min_by_key(|(_, p)| (p.first, p.order))
                .map(|(index, _)| index);
            match oldest {
                Some(index) if event.priority.interrupts() => {
                    let displaced = self.pending.remove(index);
                    self.dropped_speech += 1;
                    self.dropped(&displaced.event, displaced.time, DropReason::Replaced);
                }
                _ => {
                    self.dropped_speech += 1;
                    self.dropped(&event, time, DropReason::Full);
                    return;
                }
            }
        }
        self.queued(&event);
        self.pending.push(Pending {
            event,
            time,
            first: now,
            order: self.sequence,
            answer: false,
        });
    }

    /// The next utterance due at `now`, if any.
    pub fn take(&mut self, now: u64) -> Option<Utterance> {
        self.take_at_least(Priority::Ordinary, now)
    }

    /// The next urgent utterance due at `now`, for when the user is away from the window: an
    /// emergency mute pressed from another application is heard there. Ordinary events wait.
    pub fn take_urgent(&mut self, now: u64) -> Option<Utterance> {
        self.take_at_least(Priority::Urgent, now)
    }

    /// The next utterance due at `now` of priority `lowest` or above, urgent first: what a pulse
    /// takes once `due` has decided.
    pub fn take_at_least(&mut self, lowest: Priority, now: u64) -> Option<Utterance> {
        self.take_advising(lowest, now, None)
    }

    /// [`AnnouncementPolicy::take_at_least`]. `advice`: what the advice that can be followed now is about
    /// ([`Event::about`]), which chooses between the wordings of an event that has two.
    pub fn take_advising(
        &mut self,
        lowest: Priority,
        now: u64,
        advice: Option<&str>,
    ) -> Option<Utterance> {
        self.prune(now);
        let index = self
            .pending
            .iter()
            .enumerate()
            .filter(|(_, p)| p.event.priority >= lowest)
            .filter(|(_, p)| {
                let next = if p.event.priority.interrupts() {
                    self.next_urgent
                } else {
                    self.next_ordinary
                };
                now - p.first >= GROUPING_MS
                    && now >= next
                    && (p.answer || p.event.key.paces_itself() || !self.spoken_recently(p, now))
            })
            .min_by_key(|(_, p)| (!p.event.priority.interrupts(), p.first, p.order))
            .map(|(index, _)| index)?;
        let mut ready = self.pending.remove(index);
        if ready.event.advising.is_some() {
            if advice == Some(ready.event.about.as_str())
                && let Some(advising) = ready.event.advising.take()
            {
                ready.event.text = advising;
            }
            self.record(&ready.event, ready.time);
        }
        let key = (
            ready.event.priority,
            ready.event.key,
            ready.event.about.clone(),
        );
        self.spoken.retain(|(k, _)| *k != key);
        self.spoken.push((key, now));
        if ready.event.priority.interrupts() {
            self.next_urgent = now + RATE_MS;
        } else {
            self.next_ordinary = now + RATE_MS;
        }
        Some(Utterance {
            text: ready.event.text,
            priority: ready.event.priority,
            key: ready.event.key,
            about: ready.event.about,
        })
    }

    fn spoken_recently(&self, pending: &Pending, now: u64) -> bool {
        self.spoken.iter().any(|((priority, key, about), at)| {
            *priority == pending.event.priority
                && *key == pending.event.key
                && *about == pending.event.about
                && now - at < REPEAT_MS
        })
    }

    fn prune(&mut self, now: u64) {
        let (expired, kept) = std::mem::take(&mut self.pending)
            .into_iter()
            .partition::<Vec<_>, _>(|p| now - p.first > EXPIRY_MS);
        self.pending = kept;
        for p in expired {
            self.dropped_speech += 1;
            self.dropped(&p.event, p.time, DropReason::Expired);
        }
        self.spoken.retain(|(_, at)| now - at < REPEAT_MS);
    }
}

/// How a check box of the chain or of a TONE3000 list was toggled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckToggle {
    /// Space, which the application handles itself, or VoiceOver's press on the chain as a whole.
    Space,
    /// A click on the box, or the screen reader's own press.
    Press,
}

/// What the application says of a check box toggled to `active`, if anything. On a Mac the box
/// is in AppKit's outline, whose Space the application handles: VoiceOver says nothing of a box
/// changed by a key it did not handle itself, but reads the box after its own press. On Windows
/// the screen reader follows the native tree's and list's state.
pub fn check_state_said(platform: Platform, by: CheckToggle, active: bool) -> Option<String> {
    if platform != Platform::Mac || by != CheckToggle::Space {
        return None;
    }
    Some(if active {
        t("Checked.")
    } else {
        t("Unchecked.")
    })
}

/// How the tab in front changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabChange {
    /// By a command that goes to another tab, or closes the one in front.
    Command,
    /// By itself, for a plugin instance: its tab just opened, or asked for from the plugin.
    Instance,
}

/// Whether the application says the name of the tab now in front. VoiceOver says by itself the tab a
/// command reaches or leaves in front, but at times says nothing of one that opens by itself. On
/// Windows the application says it in every case.
pub fn tab_name_said(platform: Platform, by: TabChange) -> bool {
    platform != Platform::Mac || by == TabChange::Instance
}

/// What is in front, for what may be said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    /// One of the application's windows that leave the main one usable.
    Window,
    /// A menu or a dialog of the application, which an announcement would talk over.
    MenuOrDialog,
    /// Another application is in front, whatever is open in this one.
    OtherApplication,
}

/// The lowest priority a pulse may take now, or `None` to hold everything back: the voice waits
/// for its gate. `waits_its_turn`: from another application, the voice says a sentence after what
/// the screen reader is saying; one that cannot gets nothing there that must not interrupt. The fake
/// voice waits for its gate as a real one does.
pub fn due(front: Front, waits_its_turn: bool, gate_open: bool) -> Option<Priority> {
    gate_open.then_some(match front {
        Front::Window => Priority::Ordinary,
        Front::OtherApplication if waits_its_turn => Priority::Everywhere,
        Front::OtherApplication | Front::MenuOrDialog => Priority::Urgent,
    })
}

/// The modifier whose holding keeps speech quiet: the one that silences the screen reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuietKey {
    /// Ctrl on Windows, which silences JAWS and NVDA.
    Ctrl,
    /// The Mac's Control key, which silences VoiceOver; Command does not.
    MacControl,
}

/// Keeps speech from talking over the screen reader: quiet for a moment after the focus moves,
/// and while the [`QuietKey`] is held, until shortly after it is released.
#[derive(Debug, Default)]
pub struct SpeechGate {
    control_was_down: bool,
    quiet_until: u64,
}

pub const FOCUS_QUIET_MS: u64 = 150;
pub const CONTROL_RELEASE_QUIET_MS: u64 = 50;

impl SpeechGate {
    pub fn quiet_key(platform: Platform) -> QuietKey {
        match platform {
            Platform::Windows => QuietKey::Ctrl,
            Platform::Mac => QuietKey::MacControl,
        }
    }

    pub fn focus_changed(&mut self, now: u64) {
        self.quiet_until = self.quiet_until.max(now + FOCUS_QUIET_MS);
    }

    pub fn can_dispatch(&mut self, now: u64, control_down: bool) -> bool {
        if control_down {
            self.control_was_down = true;
            return false;
        }
        // The delay counts from the first release seen, never from the last pressed sample.
        if self.control_was_down {
            self.quiet_until = self.quiet_until.max(now + CONTROL_RELEASE_QUIET_MS);
            self.control_was_down = false;
        }
        now >= self.quiet_until
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: LocalTime = LocalTime {
        year: 2026,
        month: 10,
        day: 28,
        hour: 9,
        minute: 5,
        second: 3,
    };

    #[test]
    fn on_a_mac_space_on_a_check_box_says_its_new_state_and_a_press_says_nothing() {
        let said = |platform, by, active| {
            crate::text::with_locale("en", || check_state_said(platform, by, active))
        };
        assert_eq!(
            said(Platform::Mac, CheckToggle::Space, false).as_deref(),
            Some("Unchecked.")
        );
        assert_eq!(
            said(Platform::Mac, CheckToggle::Space, true).as_deref(),
            Some("Checked.")
        );
        assert_eq!(said(Platform::Mac, CheckToggle::Press, true), None);
        for by in [CheckToggle::Space, CheckToggle::Press] {
            assert_eq!(said(Platform::Windows, by, true), None);
        }
    }

    #[test]
    fn on_a_mac_the_tab_s_name_is_said_only_when_it_comes_by_itself() {
        assert!(!tab_name_said(Platform::Mac, TabChange::Command));
        assert!(tab_name_said(Platform::Mac, TabChange::Instance));
        for by in [TabChange::Command, TabChange::Instance] {
            assert!(tab_name_said(Platform::Windows, by));
        }
    }

    #[test]
    fn speech_waits_for_the_window_and_its_gate_but_urgent_events_are_heard_away_from_it() {
        assert_eq!(due(Front::Window, true, true), Some(Priority::Ordinary));
        assert_eq!(
            due(Front::OtherApplication, true, true),
            Some(Priority::Everywhere)
        );
        assert_eq!(due(Front::MenuOrDialog, true, true), Some(Priority::Urgent));
        for front in [Front::Window, Front::OtherApplication, Front::MenuOrDialog] {
            assert_eq!(due(front, true, false), None);
        }
    }

    #[test]
    fn a_voice_that_cannot_wait_its_turn_there_says_only_urgent_events_from_another_application() {
        assert_eq!(
            due(Front::OtherApplication, false, true),
            Some(Priority::Urgent)
        );
        assert_eq!(due(Front::Window, false, true), Some(Priority::Ordinary));
    }

    #[test]
    fn the_cut_and_the_sound_back_alone_are_of_the_emergency_mute() {
        let mut policy = AnnouncementPolicy::default();
        let mut taken = |announcement, now| {
            policy.publish(
                Event::spoken(announcement, "Said", Priority::Urgent),
                now,
                T0,
            );
            let said = policy.take(now + 500).unwrap();
            said.is_of_the_emergency_mute()
        };
        assert!(taken(Announcement::EmergencyMute, 0));
        assert!(taken(Announcement::SoundRestored, 1000));
        assert!(!taken(Announcement::AudioFault, 2000));
        assert!(!taken(Announcement::TunerNote, 3000));
    }

    #[test]
    fn taking_from_what_due_decided_hands_urgent_first_then_ordinary_or_leaves_them_waiting() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("result", "Undone."), 0, T0);
        policy.publish(
            Event::spoken(Announcement::EmergencyMute, "Muted.", Priority::Urgent),
            0,
            T0,
        );
        assert_eq!(
            policy.take_at_least(Priority::Urgent, 200).unwrap().text,
            "Muted."
        );
        assert_eq!(policy.take_at_least(Priority::Urgent, 200), None);
        assert_eq!(
            policy.take_at_least(Priority::Ordinary, 200).unwrap().text,
            "Undone."
        );
        assert_eq!(policy.pending_count(), 0);
    }

    /// An event of `key`, said from the minimal level.
    fn event(key: &'static str, text: &str, priority: Priority) -> Event {
        Event {
            key: EventKey(key),
            about: String::new(),
            text: text.into(),
            priority,
            minimum: Verbosity::Minimal,
            journal_only: false,
            advising: None,
        }
    }

    fn ordinary(key: &'static str, text: &str) -> Event {
        event(key, text, Priority::Ordinary)
    }

    fn urgent(key: &'static str, text: &str) -> Event {
        event(key, text, Priority::Urgent)
    }

    #[test]
    fn an_event_waits_for_its_repeats_then_speaks_once_with_the_latest_text() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("saved", "Saved"), 1000, T0);
        assert_eq!(policy.take(1100), None, "still grouping");
        policy.publish(ordinary("saved", "Saved again"), 1120, T0);
        let speech = policy.take(1150).unwrap();
        assert_eq!(
            speech,
            Utterance {
                text: "Saved again".into(),
                priority: Priority::Ordinary,
                key: EventKey("saved"),
                about: String::new(),
            }
        );
        assert_eq!(policy.journal().count(), 2, "the journal keeps both");
    }

    #[test]
    fn away_from_the_window_only_urgent_events_are_taken_and_ordinary_ones_wait() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("a", "A"), 0, T0);
        policy.publish(urgent("mute", "Muted"), 10, T0);
        assert_eq!(policy.take_urgent(100), None, "still grouping");
        assert_eq!(policy.take_urgent(200).unwrap().text, "Muted");
        assert_eq!(policy.take_urgent(5000), None);
        // Back in the window, the ordinary one is still there.
        assert_eq!(policy.take(5000).unwrap().text, "A");
    }

    #[test]
    fn what_is_said_everywhere_is_taken_from_another_application_after_the_urgent_ones() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("a", "A"), 0, T0);
        policy.publish(event("clips", "Clips", Priority::Everywhere), 10, T0);
        policy.publish(urgent("mute", "Muted"), 20, T0);
        let mut away = |now| policy.take_at_least(Priority::Everywhere, now);
        assert_eq!(away(200).unwrap().text, "Muted");
        assert_eq!(away(200).unwrap().text, "Clips");
        assert_eq!(away(5000), None, "the ordinary one waits for the window");
        assert!(Priority::Urgent.interrupts());
        assert!(!Priority::Everywhere.interrupts());
    }

    #[test]
    fn in_the_window_what_is_said_everywhere_takes_its_turn_among_the_ordinary_ones() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("a", "A"), 0, T0);
        policy.publish(event("clips", "Clips", Priority::Everywhere), 10, T0);
        policy.publish(ordinary("b", "B"), 20, T0);
        let said = [200, 700, 1200].map(|now| policy.take(now).unwrap().text);
        assert_eq!(said, ["A", "Clips", "B"]);
    }

    #[test]
    fn what_the_screen_reader_says_goes_to_the_journal_only() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(Event::journal_only(EventKey("start"), "Started"), 0, T0);
        assert_eq!(policy.take(10_000), None);
        assert_eq!(policy.journal().next().unwrap().event.text, "Started");
    }

    #[test]
    fn each_priority_speaks_at_most_twice_a_second_and_urgent_wins_a_shared_tick() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("a", "A"), 0, T0);
        policy.publish(ordinary("b", "B"), 0, T0);
        policy.publish(urgent("u", "U"), 10, T0);
        assert_eq!(policy.take(200).unwrap().text, "U");
        assert_eq!(
            policy.take(200).unwrap().text,
            "A",
            "ordinary has its own rate"
        );
        assert_eq!(policy.take(699), None);
        assert_eq!(policy.take(700).unwrap().text, "B");
    }

    #[test]
    fn the_same_key_is_not_spoken_twice_within_two_seconds() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("k", "One"), 0, T0);
        assert_eq!(policy.take(150).unwrap().text, "One");
        policy.publish(ordinary("k", "Two"), 200, T0);
        assert_eq!(policy.take(2149), None);
        assert_eq!(policy.take(2150).unwrap().text, "Two");
    }

    #[test]
    fn an_event_not_spoken_within_ten_seconds_is_dropped() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("k", "Late"), 0, T0);
        assert_eq!(policy.take(10_001), None);
        assert_eq!(policy.dropped_speech(), 1);
    }

    #[test]
    fn events_of_one_key_about_different_things_are_each_said() {
        let mut policy = AnnouncementPolicy::default();
        for text in ["Guitar clips", "Bass clips", "Guitar clips"] {
            policy.publish(ordinary("clip", text).about(text), 0, T0);
        }
        let mut said = Vec::new();
        for now in [150, 150 + RATE_MS] {
            said.push(policy.take(now).unwrap());
        }
        let said: Vec<_> = said.iter().map(|u| &*u.text).collect();
        assert_eq!(said, ["Guitar clips", "Bass clips"]);
    }

    #[test]
    fn verbosity_filters_by_the_events_level_not_its_urgency_and_clears_what_waits() {
        let mut policy = AnnouncementPolicy::default();
        let normal = |event: Event| Event {
            minimum: Verbosity::Normal,
            ..event
        };
        policy.publish(normal(ordinary("detail", "Detail")), 0, T0);
        policy.publish(normal(urgent("u", "Urgent")), 0, T0);
        assert_eq!(policy.pending_count(), 0, "neither is said at minimal");
        policy.publish(ordinary("k", "Minimal"), 0, T0);
        assert_eq!(policy.pending_count(), 1);
        policy.set_verbosity(Verbosity::Normal, "Normal.", 0, T0);
        policy.take(150);
        assert_eq!(policy.pending_count(), 0, "the change withdrew what waited");
        policy.publish(normal(ordinary("detail", "Detail")), 200, T0);
        assert_eq!(policy.pending_count(), 1, "said at normal");
        assert_eq!(policy.journal().count(), 5);
    }

    #[test]
    fn at_saturation_an_urgent_event_displaces_the_oldest_ordinary_one() {
        let mut policy = AnnouncementPolicy::default();
        for i in 0..QUEUE_CAPACITY {
            policy.publish(ordinary(format!("k{i}").leak(), "x"), i as u64, T0);
        }
        policy.publish(ordinary("overflow", "x"), 100, T0);
        assert_eq!(policy.dropped_speech(), 1, "an ordinary event is refused");
        policy.publish(urgent("u", "U"), 100, T0);
        assert_eq!(policy.dropped_speech(), 2);
        assert_eq!(policy.pending_count(), QUEUE_CAPACITY);
        assert_eq!(policy.take(250).unwrap().text, "U");
        policy.cancel_pending(EventKey("k0"));
        assert_eq!(
            policy.pending_count(),
            QUEUE_CAPACITY - 1,
            "k0 was the one displaced: nothing left to cancel"
        );
    }

    #[test]
    fn changing_the_level_empties_the_queue_not_the_journal_and_is_always_answered() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("a", "A"), 0, T0);
        policy.publish(ordinary("b", "B"), 0, T0);
        policy.set_verbosity(Verbosity::Minimal, "Minimal.", 10, T0);
        assert_eq!(policy.verbosity(), Verbosity::Minimal);
        assert_eq!(policy.pending_count(), 1, "only the answer waits");
        assert_eq!(policy.take(160).unwrap().text, "Minimal.");
        policy.set_verbosity(Verbosity::Minimal, "Minimal.", 200, T0);
        assert_eq!(
            policy.take(700).unwrap().text,
            "Minimal.",
            "the same answer twice in a row is said twice"
        );
        assert_eq!(policy.journal().count(), 4);
    }

    /// F1 pressed in a dialog, at the lowest level, twice slowly: said each time, a newer help in
    /// place of one still waiting.
    #[test]
    fn a_help_is_said_at_every_level_away_from_the_window_and_each_time_it_is_asked() {
        let mut policy = AnnouncementPolicy::new(Verbosity::Minimal);
        let urgent = |policy: &mut AnnouncementPolicy, now| {
            policy.take_at_least(Priority::Urgent, now).map(|u| u.text)
        };
        policy.help("Gain.", 0, T0);
        assert_eq!(urgent(&mut policy, 150).as_deref(), Some("Gain."));
        policy.help("Gain.", 700, T0);
        assert_eq!(
            urgent(&mut policy, 850).as_deref(),
            Some("Gain."),
            "within the repeat interval"
        );
        policy.help("Gain.", 1400, T0);
        policy.help("Mix.", 1450, T0);
        assert_eq!(policy.pending_count(), 1);
        assert_eq!(urgent(&mut policy, 1600).as_deref(), Some("Mix."));
    }

    #[test]
    fn an_answer_journaled_apart_is_said_as_given_and_recorded_with_its_context() {
        let mut policy = AnnouncementPolicy::new(Verbosity::Minimal);
        for (now, said, journaled) in [
            (0, "-1 dB", "General volume: -1 dB."),
            (50, "-2 dB", "General volume: -2 dB."),
        ] {
            policy.announce_journaled(
                Announcement::VolumeMoved,
                said,
                journaled,
                Priority::Urgent,
                now,
                T0,
            );
        }
        let spoken = policy
            .take_at_least(Priority::Ordinary, 200)
            .map(|u| u.text);
        assert_eq!(spoken.as_deref(), Some("-2 dB"));
        let journal: Vec<_> = policy.journal().map(|e| e.event.text.clone()).collect();
        assert_eq!(
            journal,
            ["General volume: -1 dB.", "General volume: -2 dB."]
        );
    }

    /// A pan command pressed again and again: its last result in place of one still waiting, and
    /// each one said, however close they come.
    #[test]
    fn an_answer_in_place_replaces_the_one_of_its_kind_still_waiting() {
        let mut policy = AnnouncementPolicy::new(Verbosity::Minimal);
        let said = |policy: &mut AnnouncementPolicy, now| {
            policy
                .take_at_least(Priority::Ordinary, now)
                .map(|u| u.text)
        };
        policy.answer_in_place(
            Announcement::LanePanned,
            "A: 10% left.",
            Priority::Urgent,
            0,
            T0,
        );
        policy.answer_in_place(
            Announcement::LanePanned,
            "A: 20% left.",
            Priority::Urgent,
            50,
            T0,
        );
        assert_eq!(policy.pending_count(), 1);
        assert_eq!(said(&mut policy, 200).as_deref(), Some("A: 20% left."));
        policy.answer_in_place(
            Announcement::LanePanned,
            "A: 30% left.",
            Priority::Urgent,
            800,
            T0,
        );
        assert_eq!(
            said(&mut policy, 950).as_deref(),
            Some("A: 30% left."),
            "within the repeat interval"
        );
        assert_eq!(policy.journal().count(), 3);
    }

    /// A key refused twice in a row, as at the top of the chain or past the last tab: the second
    /// press has its answer within the repeat interval, and nothing is left to say after it.
    #[test]
    fn each_press_refused_has_its_answer_and_is_said_once() {
        for refused in [
            Announcement::EditRefused,
            Announcement::TabRefused,
            Announcement::NoLane,
            Announcement::NoDriver,
        ] {
            let mut policy = AnnouncementPolicy::new(Verbosity::Minimal);
            let mut said = Vec::new();
            for now in (0..4000).step_by(50) {
                if now == 0 || now == 700 {
                    policy.announce(refused, "No.", Priority::Ordinary, now, T0);
                }
                if policy.take_at_least(Priority::Ordinary, now).is_some() {
                    said.push(now);
                }
            }
            assert_eq!(said, [150, 850], "{refused:?}");
        }
        assert!(!Announcement::Undone.answers_each_press());
    }

    /// Ctrl held, Tab pressed three times: the last tab's name is said alone, as soon as Ctrl is
    /// released, and the next one within the repeat interval. It never cuts the screen reader.
    #[test]
    fn the_last_tab_gone_through_is_said_once_without_the_repeat_interval_nor_a_cut() {
        let mut policy = AnnouncementPolicy::new(Verbosity::Minimal);
        let mut gate = SpeechGate::default();
        let mut pulse = |policy: &mut AnnouncementPolicy, now, control_down| {
            let lowest = due(Front::Window, true, gate.can_dispatch(now, control_down))?;
            policy.take_at_least(lowest, now)
        };
        let shown = |policy: &mut AnnouncementPolicy, name, now| {
            policy.answer_in_place(Announcement::TabShown, name, Priority::Ordinary, now, T0);
        };
        shown(&mut policy, "Local", 0);
        assert_eq!(pulse(&mut policy, 150, false).unwrap().text, "Local");
        for (name, now) in [("Lead", 400), ("Bass", 700), ("Local", 1000)] {
            shown(&mut policy, name, now);
            assert_eq!(pulse(&mut policy, now + 200, true), None);
        }
        assert_eq!(pulse(&mut policy, 1220, false), None, "just released");
        let said = pulse(&mut policy, 1270, false).expect("the last tab");
        assert_eq!(said.text, "Local");
        assert!(!said.priority.interrupts());
        assert_eq!(policy.pending_count(), 0);
        assert_eq!(policy.journal().count(), 4);
    }

    #[test]
    fn the_journal_keeps_the_last_five_hundred_entries() {
        let mut policy = AnnouncementPolicy::default();
        for i in 0..JOURNAL_CAPACITY + 3 {
            policy.publish(Event::journal_only(EventKey("k"), &format!("{i}")), 0, T0);
        }
        assert_eq!(policy.journal().count(), JOURNAL_CAPACITY);
        assert_eq!(policy.journal().next().unwrap().sequence, 4);
        assert_eq!(policy.discarded_journal_entries(), 3);
    }

    fn queued(text: &str, priority: Priority) -> Trace {
        Trace::Queued {
            text: text.into(),
            priority,
        }
    }

    /// The trace of an event of `key`, about nothing in particular.
    fn dropped(key: &'static str, text: &str, reason: DropReason) -> Trace {
        Trace::Dropped {
            text: text.into(),
            key: EventKey(key),
            about: String::new(),
            reason,
        }
    }

    #[test]
    fn an_event_to_speak_leaves_a_trace_as_it_enters_the_queue_with_its_priority() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("result", "Undone."), 0, T0);
        policy.publish(
            Event::spoken(Announcement::EmergencyMute, "Muted.", Priority::Urgent),
            0,
            T0,
        );
        policy.answer("Minimal.", 0, T0);
        policy.publish(Event::journal_only(EventKey::JOURNAL, "Started."), 0, T0);
        assert_eq!(
            policy.take_traces(),
            [
                queued("Undone.", Priority::Ordinary),
                queued("Muted.", Priority::Urgent),
                queued("Minimal.", Priority::Urgent),
            ],
            "a journal-only event never enters the queue"
        );
        assert_eq!(policy.take_traces(), [], "each trace is taken once");
    }

    #[test]
    fn an_event_not_spoken_in_time_leaves_an_expired_trace() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("k", "Late."), 0, T0);
        policy.take_traces();
        assert_eq!(policy.take(10_001), None);
        assert_eq!(
            policy.take_traces(),
            [dropped("k", "Late.", DropReason::Expired)]
        );
    }

    #[test]
    fn a_waiting_event_replaced_by_a_newer_one_of_its_key_leaves_a_replaced_trace() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("k", "One."), 0, T0);
        policy.publish(ordinary("k", "Two."), 10, T0);
        assert_eq!(
            policy.take_traces(),
            [
                queued("One.", Priority::Ordinary),
                dropped("k", "One.", DropReason::Replaced),
                queued("Two.", Priority::Ordinary),
            ]
        );
    }

    #[test]
    fn an_ordinary_event_pushed_out_of_a_full_queue_leaves_a_replaced_trace() {
        let mut policy = AnnouncementPolicy::default();
        for i in 0..QUEUE_CAPACITY {
            policy.publish(ordinary(format!("k{i}").leak(), &format!("{i}")), 0, T0);
        }
        policy.take_traces();
        policy.publish(ordinary("overflow", "Overflow."), 1, T0);
        policy.publish(urgent("u", "U."), 1, T0);
        assert_eq!(
            policy.take_traces(),
            [
                dropped("overflow", "Overflow.", DropReason::Full),
                dropped("k0", "0", DropReason::Replaced),
                queued("U.", Priority::Urgent),
            ]
        );
    }

    #[test]
    fn what_a_setting_change_or_a_closed_presentation_withdraws_leaves_a_withdrawn_trace() {
        let mut policy = AnnouncementPolicy::default();
        policy.publish(ordinary("k", "Waiting."), 0, T0);
        policy.publish(ordinary("other", "Closed."), 0, T0);
        policy.cancel_pending(EventKey("other"));
        policy.set_verbosity(Verbosity::Minimal, "Minimal.", 0, T0);
        assert_eq!(
            policy.take_traces(),
            [
                queued("Waiting.", Priority::Ordinary),
                queued("Closed.", Priority::Ordinary),
                dropped("other", "Closed.", DropReason::Withdrawn),
                dropped("k", "Waiting.", DropReason::Withdrawn),
                queued("Minimal.", Priority::Urgent),
            ]
        );
    }

    #[test]
    fn each_moment_is_one_log_entry_with_a_fixed_english_field_and_the_text_as_announced() {
        assert_eq!(
            queued("Annulé.", Priority::Ordinary).log_entry(),
            (LogKind::Queued, "[ordinary] Annulé.".to_string())
        );
        assert_eq!(
            queued("Sortie coupée.", Priority::Urgent).log_entry(),
            (LogKind::Queued, "[urgent] Sortie coupée.".to_string())
        );
        for (reason, word) in [
            (DropReason::Expired, "expired"),
            (DropReason::Replaced, "replaced"),
            (DropReason::Full, "full"),
            (DropReason::Withdrawn, "withdrawn"),
            (DropReason::Unspoken, "unspoken"),
            (DropReason::Unanswered, "unanswered"),
        ] {
            assert_eq!(
                dropped("k", "Annulé.", reason).log_entry(),
                (LogKind::Dropped, format!("[{word}] Annulé."))
            );
        }
        let undone = Utterance {
            text: "Annulé.".into(),
            priority: Priority::Ordinary,
            key: EventKey::RESULT,
            about: String::new(),
        };
        let cut = Utterance {
            text: "Sortie coupée.".into(),
            priority: Priority::Urgent,
            key: EventKey::AUDIO_MUTE,
            about: String::new(),
        };
        let mut policy = AnnouncementPolicy::default();
        policy.delivered(&undone, "JAWS");
        policy.delivered(&cut, "fake voice");
        policy.unspoken(&undone, DropReason::Unspoken);
        let entries: Vec<_> = policy.take_traces().iter().map(Trace::log_entry).collect();
        assert_eq!(
            entries,
            [
                (LogKind::Announcement, "[JAWS] Annulé.".to_string()),
                (
                    LogKind::UrgentAnnouncement,
                    "[fake voice] Sortie coupée.".to_string()
                ),
                (LogKind::Dropped, "[unspoken] Annulé.".to_string()),
            ]
        );
    }

    /// The lowest level each announcement is said at, one row per announcement, and every
    /// announcement has a row. The numbers name the rows in an assertion failure.
    #[test]
    fn each_announcement_is_said_from_the_level_chosen_for_it() {
        use Announcement as A;
        use Verbosity::{Minimal as M, Normal as N};
        let table = [
            (1, A::LevelChanged, M),
            (2, A::SettingsNotSaved, M),
            (3, A::LanguageChosen, N),
            (4, A::AudioFault, M),
            (5, A::EmergencyMute, M),
            (6, A::ShortcutUnavailable, N),
            (7, A::AudioError, M),
            (8, A::EngineUnavailable, M),
            (9, A::DevicesUnavailable, M),
            (10, A::DriverAbsent, M),
            (11, A::DriverLost, M),
            (12, A::DriverBack, N),
            (13, A::DriverAwaited, N),
            (14, A::DriverSettings, N),
            (15, A::NoDriver, M),
            (16, A::AudioLoading, N),
            (17, A::AudioReady, N),
            (18, A::AudioStopped, N),
            (19, A::AudioBusy, M),
            (20, A::AudioConfigured, N),
            (21, A::Undone, N),
            (22, A::Redone, N),
            (23, A::BlockCopied, N),
            (24, A::EmptyChain, M),
            (25, A::ProjectOpened, N),
            (26, A::ProjectSaved, N),
            (27, A::InstanceChainOpened, N),
            (28, A::MeterComplete, N),
            (29, A::ModelChosen, N),
            (30, A::ImpulseResponseChosen, N),
            (32, A::ImpulseResponseRemoved, M),
            (33, A::NormalizedUnavailable, M),
            (34, A::NoBlock, M),
            (35, A::NotNam, M),
            (37, A::HeldByTheDaw, M),
            (38, A::TabShown, M),
            (39, A::TabRefused, M),
            (40, A::LinkRefused, M),
            (41, A::InstanceKeptItsChain, M),
            (42, A::InstanceChainUnreadable, M),
            (43, A::InstanceClosed, N),
            (44, A::SignedIn, M),
            (46, A::DownloadEnded, M),
            (47, A::ToneListLoaded, M),
            (48, A::Tone3000Failed, M),
            (49, A::SignedOut, N),
            (50, A::CodeCopied, M),
            (51, A::Favorite, M),
            (52, A::NewChain, N),
            (53, A::CompactSettings, M),
            (54, A::DetailedJournal, M),
            (55, A::AgreementNotSaved, M),
            (56, A::Help, M),
            (57, A::UpdateRefused, M),
            (58, A::ChangesRestored, M),
            (59, A::NoLane, M),
            (60, A::LanePanned, M),
            (61, A::NoImpulseResponse, M),
            (62, A::SoundRestored, M),
            (63, A::ManualNotOpened, M),
            (64, A::TunerNote, M),
            (65, A::NoTuner, M),
            (66, A::WrongBlock, M),
            (67, A::NoLoopModel, M),
            (68, A::LoopModelRemoved, M),
            (69, A::PresetSaved, N),
            (70, A::PresetLoaded, N),
            (71, A::PresetSetAside, M),
            (72, A::PresetRefused, M),
            (74, A::CheckState, M),
            (75, A::FolderNotOpened, M),
            (76, A::PluginsNotInstalled, M),
            (77, A::Clipping, M),
            (78, A::ClippingSwitched, M),
            (79, A::BlockGone, M),
            (80, A::HostChainUnreadable, M),
            (81, A::NotSignedIn, M),
            (82, A::EditRefused, M),
            (83, A::FolderBeingRead, M),
            (84, A::ProjectSavedIncomplete, M),
            (85, A::NeighbourOpened, M),
            (86, A::NoNeighbourProject, M),
            (87, A::RecentProjectGone, M),
            (88, A::Listening, M),
            (89, A::NoSound, M),
            (90, A::SessionRestored, M),
            (91, A::SessionNotReopened, M),
            (92, A::VolumeMoved, M),
            (93, A::ProjectFilesMissing, M),
            (94, A::OutputCorrected, M),
            (95, A::SettingsReset, M),
            (96, A::StatusCopied, M),
        ];
        for (number, announcement, level) in table {
            assert_eq!(
                (number, announcement.minimum()),
                (number, level),
                "{announcement:?}"
            );
        }
        assert_eq!(
            table.len(),
            Announcement::ALL.len(),
            "every announcement is in the table"
        );
    }

    #[test]
    fn settings_without_a_level_start_at_minimal_and_a_saved_verbose_reads_as_normal() {
        use crate::settings::Settings;
        assert_eq!(Verbosity::read(&Settings::parse("")), Verbosity::Minimal);
        assert_eq!(
            Verbosity::read(&Settings::parse("announcements=verbose\n")),
            Verbosity::Normal
        );
        for level in [Verbosity::Minimal, Verbosity::Normal] {
            let mut settings = Settings::parse("language=fr\n");
            level.write(&mut settings);
            assert_eq!(
                Verbosity::read(&Settings::parse(&settings.to_text())),
                level
            );
        }
    }

    #[test]
    fn at_minimal_only_what_is_said_at_minimal_is_queued_and_at_normal_everything_is() {
        let mut policy = AnnouncementPolicy::default();
        assert_eq!(policy.verbosity(), Verbosity::Minimal, "the default level");
        for announcement in Announcement::ALL {
            policy.publish(Event::spoken(announcement, "x", Priority::Ordinary), 0, T0);
        }
        let minimal = Announcement::ALL
            .iter()
            .filter(|a| a.minimum() == Verbosity::Minimal)
            .count();
        let queued = |policy: &mut AnnouncementPolicy| {
            policy
                .take_traces()
                .iter()
                .filter(|t| matches!(t, Trace::Queued { .. }))
                .count()
        };
        assert_eq!(queued(&mut policy), minimal);
        let mut policy = AnnouncementPolicy::new(Verbosity::Normal);
        for announcement in Announcement::ALL {
            policy.publish(Event::spoken(announcement, "x", Priority::Ordinary), 0, T0);
        }
        assert_eq!(queued(&mut policy), Announcement::ALL.len());
    }

    #[test]
    fn the_gate_follows_the_key_that_silences_the_screen_reader_on_each_system() {
        assert_eq!(SpeechGate::quiet_key(Platform::Windows), QuietKey::Ctrl);
        assert_eq!(SpeechGate::quiet_key(Platform::Mac), QuietKey::MacControl);
    }

    #[test]
    fn the_gate_stays_quiet_after_a_focus_change_and_after_ctrl_is_released() {
        let mut gate = SpeechGate::default();
        gate.focus_changed(1000);
        assert!(!gate.can_dispatch(1149, false));
        assert!(gate.can_dispatch(1150, false));
        assert!(!gate.can_dispatch(2000, true));
        assert!(!gate.can_dispatch(5000, true));
        assert!(
            !gate.can_dispatch(5010, false),
            "release starts its own quiet time"
        );
        assert!(!gate.can_dispatch(5059, false));
        assert!(gate.can_dispatch(5060, false));
    }
}
