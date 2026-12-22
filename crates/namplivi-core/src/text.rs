//! The interface's words. English is the source language: every string is written in English in
//! the code, inside `t()`, and each translation is a gettext catalogue,
//! `crates/namplivi-core/po/<lang>.po`, compiled by msgfmt and embedded in the executable
//! through patois. The catalogue checks, in `text/tests.rs`, fail when a string has no
//! translation, and `lexicon.rs` holds each language's forms of the pedalboard terms;
//! `scripts/po.py` fills the catalogues.

mod sign_names;

use std::sync::Mutex;

pub use patois::LanguageInfo;

use crate::announcements::Verbosity;
use crate::commands::{CommandId, Menu, Submenu};
use crate::platform::Platform;
use sign_names::SIGN_NAMES;

// The translations of every string of the application.
patois::embed_domain!();

/// The gettext domain of every string of the application, whichever crate writes it.
pub const DOMAIN: &str = "namplivi-core";

/// Starts translating into `locale`, a code such as `"fr"` or `"fr_FR"`. Strings written in other
/// crates of the workspace find their translation here too. The application calls it once, at
/// start, before its first window, which also lifts the tests' locale guard (below): a test never
/// calls it, it takes its turn through [`with_locale`]. With the `wx` feature, wxWidgets' own
/// stock strings, such as the OK and Cancel buttons, take the same language.
pub fn init(locale: &str) {
    guard::application_started();
    #[cfg(feature = "wx")]
    wx::init(locale);
    set_locale(locale);
}

/// As [`init`], for a run that ends before wxWidgets starts: Namplivi's own strings only, which
/// leaves wxWidgets untouched before its entry.
pub fn init_without_wx(locale: &str) {
    guard::application_started();
    set_locale(locale);
}

/// Switches the running application to `locale`, wxWidgets' stock strings with it: every text read
/// from then on is in that language. What the windows already show is read again by their owner.
pub fn switch(locale: &str) {
    guard::assert_application();
    #[cfg(feature = "wx")]
    wx::init(locale);
    set_locale(locale);
}

/// wxWidgets' catalogues of the shipped languages, embedded by patois. They live here,
/// in the only module that names patois, because the macro embeds the languages under this
/// crate's `locale/` and finds the catalogues through the profile its build script gives.
#[cfg(feature = "wx")]
mod wx {
    patois::embed_wx_translations!();

    /// wxWidgets in `locale`. The manager first takes the system's language, by its own rule, then
    /// Namplivi's, which [`super::init`] sets again for Namplivi's strings right after.
    pub fn init(locale: &str) {
        let mut manager = patois::wx::WxTranslationManager::new(super::DOMAIN);
        manager.initialize(WxStdCatalogLoader);
        let codes: Vec<String> = super::languages().into_iter().map(|l| l.code).collect();
        let code = super::best_language(locale, &codes);
        manager.set_language(code.as_deref().unwrap_or("en"), WxStdCatalogLoader);
    }
}

fn set_locale(locale: &str) {
    patois::set_default_domain(DOMAIN);
    patois::set_locale(locale);
}

/// The translation of `msgid`, a string literal in English, in the language of the interface.
/// Every string of the workspace goes through here, never through `patois::t`, so that the locale
/// guard sees each read. Its argument is one plain literal: the template is extracted from the
/// calls by xgettext, which sees nothing else.
pub fn t(msgid: &str) -> String {
    guard::check();
    patois::t(msgid)
}

/// `sign`, a character a key of the keyboard types, in words, in the language of the interface. A
/// sign Unicode gives no such name to is itself: a letter, above all.
pub fn sign_name(sign: char) -> String {
    guard::check();
    let language = patois::LanguageManager::new(DOMAIN).current();
    SIGN_NAMES
        .iter()
        .find(|(code, _)| *code == language)
        .and_then(|(_, names)| names.iter().find(|(named, _)| *named == sign))
        .map_or_else(|| sign.to_string(), |(_, name)| name.to_string())
}

