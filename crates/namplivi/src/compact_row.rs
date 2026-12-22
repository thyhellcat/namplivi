//! The compact row: the selected element's active settings in one focusable control of the main
//! window, which stands where the parameters pane does when the compact settings are on. Its
//! settings are written as an AccessKit tree, each as its kind is read (a slider with its value as
//! text, a check box, a list of choices with its value), the reader's focus on the current
//! setting. The screen reader reads the control itself; Namplivi speaks none of it.
//!
//! A text field cannot take its place: JAWS keeps Left and Right in a field for the caret. Enter
//! on a slider gives the focus to a field below the row, for a value typed, and so does the first
//! character of a number typed on it; Enter or Escape gives it back to the row.
//!
//! Like the pane, the row follows the tree's selection without taking the focus: the reader hears
//! the tree's focus change only while the row's own window has the system focus.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use accesskit::{Action, Node, NodeId, Rect, Role, TreeId, TreeInfo, TreeUpdate};
use namplivi_core::chain::{Chain, Node as Element, NodeId as ElementId};
use namplivi_core::compact_settings::{CompactSettings, Key, Outcome, Presentation, Setting};
use namplivi_core::folder_models::FolderModels;
use namplivi_core::parameters::Descriptor;
use namplivi_core::platform::Platform;
use namplivi_core::session::ParameterAddress;
use wxdragon::prelude::*;

use crate::platform::{self, AccessibilityTree};
use crate::value_field::{FieldKey, Then, ValueField};

/// wxWidgets' `wxWANTS_CHARS`: without it, the panel's parent takes the arrows and Tab first.
const WANTS_CHARS: i64 = 0x0004_0000;
/// wxWidgets' `wxTAB_TRAVERSAL`: a panel that has it is a dialog of its own to Windows's dialog
/// manager, and measured, a character typed while the panel itself has the focus never reached
/// it. The row has no child to go to by Tab.
const TAB_TRAVERSAL: i64 = 0x0008_0000;
const ROOT: NodeId = NodeId(0);
/// The side of the square each setting takes on the screen for VoiceOver, in pixels, from the row's
/// left: the row paints nothing, and its settings side by side stay within it at its least width.
const PLACE: f64 = 20.0;

/// What the row asks of the window.
pub enum Change {
    /// The setting takes `value`; a held key sends one per repeat, a single gesture.
    Set {
        address: ParameterAddress,
        value: f64,
    },
    /// The key was released, or another setting chosen: the gesture ends.
    Released,
    /// A value typed that the setting does not take: the window says why.
    Refused {
        descriptor: &'static Descriptor,
        text: String,
    },
    /// Escape: back to the block.
    Leave,
}

/// The settings as the reader sees them; `full` for the first tree. Without settings, the root
/// alone.
fn tree(row: Option<&CompactSettings>, full: bool) -> TreeUpdate {
    let settings = row.map_or(&[][..], CompactSettings::settings);
    let mut nodes: Vec<(NodeId, Node)> = settings
        .iter()
        .enumerate()
        .map(|(at, setting)| {
            let mut node = match setting.presentation() {
                Presentation::Slider => {
                    let mut node = Node::new(Role::Slider);
                    node.set_value(setting.value_text());
                    node
                }
                Presentation::CheckBox => {
                    let mut node = Node::new(Role::CheckBox);
                    node.set_toggled(setting.checked().into());
                    node
                }
                Presentation::Choice => {
                    let mut node = Node::new(Role::ComboBox);
                    node.set_value(setting.value_text());
                    node
                }
            };
            node.set_label(setting.name.clone());
            if platform::current() == Platform::Mac {
                for_voiceover(setting, at, &mut node);
            }
            (setting_id(setting.descriptor), node)
        })
        .collect();
    let mut root = Node::new(Role::GenericContainer);
    root.set_children(
        settings
            .iter()
            .map(|s| setting_id(s.descriptor))
            .collect::<Vec<_>>(),
    );
    nodes.push((ROOT, root));
    TreeUpdate {
        nodes,
        tree: full.then(|| TreeInfo::new(ROOT)),
        tree_id: TreeId::ROOT,
        focus: row.map_or(ROOT, |row| setting_id(row.current_setting().descriptor)),
    }
}

