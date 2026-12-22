//! The parameters pane: every setting of the selected node, one row each, in the order Tab reads
//! them. A numeric value is a field where the exact value is typed, a boolean a check box, a
//! choice a drop-down list. Never a slider: JAWS reads a slider's travel as a percentage instead
//! of the value.
//!
//! The pane only shows values and reports what the user does with them, as [`PaneEvent`]s; the
//! window changes the session. Browsing the tree brings the rows up to date in place, without
//! taking the focus and without recreating them while the node has the same settings: nothing
//! is announced.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use namplivi_core::chain::{Chain, Node, NodeId};
use namplivi_core::folder_models::{self, FolderModels};
use namplivi_core::parameters::{self, Descriptor, Kind, Parameters};
use namplivi_core::session::ParameterAddress;
use namplivi_core::text::{fill, t};
use wxdragon::prelude::*;
use wxdragon::sizers::Sizer;
use wxdragon::widgets::scrolled_window::ScrollBarConfig;

use crate::relabel::{relabel_choice, relabel_control};
use crate::value_field::{FieldKey, Then, ValueField};

#[derive(Clone, Debug, PartialEq)]
pub enum PaneEvent {
    /// Up or Down for the fine step, Page Up or Page Down for the coarse one, in a field;
    /// repeated while the key is held. The text typed is accepted first.
    Step {
        address: ParameterAddress,
        text: String,
        direction: i32,
        coarse: bool,
    },
    /// The key was released: the gesture ends.
    StepReleased,
    /// Enter, Tab or Shift+Tab in a field: the text typed, to accept before moving on.
    Commit {
        address: ParameterAddress,
        text: String,
        then: Then,
    },
    /// A box ticked or a choice made.
    Choose {
        address: ParameterAddress,
        value: f64,
    },
    /// Escape in the setting at this address: back to the block, the text typed given up.
    Leave(ParameterAddress),
}

impl PaneEvent {
    /// What `key` asks in the field of the setting at `address`, which holds `text`.
    pub fn of_key(key: FieldKey, address: ParameterAddress, text: String) -> PaneEvent {
        match key {
            FieldKey::Step { direction, coarse } => PaneEvent::Step {
                address,
                text,
                direction,
                coarse,
            },
            FieldKey::StepReleased => PaneEvent::StepReleased,
            FieldKey::Accept(then) => PaneEvent::Commit {
                address,
                text,
                then,
            },
            FieldKey::Leave => PaneEvent::Leave(address),
        }
    }
}

enum Control {
    Field { field: ValueField },
    Toggle(CheckBox),
    List { list: Choice },
}

struct Row {
    descriptor: &'static Descriptor,
    control: Control,
    /// The text that names a field or a list; a check box names itself.
    label: Option<StaticText>,
    /// Whether it acts. Not asked of the control: while a dialog disables the window, wxWidgets
    /// says every control in it disabled.
    active: Cell<bool>,
}

impl Row {
    fn destroy(self) {
        match self.control {
            Control::Field { field } => field.control.destroy(),
            Control::Toggle(toggle) => toggle.destroy(),
            Control::List { list } => list.destroy(),
        }
        if let Some(label) = self.label {
            label.destroy();
        }
    }

    /// Names the row as a node that holds `values` does. Only a name that differs changes.
    fn name(&self, values: &Parameters) {
        let label = self.descriptor.label_on(values);
        match (&self.label, &self.control) {
            (Some(text), _) => relabel_control(text, &label),
            (None, Control::Toggle(toggle)) => relabel_control(toggle, &label),
            (None, _) => {}
        }
    }

    /// Greys the row, or brings it back: a greyed control is skipped by Tab and read unavailable,
    /// and keeps its value.
    fn set_active(&self, active: bool) {
        if self.active.replace(active) != active {
            self.window().enable(active);
            if let Some(label) = &self.label {
                label.enable(active);
            }
        }
    }

    fn window(&self) -> &dyn WxWidget {
        match &self.control {
            Control::Field { field } => &field.control,
            Control::Toggle(toggle) => toggle,
            Control::List { list } => list,
        }
    }

    fn is_active(&self) -> bool {
        self.active.get()
    }

    fn focus(&self) {
        match &self.control {
            Control::Field { field } => field.focus(),
            Control::Toggle(toggle) => toggle.set_focus(),
            Control::List { list } => list.set_focus(),
        }
    }
}