/// A text of the engine, `english` as the engine gives it, translated, with `values` in its
/// {0}, {1}…: the engine writes its reasons in English, and the catalogues translate them
/// beside the application's own strings. A text they lack, such as a driver's own words, stays
/// as it is. In a test build, a thread that does not hold the locale turn gets the English
/// instead of a panic: an engine error is read wherever a call fails, often outside any
/// [`with_locale`], and its English does not depend on the locale another test has set.
pub fn native(english: &str, values: &[String]) -> String {
    let pattern = if english.is_empty() || !guard::may_read() {
        english.to_string()
    } else {
        patois::t(english)
    };
    let values: Vec<&str> = values.iter().map(String::as_str).collect();
    fill(&pattern, &values)
}

/// The locale guard. patois keeps one locale for the whole process, and the tests of both crates
/// run on parallel threads of one process: a test that reads translated text while another one
/// has switched to French reads French, about once in fifty runs. So in a test build every read
/// through [`t`] panics at once unless its thread holds the locale turn, taken by [`with_locale`],
/// and a faulty test is red on every run. A test build is `cfg(test)` for this crate's own tests;
/// for `namplivi`'s, which compile this crate as a plain dependency, it is the `locale-guard`
/// feature its dev-dependency turns on. A release build has neither, so the guard is not
/// compiled. A debug executable built for a test may get the feature through Cargo's feature
/// unification: its [`init`] at start lifts the guard for the whole process, before any read.
/// Rejected: a written rule (it failed twice), a lock taken by every read (it would
/// hide a test that reads English while expecting whatever the last test left), a check of the
/// locale's value (a test may well read English while another holds English). Bypasses are
/// refused by a scan of the sources (`no_file_reaches_patois_around_the_locale_guard`): no file
/// but this one names patois, and only the application's `main.rs` calls [`init`].
#[cfg(any(test, feature = "locale-guard"))]
mod guard {
    use std::cell::Cell;
    use std::sync::atomic::{AtomicBool, Ordering};

    static APPLICATION: AtomicBool = AtomicBool::new(false);

    thread_local! {
        static TURN: Cell<bool> = const { Cell::new(false) };
    }

    pub fn application_started() {
        APPLICATION.store(true, Ordering::Relaxed);
    }

    pub fn hold_turn(held: bool) {
        TURN.set(held);
    }

    pub fn may_read() -> bool {
        APPLICATION.load(Ordering::Relaxed) || TURN.get()
    }

    /// A test switching the locale outside `with_locale` would change it under the tests beside it.
    pub fn assert_application() {
        assert!(
            APPLICATION.load(Ordering::Relaxed),
            "text::switch called before text::init: a test uses with_locale"
        );
    }

    pub fn check() {
        if !may_read() {
            panic!(
                "translated text read outside namplivi_core::text::with_locale: the locale is \
                 global to the process and a test running beside this one may switch it; read \
                 it inside with_locale(\"en\", || ...)"
            );
        }
    }
}

/// Outside a test build the guard does nothing and costs nothing.
#[cfg(not(any(test, feature = "locale-guard")))]
mod guard {
    pub fn application_started() {}
    pub fn hold_turn(_held: bool) {}
    pub fn may_read() -> bool {
        true
    }
    pub fn assert_application() {}
    pub fn check() {}
}

/// The languages the application speaks: English, then each catalogue it ships, by native name.
pub fn languages() -> Vec<LanguageInfo> {
    patois::LanguageManager::new(DOMAIN).available()
}

/// The name of the language `code` in that language: "Français", "English".
pub fn language_name(code: &str) -> String {
    patois::language_name(code).to_string()
}

/// The code of `available` that serves `wanted`, by patois's rule: the same code, case and
/// separator aside; otherwise the closest region of the same language, such as `pt_BR` for
/// `pt-PT`; otherwise none.
pub fn best_language(wanted: &str, available: &[String]) -> Option<String> {
    let available: Vec<LanguageInfo> = available
        .iter()
        .map(|code| LanguageInfo {
            code: code.clone(),
            name: code.clone(),
        })
        .collect();
    patois::best_available_language(wanted, &available)
}

