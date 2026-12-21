//! The chain as a native tree: one item per node, its blocks at the first level (the root item is
//! hidden), a check box ticked when the node is active. The tree is brought up to date item by
//! item, never rebuilt, so the focus, the open branches and what the screen reader hears stay
//! put.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use namplivi_core::chain::{Chain, Node, NodeId};
use namplivi_core::chord::Chord;
use namplivi_core::log::LogKind;
use wxdragon::prelude::*;

use crate::{app_log, platform};

pub struct ChainTree {
    pub tree: TreeCtrl,
    root: TreeItemId,
    items: RefCell<HashMap<NodeId, TreeItemId>>,
    /// The chain given to the last `sync`: the next one changes only what differs from it.
    shown: RefCell<Chain>,
    /// Whether each node with children was open, kept while its item is recreated and after the
    /// node leaves the chain, so that undo brings it back as it was. A node never seen with
    /// children opens: what a command creates is shown.
    expanded: RefCell<HashMap<NodeId, bool>>,
    syncing: Cell<bool>,
}

impl ChainTree {
    pub fn new(parent: &Panel) -> ChainTree {
        let tree = TreeCtrl::builder(parent)
            .with_style(
                TreeCtrlStyle::HasButtons
                    | TreeCtrlStyle::LinesAtRoot
                    | TreeCtrlStyle::HideRoot
                    | TreeCtrlStyle::Single,
            )
            .build();
        // The native control wants its check boxes before its first item.
        platform::enable_tree_check_boxes(tree.get_handle());
        let root = tree
            .add_root("", None, None)
            .expect("the tree's hidden root");
        ChainTree {
            tree,
            root,
            items: RefCell::new(HashMap::new()),
            shown: RefCell::new(Chain::empty()),
            expanded: RefCell::new(HashMap::new()),
            syncing: Cell::new(false),
        }
    }

    /// The native tree takes its name from the label before it: nothing to set.
    pub fn set_label(&self, _label: &str) {}

    /// The native tree moves the focus on with Tab itself: never taken here.
    pub fn tab_away(&self, _chord: Chord) -> bool {
        false
    }

    /// The point on the screen beside the selected item's text, where a context menu opened
    /// from the keys shows.
    pub fn beside_selected(&self) -> Option<Point> {
        let item = self.tree.get_selection()?;
        let r = self.tree.get_bounding_rect(&item, true)?;
        Some(self.tree.client_to_screen(Point {
            x: r.x,
            y: r.y + r.height / 2,
        }))
    }

    /// Whether the tree is being brought up to date: its own events are not the user's then.
    pub fn syncing(&self) -> bool {
        self.syncing.get()
    }

    /// The node `item` stands for; `None` for the hidden root, which carries none.
    pub fn node_of(&self, item: &TreeItemId) -> Option<NodeId> {
        self.tree
            .get_custom_data_direct(item)
            .and_then(|data| data.downcast_ref::<NodeId>().copied())
    }

    /// The node of the selected item.
    pub fn selected(&self) -> Option<NodeId> {
        self.tree
            .get_selection()
            .and_then(|item| self.node_of(&item))
    }

    /// Brings the tree to `chain`, with `selection` selected, changing only what differs from
    /// what it shows.
    pub fn sync(&self, chain: &Chain, selection: Option<NodeId>) {
        let between = self
            .selected()
            .zip(selection)
            .and_then(|(was, id)| still_holding(&self.shown.borrow(), chain, was, id));
        if let Some(between) = between {
            self.bring_to(&between, selection);
        }
        self.bring_to(chain, selection);
    }

