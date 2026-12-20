//! The dialog's drop-down lists, the list, the type, the architecture and the search's order: each
//! shows the value in force, and nothing the user does in the list changes it. An arrow, Page Up
//! or Down, Home, End, Enter, Space, and on Windows F4 or Alt+Up or Down, opens a menu of every
//! value, the one in force checked; its arrows move without changing anything, Enter chooses, Escape closes it.
//! Each value chosen asks TONE3000 for its list: one key, one request, never one per arrow.
//!
//! On a Mac the menu is the drop-down list's own, which VO-Space opens too: whatever opened it, the
//! value chosen comes as the list's change of selection.

use std::cell::Cell;
use std::rc::Rc;

use namplivi_core::chord::{Chord, Key};
use namplivi_core::dialog_keys;
use namplivi_core::log::LogKind;
use namplivi_core::platform::Platform;
use wxdragon::prelude::*;

use crate::app_log;
use crate::platform;
#[cfg(not(target_os = "macos"))]
use crate::platform::{MenuSeen, MenuWatch};

/// The menu's first item id, one per value after it: below wxWidgets' own ids and the commands',
/// and its events stop at the list, so no other menu handler sees them.
#[cfg(not(target_os = "macos"))]
const FIRST_ITEM: i32 = 1000;

thread_local! {
    /// Whether the last menu's loop took an Enter: its release then comes to the list, after the
    /// menu, and must not open it again.
    static ENTER_IN_MENU: Cell<bool> = const { Cell::new(false) };
}

/// What a key does on one of the lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ListKey {
    /// Opens the menu of its values.
    OpenMenu,
    /// Does nothing: the list would otherwise change by itself (a letter that picks a value).
    Swallow,
    /// Goes on as anywhere else: Tab, Escape, F1, a chord.
    Pass,
}

/// What `code` does on the list, with its modifiers, on `platform`. Every key that would change a
/// list's value opens the menu instead, and so do the chords that open the system's own lists
/// where Namplivi takes them (`dialog_keys::list_openers`).
pub(super) fn list_key(code: i32, ctrl: bool, alt: bool, platform: Platform) -> ListKey {
    let opener = match code {
        WXK_F4 => Some(Key::F(4)),
        WXK_UP | WXK_NUMPAD_UP => Some(Key::Up),
        WXK_DOWN | WXK_NUMPAD_DOWN => Some(Key::Down),
        _ => None,
    }
    .map(|key| Chord {
        ctrl,
        mac_control: false,
        alt,
        shift: false,
        key,
    });
    if opener.is_some_and(|chord| dialog_keys::list_openers(platform).contains(&chord)) {
        return ListKey::OpenMenu;
    }
    let moves = matches!(
        code,
        WXK_UP
            | WXK_NUMPAD_UP
            | WXK_DOWN
            | WXK_NUMPAD_DOWN
            | WXK_LEFT
            | WXK_NUMPAD_LEFT
            | WXK_RIGHT
            | WXK_NUMPAD_RIGHT
            | WXK_PAGEUP
            | WXK_NUMPAD_PAGEUP
            | WXK_PAGEDOWN
            | WXK_NUMPAD_PAGEDOWN
            | WXK_HOME
            | WXK_NUMPAD_HOME
            | WXK_END
            | WXK_NUMPAD_END
    );
    if ctrl {
        return ListKey::Pass;
    }
    if alt {
        return ListKey::Pass;
    }
    if moves
        || matches!(
            code,
            WXK_RETURN | WXK_NUMPAD_ENTER | WXK_SPACE | WXK_NUMPAD_SPACE
        )
    {
        return ListKey::OpenMenu;
    }
    let typed = (code > i32::from(b' ') && code < WXK_START && code != WXK_DELETE)
        || (WXK_NUMPAD0..=WXK_NUMPAD9).contains(&code);
    if typed {
        ListKey::Swallow
    } else {
        ListKey::Pass
    }
}

/// A value as a menu item shows it: an `&` in a label is no access letter.
#[cfg(not(target_os = "macos"))]
pub(super) fn item_text(value: &str) -> String {
    value.replace('&', "&&")
}

fn is_enter(code: i32) -> bool {
    code == WXK_RETURN || code == WXK_NUMPAD_ENTER
}