/// The pixels one step of the pane's scroll bar moves.
const SCROLL_STEP: i32 = 10;

/// What the window does with the pane's events.
type Handler = Rc<dyn Fn(PaneEvent)>;

pub struct ParameterPane {
    pub panel: Panel,
    heading: StaticText,
    /// The values the rows show, which some are named after.
    values: RefCell<Parameters>,
    /// Holds the rows and scrolls them: a block may have more settings than the window shows.
    scroller: ScrolledWindow,
    /// The rows' own panel, recreated only when the selected node has other settings.
    rows_panel: RefCell<Option<Panel>>,
    rows: RefCell<Vec<Row>>,
    /// The node whose values the rows show.
    node: Cell<Option<NodeId>>,
    /// The row that has the focus.
    focused: Cell<Option<usize>>,
    /// The row that had it as the window was left; past the last one once it is destroyed.
    left: Cell<Option<usize>>,
    /// The row last used on each node: Enter on the block goes back to it.
    current: RefCell<HashMap<NodeId, &'static str>>,
    /// Values are being shown: the controls' events are not the user's.
    assigning: Cell<bool>,
    events: RefCell<Option<Handler>>,
    me: Weak<ParameterPane>,
}

impl ParameterPane {
    pub fn new(parent: &Panel) -> Rc<ParameterPane> {
        let panel = Panel::builder(parent).build();
        // Otherwise the panel is exposed with its internal name, "panel".
        panel.set_label("");
        let heading = StaticText::builder(&panel)
            .with_label(&heading(None))
            .build();
        let scroller = ScrolledWindow::builder(&panel)
            .with_style(ScrolledWindowStyle::VScroll)
            .build();
        scroller.set_label("");
        crate::platform::keep_tab_off_the_scroll_bars(&scroller);
        scroller.set_sizer(BoxSizer::builder(Orientation::Vertical).build(), true);
        // Shown with rows only: see `fit_scroller`.
        scroller.hide();
        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        sizer.add(&heading, 0, SizerFlag::All, 4);
        sizer.add(&scroller, 1, SizerFlag::Expand, 0);
        panel.set_sizer(sizer, true);
        Rc::new_cyclic(|me| ParameterPane {
            panel,
            heading,
            values: RefCell::default(),
            scroller,
            rows_panel: RefCell::new(None),
            rows: RefCell::new(Vec::new()),
            node: Cell::new(None),
            focused: Cell::new(None),
            left: Cell::new(None),
            current: RefCell::new(HashMap::new()),
            assigning: Cell::new(false),
            events: RefCell::new(None),
            me: me.clone(),
        })
    }

    /// Where the pane's events go: the window.
    pub fn on_event(&self, handler: impl Fn(PaneEvent) + 'static) {
        *self.events.borrow_mut() = Some(Rc::new(handler));
    }

    fn emit(&self, event: PaneEvent) {
        let handler = self.events.borrow().clone();
        if let Some(handler) = handler {
            handler(event);
        }
    }

    /// Whether one of the rows has the focus.
    pub fn has_focus(&self) -> bool {
        self.focused.get().is_some()
    }

    /// The window is no longer the active one: the row that has the focus is the one to come back to.
    pub fn window_left(&self) {
        self.left.set(self.focused.get());
    }

    /// Whether the row the window was left on was destroyed or greyed since.
    pub fn left_row_gone(&self) -> bool {
        let rows = self.rows.borrow();
        self.left
            .take()
            .is_some_and(|index| rows.get(index).is_none_or(|row| !row.is_active()))
    }

    /// The rows from `first` on are being destroyed.
    fn forget_left(&self, first: usize) {
        if self.left.get().is_some_and(|index| index >= first) {
            self.left.set(Some(usize::MAX));
        }
    }

    /// Whether text typed in the focused field waits to be accepted.
    pub fn has_typed(&self) -> bool {
        self.focused_field().is_some_and(|field| field.has_typed())
    }

    fn focused_field(&self) -> Option<ValueField> {
        match &self.rows.borrow().get(self.focused.get()?)?.control {
            Control::Field { field } => Some(field.clone()),
            _ => None,
        }
    }

    /// The focused row's setting, if any.
    pub fn focused_address(&self) -> Option<ParameterAddress> {
        let index = self.focused.get()?;
        self.address(index)
    }

