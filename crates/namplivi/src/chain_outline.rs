//! The chain on a Mac: the native outline of wxWidgets' data view control, an `NSOutlineView`,
//! with one column whose cell is a check box titled with the node's name, checked when the node
//! is active. Blocks sit at the first level, lanes under their section, blocks under their lane:
//! VoiceOver reads each row's level, expanded state and check box from AppKit itself.
//!
//! The outline is told of each row that comes, goes or moves, and of nothing else: wxWidgets' own
//! notice would reload the parent's whole subtree, or the whole outline for a change at the first
//! level. The open branches are then opened again, which VoiceOver says, and it misses the row
//! that takes the focus.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use namplivi_core::announcements::{CheckToggle, check_state_said};
use namplivi_core::chain::{Chain, Node, NodeId, NodeKind};
use namplivi_core::chord::{Chord, Key};
use namplivi_core::platform::Platform;
use namplivi_core::text::{fill, t};
use wxdragon::event::MenuEvents;
use wxdragon::prelude::*;
use wxdragon::widgets::dataview::{
    CustomDataViewTreeModel, DataViewCtrl, DataViewItem, DataViewTreeEventHandler, Variant,
};

use crate::check_outline::check_outline;
use crate::platform::{self, OutlineQuiet, RowEdit};

/// What wxWidgets names a node's item by. wxWidgets keeps the pointer after the node leaves the
/// chain and may still read it, so a handle is never freed: the handle of a node gone is given to
/// the next new node instead, which keeps their number to the most nodes the chain has held.
struct Handle {
    node: Cell<NodeId>,
    /// Whether a section or a lane held it: AppKit remembers whether such an item was open, and
    /// would open or close a new section or lane given it.
    held_container: Cell<bool>,
}

impl Handle {
    fn node(&self) -> NodeId {
        self.node.get()
    }
}

/// What a press on a node's box calls: the node and the state the box now shows.
type Pressed = Box<dyn Fn(NodeId, bool)>;

/// What the model's callbacks read: the chain as the outline shows it.
struct Shown {
    chain: RefCell<Chain>,
    handles: RefCell<HashMap<NodeId, *mut Handle>>,
    /// Handles of nodes gone from the chain, for the next new nodes.
    spare: RefCell<Vec<*mut Handle>>,
    /// The state a box was pressed to, shown until the next `sync` says what the chain made of
    /// it: VoiceOver reads the box right after its own press.
    pressed_to: RefCell<HashMap<NodeId, bool>>,
    /// The user's press on a node's box, by a click or VoiceOver: the node and its new state.
    pressed: RefCell<Option<Pressed>>,
}

impl Shown {
    fn new() -> Shown {
        Shown {
            chain: RefCell::new(Chain::empty()),
            handles: RefCell::new(HashMap::new()),
            spare: RefCell::new(Vec::new()),
            pressed_to: RefCell::new(HashMap::new()),
            pressed: RefCell::new(None),
        }
    }

    fn handle(&self, id: NodeId) -> *mut Handle {
        if let Some(handle) = self.handles.borrow().get(&id) {
            return *handle;
        }
        let container = self
            .chain
            .borrow()
            .node(id)
            .is_some_and(|n| n.kind != NodeKind::Block);
        let mut spare = self.spare.borrow_mut();
        // SAFETY: every spare handle is a live `Handle`, never freed.
        let fits = |h: &*mut Handle| !container || !unsafe { &**h }.held_container.get();
        let handle = match spare.iter().position(fits) {
            Some(at) => spare.swap_remove(at),
            None => Box::into_raw(Box::new(Handle {
                node: Cell::new(id),
                held_container: Cell::new(false),
            })),
        };
        drop(spare);
        // SAFETY: as above.
        let held = unsafe { &*handle };
        held.node.set(id);
        if container {
            held.held_container.set(true);
        }
        self.handles.borrow_mut().insert(id, handle);
        handle
    }

