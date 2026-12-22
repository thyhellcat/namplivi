//! Keyboard chords: what a command is bound to, parsed from the written form the menu bar uses
//! (`"Ctrl+Shift+P"`), written for the user the way their system names keys, and which keys
//! belong to the screen reader.

use std::fmt;

use crate::platform::Platform;
use crate::text::{fill, sign_name, t};

/// A key that can end a chord.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// `'A'` to `'Z'` or `'0'` to `'9'`, upper case, or a printable ASCII sign other than `+`.
    Char(char),
    /// F1 to F24.
    F(u8),
    Up,
    Down,
    Left,
    Right,
    Space,
    Enter,
    Escape,
    Tab,
    /// The key that deletes forward: Delete on Windows, Forward Delete on a Mac.
    Delete,
    /// The key that deletes backward: Backspace on Windows, the Mac's Delete key.
    Back,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    CapsLock,
    /// A key recognised by its place on the keyboard, whatever the layout makes it type.
    Placed(PlacedKey),
    /// Any key of the numeric keypad, digits and operators alike.
    Numpad,
}

/// A key recognised by its place on the keyboard, so that it is the same key on every layout. Each
/// is named after the sign an American layout gives it; the user is told the sign the layout in use
/// gives it ([`placed_key_name`]).
///
/// A new one joins [`PlacedKey::ALL`] with its place on each system, in the match of each method.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlacedKey {
    /// The first key to the right of P: `^` on a Belgian or French layout, a dead key there.
    LeftBracket,
    /// The second key to the right of P: `$` on a Belgian or French layout.
    RightBracket,
    /// Below `]` on an ISO keyboard, at the end of the row of L, or above Enter on an American one:
    /// `µ` on a Belgian layout, `*` on a French one.
    Backslash,
    /// To the left of the key below `]`, the first to the right of M on a Belgian or French layout:
    /// `ù` there.
    Apostrophe,
}

impl PlacedKey {
    pub const ALL: [PlacedKey; 4] = [
        PlacedKey::LeftBracket,
        PlacedKey::RightBracket,
        PlacedKey::Backslash,
        PlacedKey::Apostrophe,
    ];

    /// The sign it types alone on an American layout: what names it when the layout in use cannot
    /// be read.
    pub fn american_sign(self) -> char {
        match self {
            PlacedKey::LeftBracket => '[',
            PlacedKey::RightBracket => ']',
            PlacedKey::Backslash => '\\',
            PlacedKey::Apostrophe => '\'',
        }
    }

    /// The scan code Windows gives its place.
    pub fn windows_scan_code(self) -> u32 {
        match self {
            PlacedKey::LeftBracket => 0x1A,
            PlacedKey::RightBracket => 0x1B,
            PlacedKey::Backslash => 0x2B,
            PlacedKey::Apostrophe => 0x28,
        }
    }

    /// The virtual key code macOS gives its place (`kVK_ANSI_LeftBracket` and the others), the same
    /// on an ISO keyboard, where the backslash's place is beside Return.
    pub fn mac_key_code(self) -> u16 {
        match self {
            PlacedKey::LeftBracket => 33,
            PlacedKey::RightBracket => 30,
            PlacedKey::Backslash => 42,
            PlacedKey::Apostrophe => 39,
        }
    }

    /// Its written form in a chord, which no menu holds.
    fn written(self) -> &'static str {
        match self {
            PlacedKey::LeftBracket => "LeftBracketPlace",
            PlacedKey::RightBracket => "RightBracketPlace",
            PlacedKey::Backslash => "BackslashPlace",
            PlacedKey::Apostrophe => "ApostrophePlace",
        }
    }
}

/// What the keyboard layout in use says of a key, read from the system by the application.
pub trait KeyboardLayout: Send + Sync {
    /// The sign `key` types alone in the layout in use, a dead key's own; `None` when the layout
    /// cannot be read.
    fn sign(&self, key: PlacedKey) -> Option<char>;
}

static LAYOUT: std::sync::RwLock<Option<Box<dyn KeyboardLayout>>> = std::sync::RwLock::new(None);