/// The keys, the mouse and the selection of `list`, which `name` names in the log: the list never
/// changes by itself. Its menu offers `values`, the one at the place `in_force` gives checked;
/// `closed` gets the place of the value chosen, or none.
pub(super) fn bind(
    list: Choice,
    name: String,
    values: impl Fn() -> Vec<String> + 'static,
    in_force: impl Fn() -> usize + 'static,
    closed: impl Fn(Option<usize>) + 'static,
) {
    let in_force = Rc::new(in_force);
    let name: Rc<str> = name.into();
    #[cfg(not(target_os = "macos"))]
    let open: Rc<dyn Fn()> = {
        let in_force = in_force.clone();
        Rc::new(move || closed(open(&list, &name, &values(), in_force())))
    };
    #[cfg(target_os = "macos")]
    let open: Rc<dyn Fn()> = {
        platform::say_the_choice_once(list.get_handle());
        let (in_force, name) = (in_force.clone(), name.clone());
        Rc::new(move || {
            if !values().is_empty() {
                let in_force = in_force();
                app_log::write(
                    LogKind::Event,
                    &format!("TONE3000 menu {name} opened on {in_force}"),
                );
                platform::press_drop_down(list.get_handle());
            }
        })
    };
    // The panel's keyboard navigation may take Enter's key-down, and the menu takes the key-down
    // of the Enter that chooses: the list answers Enter's release, unless its press happened
    // elsewhere, before the focus arrived or in the menu.
    let enter_elsewhere = Rc::new(Cell::new(false));
    list.on_set_focus({
        let enter_elsewhere = enter_elsewhere.clone();
        move |event| {
            enter_elsewhere.set(get_key_state(WXK_RETURN));
            event.skip(true);
        }
    });
    list.on_key_down({
        let (open, enter_elsewhere) = (open.clone(), enter_elsewhere.clone());
        move |event| {
            let WindowEventData::Keyboard(key) = &event else {
                return;
            };
            let raw = &key.event;
            let Some(code) = raw.get_key_code() else {
                event.skip(true);
                return;
            };
            let (ctrl, alt) = (raw.control_down(), raw.alt_down());
            match list_key(code, ctrl, alt, platform::current()) {
                ListKey::OpenMenu if is_enter(code) => {
                    // Opened on its release; its own press is this one.
                    enter_elsewhere.set(false);
                    event.skip(false);
                }
                ListKey::OpenMenu => {
                    event.skip(false);
                    open();
                    enter_elsewhere.set(ENTER_IN_MENU.get());
                }
                ListKey::Swallow => event.skip(false),
                ListKey::Pass => event.skip(true),
            }
        }
    });
    list.on_key_up({
        let (open, enter_elsewhere) = (open.clone(), enter_elsewhere.clone());
        move |event| {
            if let WindowEventData::Keyboard(key) = &event
                && key.get_key_code().is_some_and(is_enter)
                && !key.event.control_down()
                && !key.event.alt_down()
            {
                event.skip(false);
                if !enter_elsewhere.replace(false) {
                    open();
                    enter_elsewhere.set(ENTER_IN_MENU.get());
                }
                return;
            }
            event.skip(true);
        }
    });
    // The character a key typed would pick a value by its first letter.
    list.on_char(|event| {
        let typed = matches!(&event, WindowEventData::Keyboard(key)
        if !key.event.control_down() && !key.event.alt_down()
            && key.get_key_code().is_some_and(|code| {
                list_key(code, false, false, platform::current()) == ListKey::Swallow
            }));
        event.skip(!typed);
    });
    list.on_mouse_left_down({
        let open = open.clone();
        move |event| {
            list.set_focus();
            // A Mac's list follows the button from its press to its release by itself.
            event.skip(cfg!(target_os = "macos"));
            if cfg!(not(target_os = "macos")) {
                open();
            }
        }
    });
    list.on_mouse_wheel(|event| event.skip(false));
    #[cfg(target_os = "macos")]
    list.on_selection_changed(move |_| {
        let chosen = list.get_selection().map(|at| at as usize);
        if let Some(at) = chosen {
            app_log::write(LogKind::Event, &format!("TONE3000 menu {name} chose {at}"));
        }
        closed(chosen);
    });
    // Whatever still reaches the list's own selection is put back: the list shows the value in
    // force.
    #[cfg(not(target_os = "macos"))]
    list.on_selection_changed(move |_| {
        let at = in_force() as u32;
        if list.get_selection() != Some(at) {
            list.set_selection(at);
        }
    });
}

