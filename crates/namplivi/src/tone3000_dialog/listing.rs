//! The list of tones shown: its pages asked for and received, the tabs, the search's results kept
//! from one opening to the next, and the selection. A page of a list replaced since is dropped.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use namplivi_core::announcements::{TabChange, tab_name_said};
use namplivi_core::tone3000::download::{Held, Stock};
use namplivi_core::tone3000::tabs::Tabs;
use namplivi_core::tone3000::tones::{
    Architecture, Arrival, Choices, List, Listing, Page, Query, SearchMemory, Tone, count_text,
};
use namplivi_core::tone3000::{Error, Service, Session};
use wxdragon::prelude::*;

use super::controls::Controls;
use super::sign_in::session_ended;
use super::{Outcome, download};
use crate::platform;

/// How long a tab stays shown before the user is taken to have stopped on it: longer than the arrows
/// take from one tab to the next, so that going through the tabs asks for nothing.
const STOP: Duration = Duration::from_millis(700);

/// The least time from one page to the next that follows it by itself: TONE3000 answers 100 requests
/// a minute.
const PACE: Duration = Duration::from_millis(650);

/// What a tab just shown waits for the user to stop on it for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stopped {
    /// Its list is asked for.
    Ask,
    /// Its tones are there already: how many is said.
    Count,
    /// The search has no text: nothing is asked for.
    Nothing,
}

/// The lists' side of the dialog: the session the requests use, the list shown, and the load
/// under way.
pub(super) struct Browse {
    /// The session of the account signed in, which every request shares.
    pub(super) session: Option<Arc<Session>>,
    /// The choices in force, which the tab and the drop-down lists show.
    pub(super) choices: Choices,
    /// The list shown, once one was received.
    pub(super) listing: Option<Listing>,
    /// Whether a list was shown since the dialog opened: the tabs then stay once the session ends.
    pub(super) listed: bool,
    /// What the tabs that are not shown keep.
    pub(super) tabs: Tabs,
    /// The number of the list asked for last: a page of another one is dropped.
    pub(super) load: u64,
    /// Whether a page is on its way: a list asks for one page at a time.
    pub(super) loading: bool,
    /// What each tone has in the models folder and the impulse responses folder, by tone
    /// identifier.
    pub(super) on_disk: HashMap<u64, Held>,
}

impl Browse {
    /// The tone selected in `list`, the architecture it was asked for with, and what is on the disk
    /// of it.
    pub(super) fn selected(&self, list: &ListBox) -> Option<(&Tone, Architecture, Stock)> {
        let listing = self.listing.as_ref()?;
        let tone = listing.tones.get(list.get_selection()? as usize)?;
        let architecture = listing.query.choices.architecture;
        Some((
            tone,
            architecture,
            download::stock(tone, architecture, &self.on_disk),
        ))
    }
}

/// A page of a list, with the number of the list it belongs to.
struct Loaded {
    load: u64,
    /// Whether it is the first page, which replaces the list shown.
    first: bool,
    query: Query,
    result: Result<Page, Error>,
}

/// The first page of a list, on its way.
struct Awaited {
    /// The number it was asked for under.
    number: u64,
    /// The number of the list it is for: a tab left then found again takes its page over.
    load: u64,
    query: Query,
    session: Arc<Session>,
}