pub fn command_label(id: CommandId) -> String {
    match id {
        CommandId::NewChain => t("&New chain"),
        CommandId::OpenProject => t("&Open a chain…"),
        // Its project's name is the registry's (`Registry::label`).
        CommandId::RecentProject(place) => fill(&t("Recent chain: {0}"), &[&place.to_string()]),
        CommandId::NextProject => t("Nex&t chain"),
        CommandId::PreviousProject => t("&Previous chain"),
        CommandId::SaveProject => t("&Save the chain"),
        CommandId::SaveAs => t("Save &as…"),
        CommandId::BrowseTone3000 => t("&Browse TONE3000…"),
        CommandId::SignOutTone3000 => t("Sign out of &TONE3000"),
        CommandId::OpenNampliviFolder => t("Open the &Namplivi folder"),
        CommandId::OpenChainsFolder => t("Open the &chains folder"),
        CommandId::OpenModelsFolder => t("Open the &models folder"),
        CommandId::OpenImpulseResponsesFolder => t("Open the &impulse responses folder"),
        CommandId::Exit => t("E&xit"),
        CommandId::Add => t("&Add a block…"),
        CommandId::AddGain => t("Add a &boost…"),
        CommandId::AddDelay => t("Add a dela&y…"),
        CommandId::AddReverb => t("Add a re&verb…"),
        CommandId::AddModulation => t("Add a &modulation…"),
        CommandId::AddCompressor => t("Add a c&ompressor…"),
        CommandId::AddNoiseGate => t("Add a &noise gate…"),
        CommandId::AddConvolution => t("Add a &convolution…"),
        CommandId::AddEqualizer => t("Add an e&qualizer…"),
        CommandId::AddStereoWidener => t("Add a stereo &widener…"),
        CommandId::AddPitch => t("Add a &pitch shifter…"),
        CommandId::AddHarmonizer => t("Add a &harmonizer…"),
        CommandId::AddParallel => t("Add &in parallel…"),
        CommandId::MoveLeft => t("Move to previous &lane"),
        CommandId::MoveRight => t("Move to ne&xt lane"),
        CommandId::Rename => t("&Rename…"),
        CommandId::MoveUp => t("Move &up"),
        CommandId::MoveDown => t("Move &down"),
        CommandId::Duplicate => t("Du&plicate in parallel"),
        CommandId::Bypass => t("&Bypass / enable"),
        CommandId::Delete => t("De&lete"),
        CommandId::Undo => t("&Undo"),
        CommandId::Redo => t("R&edo"),
        CommandId::Copy => t("&Copy"),
        CommandId::Cut => t("Cu&t"),
        CommandId::Paste => t("Pa&ste"),
        CommandId::AudioSettings => t("Audio &configuration…"),
        CommandId::AudioToggle => t("Start &or stop audio"),
        CommandId::Tuner => t("&Tuner…"),
        CommandId::CheckInputLevel => t("Check the &input level"),
        CommandId::CheckOutputLevel => t("Check the outp&ut level"),
        CommandId::CorrectOutput => t("Correct the output clippin&g"),
        CommandId::LoadModel => t("Choose the block's NAM &model…"),
        CommandId::ImpulseResponse => t("Choose an im&pulse response…"),
        CommandId::RemoveImpulseResponse => t("Remo&ve the impulse response"),
        CommandId::RemoveLoopModel => t("Remove the delay's l&oop model"),
        CommandId::SaveBlockPreset => t("Save &block as preset…"),
        CommandId::LoadBlockPreset => t("Load pr&eset…"),
        CommandId::AddFromPreset => t("Add from pre&set…"),
        // TRANSLATORS: A block's command: its settings put back, those of the preset its list is
        // on, else the values it starts with.
        CommandId::ResetSettings => t("Reset the settin&gs"),
        CommandId::OpenPresetsFolder => t("Open the &presets folder"),
        CommandId::OpenNamMeter => t("NAM &numeric meter…"),
        CommandId::CompactSettings => t("&Compact settings"),
        CommandId::PanLeft => t("Pan lef&t"),
        CommandId::PanRight => t("Pan &right"),
        CommandId::CentrePan => t("Center p&an"),
        CommandId::MatchLanes => t("Mat&ch the lane levels"),
        CommandId::TonicByEar => t("Set the tonic by pla&ying a note"),
        CommandId::EmergencyMute => t("&Emergency mute"),
        CommandId::AudioStatus => t("&Audio and model status…"),
        CommandId::Help => t("&Keyboard help"),
        CommandId::Palette => t("&Search palette…"),
        CommandId::Journal => t("&Journal"),
        CommandId::DetailedJournal => t("&Detailed journal"),
        CommandId::AnnounceClipping => t("Announce cli&pping"),
        CommandId::OpenLogFolder => t("Open the &log folder"),
        CommandId::CheckForUpdate => t("Check for &updates…"),
        CommandId::About => t("&About Namplivi"),
        CommandId::Manual => t("&Manual"),
        CommandId::Welcome => t("&Welcome message"),
        CommandId::NextTab => t("&Next tab"),
        CommandId::PreviousTab => t("&Previous tab"),
        CommandId::LowerVolume => t("Lower the general volume"),
        CommandId::RaiseVolume => t("Raise the general volume"),
        CommandId::GoToTab(number) => fill(&t("Tab &{0}"), &[&number.to_string()]),
        CommandId::CloseTab => t("&Close tab"),
        CommandId::Verbosity(Verbosity::Minimal) => t("Announcements: &Minimal"),
        CommandId::Verbosity(Verbosity::Normal) => t("Announcements: &Normal"),
        // Each language is named in itself, so it is found whatever the interface speaks.
        CommandId::Language(index) => languages()
            .get(usize::from(index))
            .map(|l| l.name.clone())
            .unwrap_or_default(),
    }
}