/// A setting's node keeps its id when the row changes around it, so that the reader's focus stays
/// on it: the FNV-1a hash of the setting's id, never the root's 0.
fn setting_id(descriptor: &Descriptor) -> NodeId {
    let hash = descriptor
        .id
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
    NodeId(hash.max(1))
}

/// Keeps the closed field from Tab: reachable, even hidden, it makes the panel around it a Tab stop
/// of its own, unnamed, when the row is hidden. Windows only leaves out a read-only field; on a
/// Mac, VoiceOver takes a field once read-only for a plain text ever after, and leaves its new
/// values unsaid.
fn set_open(field: &ValueField, open: bool) {
    if platform::current() == Platform::Windows {
        field.control.set_editable(open);
    } else if open {
        field.control.enable_focus_from_keyboard();
    } else {
        field.control.disable_focus_from_keyboard();
    }
}

/// What VoiceOver alone is given of `setting`, the row's `at`th: a place on the screen, without which
/// VoiceOver's cursor does not follow the focus to it and its gestures go to what the cursor was left
/// on; and the gestures it answers. On Windows, the actions would add UI Automation patterns to the
/// settings, which may change what NVDA and JAWS say.
fn for_voiceover(setting: &Setting, at: usize, node: &mut Node) {
    let left = at as f64 * PLACE;
    node.set_bounds(Rect::new(left, 0.0, left + PLACE, PLACE));
    if setting.presentation() == Presentation::Slider {
        // Measured: VoiceOver takes a value given as text for zero, and asks for a step only while
        // that is within the slider's limits. Without limits it asks for none; with the setting's
        // own, it lowered none whose least is zero or more. The row keeps the real ones.
        node.set_min_numeric_value(-1.0);
        node.set_max_numeric_value(1.0);
    }
    for action in [Action::Click, Action::Increment, Action::Decrement] {
        if key_for(setting, action).is_some() {
            node.add_action(action);
        }
    }
}

/// The key that changes `setting` as the screen reader's own gesture asks, if the setting answers
/// that gesture: VoiceOver presses a box, and raises or lowers a slider.
fn key_for(setting: &Setting, gesture: Action) -> Option<Key> {
    match (setting.presentation(), gesture) {
        (Presentation::CheckBox, Action::Click) if setting.checked() => Some(Key::Down),
        (Presentation::CheckBox, Action::Click) | (Presentation::Slider, Action::Increment) => {
            Some(Key::Up)
        }
        (Presentation::Slider, Action::Decrement) => Some(Key::Down),
        _ => None,
    }
}

fn key_of(code: i32) -> Option<Key> {
    Some(match code {
        WXK_LEFT | WXK_NUMPAD_LEFT => Key::Left,
        WXK_RIGHT | WXK_NUMPAD_RIGHT => Key::Right,
        WXK_UP | WXK_NUMPAD_UP => Key::Up,
        WXK_DOWN | WXK_NUMPAD_DOWN => Key::Down,
        WXK_PAGEUP | WXK_NUMPAD_PAGEUP => Key::PageUp,
        WXK_PAGEDOWN | WXK_NUMPAD_PAGEDOWN => Key::PageDown,
        WXK_HOME | WXK_NUMPAD_HOME => Key::Home,
        WXK_END | WXK_NUMPAD_END => Key::End,
        _ => return None,
    })
}

/// An element as a change left it, with the models it offers.
pub struct Changed {
    pub node: Element,
    pub models: Option<FolderModels>,
}

type Handler = Rc<dyn Fn(Change) -> Option<Changed>>;

pub struct CompactRow {
    /// The row's whole place in the page: the heading, the control and the field.
    pub panel: Panel,
    heading: StaticText,
    /// The control the reader reads through AccessKit; hidden while the selection has no setting.
    row: Panel,
    reader: AccessibilityTree,
    state: Rc<RefCell<Option<CompactSettings>>>,
    node: Cell<Option<ElementId>>,
    /// The setting last current on each element: the row comes back to it.
    current: RefCell<HashMap<ElementId, &'static str>>,
    /// The field Enter opens on a slider, under the row; hidden while closed.
    field_label: StaticText,
    field: ValueField,
    /// The field is open: Enter opened it, and neither Enter nor Escape closed it yet.
    field_open: Cell<bool>,
    /// What had the focus as the window was left.
    left: Cell<Left>,
    handler: RefCell<Option<Handler>>,
    me: Weak<CompactRow>,
}

