//! The dialog's sign-in, through the browser or with a code, the check of the kept session at
//! opening, and the end of a session. A result of an abandoned sign-in is dropped.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use namplivi_core::text::t;
use namplivi_core::tone3000::tones::List;
use namplivi_core::tone3000::{
    ACTIVATE, DeviceCode, Error, Keeper, Kept, Pages, RANDOM_BYTES, Service, Session, Tokens,
};
use wxdragon::prelude::*;

use super::Outcome;
use super::controls::Controls;
use super::listing::{Browse, Lists};
use super::texts::not_signed_in_text;
use crate::platform;

/// What a worker sends back.
enum Message {
    Code(DeviceCode),
    SignedIn(Kept),
    Checked(Kept),
    Failed(Error),
}

/// A message with the number of the flow it belongs to.
type Numbered = (u64, Message);

/// The sign-in under way: its number, and the flag that abandons it.
struct Flow {
    number: Cell<u64>,
    cancel: RefCell<Arc<AtomicBool>>,
}

impl Flow {
    /// Abandons the flow under way and starts another: its number and its cancel flag.
    fn next(&self) -> (u64, Arc<AtomicBool>) {
        self.cancel.borrow().store(true, Ordering::SeqCst);
        let cancel = Arc::new(AtomicBool::new(false));
        *self.cancel.borrow_mut() = cancel.clone();
        self.number.set(self.number.get() + 1);
        (self.number.get(), cancel)
    }
}

pub(super) struct SignIn {
    controls: Rc<Controls>,
    browse: Rc<RefCell<Browse>>,
    lists: Rc<Lists>,
    on: Rc<dyn Fn(&Outcome)>,
    /// What keeps a session the service refreshed.
    keeper: Keeper,
    base: String,
    /// What the browser shows on its return.
    pages: Pages,
    flow: Flow,
    /// Whether the dialog knows of a session, to tell a check's refreshed tokens from a new
    /// sign-in.
    known_session: Cell<bool>,
    /// The page the button beside the code shown opens.
    page: RefCell<String>,
    sender: Sender<Numbered>,
    receiver: Receiver<Numbered>,
}

impl SignIn {
    pub(super) fn new(
        controls: Rc<Controls>,
        browse: Rc<RefCell<Browse>>,
        lists: Rc<Lists>,
        on: Rc<dyn Fn(&Outcome)>,
        keeper: Keeper,
        base: &str,
        language: &str,
    ) -> Rc<SignIn> {
        let (sender, receiver) = channel();
        let me = Rc::new(SignIn {
            controls,
            browse,
            lists,
            on,
            keeper,
            base: base.to_string(),
            pages: Pages::new(language),
            flow: Flow {
                number: Cell::new(0),
                cancel: RefCell::new(Arc::new(AtomicBool::new(false))),
            },
            known_session: Cell::new(false),
            page: RefCell::new(ACTIVATE.to_string()),
            sender,
            receiver,
        });
        me.bind();
        me
    }

    /// Shows the kept session and checks it with the service, or offers to sign in without one.
    pub(super) fn open(&self, kept: Option<&Kept>) {
        self.known_session.set(kept.is_some());
        let session = self.browse.borrow().session.clone();
        let (Some(kept), Some(session)) = (kept, session) else {
            self.controls.show_signed_out(&not_signed_in_text(), false);
            return;
        };
        self.controls.show_signed_in(&kept.account);
        let (number, cancel) = self.flow.next();
        let (base, sender) = (self.base.clone(), self.sender.clone());
        std::thread::spawn(move || {
            let message = match check(&Service::new(&base), &session) {
                Ok(kept) => Message::Checked(kept),
                Err(error) => Message::Failed(error),
            };
            if !cancel.load(Ordering::SeqCst) {
                let _ = sender.send((number, message));
            }
        });
    }

    fn bind(self: &Rc<Self>) {
        let zone = &self.controls.sign_in;
        zone.sign_in.on_click({
            let me = self.clone();
            move |_| me.with_browser()
        });
        zone.with_code.on_click({
            let me = self.clone();
            move |_| me.with_code()
        });
        // A single-line field selects all on Ctrl+A only while it can be edited.
        let code = zone.code;
        code.on_key_down(move |event| {
            let select_all = matches!(&event, WindowEventData::Keyboard(key)
                if key.event.control_down() && !key.event.alt_down() && !key.event.shift_down()
                    && key.get_key_code() == Some('A' as i32));
            if select_all {
                code.set_selection(0, -1);
            }
            event.skip(!select_all);
        });
        zone.copy_code.on_click({
            let me = self.clone();
            move |_| me.copy_code()
        });
        zone.open_page.on_click({
            let me = self.clone();
            move |_| {
                me.copy_code();
                if !platform::open_in_browser(&me.page.borrow()) {
                    (me.on)(&Outcome::Failed(Error::NoBrowser));
                }
            }
        });
    }

