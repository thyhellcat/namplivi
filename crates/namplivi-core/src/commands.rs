//! The one registry of commands. It feeds the menu bar, the palette and the F1 help: a command
//! cannot be in one and missing from another, and two commands cannot share a chord. A registry
//! is built for one platform: a command may carry chords of its own on a Mac, and there no chord
//! may take a shortcut of macOS or one Mac users expect elsewhere.

use std::cell::RefCell;

use crate::announcements::Verbosity;
use crate::chord::{Chord, Key};
use crate::platform::Platform;
use crate::project_files::RECENT;
use crate::tabs::NUMBERED_TABS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommandId {
    /// Ctrl+N: an empty chain, its project's name forgotten, after protecting the changes; the
    /// sound goes on. In a remote tab, the instance's chain emptied as one undo step.
    NewChain,
    /// Ctrl+O: open a project, after protecting the changes; audio stops and stays stopped.
    OpenProject,
    /// Open the recent project at this place, from 1, after protecting the changes. Its label is the
    /// project's name and folder, which the registry holds ([`Registry::set_recent_projects`]).
    RecentProject(u8),
    /// Open the next or previous project of the open one's folder, in alphabetical order, after
    /// protecting the changes; refused at the ends, and for a chain that comes from no file.
    NextProject,
    PreviousProject,
    /// Ctrl+S: save the project where it was opened or last saved, or ask where.
    SaveProject,
    /// Ctrl+Shift+S: save the project in a file the user chooses.
    SaveAs,
    /// Ctrl+Shift+T: the TONE3000 window, where the user signs in, browses tones and downloads them.
    BrowseTone3000,
    /// Forget the TONE3000 session kept on this computer.
    SignOutTone3000,
    /// Open `Documents\Namplivi`, which holds the user's folders, in the Explorer or the Finder.
    OpenNampliviFolder,
    /// Open the chains folder in the Explorer or the Finder.
    OpenChainsFolder,
    /// Open the models folder in the Explorer or the Finder.
    OpenModelsFolder,
    /// Open the impulse responses folder in the Explorer or the Finder.
    OpenImpulseResponsesFolder,
    Exit,
    /// Add a named block after the selection, at the end of a selected lane, or at the end of the
    /// chain when nothing is selected.
    Add,
    /// Add a gain, a delay, a reverb, a compressor or a noise gate block, named in a dialog like
    /// `Add`.
    AddGain,
    AddDelay,
    AddReverb,
    AddModulation,
    AddCompressor,
    AddNoiseGate,
    /// Choose an impulse response file and add a convolution block named after it: no name
    /// dialog.
    AddConvolution,
    AddEqualizer,
    AddStereoWidener,
    AddPitch,
    AddHarmonizer,
    /// Add a named block in a new parallel lane: around a first-level block, or in the
    /// selection's section.
    AddParallel,
    Rename,
    /// Move the selection before its previous sibling, or after its next one.
    MoveUp,
    MoveDown,
    /// Move a block of a lane to the end of the previous lane, or of the next one.
    MoveLeft,
    MoveRight,
    /// Put a copy of the selection, with new identities, right after it.
    Duplicate,
    /// Space in the chain, or a click on a block's check box: bypass the selection, or make it
    /// active again.
    Bypass,
    Delete,
    Undo,
    Redo,
    /// The internal clipboard of the chain, never the system's.
    Copy,
    Cut,
    Paste,
    /// "Audio configuration…": the device and its channels. F4 in a drop-down list opens the
    /// list instead, as Windows does.
    AudioSettings,
    /// F5: start, resume or stop the sound, as its state asks (`audio::Transport`).
    AudioToggle,
    /// Ctrl+T, Command-T on a Mac: the tuner's modal dialog (`tuner`), the tuner running while it
    /// is open.
    Tuner,
    /// Listens to the user playing hard, then says whether the input is too loud, right or too quiet
    /// (`listening`). Changes no setting.
    CheckInputLevel,
    /// The key at the place of the apostrophe on an American layout, `ù` on a Belgian one: listens to
    /// the user playing hard, then says how far the output is under clipping or over it
    /// (`output_level`). Changes no setting.
    CheckOutputLevel,
    /// The key at the place of `[` on an American layout, `^` on a Belgian one: the general volume
    /// lowered by as much as the output clips (`output_level`).
    CorrectOutput,
    /// Ctrl+M, Control-M on a Mac: the model browser, for the selected block.
    LoadModel,
    /// Ctrl+R: choose the selected block's impulse response, checked before it is set; it
    /// replaces the one the block has.
    ImpulseResponse,
    /// Ctrl+Shift+I: take the selected NAM block's impulse response off. A convolution block
    /// never loses its own.
    RemoveImpulseResponse,
    /// Take the selected delay's loop model off: its repeats no longer pass through a model.
    RemoveLoopModel,
    /// "Save block as preset…": the selected block's settings and files kept in a preset file,
    /// named in a dialog (`presets`).
    SaveBlockPreset,
    /// "Load a preset…": a preset of the selected block's type replaces its settings and files.
    LoadBlockPreset,
    /// "Add from a preset…": a block with a preset's sound added where `Add` adds one.
    AddFromPreset,
    /// The selected block's settings put back: its preset's, else those it starts with
    /// (`parameters::reset`), in one undo step.
    ResetSettings,
    /// Open the presets folder in the Explorer or the Finder.
    OpenPresetsFolder,
    /// Ctrl+L: the numeric meter of the selected NAM block, in a window that blocks nothing.
    OpenNamMeter,
    /// Ctrl+E: the selected element's settings shown in one control, the compact row, instead of
    /// the parameters pane, or the pane again; for every tab and every element, kept in the
    /// settings.
    CompactSettings,
    /// Move the pan of the selected lane, or of the lane holding the selected block, one coarse
    /// step to the left or to the right, or put it back in the centre.
    PanLeft,
    PanRight,
    CentrePan,
    /// Ctrl+Shift+L: listens to the user playing, then gives each lane of the section that holds the
    /// selection the volume that brings it to their mean level (`lane_levels`), in one undo step.
    MatchLanes,
    /// Listens to the user playing a note, which becomes the tonic of the selected harmonizer, in
    /// one undo step (`harmonizer_tonic`).
    TonicByEar,
    /// Ctrl+Shift+Space, in the window and from any application: cuts the local tab and every
    /// linked instance of the plugin at once, or brings their sound back outside its delays
    /// (`emergency::EmergencyMute`).
    EmergencyMute,
    /// Ctrl+I: the audio counters and the selected block's model, read once.
    AudioStatus,
    /// Switch the interface to the language at this index of `text::languages()`.
    Language(u8),
    /// Ctrl+Shift+P: search the commands, the blocks, the help and the selected block's
    /// settings (`palette`).
    Palette,
    /// Open the Journal, the list of the last events, in its own window, or bring it forward.
    Journal,
    /// Add the technical entries to the Journal and the diagnostic log, or take them out.
    DetailedJournal,
    /// Whether the clipping of the sound is announced.
    AnnounceClipping,
    /// Open the data folder in the Explorer, the diagnostic log selected.
    OpenLogFolder,
    /// Ask the public repository for a later version of Namplivi, and offer it: ship-shape's own
    /// flow, which answers whatever it finds.
    CheckForUpdate,
    /// The version, the licence, where the source code is and what is built in, in a read-only text.
    About,
    /// The manual of the interface's language, written to the data folder and opened in the
    /// browser (`manual`).
    Manual,
    /// The welcome message, shown by itself at a first launch (`welcome`).
    Welcome,
    /// The keys at the places of `\` and `]` on an American layout, `µ` and `$` on a Belgian one:
    /// the volume of the whole chain, one large step down or up.
    LowerVolume,
    RaiseVolume,
    /// Ctrl+Tab and Ctrl+Shift+Tab: the next or previous tab, round (`tabs`).
    NextTab,
    PreviousTab,
    /// Ctrl+1 to Ctrl+9: the tab at this place, from 1.
    GoToTab(u8),
    /// Ctrl+F4, Command-W on a Mac: close the current tab; the local tab says it does not close.
    CloseTab,
    /// Speak the announcements said from this level or a lower one.
    Verbosity(Verbosity),
    Help,
}

/// The first chord of `id` on `platform`, for a text that names it.
pub fn standard_chord(id: CommandId, platform: Platform) -> Option<Chord> {
    Registry::standard(1, platform).get(id).chord
}

/// A menu of the menu bar, in menu bar order: one per thing the user acts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Menu {
    File,
    Edit,
    /// What adds to the chain.
    Chain,
    /// What acts on the selected block.
    Block,
    Audio,
    Tone3000,
    Options,
    Help,
}

impl Menu {
    /// The menus a chain item's context menu holds, each as a submenu, in this order: what acts
    /// on the item first.
    pub const CONTEXT: [Menu; 3] = [Menu::Block, Menu::Edit, Menu::Chain];

    pub const ALL: [Menu; 8] = [
        Menu::File,
        Menu::Edit,
        Menu::Chain,
        Menu::Block,
        Menu::Audio,
        Menu::Tone3000,
        Menu::Options,
        Menu::Help,
    ];
}

/// Where a command's chord answers. A `Chain` chord does nothing from the journal, nor from the
/// settings pane except Ctrl+Z and Ctrl+Y while no typed text waits to be accepted; the others
/// answer everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Everywhere,
    Chain,
}

/// What the key of a command that acts from any control does while it is held down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// Nothing more: one press acts once.
    Once,
    /// The command again at each repeat, all of them one gesture.
    Repeats,
}

/// What a command is to macOS, which puts it in the application menu, under the application's
/// name, and gives it the system's own shortcut there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    About,
    /// "Settings…", Command-Comma.
    Preferences,
    /// "Quit", Command-Q.
    Quit,
}

