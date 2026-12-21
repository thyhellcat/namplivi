//! The TONE3000 commands of the window: its dialog (`tone3000_dialog`), and signing out. The
//! session is kept in the system's credential store, in two credentials (`tone3000::Kept`); the
//! dialog's choices of type, architecture and order of the search, in the settings, and its list
//! in the window while the application runs.

use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use namplivi_core::block_types::name_from_file;
use namplivi_core::chain::NodeId;
use namplivi_core::tone3000::deletion::{Players, deleted_text, files_played};
use namplivi_core::tone3000::download::Files;
use namplivi_core::tone3000::tones::Choices;
use namplivi_core::tone3000::{Error, Kept, Tokens};

use super::*;
use crate::file_browser::{FileKind, Previewer};
use crate::tone3000_dialog::{self, ChainSide, Chosen, Outcome, Place};

/// Where TONE3000 is reached, and the name its session is kept under.
#[derive(Clone, Debug)]
pub struct Setup {
    base: String,
    session: String,
    /// Whether a session is kept: read from the store once, then followed wherever this setup
    /// keeps or clears it. Asked of each command's availability, which a menu opening or a
    /// keystroke in the palette reads for every command.
    signed_in: Arc<AtomicBool>,
}

impl Setup {
    pub fn new(base: String, session: String) -> Setup {
        let setup = Setup {
            base,
            session,
            signed_in: Arc::new(AtomicBool::new(false)),
        };
        setup.signed_in.store(setup.stored(), Ordering::SeqCst);
        setup
    }

    fn refresh_part(&self) -> String {
        namplivi_core::launch::refresh_name(&self.session)
    }

    /// The session kept, if any. A credential unreadable or not of this format counts as none,
    /// and is written to the log.
    pub fn kept(&self) -> Option<Kept> {
        let read = |name: &str| {
            platform::read_secret(name)
                .inspect_err(|e| app_log::write(LogKind::Error, &format!("TONE3000 session: {e}")))
                .ok()
                .flatten()
        };
        let first = read(&self.session)?;
        let second = read(&self.refresh_part()).unwrap_or_default();
        let kept = Kept::from_parts(&first, &second);
        if kept.is_none() {
            app_log::write(LogKind::Error, "TONE3000 session: kept in an unknown form");
        }
        kept
    }

    /// A session the service refreshed, from `old` to `new`: kept if it is still the one kept,
    /// not one signed out or replaced since. Called from any thread.
    fn keep_refreshed(&self, old: &Tokens, new: &Tokens) {
        if let Some(mut kept) = self.kept()
            && kept.tokens.refresh == old.refresh
        {
            kept.tokens = new.clone();
            self.keep(&kept);
        }
    }

    fn keep(&self, kept: &Kept) {
        let (first, second) = kept.to_parts();
        let written = platform::write_secret(&self.session, &first)
            .and_then(|()| platform::write_secret(&self.refresh_part(), &second));
        if let Err(error) = written {
            app_log::write(
                LogKind::Error,
                &format!("TONE3000 session not kept: {error}"),
            );
        }
        // A write that failed halfway may still have left a part, which signing out forgets.
        self.signed_in.store(self.stored(), Ordering::SeqCst);
    }

    /// Whether a session is kept, in whatever form: what signing out would forget.
    pub fn signed_in(&self) -> bool {
        self.signed_in.load(Ordering::SeqCst)
    }

    /// Whether the store holds a session, in whatever form.
    fn stored(&self) -> bool {
        [self.session.clone(), self.refresh_part()]
            .iter()
            .any(|name| matches!(platform::read_secret(name), Ok(Some(_))))
    }

    /// Clears the session: whether there was one.
    fn clear(&self) -> bool {
        let mut found = false;
        for name in [self.session.clone(), self.refresh_part()] {
            match platform::delete_secret(&name) {
                Ok(was) => found |= was,
                Err(error) => {
                    app_log::write(LogKind::Error, &format!("TONE3000 session: {error}"));
                }
            }
        }
        self.signed_in.store(self.stored(), Ordering::SeqCst);
        found
    }
}

