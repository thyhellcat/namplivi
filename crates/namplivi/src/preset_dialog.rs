//! The dialog that chooses a block preset (`namplivi_core::presets`): a list of presets, the
//! first selected, Enter or OK choosing the one selected. "Load preset…" lists the presets of the
//! selected block's type by name. "Add from preset…" puts a "Type" list before it, on "All" at
//! first: choosing a type shows only its presets, by name; "All" shows every preset, each entry
//! naming its type after its name.

use std::cell::RefCell;
use std::rc::Rc;

use namplivi_core::chain::Processor;
use namplivi_core::presets::{Entry, shown};
use namplivi_core::text::t;
use wxdragon::prelude::*;

/// The label of the list of presets, before it.
pub fn list_label() -> String {
    t("&Presets")
}

fn help() -> String {
    t("The presets: Up and Down choose one, Enter uses it. Cancel changes nothing.")
}

fn type_help() -> String {
    t(
        "The type of block whose presets the list after it shows: Up and Down choose it. Enter uses the preset selected in that list.",
    )
}

/// Asks for one of `entries`, all of the type `processor` and not empty, listed by name, in a
/// dialog titled `title`. `None` when the user cancels.
pub fn choose(
    parent: &dyn WxWidget,
    title: &str,
    processor: Processor,
    entries: &[Entry],
) -> Option<Entry> {
    run(parent, title, &[], Some(processor), entries)
}

/// Asks for one of `entries` in a dialog titled `title`, after a "Type" list offering `types`
/// (from `presets::type_choices`), its first selected and focused. `None` when the user cancels.
pub fn choose_by_type(
    parent: &dyn WxWidget,
    title: &str,
    types: &[(Option<Processor>, String)],
    entries: &[Entry],
) -> Option<Entry> {
    let first = types.first().and_then(|(choice, _)| *choice);
    run(parent, title, types, first, entries)
}

/// The dialog: a "Type" list when `types` is not empty, then the presets of `entries` that
/// `choice` shows.
fn run(
    parent: &dyn WxWidget,
    title: &str,
    types: &[(Option<Processor>, String)],
    choice: Option<Processor>,
    entries: &[Entry],
) -> Option<Entry> {
    let dialog = Dialog::builder(parent, title).build();
    crate::window::answer_emergency_mute(&dialog);
    let panel = Panel::builder(&dialog).build();
    panel.set_label("");
    let type_list = (!types.is_empty()).then(|| {
        let caption = StaticText::builder(&panel)
            .with_label(&crate::add_dialog::type_label_text())
            .build();
        let list = ListBox::builder(&panel).build();
        for (_, text) in types {
            list.append(text);
        }
        list.set_selection(0, true);
        (caption, list)
    });
    let caption = StaticText::builder(&panel)
        .with_label(&list_label())
        .build();
    let list = ListBox::builder(&panel).build();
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
    let stretched = SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right;
    if let Some((type_caption, type_list)) = &type_list {
        sizer.add(type_caption, 0, SizerFlag::All, 8);
        sizer.add(type_list, 1, stretched, 8);
    }
    sizer.add(&caption, 0, SizerFlag::All, 8);
    sizer.add(&list, 1, stretched, 8);
    sizer.add_sizer(&buttons, 0, SizerFlag::AlignRight, 0);
    panel.set_sizer(sizer, true);
    let dialog_sizer = BoxSizer::builder(Orientation::Vertical).build();
    dialog_sizer.add(&panel, 1, SizerFlag::Expand, 0);
    dialog.set_sizer_and_fit(dialog_sizer, true);
    dialog.set_size(Size::new(480, if type_list.is_some() { 480 } else { 360 }));
    dialog.centre();

    let entries: Rc<Vec<Entry>> = Rc::new(entries.to_vec());
    // The presets the list shows, in its order.
    let listed: Rc<RefCell<Vec<Entry>>> = Rc::new(RefCell::new(Vec::new()));
    let fill = {
        let (entries, listed) = (entries.clone(), listed.clone());
        move |choice: Option<Processor>| {
            let rows = shown(&entries, choice);
            list.clear();
            for (_, text) in &rows {
                list.append(text);
            }
            if !rows.is_empty() {
                list.set_selection(0, true);
            }
            *listed.borrow_mut() = rows.into_iter().map(|(entry, _)| entry).collect();
        }
    };
    fill(choice);
    if let Some((_, type_list)) = &type_list {
        let types: Vec<Option<Processor>> = types.iter().map(|(choice, _)| *choice).collect();
        let type_list = *type_list;
        type_list.on_selection_changed(move |_| {
            if let Some(choice) = type_list
                .get_selection()
                .and_then(|i| types.get(i as usize))
            {
                fill(*choice);
            }
        });
    }

    let chosen = Rc::new(RefCell::new(None));
    let accept = {
        let (listed, chosen) = (listed.clone(), chosen.clone());
        // With no preset listed, the dialog stays open and nothing is chosen.
        move || {
            let Some(entry) = list
                .get_selection()
                .and_then(|i| listed.borrow().get(i as usize).cloned())
            else {
                return;
            };
            *chosen.borrow_mut() = Some(entry);
            dialog.end_modal(ID_OK);
        }
    };
    let accept = Rc::new(accept);
    {
        let accept = accept.clone();
        // Consumed: the dialog's own OK handler would close it with nothing chosen. Enter in
        // either list presses this default button too.
        ok.on_click(move |event| {
            event.event.skip(false);
            accept();
        });
    }
    list.on_item_double_clicked(move |_| accept());
    let typed = type_list.as_ref().map(|(_, l)| *l);
    let _help = crate::help_keys::register(dialog, move || match typed {
        Some(type_list) => crate::help_keys::of_focused(&[(&type_list, type_help)], help),
        None => help(),
    });
    match typed {
        Some(type_list) => type_list.set_focus(),
        None => list.set_focus(),
    }
    let shown = dialog.show_modal();
    dialog.destroy();
    let entry = chosen.borrow_mut().take();
    entry.filter(|_| shown == ID_OK)
}