/// A command's label in the menu bar. Inside its submenu, an announcement level goes by its short
/// name, the submenu's title saying the rest; the palette and the help, where it stands alone,
/// keep `command_label`.
pub fn menu_label(id: CommandId) -> String {
    match id {
        CommandId::Verbosity(Verbosity::Minimal) => t("&Minimal"),
        CommandId::Verbosity(Verbosity::Normal) => t("&Normal"),
        _ => command_label(id),
    }
}

/// The title of a menu of the menu bar, with its Alt letter.
pub fn menu_title(menu: Menu) -> String {
    match menu {
        Menu::File => t("&File"),
        Menu::Edit => t("&Edit"),
        // Its letter is not the chain's label's, which Alt reaches in the same window.
        Menu::Chain => t("Chai&n"),
        Menu::Block => t("&Block"),
        Menu::Audio => t("&Audio"),
        Menu::Tone3000 => t("&TONE3000"),
        Menu::Options => t("&Options"),
        Menu::Help => t("&Help"),
    }
}

/// The title of a submenu of the menu bar, with its Alt letter.
pub fn submenu_title(submenu: Submenu) -> String {
    match submenu {
        Submenu::RecentProjects => t("&Recent chains"),
        Submenu::Language => t("&Language"),
        Submenu::Verbosity => t("&Announcement level"),
        Submenu::UserFolders => t("Open a &folder"),
    }
}