thread_local! {
    static LAYOUT_HERE: std::cell::RefCell<Option<Box<dyn KeyboardLayout>>> =
        const { std::cell::RefCell::new(None) };
}

/// Reads the layout in use through `layout` from now on, each time a key's name is written: a
/// layout changed while the application runs is followed by the next text written.
pub fn use_layout(layout: Box<dyn KeyboardLayout>) {
    *LAYOUT.write().unwrap_or_else(|p| p.into_inner()) = Some(layout);
}

/// Runs `f` with `layout` as the layout in use, on this thread only.
pub fn with_layout<R>(layout: Box<dyn KeyboardLayout>, f: impl FnOnce() -> R) -> R {
    struct Back(Option<Box<dyn KeyboardLayout>>);
    impl Drop for Back {
        fn drop(&mut self) {
            let before = self.0.take();
            LAYOUT_HERE.with_borrow_mut(|here| *here = before);
        }
    }
    let _back = Back(LAYOUT_HERE.with_borrow_mut(|here| here.replace(layout)));
    f()
}

/// The name the user is told for `key`: that of the sign the layout in use gives it, or of the
/// American layout's sign when the layout cannot be read.
pub fn placed_key_name(key: PlacedKey) -> String {
    let sign = LAYOUT_HERE
        .with_borrow(|here| here.as_deref().map(|layout| layout.sign(key)))
        .unwrap_or_else(|| {
            let layout = LAYOUT.read().unwrap_or_else(|p| p.into_inner());
            layout.as_deref().and_then(|layout| layout.sign(key))
        });
    sign_name(sign.unwrap_or(key.american_sign()))
}

/// One chord: modifiers plus a key. `Ctrl` alone is not a chord, so it cannot be written.
///
/// `ctrl` is the modifier wxWidgets calls Ctrl: Ctrl on Windows, Command on a Mac. `mac_control`
/// is the Mac's physical Control key, which wxWidgets calls RawCtrl; Windows has no such
/// separate key, and its registry refuses it. `alt` is Alt on Windows, Option on a Mac.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chord {
    pub ctrl: bool,
    pub mac_control: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: Key,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChordError {
    Empty,
    UnknownKey(String),
    /// Modifiers only, such as `"Ctrl"`, or a modifier written twice.
    NoKey(String),
}