    /// Hands back the handles of the nodes no longer in the chain. Called once the outline has
    /// been told they left, so that none goes to a new node the same outline is told of.
    fn release_gone(&self) {
        let chain = self.chain.borrow();
        let mut spare = self.spare.borrow_mut();
        self.handles.borrow_mut().retain(|id, handle| {
            let kept = chain.node(*id).is_some();
            if !kept {
                spare.push(*handle);
            }
            kept
        });
    }

    fn node_of(&self, pointer: *const Handle) -> Option<NodeId> {
        self.handles
            .borrow()
            .iter()
            .find(|(_, h)| std::ptr::eq(**h, pointer))
            .map(|(id, _)| *id)
    }

    #[cfg(test)]
    fn handles_made(&self) -> usize {
        self.handles.borrow().len() + self.spare.borrow().len()
    }
}

pub struct ChainTree {
    pub tree: DataViewCtrl,
    model: CustomDataViewTreeModel,
    shown: Rc<Shown>,
    /// Whether each node with children is open, kept while the node leaves the chain so that
    /// undo brings it back as it was. A node never seen with children opens.
    expanded: Rc<RefCell<HashMap<NodeId, bool>>>,
    syncing: Rc<Cell<bool>>,
}

impl ChainTree {
    pub fn new(parent: &Panel) -> ChainTree {
        let shown = Rc::new(Shown::new());
        // SAFETY: every pointer handed to wxWidgets is a `Handle` that is never freed.
        let model = unsafe {
            CustomDataViewTreeModel::new(
                shown.clone(),
                |s: &Rc<Shown>, item: Option<&Handle>| {
                    let parent = s.chain.borrow().locate(item?.node())?.parent?;
                    Some(s.handle(parent))
                },
                |s: &Rc<Shown>, item: Option<&Handle>| match item {
                    None => true,
                    Some(h) => s
                        .chain
                        .borrow()
                        .node(h.node())
                        .is_some_and(|n| n.kind != NodeKind::Block),
                },
                |s: &Rc<Shown>, item: Option<&Handle>| {
                    let ids: Vec<NodeId> = {
                        let chain = s.chain.borrow();
                        let children = match item {
                            None => chain.roots(),
                            Some(h) => chain.node(h.node()).map_or(&[][..], |n| &n.children),
                        };
                        children.iter().map(|n| n.id).collect()
                    };
                    ids.into_iter().map(|id| s.handle(id)).collect()
                },
                |s: &Rc<Shown>, item: Option<&Handle>, _column: u32| {
                    let chain = s.chain.borrow();
                    match item.and_then(|h| chain.node(h.node())) {
                        Some(node) => {
                            let pressed = s.pressed_to.borrow().get(&node.id).copied();
                            Variant::from_check_icon_text(
                                &node.name,
                                pressed.unwrap_or(!node.bypassed),
                            )
                        }
                        None => Variant::from_check_icon_text("", false),
                    }
                },
                Some(
                    |s: &Rc<Shown>, item: Option<&Handle>, _column: u32, value: &Variant| {
                        let (Some(h), Some((_, state))) = (item, value.get_check_icon_text())
                        else {
                            return false;
                        };
                        let active = state == 1;
                        s.pressed_to.borrow_mut().insert(h.node(), active);
                        if let Some(pressed) = s.pressed.borrow().as_ref() {
                            pressed(h.node(), active);
                        }
                        // Not stored by wxWidgets: nothing is redrawn from inside the press.
                        false
                    },
                ),
                None::<fn(&Rc<Shown>, Option<&Handle>, u32) -> bool>,
                None::<fn(&Rc<Shown>, &Handle, &Handle, u32, bool) -> i32>,
            )
        };
        let tree = check_outline(parent, |tree| {
            if let Some(column) = tree.get_column(0) {
                tree.set_expander_column(&column);
            }
            // A section's and a lane's row show their box and name like a block's.
            model.set_container_columns(true);
            tree.associate_model(&model);
        });
        let expanded = Rc::new(RefCell::new(HashMap::new()));
        let syncing = Rc::new(Cell::new(false));
        for open in [true, false] {
            let (shown, expanded, syncing) = (shown.clone(), expanded.clone(), syncing.clone());
            let record = move |item: Option<DataViewItem>| {
                if syncing.get() {
                    return;
                }
                let id = item
                    .and_then(|item| item.get_id::<Handle>())
                    .and_then(|p| shown.node_of(p));
                if let Some(id) = id {
                    expanded.borrow_mut().insert(id, open);
                }
            };
            if open {
                tree.on_item_expanded(move |event| record(event.get_item()));
            } else {
                tree.on_item_collapsed(move |event| record(event.get_item()));
            }
        }
        ChainTree {
            tree,
            model,
            shown,
            expanded,
            syncing,
        }
    }