    /// The text that waits to be accepted and its setting: the focused field's, otherwise that of
    /// the first field left with one, as the focus goes with the window.
    pub fn typed(&self) -> Option<(ParameterAddress, String)> {
        let waiting = |index: usize| match &self.rows.borrow().get(index)?.control {
            Control::Field { field } if field.has_typed() => Some((index, field.text())),
            _ => None,
        };
        let (index, text) = self
            .focused
            .get()
            .and_then(waiting)
            .or_else(|| (0..self.rows.borrow().len()).find_map(waiting))?;
        Some((self.address(index)?, text))
    }

    fn address(&self, index: usize) -> Option<ParameterAddress> {
        let node = self.node.get()?;
        let rows = self.rows.borrow();
        Some(ParameterAddress {
            node,
            id: rows.get(index)?.descriptor.id,
        })
    }

    /// Gives the focus to the row last used on the node, or its first, if they are not greyed;
    /// else to the first that is not: `false` when the node has no setting.
    pub fn focus_current(&self) -> bool {
        let Some(node) = self.node.get() else {
            return false;
        };
        let rows = self.rows.borrow();
        let preferred = self.current.borrow().get(&node).copied();
        let index = preferred
            .and_then(|id| rows.iter().position(|r| r.descriptor.id == id))
            .unwrap_or(0);
        let Some(row) = rows
            .get(index)
            .filter(|r| r.is_active())
            .or_else(|| rows.iter().find(|r| r.is_active()))
        else {
            return false;
        };
        row.focus();
        true
    }

    /// Gives the focus to the row of `address`, its text selected: `false` when it is not there or
    /// greyed.
    pub fn focus_row(&self, address: ParameterAddress) -> bool {
        if self.node.get() != Some(address.node) {
            return false;
        }
        let rows = self.rows.borrow();
        let row = rows
            .iter()
            .find(|r| r.descriptor.id == address.id && r.is_active());
        if let Some(row) = row {
            row.focus();
        }
        row.is_some()
    }

    /// Moves to the next or the previous control from the focused field, as Tab does;
    /// [`Then::Stay`] only selects the field's text.
    pub fn navigate(&self, then: Then) {
        let Some(index) = self.focused.get() else {
            return;
        };
        let rows = self.rows.borrow();
        if let Some(Control::Field { field }) = rows.get(index).map(|r| &r.control) {
            field.navigate(then);
        }
    }

    /// Gives up the text typed: the next [`ParameterPane::sync`] shows the value again.
    pub fn give_up_typed(&self) {
        for row in self.rows.borrow().iter() {
            if let Control::Field { field } = &row.control {
                field.give_up_typed();
            }
        }
    }

    /// Shows the settings of the selection in `chain`. The rows are recreated only when the node
    /// has other settings than the ones shown, and then only from the first that differs: a
    /// compressor that changes its type keeps its Type list, and the focus on it. A setting that does
    /// not act with the node's other values is greyed, not removed. A field whose typed text waits
    /// keeps it while it still shows the same setting of the same node. A focused row now greyed
    /// gives the focus to the next active row, or with none after it to the previous one. `false`
    /// when the focus was on a row that no longer exists: the caller puts it elsewhere. `models`:
    /// what the selection offers.
    pub fn sync(
        &self,
        chain: &Chain,
        selection: Option<NodeId>,
        models: Option<&FolderModels>,
    ) -> bool {
        let node = selection.and_then(|id| chain.node(id));
        let descriptors = node.map_or_else(Vec::new, |node| folder_models::shown(node, models));
        if self.node.get() != node.map(|n| n.id) {
            self.give_up_typed();
        }
        self.node.set(node.map(|n| n.id));
        let heading = heading(node);
        if self.heading.get_label() != heading {
            self.heading.set_label(&heading);
        }
        let common = {
            let rows = self.rows.borrow();
            rows.iter()
                .zip(&descriptors)
                .take_while(|(r, d)| r.descriptor == **d)
                .count()
        };
        let same = common == descriptors.len() && common == self.rows.borrow().len();
        let mut kept = true;
        if !same {
            kept = self.focused.get().is_none_or(|index| index < common);
            if common == 0 {
                self.rebuild(&descriptors);
            } else {
                self.replace_after(common, &descriptors);
            }
        }
        if let Some(node) = node {
            // A greyed control cannot keep the focus: a neighbour that acts takes it.
            let greyed = self.focused.get().filter(|&index| {
                kept && self
                    .rows
                    .borrow()
                    .get(index)
                    .is_some_and(|row| !parameters::is_active(node, row.descriptor))
            });
            if greyed.is_some() {
                self.focused.set(None);
                self.give_up_typed();
            }
            self.show_values(node, models);
            if let Some(index) = greyed {
                kept = self.focus_beside(node, index);
            }
        }
        self.fit_scroller();
        self.panel.layout();
        if let Some(parent) = self.panel.get_parent() {
            parent.layout();
        }
        kept
    }