    fn bring_to(&self, chain: &Chain, selection: Option<NodeId>) {
        self.syncing.set(true);
        {
            let items = self.items.borrow();
            let mut expanded = self.expanded.borrow_mut();
            for (id, item) in items.iter() {
                if self.tree.item_has_children(item) {
                    expanded.insert(*id, self.tree.is_expanded(item));
                }
            }
        }
        // The new selection first, when its item stays: deleting the selected item would
        // otherwise move the native selection, and the screen reader with it, somewhere else.
        let staying = |id: NodeId| {
            self.shown.borrow().locate(id).map(|l| l.parent) == chain.locate(id).map(|l| l.parent)
        };
        if let Some(id) = selection.filter(|id| staying(*id)) {
            self.select(id);
        }
        self.remove_moved_and_deleted(chain);
        // A selected node that moves among its siblings gets a new item. Otherwise a move down
        // recreates the sibling it passed and keeps the selected item: the native selection does
        // not change, and the screen reader says nothing of the move.
        if let Some(id) = selection.filter(|id| staying(*id))
            && self.shown.borrow().locate(id).map(|l| l.index) != chain.locate(id).map(|l| l.index)
            && let Some(node) = self.shown.borrow().node(id)
        {
            self.forget(node, true);
        }
        self.reconcile(&self.root.clone(), chain.roots());
        let checks: Vec<bool> = chain.nodes().iter().map(|n| !n.bypassed).collect();
        let found = platform::set_tree_checks(self.tree.get_handle(), &checks);
        if found != checks.len() {
            app_log::write(
                LogKind::Error,
                &format!("tree: {found} items for {} nodes", checks.len()),
            );
        }
        match selection {
            Some(id) => self.select(id),
            None => self.tree.unselect_all(),
        }
        *self.shown.borrow_mut() = chain.clone();
        self.syncing.set(false);
    }

    fn select(&self, id: NodeId) {
        if self.selected() == Some(id) {
            return;
        }
        if let Some(item) = self.items.borrow().get(&id) {
            self.tree.select_item(item);
            self.tree.ensure_visible(item);
        }
    }

    /// Deletes the items of the nodes gone from `chain` or moved under another parent, with
    /// their subtrees: a native item cannot change parent.
    fn remove_moved_and_deleted(&self, chain: &Chain) {
        let shown = self.shown.borrow();
        let gone =
            |id: NodeId| chain.locate(id).map(|l| l.parent) != shown.locate(id).map(|l| l.parent);
        for node in shown.nodes() {
            let parent_gone = shown
                .locate(node.id)
                .and_then(|l| l.parent)
                .is_some_and(|parent| gone(parent) || !self.items.borrow().contains_key(&parent));
            if gone(node.id) || parent_gone {
                self.forget(node, !parent_gone);
            }
        }
    }

    /// Forgets the item of `node` and of its descendants; deletes it natively if `delete`.
    fn forget(&self, node: &Node, delete: bool) {
        if let Some(item) = self.items.borrow_mut().remove(&node.id)
            && delete
        {
            self.tree.delete(&item);
        }
        for child in &node.children {
            self.forget(child, false);
        }
    }

    /// Makes the children of `parent` the items of `nodes`, in order: items already in place are
    /// kept and renamed if needed, the others are inserted, out-of-order ones recreated.
    fn reconcile(&self, parent: &TreeItemId, nodes: &[Node]) {
        for (index, node) in nodes.iter().enumerate() {
            let at_index = self.child_at(parent, index);
            let existing = self.items.borrow().get(&node.id).cloned();
            let (item, created) = match existing {
                Some(item) if at_index.as_ref().and_then(|i| self.node_of(i)) == Some(node.id) => {
                    let renamed = self
                        .shown
                        .borrow()
                        .node(node.id)
                        .is_none_or(|old| old.name != node.name);
                    if renamed {
                        self.tree.set_item_text(&item, &node.name);
                    }
                    (item, false)
                }
                Some(item) => {
                    // Out of order among its siblings: recreated where it belongs.
                    self.tree.delete(&item);
                    self.forget(node, false);
                    (self.insert(parent, index, node), true)
                }
                None => (self.insert(parent, index, node), true),
            };
            self.reconcile(&item, &node.children);
            let open = self.expanded.borrow().get(&node.id).copied();
            let was_empty =
                (self.shown.borrow().node(node.id)).is_some_and(|n| n.children.is_empty());
            if (created || was_empty) && !node.children.is_empty() && open != Some(false) {
                self.tree.expand(&item);
            }
        }
    }

    fn child_at(&self, parent: &TreeItemId, index: usize) -> Option<TreeItemId> {
        let (mut item, _) = self.tree.get_first_child(parent)?;
        for _ in 0..index {
            item = self.tree.get_next_sibling(&item)?;
        }
        Some(item)
    }

