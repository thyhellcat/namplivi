//! What the user does in the filters. A tab shows its list (`Lists::turn_to`). A value chosen in a list's menu asks for its list at once;
//! the gears are checked without asking for anything, until Enter; Enter in the filter asks for
//! the list.

use std::cell::RefCell;
use std::rc::Rc;

use namplivi_core::tone3000::tones::{Choices, Field};
use wxdragon::prelude::*;

use super::controls::Controls;
use super::download::Downloader;
use super::listing::{Browse, Lists};
use super::{Outcome, choice_menu};

pub(super) fn bind(
    controls: &Rc<Controls>,
    browse: &Rc<RefCell<Browse>>,
    lists: &Rc<Lists>,
    downloader: &Rc<Downloader>,
    on: &Rc<dyn Fn(&Outcome)>,
) {
    for field in Field::ALL {
        bind_choice(field, controls, browse, lists, on);
    }
    #[cfg(target_os = "macos")]
    controls.bind_tab_keys();
    controls.filters.tabs.bind({
        let lists = lists.clone();
        move |list| lists.turn_to(list)
    });
    bind_box(
        controls.filters.calibrated,
        |choices| &mut choices.calibrated,
        browse,
        lists,
        on,
    );
    bind_box(
        controls.filters.verified,
        |choices| &mut choices.verified,
        browse,
        lists,
        on,
    );
    let gears = &controls.filters.gears;
    // A gear checked or cleared is remembered, and asks for nothing until Enter. The rows that
    // follow it change unsaid: the screen reader says the one that has the focus.
    gears.bind(
        {
            let (controls, browse, on) = (controls.clone(), browse.clone(), on.clone());
            move |item| {
                let choices = {
                    let mut state = browse.borrow_mut();
                    state.choices.gears.toggle_row(item);
                    state.choices
                };
                let gears = &controls.filters.gears;
                let shown = gears.checked();
                for (at, (_, checked)) in choices.gears.rows().iter().enumerate() {
                    if shown.get(at) != Some(checked) {
                        gears.check(at, *checked);
                    }
                }
                on(&Outcome::Chose(choices));
            }
        },
        {
            let downloader = downloader.clone();
            move |code| downloader.answers(code)
        },
    );
    gears.on_enter({
        let lists = lists.clone();
        move || lists.request(None)
    });
    #[cfg(target_os = "macos")]
    gears.on_space_toggled({
        let on = on.clone();
        move |checked| on(&Outcome::CheckState(checked))
    });
    controls.filters.filter.on_text_enter({
        let lists = lists.clone();
        move |event| {
            event.skip(false);
            lists.request(None);
        }
    });
}

/// A box checked or cleared, which `choice` gives in the choices, is remembered and the list asked
/// for at once; without a session it is not taken, as a value of a list (`bind_choice`).
fn bind_box(
    shown: CheckBox,
    choice: fn(&mut Choices) -> &mut bool,
    browse: &Rc<RefCell<Browse>>,
    lists: &Rc<Lists>,
    on: &Rc<dyn Fn(&Outcome)>,
) {
    let (browse, lists, on) = (browse.clone(), lists.clone(), on.clone());
    shown.on_toggled(move |_| {
        let choices = {
            let mut state = browse.borrow_mut();
            let signed_in = state.session.is_some();
            let checked = choice(&mut state.choices);
            if signed_in {
                *checked = shown.get_value();
                Ok(state.choices)
            } else {
                Err(*checked)
            }
        };
        match choices {
            Ok(choices) => {
                on(&Outcome::Chose(choices));
                lists.request(None);
            }
            Err(in_force) => {
                shown.set_value(in_force);
                on(&Outcome::NoSession);
            }
        }
    });
}

/// A value chosen in a list's menu, other than the one in force, is remembered and its list asked
/// for at once; the value in force asks for nothing. Without a session, another type, architecture
/// or order is not taken: the list it would ask for cannot come, and the tones shown stay those of
/// the value in force.
fn bind_choice(
    field: Field,
    controls: &Rc<Controls>,
    browse: &Rc<RefCell<Browse>>,
    lists: &Rc<Lists>,
    on: &Rc<dyn Fn(&Outcome)>,
) {
    let list = controls.filters.list_of(field);
    let closed = {
        let (controls, browse, lists, on) =
            (controls.clone(), browse.clone(), lists.clone(), on.clone());
        move |chosen: Option<usize>| {
            let in_force = browse.borrow().choices.index(field);
            let refused =
                browse.borrow().session.is_none() && chosen.is_some_and(|at| at != in_force);
            if refused {
                list.set_selection(in_force as u32);
                on(&Outcome::NoSession);
                return;
            }
            let changed = chosen.is_some_and(|at| browse.borrow_mut().choices.choose(field, at));
            let choices = browse.borrow().choices;
            // A Mac's list shows the value chosen already: written again, it would be said again.
            if cfg!(not(target_os = "macos")) {
                list.set_selection(choices.index(field) as u32);
            }
            if changed {
                controls.filters.offer(&choices);
                on(&Outcome::Chose(choices));
                lists.request(None);
            }
        }
    };
    let browse = browse.clone();
    choice_menu::bind(
        list,
        format!("{field:?}"),
        move || Choices::labels(field),
        move || browse.borrow().choices.index(field),
        closed,
    );
}