/// Erases `folder`, the files listened to, off the interface thread: the engine may still be reading
/// one, which Windows then keeps. What is left after the last try goes at the next start.
pub(super) fn erase(folder: PathBuf) {
    if !folder.exists() {
        return;
    }
    std::thread::spawn(move || {
        for _ in 0..ERASE_TRIES {
            if std::fs::remove_dir_all(&folder).is_ok() {
                break;
            }
            std::thread::sleep(ERASE_PAUSE);
        }
        // Their common folder, unless another window listens meanwhile.
        if let Some(common) = folder.parent() {
            let _ = std::fs::remove_dir(common);
        }
    });
}

const ERASE_TRIES: usize = 50;
const ERASE_PAUSE: std::time::Duration = std::time::Duration::from_millis(100);

/// The chain of the tab in front, as the dialog asks about it.
struct FrontTab;

impl ChainSide for FrontTab {
    fn hindrance(&self, files: Files, place: Place) -> Option<String> {
        let command = match (place, files) {
            (Place::SelectedBlock, Files::Models) => CommandId::LoadModel,
            (Place::SelectedBlock, Files::ImpulseResponses) => CommandId::ImpulseResponse,
            (Place::NewBlock, Files::Models) => CommandId::Add,
            (Place::NewBlock, Files::ImpulseResponses) => CommandId::AddConvolution,
        };
        crate::with_window(|w| w.hindrance(command))
            .flatten()
            .map(|hindrance| hindrance.refusal().unwrap_or_default())
    }

    fn previewer(&self, files: Files) -> Option<Rc<dyn Previewer>> {
        let in_chain = self.hindrance(files, Place::SelectedBlock).is_none();
        let (kind, processor) = match files {
            Files::Models => (FileKind::Model, Processor::Nam),
            Files::ImpulseResponses => (FileKind::ImpulseResponse, Processor::Convolution),
        };
        crate::with_window(|w| {
            let session = w.session.borrow();
            let target = match session.selection().filter(|_| in_chain) {
                Some(block) => BrowsedBlock::InChain(block),
                None => BrowsedBlock::BeingAdded(preview::Added::of(
                    &session,
                    processor,
                    add_in_series,
                )?),
            };
            let tab = w.current_instance();
            Some(Rc::new(preview::WindowPreview { tab, target, kind }) as Rc<dyn Previewer>)
        })
        .flatten()
    }

    fn files_played(&self, folder: &Path) -> HashSet<String> {
        crate::with_window(|w| {
            let tabs = w.session.tabs().borrow();
            files_played(folder, tabs.tabs().map(|tab| tab.session().chain()))
        })
        .unwrap_or_default()
    }

    fn question_before_deleting(&self, files: &HashSet<String>) -> Option<String> {
        crate::with_window(|w| {
            let tabs = w.session.tabs().borrow();
            let gone = |file: &str| files.contains(file);
            let mut players = Players::of(tabs.current().session().chain(), gone);
            for (index, tab) in tabs.tabs().enumerate() {
                if index != tabs.current_index() {
                    players.add_from(Players::of(tab.session().chain(), gone), tab.name());
                }
            }
            players.question()
        })
        .flatten()
    }

    fn take_out(&self, files: &HashSet<String>) {
        crate::with_window(|w| w.take_out_files(files));
    }
}

impl MainWindow {
    /// Ctrl+Shift+T: the TONE3000 dialog, then the tone it loads into the chain, if any. The focus
    /// then goes to its block, otherwise back where it was.
    pub(super) fn browse_tone3000(&self) {
        let origin = self.origin();
        let tab = self.current_instance();
        let listening = self.listened_tones.join(NodeId::new().to_string());
        let loaded = self.browsing(|| {
            self.choose_tone(listening.clone())
                .is_some_and(|chosen| self.load_tone(chosen))
        });
        // Loaded while it still plays, the chain loads again only where it differs from what was
        // heard.
        self.end_preview(&tab);
        erase(listening);
        self.restore(if loaded { Origin::Chain } else { origin });
    }