impl Chord {
    /// Parses `"RawCtrl+Ctrl+Alt+Shift+Key"`; the modifiers may come in any order, case does not
    /// matter.
    pub fn parse(text: &str) -> Result<Self, ChordError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(ChordError::Empty);
        }
        let parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let (last, modifiers) = parts.split_last().expect("split yields at least one part");
        let mut chord = Chord {
            ctrl: false,
            mac_control: false,
            alt: false,
            shift: false,
            key: Key::Space,
        };
        for modifier in modifiers {
            let flag = match modifier.to_ascii_uppercase().as_str() {
                "CTRL" => &mut chord.ctrl,
                "RAWCTRL" => &mut chord.mac_control,
                "ALT" => &mut chord.alt,
                "SHIFT" => &mut chord.shift,
                _ => return Err(ChordError::UnknownKey((*modifier).to_string())),
            };
            if *flag {
                return Err(ChordError::NoKey(text.to_string()));
            }
            *flag = true;
        }
        chord.key = parse_key(last).ok_or_else(|| match last.to_ascii_uppercase().as_str() {
            "CTRL" | "RAWCTRL" | "ALT" | "SHIFT" => ChordError::NoKey(text.to_string()),
            _ => ChordError::UnknownKey((*last).to_string()),
        })?;
        Ok(chord)
    }

    /// Whether the chord takes a key the screen reader needs: Insert, Caps Lock or the keypad.
    pub fn is_reserved_for_screen_reader(&self) -> bool {
        matches!(self.key, Key::Insert | Key::CapsLock | Key::Numpad)
    }

    /// The written form wxWidgets parses after the tab of a menu label, always in English.
    pub fn accelerator(&self) -> String {
        self.accelerator_with_raw_control()
    }

    /// The form spoken and shown to the user on `platform`, with the key names of the interface's
    /// language: `Ctrl+Shift+Z` on Windows; on a Mac, Apple's names in Apple's order (Control,
    /// Option, Shift, Command), joined as the language joins them: `Shift-Command-Z`.
    pub fn written(&self, platform: Platform) -> String {
        match platform {
            Platform::Windows => self.compose(spoken_name),
            Platform::Mac => self.mac_written(),
        }
    }

    fn mac_written(&self) -> String {
        let mut parts: Vec<String> = [
            (self.mac_control, "Control"),
            (self.alt, "Option"),
            (self.shift, "Shift"),
            (self.ctrl, "Command"),
        ]
        .into_iter()
        .filter(|(held, _)| *held)
        .map(|(_, modifier)| mac_modifier_name(modifier))
        .collect();
        parts.push(mac_key_name(self.key));
        // TRANSLATORS: Joins the keys of a Mac shortcut, as Apple writes them in this language:
        // "Shift-Command-Z" in English, "Maj + Commande + Z" in French.
        let join = t("{0}-{1}");
        let mut parts = parts.into_iter();
        let first = parts.next().expect("a chord has a key");
        parts.fold(first, |text, part| fill(&join, &[&text, &part]))
    }

    fn compose(&self, name: impl Fn(Part) -> String) -> String {
        let mut text = String::new();
        for (held, modifier) in [
            (self.ctrl || self.mac_control, Part::Ctrl),
            (self.alt, Part::Alt),
            (self.shift, Part::Shift),
        ] {
            if held {
                text.push_str(&name(modifier));
                text.push('+');
            }
        }
        match self.key {
            Key::Char(c) => text.push(c),
            Key::F(n) => text.push_str(&format!("F{n}")),
            key => text.push_str(&name(Part::Key(key))),
        }
        text
    }

    /// The written form wxWidgets parses after the tab of a menu label, the Mac's Control key
    /// included, which a Windows chord never holds.
    fn accelerator_with_raw_control(&self) -> String {
        if self.mac_control {
            let rest = Chord {
                mac_control: false,
                ..*self
            };
            format!("RawCtrl+{}", rest.compose(english_name))
        } else {
            self.compose(english_name)
        }
    }
}

/// The name Apple gives a modifier, `"Control"`, `"Option"`, `"Shift"` or `"Command"`, in the
/// interface's language.
fn mac_modifier_name(modifier: &str) -> String {
    match modifier {
        "Control" => t("Control"),
        "Option" => t("Option"),
        "Shift" => t("Shift"),
        _ => t("Command"),
    }
}

/// The name Apple gives a key, in the interface's language. Where Apple's English name is the
/// one Windows uses, the string is shared.
fn mac_key_name(key: Key) -> String {
    match key {
        Key::Char(',') => t("Comma"),
        Key::Char('[') => t("Left Bracket"),
        Key::Char(']') => t("Right Bracket"),
        Key::Char(c) => c.to_string(),
        Key::F(n) => format!("F{n}"),
        Key::Up => t("Up Arrow"),
        Key::Down => t("Down Arrow"),
        Key::Left => t("Left Arrow"),
        Key::Right => t("Right Arrow"),
        Key::Space => t("Space bar"),
        Key::Enter => t("Return"),
        Key::Delete => t("Forward Delete"),
        // The key Windows calls Backspace is labelled Delete on a Mac.
        Key::Back => t("Delete"),
        key => spoken_name(Part::Key(key)),
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.accelerator())
    }
}

