//! The search for the files a chain no longer finds, off the UI thread. A short one shows nothing;
//! a longer one has a dialog, which closes by itself at its end and whose button stops it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use namplivi_core::folders::UserFolders;
use namplivi_core::project::{Missing, search};
use namplivi_core::text::t;
use wxdragon::prelude::*;
use wxdragon::timer::Timer;

/// How long the window waits for the search before it shows the dialog: a wait too short to notice.
const SHOWN_AFTER: Duration = Duration::from_millis(200);
/// How long a search stopped has to give what it found.
const STOPPED_WITHIN: Duration = Duration::from_secs(1);
/// How often the dialog looks whether the search has ended.
const POLL_MS: i32 = 50;

/// What F1 says in the dialog.
fn help() -> String {
    t(
        "Namplivi looks for the chain's files beside it, then in your folders of models and impulse responses. The button stops the search: the chain opens with what was found, and the files still missing are named.",
    )
}

type Found = HashMap<String, PathBuf>;

/// Looks for `missing` ([`search::find`]) and gives where each content found is. `modal` runs the
/// dialog it is given, if it comes to that.
pub fn find(
    parent: &Frame,
    missing: Vec<Missing>,
    beside: PathBuf,
    folders: UserFolders,
    modal: impl FnOnce(&dyn Fn()),
) -> Found {
    let stopped = Arc::new(AtomicBool::new(false));
    let (sender, receiver) = mpsc::channel();
    let flag = stopped.clone();
    std::thread::spawn(move || {
        let _ = sender.send(search::find(&missing, &beside, &folders, &flag));
    });
    if let Ok(found) = receiver.recv_timeout(SHOWN_AFTER) {
        return found;
    }
    let receiver = Rc::new(receiver);
    let found = Rc::new(RefCell::new(None));
    modal(&|| show(parent, &receiver, &found));
    if let Some(found) = found.take() {
        return found;
    }
    stopped.store(true, Ordering::Relaxed);
    // One file away, as the search looks at the flag before each. A folder that no longer answers
    // must not hold the window.
    receiver.recv_timeout(STOPPED_WITHIN).unwrap_or_default()
}

/// Shows the dialog until the search ends, what it found then in `found`, or its button stops it.
fn show(parent: &Frame, receiver: &Rc<Receiver<Found>>, found: &Rc<RefCell<Option<Found>>>) {
    let dialog = Dialog::builder(parent, &t("Looking for the chain's files")).build();
    crate::window::answer_emergency_mute(&dialog);
    let panel = Panel::builder(&dialog).build();
    panel.set_label("");
    let text = StaticText::builder(&panel)
        .with_label(&t(
            "Models or impulse responses of this chain are no longer in their place. Namplivi is looking for them in your folders.",
        ))
        .build();
    let stop = Button::builder(&panel)
        .with_id(ID_CANCEL)
        .with_label(&t("&Stop the search"))
        .build();
    stop.set_default();
    dialog.set_escape_id(ID_CANCEL);
    let sizer = BoxSizer::builder(Orientation::Vertical).build();
    sizer.add(&text, 0, SizerFlag::All, 8);
    sizer.add(&stop, 0, SizerFlag::All | SizerFlag::AlignRight, 8);
    panel.set_sizer(sizer, true);
    let dialog_sizer = BoxSizer::builder(Orientation::Vertical).build();
    dialog_sizer.add(&panel, 1, SizerFlag::Expand, 0);
    dialog.set_sizer_and_fit(dialog_sizer, true);
    dialog.centre();
    let _help = crate::help_keys::register(dialog, help);
    let timer = Timer::new(&dialog);
    let (receiver, found) = (receiver.clone(), found.clone());
    timer.on_tick(move |_| {
        if let Ok(all) = receiver.try_recv() {
            *found.borrow_mut() = Some(all);
            dialog.end_modal(ID_OK);
        }
    });
    timer.start(POLL_MS, false);
    stop.set_focus();
    dialog.show_modal();
    timer.stop();
    dialog.destroy();
}
