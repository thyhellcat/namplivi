//! What the dialog keeps of its tabs, a list of tones each, while it is open: the text of its
//! filter, the tones received and the one selected. Coming back to a tab finds them again with
//! nothing asked. The search's own tones are kept longer, by its [`SearchMemory`]: only its text as
//! typed is kept here.
//!
//! [`SearchMemory`]: super::tones::SearchMemory

use super::tones::{Choices, List, Listing};

#[derive(Debug, Default)]
struct Tab {
    /// The text of its field as left; `None` before the first visit.
    text: Option<String>,
    listing: Option<Listing>,
    selected: Option<u64>,
}

#[derive(Debug, Default)]
pub struct Tabs([Tab; List::ALL.len()]);

impl Tabs {
    /// The tab of `list` is left, with `text` in its field, showing `listing`, the tone `selected`
    /// selected in it.
    pub fn leave(
        &mut self,
        list: List,
        text: &str,
        listing: Option<Listing>,
        selected: Option<u64>,
    ) {
        self.0[list.index()] = Tab {
            text: Some(text.to_string()),
            listing: listing.filter(|_| list != List::Search),
            selected,
        };
    }

    /// The text of the field of `list`, once its tab was left.
    pub fn text(&self, list: List) -> Option<&str> {
        self.0[list.index()].text.as_deref()
    }

    /// The tones kept for the list of `choices`, unless they were asked for with other choices.
    pub fn kept(&self, choices: &Choices) -> Option<&Listing> {
        self.0[choices.list.index()]
            .listing
            .as_ref()
            .filter(|listing| listing.query.choices.as_asked() == choices.as_asked())
    }

    /// The tone selected in `list` as its tab was left.
    pub fn selected(&self, list: List) -> Option<u64> {
        self.0[list.index()].selected
    }

    /// A list received once its tab was left: kept if it is still what its field asks for.
    pub fn received(&mut self, listing: Listing) {
        let list = listing.query.choices.list;
        let tab = &mut self.0[list.index()];
        let asked = tab.text.as_deref().unwrap_or_default().trim();
        if list != List::Search && listing.query.filter.trim() == asked {
            tab.listing = Some(listing);
        }
    }

    /// The tones of `list` are no longer those of the service: its tab asks for them again.
    pub fn forget(&mut self, list: List) {
        self.0[list.index()].listing = None;
    }

    /// Another account, maybe: every tab asks for its tones again.
    pub fn forget_all(&mut self) {
        List::ALL.iter().for_each(|list| self.forget(*list));
    }

    /// The tone `id` added to the favorites or removed from them while another tab than the
    /// favorites' is shown: the lists kept say so, and the favorites are asked for again.
    pub fn set_favorite(&mut self, id: u64, favorite: bool) {
        for listing in self.0.iter_mut().filter_map(|tab| tab.listing.as_mut()) {
            listing.set_favorite(id, favorite);
        }
        self.forget(List::Favorited);
    }
}
