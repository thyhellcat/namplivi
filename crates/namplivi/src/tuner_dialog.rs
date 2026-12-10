//! The tuner's modal dialog (Ctrl+T): the note heard and its deviation in a read-only field, a
//! button that says them, and every setting of the tuner, each applied as soon as it changes. The
//! tuner runs while the dialog is open; closing it stops the tuner.
//!
//! The numbers are text fields, as in the parameters pane: read with their unit, typed exactly,
//! with the language's decimal separator, and stepped by Up, Down, Page Up and Page Down.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use namplivi_core::parameters::{self, Descriptor, Kind};
use namplivi_core::text::t;
use namplivi_core::tuner::{Reading, TunerSettings, reading_text, setting_help};
use wxdragon::prelude::*;
use wxdragon::timer::Timer;

/// How often the dialog reads the tuner, in milliseconds.
const POLL_MS: i32 = 50;

/// The window's side of the dialog.
pub trait TunerHost {
    /// The settings changed: kept, and sent to the tuner.
    fn apply(&self, settings: &TunerSettings);
    /// The last note locked, with the count of notes locked since the tuner started.
    fn reading(&self) -> Option<(Reading, u64)>;
    /// Says `text` as the tuner's note.
    fn say(&self, text: &str);
}

pub fn title() -> String {
    t("Tuner")
}

fn help() -> String {
    t(
        "The tuner runs while this dialog is open and stops when it closes. It hears the guitar before the chain. Each setting is applied as soon as it changes and kept for the next time.",
    )
}

pub fn note_label() -> String {
    // TRANSLATORS: The tuner's read-only field: the note heard and how far it is.
    t("Note heard")
}

pub fn say_note_label() -> String {
    t("&Say the note")
}

pub fn say_notes_label() -> String {
    t("Say &notes")
}

pub fn say_deviation_label() -> String {
    t("Say the &deviation")
}

pub fn hear_chain_label() -> String {
    t("&Hear the chain")
}

pub fn close_label() -> String {
    t("&Close")
}

fn note_help() -> String {
    t(
        "The note the tuner heard last and how far the guitar is from it, in cents: sharp is too high, flat too low.",
    )
}

fn say_note_help() -> String {
    t(
        "Says the note heard and its deviation now, even when Say notes is unchecked; without the deviation when Say the deviation is unchecked.",
    )
}

fn say_notes_help() -> String {
    t("Checked, each new note the tuner takes is said.")
}

fn say_deviation_help() -> String {
    t(
        "Checked, the deviation is said with the note; unchecked, the name of the note alone. The field always shows both.",
    )
}

fn hear_chain_help() -> String {
    t(
        "Unchecked, the guitar is heard dry under the reference tone; checked, the chain is. The tuner always hears the guitar before the chain.",
    )
}

/// The labels with a letter, in reading order.
#[cfg(test)]
fn lettered() -> Vec<String> {
    vec![
        say_note_label(),
        say_notes_label(),
        say_deviation_label(),
        hear_chain_label(),
        close_label(),
    ]
}

/// A number of the tuner and its field.
struct Number {
    descriptor: &'static Descriptor,
    field: TextCtrl,
    /// Text was typed since the value was last shown.
    draft: Cell<bool>,
}

/// The dialog's state, shared by its handlers.
struct State {
    dialog: Dialog,
    settings: RefCell<TunerSettings>,
    host: Rc<dyn TunerHost>,
    note: TextCtrl,
    numbers: Vec<Number>,
    /// The count of notes locked last seen: a new count is a note to say.
    locks: Cell<u64>,
    /// A field's value is being shown: its text change is not typing.
    assigning: Cell<bool>,
}

impl State {
    fn change(&self, change: impl FnOnce(&mut TunerSettings)) {
        change(&mut self.settings.borrow_mut());
        let settings = *self.settings.borrow();
        self.host.apply(&settings);
    }

    fn show_value(&self, number: &Number) {
        let value = self.settings.borrow().value(number.descriptor);
        self.assigning.set(true);
        number.field.change_value(&number.descriptor.format(value));
        self.assigning.set(false);
        number.draft.set(false);
    }

    /// The text typed in `number`'s field, accepted, or refused with its limits said; `false`
    /// when refused.
    fn commit(&self, number: &Number) -> bool {
        if !number.draft.get() {
            return true;
        }
        let text = number.field.get_value();
        match number.descriptor.parse(&text) {
            Ok(value) => {
                self.change(|s| s.set(number.descriptor, value));
                self.show_value(number);
                true
            }
            Err(_) => {
                crate::window::refuse_typed_value(&self.dialog, number.descriptor, &text);
                number.field.set_focus();
                number.field.select_all();
                false
            }
        }
    }