    /// Names the outline for VoiceOver.
    pub fn set_label(&self, label: &str) {
        platform::outline_set_label(self.tree.get_handle(), label);
    }

    /// Calls `pressed` when the user presses a node's box, by a click or VoiceOver, with the
    /// node and the state the box now shows. Called from inside the press: what it does to the
    /// chain waits for the press to end.
    pub fn on_box_pressed(&self, pressed: impl Fn(NodeId, bool) + 'static) {
        *self.shown.pressed.borrow_mut() = Some(Box::new(pressed));
    }

    /// Calls `pressed` when VoiceOver presses the list as a whole, its cursor on the list and not
    /// on a row. Called from inside the press.
    pub fn on_list_pressed(&self, pressed: fn()) {
        platform::outline_on_press(self.tree.get_handle(), pressed);
    }

    /// Whether the tree is being brought up to date: its own events are not the user's then.
    pub fn syncing(&self) -> bool {
        self.syncing.get()
    }

    /// The node of the selected item.
    pub fn selected(&self) -> Option<NodeId> {
        let item = self.tree.get_selection()?;
        self.shown.node_of(item.get_id::<Handle>()?)
    }

    /// Tab or Shift+Tab, without another modifier, moves the focus on as anywhere else, which the
    /// native outline does not do: whether `chord` was one.
    pub fn tab_away(&self, chord: Chord) -> bool {
        let tab = chord.key == Key::Tab && !chord.ctrl && !chord.mac_control && !chord.alt;
        if tab {
            self.tree.navigate(!chord.shift);
        }
        tab
    }

    /// The point on the screen beside the selected row, where a context menu opened from the
    /// keys shows.
    pub fn beside_selected(&self) -> Option<Point> {
        platform::outline_beside_selected_row(self.tree.get_handle()).map(|(x, y)| Point { x, y })
    }

    /// Calls `asked` when a context menu is asked for: with `true` from a right click, with
    /// `false` from VoiceOver's request (VO-Shift-M), which carries no position.
    pub fn on_menu_asked(&self, mut asked: impl FnMut(bool) + 'static) {
        Menus(self.tree)
            .on_context_menu(move |event| asked(event.get_context_position().is_some()));
    }

    /// The node of the row under the pointer.
    pub fn node_under_pointer(&self) -> Option<NodeId> {
        let pointer = platform::outline_item_under_pointer(self.tree.get_handle())?;
        self.shown.node_of(pointer.cast())
    }

