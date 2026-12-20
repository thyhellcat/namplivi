//! "Browse TONE3000": the window where the user signs in to the TONE3000 account, through the
//! default browser, or with a code typed on the activation page when the browser cannot come back,
//! then browses the lists of tones. In reading order: what the dialog says of the session, the two
//! ways to sign in, the code once there is one, with the buttons that copy it and open the page
//! where it is typed; once signed in, the list, the type, the gears, the architecture, the filter
//! (the text to search for, for the search), the search's order, the tones and the sheet of the
//! selected tone; the mention TONE3000's terms ask for, and Close.
//! Escape closes it and abandons a sign-in under way; with a tone open, it goes back to the tones
//! or cancels the download under way (`download`).
//!
//! The network is reached off the interface thread (`namplivi_core::tone3000`); a timer brings
//! each result back here. A result of an abandoned sign-in, or of a list replaced since, is
//! dropped.
//!
//! The search's results last while the application runs (`SearchMemory`): the dialog opened again
//! on the search, or the search chosen again from another list, shows them and the text searched
//! last without asking TONE3000; with none, it shows that text and waits for Enter; with results of
//! another type, gears, architecture or order than those in force, it searches that text again at
//! once.
//!
//! The gears are checked with Space, which asks for nothing: Enter on them asks for the list again,
//! and otherwise they apply to the next list asked for, whatever asks for it.
//!
//! The controls are in `controls`, their texts in `texts`; `sign_in`, `filters`, `listing`,
//! `download` and `favorite` each hold what one part of the dialog does.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use namplivi_core::folders::UserFolders;
use namplivi_core::tone3000::download::Summary;
use namplivi_core::tone3000::tones::{Choices, List, SearchMemory};
use namplivi_core::tone3000::{Error, Keeper, Kept, Session};
use wxdragon::prelude::*;
use wxdragon::timer::Timer;

use crate::engine::Loudness;
use crate::window::answer_emergency_mute;

pub use texts::{code_copied_text, code_not_copied_text, favorite_text, signed_in_text};

const POLL_MS: i32 = 50;

/// What the dialog gives the window, as it happens.
pub enum Outcome {
    /// A sign-in succeeded: the session to keep, and the account to name.
    SignedIn(Kept),
    /// The kept session was checked at opening: the same account, maybe renamed.
    Checked(Kept),
    /// The service refused the kept session: it is cleared.
    Ended(Error),
    /// A sign-in, a check or a list failed otherwise.
    Failed(Error),
    /// The user asked for a list after the session ended: nothing was asked of the service.
    NoSession,
    /// The user chose another list, type, gear, architecture or order: to remember.
    Chose(Choices),
    /// A search was asked for with another text: the text to remember (`SearchMemory`).
    Searched,
    /// A list was loaded: what to say of it.
    Listed(String),
    /// A download ended, done, cancelled or failed in part, or could not start: already written
    /// to the log.
    Downloaded(Result<Summary, Error>),
    /// The code to type was put in the clipboard, or the clipboard refused it.
    CodeCopied(bool),
    /// A tone was added to the favorites (`true`), or removed from them.
    Favorite(bool),
    /// macOS: Space checked a row of a list (`true`), or cleared it.
    #[cfg(target_os = "macos")]
    CheckState(bool),
}

/// What the dialog opens with.
pub struct Start {
    pub base: String,
    /// The interface's language, for the page the browser shows on its return.
    pub language: String,
    pub kept: Option<Kept>,
    /// The choices remembered from the last opening.
    pub choices: Choices,
    /// What the window keeps of the search from one opening to the next.
    pub search: Rc<RefCell<SearchMemory>>,
    /// Where tones are downloaded: tones of models into the models folder, tones of impulse
    /// responses into the impulse responses folder.
    pub folders: UserFolders,
    /// What measures each model downloaded.
    pub loudness: Loudness,
    /// What keeps a session the service refreshed, from any thread, even once the dialog is
    /// closed.
    pub keeper: Keeper,
}