    fn step(&self, number: &Number, direction: i32, coarse: bool) {
        if !self.commit(number) {
            return;
        }
        let value = self.settings.borrow().value(number.descriptor);
        let next = number.descriptor.step(value, direction, coarse);
        if next != value {
            self.change(|s| s.set(number.descriptor, next));
            self.show_value(number);
        }
        number.field.select_all();
    }

    /// What the button says: the last reading, its deviation unless Say the deviation is
    /// unchecked.
    fn said(&self) -> String {
        let settings = *self.settings.borrow();
        reading_text(
            self.host.reading().map(|(reading, _)| reading),
            settings.threshold_cents(),
            settings.say_deviation,
        )
    }

    /// Shows the last reading, and says a note newly locked when Say notes is checked.
    fn poll(&self) {
        let reading = self.host.reading();
        let settings = *self.settings.borrow();
        let shown = reading_text(reading.map(|(r, _)| r), settings.threshold_cents(), true);
        if self.note.get_value() != shown {
            self.note.change_value(&shown);
        }
        let Some((reading, locks)) = reading else {
            return;
        };
        if locks == self.locks.replace(locks) {
            return;
        }
        if settings.say_notes {
            self.host.say(&reading_text(
                Some(reading),
                settings.threshold_cents(),
                settings.say_deviation,
            ));
        }
    }
}

/// Shows the tuner's dialog, `settings` in force, until the user closes it.
pub fn show(parent: &Frame, settings: TunerSettings, host: Rc<dyn TunerHost>) {
    let dialog = Dialog::builder(parent, &title()).build();
    crate::window::answer_emergency_mute(&dialog);
    let panel = Panel::builder(&dialog).build();
    panel.set_label("");
    let sizer = BoxSizer::builder(Orientation::Vertical).build();
    let stretched = SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right;

    // Each label is created right before the control it names.
    let note_caption = StaticText::builder(&panel)
        .with_label(&note_label())
        .build();
    let note = TextCtrl::builder(&panel)
        .with_style(TextCtrlStyle::ReadOnly)
        .build();
    // wxWidgets leaves a single-line read-only field out of Tab's round.
    note.enable_focus_from_keyboard();
    crate::platform::mark_tab_stop(note.get_handle());
    sizer.add(&note_caption, 0, SizerFlag::All, 8);
    sizer.add(&note, 0, stretched, 8);
    let say_note = Button::builder(&panel)
        .with_label(&say_note_label())
        .build();
    sizer.add(&say_note, 0, SizerFlag::All, 8);
    let say_notes = CheckBox::builder(&panel)
        .with_label(&say_notes_label())
        .build();
    say_notes.set_value(settings.say_notes);
    let say_deviation = CheckBox::builder(&panel)
        .with_label(&say_deviation_label())
        .build();
    say_deviation.set_value(settings.say_deviation);
    let hear_chain = CheckBox::builder(&panel)
        .with_label(&hear_chain_label())
        .build();
    hear_chain.set_value(settings.hear_chain);
    for check_box in [&say_notes, &say_deviation, &hear_chain] {
        sizer.add(check_box, 0, SizerFlag::All, 8);
    }

    let mut wave = None;
    let mut numbers = Vec::new();
    for descriptor in &parameters::TUNER {
        let caption = StaticText::builder(&panel)
            .with_label(&descriptor.label())
            .build();
        sizer.add(&caption, 0, SizerFlag::All, 8);
        if let Kind::Choice(values) = descriptor.kind {
            let list = Choice::builder(&panel).build();
            crate::platform::keep_drop_down_from_a_still_pointer(list.get_handle());
            for value in values {
                list.append(&descriptor.choice_label(*value));
            }
            if let Some(at) = values.iter().position(|v| *v == settings.value(descriptor)) {
                list.set_selection(at as u32);
            }
            sizer.add(&list, 0, stretched, 8);
            wave = Some((descriptor, list));
        } else {
            let field = TextCtrl::builder(&panel)
                .with_style(TextCtrlStyle::ProcessEnter | TextCtrlStyle::ProcessTab)
                .build();
            field.set_max_length(64);
            field.change_value(&descriptor.format(settings.value(descriptor)));
            sizer.add(&field, 0, stretched, 8);
            numbers.push(Number {
                descriptor,
                field,
                draft: Cell::new(false),
            });
        }
    }
    let (wave_descriptor, wave) = wave.expect("the tuner has a waveform");

    let close = Button::builder(&panel)
        .with_id(ID_CANCEL)
        .with_label(&close_label())
        .build();
    dialog.set_escape_id(ID_CANCEL);
    sizer.add(&close, 0, SizerFlag::AlignRight | SizerFlag::All, 8);
    panel.set_sizer(sizer, true);
    let dialog_sizer = BoxSizer::builder(Orientation::Vertical).build();
    dialog_sizer.add(&panel, 1, SizerFlag::Expand, 0);
    dialog.set_sizer_and_fit(dialog_sizer, true);
    dialog.centre();

    let state = Rc::new(State {
        dialog,
        settings: RefCell::new(settings),
        host,
        note,
        numbers,
        locks: Cell::new(0),
        assigning: Cell::new(false),
    });

    {
        let state = state.clone();
        say_note.on_click(move |_| state.host.say(&state.said()));
    }
    {
        let state = state.clone();
        say_notes.on_toggled(move |_| state.change(|s| s.say_notes = say_notes.get_value()));
    }
    {
        let state = state.clone();
        say_deviation
            .on_toggled(move |_| state.change(|s| s.say_deviation = say_deviation.get_value()));
    }
    {
        let state = state.clone();
        hear_chain.on_toggled(move |_| state.change(|s| s.hear_chain = hear_chain.get_value()));
    }
    {
        let state = state.clone();
        wave.on_selection_changed(move |_| {
            if let Kind::Choice(values) = wave_descriptor.kind
                && let Some(value) = wave.get_selection().and_then(|at| values.get(at as usize))
            {
                state.change(|s| s.set(wave_descriptor, *value));
            }
        });
    }
    for index in 0..state.numbers.len() {
        bind_number(&state, index);
    }

    let _help = {
        let state = state.clone();
        crate::help_keys::register(dialog, move || {
            if let Some(number) = state.numbers.iter().find(|n| n.field.has_focus()) {
                return setting_help(number.descriptor);
            }
            if wave.has_focus() {
                return setting_help(wave_descriptor);
            }
            let controls: [crate::help_keys::ControlHelp; 5] = [
                (&note, note_help),
                (&say_note, say_note_help),
                (&say_notes, say_notes_help),
                (&say_deviation, say_deviation_help),
                (&hear_chain, hear_chain_help),
            ];
            crate::help_keys::of_focused(&controls, help)
        })
    };

    let timer = Timer::new(&dialog);
    {
        let state = state.clone();
        timer.on_tick(move |_| state.poll());
    }
    state.poll();
    timer.start(POLL_MS, false);
    note.set_focus();
    dialog.show_modal();
    timer.stop();
    dialog.destroy();
}