    /// Brings the outline to `chain`, with `selection` selected.
    pub fn sync(&self, chain: &Chain, selection: Option<NodeId>) {
        self.syncing.set(true);
        let was = self.selected();
        let handle = self.tree.get_handle();
        let old = std::mem::replace(&mut *self.shown.chain.borrow_mut(), chain.clone());
        let changes = changes(&old, chain);
        let told = told_text(&old, chain, was, selection);
        let pressed: Vec<NodeId> = self
            .shown
            .pressed_to
            .borrow_mut()
            .drain()
            .map(|(id, _)| id)
            .collect();
        for id in changes.values.iter().chain(&pressed) {
            // SAFETY: a handle of this model, never freed.
            unsafe {
                self.model
                    .item_value_changed(self.shown.handle(*id).cast_const(), 0)
            };
        }
        let quiet = OutlineQuiet::new(handle);
        quiet.set(told.is_some());
        self.apply(&changes.children);
        // The rows opened here are not the user's doing: VoiceOver would say each.
        quiet.set(true);
        let recorded = self.expanded.borrow().clone();
        for id in openings(chain, &recorded, selection) {
            self.expanded.borrow_mut().insert(id, true);
            if !self.is_open(Some(id)) {
                self.tree.expand(&self.item(id));
            }
        }
        quiet.set(told.is_some());
        match selection {
            Some(id) if self.selected() != Some(id) => {
                let item = self.item(id);
                self.tree.select(&item);
                self.tree.ensure_visible(&item);
            }
            Some(_) => {}
            None => self.tree.unselect_all(),
        }
        drop(quiet);
        if let Some(text) = told {
            platform::outline_say(handle, &text);
        }
        self.shown.release_gone();
        self.syncing.set(false);
    }

    /// Brings the rows to the new children: one by one under a parent that shows them, by a
    /// reload nobody sees under a closed one.
    fn apply(&self, children: &[Children]) {
        let (open, closed): (Vec<&Children>, Vec<&Children>) =
            children.iter().partition(|c| self.is_open(c.parent));
        let pointer = |c: &Children| {
            c.parent
                .map(|id| self.shown.handle(id).cast::<std::ffi::c_void>())
        };
        let removals = open
            .iter()
            .flat_map(|c| c.gone.iter().map(|at| (pointer(c), RowEdit::Remove(*at))));
        let others = open
            .iter()
            .flat_map(|c| c.edits.iter().map(|edit| (pointer(c), *edit)));
        // Every removal first: the row of a node that goes from a lane to another is never asked
        // for under both.
        let edits: Vec<_> = removals.chain(others).collect();
        platform::outline_edit_rows(self.tree.get_handle(), &edits);
        for c in closed {
            let parent = c.parent.map(|p| self.shown.handle(p).cast_const());
            let child = self.shown.handle(c.named).cast_const();
            // SAFETY: handles of this model, never freed. wxWidgets wants a child named, and
            // reloads the parent's children whichever it is.
            unsafe { self.model.item_added(parent, child) };
        }
    }

    /// Whether the rows of `parent`'s children are there, seen or scrolled away: the first level's
    /// always are.
    fn is_open(&self, parent: Option<NodeId>) -> bool {
        parent.is_none_or(|id| {
            platform::outline_is_open(self.tree.get_handle(), self.shown.handle(id).cast())
        })
    }

    fn item(&self, id: NodeId) -> DataViewItem {
        // SAFETY: a handle of this model, never freed.
        unsafe { DataViewItem::from_id_ptr(self.shown.handle(id).cast_const()) }
    }
}

/// The outline as wxDragon's menu events see it, which it does not offer on a data view control.
struct Menus(DataViewCtrl);

impl WxEvtHandler for Menus {
    unsafe fn get_event_handler_ptr(&self) -> *mut wxdragon::ffi::wxd_EvtHandler_t {
        // SAFETY: the control's own handler, alive as long as the control.
        unsafe { self.0.get_event_handler_ptr() }
    }
}

impl MenuEvents for Menus {}

/// How the children of a parent change; `None` is the outline itself, whose children are the first
/// level's nodes.
#[derive(Debug, PartialEq, Eq)]
struct Children {
    parent: Option<NodeId>,
    /// One of its children, new if it has any, else old.
    named: NodeId,
    /// The places of the children that leave, from the last to the first.
    gone: Vec<usize>,
    /// Once those have left, the children that come or move, from the first place to the last:
    /// each takes the place it has in the end.
    edits: Vec<RowEdit>,
}

/// What the outline must be told when it goes from showing `old` to showing `new`.
#[derive(Debug, PartialEq, Eq)]
struct Changes {
    /// Nodes whose name or state changed.
    values: Vec<NodeId>,
    /// Parents whose children changed, parents first. A node that comes to a parent comes with
    /// everything under it.
    children: Vec<Children>,
}