    fn insert(&self, parent: &TreeItemId, index: usize, node: &Node) -> TreeItemId {
        let item = self
            .tree
            .insert_item_before(parent, index, &node.name, None, None)
            .expect("a new tree item");
        self.tree.set_custom_data_direct(&item, node.id);
        self.items.borrow_mut().insert(node.id, item.clone());
        item
    }
}

/// The chain to show between `old`, where `was` is selected, and `new`, where `selection` is, when
/// the item of `was` goes and that of `selection` has yet to come: `new`, with what holds `was`
/// still in its place. The selection then moves before the item it leaves is deleted. Measured:
/// Windows selects a neighbour of a selected item it deletes, which NVDA reads first; with no
/// selection at all, NVDA reads the tree.
fn still_holding(old: &Chain, new: &Chain, was: NodeId, selection: NodeId) -> Option<Chain> {
    let parent = |chain: &Chain, id: NodeId| chain.locate(id).map(|l| l.parent);
    let stays = |id: NodeId| parent(old, id) == parent(new, id);
    if was == selection || stays(selection) {
        return None;
    }
    // The highest node to go among `was` and its parents: the parent of that one stays.
    let mut leaving = None;
    let mut at = Some(was);
    while let Some(id) = at {
        if !stays(id) {
            leaving = Some(id);
        }
        at = old.locate(id)?.parent;
    }
    let leaving = leaving?;
    let place = old.locate(leaving)?;
    let target = new.locate(selection)?;
    let mut held = old.node(leaving)?.clone();
    without(&mut held.children, &|id| {
        id != was && new.node(id).is_some()
    });
    let mut roots = new.roots().to_vec();
    without(&mut roots, &|id| id == was);
    let siblings = match place.parent {
        None => &mut roots,
        Some(parent) => children_of(&mut roots, parent)?,
    };
    // After the item to select, whose index then stays the same once `held` goes.
    let after = target.parent == place.parent && target.index <= place.index;
    let index = (place.index + usize::from(after)).min(siblings.len());
    siblings.insert(index, held);
    let between = Chain::new(roots).ok()?;
    between.node(selection).is_some().then_some(between)
}

/// Takes out of `nodes`, at any depth, those `goes` designates.
fn without(nodes: &mut Vec<Node>, goes: &dyn Fn(NodeId) -> bool) {
    nodes.retain(|node| !goes(node.id));
    for node in nodes {
        without(&mut node.children, goes);
    }
}

fn children_of(nodes: &mut [Node], id: NodeId) -> Option<&mut Vec<Node>> {
    for node in nodes {
        if node.id == id {
            return Some(&mut node.children);
        }
        if let Some(found) = children_of(&mut node.children, id) {
            return Some(found);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(nodes: &[Node]) -> String {
        let name = |n: &Node| match n.children.is_empty() {
            true => n.name.clone(),
            false => format!("{}({})", n.name, names(&n.children)),
        };
        nodes.iter().map(name).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn a_copy_in_parallel_and_its_undo_come_before_the_selected_item_goes() {
        let (amp, cab, room) = (Node::block("amp"), Node::block("cab"), Node::block("room"));
        let copy = cab.duplicate();
        let plain = Chain::new(vec![amp.clone(), cab.clone(), room.clone()]).unwrap();
        let lanes = vec![
            Node::lane("L1", vec![cab.clone()]),
            Node::lane("L2", vec![copy.clone()]),
        ];
        let parallel = Chain::new(vec![amp.clone(), Node::section("P", lanes), room]).unwrap();
        let between =
            |old, new, was, id| still_holding(old, new, was, id).map(|chain| names(chain.roots()));
        assert_eq!(
            between(&plain, &parallel, cab.id, copy.id).as_deref(),
            Some("amp cab P(L1 L2(cab)) room")
        );
        assert_eq!(
            between(&parallel, &plain, copy.id, cab.id).as_deref(),
            Some("amp cab P(L1 L2(cab)) room")
        );
        // The item to select is there already, or the one selected stays.
        assert_eq!(between(&plain, &parallel, cab.id, amp.id), None);
        assert_eq!(between(&plain, &parallel, amp.id, copy.id), None);
    }
}
