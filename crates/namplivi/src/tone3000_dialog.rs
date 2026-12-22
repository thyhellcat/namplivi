//! "Browse TONE3000": the window where the user signs in to the TONE3000 account, through the
//! default browser, or with a code typed on the activation page when the browser cannot come back,
//! then browses the lists of tones. In reading order: what the dialog says of the session, the two
//! ways to sign in, the code once there is one, with the buttons that copy it and open the page
//! where it is typed; once signed in, the tabs, a list each, the type, the gears, the architecture,
//! the filter (the text to search for, for the search), the search's order, the tones and the sheet
//! of the selected tone, the buttons that download it, play it and load it into the chain; the mention TONE3000's terms ask for, and
//! Close.
//! Escape closes it and abandons a sign-in under way; during a download, it cancels it, and with a
//! tone open, it goes back to the tones (`download`).
//!
//! The network is reached off the interface thread (`namplivi_core::tone3000`); a timer brings
//! each result back here. A result of an abandoned sign-in, or of a list replaced since, is
//! dropped.
//!
//! The list of a tab is asked for once, when the user stops on it, and kept while the dialog is
//! open (`namplivi_core::tone3000::tabs`): going through the tabs asks for nothing.
//!
//! The search's results last while the application runs (`SearchMemory`): the dialog opened again
//! on the search, or its tab come back to, shows them and the text searched
//! last without asking TONE3000; with none, it shows that text and waits for Enter; with results of
//! another type, gears, architecture or order than those in force, it searches that text again at
//! once.
//!
//! The gears are checked with Space, which asks for nothing: Enter on them asks for the list again,
//! and otherwise they apply to the next list asked for, whatever asks for it.
//!
//! The controls are in `controls`, their texts in `texts`; `sign_in`, `filters`, `listing`,
//! `download`, `listen`, `delete` and `favorite` each hold what one part of the dialog does.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use namplivi_core::folders::UserFolders;
use namplivi_core::log::LogKind;
use namplivi_core::model::Facts;
use namplivi_core::tone3000::download::{Files, Summary};
use namplivi_core::tone3000::tones::{Choices, List, SearchMemory};
use namplivi_core::tone3000::{Error, Keeper, Kept, Session};
use wxdragon::prelude::*;
use wxdragon::timer::Timer;

use crate::app_log;
use crate::engine::Loudness;
use crate::file_browser::Previewer;
use crate::window::answer_emergency_mute;

pub use texts::{add_text, code_copied_text, code_not_copied_text, favorite_text, signed_in_text};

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
    /// What was asked for cannot be done: why.
    Refused(String),
    /// The user asked for a list after the session ended: nothing was asked of the service.
    NoSession,
    /// Another tab is shown, which the screen reader does not say: its name.
    Tab(String),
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
    /// A download went to the system's bin.
    Deleted,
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
    /// The chain of the tab in front, which a tone goes into.
    pub chain: Rc<dyn ChainSide>,
    /// Where the files listened to go, which the caller erases once the dialog is closed and its
    /// chain heard again.
    pub listening: PathBuf,
}

/// Where a tone is loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Into the block selected in the chain.
    SelectedBlock,
    /// Into a block of its own.
    NewBlock,
}

/// The file of a tone to load once the dialog is closed, and where.
pub struct Chosen {
    pub place: Place,
    pub file: Facts,
}

/// What the dialog asks of the chain of the tab in front.
pub trait ChainSide {
    /// Why a file of a tone of `files` cannot go to `place`; `None` when it can.
    fn hindrance(&self, files: Files, place: Place) -> Option<String>;
    /// What plays a file of a tone of `files` in the selected block, or as a new one where it takes
    /// none.
    fn previewer(&self, files: Files) -> Option<Rc<dyn Previewer>>;
    /// The files of `folder` that the chain of a tab plays, as the chain writes them. Asked while the
    /// folder is still there.
    fn files_played(&self, folder: &Path) -> HashSet<String>;
    /// What to ask before `files` are deleted: nothing when there are none.
    fn question_before_deleting(&self, files: &HashSet<String>) -> Option<String>;
    /// Takes `files` out of the chain of every tab, one undo step in each.
    fn take_out(&self, files: &HashSet<String>);
}