    fn copy_code(&self) {
        (self.on)(&Outcome::CodeCopied(self.controls.sign_in.copy_code()));
    }

    fn with_browser(&self) {
        self.controls.sign_in.hide_code();
        self.controls.status.set_label(&t(
            "Sign in in the browser that opened, then come back to Namplivi.",
        ));
        self.controls.panel.layout();
        let (number, cancel) = self.flow.next();
        let (base, sender, pages) = (self.base.clone(), self.sender.clone(), self.pages.clone());
        std::thread::spawn(move || {
            let service = Service::new(&base);
            let mut random = [0u8; RANDOM_BYTES];
            let result = if platform::secure_random(&mut random) {
                service
                    .sign_in_with_browser(&random, &pages, &cancel, platform::open_in_browser)
                    .and_then(|tokens| signed_in(&service, tokens))
            } else {
                Err(Error::Unreadable(
                    "no secure random bytes from the system".into(),
                ))
            };
            let message = match result {
                Ok(kept) => Message::SignedIn(kept),
                Err(error) => Message::Failed(error),
            };
            let _ = sender.send((number, message));
        });
    }

    fn with_code(&self) {
        self.controls
            .status
            .set_label(&t("Asking TONE3000 for a code…"));
        let (number, cancel) = self.flow.next();
        let (base, sender) = (self.base.clone(), self.sender.clone());
        std::thread::spawn(move || {
            let service = Service::new(&base);
            let code = match service.start_device() {
                Ok(code) => code,
                Err(error) => {
                    let _ = sender.send((number, Message::Failed(error)));
                    return;
                }
            };
            let _ = sender.send((number, Message::Code(code.clone())));
            let message = match service
                .wait_device(&code, &cancel)
                .and_then(|tokens| signed_in(&service, tokens))
            {
                Ok(kept) => Message::SignedIn(kept),
                Err(error) => Message::Failed(error),
            };
            let _ = sender.send((number, message));
        });
    }

    /// The workers' results, read by the dialog's timer.
    pub(super) fn poll(&self) {
        while let Ok((number, message)) = self.receiver.try_recv() {
            if number != self.flow.number.get() {
                continue;
            }
            match message {
                Message::Code(code) => {
                    *self.page.borrow_mut() = code.activation_page().to_string();
                    self.controls.show_code(&code);
                }
                Message::SignedIn(kept) => {
                    self.known_session.set(true);
                    self.browse.borrow_mut().session = Some(Arc::new(Session::kept_by(
                        kept.tokens.clone(),
                        self.keeper.clone(),
                    )));
                    self.controls.show_signed_in(&kept.account);
                    (self.on)(&Outcome::SignedIn(kept));
                    self.lists.open(false);
                }
                Message::Checked(kept) => {
                    self.controls.show_signed_in(&kept.account);
                    (self.on)(&Outcome::Checked(kept));
                    // The search was shown at opening, with nothing asked.
                    if self.browse.borrow().choices.list != List::Search {
                        self.lists.request(None);
                    }
                }
                Message::Failed(Error::Cancelled) => {}
                Message::Failed(Error::SessionEnded) => {
                    self.known_session.set(false);
                    session_ended(&self.controls, &self.browse, &*self.on);
                }
                Message::Failed(error) => {
                    if !self.known_session.get() {
                        let listed = self.browse.borrow().listing.is_some();
                        self.controls.show_signed_out(&not_signed_in_text(), listed);
                    }
                    (self.on)(&Outcome::Failed(error));
                }
            }
        }
    }

    /// The dialog closes: a sign-in under way stops.
    pub(super) fn abandon(&self) {
        self.flow.next();
    }
}

/// The service refused the session: it is forgotten, sign-in is offered again, and a list shown
/// stays.
pub(super) fn session_ended(controls: &Controls, browse: &RefCell<Browse>, on: &dyn Fn(&Outcome)) {
    let listed = {
        let mut state = browse.borrow_mut();
        state.session = None;
        state.loading = false;
        state.listing.is_some()
    };
    controls.show_signed_out(&not_signed_in_text(), listed);
    on(&Outcome::Ended(Error::SessionEnded));
}

/// The kept session checked with the service: its account, its tokens maybe refreshed.
fn check(service: &Service, session: &Session) -> Result<Kept, Error> {
    let account = service.account(session)?;
    Ok(Kept {
        tokens: session.tokens(),
        account: account.name,
    })
}

/// A new session, with its account's name.
fn signed_in(service: &Service, tokens: Tokens) -> Result<Kept, Error> {
    let session = Session::new(tokens);
    let account = service.account(&session)?;
    Ok(Kept {
        tokens: session.tokens(),
        account: account.name,
    })
}