/// How a command shows in its menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuKind {
    Normal,
    /// One choice among the radio commands of the same kind that follow each other in a menu.
    Radio,
    /// A setting that is on or off.
    Check,
}

/// A submenu of a menu bar menu: its commands show in it, in registry order, where the first of
/// them would stand. The palette and the help list them directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Submenu {
    /// The recent projects: its items change while the application runs, and it may be empty.
    RecentProjects,
    Language,
    Verbosity,
    /// File, Open a folder: the user's folders, each opened in the Explorer or the Finder.
    UserFolders,
}

/// What a menu shows at its first level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuEntry<'a> {
    Command(&'a Command),
    Submenu(Submenu, Vec<&'a Command>),
    Separator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub id: CommandId,
    /// `None`: outside the menu bar, reached by its chord, the palette and the help only.
    pub menu: Option<Menu>,
    /// Left out of the palette too: a pair of keys that is no command to look for.
    pub outside_palette: bool,
    pub kind: MenuKind,
    pub submenu: Option<Submenu>,
    /// A separator stands before it in its menu.
    pub separated: bool,
    /// Left out of a chain item's context menu, though its menu is there.
    pub outside_context_menu: bool,
    pub chord: Option<Chord>,
    /// Other chords for the same command, written after the first in the help.
    pub aliases: Vec<Chord>,
    /// A chord registered with the system, which answers from any application. Only where
    /// leaving the window must not take the command out of reach.
    pub system: Option<Chord>,
    pub scope: Scope,
    /// The chord acts whatever has the focus in the main window or in one beside it, a field with a
    /// typed text included: every field of the main window holds a number, where it types nothing.
    pub from_any_control: Option<Held>,
    pub role: Option<Role>,
    /// The chords on a Mac, where they differ: the registry puts them in place of the others.
    mac: Option<MacChords>,
}

/// A command's chords on a Mac.
#[derive(Clone, Debug, PartialEq, Eq)]
struct MacChords {
    chord: Option<Chord>,
    aliases: Vec<Chord>,
    system: Option<Chord>,
}

impl Command {
    pub fn new(id: CommandId, menu: Menu, scope: Scope) -> Self {
        Command {
            id,
            menu: Some(menu),
            outside_palette: false,
            kind: MenuKind::Normal,
            submenu: None,
            separated: false,
            outside_context_menu: false,
            chord: None,
            aliases: Vec::new(),
            system: None,
            scope,
            from_any_control: None,
            role: None,
            mac: None,
        }
    }

    /// A command outside the menu bar.
    pub fn unlisted(id: CommandId, scope: Scope) -> Self {
        Command {
            menu: None,
            ..Command::new(id, Menu::File, scope)
        }
    }

    /// Binds the command to `chord`, written as the menu bar writes it (`"Ctrl+Shift+P"`).
    pub fn chord(mut self, chord: &str) -> Self {
        self.chord = Some(written_chord(chord));
        self
    }

    pub fn alias(mut self, chord: &str) -> Self {
        self.aliases.push(written_chord(chord));
        self
    }

    pub fn system(mut self, chord: &str) -> Self {
        self.system = Some(written_chord(chord));
        self
    }

    /// On a Mac, `chord` and `aliases` in place of the command's chord and aliases. A Mac
    /// writes Ctrl for Command and RawCtrl for its Control key.
    pub fn mac(mut self, chord: &str, aliases: &[&str]) -> Self {
        let mac = self.mac_chords();
        mac.chord = Some(written_chord(chord));
        mac.aliases = aliases.iter().map(|a| written_chord(a)).collect();
        self
    }

    /// On a Mac, `chord` in place of the command's system chord.
    pub fn mac_system(mut self, chord: &str) -> Self {
        self.mac_chords().system = Some(written_chord(chord));
        self
    }

    fn mac_chords(&mut self) -> &mut MacChords {
        let (chord, aliases, system) = (self.chord, self.aliases.clone(), self.system);
        self.mac.get_or_insert(MacChords {
            chord,
            aliases,
            system,
        })
    }

    /// The chord acts from any control, `held` saying what it does while it is held down.
    pub fn from_any_control(mut self, held: Held) -> Self {
        self.from_any_control = Some(held);
        self
    }

    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }

    /// The command with the chords of `platform`.
    fn on(mut self, platform: Platform) -> Self {
        if let (Platform::Mac, Some(mac)) = (platform, self.mac.take()) {
            self.chord = mac.chord;
            self.aliases = mac.aliases;
            self.system = mac.system;
        }
        self
    }

    pub fn radio(mut self) -> Self {
        self.kind = MenuKind::Radio;
        self
    }

    pub fn check(mut self) -> Self {
        self.kind = MenuKind::Check;
        self
    }

    pub fn in_submenu(mut self, submenu: Submenu) -> Self {
        self.submenu = Some(submenu);
        self
    }

    /// Leaves the command out of a chain item's context menu.
    pub fn outside_context_menu(mut self) -> Self {
        self.outside_context_menu = true;
        self
    }

    pub fn outside_palette(mut self) -> Self {
        self.outside_palette = true;
        self
    }

    /// Puts a separator before the command in its menu.
    pub fn after_separator(mut self) -> Self {
        self.separated = true;
        self
    }

    /// The system chord, when it is not also the window's chord: such a chord counts once.
    pub fn other_system_chord(&self) -> Option<Chord> {
        self.system.filter(|&system| self.chord != Some(system))
    }

    fn chords(&self) -> impl Iterator<Item = Chord> + '_ {
        self.chord
            .into_iter()
            .chain(self.aliases.iter().copied())
            .chain(self.other_system_chord())
    }
}