    fn choose_tone(&self, listening: PathBuf) -> Option<Chosen> {
        let setup = self.tone3000.clone();
        let kept = setup.kept();
        let choices = Choices {
            list: self.tone3000_list.get(),
            ..Choices::from_settings(&self.settings.borrow())
        };
        let folders = self.user_folders();
        let keeper = {
            let setup = setup.clone();
            Arc::new(move |old: &Tokens, new: &Tokens| setup.keep_refreshed(old, new))
        };
        self.modal(|| {
            tone3000_dialog::show(
                &self.frame,
                tone3000_dialog::Start {
                    base: setup.base.clone(),
                    language: self.language.borrow().clone(),
                    kept,
                    choices,
                    search: self.tone3000_search.clone(),
                    folders,
                    loudness: self.loudness.clone(),
                    keeper,
                    chain: Rc::new(FrontTab),
                    listening,
                },
                move |outcome| {
                    crate::with_window(|w| w.follow_tone3000(&setup, outcome));
                },
            )
        })
    }

    /// Puts the file the dialog was closed on where it was asked for, as one undo step, by the
    /// agreement and the refusals of a file chosen in a browser: whether it went there.
    fn load_tone(&self, Chosen { place, file }: Chosen) -> bool {
        let selected = self.session.borrow().selection();
        match (place, selected, file) {
            (Place::SelectedBlock, Some(id), Facts::Model(info)) => {
                self.admit_model(id, info, Said::Chosen)
            }
            (Place::SelectedBlock, Some(id), Facts::Response(asset)) => {
                self.set_response(id, asset)
            }
            (Place::SelectedBlock, None, _) => false,
            (_, _, Facts::Chain(_) | Facts::Preset(_)) => {
                unreachable!("a tone holds models and impulse responses")
            }
            (Place::NewBlock, _, Facts::Model(info)) => self.admitted(&info).is_some_and(|asset| {
                let name = name_from_file(&asset.path, Processor::Nam);
                self.add_loaded(|session| {
                    session
                        .add_model(&name, asset, info.gear_type.as_deref())
                        .is_ok()
                })
            }),
            (Place::NewBlock, _, Facts::Response(asset)) => {
                app_log::write(
                    LogKind::Event,
                    &format!("impulse response {} ({})", asset.path, asset.sha256),
                );
                let name = impulse::block_name(&asset.path);
                self.add_loaded(|session| session.add_convolution(&name, asset).is_ok())
            }
        }
    }

    /// Takes `files` out of the chain of every tab: one undo step in each chain that plays one, which is
    /// then heard without it.
    fn take_out_files(&self, files: &HashSet<String>) {
        let gone = |file: &str| files.contains(file);
        let front = self.session.tabs().borrow().current_index();
        let plan = engine::snapshot(&self.session.borrow().heard());
        if self.session.borrow_mut().take_out_files(gone) {
            self.show_chain();
            self.reload_if_changed(&plan);
        }
        let mut tabs = self.session.tabs().borrow_mut();
        let mut local_changed = false;
        for index in (0..tabs.len()).filter(|index| *index != front) {
            let Some(tab) = tabs.get_mut(index) else {
                continue;
            };
            if !tab.session_mut().take_out_files(gone) {
                continue;
            }
            match tab.kind() {
                TabKind::Local => local_changed = true,
                TabKind::Remote(instance) => {
                    let chain = tab.session().chain().clone();
                    if let Some(worker) = self.remotes.borrow().get(instance) {
                        worker.publish(chain.clone(), &chain);
                    }
                }
            }
        }
        drop(tabs);
        if local_changed {
            let outcome = self.transport.borrow_mut().chain_changed();
            self.follow(outcome);
        }
    }

    /// The block `add` adds, shown and heard; the screen reader says it as the focus comes to it.
    fn add_loaded(&self, add: impl FnOnce(&mut Session) -> bool) -> bool {
        let plan = engine::snapshot(&self.session.borrow().heard());
        if !add(&mut self.session.borrow_mut()) {
            return false;
        }
        self.show_chain();
        self.reload_if_changed(&plan);
        let name = self.session.borrow().selected().map(|n| n.name.clone());
        self.journal(&fill(
            &t("{0}: {1}."),
            &[&tone3000_dialog::add_text(), &name.unwrap_or_default()],
        ));
        true
    }