/// Where the focus was as the window was left.
#[derive(Clone, Copy)]
enum Left {
    Row,
    Field,
    Elsewhere,
}

impl CompactRow {
    pub fn new(parent: &Panel) -> Rc<CompactRow> {
        let panel = Panel::builder(parent).build();
        // Otherwise the panel is exposed with its internal name, "panel".
        panel.set_label("");
        let heading = StaticText::builder(&panel)
            .with_label(&crate::parameter_pane::heading(None))
            .build();
        let row = Panel::builder(&panel).with_size(Size::new(-1, 40)).build();
        row.set_style_raw((row.get_style_raw() | WANTS_CHARS) & !TAB_TRAVERSAL);
        // The tree names the settings; the panel's own name, "panel", would be said before them.
        row.set_label("");
        // AccessKit takes a window that was never shown: the row shows once it has settings.
        row.hide();
        let state: Rc<RefCell<Option<CompactSettings>>> = Rc::new(RefCell::new(None));
        let reader = {
            let state = state.clone();
            AccessibilityTree::new(
                row.get_handle(),
                move || tree(state.borrow().as_ref(), true),
                |asked| {
                    // The row on the screen is the one of the tab shown.
                    crate::with_window(|window| {
                        window.compact_gesture(asked.target_node, asked.action);
                    });
                },
            )
        };
        // Created label first, so that the label names the field.
        let field_label = StaticText::builder(&panel).build();
        let field = ValueField::new(&panel);
        field.control.hide();
        set_open(&field, false);
        let line = BoxSizer::builder(Orientation::Horizontal).build();
        line.add(
            &field_label,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::All,
            4,
        );
        line.add(&field.control, 1, SizerFlag::All, 4);
        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        sizer.add(&heading, 0, SizerFlag::All, 4);
        sizer.add(&row, 0, SizerFlag::Expand, 0);
        sizer.add_sizer(&line, 0, SizerFlag::Expand, 0);
        panel.set_sizer(sizer, true);
        let compact = Rc::new_cyclic(|me| CompactRow {
            panel,
            heading,
            row,
            reader,
            state,
            node: Cell::new(None),
            current: RefCell::new(HashMap::new()),
            field_label,
            field,
            field_open: Cell::new(false),
            left: Cell::new(Left::Elsewhere),
            handler: RefCell::new(None),
            me: me.clone(),
        });
        compact.bind();
        compact
    }

    /// Where the row's changes go: the window, which gives back the element as the change left
    /// it, or `None` when it is gone.
    pub fn on_event(&self, handler: impl Fn(Change) -> Option<Changed> + 'static) {
        *self.handler.borrow_mut() = Some(Rc::new(handler));
    }

    fn emit(&self, change: Change) -> Option<Changed> {
        let handler = self.handler.borrow().clone();
        handler.and_then(|handler| handler(change))
    }

    /// Whether the row, or its field, has the focus.
    pub fn has_focus(&self) -> bool {
        self.row.has_focus() || self.field.control.has_focus()
    }

    /// The window is no longer the active one: what has the focus is what to come back to.
    pub fn window_left(&self) {
        self.left.set(if self.field.control.has_focus() {
            Left::Field
        } else if self.row.has_focus() {
            Left::Row
        } else {
            Left::Elsewhere
        });
    }

    /// Whether the row or the field the window was left on can no longer take the focus.
    pub fn left_setting_gone(&self) -> bool {
        match self.left.replace(Left::Elsewhere) {
            Left::Elsewhere => false,
            Left::Row => !self.row.is_shown(),
            Left::Field => !self.row.is_shown() || !self.field_open.get(),
        }
    }

    /// Whether text typed in the field, which has the focus, waits to be accepted.
    pub fn has_typed(&self) -> bool {
        self.field_open.get() && self.field.control.has_focus() && self.field.has_typed()
    }

    /// The text typed in the field that waits to be accepted and its setting, wherever the focus
    /// is: it goes with the window.
    pub fn typed(&self) -> Option<(ParameterAddress, String)> {
        let waits = self.field_open.get() && self.field.has_typed();
        waits.then(|| Some((self.current_address()?, self.field.text())))?
    }