/// Asks `question` over `dialog`, No by default: whether the user agreed. `about` names it in the log.
fn agreed(dialog: &Dialog, question: &str, about: &str) -> bool {
    let answer = MessageDialog::builder(dialog, question, "Namplivi")
        .with_style(
            MessageDialogStyle::YesNo
                | MessageDialogStyle::NoDefault
                | MessageDialogStyle::IconQuestion,
        )
        .build()
        .show_modal();
    app_log::write(
        LogKind::Event,
        &format!("TONE3000: {about}: answer {answer}"),
    );
    answer == ID_YES
}

/// Shows the dialog over `parent`; `on` hears each outcome as it happens. Gives the file to load, if
/// the user closed the dialog by loading one.
pub fn show(
    parent: &dyn WxWidget,
    start: Start,
    on: impl Fn(&Outcome) + 'static,
) -> Option<Chosen> {
    let dialog = Dialog::builder(parent, &texts::title())
        .with_size(900, 700)
        .build();
    answer_emergency_mute(&dialog);
    let panel = Panel::builder(&dialog).build();
    panel.set_label("");
    let choices = start.choices;
    let (controls, models_view) =
        controls::Controls::new(&dialog, &panel, &choices, start.chain.clone());
    let controls = Rc::new(controls);
    dialog.set_escape_id(ID_CANCEL);
    let dialog_sizer = BoxSizer::builder(Orientation::Vertical).build();
    dialog_sizer.add(&panel, 1, SizerFlag::Expand, 0);
    dialog.set_sizer(dialog_sizer, true);
    controls.filters.offer(&choices);

    let on: Rc<dyn Fn(&Outcome)> = Rc::new(on);
    let browse = Rc::new(RefCell::new(listing::Browse {
        session: start
            .kept
            .as_ref()
            .map(|kept| Arc::new(Session::kept_by(kept.tokens.clone(), start.keeper.clone()))),
        choices,
        listing: None,
        listed: false,
        tabs: Default::default(),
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
        start.chain.clone(),
        &start.base,
        start.folders,
        start.loudness,
    );
    let listener = listen::Listener::new(
        controls.clone(),
        downloader.clone(),
        browse.clone(),
        start.chain.clone(),
        on.clone(),
        &start.base,
        start.listening,
    );
    delete::Deletions::bind(
        &dialog,
        controls.clone(),
        browse.clone(),
        downloader.clone(),
        listener.clone(),
        start.chain,
        on.clone(),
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
    filters::bind(&controls, &browse, &lists, &downloader, &on);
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
        let listener = listener.clone();
        move |_| {
            downloader.poll();
            favorites.poll();
            lists.poll();
            sign_in.poll();
            listener.poll();
        }
    });

    dialog.centre();
    if start.kept.is_some() {
        controls.tones.list.set_focus();
        if choices.list == List::Search {
            lists.open();
        }
    } else {
        controls.sign_in.sign_in.set_focus();
    }
    timer.start(POLL_MS, false);
    let strip = controls.filters.tabs;
    let _tabs = crate::dialog_tabs::register(dialog, move |forward| strip.turn(forward));
    // The search, which is also the filter, is the dialog's only field that takes typing.
    let _keys = crate::any_control_keys::register(dialog, {
        let filter = controls.filters.filter;
        move || filter.has_focus()
    });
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
    listener.abandon();
    dialog.destroy();
    downloader.chosen()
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
mod delete;
mod download;
mod favorite;
mod filters;
mod listen;
mod listing;
mod sign_in;
mod tabs;
mod texts;