fn changes(old: &Chain, new: &Chain) -> Changes {
    let values = new
        .nodes()
        .into_iter()
        .filter(|n| {
            old.node(n.id)
                .is_some_and(|o| o.name != n.name || o.bypassed != n.bypassed)
        })
        .map(|n| n.id)
        .collect();
    let mut children = Vec::new();
    children_changes(None, old.roots(), new.roots(), &mut children);
    Changes { values, children }
}

/// Adds to `found` how the children of `parent` go from `old` to `new`, then those of each child
/// it keeps.
fn children_changes(parent: Option<NodeId>, old: &[Node], new: &[Node], found: &mut Vec<Children>) {
    let stays = |id: NodeId| new.iter().any(|n| n.id == id);
    let gone: Vec<usize> = (0..old.len())
        .rev()
        .filter(|at| !stays(old[*at].id))
        .collect();
    let mut shown: Vec<NodeId> = old.iter().map(|n| n.id).filter(|id| stays(*id)).collect();
    let mut edits = Vec::new();
    for (at, node) in new.iter().enumerate() {
        if shown.get(at) == Some(&node.id) {
            continue;
        }
        match shown.iter().position(|id| *id == node.id) {
            Some(from) => {
                shown.remove(from);
                edits.push(RowEdit::Move { from, to: at });
            }
            None => edits.push(RowEdit::Insert(at)),
        }
        shown.insert(at, node.id);
    }
    if let Some(named) = new.first().or(old.first())
        && !(gone.is_empty() && edits.is_empty())
    {
        found.push(Children {
            parent,
            named: named.id,
            gone,
            edits,
        });
    }
    for node in new {
        if let Some(before) = old.iter().find(|o| o.id == node.id) {
            children_changes(Some(node.id), &before.children, &node.children, found);
        }
    }
}

/// What VoiceOver must be told of the selection when the outline goes from showing `old` with `was`
/// selected to showing `new` with `selection`; `None` when it reads the row by itself. It then hears
/// nothing of the change itself. Measured: the same row selected at another place, it may or may not
/// read again; nor does it always read a section or a lane that an edit selects after another, nor
/// a block that an edit selects after one of the same name, as a copy in parallel and its undo do.
fn told_text(
    old: &Chain,
    new: &Chain,
    was: Option<NodeId>,
    selection: Option<NodeId>,
) -> Option<String> {
    let (was, id) = (was?, selection?);
    if was == id {
        return (old.locate(id) != new.locate(id)).then(|| moved_text(old, new, id));
    }
    let (left, node) = (old.node(was)?, new.node(id)?);
    let ids = |chain: &Chain| -> Vec<NodeId> { chain.nodes().iter().map(|n| n.id).collect() };
    if ids(old) == ids(new) {
        return None;
    }
    match (left.kind, node.kind) {
        (NodeKind::Block, NodeKind::Block) if left.name == node.name => {
            let lane = new.locate(id).and_then(|l| l.parent);
            Some(named_in(node, lane.and_then(|lane| new.node(lane))))
        }
        (NodeKind::Block, _) | (_, NodeKind::Block) => None,
        _ => {
            let state = check_state_said(Platform::Mac, CheckToggle::Space, !node.bypassed);
            Some(fill(
                &t("{0}, {1}"),
                &[&node.name, &state.unwrap_or_default()],
            ))
        }
    }
}

/// What is said of the node `id` moved between `old` and `new`: its name, then the lane it arrives
/// in when it comes from elsewhere, in the words of their rows.
fn moved_text(old: &Chain, new: &Chain, id: NodeId) -> String {
    let parent = |chain: &Chain| chain.locate(id).and_then(|l| l.parent);
    let lane = parent(new)
        .filter(|lane| parent(old) != Some(*lane))
        .and_then(|lane| new.node(lane));
    new.node(id)
        .map_or_else(String::new, |node| named_in(node, lane))
}