    /// Gives up the text typed in the field, which shows the setting's value again.
    pub fn give_up_typed(&self) {
        self.field.give_up_typed();
        self.show_in_field();
    }

    /// Whether the row's field has the focus.
    pub fn field_has_focus(&self) -> bool {
        self.field.control.has_focus()
    }

    /// The current setting, while the row has the focus.
    pub fn focused_address(&self) -> Option<ParameterAddress> {
        if !self.has_focus() {
            return None;
        }
        self.current_address()
    }

    fn current_address(&self) -> Option<ParameterAddress> {
        let node = self.node.get()?;
        let state = self.state.borrow();
        Some(ParameterAddress {
            node,
            id: state.as_ref()?.current_setting().descriptor.id,
        })
    }

    /// The current setting's descriptor, if the selection has settings.
    pub fn current_descriptor(&self) -> Option<&'static Descriptor> {
        let state = self.state.borrow();
        Some(state.as_ref()?.current_setting().descriptor)
    }

    /// Gives the focus to the row, on its current setting: `false` when the selection has none.
    pub fn focus_current(&self) -> bool {
        if self.state.borrow().is_none() {
            return false;
        }
        self.row.set_focus();
        true
    }

    /// Gives the focus to the row on the setting of `address`, or to the field while a value is
    /// typed for it: `false` when it is not there. A field open on another setting closes.
    pub fn focus_setting(&self, address: ParameterAddress) -> bool {
        if self.node.get() != Some(address.node) {
            return false;
        }
        if self.field_open.get() && self.current_address() == Some(address) {
            self.field.control.set_focus();
            return true;
        }
        let found = self
            .state
            .borrow_mut()
            .as_mut()
            .is_some_and(|row| row.select(address.id));
        if !found {
            return false;
        }
        self.remember();
        self.update_reader();
        self.row.set_focus();
        self.close_field(false);
        true
    }

    fn remember(&self) {
        if let Some(address) = self.current_address() {
            self.current.borrow_mut().insert(address.node, address.id);
        }
    }

    /// Shows the settings of the selection in `chain`, every name and value read again: the
    /// same element keeps its current setting, another comes back to the one last current on it.
    /// The heading says when the selection has no setting, as the pane's does. `false` when the
    /// row had the focus and has no setting left: the caller puts it elsewhere.
    ///
    /// `models`: what the selection offers.
    pub fn sync(
        &self,
        chain: &Chain,
        selection: Option<ElementId>,
        models: Option<&FolderModels>,
    ) -> bool {
        let had_focus = self.has_focus();
        let typed_for = self.current_address();
        let node = selection.and_then(|id| chain.node(id));
        let heading = crate::parameter_pane::heading(node);
        if self.heading.get_label() != heading {
            self.heading.set_label(&heading);
        }
        let same = node.is_some_and(|n| Some(n.id) == self.node.get());
        let of = |node: &Element| CompactSettings::of(node, models.cloned());
        let next = match node {
            Some(node) if same => {
                let mut state = self.state.borrow().clone();
                match state.as_mut() {
                    Some(row) if of(node).is_some() => {
                        row.refresh(node, models.cloned());
                        state
                    }
                    _ => of(node),
                }
            }
            Some(node) => of(node).map(|mut row| {
                if let Some(id) = self.current.borrow().get(&node.id) {
                    row.select(id);
                }
                row
            }),
            None => None,
        };
        // As a row of the pane that goes with its element, the field gives the focus up.
        let gone = !same && self.field_open.get() && self.field.control.has_focus();
        if !same {
            self.close_field(false);
        }
        self.node.set(node.map(|n| n.id));
        let has_settings = next.is_some();
        *self.state.borrow_mut() = next;
        self.remember();
        if self.field_open.get() {
            if self.current_address() == typed_for {
                self.show_in_field();
            } else {
                // The setting left the row: what was typed for it is not another one's.
                self.close_field(self.field.control.has_focus());
            }
        }
        self.update_reader();
        if self.row.is_shown() != has_settings {
            self.row.show(has_settings);
        }
        self.lay_out();
        !gone && (!had_focus || has_settings)
    }

    /// The row and its field take their places, and the page's other controls the rest.
    fn lay_out(&self) {
        self.panel.layout();
        if let Some(parent) = self.panel.get_parent() {
            parent.layout();
        }
    }

    /// Names the field as the current setting's field in the pane and fills it with its value and unit,
    /// selected so that typing replaces it; or, when a character was `typed` on the setting, with that
    /// character alone, as typed in the field, the caret after it.
    fn open_field(&self, row: &CompactSettings, typed: Option<char>) {
        self.field_open.set(true);
        self.field_label.set_label(&row.current_label());
        self.field.show(&row.current_setting().value_text());
        if let Some(typed) = typed {
            // Written before the focus comes: the reader reads the field with it.
            self.field.control.set_value(&typed.to_string());
        }
        set_open(&self.field, true);
        self.field.control.show(true);
        self.lay_out();
        self.field.control.set_focus();
        if typed.is_some() {
            self.field.control.set_insertion_point_end();
        } else {
            self.field.control.select_all();
        }
    }

    /// Closes the field, its text given up; `focus`: gives the focus back to the row, on the
    /// current setting. The field is hidden once the focus has left it, its text as it is: emptied,
    /// VoiceOver said so before the setting.
    pub fn close_field(&self, focus: bool) {
        if !self.field_open.replace(false) {
            return;
        }
        if focus {
            self.row.set_focus();
        }
        self.field.give_up_typed();
        self.field_label.set_label("");
        self.field.control.hide();
        set_open(&self.field, false);
        self.lay_out();
    }

    /// Shows the current setting's value in the open field, selected if it has the focus, unless a
    /// typed text waits there.
    fn show_in_field(&self) {
        let shown = self
            .state
            .borrow()
            .as_ref()
            .map(|r| r.current_setting().value_text());
        if let Some(shown) = shown
            && !self.field.has_typed()
        {
            self.field
                .show_selected(&shown, self.field.control.has_focus());
        }
    }

    /// A value the current setting takes, sent as one gesture: the row shows the element as it
    /// comes back.
    fn set(&self, value: f64, released: bool) {
        let Some(address) = self.current_address() else {
            return;
        };
        let element = self.emit(Change::Set { address, value });
        if released {
            let _ = self.emit(Change::Released);
        }
        if let Some(element) = element
            && let Some(row) = self.state.borrow_mut().as_mut()
        {
            row.refresh(&element.node, element.models);
        }
    }

    /// The value typed in the field, if any, is set in an undo step of its own; one refused is
    /// said, and the field keeps the focus with its text selected: `false`. The field left as it
    /// opened sets nothing. The text is left to the caller, which closes the field or shows a
    /// value in it: written once, it is read once.
    fn take_typed(&self) -> bool {
        let Some((_, text)) = self.typed() else {
            return true;
        };
        let Some(descriptor) = self.current_descriptor() else {
            return true;
        };
        let Ok(value) = descriptor.parse(&text) else {
            let _ = self.emit(Change::Refused { descriptor, text });
            self.field.control.set_focus();
            self.field.control.select_all();
            return false;
        };
        self.set(value, true);
        self.update_reader();
        true
    }

    /// Accepts the text typed in the field, if any, before a command acts: the field stays open
    /// on the value taken. `false` when it is refused.
    pub fn accept_typed(&self) -> bool {
        let taken = self.take_typed();
        if taken && self.typed().is_some() {
            self.give_up_typed();
        }
        taken
    }

    /// The screen reader's own gesture on the setting of `node`, which becomes the current one: what
    /// its key does, in an undo step of its own. Text typed in the field is accepted first, and
    /// the field closes.
    pub fn gesture(&self, node: NodeId, gesture: Action) {
        let asked = |row: &CompactSettings| {
            let setting = row
                .settings()
                .iter()
                .find(|setting| setting_id(setting.descriptor) == node)?;
            Some((setting.descriptor.id, key_for(setting, gesture)?))
        };
        let is_answered = || self.state.borrow().as_ref().and_then(asked).is_some();
        if !is_answered() || !self.take_typed() {
            return;
        }
        // A key still held ends its own step.
        let _ = self.emit(Change::Released);
        self.close_field(true);
        let outcome = {
            let mut state = self.state.borrow_mut();
            let Some(row) = state.as_mut() else { return };
            let Some((id, key)) = asked(row) else { return };
            row.select(id);
            row.press(key)
        };
        self.remember();
        if let Outcome::Changed { value, .. } = outcome {
            self.set(value, true);
        }
        self.update_reader();
    }

    /// The tree follows the settings. While the field is open its changes are not signalled: the
    /// reader says the field's own value, and measured, a slider changing behind it had VoiceOver
    /// say a new value twice or not at all.
    fn update_reader(&self) {
        let update = tree(self.state.borrow().as_ref(), false);
        if self.field_open.get() {
            self.reader.update_unsaid(update);
        } else {
            self.reader.update(update);
        }
    }

    fn bind(&self) {
        let me = self.me.clone();
        self.row.on_key_down(move |event| {
            let WindowEventData::Keyboard(key) = &event else {
                return;
            };
            let Some(row) = me.upgrade() else { return };
            let Some(code) = key.get_key_code() else {
                return;
            };
            let raw = &key.event;
            if raw.control_down() || raw.alt_down() {
                event.skip(true);
                return;
            }
            if code == WXK_ESCAPE {
                event.skip(false);
                let _ = row.emit(Change::Leave);
                return;
            }
            if code == WXK_TAB {
                event.skip(false);
                let _ = row.emit(Change::Released);
                row.row.navigate(!raw.shift_down());
                return;
            }
            if code == WXK_RETURN || code == WXK_NUMPAD_ENTER {
                event.skip(false);
                let state = row.state.borrow().clone();
                if let Some(state) = state
                    && state.current_setting().presentation() == Presentation::Slider
                {
                    row.open_field(&state, None);
                }
                return;
            }
            let Some(key) = key_of(code) else {
                event.skip(true);
                return;
            };
            event.skip(false);
            let outcome = row.state.borrow_mut().as_mut().map(|r| r.press(key));
            match outcome {
                Some(Outcome::Moved) => {
                    let _ = row.emit(Change::Released);
                    row.remember();
                    row.update_reader();
                }
                // The element as the change left it: a refused value comes back, a profile sets
                // other values, and a setting may start or stop acting.
                Some(Outcome::Changed { value, .. }) => {
                    row.set(value, false);
                    row.update_reader();
                }
                // Measured: at a row's end NVDA says nothing and JAWS says the value alone, with
                // nothing raised; the focus sent to the settings' container and back changes
                // neither.
                Some(Outcome::AtAnEnd | Outcome::Unchanged) | None => {}
            }
        });
        // The character, not the key: which key types a digit depends on the layout. A key known
        // by its place is taken as it goes down, and makes no character here.
        let me = self.me.clone();
        self.row.on_char(move |event| {
            let WindowEventData::Keyboard(key) = &event else {
                return;
            };
            let typed = key
                .get_unicode_key()
                .and_then(|code| char::from_u32(u32::try_from(code).ok()?));
            let Some(row) = me.upgrade() else { return };
            let chord = shortcut_held(
                key.event.control_down(),
                key.event.alt_down(),
                platform::current(),
            );
            let state = row.state.borrow().clone();
            match (typed, state) {
                (Some(typed), Some(state)) if !chord && state.opens_field(typed) => {
                    event.skip(false);
                    row.open_field(&state, Some(typed));
                }
                _ => event.skip(true),
            }
        });
        let me = self.me.clone();
        self.row.on_set_focus(move |event| {
            event.skip(true);
            if let Some(row) = me.upgrade() {
                row.reader.focus_changed(true);
            }
        });
        let me = self.me.clone();
        self.row.on_kill_focus(move |event| {
            event.skip(true);
            if let Some(row) = me.upgrade() {
                row.reader.focus_changed(false);
            }
        });
        // A held key's repeats make one gesture, which its release ends.
        let me = self.me.clone();
        self.row.on_key_up(move |event| {
            if let WindowEventData::Keyboard(key) = &event
                && key.get_key_code().and_then(key_of).is_some()
                && let Some(row) = me.upgrade()
            {
                let _ = row.emit(Change::Released);
            }
            event.skip(true);
        });

        let me = self.me.clone();
        self.field.on_key(move |key| {
            if let Some(row) = me.upgrade() {
                row.field_key(key);
            }
            true
        });
    }

    /// A key of the open field.
    fn field_key(&self, key: FieldKey) {
        match key {
            FieldKey::Step { direction, coarse } => {
                // Text typed is accepted first, in an undo step of its own, as in the pane.
                if !self.take_typed() {
                    return;
                }
                let setting = self
                    .state
                    .borrow()
                    .as_ref()
                    .map(|r| r.current_setting().clone());
                let Some(setting) = setting else { return };
                let next = setting.descriptor.step(setting.value, direction, coarse);
                if next != setting.value {
                    self.set(next, false);
                }
                self.field.give_up_typed();
                self.show_in_field();
                self.update_reader();
            }
            // A held key's repeats make one gesture, which its release ends.
            FieldKey::StepReleased => {
                let _ = self.emit(Change::Released);
            }
            FieldKey::Accept(Then::Stay) => {
                if self.take_typed() {
                    self.close_field(true);
                }
            }
            // The field is not a stop of its own: Tab stays in it.
            FieldKey::Accept(Then::Next | Then::Previous) => {}
            FieldKey::Leave => self.close_field(true),
        }
    }
}