/// A chord written in the registry's source: a typo there is a programming error.
fn written_chord(text: &str) -> Chord {
    Chord::parse(text).unwrap_or_else(|e| panic!("bad chord {text:?}: {e:?}"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    DuplicateCommand(CommandId),
    DuplicateChord {
        chord: Chord,
        first: CommandId,
        second: CommandId,
    },
    ReservedKey {
        chord: Chord,
        command: CommandId,
    },
    /// A shortcut of macOS, of VoiceOver, of a text field, or one Mac users expect elsewhere.
    ReservedOnMac {
        chord: Chord,
        command: CommandId,
    },
    /// The Mac's Control key, which Windows does not have apart from Ctrl.
    MacKeyOnWindows {
        chord: Chord,
        command: CommandId,
    },
}

#[derive(Clone, Debug)]
pub struct Registry {
    commands: Vec<Command>,
    platform: Platform,
    /// The names of the recent projects, the latest first: one command each.
    recent: RefCell<Vec<String>>,
}

impl Registry {
    /// Accepts `commands`, with their chords on `platform`, only if no command appears twice, no
    /// two commands share a chord, no chord takes a key the screen reader needs, and on a Mac
    /// none takes a shortcut it keeps ([`is_reserved_on_mac`]).
    pub fn new(commands: Vec<Command>, platform: Platform) -> Result<Self, RegistryError> {
        let commands: Vec<Command> = commands.into_iter().map(|c| c.on(platform)).collect();
        let mut seen: Vec<(Chord, CommandId)> = Vec::new();
        for (index, command) in commands.iter().enumerate() {
            if commands[..index].iter().any(|c| c.id == command.id) {
                return Err(RegistryError::DuplicateCommand(command.id));
            }
            for chord in command.chords() {
                if chord.is_reserved_for_screen_reader() {
                    return Err(RegistryError::ReservedKey {
                        chord,
                        command: command.id,
                    });
                }
                match platform {
                    Platform::Mac if is_reserved_on_mac(chord, command.role) => {
                        return Err(RegistryError::ReservedOnMac {
                            chord,
                            command: command.id,
                        });
                    }
                    Platform::Windows if chord.mac_control => {
                        return Err(RegistryError::MacKeyOnWindows {
                            chord,
                            command: command.id,
                        });
                    }
                    _ => {}
                }
                if let Some(&(_, first)) = seen.iter().find(|(c, _)| *c == chord) {
                    return Err(RegistryError::DuplicateChord {
                        chord,
                        first,
                        second: command.id,
                    });
                }
                seen.push((chord, command.id));
            }
        }
        Ok(Registry {
            commands,
            platform,
            recent: RefCell::default(),
        })
    }

    /// The application's commands, in menu order within each menu, with their chords on
    /// `platform`. `languages` is how many languages the application speaks: one radio command
    /// each. On a Mac, Ctrl is Command and Alt is Option; where Command would take a shortcut
    /// the Mac keeps, the command takes the Control key, written RawCtrl.
    pub fn standard(languages: usize, platform: Platform) -> Self {
        use CommandId as C;
        use Scope::{Chain, Everywhere};
        let mut commands = vec![
            Command::new(C::NewChain, Menu::File, Everywhere).chord("Ctrl+N"),
            Command::new(C::OpenProject, Menu::File, Everywhere)
                .chord("Ctrl+O")
                .after_separator(),
        ];
        for place in 1..=RECENT {
            let place = u8::try_from(place).expect("nine recent projects");
            commands.push(
                Command::new(C::RecentProject(place), Menu::File, Everywhere)
                    .in_submenu(Submenu::RecentProjects),
            );
        }
        commands.extend([
            Command::new(C::NextProject, Menu::File, Everywhere),
            Command::new(C::PreviousProject, Menu::File, Everywhere),
            Command::new(C::SaveProject, Menu::File, Everywhere)
                .chord("Ctrl+S")
                .after_separator(),
            Command::new(C::SaveAs, Menu::File, Everywhere)
                .chord("Ctrl+Shift+S")
                .after_separator(),
            Command::new(C::OpenNampliviFolder, Menu::File, Everywhere)
                .in_submenu(Submenu::UserFolders)
                .after_separator(),
            Command::new(C::OpenChainsFolder, Menu::File, Everywhere)
                .in_submenu(Submenu::UserFolders),
            Command::new(C::OpenModelsFolder, Menu::File, Everywhere)
                .in_submenu(Submenu::UserFolders),
            Command::new(C::OpenImpulseResponsesFolder, Menu::File, Everywhere)
                .in_submenu(Submenu::UserFolders),
            Command::new(C::OpenPresetsFolder, Menu::File, Everywhere)
                .in_submenu(Submenu::UserFolders),
            Command::new(C::Exit, Menu::File, Everywhere)
                .mac("Ctrl+Q", &[])
                .role(Role::Quit)
                .after_separator(),
            // Undo and Redo act on the history, not on the item the context menu is opened on.
            Command::new(C::Undo, Menu::Edit, Chain)
                .chord("Ctrl+Z")
                .outside_context_menu(),
            Command::new(C::Redo, Menu::Edit, Chain)
                .chord("Ctrl+Y")
                .mac("Ctrl+Shift+Z", &[])
                .outside_context_menu(),
            Command::new(C::Cut, Menu::Edit, Chain)
                .chord("Ctrl+X")
                .after_separator(),
            Command::new(C::Copy, Menu::Edit, Chain).chord("Ctrl+C"),
            Command::new(C::Paste, Menu::Edit, Chain).chord("Ctrl+V"),
            Command::new(C::Duplicate, Menu::Edit, Chain).chord("Ctrl+D"),
            // The Mac's Delete key deletes backward; Forward Delete stays, as on Windows.
            Command::new(C::Delete, Menu::Edit, Chain)
                .chord("Delete")
                .mac("Back", &["Ctrl+Back", "Delete"]),
            Command::new(C::Rename, Menu::Edit, Chain).chord("F2"),
            // B: the block. No key a settings field needs, so these and the effect chords below
            // answer from there too.
            Command::new(C::Add, Menu::Chain, Everywhere).chord("Ctrl+B"),
            Command::new(C::AddParallel, Menu::Chain, Everywhere).chord("Ctrl+Shift+B"),
            // A letter of the effect's name: D, R, M, C, G (gate) and E the first, O the boost's
            // second, as B is the block's.
            Command::new(C::AddGain, Menu::Chain, Everywhere).chord("Ctrl+Shift+O"),
            Command::new(C::AddDelay, Menu::Chain, Everywhere).chord("Ctrl+Shift+D"),
            Command::new(C::AddReverb, Menu::Chain, Everywhere).chord("Ctrl+Shift+R"),
            Command::new(C::AddModulation, Menu::Chain, Everywhere).chord("Ctrl+Shift+M"),
            Command::new(C::AddCompressor, Menu::Chain, Everywhere).chord("Ctrl+Shift+C"),
            Command::new(C::AddNoiseGate, Menu::Chain, Everywhere).chord("Ctrl+Shift+G"),
            Command::new(C::AddConvolution, Menu::Chain, Chain),
            Command::new(C::AddEqualizer, Menu::Chain, Everywhere).chord("Ctrl+Shift+E"),
            Command::new(C::AddStereoWidener, Menu::Chain, Chain),
            Command::new(C::AddPitch, Menu::Chain, Chain),
            Command::new(C::AddHarmonizer, Menu::Chain, Chain),
            Command::new(C::MoveUp, Menu::Block, Chain).chord("Alt+Up"),
            Command::new(C::MoveDown, Menu::Block, Chain).chord("Alt+Down"),
            Command::new(C::MoveLeft, Menu::Block, Chain).chord("Alt+Left"),
            Command::new(C::MoveRight, Menu::Block, Chain).chord("Alt+Right"),
            // Command-M minimizes the window.
            Command::new(C::LoadModel, Menu::Block, Everywhere)
                .chord("Ctrl+M")
                .mac("RawCtrl+M", &[])
                .after_separator(),
            Command::new(C::ImpulseResponse, Menu::Block, Everywhere).chord("Ctrl+R"),
            Command::new(C::RemoveImpulseResponse, Menu::Block, Everywhere).chord("Ctrl+Shift+I"),
            Command::new(C::RemoveLoopModel, Menu::Block, Everywhere),
            Command::new(C::SaveBlockPreset, Menu::Block, Everywhere).after_separator(),
            // P as preset, A as add.
            Command::new(C::LoadBlockPreset, Menu::Block, Everywhere).chord("Ctrl+P"),
            Command::new(C::AddFromPreset, Menu::Block, Everywhere).chord("Ctrl+Shift+A"),
            Command::new(C::ResetSettings, Menu::Block, Everywhere),
            Command::new(C::OpenNamMeter, Menu::Block, Everywhere)
                .chord("Ctrl+L")
                .after_separator(),
            // A text field takes Ctrl+Shift with an arrow or Home for itself: the chain only.
            Command::new(C::PanLeft, Menu::Block, Chain)
                .chord("Ctrl+Shift+Left")
                .after_separator(),
            Command::new(C::PanRight, Menu::Block, Chain).chord("Ctrl+Shift+Right"),
            // A Mac laptop has no Home key without Fn.
            Command::new(C::CentrePan, Menu::Block, Chain)
                .chord("Ctrl+Shift+Home")
                .mac("Ctrl+Shift+Home", &["Ctrl+Shift+Down"]),
            // L: level.
            Command::new(C::MatchLanes, Menu::Block, Everywhere).chord("Ctrl+Shift+L"),
            Command::new(C::TonicByEar, Menu::Block, Everywhere),
            Command::new(C::AudioToggle, Menu::Audio, Everywhere).chord("F5"),
            Command::new(C::Tuner, Menu::Audio, Everywhere)
                .chord("Ctrl+T")
                .after_separator(),
            Command::new(C::CheckInputLevel, Menu::Audio, Everywhere),
            // Held down, the check would ask to play again at each repeat, and the correction say each
            // time that nothing clips any more.
            Command::new(C::CheckOutputLevel, Menu::Audio, Everywhere)
                .chord("ApostrophePlace")
                .from_any_control(Held::Once),
            Command::new(C::CorrectOutput, Menu::Audio, Everywhere)
                .chord("LeftBracketPlace")
                .from_any_control(Held::Once),
            // One chord, the same: the system's answers wherever the focus is; the window's, which
            // the menu and the palette show, answers when the system's could not be registered.
            // Shift-Command-Space calls Siri.
            Command::new(C::EmergencyMute, Menu::Audio, Everywhere)
                .chord("Ctrl+Shift+Space")
                .system("Ctrl+Shift+Space")
                .mac("RawCtrl+Shift+Space", &[])
                .mac_system("RawCtrl+Shift+Space")
                .after_separator(),
            Command::new(C::AudioSettings, Menu::Audio, Everywhere)
                .chord("F4")
                .mac("Ctrl+,", &["F4"])
                .role(Role::Preferences)
                .after_separator(),
            Command::new(C::AudioStatus, Menu::Audio, Everywhere).chord("Ctrl+I"),
            // T: the letter of TONE3000. Ctrl+T is kept for the tuner.
            Command::new(C::BrowseTone3000, Menu::Tone3000, Everywhere).chord("Ctrl+Shift+T"),
            Command::new(C::SignOutTone3000, Menu::Tone3000, Everywhere),
        ]);
        commands.push(
            Command::new(C::CompactSettings, Menu::Options, Everywhere)
                .chord("Ctrl+E")
                .check(),
        );
        for index in 0..languages {
            let index = u8::try_from(index).expect("fewer than 256 languages");
            commands.push(
                Command::new(C::Language(index), Menu::Options, Everywhere)
                    .radio()
                    .in_submenu(Submenu::Language),
            );
        }
        for level in [Verbosity::Minimal, Verbosity::Normal] {
            commands.push(
                Command::new(C::Verbosity(level), Menu::Options, Everywhere)
                    .radio()
                    .in_submenu(Submenu::Verbosity),
            );
        }
        commands.push(Command::new(C::AnnounceClipping, Menu::Options, Everywhere).check());
        commands.push(Command::new(C::Help, Menu::Help, Everywhere).chord("F1"));
        // Command-F1 on a Mac: Command-Question Mark is the system's help, which opens the Help
        // menu's search.
        commands.push(Command::new(C::Manual, Menu::Help, Everywhere).chord("Ctrl+F1"));
        commands.push(Command::new(C::Welcome, Menu::Help, Everywhere));
        commands.push(
            Command::new(C::Palette, Menu::Help, Everywhere)
                .chord("Ctrl+Shift+P")
                .after_separator(),
        );
        commands.push(Command::new(C::Journal, Menu::Help, Everywhere).chord("Ctrl+J"));
        commands.push(Command::new(C::DetailedJournal, Menu::Help, Everywhere).check());
        commands.push(Command::new(C::OpenLogFolder, Menu::Help, Everywhere));
        commands.push(Command::new(C::CheckForUpdate, Menu::Help, Everywhere).after_separator());
        commands.push(Command::new(C::About, Menu::Help, Everywhere).role(Role::About));
        // Outside the menu bar: the check box of the block and its key, and the tabs' chords.
        commands.push(Command::unlisted(C::Bypass, Chain).chord("Space"));
        commands.push(
            Command::unlisted(C::LowerVolume, Everywhere)
                .chord("BackslashPlace")
                .from_any_control(Held::Repeats)
                .outside_palette(),
        );
        commands.push(
            Command::unlisted(C::RaiseVolume, Everywhere)
                .chord("RightBracketPlace")
                .from_any_control(Held::Repeats)
                .outside_palette(),
        );
        // Command-Tab switches applications.
        commands.push(
            Command::unlisted(C::NextTab, Everywhere)
                .chord("Ctrl+Tab")
                .mac("RawCtrl+Tab", &["Ctrl+Shift+]"]),
        );
        commands.push(
            Command::unlisted(C::PreviousTab, Everywhere)
                .chord("Ctrl+Shift+Tab")
                .mac("RawCtrl+Shift+Tab", &["Ctrl+Shift+["]),
        );
        for number in 1..=NUMBERED_TABS {
            let digit = u8::try_from(number).expect("nine tabs");
            commands.push(
                Command::unlisted(C::GoToTab(digit), Everywhere).chord(&format!("Ctrl+{number}")),
            );
        }
        commands.push(
            Command::unlisted(C::CloseTab, Everywhere)
                .chord("Ctrl+F4")
                .mac("Ctrl+W", &[]),
        );
        Registry::new(commands, platform).expect("the standard registry is valid")
    }

    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    /// The commands there are now: all of them, less those of the places the recent projects leave
    /// empty.
    pub fn listed(&self) -> impl Iterator<Item = &Command> {
        self.commands.iter().filter(|c| self.is_listed(c.id))
    }

    fn is_listed(&self, id: CommandId) -> bool {
        match id {
            CommandId::RecentProject(place) => usize::from(place) <= self.recent.borrow().len(),
            _ => true,
        }
    }

    /// Labels the recent projects, the latest first. The menu bar, already built, is to be told.
    pub fn set_recent_projects(&self, labels: Vec<String>) {
        *self.recent.borrow_mut() = labels;
    }

    /// The label of the recent project at `place`, its `&` doubled as a menu label's.
    fn recent_project(&self, place: u8) -> String {
        usize::from(place)
            .checked_sub(1)
            .and_then(|at| self.recent.borrow().get(at).cloned())
            .unwrap_or_default()
            .replace('&', "&&")
    }

    /// The name of `id` where it stands alone, in the palette and the help.
    pub fn label(&self, id: CommandId) -> String {
        match id {
            CommandId::RecentProject(place) => crate::text::fill(
                &crate::text::t("Recent chain: {0}"),
                &[&self.recent_project(place)],
            ),
            _ => crate::text::command_label(id),
        }
    }

    /// The platform whose chords the registry holds.
    pub fn platform(&self) -> Platform {
        self.platform
    }

    /// The label of `id`'s menu item: on a Mac, the audio configuration is the application
    /// menu's "Settings…". A recent project is its place, which is its letter, then its name.
    pub fn menu_label(&self, id: CommandId) -> String {
        if let CommandId::RecentProject(place) = id {
            return format!("&{place} {}", self.recent_project(place));
        }
        match self.app_menu_role(id) {
            Some(Role::Preferences) => crate::text::t("Settings…"),
            _ => crate::text::menu_label(id),
        }
    }

    /// The role `id` plays in the application menu: on a Mac only, where the menu bar gives the
    /// command the identifier macOS knows it by.
    pub fn app_menu_role(&self, id: CommandId) -> Option<Role> {
        match self.platform {
            Platform::Mac => self.get(id).role,
            Platform::Windows => None,
        }
    }

    pub fn get(&self, id: CommandId) -> &Command {
        self.commands
            .iter()
            .find(|c| c.id == id)
            .expect("every command id is registered")
    }

    /// The command's position in the registry, which the menu bar turns into a menu id.
    pub fn index_of(&self, id: CommandId) -> usize {
        self.commands
            .iter()
            .position(|c| c.id == id)
            .expect("every command id is registered")
    }

    pub fn at(&self, index: usize) -> Option<&Command> {
        self.commands.get(index)
    }

    pub fn find_chord(&self, chord: Chord) -> Option<&Command> {
        self.commands
            .iter()
            .find(|c| c.chords().any(|own| own == chord))
    }

    /// The command outside the menu bar that `chord` runs, if any: no menu accelerator answers
    /// it, so the window does.
    pub fn unlisted_chord(&self, chord: Chord) -> Option<&Command> {
        self.find_chord(chord).filter(|c| c.menu.is_none())
    }

    /// The chords to register with the system, with their commands.
    pub fn system_chords(&self) -> impl Iterator<Item = (Chord, CommandId)> + '_ {
        self.commands
            .iter()
            .filter_map(|c| c.system.map(|chord| (chord, c.id)))
    }

    /// The commands of `menu` there are now, in registry order.
    pub fn in_menu(&self, menu: Menu) -> impl Iterator<Item = &Command> {
        self.listed().filter(move |c| c.menu == Some(menu))
    }

    /// The first level of `menu`: its commands outside any submenu, its submenus, and the
    /// separators between its groups.
    pub fn menu_entries(&self, menu: Menu) -> Vec<MenuEntry<'_>> {
        self.entries_of(self.commands.iter().filter(|c| c.menu == Some(menu)))
    }

    /// A chain item's context menu: the menus of [`Menu::CONTEXT`], in order, each with the
    /// first level it has in the menu bar, less the commands left out of it.
    pub fn context_menu(&self) -> Vec<(Menu, Vec<MenuEntry<'_>>)> {
        Menu::CONTEXT
            .into_iter()
            .map(|menu| {
                let commands = self.in_menu(menu).filter(|c| !c.outside_context_menu);
                (menu, self.entries_of(commands))
            })
            .collect()
    }

    /// The first level of a menu holding `commands`: those outside any submenu, the submenus, which
    /// may be empty, and the separators between groups; never a separator first.
    fn entries_of<'a>(&self, commands: impl Iterator<Item = &'a Command>) -> Vec<MenuEntry<'a>> {
        let mut entries: Vec<MenuEntry<'a>> = Vec::new();
        for command in commands {
            if command.separated && !entries.is_empty() {
                entries.push(MenuEntry::Separator);
            }
            let Some(submenu) = command.submenu else {
                entries.push(MenuEntry::Command(command));
                continue;
            };
            let at = entries
                .iter()
                .position(|entry| matches!(entry, MenuEntry::Submenu(s, _) if *s == submenu))
                .unwrap_or_else(|| {
                    entries.push(MenuEntry::Submenu(submenu, Vec::new()));
                    entries.len() - 1
                });
            if let MenuEntry::Submenu(_, commands) = &mut entries[at]
                && self.is_listed(command.id)
            {
                commands.push(command);
            }
        }
        entries
    }
}