/// The name of `node`, then that of `lane`, in the words of their rows.
fn named_in(node: &Node, lane: Option<&Node>) -> String {
    match lane {
        Some(lane) => fill(&t("{0}, {1}"), &[&node.name, &lane.name]),
        None => node.name.clone(),
    }
}

/// The parents of `id` in `chain`, nearest first.
fn ancestors(chain: &Chain, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
    std::iter::successors(chain.locate(id).and_then(|l| l.parent), |p| {
        chain.locate(*p).and_then(|l| l.parent)
    })
}

/// The nodes with children to open, parents first: those not recorded closed, and every parent
/// of `selection`, which must have a row to be selected. A node under a closed one stays as
/// the user left it, out of sight.
fn openings(
    chain: &Chain,
    recorded: &HashMap<NodeId, bool>,
    selection: Option<NodeId>,
) -> Vec<NodeId> {
    let path: Vec<NodeId> = selection
        .map(|id| ancestors(chain, id).collect())
        .unwrap_or_default();
    let mut open = Vec::new();
    for node in chain.nodes() {
        if node.children.is_empty() {
            continue;
        }
        let shown = chain
            .locate(node.id)
            .and_then(|l| l.parent)
            .is_none_or(|parent| open.contains(&parent));
        let wanted = recorded.get(&node.id) != Some(&false) || path.contains(&node.id);
        if shown && wanted {
            open.push(node.id);
        }
    }
    open
}

#[cfg(test)]
mod tests {
    use super::*;
    use namplivi_core::text::with_locale;

    fn block(name: &str) -> Node {
        Node::block(name)
    }

    /// amp, then a section of two lanes (a: drive; b: delay), then reverb.
    fn chain() -> Chain {
        Chain::new(vec![
            block("amp"),
            Node::section(
                "split",
                vec![
                    Node::lane("a", vec![block("drive")]),
                    Node::lane("b", vec![block("delay")]),
                ],
            ),
            block("reverb"),
        ])
        .expect("a chain")
    }

    fn id(chain: &Chain, name: &str) -> NodeId {
        chain
            .nodes()
            .into_iter()
            .find(|n| n.name == name)
            .expect(name)
            .id
    }

    /// `chain` with `change` applied to a copy of its first-level nodes.
    fn edited(chain: &Chain, change: impl FnOnce(&mut Vec<Node>)) -> Chain {
        let mut roots = chain.roots().to_vec();
        change(&mut roots);
        Chain::new(roots).expect("an edited chain")
    }

    /// `shown` brought to `chain`, as `ChainTree::sync` does: every node named, then the nodes
    /// gone handed back.
    fn show(shown: &Shown, chain: Chain) {
        *shown.chain.borrow_mut() = chain.clone();
        for node in chain.nodes() {
            shown.handle(node.id);
        }
        shown.release_gone();
    }

    #[test]
    fn blocks_added_and_deleted_over_and_over_keep_as_many_handles_as_the_chain_holds() {
        let shown = Shown::new();
        let first = chain();
        show(&shown, first.clone());
        let held = shown.handles_made();
        for _ in 0..1000 {
            let added = edited(&first, |roots| roots.push(block("fuzz")));
            show(&shown, added);
            show(&shown, first.clone());
        }
        assert_eq!(shown.handles_made(), held + 1);
    }

    #[test]
    fn a_handle_a_section_or_lane_held_never_names_a_new_section_or_lane() {
        let shown = Shown::new();
        let first = chain();
        show(&shown, first.clone());
        let containers = |chain: &Chain| -> Vec<*mut Handle> {
            chain
                .nodes()
                .into_iter()
                .filter(|n| n.kind != NodeKind::Block)
                .map(|n| shown.handle(n.id))
                .collect()
        };
        let old = containers(&first);
        // The section and its lanes leave, a new one comes.
        let without = edited(&first, |roots| {
            roots.remove(1);
        });
        show(&shown, without.clone());
        let again = edited(&without, |roots| {
            roots.push(Node::section(
                "split 2",
                vec![
                    Node::lane("c", vec![block("chorus")]),
                    Node::lane("d", vec![block("phaser")]),
                ],
            ))
        });
        show(&shown, again.clone());
        for handle in containers(&again) {
            assert!(!old.contains(&handle));
        }
    }