/// Shows the dialog over `parent`; `on` hears each outcome as it happens.
pub fn show(parent: &dyn WxWidget, start: Start, on: impl Fn(&Outcome) + 'static) {
    let dialog = Dialog::builder(parent, &texts::title())
        .with_size(640, 640)
        .build();
    answer_emergency_mute(&dialog);
    let panel = Panel::builder(&dialog).build();
    panel.set_label("");
    let choices = start.choices;
    let (controls, models_view) = controls::Controls::new(&dialog, &panel, &choices);
    let controls = Rc::new(controls);
    dialog.set_escape_id(ID_CANCEL);
    let dialog_sizer = BoxSizer::builder(Orientation::Vertical).build();
    dialog_sizer.add(&panel, 1, SizerFlag::Expand, 0);
    dialog.set_sizer(dialog_sizer, true);
    controls.filters.offer_filter(choices.list);

    let on: Rc<dyn Fn(&Outcome)> = Rc::new(on);
    let browse = Rc::new(RefCell::new(listing::Browse {
        session: start
            .kept
            .as_ref()
            .map(|kept| Arc::new(Session::kept_by(kept.tokens.clone(), start.keeper.clone()))),
        choices,
        listing: None,
        load: 0,
        loading: false,
        on_disk: HashMap::new(),
    }));
    let downloader = download::Downloader::new(
        &dialog,
        controls.clone(),
        models_view,
        browse.clone(),
        on.clone(),
        &start.base,
        start.folders,
        start.loudness,
    );
    let lists = listing::Lists::new(
        controls.clone(),
        browse.clone(),
        start.search.clone(),
        on.clone(),
        &start.base,
    );
    let favorites = favorite::Favorites::new(
        controls.clone(),
        browse.clone(),
        start.search,
        downloader.clone(),
        on.clone(),
        lists.clone(),
        &start.base,
    );
    filters::bind(&controls, &browse, &lists, &on);
    let sign_in = sign_in::SignIn::new(
        controls.clone(),
        browse,
        lists.clone(),
        on,
        start.keeper,
        &start.base,
        &start.language,
    );
    sign_in.open(start.kept.as_ref());

    let timer = Timer::new(&dialog);
    timer.on_tick({
        let (downloader, lists, sign_in) = (downloader.clone(), lists.clone(), sign_in.clone());
        move |_| {
            downloader.poll();
            favorites.poll();
            lists.poll();
            sign_in.poll();
        }
    });

    dialog.centre();
    if start.kept.is_some() {
        controls.tones.list.set_focus();
        if choices.list == List::Search {
            lists.open(false);
        }
    } else {
        controls.sign_in.sign_in.set_focus();
    }
    timer.start(POLL_MS, false);
    let _help = crate::help_keys::register(dialog, {
        let downloader = downloader.clone();
        move || {
            controls
                .help()
                .or_else(|| downloader.help())
                .unwrap_or_else(texts::help)
        }
    });
    dialog.show_modal();
    timer.stop();
    downloader.abandon();
    sign_in.abandon();
    dialog.destroy();
}

/// macOS: a list has Enter's key-down, and its release may never come. `pressed` answers the
/// press; it also says that the release, if it comes, is not a second Enter.
#[cfg(not(windows))]
fn answer_enter_press(list: &impl WindowEvents, pressed: impl Fn() + 'static) {
    list.on_key_down(move |event| {
        if let WindowEventData::Keyboard(key) = &event
            && matches!(key.get_key_code(), Some(WXK_RETURN | WXK_NUMPAD_ENTER))
        {
            pressed();
            return;
        }
        event.skip(true);
    });
}

#[cfg(not(target_os = "macos"))]
mod check_list;
#[cfg(target_os = "macos")]
mod check_outline;
#[cfg(target_os = "macos")]
use check_outline as check_list;
mod choice_menu;
mod controls;
mod download;
mod favorite;
mod filters;
mod listing;
mod sign_in;
mod texts;
