//! The chain on a Mac: the native outline of wxWidgets' data view control, an `NSOutlineView`,
//! with one column whose cell is a check box titled with the node's name, checked when the node
//! is active. Blocks sit at the first level, lanes under their section, blocks under their lane:
//! VoiceOver reads each row's level, expanded state and check box from AppKit itself.
//!
//! The outline reloads a parent's whole subtree when one of its children comes or goes, and the
//! whole outline for a change at the first level: the selection and the open branches are put
//! back after each change.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use namplivi_core::chain::{Chain, Node, NodeId, NodeKind};
use namplivi_core::chord::{Chord, Key};
use wxdragon::event::MenuEvents;
use wxdragon::prelude::*;
use wxdragon::widgets::dataview::{
    CustomDataViewTreeModel, DataViewCtrl, DataViewItem, DataViewTreeEventHandler, Variant,
};

use crate::check_outline::check_outline;
use crate::platform;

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
        let old = std::mem::replace(&mut *self.shown.chain.borrow_mut(), chain.clone());
        let changes = changes(&old, chain);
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
        for reload in &changes.reloads {
            let parent = reload.parent.map(|p| self.shown.handle(p).cast_const());
            let child = self.shown.handle(reload.child).cast_const();
            // SAFETY: handles of this model, never freed. wxWidgets reloads the parent's
            // children whichever notice it gets.
            unsafe {
                if reload.added {
                    self.model.item_added(parent, child);
                } else {
                    self.model.item_deleted(parent, child);
                }
            }
        }
        let recorded = self.expanded.borrow().clone();
        for id in openings(chain, &recorded, selection) {
            self.expanded.borrow_mut().insert(id, true);
            self.tree.expand(&self.item(id));
        }
        match selection {
            Some(id) if self.selected() != Some(id) => {
                let item = self.item(id);
                self.tree.select(&item);
                self.tree.ensure_visible(&item);
            }
            Some(_) => {}
            None => self.tree.unselect_all(),
        }
        self.shown.release_gone();
        self.syncing.set(false);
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

/// A parent whose children the outline must read again; `None` is the outline itself. `child`
/// is one of its new children if `added`, else one it lost: wxWidgets wants a child named.
#[derive(Debug, PartialEq, Eq)]
struct Reload {
    parent: Option<NodeId>,
    child: NodeId,
    added: bool,
}

/// What the outline must be told when it goes from showing `old` to showing `new`.
#[derive(Debug, PartialEq, Eq)]
struct Changes {
    /// Nodes whose name or state changed.
    values: Vec<NodeId>,
    /// Parents whose children changed, none inside another: reading a parent again reads its
    /// whole subtree.
    reloads: Vec<Reload>,
}

fn ids(nodes: &[Node]) -> Vec<NodeId> {
    nodes.iter().map(|n| n.id).collect()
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
    let reload = |parent: Option<NodeId>, before: &[Node], after: &[Node]| {
        let (child, added) = match (after.first(), before.first()) {
            (Some(first), _) => (first.id, true),
            (None, Some(first)) => (first.id, false),
            (None, None) => return None,
        };
        Some(Reload {
            parent,
            child,
            added,
        })
    };
    let mut reloads = Vec::new();
    if ids(old.roots()) != ids(new.roots()) {
        reloads.extend(reload(None, old.roots(), new.roots()));
    } else {
        let mut reloaded: Vec<NodeId> = Vec::new();
        for node in new.nodes() {
            let Some(before) = old.node(node.id) else {
                continue;
            };
            let inside_one = ancestors(new, node.id).any(|a| reloaded.contains(&a));
            if ids(&before.children) != ids(&node.children) && !inside_one {
                reloaded.push(node.id);
                reloads.extend(reload(Some(node.id), &before.children, &node.children));
            }
        }
    }
    Changes { values, reloads }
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

    #[test]
    fn a_block_added_at_the_first_level_reloads_the_whole_outline() {
        let old = chain();
        let new = edited(&old, |roots| roots.insert(1, block("gate")));
        assert_eq!(
            changes(&old, &new).reloads,
            vec![Reload {
                parent: None,
                child: id(&old, "amp"),
                added: true
            }]
        );
    }

    #[test]
    fn a_block_added_in_a_lane_reloads_that_lane_only() {
        let old = chain();
        let new = edited(&old, |roots| {
            roots[1].children[0].children.push(block("fuzz"))
        });
        assert_eq!(
            changes(&old, &new).reloads,
            vec![Reload {
                parent: Some(id(&old, "a")),
                child: id(&old, "drive"),
                added: true
            }]
        );
    }

    #[test]
    fn a_block_moved_between_lanes_reloads_both_lanes() {
        let old = chain();
        let new = edited(&old, |roots| {
            let drive = roots[1].children[0].children.remove(0);
            roots[1].children[1].children.push(drive);
        });
        let changes = changes(&old, &new);
        // Lane a is emptied: it names the child it lost.
        assert_eq!(
            changes.reloads,
            vec![
                Reload {
                    parent: Some(id(&old, "a")),
                    child: id(&old, "drive"),
                    added: false
                },
                Reload {
                    parent: Some(id(&old, "b")),
                    child: id(&old, "delay"),
                    added: true
                },
            ]
        );
    }

    #[test]
    fn a_lane_added_reloads_its_section_and_not_the_lanes_inside_it() {
        let old = chain();
        let new = edited(&old, |roots| {
            roots[1].children[0].children.push(block("fuzz"));
            roots[1]
                .children
                .push(Node::lane("c", vec![block("chorus")]));
        });
        assert_eq!(
            changes(&old, &new).reloads,
            vec![Reload {
                parent: Some(id(&old, "split")),
                child: id(&old, "a"),
                added: true
            }]
        );
    }

    #[test]
    fn a_rename_or_a_bypass_changes_a_value_and_reloads_nothing() {
        let old = chain();
        let new = edited(&old, |roots| {
            roots[0].name = "amplifier".to_string();
            roots[1].children[1].children[0].bypassed = true;
        });
        let changes = changes(&old, &new);
        assert_eq!(changes.values, vec![id(&old, "amp"), id(&old, "delay")]);
        assert_eq!(changes.reloads, vec![]);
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
