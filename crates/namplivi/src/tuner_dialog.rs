//! The tuner's modal dialog (Ctrl+T): the note heard and its deviation in a read-only field, a
//! button that says them, and every setting of the tuner, each applied as soon as it changes. The
//! tuner runs while the dialog is open; closing it stops the tuner.
//!
//! The numbers are text fields, as in the parameters pane: read with their unit, typed exactly,
//! with the language's decimal separator, and stepped by Up, Down, Page Up and Page Down.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use namplivi_core::parameters::{self, Descriptor, Kind};
use namplivi_core::text::t;
use namplivi_core::tuner::{Heard, Telling, TunerSettings, reading_text, setting_help};
use wxdragon::prelude::*;
use wxdragon::timer::Timer;

use crate::read_only_field::read_only_field;
use crate::value_field::ValueField;

/// How often the dialog reads the tuner, in milliseconds.
const POLL_MS: i32 = 50;

/// The window's side of the dialog.
pub trait TunerHost {
    /// The settings changed: kept, and sent to the tuner.
    fn apply(&self, settings: &TunerSettings);
    /// What the tuner heard last, if it has heard a note.
    fn reading(&self) -> Option<Heard>;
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
    t(
        "Checked, the note is said each time you play a string, once its pitch has settled. Its deviation is said again when it changes, and as soon as the string is in tune.",
    )
}

fn say_deviation_help() -> String {
    t(
        "Checked, the deviation is said with the note; unchecked, the name of the note alone. The field always shows both.",
    )
}

/// The labels with a letter, in reading order.
#[cfg(test)]
fn lettered() -> Vec<String> {
    vec![
        say_note_label(),
        say_notes_label(),
        say_deviation_label(),
        close_label(),
    ]
}

/// A number of the tuner and its field.
struct Number {
    descriptor: &'static Descriptor,
    field: ValueField,
}

/// The dialog's state, shared by its handlers.
struct State {
    dialog: Dialog,
    settings: RefCell<TunerSettings>,
    host: Rc<dyn TunerHost>,
    note: TextCtrl,
    numbers: Vec<Number>,
    /// What is said of the notes played, and when, counted from `opened`.
    telling: RefCell<Telling>,
    opened: Instant,
    /// A number is being refused: its message takes the focus, and the field left keeps its text.
    refusing: Cell<bool>,
}

impl State {
    fn change(&self, change: impl FnOnce(&mut TunerSettings)) {
        change(&mut self.settings.borrow_mut());
        let settings = *self.settings.borrow();
        self.host.apply(&settings);
    }

    fn show_value(&self, number: &Number) {
        let value = self.settings.borrow().value(number.descriptor);
        number.field.show(&number.descriptor.format(value));
    }

    /// The text typed in `number`'s field, accepted, or refused with its limits said; `false`
    /// when refused.
    fn commit(&self, number: &Number) -> bool {
        if !number.field.has_typed() {
            return true;
        }
        let text = number.field.text();
        match number.descriptor.parse(&text) {
            Ok(value) => {
                self.change(|s| s.set(number.descriptor, value));
                self.show_value(number);
                true
            }
            Err(_) => {
                self.refusing.set(true);
                crate::window::refuse_typed_value(&self.dialog, number.descriptor, &text);
                number.field.control.set_focus();
                number.field.control.select_all();
                self.refusing.set(false);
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
        number.field.control.select_all();
    }

    /// What the button says: the last reading, its deviation unless Say the deviation is
    /// unchecked.
    fn said(&self) -> String {
        let settings = *self.settings.borrow();
        reading_text(
            self.host.reading().map(|heard| heard.reading),
            settings.threshold_cents(),
            settings.say_deviation,
        )
    }

    /// Shows the last reading, and says what `Telling` finds worth saying.
    fn poll(&self) {
        let heard = self.host.reading();
        let settings = *self.settings.borrow();
        let shown = reading_text(heard.map(|h| h.reading), settings.threshold_cents(), true);
        if self.note.get_value() != shown {
            self.note.change_value(&shown);
        }
        let now = self.opened.elapsed().as_millis() as u64;
        let said = self.telling.borrow_mut().hear(heard, &settings, now);
        if let Some(text) = said {
            self.host.say(&text);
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
    let note = read_only_field(&panel, &note_label());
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
    for check_box in [&say_notes, &say_deviation] {
        sizer.add(check_box, 0, SizerFlag::All, 8);
    }

    let mut lists = Vec::new();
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
            lists.push((descriptor, list));
        } else {
            let field = ValueField::new(&panel);
            field.show(&descriptor.format(settings.value(descriptor)));
            sizer.add(&field.control, 0, stretched, 8);
            numbers.push(Number { descriptor, field });
        }
    }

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
        telling: RefCell::new(Telling::default()),
        opened: Instant::now(),
        refusing: Cell::new(false),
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
    for &(descriptor, list) in &lists {
        let state = state.clone();
        list.on_selection_changed(move |_| {
            if let Kind::Choice(values) = descriptor.kind
                && let Some(value) = list.get_selection().and_then(|at| values.get(at as usize))
            {
                state.change(|s| s.set(descriptor, *value));
            }
        });
    }
    for index in 0..state.numbers.len() {
        bind_number(&state, index);
    }

    let _help = {
        let state = state.clone();
        crate::help_keys::register(dialog, move || {
            if let Some(number) = state.numbers.iter().find(|n| n.field.control.has_focus()) {
                return setting_help(number.descriptor);
            }
            if let Some((descriptor, _)) = lists.iter().find(|(_, list)| list.has_focus()) {
                return setting_help(descriptor);
            }
            let controls: [crate::help_keys::ControlHelp; 4] = [
                (&note, note_help),
                (&say_note, say_note_help),
                (&say_notes, say_notes_help),
                (&say_deviation, say_deviation_help),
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
    let field = state.numbers[index].field.control;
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
                number.field.control.navigate(!raw.shift_down());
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
                number.field.control.select_all();
            }
        }
    });
    let me = Rc::downgrade(state);
    // Text left without Enter or Tab: kept when it is a value, otherwise the value shown again.
    field.on_kill_focus(move |event| {
        if let Some(state) = me.upgrade() {
            let number = &state.numbers[index];
            if number.field.has_typed() && !state.refusing.get() {
                if let Ok(value) = number.descriptor.parse(&number.field.text()) {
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