impl crate::relabel::Relabel for CompactRow {
    /// The settings' names, and the open field's; the heading and the values, which the language
    /// formats, follow at the next [`CompactRow::sync`]. The reader hears the current setting's
    /// name again only if the row has the focus.
    fn relabel(&self) {
        if let Some(row) = self.state.borrow_mut().as_mut() {
            row.relabel();
        }
        if self.field_open.get()
            && let Some(row) = self.state.borrow().as_ref()
        {
            crate::relabel::relabel_control(&self.field_label, &row.current_label());
        }
        self.update_reader();
    }
}

/// Whether a character comes with a shortcut's modifiers rather than typed. On Windows, Ctrl alone
/// or Alt alone makes a shortcut, and both together are AltGr, which types the character. On the
/// Mac, Command, which wxWidgets reports as Ctrl, makes a shortcut, and Option types the character.
fn shortcut_held(ctrl: bool, alt: bool, platform: Platform) -> bool {
    match platform {
        Platform::Windows => ctrl != alt,
        Platform::Mac => ctrl,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accesskit::Toggled;

    /// Alt alone or Ctrl alone makes a shortcut on Windows, AltGr types; on the Mac, Command makes
    /// one and Option types.
    #[test]
    fn a_character_is_typed_with_altgr_on_windows_and_option_on_the_mac() {
        let held = |platform| {
            [(false, false), (true, false), (false, true), (true, true)]
                .map(|(ctrl, alt)| shortcut_held(ctrl, alt, platform))
        };
        assert_eq!(held(Platform::Windows), [false, true, true, false]);
        assert_eq!(held(Platform::Mac), [false, true, false, true]);
    }
    use namplivi_core::chain::Processor;
    use namplivi_core::text::with_locale;

    /// Each node of `update` but the root, in the root's order: its role, its name, then its value
    /// or its state as the reader reads it.
    fn read(update: &TreeUpdate) -> Vec<(Role, String, String)> {
        let node = |id: NodeId| &update.nodes.iter().find(|(n, _)| *n == id).unwrap().1;
        node(ROOT)
            .children()
            .iter()
            .map(|&id| {
                let node = node(id);
                let state = match node.toggled() {
                    Some(Toggled::True) => "checked".to_string(),
                    Some(_) => "unchecked".to_string(),
                    None => node.value().unwrap_or_default().to_string(),
                };
                (
                    node.role(),
                    node.label().unwrap_or_default().to_string(),
                    state,
                )
            })
            .collect()
    }

    fn reads(expected: &[(Role, &str, &str)]) -> Vec<(Role, String, String)> {
        expected
            .iter()
            .map(|(role, name, state)| (*role, name.to_string(), state.to_string()))
            .collect()
    }

    /// The reader's focus: the label of the node `update` puts it on.
    fn focused(update: &TreeUpdate) -> Option<String> {
        let (_, node) = update.nodes.iter().find(|(id, _)| *id == update.focus)?;
        node.label().map(str::to_string)
    }

    /// A NAM block's equalizer bands are sliders read with their names and values, among its
    /// knobs, and its output mode a list read with its choice; the first tree is a full one, its
    /// root a container that names nothing, the reader's focus on the first setting.
    #[test]
    fn a_nam_blocks_bands_are_sliders_with_their_names_and_values() {
        with_locale("fr", || {
            let row = CompactSettings::of(&Element::block("amp"), None).unwrap();
            let update = tree(Some(&row), true);
            assert_eq!(
                read(&update),
                reads(&[
                    (Role::Slider, "Gain d’entrée", "0 dB"),
                    (Role::Slider, "Volume de sortie", "0 dB"),
                    (Role::Slider, "Basses", "5"),
                    (Role::Slider, "Médiums", "5"),
                    (Role::Slider, "Aigus", "5"),
                    (Role::ComboBox, "Mode de sortie NAM", "Brut"),
                    (Role::Slider, "Mélange entrée / modèle", "100 %"),
                ])
            );
            assert_eq!(update.tree.as_ref().map(|t| t.root), Some(ROOT));
            let root = &update.nodes.iter().find(|(id, _)| *id == ROOT).unwrap().1;
            assert_eq!(root.role(), Role::GenericContainer);
            assert_eq!(root.label(), None);
            assert_eq!(focused(&update).as_deref(), Some("Gain d’entrée"));
        });
    }

    /// A band changed by a key: the next update gives its new value, on the same node, the
    /// reader's focus kept on it, and no new tree, so that the reader hears the value alone.
    #[test]
    fn a_band_changed_by_a_key_comes_back_with_its_new_value_under_the_same_focus() {
        with_locale("fr", || {
            let mut block = Element::block("amp");
            let mut row = CompactSettings::of(&block, None).unwrap();
            row.press(Key::Right);
            row.press(Key::Right);
            let before = tree(Some(&row), false);
            let Outcome::Changed { descriptor, value } = row.press(Key::Up) else {
                panic!("Up raises the bass");
            };
            block.parameters.set(descriptor, value);
            row.refresh(&block, None);
            let after = tree(Some(&row), false);
            assert!(after.tree.is_none());
            assert_eq!(after.focus, before.focus);
            assert_eq!(focused(&after).as_deref(), Some("Basses"));
            assert_eq!(
                read(&after)[2],
                reads(&[(Role::Slider, "Basses", "5,1")])[0]
            );
            assert_eq!(read(&after).len(), 7);
        });
    }

    /// Each kind of setting has its role: a lane's polarity is a check box read with its state, a
    /// delay's mode a list read with its choice.
    #[test]
    fn a_box_is_read_with_its_state_and_a_list_with_its_choice() {
        with_locale("fr", || {
            let lane = Element::lane("A", vec![]);
            let lane = read(&tree(CompactSettings::of(&lane, None).as_ref(), true));
            assert!(
                lane.contains(&reads(&[(Role::CheckBox, "Inverser la polarité", "unchecked")])[0]),
                "{lane:?}"
            );
            let delay = Element::block_of(Processor::Delay, "d");
            let delay = read(&tree(CompactSettings::of(&delay, None).as_ref(), true));
            assert!(
                delay.contains(&reads(&[(Role::ComboBox, "Mode", "Normal")])[0]),
                "{delay:?}"
            );
        });
    }

    /// On a Mac alone, a box offers VoiceOver its press and a slider its two steps; a list of choices
    /// offers nothing.
    #[test]
    fn the_settings_offer_their_gestures_to_voiceover_alone() {
        with_locale("en", || {
            let delay = Element::block_of(Processor::Delay, "d");
            let update = tree(CompactSettings::of(&delay, None).as_ref(), true);
            let offered = |label: &str| -> Vec<Action> {
                let (_, node) = update
                    .nodes
                    .iter()
                    .find(|(_, node)| node.label() == Some(label))
                    .unwrap();
                [Action::Click, Action::Increment, Action::Decrement]
                    .into_iter()
                    .filter(|action| node.supports_action(*action))
                    .collect()
            };
            let on_a_mac = |actions: &[Action]| match platform::current() {
                Platform::Mac => actions.to_vec(),
                Platform::Windows => Vec::new(),
            };
            assert_eq!(offered("Sync to tempo"), on_a_mac(&[Action::Click]));
            assert_eq!(
                offered("Feedback"),
                on_a_mac(&[Action::Increment, Action::Decrement])
            );
            assert_eq!(offered("Mode"), []);
        });
    }

    /// A selection without settings leaves the root alone, with the focus.
    #[test]
    fn without_settings_the_root_is_alone_and_has_the_focus() {
        let update = tree(None, false);
        assert_eq!(update.nodes.len(), 1);
        assert_eq!(update.focus, ROOT);
        assert!(read(&update).is_empty());
    }
}
