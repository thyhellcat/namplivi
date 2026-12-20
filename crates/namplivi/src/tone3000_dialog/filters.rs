//! What the user does in the filters. A value chosen in a list's menu asks for its list at once;
//! the gears are checked without asking for anything, until Enter; Enter in the filter asks for
//! the list.

use std::cell::RefCell;
use std::rc::Rc;

use namplivi_core::tone3000::tones::{Choices, Field, Gear};

use super::controls::Controls;
use super::listing::{Browse, Lists};
use super::{Outcome, choice_menu};

pub(super) fn bind(
    controls: &Rc<Controls>,
    browse: &Rc<RefCell<Browse>>,
    lists: &Rc<Lists>,
    on: &Rc<dyn Fn(&Outcome)>,
) {
    for field in Field::ALL {
        bind_choice(field, controls, browse, lists, on);
    }
    let gears = &controls.filters.gears;
    // A gear checked or cleared is remembered, and asks for nothing until Enter.
    gears.bind(
        {
            let (browse, on) = (browse.clone(), on.clone());
            move |item| {
                let Some(gear) = Gear::ALL.get(item) else {
                    return;
                };
                let choices = {
                    let mut state = browse.borrow_mut();
                    state.choices.gears.toggle(*gear);
                    state.choices
                };
                on(&Outcome::Chose(choices));
            }
        },
        |_| false,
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
            let refused = field != Field::List
                && browse.borrow().session.is_none()
                && chosen.is_some_and(|at| at != in_force);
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
                controls.filters.offer_filter(choices.list);
                on(&Outcome::Chose(choices));
                if field == Field::List {
                    lists.open(true);
                } else {
                    lists.request(None);
                }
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