    /// The edits of `parent`'s children, asserted to be the only ones.
    fn only_edits(old: &Chain, new: &Chain, parent: Option<&str>) -> (Vec<usize>, Vec<RowEdit>) {
        let mut children = changes(old, new).children;
        assert_eq!(children.len(), 1, "{children:#?}");
        let only = children.remove(0);
        assert_eq!(only.parent, parent.map(|name| id(old, name)));
        (only.gone, only.edits)
    }

    #[test]
    fn a_block_added_is_one_row_that_comes() {
        let old = chain();
        let first_level = edited(&old, |roots| roots.insert(1, block("gate")));
        assert_eq!(
            only_edits(&old, &first_level, None),
            (vec![], vec![RowEdit::Insert(1)])
        );
        let in_a_lane = edited(&old, |roots| {
            roots[1].children[0].children.push(block("fuzz"))
        });
        assert_eq!(
            only_edits(&old, &in_a_lane, Some("a")),
            (vec![], vec![RowEdit::Insert(1)])
        );
    }

    #[test]
    fn a_node_moved_among_its_siblings_is_one_row_that_moves() {
        let old = chain();
        let moved = edited(&old, |roots| roots.swap(1, 2));
        assert_eq!(
            only_edits(&old, &moved, None),
            (vec![], vec![RowEdit::Move { from: 2, to: 1 }])
        );
    }

    #[test]
    fn a_block_moved_is_said_with_its_lane_only_when_it_arrives_there_from_elsewhere() {
        let old = chain();
        let drive = id(&old, "drive");
        let said = |from: &Chain, to: &Chain| with_locale("en", || moved_text(from, to, drive));
        let other_lane = edited(&old, |roots| {
            let drive = roots[1].children[0].children.remove(0);
            roots[1].children[1].children.push(drive);
        });
        assert_eq!(said(&old, &other_lane), "drive, b");
        assert_eq!(said(&other_lane, &old), "drive, a");
        let up = edited(&other_lane, |roots| {
            roots[1].children[1].children.swap(0, 1)
        });
        assert_eq!(said(&other_lane, &up), "drive");
        let first_level = edited(&old, |roots| {
            let drive = roots[1].children[0].children.remove(0);
            roots.push(drive);
        });
        assert_eq!(said(&old, &first_level), "drive");
    }

    #[test]
    fn a_lane_or_a_section_an_edit_selects_after_another_is_told_with_its_box() {
        let old = edited(&chain(), |roots| {
            roots[1].children[1].bypassed = true;
            roots.push(Node::section(
                "other",
                vec![Node::lane("c", vec![block("chorus")])],
            ));
        });
        let told = |from: &Chain, to: &Chain, was: &str, now: &str| {
            with_locale("en", || {
                told_text(from, to, Some(id(from, was)), Some(id(to, now)))
            })
        };
        let without_a = edited(&old, |roots| {
            roots[1].children.remove(0);
        });
        assert_eq!(
            told(&old, &without_a, "a", "b").as_deref(),
            Some("b, Unchecked.")
        );
        // Undone: the lane comes back where b was.
        assert_eq!(
            told(&without_a, &old, "b", "a").as_deref(),
            Some("a, Checked.")
        );
        let without_split = edited(&old, |roots| {
            roots.remove(1);
        });
        assert_eq!(
            told(&old, &without_split, "split", "other").as_deref(),
            Some("other, Checked.")
        );
        // VoiceOver reads these by itself: a block, and a selection that moves with no edit.
        assert_eq!(told(&old, &without_split, "split", "reverb"), None);
        assert_eq!(told(&old, &old, "a", "b"), None);
    }