/// What the command does, in the words of `platform`, where the systems differ.
pub fn command_help(id: CommandId, platform: Platform) -> String {
    match id {
        CommandId::NewChain => t(
            "Empties the chain, to start a new one. Namplivi first offers to save your changes. In a track's tab, it does not ask, but Undo brings the old chain back.",
        ),
        CommandId::OpenProject => t(
            "Opens a saved chain in place of the current one. Namplivi first offers to save your changes. In a track's tab, it does not ask, but Undo brings the old chain back.",
        ),
        CommandId::RecentProject(_) => t("Opens this chain in place of the current one."),
        CommandId::NextProject => {
            t("Opens the next chain in the same folder, in alphabetical order.")
        }
        CommandId::PreviousProject => {
            t("Opens the previous chain in the same folder, in alphabetical order.")
        }
        CommandId::SaveProject => t(
            "Saves the chain in a single file, with its models and impulse responses. That file opens on any computer that has Namplivi.",
        ),
        CommandId::SaveAs => t("Saves the chain under another name, so you keep both versions."),
        CommandId::BrowseTone3000 => t(
            "Opens TONE3000, where guitarists share NAM models and impulse responses for free. You can look for a tone, listen to it in your chain and download it. The first time, you sign in with a free account.",
        ),
        CommandId::SignOutTone3000 => t(
            "Disconnects Namplivi from your TONE3000 account. You will have to sign in again to browse TONE3000.",
        ),
        CommandId::OpenNampliviFolder => match platform {
            Platform::Windows => t(
                "Opens the Namplivi folder of your documents in the Explorer. It holds your chains, your models, your impulse responses and your presets.",
            ),
            Platform::Mac => t(
                "Opens the Namplivi folder of your documents in the Finder. It holds your chains, your models, your impulse responses and your presets.",
            ),
        },
        CommandId::OpenChainsFolder => match platform {
            Platform::Windows => t(
                "Opens the folder of your chains in the Explorer, where you can copy, rename or delete them.",
            ),
            Platform::Mac => t(
                "Opens the folder of your chains in the Finder, where you can copy, rename or delete them.",
            ),
        },
        CommandId::OpenModelsFolder => match platform {
            Platform::Windows => t(
                "Opens the folder of your models in the Explorer. The models you download from TONE3000 go there, in one folder per tone.",
            ),
            Platform::Mac => t(
                "Opens the folder of your models in the Finder. The models you download from TONE3000 go there, in one folder per tone.",
            ),
        },
        CommandId::OpenImpulseResponsesFolder => match platform {
            Platform::Windows => t(
                "Opens the folder of your impulse responses in the Explorer. The ones you download from TONE3000 go there, in one folder per tone.",
            ),
            Platform::Mac => t(
                "Opens the folder of your impulse responses in the Finder. The ones you download from TONE3000 go there, in one folder per tone.",
            ),
        },
        CommandId::Exit => t("Closes Namplivi."),
        CommandId::Add => t(
            "Adds a block after the selection, or inside the selected lane. You choose its type, such as an amp or an effect.",
        ),
        CommandId::AddGain => t(
            "Adds a boost after the selection, or inside the selected lane. It makes the sound louder, for example to push an amp.",
        ),
        CommandId::AddDelay => t(
            "Adds a delay after the selection, or inside the selected lane. It repeats what you play, like an echo.",
        ),
        CommandId::AddReverb => t(
            "Adds a reverb after the selection, or inside the selected lane. It places your guitar in a room or a hall.",
        ),
        CommandId::AddModulation => t(
            "Adds a modulation after the selection, or inside the selected lane. It makes the sound move: chorus, flanger, phaser, vibrato or tremolo.",
        ),
        CommandId::AddCompressor => t(
            "Adds a compressor after the selection, or inside the selected lane. It evens out the level and makes notes last longer. Its Pedal type has a few simple settings, its Studio type has them all.",
        ),
        CommandId::AddNoiseGate => t(
            "Adds a noise gate after the selection, or inside the selected lane. It silences the noise when you are not playing.",
        ),
        CommandId::AddConvolution => t(
            "Adds a convolution after the selection, or inside the selected lane. It gives your sound a cabinet, a room or a spring reverb, from a WAV file you choose.",
        ),
        CommandId::AddEqualizer => t(
            "Adds an equalizer after the selection, or inside the selected lane. It turns the lows, the mids and the highs up or down.",
        ),
        CommandId::AddStereoWidener => t(
            "Adds a stereo widener after the selection, or inside the selected lane. It spreads the sound between left and right, and keeps the lows in the center.",
        ),
        CommandId::AddPitch => t(
            "Adds a pitch shifter after the selection, or inside the selected lane. It makes everything you play lower or higher, by up to two octaves.",
        ),
        CommandId::AddHarmonizer => t(
            "Adds a harmonizer after the selection, or inside the selected lane. It adds another voice to each note, in the scale of the song.",
        ),
        CommandId::AddParallel => t(
            "Adds a block that plays at the same time as the selected one, each in its own lane. In a parallel section, adds one more lane.",
        ),
        CommandId::MoveLeft => t(
            "Moves the selected block to the end of the previous lane. If its old lane is now empty, that lane disappears.",
        ),
        CommandId::MoveRight => t(
            "Moves the selected block to the end of the next lane. If its old lane is now empty, that lane disappears.",
        ),
        CommandId::Rename => {
            t("Gives another name to the selected block, lane or parallel section.")
        }
        CommandId::MoveUp => {
            t("Puts the selected block, lane or parallel section before the previous one.")
        }
        CommandId::MoveDown => {
            t("Puts the selected block, lane or parallel section after the next one.")
        }
        CommandId::Duplicate => t(
            "Copies the selected block or lane into a new lane, so that both play at the same time.",
        ),
        CommandId::Bypass => t(
            "Turns the selected block, lane or parallel section off, or back on. A block that is off lets the sound through unchanged.",
        ),
        CommandId::Delete => t(
            "Deletes the selected block, lane or parallel section, with everything in it. Undo brings it back.",
        ),
        CommandId::Undo => t("Undoes the last change to the chain or its settings."),
        CommandId::Redo => t("Redoes the last change you undid."),
        CommandId::Copy => t(
            "Copies the selected block, lane or parallel section, so you can paste it elsewhere, even in another tab.",
        ),
        CommandId::Cut => t(
            "Removes the selected block, lane or parallel section, so you can paste it elsewhere, even in another tab.",
        ),
        CommandId::Paste => t(
            "Pastes the copied item after the selection, or inside the selected lane. To paste a lane, first select the lane it should follow.",
        ),
        CommandId::AudioSettings => format!(
            "{} {}",
            t(
                "Sets up your audio interface: the input of the guitar, the output, the latency and the maximum input level.",
            ),
            crate::audio::devices::instance_settings()
        ),
        CommandId::AudioToggle => t("Starts or stops the sound. If it was muted, brings it back."),
        CommandId::Tuner => t(
            "Opens the tuner and starts the sound. The tuner says each note you play and how far off it is. It also plays a reference tone that gets fuller as you get closer to the note.",
        ),
        CommandId::CheckInputLevel => t(
            "Listens while you play hard, then says whether your guitar comes in too loud, too quiet or at the right level. Escape stops the check.",
        ),
        CommandId::CheckOutputLevel => t(
            "Listens while you play hard, then says how much room the output has left before it clips, or by how much it clips. Escape stops the check.",
        ),
        CommandId::CorrectOutput => fill(
            // TRANSLATORS: {0} is the margin added, as in "1 dB".
            &t(
                "Lowers the general volume just enough for the output to stop clipping, with a margin of {0}. Then turn up your headphones or speakers to get the lost volume back.",
            ),
            &[&crate::output_level::margin_text()],
        ),
        CommandId::LoadModel => t(
            "Opens the model browser, to choose the amp or pedal the selected block plays. On a delay, the echoes go through that model.",
        ),
        CommandId::RemoveLoopModel => {
            t("Removes the NAM model that the echoes of the selected delay go through.")
        }
        CommandId::SaveBlockPreset => t(
            "Saves the settings of the selected block as a preset, to use them again in other chains. The preset also remembers its model or impulse response.",
        ),
        CommandId::LoadBlockPreset => t(
            "Gives the selected block the settings of a preset, with its model or impulse response. The preset must be for the same type of block.",
        ),
        CommandId::ResetSettings => t(
            "Puts the settings of the selected block back to their starting values. If a preset is chosen in the Preset list, its values stay.",
        ),
        CommandId::AddFromPreset => t(
            "Adds a block with the settings of a preset you choose, after the selection or inside the selected lane.",
        ),
        CommandId::OpenPresetsFolder => match platform {
            Platform::Windows => t(
                "Opens the folder of your presets in the Explorer, where you can copy, rename or delete them. Each type of block has its own folder.",
            ),
            Platform::Mac => t(
                "Opens the folder of your presets in the Finder, where you can copy, rename or delete them. Each type of block has its own folder.",
            ),
        },
        CommandId::ImpulseResponse => t(
            "Chooses the WAV file that gives the selected block the sound of a cabinet or a room. It replaces the one the block already has.",
        ),
        CommandId::RemoveImpulseResponse => t(
            "Removes the impulse response from the selected NAM block. The sound no longer goes through that cabinet or room.",
        ),
        CommandId::PanLeft => fill(
            &t("Moves the selected lane, or the lane of the selected block, {0} to the left."),
            &[&crate::parameters::pan_step_text()],
        ),
        CommandId::PanRight => fill(
            &t("Moves the selected lane, or the lane of the selected block, {0} to the right."),
            &[&crate::parameters::pan_step_text()],
        ),
        CommandId::CentrePan => {
            t("Puts the selected lane, or the lane of the selected block, back in the center.")
        }
        CommandId::MatchLanes => t(
            "Listens to you play for a few seconds, then makes the lanes of the section equally loud, so you can compare them. Escape stops the listening and changes nothing.",
        ),
        CommandId::TonicByEar => t(
            "Listens to the note you play and makes it the tonic of the selected harmonizer. Play a single note and let it ring. Escape stops the listening and changes nothing.",
        ),
        CommandId::OpenNamMeter => t(
            "Opens a window that measures the levels before and after the model of the selected NAM block. Useful when a sound is too quiet or too loud. The same command goes back and forth between that window and the main window.",
        ),
        CommandId::CompactSettings => t(
            "Puts all the settings of a block in a single control, instead of one field each. In it, Left and Right choose the setting, Up and Down change it. Use this command again to go back to the fields.",
        ),
        CommandId::AudioStatus => t(
            "Shows the latency, the levels, the load of the computer and the errors. Useful when the sound crackles or comes late. To refresh the values, close the window and open it again.",
        ),
        CommandId::EmergencyMute => t(
            "Mutes Namplivi and the plugins linked to it at once, even from another application. To bring the sound back, wait two seconds and do it again, or press F5 in Namplivi.",
        ),
        CommandId::Help => t(
            "Shows the help for where you are, then all the commands with their shortcuts. To only hear the help for where you are, press F1 once.",
        ),
        CommandId::Manual => t(
            "Opens the manual in your web browser. It explains everything Namplivi does and gives all the shortcuts.",
        ),
        CommandId::Welcome => t(
            "Shows the welcome message again: the few commands that start the sound, change the chain and give help.",
        ),
        CommandId::Language(_) => t("Switches Namplivi to this language at once."),
        CommandId::Palette => t(
            "Finds a command from a few words, without going through the menus. It also finds a block of the chain or a setting of the selected block.",
        ),
        CommandId::Journal => t(
            "Shows what has happened since Namplivi opened, even what was not announced. Useful if you missed an announcement. Enter on an event shows its full text.",
        ),
        CommandId::AnnounceClipping => t(
            "Warns you when the sound clips at the input or the output, in Namplivi and in its plugins. When this is off, the clipping of the tabs is still in the journal.",
        ),
        CommandId::DetailedJournal => t(
            "Adds technical details to the journal and to the diagnostic log. To report a problem, turn this on, then make the problem happen again.",
        ),
        CommandId::CheckForUpdate => t(
            "Checks whether there is a newer version of Namplivi. If so, you can read what is new, then choose whether to install it.",
        ),
        CommandId::About => t(
            "Shows the version of Namplivi, its license, the address of its source code and the components it uses.",
        ),
        CommandId::OpenLogFolder => match platform {
            Platform::Windows => t(
                "Opens the folder of the diagnostic log in the Explorer, with the log selected. Attach it when you report a problem.",
            ),
            Platform::Mac => t(
                "Opens the folder of the diagnostic log in the Finder, with the log selected. Attach it when you report a problem.",
            ),
        },
        CommandId::NextTab => t("Goes to the next tab. From the last tab, goes back to the first."),
        CommandId::LowerVolume => fill(
            // TRANSLATORS: {0} is the change one press makes, as in "1 dB".
            &t("Lowers the general volume by {0}. Hold the key down to keep lowering it."),
            &[&crate::parameters::volume_step_text()],
        ),
        CommandId::RaiseVolume => fill(
            // TRANSLATORS: {0} is the change one press makes, as in "1 dB".
            &t("Raises the general volume by {0}. Hold the key down to keep raising it."),
            &[&crate::parameters::volume_step_text()],
        ),
        CommandId::PreviousTab => {
            t("Goes to the previous tab. From the first tab, goes to the last.")
        }
        CommandId::GoToTab(_) => t(
            "Goes straight to this tab. The first one is the local tab, the others are those of your plugins.",
        ),
        CommandId::CloseTab => {
            t("Closes the tab of a plugin, which goes on playing. The local tab does not close.")
        }
        CommandId::Verbosity(Verbosity::Minimal) => t(
            "Announces only the essentials, such as failures, sound problems and why a command did nothing. The journal keeps everything.",
        ),
        CommandId::Verbosity(Verbosity::Normal) => t(
            "Also announces what went well, such as a model loaded, a chain saved or the sound started.",
        ),
    }
}