/// Opens the menu of `values` below `list`, the one at `in_force` checked, and gives the place of
/// the value chosen, if one was. `name` names the list in the log.
#[cfg(not(target_os = "macos"))]
fn open(list: &Choice, name: &str, values: &[String], in_force: usize) -> Option<usize> {
    if values.is_empty() {
        return None;
    }
    let mut menu = values
        .iter()
        .enumerate()
        .fold(Menu::builder(), |menu, (at, value)| {
            menu.append_check_item(FIRST_ITEM + at as i32, &item_text(value), "")
        })
        .build();
    menu.check_item(FIRST_ITEM + in_force as i32, true);
    let chosen = Rc::new(Cell::new(None));
    let took = chosen.clone();
    let shown = *list;
    let count = values.len();
    // Not skipped: no other menu handler sees these ids.
    let token = list.bind_internal(EventType::MENU, move |event| {
        took.set(Some(event.get_id()));
    });
    let below = list.client_to_screen(Point::new(0, list.get_size().height));
    app_log::write(
        LogKind::Event,
        &format!("TONE3000 menu {name} opened on {in_force}"),
    );
    // Inside the menu's own loop: Enter shows its value in the list before the menu closes, as
    // the reader reads the list then; the system chords run there, so that the emergency mute
    // stays within reach while the menu is open.
    ENTER_IN_MENU.set(false);
    let on_value = Cell::new(false);
    let watch = MenuWatch::install(move |seen| match seen {
        MenuSeen::Enter(Some(id)) => {
            ENTER_IN_MENU.set(true);
            if let Ok(at) = u32::try_from(id - FIRST_ITEM)
                && (at as usize) < count
            {
                shown.set_selection(at);
            }
        }
        MenuSeen::Enter(None) => ENTER_IN_MENU.set(true),
        MenuSeen::Message => {
            // The menu opens with the keys on no item, and a reader says only that a menu
            // opened: the keys go to the value in force, which the reader then says, checked.
            if !on_value.get() {
                on_value.set(platform::select_menu_item(in_force));
            }
            crate::run_waiting_system_chords();
        }
    });
    list.popup_menu(&mut menu, Some(below));
    // The watch ends with the menu. Where no menu is watched it has no Drop.
    #[cfg_attr(not(windows), allow(clippy::drop_non_drop))]
    drop(watch);
    list.unbind(token);
    menu.destroy_menu();
    let choice = chosen
        .get()
        .and_then(|id| usize::try_from(id - FIRST_ITEM).ok())
        .filter(|&at| at < count);
    match choice {
        Some(at) => app_log::write(LogKind::Event, &format!("TONE3000 menu {name} chose {at}")),
        None => app_log::write(LogKind::Event, &format!("TONE3000 menu {name} closed")),
    }
    choice
}

#[cfg(test)]
mod tests {
    use super::*;
    use namplivi_core::platform::Platform::{Mac, Windows};

    #[test]
    fn every_key_that_moves_a_list_opens_the_menu() {
        for code in [
            WXK_UP,
            WXK_NUMPAD_UP,
            WXK_DOWN,
            WXK_NUMPAD_DOWN,
            WXK_LEFT,
            WXK_RIGHT,
            WXK_PAGEUP,
            WXK_PAGEDOWN,
            WXK_HOME,
            WXK_END,
            WXK_RETURN,
            WXK_NUMPAD_ENTER,
            WXK_SPACE,
        ] {
            for platform in [Windows, Mac] {
                assert_eq!(
                    list_key(code, false, false, platform),
                    ListKey::OpenMenu,
                    "{code} {platform:?}"
                );
            }
        }
    }

    #[test]
    fn f4_and_alt_up_or_down_open_the_menu_on_windows_and_stay_the_systems_on_a_mac() {
        for (code, alt) in [(WXK_F4, false), (WXK_DOWN, true), (WXK_UP, true)] {
            assert_eq!(
                list_key(code, false, alt, Windows),
                ListKey::OpenMenu,
                "{code}"
            );
            assert_eq!(list_key(code, false, alt, Mac), ListKey::Pass, "{code}");
        }
    }

    #[test]
    fn a_letter_changes_nothing_and_tab_escape_and_the_chords_go_on() {
        for platform in [Windows, Mac] {
            let key = |code, ctrl, alt| list_key(code, ctrl, alt, platform);
            assert_eq!(key(i32::from(b'A'), false, false), ListKey::Swallow);
            assert_eq!(key(i32::from(b'4'), false, false), ListKey::Swallow);
            assert_eq!(key(WXK_NUMPAD4, false, false), ListKey::Swallow);
            for code in [WXK_TAB, WXK_ESCAPE, WXK_F1, WXK_F10] {
                assert_eq!(key(code, false, false), ListKey::Pass, "{code}");
            }
            assert_eq!(key(i32::from(b'Z'), true, false), ListKey::Pass);
            assert_eq!(key(i32::from(b'F'), false, true), ListKey::Pass);
            assert_eq!(key(WXK_DOWN, true, false), ListKey::Pass);
        }
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn an_ampersand_in_a_value_is_no_access_letter() {
        assert_eq!(item_text("Rock & Roll"), "Rock && Roll");
        assert_eq!(item_text("A2"), "A2");
    }
}