    /// Gives the scroller the height of its rows, where it stands: wxWidgets takes a new height
    /// only when the window's size changes, not when its rows do. Without rows it is hidden: an
    /// empty scrolled window takes the focus itself, an unnamed Tab stop.
    fn fit_scroller(&self) {
        let any = !self.rows.borrow().is_empty();
        if self.scroller.is_shown() != any {
            self.scroller.show(any);
        }
        let height = self
            .rows_panel
            .borrow()
            .as_ref()
            .map_or(0, |rows| rows.get_best_size().height);
        let (_, at) = self.scroller.get_view_start();
        self.scroller.set_scrollbars(ScrollBarConfig {
            pixels_per_unit_x: 0,
            pixels_per_unit_y: SCROLL_STEP,
            no_units_x: 0,
            no_units_y: (height + SCROLL_STEP - 1) / SCROLL_STEP,
            x_pos: 0,
            y_pos: at,
            no_refresh: false,
        });
        self.scroller.layout();
    }

    /// Scrolls the row `index` into view. wxWidgets does it only for the controls right in the
    /// scroller, not for those in a panel of it.
    fn bring_into_view(&self, index: usize) {
        let rows = self.rows.borrow();
        let rows_panel = self.rows_panel.borrow();
        let (Some(row), Some(rows_panel)) = (rows.get(index), rows_panel.as_ref()) else {
            return;
        };
        let control = row.window();
        // Its border included, which its client area leaves out.
        let top = rows_panel.get_position().y + control.get_position().y;
        let below = top + control.get_size().height - self.scroller.get_client_size().height;
        let (_, at) = self.scroller.get_view_start();
        if top < 0 {
            self.scroller
                .scroll_coords(-1, at + top.div_euclid(SCROLL_STEP));
        } else if below > 0 {
            let steps = (below + SCROLL_STEP - 1) / SCROLL_STEP;
            self.scroller.scroll_coords(-1, at + steps);
        }
    }

    /// Gives the focus to the first active row after `index`, else to the last active one before
    /// it: `false` when no row of `node` acts.
    fn focus_beside(&self, node: &Node, index: usize) -> bool {
        let rows = self.rows.borrow();
        let active = |row: &&Row| parameters::is_active(node, row.descriptor);
        let beside = rows
            .iter()
            .skip(index + 1)
            .find(active)
            .or_else(|| rows.iter().take(index).rev().find(active));
        if let Some(row) = beside {
            row.focus();
        }
        beside.is_some()
    }