/// An I/O error's words for the user: without the "(os error N)" the standard library appends,
/// which only the log needs, and closed by a full stop so that the next sentence stands apart.
pub fn system_words(error: &str) -> String {
    let words = match error.rfind(" (os error ") {
        Some(at) if error.ends_with(')') => &error[..at],
        _ => error,
    }
    .trim_end();
    if words.ends_with(['.', '!', '?', '。']) {
        words.to_string()
    } else {
        format!("{words}.")
    }
}

// In a file of its own, which the build script includes too.
mod fill;
pub use fill::fill;

/// `items` one after the other, each of which may hold commas; empty without any.
pub(crate) fn list(items: impl IntoIterator<Item = String>) -> String {
    // TRANSLATORS: A list: {0} is what comes before, {1} its next item, itself with commas. Write the
    // separator of the language.
    let both = t("{0}; {1}");
    let items = items.into_iter();
    items
        .reduce(|before, item| fill(&both, &[&before, &item]))
        .unwrap_or_default()
}

/// A date in the interface's short format: the year in four digits, the month and the day in two.
pub(crate) fn short_date(year: &str, month: &str, day: &str) -> String {
    // TRANSLATORS: A date in the language's short format, without the time: {0} is the year in
    // four digits, {1} the month in two, {2} the day in two. Order them and write the separators
    // of the language.
    fill(&t("{1}/{2}/{0}"), &[year, month, day])
}

