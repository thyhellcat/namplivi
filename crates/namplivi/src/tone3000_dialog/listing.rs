//! The list of tones shown: its pages asked for and received, the search's results kept from one
//! opening to the next, and the selection. A page of a list replaced since is dropped.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use namplivi_core::tone3000::tones::{
    Arrival, Choices, List, Listing, Page, Query, SearchMemory, count_text,
};
use namplivi_core::tone3000::{Error, Service, Session};
use wxdragon::prelude::*;

use super::controls::Controls;
use super::sign_in::session_ended;
use super::{Outcome, download};

/// The lists' side of the dialog: the session the requests use, the list shown, and the load
/// under way.
pub(super) struct Browse {
    /// The session of the account signed in, which every request shares.
    pub(super) session: Option<Arc<Session>>,
    /// The choices in force, which the drop-down lists show.
    pub(super) choices: Choices,
    /// The list shown, once one was received.
    pub(super) listing: Option<Listing>,
    /// The number of the list asked for last: a page of another one is dropped.
    pub(super) load: u64,
    /// Whether a page is on its way: a list asks for one page at a time.
    pub(super) loading: bool,
    /// How many files of each tone are in the models folder and the impulse responses folder,
    /// by tone identifier.
    pub(super) on_disk: HashMap<u64, usize>,
}

/// A page of a list, with the number of the list it belongs to.
struct Loaded {
    load: u64,
    /// Whether it is the first page, which replaces the list shown.
    first: bool,
    query: Query,
    result: Result<Page, Error>,
}

/// What asks for the lists and shows them.
pub(super) struct Lists {
    controls: Rc<Controls>,
    browse: Rc<RefCell<Browse>>,
    search: Rc<RefCell<SearchMemory>>,
    on: Rc<dyn Fn(&Outcome)>,
    base: String,
    sender: Sender<Loaded>,
    receiver: Receiver<Loaded>,
}

impl Lists {
    pub(super) fn new(
        controls: Rc<Controls>,
        browse: Rc<RefCell<Browse>>,
        search: Rc<RefCell<SearchMemory>>,
        on: Rc<dyn Fn(&Outcome)>,
        base: &str,
    ) -> Rc<Lists> {
        let (sender, receiver) = channel();
        let me = Rc::new(Lists {
            controls,
            browse,
            search,
            on,
            base: base.to_string(),
            sender,
            receiver,
        });
        me.bind();
        me
    }

    fn bind(self: &Rc<Self>) {
        let me = self.clone();
        self.controls.tones.list.on_selection_changed(move |_| {
            let next = {
                let state = me.browse.borrow();
                me.controls.tones.show_sheet(state.listing.as_ref());
                me.remember_selection(&state);
                // Arriving at the last tone asks for the next page, one at a time.
                let tones = me.controls.tones.list;
                let at_end = tones.get_selection().map(|i| i + 1) == Some(tones.get_count());
                state
                    .listing
                    .as_ref()
                    .and_then(Listing::next_page)
                    .filter(|_| at_end && !state.loading)
            };
            if let Some(page) = next {
                me.request(Some(page));
            }
        });
    }

    /// Asks for a list: `None` for the first page of the list whose choices the dialog shows,
    /// which replaces the list shown once it arrives; `Some(page)` for a page of the list shown,
    /// which adds to it.
    pub(super) fn request(&self, more: Option<u32>) {
        let mut state = self.browse.borrow_mut();
        let Some(session) = state.session.clone() else {
            // Only a first page comes from a gesture; a later one follows the arrows.
            if more.is_none() {
                drop(state);
                (self.on)(&Outcome::NoSession);
            }
            return;
        };
        let first = more.is_none();
        let query = if first {
            state.load += 1;
            let query = Query {
                choices: state.choices,
                filter: self.controls.filters.filter.get_value(),
            };
            let text_before = self.search.borrow().text().to_string();
            self.search.borrow_mut().asked(&query);
            if self.search.borrow().text() != text_before {
                (self.on)(&Outcome::Searched);
            }
            // The search is asked for only with its text: TONE3000 limits its rate strictly.
            if query.choices.list == List::Search && query.filter.trim().is_empty() {
                state.listing = None;
                state.loading = false;
                self.controls.tones.show_nothing();
                return;
            }
            query
        } else {
            match &state.listing {
                Some(listing) => listing.query.clone(),
                None => return,
            }
        };
        state.loading = true;
        let (load, base, sender) = (state.load, self.base.clone(), self.sender.clone());
        let page = more.unwrap_or(1);
        std::thread::spawn(move || {
            let result = Service::new(&base).tones(&session, &query, page);
            let _ = sender.send(Loaded {
                load,
                first,
                query,
                result,
            });
        });
    }