    #[test]
    fn a_copy_in_parallel_is_told_with_its_lane_and_its_undo_tells_the_original() {
        let old = chain();
        let copy = Node::block("reverb");
        let new = edited(&old, |roots| {
            let reverb = roots.pop().unwrap();
            roots.push(Node::section(
                "Parallel",
                vec![
                    Node::lane("Lane", vec![reverb]),
                    Node::lane("Lane (2)", vec![copy.clone()]),
                ],
            ));
        });
        let said = with_locale("en", || {
            told_text(&old, &new, Some(id(&old, "reverb")), Some(copy.id))
        });
        assert_eq!(said.as_deref(), Some("reverb, Lane (2)"));
        let undone = told_text(&new, &old, Some(copy.id), Some(id(&old, "reverb")));
        assert_eq!(undone.as_deref(), Some("reverb"));
        // A new block of another name VoiceOver reads by itself.
        let added = edited(&old, |roots| roots.push(block("room")));
        let room = id(&added, "room");
        let said = told_text(&old, &added, Some(id(&old, "reverb")), Some(room));
        assert_eq!(said, None);
    }

    #[test]
    fn rows_that_leave_go_from_the_last_before_the_others_take_their_place() {
        let old = chain();
        let new = edited(&old, |roots| {
            roots.remove(2);
            roots.remove(0);
            roots.insert(0, block("gate"));
            roots.push(block("room"));
        });
        assert_eq!(
            only_edits(&old, &new, None),
            (vec![2, 0], vec![RowEdit::Insert(0), RowEdit::Insert(2)])
        );
    }

    #[test]
    fn a_block_moved_between_lanes_leaves_one_and_comes_to_the_other() {
        let old = chain();
        let new = edited(&old, |roots| {
            let drive = roots[1].children[0].children.remove(0);
            roots[1].children[1].children.push(drive);
        });
        // Lane a is emptied: it names the child it lost.
        assert_eq!(
            changes(&old, &new).children,
            vec![
                Children {
                    parent: Some(id(&old, "a")),
                    named: id(&old, "drive"),
                    gone: vec![0],
                    edits: vec![],
                },
                Children {
                    parent: Some(id(&old, "b")),
                    named: id(&old, "delay"),
                    gone: vec![],
                    edits: vec![RowEdit::Insert(1)],
                },
            ]
        );
    }

    #[test]
    fn a_lane_added_comes_with_its_blocks() {
        let old = chain();
        let new = edited(&old, |roots| {
            roots[1]
                .children
                .push(Node::lane("c", vec![block("chorus")]));
        });
        assert_eq!(
            only_edits(&old, &new, Some("split")),
            (vec![], vec![RowEdit::Insert(2)])
        );
    }

    #[test]
    fn a_rename_or_a_bypass_changes_a_value_and_no_row() {
        let old = chain();
        let new = edited(&old, |roots| {
            roots[0].name = "amplifier".to_string();
            roots[1].children[1].children[0].bypassed = true;
        });
        let changes = changes(&old, &new);
        assert_eq!(changes.values, vec![id(&old, "amp"), id(&old, "delay")]);
        assert_eq!(changes.children, vec![]);
    }

    #[test]
    fn a_node_never_seen_opens_and_a_closed_one_keeps_its_lanes_out_of_sight() {
        let chain = chain();
        let (split, a, b) = (id(&chain, "split"), id(&chain, "a"), id(&chain, "b"));
        assert_eq!(openings(&chain, &HashMap::new(), None), vec![split, a, b]);
        let closed = HashMap::from([(split, false)]);
        assert_eq!(openings(&chain, &closed, None), vec![]);
        let lane_closed = HashMap::from([(b, false)]);
        assert_eq!(openings(&chain, &lane_closed, None), vec![split, a]);
    }

    #[test]
    fn a_selection_inside_a_closed_branch_opens_the_way_to_it() {
        let chain = chain();
        let (split, a, b) = (id(&chain, "split"), id(&chain, "a"), id(&chain, "b"));
        let closed = HashMap::from([(split, false), (a, false), (b, false)]);
        assert_eq!(
            openings(&chain, &closed, Some(id(&chain, "drive"))),
            vec![split, a]
        );
    }
}