fn parse_key(text: &str) -> Option<Key> {
    let upper = text.to_ascii_uppercase();
    let mut chars = upper.chars();
    if let (Some(c), None) = (chars.next(), chars.next())
        && (c.is_ascii_alphanumeric() || (c.is_ascii_punctuation() && c != '+'))
    {
        return Some(Key::Char(c));
    }
    if let Some(n) = upper.strip_prefix('F').and_then(|n| n.parse::<u8>().ok())
        && (1..=24).contains(&n)
    {
        return Some(Key::F(n));
    }
    if let Some(key) = PlacedKey::ALL
        .into_iter()
        .find(|key| key.written().eq_ignore_ascii_case(text))
    {
        return Some(Key::Placed(key));
    }
    Some(match upper.as_str() {
        "UP" => Key::Up,
        "DOWN" => Key::Down,
        "LEFT" => Key::Left,
        "RIGHT" => Key::Right,
        "SPACE" => Key::Space,
        "ENTER" | "RETURN" => Key::Enter,
        "ESCAPE" | "ESC" => Key::Escape,
        "TAB" => Key::Tab,
        "DELETE" | "DEL" => Key::Delete,
        "BACK" | "BACKSPACE" => Key::Back,
        "HOME" => Key::Home,
        "END" => Key::End,
        "PAGEUP" | "PGUP" => Key::PageUp,
        "PAGEDOWN" | "PGDN" => Key::PageDown,
        "INSERT" | "INS" => Key::Insert,
        "CAPSLOCK" | "CAPITAL" => Key::CapsLock,
        _ if upper.starts_with("NUM") || upper.starts_with("KP_") => Key::Numpad,
        "MULTIPLY" | "DIVIDE" | "ADD" | "SUBTRACT" | "DECIMAL" | "SEPARATOR" => Key::Numpad,
        _ => return None,
    })
}

/// A modifier or a named key, as a chord writes it.
#[derive(Clone, Copy)]
enum Part {
    Ctrl,
    Alt,
    Shift,
    Key(Key),
}

/// The names wxWidgets understands in a menu label. `CapsLock` and `Numpad` are not among
/// them: the command registry refuses those keys, which the screen reader needs.
fn english_name(part: Part) -> String {
    match part {
        Part::Ctrl => "Ctrl",
        Part::Alt => "Alt",
        Part::Shift => "Shift",
        Part::Key(Key::Up) => "Up",
        Part::Key(Key::Down) => "Down",
        Part::Key(Key::Left) => "Left",
        Part::Key(Key::Right) => "Right",
        Part::Key(Key::Space) => "Space",
        Part::Key(Key::Enter) => "Enter",
        Part::Key(Key::Escape) => "Escape",
        Part::Key(Key::Tab) => "Tab",
        Part::Key(Key::Delete) => "Delete",
        Part::Key(Key::Back) => "Back",
        Part::Key(Key::Home) => "Home",
        Part::Key(Key::End) => "End",
        Part::Key(Key::PageUp) => "PageUp",
        Part::Key(Key::PageDown) => "PageDown",
        Part::Key(Key::Insert) => "Insert",
        Part::Key(Key::CapsLock) => "CapsLock",
        Part::Key(Key::Numpad) => "Numpad",
        // No menu holds them: wxWidgets knows no key by its place.
        Part::Key(Key::Placed(key)) => key.written(),
        Part::Key(Key::Char(_) | Key::F(_)) => unreachable!("written without a name"),
    }
    .to_string()
}

/// Declares [`NAMED_KEYS`] from one list, beside a match that must cover every [`Key`] with that
/// list and the keys written without a name: a new key fails to compile until it joins one or the
/// other.
macro_rules! named_keys {
    ($($key:ident),+ $(,)?) => {
        /// The keys a chord writes by name.
        const NAMED_KEYS: &[Key] = &[$(Key::$key),+];

        const _: fn(Key) = |key| match key {
            $(Key::$key)|+ => {}
            Key::Char(_) | Key::F(_) | Key::Placed(_) => {}
        };
    };
}

named_keys!(
    Up, Down, Left, Right, Space, Enter, Escape, Tab, Delete, Back, Home, End, PageUp, PageDown,
    Insert, CapsLock, Numpad,
);

/// Each name wxWidgets writes in a menu item's accelerator text, as the msgid it translates under
/// the context `"keyboard key"` of its catalogue `wxstd`, paired with the name a chord writes for
/// the same modifier or key in the interface's language. wxWidgets rewrites the text after a menu
/// label's tab with these translations; the build script gives them Namplivi's names, so that the
/// menu writes a chord as [`Chord::written`] does.
///
/// Two cases still differ, and the test of the running application that reads every menu label
/// fails as soon as a menu shortcut meets either. wxWidgets writes the modifiers in the order Ctrl,
/// Shift, Alt, where a chord writes Ctrl, Alt, Shift, so a chord holding both Alt and Shift reads
/// otherwise in the menu. In English no catalogue is staged, so the menu keeps wxWidgets' English
/// names: `Esc` where a chord writes `Escape`.
pub fn wx_key_names() -> Vec<(&'static str, String)> {
    [Part::Ctrl, Part::Alt, Part::Shift]
        .into_iter()
        .chain(NAMED_KEYS.iter().copied().map(Part::Key))
        .filter_map(|part| Some((wx_name(part)?, spoken_name(part))))
        .collect()
}

