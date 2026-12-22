//! The dialog that adds a block, alone or in a new parallel lane: a "Type" list first, then the
//! "Preset" list of the type, the one its settings start with, then the block's name. Renaming
//! keeps its own dialog, with the name alone.

use std::cell::RefCell;
use std::rc::Rc;

use namplivi_core::block_types::{Proposal, type_label};
use namplivi_core::chain::{MAX_NAME, Processor, checked_name};
use namplivi_core::parameters::{CUSTOM, preset_choices};
use namplivi_core::text::{fill, t};
use wxdragon::prelude::*;

/// The block the dialog's answer describes: its type, the value of its list of presets, Custom
/// settings for a type without a list, and its name.
pub struct NewBlock {
    pub processor: Processor,
    pub preset: f64,
    pub name: String,
}

/// The label of the list of types, before it.
pub fn type_label_text() -> String {
    t("&Type")
}

/// The label of the list of presets, before it.
pub fn preset_label_text() -> String {
    // TRANSLATORS: In the dialog that adds a block, the list of the presets of its type.
    t("&Preset")
}

/// What F1 says in the dialog, on a control without a help of its own.
fn help() -> String {
    fill(
        &t(
            "The type of the new block, its preset, then its name, from 1 to {0} characters. OK adds it; Cancel adds nothing.",
        ),
        &[&MAX_NAME.to_string()],
    )
}

fn type_help() -> String {
    t(
        "The type of the new block: Up and Down choose it. The presets after it are those of the type, and the name follows the type until it is changed.",
    )
}

fn preset_help() -> String {
    t(
        "The supplied preset the new block starts on: Up and Down choose it. Custom settings adds the block with its default settings. Another type puts the list back on Custom settings. The name follows the preset until it is changed.",
    )
}

fn name_help() -> String {
    fill(
        &t(
            "The new block's name, from 1 to {0} characters, different from the other names at its level of the chain. Enter adds the block.",
        ),
        &[&MAX_NAME.to_string()],
    )
}

/// Asks for the type, the preset and the name of a new block, `types` offered in that order,
/// `initial` selected. The list of types has the focus. The list of presets shows those of the
/// selected type, on Custom settings each time the type changes. While the name is the one proposed for the selected type and
/// preset, it follows them; a name the user changed stays. A refused name is said in a message over the
/// dialog, which stays open. `None` when the user cancels.
pub fn ask(
    parent: &Frame,
    title: &str,
    types: &[Processor],
    initial: Processor,
) -> Option<NewBlock> {
    let types: Rc<Vec<Processor>> = Rc::new(types.to_vec());
    let at = types.iter().position(|p| *p == initial).unwrap_or(0);
    let dialog = Dialog::builder(parent, title).build();
    crate::window::answer_emergency_mute(&dialog);
    let panel = Panel::builder(&dialog).build();
    panel.set_label("");
    let type_caption = StaticText::builder(&panel)
        .with_label(&type_label_text())
        .build();
    let list = Choice::builder(&panel).build();
    crate::platform::keep_drop_down_from_a_still_pointer(list.get_handle());
    for processor in types.iter() {
        list.append(&type_label(*processor));
    }
    list.set_selection(at as u32);
    let preset_caption = StaticText::builder(&panel)
        .with_label(&preset_label_text())
        .build();
    let presets = Choice::builder(&panel).build();
    crate::platform::keep_drop_down_from_a_still_pointer(presets.get_handle());
    let show_presets = move |processor: Processor| {
        presets.clear();
        for name in preset_choices(processor) {
            presets.append(&name);
        }
        presets.set_selection(0);
    };
    show_presets(types[at]);
    let name_caption = StaticText::builder(&panel)
        .with_label(&crate::window::name_label_text())
        .build();
    let field = TextCtrl::builder(&panel)
        .with_value(&Proposal::new(types[at]).name())
        .build();
    field.set_max_length(MAX_NAME);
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
    sizer.add(&type_caption, 0, SizerFlag::All, 8);
    sizer.add(&list, 0, stretched, 8);
    sizer.add(&preset_caption, 0, SizerFlag::All, 8);
    sizer.add(&presets, 0, stretched, 8);
    sizer.add(&name_caption, 0, SizerFlag::All, 8);
    sizer.add(&field, 0, stretched, 8);
    sizer.add_sizer(&buttons, 0, SizerFlag::AlignRight, 0);
    panel.set_sizer(sizer, true);
    let dialog_sizer = BoxSizer::builder(Orientation::Vertical).build();
    dialog_sizer.add(&panel, 1, SizerFlag::Expand, 0);
    dialog.set_sizer_and_fit(dialog_sizer, true);
    dialog.centre();

    // The type the presets list, and the name proposed for it and its preset.
    let proposal = Rc::new(RefCell::new(Proposal::new(types[at])));
    {
        let (types, proposal) = (types.clone(), proposal.clone());
        list.on_selection_changed(move |_| {
            let Some(chosen) = list.get_selection().and_then(|i| types.get(i as usize)) else {
                return;
            };
            if proposal.borrow().processor() == *chosen {
                return;
            }
            show_presets(*chosen);
            let followed = proposal
                .borrow_mut()
                .follow(*chosen, CUSTOM, &field.get_value());
            if let Some(name) = followed {
                field.set_value(&name);
            }
        });
    }
    presets.on_selection_changed(move |_| {
        let preset = presets.get_selection().map_or(CUSTOM, f64::from);
        let mut proposal = proposal.borrow_mut();
        let processor = proposal.processor();
        if let Some(name) = proposal.follow(processor, preset, &field.get_value()) {
            field.set_value(&name);
        }
    });

    let accepted = Rc::new(RefCell::new(None));
    let chosen = accepted.clone();
    let caption_text = title.to_string();
    // Enter in the field or in the closed list presses this default button too.
    ok.on_click(move |event| {
        // Consumed: the dialog's own OK handler would close it whatever the name.
        event.event.skip(false);
        let Some(processor) = list.get_selection().and_then(|i| types.get(i as usize)) else {
            return;
        };
        match checked_name(&field.get_value()) {
            Ok(name) => {
                let preset = presets.get_selection().map_or(CUSTOM, f64::from);
                *chosen.borrow_mut() = Some(NewBlock {
                    processor: *processor,
                    preset,
                    name,
                });
                dialog.end_modal(ID_OK);
            }
            Err(_) => {
                MessageDialog::builder(
                    &dialog,
                    &t(
                        "Enter a name with 1 to 120 characters, no line breaks, and different from the other names at this level of the chain.",
                    ),
                    &caption_text,
                )
                .with_style(MessageDialogStyle::OK | MessageDialogStyle::IconWarning)
                .build()
                .show_modal();
                field.set_focus();
                field.select_all();
            }
        }
    });
    let _help = crate::help_keys::register(dialog, move || {
        crate::help_keys::of_focused(
            &[
                (&list, type_help),
                (&presets, preset_help),
                (&field, name_help),
            ],
            help,
        )
    });
    list.set_focus();
    let answer = dialog.show_modal();
    dialog.destroy();
    let result = accepted.borrow_mut().take();
    result.filter(|_| answer == ID_OK)
}