/// A menu label without its mnemonic marks, as the help and the announcements say it.
pub fn plain(label: &str) -> String {
    label
        .replace("&&", "\u{0}")
        .replace('&', "")
        .replace('\u{0}', "&")
}

/// A menu label as it reads alone: without its mnemonic marks, nor the "(&X)" that a label
/// whose script has no letter to mark carries.
pub fn without_mnemonic(text: &str) -> String {
    let mut text = text.to_string();
    if let Some(at) = text.find("(&") {
        let mark: String = text[at..].chars().take(4).collect();
        if mark.ends_with(')') {
            text.replace_range(at..at + mark.len(), "");
        }
    }
    plain(text.trim_end())
}

static LOCALE_LOCK: Mutex<()> = Mutex::new(());

/// Runs `f` with the interface in `locale`, then back in English, even if `f` panics. The locale is
/// global to the process, so tests that read translated strings, in either crate, take turns
/// through here.
pub fn with_locale<R>(locale: &str, f: impl FnOnce() -> R) -> R {
    struct BackToEnglish;
    impl Drop for BackToEnglish {
        fn drop(&mut self) {
            set_locale("en");
            guard::hold_turn(false);
        }
    }
    let _turn = LOCALE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let _restore = BackToEnglish;
    guard::hold_turn(true);
    set_locale(locale);
    f()
}

#[cfg(test)]
mod tests;