/// The name wxWidgets writes for a key code: the first entry of its key table for that code, its
/// display name when it has one. Not always the name a chord writes in English: `Esc`, not
/// `Escape`. The keypad has one name per key and none for them all.
fn wx_name(part: Part) -> Option<&'static str> {
    Some(match part {
        Part::Ctrl => "Ctrl",
        Part::Alt => "Alt",
        Part::Shift => "Shift",
        Part::Key(Key::Up) => "Up",
        Part::Key(Key::Down) => "Down",
        Part::Key(Key::Left) => "Left",
        Part::Key(Key::Right) => "Right",
        Part::Key(Key::Space) => "Space",
        Part::Key(Key::Enter) => "Enter",
        Part::Key(Key::Escape) => "Esc",
        Part::Key(Key::Tab) => "Tab",
        Part::Key(Key::Delete) => "Delete",
        Part::Key(Key::Back) => "Back",
        Part::Key(Key::Home) => "Home",
        Part::Key(Key::End) => "End",
        Part::Key(Key::PageUp) => "Page Up",
        Part::Key(Key::PageDown) => "Page Down",
        Part::Key(Key::Insert) => "Insert",
        Part::Key(Key::CapsLock) => "Capital",
        Part::Key(Key::Numpad | Key::Placed(_) | Key::Char(_) | Key::F(_)) => {
            return None;
        }
    })
}