    fn rebuild(&self, descriptors: &[&'static Descriptor]) {
        self.focused.set(None);
        self.forget_left(0);
        self.rows.borrow_mut().clear();
        if let Some(old) = self.rows_panel.borrow_mut().take() {
            old.destroy();
        }
        if descriptors.is_empty() {
            return;
        }
        let rows_panel = Panel::builder(&self.scroller).build();
        rows_panel.set_label("");
        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        let rows = self.create_rows(&rows_panel, &sizer, descriptors, 0);
        rows_panel.set_sizer(sizer, true);
        if let Some(scroller_sizer) = self.scroller.get_sizer() {
            scroller_sizer.add(&rows_panel, 0, SizerFlag::Expand, 0);
        }
        *self.rows.borrow_mut() = rows;
        *self.rows_panel.borrow_mut() = Some(rows_panel);
    }

    /// Keeps the first `common` rows, which show the same settings as `descriptors`' first, and
    /// recreates the others after them. A destroyed control leaves its sizer, but not the line
    /// that held it with its label: that line stays, empty and without height, until the rows'
    /// panel is recreated.
    fn replace_after(&self, common: usize, descriptors: &[&'static Descriptor]) {
        self.forget_left(common);
        if self.focused.get().is_some_and(|index| index >= common) {
            self.focused.set(None);
        }
        let gone: Vec<Row> = self.rows.borrow_mut().drain(common..).collect();
        for row in gone {
            row.destroy();
        }
        for (row, descriptor) in self.rows.borrow_mut().iter_mut().zip(descriptors) {
            row.descriptor = descriptor;
        }
        let Some(rows_panel) = *self.rows_panel.borrow() else {
            return;
        };
        let Some(sizer) = rows_panel.get_sizer() else {
            return;
        };
        let added = self.create_rows(&rows_panel, &sizer, &descriptors[common..], common);
        self.rows.borrow_mut().extend(added);
        rows_panel.layout();
    }

    /// The rows of `descriptors`, added to `sizer` in `rows_panel`; the first is the pane's row
    /// `first`.
    fn create_rows(
        &self,
        rows_panel: &Panel,
        sizer: &Sizer,
        descriptors: &[&'static Descriptor],
        first: usize,
    ) -> Vec<Row> {
        let mut rows = Vec::new();
        // Created in reading order, each label right before its control, which it names.
        for (offset, &descriptor) in descriptors.iter().enumerate() {
            let index = first + offset;
            let (control, label) = match descriptor.kind {
                Kind::Boolean => {
                    let toggle = CheckBox::builder(rows_panel)
                        .with_label(&descriptor.label())
                        .build();
                    sizer.add(&toggle, 0, SizerFlag::All, 4);
                    (Control::Toggle(toggle), None)
                }
                Kind::Continuous | Kind::Whole => {
                    let (line, label) = labelled(rows_panel, descriptor);
                    let field = ValueField::new(rows_panel);
                    line.add(
                        &label,
                        0,
                        SizerFlag::AlignCenterVertical | SizerFlag::All,
                        4,
                    );
                    line.add(&field.control, 1, SizerFlag::All, 4);
                    sizer.add_sizer(&line, 0, SizerFlag::Expand, 0);
                    (Control::Field { field }, Some(label))
                }
                kind @ (Kind::Choice(_) | Kind::FolderModel) => {
                    let (line, label) = labelled(rows_panel, descriptor);
                    let list = Choice::builder(rows_panel).build();
                    crate::platform::keep_drop_down_from_a_still_pointer(list.get_handle());
                    // The models' names come with them (`sync`).
                    if let Kind::Choice(values) = kind {
                        for value in values {
                            list.append(&descriptor.choice_label(*value));
                        }
                    }
                    line.add(
                        &label,
                        0,
                        SizerFlag::AlignCenterVertical | SizerFlag::All,
                        4,
                    );
                    line.add(&list, 1, SizerFlag::All, 4);
                    sizer.add_sizer(&line, 0, SizerFlag::Expand, 0);
                    (Control::List { list }, Some(label))
                }
            };
            let row = Row {
                descriptor,
                control,
                label,
                active: Cell::new(true),
            };
            self.bind(index, &row);
            rows.push(row);
        }
        rows
    }

    fn show_values(&self, node: &Node, models: Option<&FolderModels>) {
        self.assigning.set(true);
        *self.values.borrow_mut() = node.parameters.clone();
        let rows = self.rows.borrow();
        for (index, row) in rows.iter().enumerate() {
            row.name(&node.parameters);
            row.set_active(parameters::is_active(node, row.descriptor));
            let value = node.parameters.value(row.descriptor);
            match &row.control {
                Control::Field { field } => {
                    let focused = self.focused.get() == Some(index);
                    if !(focused && field.has_typed()) {
                        field.show_selected(&row.descriptor.format(value), focused);
                    }
                }
                Control::Toggle(toggle) => {
                    if toggle.get_value() != (value != 0.0) {
                        toggle.set_value(value != 0.0);
                    }
                }
                Control::List { list } if row.descriptor.kind == Kind::FolderModel => {
                    if let Some(models) = models {
                        relabel_choice(list, &models.names());
                        let at = models.current() as u32;
                        if list.get_selection() != Some(at) {
                            list.set_selection(at);
                        }
                    }
                }
                Control::List { list } => {
                    if let Kind::Choice(values) = row.descriptor.kind
                        && let Some(at) = values.iter().position(|v| *v == value)
                        && list.get_selection() != Some(at as u32)
                    {
                        list.set_selection(at as u32);
                    }
                }
            }
        }
        self.assigning.set(false);
    }

    fn bind(&self, index: usize, row: &Row) {
        let me = self.me.clone();
        let focus_gained = move |event: WindowEventData| {
            if let Some(pane) = me.upgrade() {
                pane.focused.set(Some(index));
                if let Some(address) = pane.address(index) {
                    pane.current.borrow_mut().insert(address.node, address.id);
                }
                pane.bring_into_view(index);
            }
            event.skip(true);
        };
        let me = self.me.clone();
        let focus_lost = move |event: WindowEventData| {
            if let Some(pane) = me.upgrade()
                && pane.focused.get() == Some(index)
            {
                pane.focused.set(None);
            }
            event.skip(true);
        };
        let me = self.me.clone();
        // Escape in a box or a list: back to the block.
        let escape = move |event: WindowEventData| {
            if let WindowEventData::Keyboard(key) = &event
                && key.get_key_code() == Some(WXK_ESCAPE)
                && let Some(pane) = me.upgrade()
                && let Some(address) = pane.address(index)
            {
                event.skip(false);
                pane.emit(PaneEvent::Leave(address));
            }
        };
        match &row.control {
            Control::Field { field } => {
                field.control.on_set_focus(focus_gained);
                field.control.on_kill_focus(focus_lost);
                let me = self.me.clone();
                field.on_key(move |key| {
                    if let Some(pane) = me.upgrade()
                        && let Some(address) = pane.address(index)
                    {
                        pane.emit(PaneEvent::of_key(key, address, pane.field_text(index)));
                    }
                    true
                });
            }
            Control::Toggle(toggle) => {
                toggle.on_set_focus(focus_gained);
                toggle.on_kill_focus(focus_lost);
                toggle.on_key_down(escape);
                let me = self.me.clone();
                let toggle_handle = *toggle;
                toggle.on_toggled(move |_| {
                    if let Some(pane) = me.upgrade()
                        && !pane.assigning.get()
                        && let Some(address) = pane.address(index)
                    {
                        let value = if toggle_handle.get_value() { 1.0 } else { 0.0 };
                        pane.emit(PaneEvent::Choose { address, value });
                    }
                });
            }
            Control::List { list } => {
                list.on_set_focus(focus_gained);
                list.on_kill_focus(focus_lost);
                list.on_key_down(escape);
                let me = self.me.clone();
                let descriptor = row.descriptor;
                let list_handle = *list;
                list.on_selection_changed(move |_| {
                    if let Some(pane) = me.upgrade()
                        && !pane.assigning.get()
                        && let Some(address) = pane.address(index)
                        && let Some(at) = list_handle.get_selection()
                        && let Some(value) = match descriptor.kind {
                            Kind::FolderModel => Some(f64::from(at)),
                            Kind::Choice(values) => values.get(at as usize).copied(),
                            _ => None,
                        }
                    {
                        pane.emit(PaneEvent::Choose { address, value });
                    }
                });
            }
        }
    }

    fn field_text(&self, index: usize) -> String {
        match self.rows.borrow().get(index).map(|r| &r.control) {
            Some(Control::Field { field }) => field.text(),
            _ => String::new(),
        }
    }
}

/// The heading over the settings of `node`, the pane's and the compact row's: whose settings they
/// are, or that the selection has none.
pub(crate) fn heading(node: Option<&Node>) -> String {
    match node {
        Some(node) if !parameters::for_node(node).is_empty() => {
            fill(&t("Settings for {0}"), &[&node.name])
        }
        _ => t("No settings for the selection"),
    }
}

impl crate::relabel::Relabel for ParameterPane {
    /// The rows' names and their lists' values; the heading and the fields' values, which the
    /// language formats, follow at the next [`ParameterPane::sync`].
    fn relabel(&self) {
        self.assigning.set(true);
        for row in self.rows.borrow().iter() {
            row.name(&self.values.borrow());
            if let Control::List { list } = &row.control
                && let Kind::Choice(values) = row.descriptor.kind
            {
                let labels: Vec<String> = values
                    .iter()
                    .map(|value| row.descriptor.choice_label(*value))
                    .collect();
                relabel_choice(list, &labels);
            }
        }
        self.assigning.set(false);
    }
}

/// An empty line and the descriptor's label, for the caller to add to it: the label is
/// created first so that it names the control created next.
fn labelled(parent: &Panel, descriptor: &Descriptor) -> (BoxSizer, StaticText) {
    let label = StaticText::builder(parent)
        .with_label(&descriptor.label())
        .build();
    label.set_min_size(Size::new(260, -1));
    (BoxSizer::builder(Orientation::Horizontal).build(), label)
}
