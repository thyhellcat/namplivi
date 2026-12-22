//! The chords of the dialogs and of the system's own controls, which no command of the registry
//! carries, for the texts that name them: a text writes a chord from here or from the registry,
//! never by hand, so that a Mac reads it with Apple's names.

use crate::chord::Chord;
use crate::platform::Platform;
use crate::text::{fill, t};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogKey {
    /// Back to the previous control of a window.
    PreviousControl,
    /// The file browsers: to the folder field from anywhere in the window.
    FolderField,
    /// The file browsers: to the search field.
    Search,
    /// The file browsers: the folder read again.
    ReadAgain,
    /// TONE3000's list of tones: the selected tone into the favorites or out of them.
    Favorite,
    /// TONE3000's list of the account's downloads: the files of the selected tone deleted.
    DeleteDownload,
    /// TONE3000's tabs: to the next one, and to the previous one, from anywhere in the window.
    NextTab,
    PreviousTab,
    /// A read-only text: the selection copied. The audio status: its whole list copied.
    Copy,
}

impl DialogKey {
    /// The file browsers' own keys, answered wherever the focus is in one.
    pub const BROWSER: [DialogKey; 3] = [
        DialogKey::FolderField,
        DialogKey::Search,
        DialogKey::ReadAgain,
    ];

    /// The chord on `platform`, Ctrl standing for Command on a Mac, where the tabs keep Control.
    pub fn chord(self, platform: Platform) -> Chord {
        let text = match self {
            DialogKey::PreviousControl => "Shift+Tab",
            DialogKey::FolderField => "Ctrl+L",
            DialogKey::Search => "Ctrl+F",
            DialogKey::ReadAgain => "Ctrl+R",
            DialogKey::Favorite => "Ctrl+D",
            // The key a Mac calls Delete is the one Windows calls Backspace.
            DialogKey::DeleteDownload if platform == Platform::Mac => "Back",
            DialogKey::DeleteDownload => "Delete",
            DialogKey::NextTab if platform == Platform::Mac => "RawCtrl+Tab",
            DialogKey::PreviousTab if platform == Platform::Mac => "RawCtrl+Shift+Tab",
            DialogKey::NextTab => "Ctrl+Tab",
            DialogKey::PreviousTab => "Ctrl+Shift+Tab",
            DialogKey::Copy => "Ctrl+C",
        };
        Chord::parse(text).expect("a dialog chord")
    }

    pub fn written(self, platform: Platform) -> String {
        self.chord(platform).written(platform)
    }
}

/// The chords Namplivi itself takes on a drop-down list to open it, beside the keys that move in
/// it: F4 and Alt+Up or Down, as Windows' own lists. None on a Mac, where a list opens by the
/// system's own keys and an Option-arrow or a function key stays the system's.
pub fn list_openers(platform: Platform) -> Vec<Chord> {
    match platform {
        Platform::Windows => ["F4", "Alt+Down", "Alt+Up"]
            .into_iter()
            .map(|text| Chord::parse(text).expect("a chord"))
            .collect(),
        Platform::Mac => Vec::new(),
    }
}

/// The keys that open a drop-down list, as a text names them: F4 or Alt+Down on Windows. `None`
/// on a Mac, where a list opens by the system's own keys and Namplivi names none.
pub fn open_list(platform: Platform) -> Option<String> {
    match list_openers(platform).as_slice() {
        [f4, alt_down, ..] => Some(fill(
            &t("{0} or {1}"),
            &[&f4.written(platform), &alt_down.written(platform)],
        )),
        _ => None,
    }
}

/// The sentence that names the keys opening a drop-down list, on Windows only (`open_list`).
pub fn open_list_sentence(platform: Platform) -> Option<String> {
    open_list(platform).map(|keys| fill(&t("{0} opens the list."), &[&keys]))
}

/// The chord that closes a modeless window in front, beside Escape: Command-W on a Mac, as in its
/// other applications. `None` on Windows.
pub fn close_window(platform: Platform) -> Option<Chord> {
    match platform {
        Platform::Windows => None,
        Platform::Mac => Some(Chord::parse("Ctrl+W").expect("a chord")),
    }
}

/// Whether `chord`, the one pressed in a modeless window if it is a chord, is [`close_window`].
pub fn closes_window(chord: Option<Chord>, platform: Platform) -> bool {
    chord.is_some() && chord == close_window(platform)
}

/// `help`, a modeless window's, with the sentence that names [`close_window`], on a Mac only.
pub fn with_close_window(help: String, platform: Platform) -> String {
    match close_window(platform) {
        Some(chord) => {
            let sentence = fill(
                &t("{0} closes this window, as Escape does."),
                &[&chord.written(platform)],
            );
            format!("{help} {sentence}")
        }
        None => help,
    }
}

/// The key that reaches the menu bar, as a text names it: Alt on Windows. `None` on a Mac, where
/// the screen reader has its own.
pub fn menu_bar(platform: Platform) -> Option<String> {
    match platform {
        Platform::Windows => Some(t("Alt")),
        Platform::Mac => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::with_locale;

    #[test]
    fn a_dialog_chord_is_written_as_each_system_names_it() {
        with_locale("en", || {
            assert_eq!(DialogKey::FolderField.written(Platform::Windows), "Ctrl+L");
            assert_eq!(DialogKey::FolderField.written(Platform::Mac), "Command-L");
            assert_eq!(
                DialogKey::PreviousControl.written(Platform::Mac),
                "Shift-Tab"
            );
            assert_eq!(
                DialogKey::PreviousTab.written(Platform::Windows),
                "Ctrl+Shift+Tab"
            );
            assert_eq!(DialogKey::NextTab.written(Platform::Mac), "Control-Tab");
        });
        with_locale("fr", || {
            assert_eq!(DialogKey::Copy.written(Platform::Windows), "Ctrl+C");
            assert_eq!(DialogKey::Copy.written(Platform::Mac), "Commande + C");
            assert_eq!(
                DialogKey::PreviousControl.written(Platform::Windows),
                "Maj+Tab"
            );
        });
    }

    #[test]
    fn a_list_opens_by_f4_or_alt_down_on_windows_and_by_no_key_namplivi_names_on_a_mac() {
        with_locale("en", || {
            assert_eq!(
                open_list(Platform::Windows).as_deref(),
                Some("F4 or Alt+Down")
            );
            assert_eq!(open_list(Platform::Mac), None);
            assert_eq!(menu_bar(Platform::Windows).as_deref(), Some("Alt"));
            assert_eq!(menu_bar(Platform::Mac), None);
        });
    }

    #[test]
    fn namplivi_takes_f4_and_alt_up_or_down_on_a_windows_list_and_no_chord_on_a_mac_list() {
        let chord = |text: &str| Chord::parse(text).expect("a chord");
        assert_eq!(
            list_openers(Platform::Windows),
            vec![chord("F4"), chord("Alt+Down"), chord("Alt+Up")]
        );
        assert_eq!(list_openers(Platform::Mac), Vec::<Chord>::new());
    }

    #[test]
    fn a_modeless_window_names_command_w_on_a_mac_and_nothing_on_windows() {
        with_locale("en", || {
            let help = |platform| with_close_window("F1 explains.".to_string(), platform);
            assert_eq!(
                help(Platform::Mac),
                "F1 explains. Command-W closes this window, as Escape does."
            );
            assert_eq!(help(Platform::Windows), "F1 explains.");
        });
    }
}