fn spoken_name(part: Part) -> String {
    match part {
        Part::Ctrl => t("Ctrl"),
        Part::Alt => t("Alt"),
        Part::Shift => t("Shift"),
        Part::Key(Key::Up) => t("Up"),
        Part::Key(Key::Down) => t("Down"),
        Part::Key(Key::Left) => t("Left"),
        Part::Key(Key::Right) => t("Right"),
        Part::Key(Key::Space) => t("Space"),
        Part::Key(Key::Enter) => t("Enter"),
        Part::Key(Key::Escape) => t("Escape"),
        Part::Key(Key::Tab) => t("Tab"),
        Part::Key(Key::Delete) => t("Delete"),
        Part::Key(Key::Back) => t("Backspace"),
        Part::Key(Key::Home) => t("Home"),
        Part::Key(Key::End) => t("End"),
        Part::Key(Key::PageUp) => t("Page Up"),
        Part::Key(Key::PageDown) => t("Page Down"),
        Part::Key(Key::Insert) => t("Insert"),
        Part::Key(Key::CapsLock) => t("Caps Lock"),
        Part::Key(Key::Numpad) => t("numeric keypad"),
        Part::Key(Key::Placed(key)) => placed_key_name(key),
        Part::Key(Key::Char(_) | Key::F(_)) => unreachable!("written without a name"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chord(text: &str) -> Chord {
        Chord::parse(text).unwrap()
    }

    #[test]
    fn parses_modifiers_in_any_order_and_any_case() {
        assert_eq!(chord("Ctrl+Shift+P"), chord("shift+CTRL+p"));
        assert_eq!(
            chord("Ctrl+Shift+P"),
            Chord {
                ctrl: true,
                mac_control: false,
                alt: false,
                shift: true,
                key: Key::Char('P')
            }
        );
        assert_eq!(chord("F1").key, Key::F(1));
        assert_eq!(chord("Alt+Up").key, Key::Up);
    }

    #[test]
    fn ctrl_alone_is_not_a_chord() {
        assert_eq!(Chord::parse("Ctrl"), Err(ChordError::NoKey("Ctrl".into())));
        assert_eq!(
            Chord::parse("Ctrl+Ctrl+A"),
            Err(ChordError::NoKey("Ctrl+Ctrl+A".into()))
        );
        assert_eq!(Chord::parse(""), Err(ChordError::Empty));
        assert!(matches!(
            Chord::parse("Ctrl+Banana"),
            Err(ChordError::UnknownKey(_))
        ));
    }

    #[test]
    fn insert_caps_lock_and_the_keypad_belong_to_the_screen_reader() {
        for text in [
            "Insert",
            "Ctrl+Insert",
            "CapsLock",
            "Shift+CapsLock",
            "Numpad5",
            "NumLock",
            "Ctrl+Add",
            "Multiply",
        ] {
            assert!(chord(text).is_reserved_for_screen_reader(), "{text}");
        }
        for text in ["Ctrl+N", "F1", "Alt+Up", "Delete", "Ctrl+Space"] {
            assert!(!chord(text).is_reserved_for_screen_reader(), "{text}");
        }
    }

    #[test]
    fn the_accelerator_is_english_and_the_written_form_follows_the_language() {
        crate::text::with_locale("fr", || {
            assert_eq!(chord("shift+ctrl+p").accelerator(), "Ctrl+Shift+P");
            assert_eq!(
                chord("Ctrl+Shift+P").written(Platform::Windows),
                "Ctrl+Maj+P"
            );
            assert_eq!(chord("Alt+Up").written(Platform::Windows), "Alt+Haut");
            assert_eq!(chord("F12").accelerator(), "F12");
        });
        crate::text::with_locale("en", || {
            assert_eq!(
                chord("Ctrl+Shift+P").written(Platform::Windows),
                "Ctrl+Shift+P"
            )
        });
    }

    #[test]
    fn the_macs_control_key_is_a_modifier_of_its_own() {
        let control_m = chord("RawCtrl+M");
        assert!(control_m.mac_control && !control_m.ctrl);
        assert_ne!(control_m, chord("Ctrl+M"));
        assert_eq!(control_m.accelerator(), "RawCtrl+M");
        assert_eq!(
            chord("rawctrl+shift+space").accelerator(),
            "RawCtrl+Shift+Space"
        );
        assert_eq!(
            Chord::parse("RawCtrl"),
            Err(ChordError::NoKey("RawCtrl".into()))
        );
    }

    #[test]
    fn the_macs_keys_and_signs_can_end_a_chord() {
        assert_eq!(chord("Ctrl+Back").key, Key::Back);
        assert_eq!(chord("Ctrl+,").key, Key::Char(','));
        assert_eq!(chord("Ctrl+Shift+]").key, Key::Char(']'));
        assert_eq!(chord("Ctrl+Shift+[").accelerator(), "Ctrl+Shift+[");
        assert_eq!(chord("Back").accelerator(), "Back");
    }

    #[test]
    fn on_a_mac_a_chord_is_written_as_apple_writes_it() {
        let cases = [
            ("Ctrl+Shift+Z", "Shift-Command-Z", "Maj + Commande + Z"),
            ("RawCtrl+M", "Control-M", "Contrôle + M"),
            (
                "RawCtrl+Shift+Space",
                "Control-Shift-Space bar",
                "Contrôle + Maj + Barre d’espace",
            ),
            ("Alt+Up", "Option-Up Arrow", "Option + Flèche vers le haut"),
            ("Ctrl+,", "Command-Comma", "Commande + Virgule"),
            (
                "Ctrl+Shift+]",
                "Shift-Command-Right Bracket",
                "Maj + Commande + Crochet fermant",
            ),
            ("Back", "Delete", "Suppr"),
            ("Ctrl+Back", "Command-Delete", "Commande + Suppr"),
            ("Delete", "Forward Delete", "Suppression avant"),
            (
                "RawCtrl+Shift+Tab",
                "Control-Shift-Tab",
                "Contrôle + Maj + Tab",
            ),
            (
                "Ctrl+Shift+Home",
                "Shift-Command-Home",
                "Maj + Commande + Origine",
            ),
            ("F5", "F5", "F5"),
            ("Enter", "Return", "Retour"),
        ];
        for (text, english, french) in cases {
            let chord = chord(text);
            crate::text::with_locale("en", || {
                assert_eq!(chord.written(Platform::Mac), english, "{text}")
            });
            crate::text::with_locale("fr", || {
                assert_eq!(chord.written(Platform::Mac), french, "{text}")
            });
        }
    }

    /// A layout as the system would give it: the sign of each placed key, `None` when unreadable.
    struct Given(Option<[char; 4]>);

    impl KeyboardLayout for Given {
        fn sign(&self, key: PlacedKey) -> Option<char> {
            let at = PlacedKey::ALL.iter().position(|k| *k == key)?;
            Some(self.0?[at])
        }
    }

    fn names_on(signs: Option<[char; 4]>, locale: &str) -> Vec<String> {
        with_layout(Box::new(Given(signs)), || {
            crate::text::with_locale(locale, || {
                PlacedKey::ALL
                    .into_iter()
                    .map(|key| chord(key.written()).written(Platform::Windows))
                    .collect()
            })
        })
    }

    #[test]
    fn a_placed_key_is_named_after_the_sign_the_layout_in_use_gives_it() {
        let cases = [
            (
                ['^', '$', 'µ', 'ù'],
                ["accent circonflexe", "dollar", "symbole micro", "ù"],
            ),
            (
                ['^', '$', '`', 'ù'],
                ["accent circonflexe", "dollar", "accent grave", "ù"],
            ),
            (
                ['^', '$', '*', 'ù'],
                ["accent circonflexe", "dollar", "astérisque", "ù"],
            ),
            (
                ['ü', '+', '#', 'ä'],
                ["ü", "signe plus", "symbole dièse", "ä"],
            ),
            (
                ['[', ']', '\\', '\''],
                [
                    "crochet ouvrant",
                    "crochet fermant",
                    "antislash",
                    "apostrophe dactylographique",
                ],
            ),
        ];
        for (signs, names) in cases {
            assert_eq!(names_on(Some(signs), "fr"), names, "{signs:?}");
        }
        // On a Mac too, inside Apple's form of a chord.
        let on_a_mac = with_layout(Box::new(Given(Some(['^', '$', 'µ', 'ù']))), || {
            crate::text::with_locale("fr", || chord("BackslashPlace").written(Platform::Mac))
        });
        assert_eq!(on_a_mac, "symbole micro");
    }

    #[test]
    fn an_unreadable_layout_names_the_american_signs_and_a_sign_without_a_name_is_itself() {
        assert_eq!(
            names_on(None, "en"),
            [
                "open square bracket",
                "close square bracket",
                "backslash",
                "typewriter apostrophe"
            ]
        );
        assert_eq!(
            names_on(Some(['º', '"', '(', 'ç']), "en"),
            ["º", "\"", "(", "ç"]
        );
    }

    #[test]
    fn a_placed_keys_name_follows_the_language_of_the_interface() {
        for (locale, names) in [
            ("de", ["Zirkumflex", "Dollar", "Mikro-Zeichen", "ù"]),
            ("en", ["circumflex accent", "dollar", "micro sign", "ù"]),
            (
                "es",
                ["acento circunflejo", "dólar", "símbolo de micro", "ù"],
            ),
            ("fr", ["accent circonflexe", "dollar", "symbole micro", "ù"]),
            (
                "it",
                [
                    "accento circonflesso",
                    "simbolo del dollaro",
                    "simbolo del micron",
                    "ù",
                ],
            ),
            ("ja", ["サーカムフレックス", "ドル", "マイクロ記号", "ù"]),
            ("pt_BR", ["acento circunflexo", "dólar", "sinal micro", "ù"]),
        ] {
            assert_eq!(
                names_on(Some(['^', '$', 'µ', 'ù']), locale),
                names,
                "{locale}"
            );
        }
    }

    #[test]
    fn a_mac_chord_never_says_ctrl_nor_alt() {
        for text in ["Ctrl+Alt+Shift+A", "RawCtrl+Alt+F2", "Ctrl+Tab"] {
            for locale in ["en", "fr"] {
                let written =
                    crate::text::with_locale(locale, || chord(text).written(Platform::Mac));
                assert!(
                    !written.contains("Ctrl") && !written.contains("Alt"),
                    "{written}"
                );
            }
        }
    }
}