/// What asks for the lists and shows them.
pub(super) struct Lists {
    controls: Rc<Controls>,
    browse: Rc<RefCell<Browse>>,
    search: Rc<RefCell<SearchMemory>>,
    on: Rc<dyn Fn(&Outcome)>,
    base: String,
    /// The tab just shown: when, and what it waits for.
    stopping: Cell<Option<(Instant, Stopped)>>,
    /// When a page was asked for last.
    asked: Cell<Option<Instant>>,
    /// Whether the next page waits for its turn (`PACE`).
    waits: Cell<bool>,
    /// Whether the count of the list shown is still to be said: its first tone has not come.
    uncounted: Cell<bool>,
    awaited: RefCell<Vec<Awaited>>,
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
            stopping: Cell::new(None),
            asked: Cell::new(None),
            waits: Cell::new(false),
            uncounted: Cell::new(false),
            awaited: RefCell::new(Vec::new()),
            sender,
            receiver,
        });
        me.bind();
        me
    }

    fn bind(self: &Rc<Self>) {
        let me = self.clone();
        self.controls.tones.list.on_selection_changed(move |_| {
            {
                let state = me.browse.borrow();
                me.controls.show_selected(&state);
                me.remember_selection(&state);
            }
            me.ask_past_the_end();
        });
    }

    /// Asks for the next page, one at a time, when the selection is on the last tone or there is no
    /// tone: the arrows could not move to ask for it. A page whose tones are all filtered out here
    /// so brings the next one, at the pace of the service (`PACE`), until a tone comes or the list
    /// ends. Gives whether a page is to come.
    pub(super) fn ask_past_the_end(&self) -> bool {
        let next = {
            let state = self.browse.borrow();
            let tones = self.controls.tones.list;
            let at_end = tones
                .get_selection()
                .map_or(tones.get_count() == 0, |at| at + 1 == tones.get_count());
            state
                .listing
                .as_ref()
                .and_then(Listing::next_page)
                .filter(|_| at_end && !state.loading)
        };
        let Some(page) = next else {
            return false;
        };
        let due = self
            .asked
            .get()
            .map_or(Duration::ZERO, |asked| PACE.saturating_sub(asked.elapsed()));
        if due.is_zero() {
            self.request(Some(page));
        } else {
            self.waits.set(true);
        }
        true
    }

    /// Asks for a list: `None` for the first page of the list whose choices the dialog shows,
    /// which replaces the list shown once it arrives; `Some(page)` for a page of the list shown,
    /// which adds to it.
    pub(super) fn request(&self, more: Option<u32>) {
        self.waits.set(false);
        if more.is_none() {
            self.stopping.set(None);
            self.uncounted.set(false);
        }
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
                self.controls.show_nothing();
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
        self.asked.set(Some(Instant::now()));
        let (load, base, sender) = (state.load, self.base.clone(), self.sender.clone());
        if first {
            self.awaited.borrow_mut().push(Awaited {
                number: load,
                load,
                query: query.clone(),
                session: session.clone(),
            });
        }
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

    /// The list the dialog comes to, at opening or once signed in: the search's results kept, the
    /// focus on them, or its text waiting for Enter, the focus there, with nothing asked, or its
    /// text searched again when the choices changed since; any other list is asked for.
    pub(super) fn open(&self) {
        let choices = self.browse.borrow().choices;
        if choices.list == List::Search {
            let text = self.search.borrow().text().to_string();
            self.controls.filters.filter.set_value(&text);
        }
        match self.show_kept(&choices) {
            Stopped::Ask => self.request(None),
            Stopped::Count => self.controls.tones.list.set_focus(),
            Stopped::Nothing => self.controls.filters.filter.set_focus(),
        }
    }

    /// The session checked as the dialog opens: the list is asked for, unless the search was shown
    /// already or the user went to another tab meanwhile.
    pub(super) fn session_checked(&self) {
        let waits = {
            let state = self.browse.borrow();
            state.choices.list != List::Search && state.listing.is_none() && !state.loading
        };
        if waits && self.stopping.get().is_none() {
            self.request(None);
        }
    }

    /// The user goes to the tab of `list`: it shows at once what it keeps, or no tone. Once the user
    /// stops there (`poll`), its list is asked for if it keeps none, and the count of the tones kept
    /// is said, as a list asked for says its own. The focus stays where it is: the tab's name is
    /// said unless the screen reader says it, as it does with the focus on the strip.
    pub(super) fn turn_to(&self, list: List) {
        let filters = &self.controls.filters;
        let choices = {
            let mut guard = self.browse.borrow_mut();
            let state = &mut *guard;
            let selected = self.selected(state);
            state.tabs.leave(
                state.choices.list,
                &filters.filter.get_value(),
                state.listing.take(),
                selected,
            );
            state.choices.list = list;
            // A page on its way is that of the tab left.
            state.load += 1;
            state.loading = false;
            let text = match state.tabs.text(list) {
                Some(text) => text.to_string(),
                None if list == List::Search => self.search.borrow().text().to_string(),
                None => String::new(),
            };
            filters.filter.set_value(&text);
            state.choices
        };
        self.waits.set(false);
        self.uncounted.set(false);
        filters.offer(&choices);
        let stopped = self.show_kept(&choices);
        self.stopping.set(Some((Instant::now(), stopped)));
        (self.on)(&Outcome::Chose(choices));
        if !filters.tabs.has_focus() && tab_name_said(platform::current(), TabChange::Command) {
            (self.on)(&Outcome::Tab(list.label()));
        }
    }

    /// Shows the tones kept for the list of `choices`, or none: what is then left to do.
    fn show_kept(&self, choices: &Choices) -> Stopped {
        let (kept, otherwise) = if choices.list == List::Search {
            match self.search.borrow().arrival(choices) {
                Arrival::Kept {
                    results, selected, ..
                } => (Some((results.clone(), selected)), Stopped::Nothing),
                Arrival::Again { .. } | Arrival::Ask => (None, Stopped::Ask),
                Arrival::Waiting { .. } => (None, Stopped::Nothing),
            }
        } else {
            let state = self.browse.borrow();
            let kept = state.tabs.kept(choices).cloned();
            (
                kept.map(|listing| (listing, state.tabs.selected(choices.list))),
                Stopped::Ask,
            )
        };
        match kept {
            Some((listing, selected)) => {
                self.show_listing(listing, selected);
                Stopped::Count
            }
            None => {
                self.show_nothing();
                otherwise
            }
        }
    }

    /// Whether the list of the choices in force is on its way already, asked for before its tab was
    /// left: it then fills the tab shown.
    fn takes_over(&self) -> bool {
        let mut state = self.browse.borrow_mut();
        let filter = self.controls.filters.filter.get_value();
        let asked = state.choices.as_asked();
        let mut awaited = self.awaited.borrow_mut();
        let found = awaited.iter_mut().find(|awaited| {
            awaited.query.choices.as_asked() == asked
                && awaited.query.filter.trim() == filter.trim()
                && state
                    .session
                    .as_ref()
                    .is_some_and(|session| Arc::ptr_eq(session, &awaited.session))
        });
        let Some(found) = found else {
            return false;
        };
        found.load = state.load;
        state.loading = true;
        true
    }

    /// The user stopped on the tab shown. Without a session, its end is said once, whatever the tab
    /// keeps.
    fn stopped(&self, what: Stopped) {
        let count = {
            let state = self.browse.borrow();
            state
                .listing
                .as_ref()
                .filter(|_| state.session.is_some())
                .map(|listing| count_text(listing.count()))
        };
        match (what, count) {
            (Stopped::Ask, _) if self.takes_over() => {}
            (Stopped::Ask, _) => self.request(None),
            (Stopped::Count, Some(_)) => self.count_or_go_on(),
            _ if self.browse.borrow().session.is_none() => (self.on)(&Outcome::NoSession),
            _ => {}
        }
    }

    /// No list: the search waiting for its text, or about to come.
    fn show_nothing(&self) {
        {
            let mut state = self.browse.borrow_mut();
            state.listing = None;
            state.loading = false;
        }
        self.controls.show_nothing();
    }

    /// The pages received, read by the dialog's timer.
    pub(super) fn poll(&self) {
        while let Ok(loaded) = self.receiver.try_recv() {
            self.receive(loaded);
        }
        self.controls.settle();
        if self.waits.take() {
            self.ask_past_the_end();
        }
        if let Some((since, what)) = self.stopping.get()
            && since.elapsed() >= STOP
        {
            self.stopping.set(None);
            self.stopped(what);
        }
    }

    /// A page received: the list shown replaced by a first page, or lengthened by a later one, the
    /// selection kept on its tone. A failure leaves the list shown as it was.
    fn receive(&self, loaded: Loaded) {
        let Loaded {
            mut load,
            first,
            query,
            result,
        } = loaded;
        if first {
            let mut awaited = self.awaited.borrow_mut();
            if let Some(at) = awaited.iter().position(|awaited| awaited.number == load) {
                load = awaited.remove(at).load;
            }
        }
        if load != self.browse.borrow().load {
            if let Ok(page) = result
                && first
            {
                self.receive_late(query, page);
            }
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
                self.selected(&state)
                    .or_else(|| state.tabs.selected(query.choices.list))
            };
            let mut listing = Listing::new(query);
            listing.add(page);
            self.search.borrow_mut().shown(&listing);
            self.show_listing(listing, selected);
            self.remember_selection(&self.browse.borrow());
            self.count_or_go_on();
        } else {
            self.add(page);
            if self.uncounted.get() {
                self.count_or_go_on();
            } else {
                self.ask_past_the_end();
            }
        }
    }

    /// The list just shown: its count is said, unless it has no tone yet and a page is to come.
    fn count_or_go_on(&self) {
        let comes = self.ask_past_the_end();
        let text = {
            let state = self.browse.borrow();
            state
                .listing
                .as_ref()
                .filter(|listing| !comes || !listing.tones.is_empty())
                .map(|listing| count_text(listing.count()))
        };
        self.uncounted.set(text.is_none());
        if let Some(text) = text {
            (self.on)(&Outcome::Listed(text));
        }
    }

    /// Adds a page to the list shown. The first tones of all take the selection.
    fn add(&self, page: Page) {
        let mut guard = self.browse.borrow_mut();
        let state = &mut *guard;
        let Some(listing) = state.listing.as_mut() else {
            return;
        };
        let architecture = listing.query.choices.architecture;
        let held = listing.tones.len();
        listing.add(page);
        let tones = self.controls.tones.list;
        for tone in &listing.tones[held..] {
            tones.append(&download::row(tone, architecture, &state.on_disk));
        }
        self.search.borrow_mut().shown(listing);
        if held == 0 && !listing.tones.is_empty() {
            tones.set_selection(0, true);
            self.controls.show_selected(state);
            self.remember_selection(state);
        }
    }

    /// The first page of a list whose tab was left before it came: kept for that tab, and shown if
    /// the user is back there with its list still to ask for.
    fn receive_late(&self, query: Query, page: Page) {
        let list = query.choices.list;
        let mut listing = Listing::new(query);
        listing.add(page);
        if list == List::Search {
            let mut search = self.search.borrow_mut();
            if search.text() == listing.query.filter.trim() {
                search.shown(&listing);
            }
        } else {
            self.browse.borrow_mut().tabs.received(listing);
        }
        let choices = self.browse.borrow().choices;
        if choices.list == list
            && let Some((since, Stopped::Ask)) = self.stopping.get()
        {
            self.stopping.set(Some((since, self.show_kept(&choices))));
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
        state.listed = true;
        self.controls.show_selected(state);
    }

    /// The tone selected in the list shown.
    fn selected(&self, state: &Browse) -> Option<u64> {
        let at = self.controls.tones.list.get_selection()?;
        let tone = state.listing.as_ref()?.tones.get(at as usize)?;
        Some(tone.id)
    }

    /// The tone selected, kept with the search's results when the list shown is the search's.
    pub(super) fn remember_selection(&self, state: &Browse) {
        if state
            .listing
            .as_ref()
            .is_some_and(|listing| listing.query.choices.list == List::Search)
        {
            self.search.borrow_mut().select(self.selected(state));
        }
    }
}