    /// What the dialog's sign-ins and checks came to. Said at once, even while the browser has
    /// the foreground: the account's name is what the user waits for there.
    fn follow_tone3000(&self, setup: &Setup, outcome: &Outcome) {
        match outcome {
            Outcome::SignedIn(kept) => {
                setup.keep(kept);
                app_log::write(LogKind::Event, "TONE3000: signed in");
                self.announce(
                    Announcement::SignedIn,
                    &tone3000_dialog::signed_in_text(&kept.account),
                    Priority::Urgent,
                );
            }
            Outcome::Checked(kept) => setup.keep(kept),
            Outcome::Chose(choices) => {
                self.tone3000_list.set(choices.list);
                choices.write_to(&mut self.settings.borrow_mut());
                self.save_tone3000_settings();
            }
            // Urgent, as an ordinary one waits for the dialog to close; the focus, which stays
            // where it was, has the reader say nothing that this would cut.
            Outcome::Tab(name) => self.announce(Announcement::TabShown, name, Priority::Urgent),
            Outcome::Searched => {
                self.tone3000_search
                    .borrow()
                    .write_to(&mut self.settings.borrow_mut());
                self.save_tone3000_settings();
            }
            // Each failure in the Journal, with its reason; the end said at once. The download
            // already wrote them to the log.
            Outcome::Downloaded(Ok(summary)) => {
                for (model, error) in &summary.failed {
                    let name = model.name.clone().unwrap_or_else(|| model.id.to_string());
                    self.journal(&fill(
                        &t("{0} not downloaded: {1}"),
                        &[&name, &error.text()],
                    ));
                }
                self.announce(
                    Announcement::DownloadEnded,
                    &summary.text(),
                    Priority::Urgent,
                );
            }
            Outcome::Downloaded(Err(error)) => {
                self.announce(
                    Announcement::Tone3000Failed,
                    &error.text(),
                    Priority::Urgent,
                );
            }
            // Urgent, as the sign-in's result: an ordinary announcement waits for the dialog to
            // close.
            Outcome::Listed(text) => {
                self.announce(Announcement::ToneListLoaded, text, Priority::Urgent);
            }
            Outcome::Ended(error) => {
                setup.clear();
                self.tone3000_failed(error);
            }
            Outcome::Failed(error) => self.tone3000_failed(error),
            Outcome::Refused(text) => {
                self.announce(Announcement::Tone3000Failed, text, Priority::Urgent);
            }
            Outcome::CodeCopied(copied) => {
                let text = if *copied {
                    tone3000_dialog::code_copied_text()
                } else {
                    tone3000_dialog::code_not_copied_text()
                };
                self.announce(Announcement::CodeCopied, &text, Priority::Urgent);
            }
            Outcome::Deleted => self.announce(
                Announcement::DownloadEnded,
                &deleted_text(),
                Priority::Urgent,
            ),
            Outcome::Favorite(favorite) => {
                app_log::write(
                    LogKind::Event,
                    if *favorite {
                        "TONE3000: tone added to the favorites"
                    } else {
                        "TONE3000: tone removed from the favorites"
                    },
                );
                self.announce(
                    Announcement::Favorite,
                    &tone3000_dialog::favorite_text(*favorite),
                    Priority::Urgent,
                );
            }
            #[cfg(target_os = "macos")]
            Outcome::CheckState(checked) => self.announce_check_state(CheckToggle::Space, *checked),
            Outcome::NoSession => {
                app_log::write(LogKind::Event, "TONE3000: list asked without a session");
                self.announce(
                    Announcement::Tone3000Failed,
                    &Error::SessionEnded.text(),
                    Priority::Urgent,
                );
            }
        }
    }

    fn tone3000_failed(&self, error: &Error) {
        app_log::write(LogKind::Error, &format!("TONE3000: {error}"));
        self.announce(
            Announcement::Tone3000Failed,
            &error.text(),
            Priority::Urgent,
        );
    }

    fn save_tone3000_settings(&self) {
        if let Err(error) = self.save_settings() {
            self.settings_not_saved(&error);
        }
    }

    /// "Sign out of TONE3000": the session is forgotten, or the user is told there is none.
    pub(super) fn sign_out_of_tone3000(&self) {
        let (announcement, text) = if self.tone3000.clear() {
            app_log::write(LogKind::Event, "TONE3000: signed out");
            (Announcement::SignedOut, t("Signed out of TONE3000."))
        } else {
            (
                Announcement::NotSignedIn,
                Hindrance::SignedOut.refusal().unwrap_or_default(),
            )
        };
        self.announce(announcement, &text, Priority::Ordinary);
    }
}