fn bind_number(state: &Rc<State>, index: usize) {
    let field = state.numbers[index].field;
    let me = Rc::downgrade(state);
    field.on_key_down(move |event| {
        let WindowEventData::Keyboard(key) = &event else {
            return;
        };
        let Some(state) = me.upgrade() else { return };
        let number = &state.numbers[index];
        let raw = &key.event;
        let Some(code) = raw.get_key_code() else {
            return;
        };
        let plain = !raw.control_down() && !raw.alt_down() && !raw.shift_down();
        if let Some((direction, coarse)) = crate::parameter_pane::step_key(code)
            && plain
        {
            event.skip(false);
            state.step(number, direction, coarse);
        } else if code == WXK_TAB && !raw.control_down() && !raw.alt_down() {
            event.skip(false);
            if state.commit(number) {
                number.field.navigate(!raw.shift_down());
            }
        } else {
            event.skip(true);
        }
    });
    let me = Rc::downgrade(state);
    field.on_text_enter(move |event| {
        event.skip(false);
        if let Some(state) = me.upgrade() {
            let number = &state.numbers[index];
            if state.commit(number) {
                number.field.select_all();
            }
        }
    });
    let me = Rc::downgrade(state);
    field.on_text_changed(move |_| {
        if let Some(state) = me.upgrade()
            && !state.assigning.get()
        {
            state.numbers[index].draft.set(true);
        }
    });
    let me = Rc::downgrade(state);
    // Text left without Enter or Tab: kept when it is a value, otherwise the value shown again.
    field.on_kill_focus(move |event| {
        if let Some(state) = me.upgrade() {
            let number = &state.numbers[index];
            if number.draft.get() {
                if let Ok(value) = number.descriptor.parse(&number.field.get_value()) {
                    state.change(|s| s.set(number.descriptor, value));
                }
                state.show_value(number);
            }
        }
        event.skip(true);
    });
}

#[cfg(test)]
mod tests {
    use crate::mnemonics::assert_unique_in_every_language;

    #[test]
    fn the_tuner_dialogs_letters_are_unique_in_every_language() {
        assert_unique_in_every_language(super::lettered);
    }
}