    /// The list the dialog comes to, at opening once signed in or `chosen` in the "List" menu: the
    /// search's results kept, or its text waiting for Enter, with nothing asked, or its text
    /// searched again when the choices changed since; any other list is asked for. At opening, the
    /// search's field or its tones take the focus; chosen in the menu, the focus stays there and
    /// the count of the results kept is said, as a list asked for says its own, or, without a
    /// session, that it ended, as any list asked for then says.
    pub(super) fn open(&self, chosen: bool) {
        let memory = self.search.borrow().clone();
        let (choices, signed_in) = {
            let state = self.browse.borrow();
            (state.choices, state.session.is_some())
        };
        match memory.arrival(&choices) {
            Arrival::Ask => self.request(None),
            Arrival::Kept {
                text,
                results,
                selected,
            } => {
                self.controls.filters.filter.set_value(text);
                self.show_listing(results.clone(), selected);
                if !chosen {
                    self.controls.tones.list.set_focus();
                } else if signed_in {
                    (self.on)(&Outcome::Listed(count_text(results.count())));
                } else {
                    (self.on)(&Outcome::NoSession);
                }
            }
            Arrival::Again { text } => {
                self.controls.filters.filter.set_value(text);
                self.show_nothing();
                self.request(None);
            }
            Arrival::Waiting { text } => {
                self.controls.filters.filter.set_value(text);
                self.show_nothing();
                if !chosen {
                    self.controls.filters.filter.set_focus();
                } else if !signed_in {
                    (self.on)(&Outcome::NoSession);
                }
            }
        }
    }

    /// No list: the search waiting for its text, or about to come.
    fn show_nothing(&self) {
        {
            let mut state = self.browse.borrow_mut();
            state.listing = None;
            state.loading = false;
        }
        self.controls.tones.show_nothing();
    }

    /// The pages received, read by the dialog's timer.
    pub(super) fn poll(&self) {
        while let Ok(loaded) = self.receiver.try_recv() {
            self.receive(loaded);
        }
    }

    /// A page received: the list shown replaced by a first page, or lengthened by a later one, the
    /// selection kept on its tone. A failure leaves the list shown as it was.
    fn receive(&self, loaded: Loaded) {
        let Loaded {
            load,
            first,
            query,
            result,
        } = loaded;
        if load != self.browse.borrow().load {
            return;
        }
        self.browse.borrow_mut().loading = false;
        let page = match result {
            Ok(page) => page,
            Err(Error::SessionEnded) => {
                session_ended(&self.controls, &self.browse, &*self.on);
                return;
            }
            Err(error) => {
                (self.on)(&Outcome::Failed(error));
                return;
            }
        };
        if first {
            let selected = {
                let state = self.browse.borrow();
                self.controls
                    .tones
                    .list
                    .get_selection()
                    .and_then(|i| state.listing.as_ref()?.tones.get(i as usize))
                    .map(|tone| tone.id)
            };
            let mut listing = Listing::new(query);
            listing.add(page);
            let text = count_text(listing.count());
            self.search.borrow_mut().shown(&listing);
            self.show_listing(listing, selected);
            self.remember_selection(&self.browse.borrow());
            (self.on)(&Outcome::Listed(text));
        } else {
            let mut guard = self.browse.borrow_mut();
            let state = &mut *guard;
            if let Some(listing) = state.listing.as_mut() {
                let architecture = listing.query.choices.architecture;
                let held = listing.tones.len();
                listing.add(page);
                for tone in &listing.tones[held..] {
                    self.controls.tones.list.append(&download::row(
                        tone,
                        architecture,
                        &state.on_disk,
                    ));
                }
                self.search.borrow_mut().shown(listing);
            }
        }
    }

    /// Shows `listing` in place of the list shown, the selection on the tone `selected` if it
    /// holds it, otherwise on its first tone.
    fn show_listing(&self, listing: Listing, selected: Option<u64>) {
        let mut guard = self.browse.borrow_mut();
        let state = &mut *guard;
        let architecture = listing.query.choices.architecture;
        let rows: Vec<String> = listing
            .tones
            .iter()
            .map(|t| download::row(t, architecture, &state.on_disk))
            .collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        self.controls.tones.list.set_items(&rows);
        if !rows.is_empty() {
            let at = listing
                .tones
                .iter()
                .position(|tone| Some(tone.id) == selected)
                .unwrap_or(0);
            self.controls.tones.list.set_selection(at as u32, true);
        }
        state.listing = Some(listing);
        self.controls.tones.show_sheet(state.listing.as_ref());
    }

    /// The tone selected, kept with the search's results when the list shown is the search's.
    pub(super) fn remember_selection(&self, state: &Browse) {
        let Some(listing) = &state.listing else {
            return;
        };
        if listing.query.choices.list != List::Search {
            return;
        }
        let tone = self
            .controls
            .tones
            .list
            .get_selection()
            .and_then(|i| listing.tones.get(i as usize))
            .map(|tone| tone.id);
        self.search.borrow_mut().select(tone);
    }
}