/// Whether `chord`, Ctrl standing for Command, belongs on a Mac to macOS, to VoiceOver, to the
/// Control shortcuts of a text field, or to a shortcut Mac users expect to do the same thing in
/// every application. `role` lets a command take the shortcut of its own role: Command-Comma for
/// the settings, Command-Q to quit.
pub fn is_reserved_on_mac(chord: Chord, role: Option<Role>) -> bool {
    match (role, chord) {
        (Some(Role::Preferences), c) if c == written_chord("Ctrl+,") => return false,
        (Some(Role::Quit), c) if c == written_chord("Ctrl+Q") => return false,
        _ => {}
    }
    // Control-Option is VoiceOver's modifier.
    if chord.mac_control && chord.alt {
        return true;
    }
    if chord.mac_control && !chord.ctrl {
        let arrow = matches!(chord.key, Key::Up | Key::Down | Key::Left | Key::Right);
        // Control-F1 to F8: keyboard access to the menu bar, the Dock, the toolbar...
        let keyboard_access = matches!(chord.key, Key::F(1..=8));
        // The Control shortcuts every text field of macOS answers.
        let text_field =
            !chord.shift && matches!(chord.key, Key::Char(c) if "ABDEFHKLNOPTVY".contains(c));
        if arrow || keyboard_access || text_field {
            return true;
        }
    }
    MAC_RESERVED
        .iter()
        .any(|&reserved| written_chord(reserved) == chord)
}

/// The shortcuts of macOS and of VoiceOver, and those every Mac application gives the same
/// meaning, that no command takes. Ctrl is Command, RawCtrl the Control key, Alt Option.
pub const MAC_RESERVED: &[&str] = &[
    // Quit, hide, hide the others, minimize, minimize all, settings, help.
    "Ctrl+Q",
    "Ctrl+H",
    "Alt+Ctrl+H",
    "Ctrl+M",
    "Alt+Ctrl+M",
    "Ctrl+,",
    "Ctrl+Shift+/",
    // Switching applications and windows.
    "Ctrl+Tab",
    "Ctrl+Shift+Tab",
    "Ctrl+`",
    "Ctrl+Shift+`",
    // Spotlight, the Finder's search, the input sources, Siri, the emoji.
    "Ctrl+Space",
    "Alt+Ctrl+Space",
    "RawCtrl+Space",
    "Ctrl+Shift+Space",
    "RawCtrl+Ctrl+Space",
    // VoiceOver on and off, its settings.
    "Ctrl+F5",
    "Alt+Ctrl+F5",
    // Force quit, lock the screen, log out, full screen, the Dock, the dictionary.
    "Alt+Ctrl+Escape",
    "RawCtrl+Ctrl+Q",
    "Ctrl+Shift+Q",
    "Alt+Ctrl+Shift+Q",
    "RawCtrl+Ctrl+F",
    "Alt+Ctrl+D",
    "RawCtrl+Ctrl+D",
    // Screenshots.
    "Ctrl+Shift+3",
    "Ctrl+Shift+4",
    "Ctrl+Shift+5",
    "Ctrl+Shift+6",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block_types::add_command;
    use crate::chain::Processor;
    use crate::platform::Platform;

    fn chord(text: &str) -> Chord {
        Chord::parse(text).unwrap()
    }

    #[test]
    fn two_commands_cannot_share_a_chord() {
        let error = Registry::new(
            vec![
                Command::new(CommandId::Help, Menu::Help, Scope::Everywhere).chord("F1"),
                Command::new(CommandId::Exit, Menu::File, Scope::Everywhere).chord("f1"),
            ],
            Platform::Windows,
        )
        .unwrap_err();
        assert_eq!(
            error,
            RegistryError::DuplicateChord {
                chord: chord("F1"),
                first: CommandId::Help,
                second: CommandId::Exit
            }
        );
    }

    #[test]
    fn an_alias_counts_as_a_chord() {
        let error = Registry::new(
            vec![
                Command::new(CommandId::Help, Menu::Help, Scope::Everywhere)
                    .chord("F1")
                    .alias("Ctrl+B"),
                Command::new(CommandId::Exit, Menu::File, Scope::Everywhere).chord("Ctrl+B"),
            ],
            Platform::Windows,
        )
        .unwrap_err();
        assert!(matches!(error, RegistryError::DuplicateChord { .. }));
    }

    #[test]
    fn a_chord_on_a_screen_reader_key_is_refused() {
        for reserved in ["Insert", "Ctrl+CapsLock", "Numpad0", "Ctrl+Add"] {
            let error = Registry::new(
                vec![Command::new(CommandId::Help, Menu::Help, Scope::Everywhere).alias(reserved)],
                Platform::Windows,
            )
            .unwrap_err();
            assert_eq!(
                error,
                RegistryError::ReservedKey {
                    chord: chord(reserved),
                    command: CommandId::Help
                },
                "{reserved}"
            );
        }
    }

    #[test]
    fn a_command_is_registered_once() {
        let error = Registry::new(
            vec![
                Command::new(CommandId::Help, Menu::Help, Scope::Everywhere),
                Command::new(CommandId::Help, Menu::File, Scope::Everywhere),
            ],
            Platform::Windows,
        )
        .unwrap_err();
        assert_eq!(error, RegistryError::DuplicateCommand(CommandId::Help));
    }

    #[test]
    fn a_system_chord_counts_as_a_chord() {
        let error = Registry::new(
            vec![
                Command::new(CommandId::EmergencyMute, Menu::Audio, Scope::Everywhere)
                    .chord("Ctrl+Space")
                    .system("Ctrl+Shift+Space"),
                Command::new(CommandId::Help, Menu::Help, Scope::Everywhere)
                    .chord("Ctrl+Shift+Space"),
            ],
            Platform::Windows,
        )
        .unwrap_err();
        assert!(matches!(error, RegistryError::DuplicateChord { .. }));
    }

    #[test]
    fn the_emergency_mute_has_ctrl_shift_space_alone_and_ctrl_space_is_free() {
        let registry = Registry::standard(2, Platform::Windows);
        let mute = registry.get(CommandId::EmergencyMute);
        assert_eq!(mute.menu, Some(Menu::Audio));
        assert_eq!(mute.chord, Some(chord("Ctrl+Shift+Space")));
        assert!(mute.aliases.is_empty());
        assert_eq!(mute.system, Some(chord("Ctrl+Shift+Space")));
        assert_eq!(
            registry.system_chords().collect::<Vec<_>>(),
            [(chord("Ctrl+Shift+Space"), CommandId::EmergencyMute)]
        );
        assert_eq!(registry.find_chord(chord("Ctrl+Space")), None);
    }

    /// One menu's first level as text: a command by its id and its chord, a submenu by its
    /// commands, a separator as "—".
    fn menu_text(registry: &Registry, menu: Menu) -> Vec<String> {
        registry
            .menu_entries(menu)
            .into_iter()
            .map(|entry| match entry {
                MenuEntry::Command(c) => match c.chord {
                    Some(chord) => format!("{:?} {}", c.id, chord.accelerator()),
                    None => format!("{:?}", c.id),
                },
                MenuEntry::Submenu(submenu, commands) => format!(
                    "{submenu:?}: {}",
                    commands
                        .iter()
                        .map(|c| format!("{:?}", c.id))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                MenuEntry::Separator => "—".to_string(),
            })
            .collect()
    }

    #[test]
    fn the_menu_bar_has_one_menu_per_thing_acted_on_with_its_items_and_separators_in_order() {
        let registry = Registry::standard(2, Platform::Windows);
        let bar: Vec<(Menu, Vec<String>)> = Menu::ALL
            .into_iter()
            .map(|menu| (menu, menu_text(&registry, menu)))
            .collect();
        let expected: Vec<(Menu, Vec<&str>)> = vec![
            (
                Menu::File,
                vec![
                    "NewChain Ctrl+N",
                    "—",
                    "OpenProject Ctrl+O",
                    "RecentProjects: ",
                    "NextProject",
                    "PreviousProject",
                    "—",
                    "SaveProject Ctrl+S",
                    "—",
                    "SaveAs Ctrl+Shift+S",
                    "—",
                    "UserFolders: OpenNampliviFolder, OpenChainsFolder, OpenModelsFolder, OpenImpulseResponsesFolder, OpenPresetsFolder",
                    "—",
                    "Exit",
                ],
            ),
            (
                Menu::Edit,
                vec![
                    "Undo Ctrl+Z",
                    "Redo Ctrl+Y",
                    "—",
                    "Cut Ctrl+X",
                    "Copy Ctrl+C",
                    "Paste Ctrl+V",
                    "Duplicate Ctrl+D",
                    "Delete Delete",
                    "Rename F2",
                ],
            ),
            (
                Menu::Chain,
                vec![
                    "Add Ctrl+B",
                    "AddParallel Ctrl+Shift+B",
                    "AddGain Ctrl+Shift+O",
                    "AddDelay Ctrl+Shift+D",
                    "AddReverb Ctrl+Shift+R",
                    "AddModulation Ctrl+Shift+M",
                    "AddCompressor Ctrl+Shift+C",
                    "AddNoiseGate Ctrl+Shift+G",
                    "AddConvolution",
                    "AddEqualizer Ctrl+Shift+E",
                    "AddStereoWidener",
                    "AddPitch",
                    "AddHarmonizer",
                ],
            ),
            (
                Menu::Block,
                vec![
                    "MoveUp Alt+Up",
                    "MoveDown Alt+Down",
                    "MoveLeft Alt+Left",
                    "MoveRight Alt+Right",
                    "—",
                    "LoadModel Ctrl+M",
                    "ImpulseResponse Ctrl+R",
                    "RemoveImpulseResponse Ctrl+Shift+I",
                    "RemoveLoopModel",
                    "—",
                    "SaveBlockPreset",
                    "LoadBlockPreset Ctrl+P",
                    "AddFromPreset Ctrl+Shift+A",
                    "ResetSettings",
                    "—",
                    "OpenNamMeter Ctrl+L",
                    "—",
                    "PanLeft Ctrl+Shift+Left",
                    "PanRight Ctrl+Shift+Right",
                    "CentrePan Ctrl+Shift+Home",
                    "MatchLanes Ctrl+Shift+L",
                    "TonicByEar",
                ],
            ),
            (
                Menu::Audio,
                vec![
                    "AudioToggle F5",
                    "—",
                    "Tuner Ctrl+T",
                    "CheckInputLevel",
                    "CheckOutputLevel ApostrophePlace",
                    "CorrectOutput LeftBracketPlace",
                    "—",
                    "EmergencyMute Ctrl+Shift+Space",
                    "—",
                    "AudioSettings F4",
                    "AudioStatus Ctrl+I",
                ],
            ),
            (
                Menu::Tone3000,
                vec!["BrowseTone3000 Ctrl+Shift+T", "SignOutTone3000"],
            ),
            (
                Menu::Options,
                vec![
                    "CompactSettings Ctrl+E",
                    "Language: Language(0), Language(1)",
                    "Verbosity: Verbosity(Minimal), Verbosity(Normal)",
                    "AnnounceClipping",
                ],
            ),
            (
                Menu::Help,
                vec![
                    "Help F1",
                    "Manual Ctrl+F1",
                    "Welcome",
                    "—",
                    "Palette Ctrl+Shift+P",
                    "Journal Ctrl+J",
                    "DetailedJournal",
                    "OpenLogFolder",
                    "—",
                    "CheckForUpdate",
                    "About",
                ],
            ),
        ];
        let expected: Vec<(Menu, Vec<String>)> = expected
            .into_iter()
            .map(|(menu, items)| (menu, items.into_iter().map(String::from).collect()))
            .collect();
        assert_eq!(bar, expected);
        // What the menus act on keeps its scope: the chain's edits do nothing from a text field.
        // Adding a block, a lane or an effect by its chord takes no key a field needs: it answers
        // from the settings too.
        let everywhere = [
            CommandId::Add,
            CommandId::AddParallel,
            CommandId::AddGain,
            CommandId::AddDelay,
            CommandId::AddReverb,
            CommandId::AddModulation,
            CommandId::AddCompressor,
            CommandId::AddNoiseGate,
            CommandId::AddEqualizer,
        ];
        for menu in [Menu::Edit, Menu::Chain] {
            for command in registry.in_menu(menu) {
                let scope = if everywhere.contains(&command.id) {
                    Scope::Everywhere
                } else {
                    Scope::Chain
                };
                assert_eq!(command.scope, scope, "{:?}", command.id);
            }
        }
        for command in registry.in_menu(Menu::Audio) {
            // A text field does not keep them from the user.
            assert_eq!(command.scope, Scope::Everywhere, "{:?}", command.id);
        }
    }

    #[test]
    fn on_a_mac_the_help_menu_holds_the_palette_then_the_journal_with_their_shortcuts() {
        let registry = Registry::standard(2, Platform::Mac);
        assert_eq!(
            Menu::ALL,
            [
                Menu::File,
                Menu::Edit,
                Menu::Chain,
                Menu::Block,
                Menu::Audio,
                Menu::Tone3000,
                Menu::Options,
                Menu::Help,
            ]
        );
        let help = menu_text(&registry, Menu::Help);
        assert_eq!(
            help[..6],
            [
                "Help F1",
                "Manual Ctrl+F1",
                "Welcome",
                "—",
                "Palette Ctrl+Shift+P",
                "Journal Ctrl+J",
            ]
        );
    }

    #[test]
    fn on_a_mac_the_file_menu_has_the_same_folder_submenu_and_tone3000_and_block_open_no_folder() {
        let registry = Registry::standard(2, Platform::Mac);
        let file = menu_text(&registry, Menu::File);
        assert!(
            file.contains(
                &"UserFolders: OpenNampliviFolder, OpenChainsFolder, OpenModelsFolder, OpenImpulseResponsesFolder, OpenPresetsFolder"
                    .to_string()
            ),
            "{file:?}"
        );
        assert_eq!(
            menu_text(&registry, Menu::Tone3000),
            ["BrowseTone3000 Ctrl+Shift+T", "SignOutTone3000"]
        );
        let block = menu_text(&registry, Menu::Block);
        assert!(
            block.iter().all(|item| !item.contains("Folder")),
            "{block:?}"
        );
        crate::text::with_locale("fr", || {
            assert_eq!(
                crate::text::submenu_title(Submenu::UserFolders),
                "Ouvrir un &dossier"
            );
        });
        crate::text::with_locale("en", || {
            assert_eq!(
                crate::text::submenu_title(Submenu::UserFolders),
                "Open a &folder"
            );
        });
    }

    #[test]
    fn the_recent_projects_are_the_items_of_their_submenu_under_their_names_and_digits() {
        let registry = Registry::standard(2, Platform::Windows);
        let all = registry.listed().count();
        registry.set_recent_projects(vec!["Blues".into(), "Rock & roll".into()]);
        assert_eq!(registry.listed().count(), all + 2);
        let items = registry
            .menu_entries(Menu::File)
            .into_iter()
            .find_map(|entry| match entry {
                MenuEntry::Submenu(Submenu::RecentProjects, commands) => Some(commands),
                _ => None,
            })
            .expect("the submenu");
        let labels: Vec<String> = items.iter().map(|c| registry.menu_label(c.id)).collect();
        assert_eq!(labels, ["&1 Blues", "&2 Rock && roll"]);
        crate::text::with_locale("fr", || {
            assert_eq!(
                crate::text::plain(&registry.label(CommandId::RecentProject(2))),
                "Chaîne récente : Rock & roll"
            );
        });

        registry.set_recent_projects(vec!["Doom".into()]);
        assert_eq!(registry.listed().count(), all + 1);
        assert_eq!(registry.menu_label(CommandId::RecentProject(1)), "&1 Doom");
    }

    #[test]
    fn the_recent_projects_are_labelled_with_their_folder_in_the_menu_and_the_palette() {
        let registry = Registry::standard(2, Platform::Windows);
        let recent = crate::project_files::RecentProjects::read(&crate::settings::Settings::parse(
            "recent_project_1=/Groupe A/Live.namplivi\n\
             recent_project_2=/Rock & roll/Live.namplivi\n\
             recent_project_3=/Live.namplivi\n",
        ));
        registry.set_recent_projects(recent.labels());
        let menu: Vec<String> = (1..=3)
            .map(|place| registry.menu_label(CommandId::RecentProject(place)))
            .collect();
        assert_eq!(
            menu,
            ["&1 Live (Groupe A)", "&2 Live (Rock && roll)", "&3 Live"]
        );
        crate::text::with_locale("fr", || {
            let palette: Vec<String> = (1..=3)
                .map(|place| crate::text::plain(&registry.label(CommandId::RecentProject(place))))
                .collect();
            assert_eq!(
                palette,
                [
                    "Chaîne récente : Live (Groupe A)",
                    "Chaîne récente : Live (Rock & roll)",
                    "Chaîne récente : Live"
                ]
            );
        });
    }

    #[test]
    fn every_effect_chord_answers_where_add_a_block_answers() {
        let registry = Registry::standard(2, Platform::Windows);
        let add = registry.get(CommandId::Add).scope;
        let with_chord: Vec<CommandId> = Processor::ALL
            .into_iter()
            .map(add_command)
            .filter(|id| *id != CommandId::Add && registry.get(*id).chord.is_some())
            .collect();
        assert_eq!(
            with_chord,
            [
                CommandId::AddGain,
                CommandId::AddDelay,
                CommandId::AddReverb,
                CommandId::AddModulation,
                CommandId::AddCompressor,
                CommandId::AddNoiseGate,
                CommandId::AddEqualizer,
            ]
        );
        for id in with_chord {
            assert_eq!(registry.get(id).scope, add, "{id:?}");
        }
    }

    #[test]
    fn a_chain_items_context_menu_holds_the_block_edit_and_chain_menus_without_undo_and_redo() {
        let registry = Registry::standard(2, Platform::Windows);
        let menu: Vec<(Menu, Vec<String>)> = registry
            .context_menu()
            .into_iter()
            .map(|(menu, entries)| {
                let items = entries
                    .into_iter()
                    .map(|entry| match entry {
                        MenuEntry::Command(c) => match c.chord {
                            Some(chord) => format!("{:?} {}", c.id, chord.accelerator()),
                            None => format!("{:?}", c.id),
                        },
                        MenuEntry::Submenu(submenu, _) => format!("{submenu:?}"),
                        MenuEntry::Separator => "—".to_string(),
                    })
                    .collect();
                (menu, items)
            })
            .collect();
        let expected: Vec<(Menu, Vec<&str>)> = vec![
            (
                Menu::Block,
                vec![
                    "MoveUp Alt+Up",
                    "MoveDown Alt+Down",
                    "MoveLeft Alt+Left",
                    "MoveRight Alt+Right",
                    "—",
                    "LoadModel Ctrl+M",
                    "ImpulseResponse Ctrl+R",
                    "RemoveImpulseResponse Ctrl+Shift+I",
                    "RemoveLoopModel",
                    "—",
                    "SaveBlockPreset",
                    "LoadBlockPreset Ctrl+P",
                    "AddFromPreset Ctrl+Shift+A",
                    "ResetSettings",
                    "—",
                    "OpenNamMeter Ctrl+L",
                    "—",
                    "PanLeft Ctrl+Shift+Left",
                    "PanRight Ctrl+Shift+Right",
                    "CentrePan Ctrl+Shift+Home",
                    "MatchLanes Ctrl+Shift+L",
                    "TonicByEar",
                ],
            ),
            (
                Menu::Edit,
                vec![
                    "Cut Ctrl+X",
                    "Copy Ctrl+C",
                    "Paste Ctrl+V",
                    "Duplicate Ctrl+D",
                    "Delete Delete",
                    "Rename F2",
                ],
            ),
            (
                Menu::Chain,
                vec![
                    "Add Ctrl+B",
                    "AddParallel Ctrl+Shift+B",
                    "AddGain Ctrl+Shift+O",
                    "AddDelay Ctrl+Shift+D",
                    "AddReverb Ctrl+Shift+R",
                    "AddModulation Ctrl+Shift+M",
                    "AddCompressor Ctrl+Shift+C",
                    "AddNoiseGate Ctrl+Shift+G",
                    "AddConvolution",
                    "AddEqualizer Ctrl+Shift+E",
                    "AddStereoWidener",
                    "AddPitch",
                    "AddHarmonizer",
                ],
            ),
        ];
        let expected: Vec<(Menu, Vec<String>)> = expected
            .into_iter()
            .map(|(menu, items)| (menu, items.into_iter().map(String::from).collect()))
            .collect();
        assert_eq!(menu, expected);
    }

    #[test]
    fn the_first_key_after_p_corrects_the_output_and_the_volume_is_lowered_below_the_one_that_raises_it()
     {
        use crate::chord::{Key, PlacedKey};
        for platform in [Platform::Windows, Platform::Mac] {
            let registry = Registry::standard(2, platform);
            let at = |key: PlacedKey| {
                let chord = Chord {
                    ctrl: false,
                    mac_control: false,
                    alt: false,
                    shift: false,
                    key: Key::Placed(key),
                };
                registry.find_chord(chord).map(|command| command.id)
            };
            assert_eq!(at(PlacedKey::Backslash), Some(CommandId::LowerVolume));
            assert_eq!(at(PlacedKey::RightBracket), Some(CommandId::RaiseVolume));
            assert_eq!(at(PlacedKey::LeftBracket), Some(CommandId::CorrectOutput));
            assert_eq!(at(PlacedKey::Apostrophe), Some(CommandId::CheckOutputLevel));
        }
    }

    #[test]
    fn bypass_and_the_tab_commands_answer_by_their_chords_outside_the_menu_bar() {
        let registry = Registry::standard(2, Platform::Windows);
        let unlisted: Vec<_> = registry
            .commands()
            .iter()
            .filter(|c| c.menu.is_none())
            .map(|c| (c.id, c.chord.map(|c| c.accelerator()), c.scope))
            .collect();
        let mut expected = vec![
            (CommandId::Bypass, Some("Space".to_string()), Scope::Chain),
            (
                CommandId::LowerVolume,
                Some("BackslashPlace".to_string()),
                Scope::Everywhere,
            ),
            (
                CommandId::RaiseVolume,
                Some("RightBracketPlace".to_string()),
                Scope::Everywhere,
            ),
            (
                CommandId::NextTab,
                Some("Ctrl+Tab".to_string()),
                Scope::Everywhere,
            ),
            (
                CommandId::PreviousTab,
                Some("Ctrl+Shift+Tab".to_string()),
                Scope::Everywhere,
            ),
        ];
        for n in 1..=9u8 {
            expected.push((
                CommandId::GoToTab(n),
                Some(format!("Ctrl+{n}")),
                Scope::Everywhere,
            ));
        }
        expected.push((
            CommandId::CloseTab,
            Some("Ctrl+F4".to_string()),
            Scope::Everywhere,
        ));
        assert_eq!(unlisted, expected);
        assert_eq!(
            registry.unlisted_chord(chord("Ctrl+Tab")).map(|c| c.id),
            Some(CommandId::NextTab)
        );
        assert_eq!(registry.unlisted_chord(chord("Ctrl+O")), None);
    }

    #[test]
    fn the_keys_of_the_removed_commands_run_nothing() {
        let registry = Registry::standard(2, Platform::Windows);
        // Cancel loading, the interface sound, the panes, the silence, and the parallel's former
        // Ctrl+Shift+N.
        for free in ["F7", "F9", "F6", "Shift+F6", "F11", "F3", "Ctrl+Shift+N"] {
            assert_eq!(registry.find_chord(chord(free)), None, "{free}");
        }
    }

    #[test]
    fn every_command_maps_back_from_its_place_in_the_registry() {
        let registry = Registry::standard(2, Platform::Windows);
        for command in registry.commands() {
            assert_eq!(registry.get(command.id).id, command.id);
            assert_eq!(
                registry.at(registry.index_of(command.id)).map(|c| c.id),
                Some(command.id)
            );
        }
        assert_eq!(registry.at(registry.commands().len()), None);
    }

    #[test]
    fn a_level_goes_by_its_short_name_in_its_submenu_and_by_its_full_one_elsewhere() {
        let levels = [Verbosity::Minimal, Verbosity::Normal];
        crate::text::with_locale("fr", || {
            let short: Vec<String> = levels
                .iter()
                .map(|l| crate::text::menu_label(CommandId::Verbosity(*l)))
                .collect();
            assert_eq!(short, ["&Minimal", "&Normal"]);
            assert_eq!(
                crate::text::command_label(CommandId::Verbosity(Verbosity::Normal)),
                "Annonces : &Normal"
            );
        });
    }

    #[test]
    fn ctrl_e_switches_the_compact_settings_check_item_of_the_options_menu_wherever_the_focus_is() {
        let registry = Registry::standard(2, Platform::Windows);
        let compact = registry.find_chord(chord("Ctrl+E")).unwrap();
        assert_eq!(
            (compact.id, compact.menu, compact.kind, compact.scope),
            (
                CommandId::CompactSettings,
                Some(Menu::Options),
                MenuKind::Check,
                Scope::Everywhere
            )
        );
    }

    #[test]
    fn the_pan_commands_answer_from_the_chain_by_ctrl_shift_left_right_and_home() {
        let registry = Registry::standard(2, Platform::Windows);
        for (text, id) in [
            ("Ctrl+Shift+Left", CommandId::PanLeft),
            ("Ctrl+Shift+Right", CommandId::PanRight),
            ("Ctrl+Shift+Home", CommandId::CentrePan),
        ] {
            let command = registry.find_chord(chord(text)).unwrap();
            assert_eq!(
                (command.id, command.menu, command.scope),
                (id, Some(Menu::Block), Scope::Chain)
            );
        }
    }

    #[test]
    fn ctrl_shift_j_is_no_command() {
        let registry = Registry::standard(2, Platform::Windows);
        assert!(registry.find_chord(chord("Ctrl+Shift+J")).is_none());
    }

    #[test]
    fn the_journal_and_the_announcement_levels_answer_everywhere() {
        let registry = Registry::standard(2, Platform::Windows);
        let journal = registry.find_chord(chord("Ctrl+J")).unwrap();
        assert_eq!(
            (journal.id, journal.menu),
            (CommandId::Journal, Some(Menu::Help))
        );
        for level in [Verbosity::Minimal, Verbosity::Normal] {
            let command = registry.get(CommandId::Verbosity(level));
            assert_eq!((command.kind, command.chord), (MenuKind::Radio, None));
            assert_eq!(command.scope, Scope::Everywhere);
        }
    }

    /// Every command with a chord on a Mac, with each of its chords as the help writes them in
    /// English, the system chord marked.
    fn mac_chords_in_english(registry: &Registry) -> Vec<String> {
        crate::text::with_locale("en", || {
            registry
                .commands()
                .iter()
                .filter(|c| c.chord.is_some() || c.system.is_some())
                .map(|c| {
                    let mut chords: Vec<String> = c
                        .chord
                        .into_iter()
                        .chain(c.aliases.iter().copied())
                        .map(|chord| chord.written(Platform::Mac))
                        .collect();
                    if let Some(system) = c.system {
                        chords.push(format!("system {}", system.written(Platform::Mac)));
                    }
                    format!("{:?}: {}", c.id, chords.join(" / "))
                })
                .collect()
        })
    }

    #[test]
    fn on_a_mac_each_command_has_the_shortcut_decided_for_it() {
        let registry = Registry::standard(2, Platform::Mac);
        let mut expected = vec![
            "NewChain: Command-N",
            "OpenProject: Command-O",
            "SaveProject: Command-S",
            "SaveAs: Shift-Command-S",
            "Exit: Command-Q",
            "Undo: Command-Z",
            "Redo: Shift-Command-Z",
            "Cut: Command-X",
            "Copy: Command-C",
            "Paste: Command-V",
            "Duplicate: Command-D",
            "Delete: Delete / Command-Delete / Forward Delete",
            "Rename: F2",
            "Add: Command-B",
            "AddParallel: Shift-Command-B",
            "AddGain: Shift-Command-O",
            "AddDelay: Shift-Command-D",
            "AddReverb: Shift-Command-R",
            "AddModulation: Shift-Command-M",
            "AddCompressor: Shift-Command-C",
            "AddNoiseGate: Shift-Command-G",
            "AddEqualizer: Shift-Command-E",
            "MoveUp: Option-Up Arrow",
            "MoveDown: Option-Down Arrow",
            "MoveLeft: Option-Left Arrow",
            "MoveRight: Option-Right Arrow",
            "LoadModel: Control-M",
            "ImpulseResponse: Command-R",
            "RemoveImpulseResponse: Shift-Command-I",
            "LoadBlockPreset: Command-P",
            "AddFromPreset: Shift-Command-A",
            "OpenNamMeter: Command-L",
            "PanLeft: Shift-Command-Left Arrow",
            "PanRight: Shift-Command-Right Arrow",
            "CentrePan: Shift-Command-Home / Shift-Command-Down Arrow",
            "MatchLanes: Shift-Command-L",
            "AudioToggle: F5",
            "Tuner: Command-T",
            "CheckOutputLevel: typewriter apostrophe",
            "CorrectOutput: open square bracket",
            "EmergencyMute: Control-Shift-Space bar / system Control-Shift-Space bar",
            "AudioSettings: Command-Comma / F4",
            "AudioStatus: Command-I",
            "BrowseTone3000: Shift-Command-T",
            "CompactSettings: Command-E",
            "Help: F1",
            "Manual: Command-F1",
            "Palette: Shift-Command-P",
            "Journal: Command-J",
            "Bypass: Space bar",
            "LowerVolume: backslash",
            "RaiseVolume: close square bracket",
            "NextTab: Control-Tab / Shift-Command-Right Bracket",
            "PreviousTab: Control-Shift-Tab / Shift-Command-Left Bracket",
        ]
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>();
        for n in 1..=9 {
            expected.push(format!("GoToTab({n}): Command-{n}"));
        }
        expected.push("CloseTab: Command-W".to_string());
        assert_eq!(mac_chords_in_english(&registry), expected);
    }

    #[test]
    fn ctrl_shift_m_adds_a_modulation_on_windows_and_shift_command_m_on_a_mac() {
        for (platform, written) in [
            (Platform::Windows, "Ctrl+Shift+M"),
            (Platform::Mac, "Shift-Command-M"),
        ] {
            let registry = Registry::standard(2, platform);
            let modulation = registry.get(CommandId::AddModulation);
            let shortcut = modulation.chord.expect("the modulation has a shortcut");
            assert_eq!(
                crate::text::with_locale("en", || shortcut.written(platform)),
                written,
                "{platform:?}"
            );
            assert!(modulation.aliases.is_empty(), "{platform:?}");
            assert!(!is_reserved_on_mac(shortcut, None), "{platform:?}");
            let holders: Vec<CommandId> = registry
                .commands()
                .iter()
                .filter(|c| c.chords().any(|c| c == shortcut))
                .map(|c| c.id)
                .collect();
            assert_eq!(holders, [CommandId::AddModulation], "{platform:?}");
        }
    }

    #[test]
    fn ctrl_f1_opens_the_manual_on_windows_and_command_f1_on_a_mac() {
        for (platform, written) in [
            (Platform::Windows, "Ctrl+F1"),
            (Platform::Mac, "Command-F1"),
        ] {
            let registry = Registry::standard(2, platform);
            let manual = registry.get(CommandId::Manual);
            let shortcut = manual.chord.expect("the manual has a shortcut");
            assert_eq!(
                crate::text::with_locale("en", || shortcut.written(platform)),
                written,
                "{platform:?}"
            );
            assert!(manual.aliases.is_empty(), "{platform:?}");
            assert!(!is_reserved_on_mac(shortcut, None), "{platform:?}");
            assert!(!shortcut.is_reserved_for_screen_reader(), "{platform:?}");
            let holders: Vec<CommandId> = registry
                .commands()
                .iter()
                .filter(|c| c.chords().any(|c| c == shortcut))
                .map(|c| c.id)
                .collect();
            assert_eq!(holders, [CommandId::Manual], "{platform:?}");
            assert_eq!(
                registry.get(CommandId::Help).chord,
                Some(chord("F1")),
                "{platform:?}"
            );
        }
    }

    #[test]
    fn ctrl_shift_e_adds_an_equalizer_and_ctrl_shift_l_matches_the_lanes_on_both_systems() {
        for (platform, equalizer, lanes) in [
            (Platform::Windows, "Ctrl+Shift+E", "Ctrl+Shift+L"),
            (Platform::Mac, "Shift-Command-E", "Shift-Command-L"),
        ] {
            let registry = Registry::standard(2, platform);
            for (id, written) in [
                (CommandId::AddEqualizer, equalizer),
                (CommandId::MatchLanes, lanes),
            ] {
                let command = registry.get(id);
                let shortcut = command.chord.expect("a shortcut");
                assert_eq!(
                    crate::text::with_locale("en", || shortcut.written(platform)),
                    written,
                    "{platform:?}"
                );
                assert!(command.aliases.is_empty(), "{platform:?}");
                assert_eq!(command.scope, Scope::Everywhere, "{id:?} {platform:?}");
                assert!(!is_reserved_on_mac(shortcut, None), "{platform:?}");
                let holders: Vec<CommandId> = registry
                    .commands()
                    .iter()
                    .filter(|c| c.chords().any(|c| c == shortcut))
                    .map(|c| c.id)
                    .collect();
                assert_eq!(holders, [id], "{platform:?}");
            }
        }
    }

    #[test]
    fn ctrl_p_loads_a_preset_and_ctrl_shift_a_adds_a_block_from_one_on_both_systems() {
        for (platform, load, add) in [
            (Platform::Windows, "Ctrl+P", "Ctrl+Shift+A"),
            (Platform::Mac, "Command-P", "Shift-Command-A"),
        ] {
            let registry = Registry::standard(2, platform);
            for (id, written) in [
                (CommandId::LoadBlockPreset, load),
                (CommandId::AddFromPreset, add),
            ] {
                let command = registry.get(id);
                let shortcut = command.chord.expect("a shortcut");
                assert_eq!(
                    crate::text::with_locale("en", || shortcut.written(platform)),
                    written,
                    "{platform:?}"
                );
                assert!(command.aliases.is_empty(), "{platform:?}");
                assert_eq!(command.scope, Scope::Everywhere, "{id:?} {platform:?}");
                assert!(!is_reserved_on_mac(shortcut, None), "{platform:?}");
                assert!(!shortcut.is_reserved_for_screen_reader(), "{platform:?}");
                let holders: Vec<CommandId> = registry
                    .commands()
                    .iter()
                    .filter(|c| c.chords().any(|c| c == shortcut))
                    .map(|c| c.id)
                    .collect();
                assert_eq!(holders, [id], "{platform:?}");
            }
        }
    }

    #[test]
    fn on_windows_every_chord_stays_and_tone3000_moves_to_ctrl_shift_t() {
        let registry = Registry::standard(2, Platform::Windows);
        let tone3000 = registry.get(CommandId::BrowseTone3000);
        assert_eq!(tone3000.chord, Some(chord("Ctrl+Shift+T")));
        let chords = |id| {
            let c = registry.get(id);
            (c.chord, c.aliases.clone(), c.system)
        };
        assert_eq!(chords(CommandId::Exit), (None, vec![], None));
        assert_eq!(
            chords(CommandId::Redo),
            (Some(chord("Ctrl+Y")), vec![], None)
        );
        assert_eq!(
            chords(CommandId::Delete),
            (Some(chord("Delete")), vec![], None)
        );
        assert_eq!(
            chords(CommandId::LoadModel),
            (Some(chord("Ctrl+M")), vec![], None)
        );
        assert_eq!(
            chords(CommandId::CentrePan),
            (Some(chord("Ctrl+Shift+Home")), vec![], None)
        );
        assert_eq!(
            chords(CommandId::AudioSettings),
            (Some(chord("F4")), vec![], None)
        );
        assert_eq!(
            chords(CommandId::CloseTab),
            (Some(chord("Ctrl+F4")), vec![], None)
        );
        assert_eq!(
            chords(CommandId::NextTab),
            (Some(chord("Ctrl+Tab")), vec![], None)
        );
    }

    #[test]
    fn ctrl_t_opens_the_tuner_and_tone3000_is_on_ctrl_shift_t_on_both_systems() {
        for platform in [Platform::Windows, Platform::Mac] {
            let registry = Registry::standard(2, platform);
            assert_eq!(
                registry.find_chord(chord("Ctrl+T")).map(|c| c.id),
                Some(CommandId::Tuner),
                "{platform:?}"
            );
            assert!(registry.get(CommandId::Tuner).aliases.is_empty());
            assert_eq!(
                registry.find_chord(chord("Ctrl+Shift+T")).map(|c| c.id),
                Some(CommandId::BrowseTone3000),
                "{platform:?}"
            );
        }
    }

    #[test]
    fn on_a_mac_no_command_takes_a_shortcut_the_mac_keeps() {
        let registry = Registry::standard(2, Platform::Mac);
        for command in registry.commands() {
            for chord in command.chords() {
                assert!(
                    !is_reserved_on_mac(chord, command.role),
                    "{:?} takes {}",
                    command.id,
                    chord.accelerator()
                );
            }
        }
        for reserved in MAC_RESERVED {
            assert!(
                registry.find_chord(chord(reserved)).is_none()
                    || matches!(*reserved, "Ctrl+Q" | "Ctrl+,"),
                "{reserved}"
            );
        }
    }

    #[test]
    fn a_shortcut_the_mac_keeps_is_refused_on_a_mac_only() {
        for reserved in [
            "Ctrl+M",
            "Ctrl+H",
            "Ctrl+Tab",
            "Ctrl+Shift+Space",
            "Ctrl+F5",
            "RawCtrl+Alt+F",
            "RawCtrl+Up",
            "RawCtrl+F2",
            "RawCtrl+A",
            "RawCtrl+E",
            "Ctrl+,",
            "Ctrl+Q",
        ] {
            let commands = || {
                vec![Command::new(CommandId::Help, Menu::Help, Scope::Everywhere).chord(reserved)]
            };
            assert_eq!(
                Registry::new(commands(), Platform::Mac).unwrap_err(),
                RegistryError::ReservedOnMac {
                    chord: chord(reserved),
                    command: CommandId::Help
                },
                "{reserved}"
            );
            if !reserved.starts_with("RawCtrl") {
                assert!(
                    Registry::new(commands(), Platform::Windows).is_ok(),
                    "{reserved}"
                );
            }
        }
    }

    #[test]
    fn the_settings_and_quit_take_their_own_mac_shortcuts() {
        let with_role = |chord: &str, role| {
            Registry::new(
                vec![
                    Command::new(CommandId::Help, Menu::Help, Scope::Everywhere)
                        .chord(chord)
                        .role(role),
                ],
                Platform::Mac,
            )
        };
        assert!(with_role("Ctrl+,", Role::Preferences).is_ok());
        assert!(with_role("Ctrl+Q", Role::Quit).is_ok());
        assert!(with_role("Ctrl+Q", Role::Preferences).is_err());
        assert!(with_role("Ctrl+,", Role::About).is_err());
    }

    #[test]
    fn the_macs_control_key_is_refused_on_windows() {
        let error = Registry::new(
            vec![Command::new(CommandId::Help, Menu::Help, Scope::Everywhere).chord("RawCtrl+M")],
            Platform::Windows,
        )
        .unwrap_err();
        assert_eq!(
            error,
            RegistryError::MacKeyOnWindows {
                chord: chord("RawCtrl+M"),
                command: CommandId::Help
            }
        );
    }

    #[test]
    fn a_mac_chord_counts_against_the_others_on_a_mac_only() {
        let commands = || {
            vec![
                Command::new(CommandId::Help, Menu::Help, Scope::Everywhere)
                    .chord("F1")
                    .mac("Ctrl+B", &[]),
                Command::new(CommandId::Add, Menu::Chain, Scope::Everywhere).chord("Ctrl+B"),
            ]
        };
        assert!(Registry::new(commands(), Platform::Windows).is_ok());
        assert!(matches!(
            Registry::new(commands(), Platform::Mac),
            Err(RegistryError::DuplicateChord { .. })
        ));
    }

    #[test]
    fn about_settings_and_quit_go_to_the_application_menu_on_a_mac_only() {
        let mac = Registry::standard(2, Platform::Mac);
        let windows = Registry::standard(2, Platform::Windows);
        let roles = |registry: &Registry| -> Vec<(CommandId, Role)> {
            registry
                .commands()
                .iter()
                .filter_map(|c| Some((c.id, registry.app_menu_role(c.id)?)))
                .collect()
        };
        assert_eq!(
            roles(&mac),
            [
                (CommandId::Exit, Role::Quit),
                (CommandId::AudioSettings, Role::Preferences),
                (CommandId::About, Role::About),
            ]
        );
        assert_eq!(roles(&windows), []);
        assert_eq!(mac.platform(), Platform::Mac);
        crate::text::with_locale("fr", || {
            assert_eq!(mac.menu_label(CommandId::AudioSettings), "Réglages…");
            assert_eq!(
                windows.menu_label(CommandId::AudioSettings),
                crate::text::menu_label(CommandId::AudioSettings)
            );
            assert_eq!(
                mac.menu_label(CommandId::About),
                crate::text::menu_label(CommandId::About)
            );
        });
    }
}
