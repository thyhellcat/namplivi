//! What a start finds of the run before (`namplivi_core::last_session`), and what each run keeps of
//! itself for the next one.
//!
//! The start's order: the user's folders are settled (`main`); the chain is reopened, before the
//! window shows ([`MainWindow::reopen`]); the window shows, the focus on the chain; the update's
//! questions are asked, what the start did is said ([`MainWindow::after_the_window`]); then, while no
//! configuration was ever applied, "Audio configuration…" opens, otherwise the sound comes back if
//! the run before left it on ([`MainWindow::pulse_after_the_questions`]); at a first launch, the
//! welcome message comes last ([`MainWindow::pulse_welcome`]).

use std::path::{Path, PathBuf};

use namplivi_core::audio::first;
use namplivi_core::folders::Moves;
use namplivi_core::last_session::{self, Backup, Reopened, Sound, Writer};
use namplivi_core::project::{self, Document};
use namplivi_core::shown_once::{self, Once};
use namplivi_core::supplied;
use namplivi_core::updates::rescue::{self, Rescue};

use super::projects::Opening;
use super::updates::RescueFound;
use super::*;

/// How often the local chain is compared with its backup.
const BACKUP_MS: u64 = 1_000;
/// How long the last step of a start waits for the releases to answer whether a later version is
/// published: past it, the sound starts, and that version is not offered.
const UPDATE_ANSWER_MS: u64 = 3_000;

/// What a first launch proposes for the devices the system lists now.
pub(super) fn proposed_configuration() -> AudioConfiguration {
    first::proposed(
        &platform::asio_drivers(),
        &platform::recording_devices(),
        platform::output_preference,
        platform::input_preference,
    )
}

/// What the window keeps for the next start.
#[derive(Default)]
pub(super) struct Kept {
    /// Writes the backup of the local chain; `None`: no data folder, or the window closes.
    writer: RefCell<Option<Writer>>,
    /// The backup last given to the writer.
    backup: RefCell<Option<Backup>>,
    looked: Cell<u64>,
    /// What the start still has to do after the update's questions, and until when it waits for
    /// them.
    last_step: Cell<Option<(LastStep, u64)>>,
    /// "Audio configuration…" opens by itself: the welcome message follows it, if never shown.
    pub(super) welcomes: Cell<bool>,
    /// The sound of the run before waits for the user's answer about the audio input.
    coming_back: Cell<bool>,
    /// The last project waits for its questions: it stays the last one, and nothing is backed up.
    last_project_waits: Cell<bool>,
}

/// What a start ends with, once the update's questions are over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LastStep {
    /// No configuration was ever applied: "Audio configuration…" opens, filled with a proposal.
    Configuration,
    /// The sound of the run before comes back.
    Sound,
}

/// The time of a last step that waits for the searches and the questions of the start.
const NOT_YET: u64 = u64::MAX;

/// What the reopening leaves to do once the window shows.
pub(super) struct AtStart {
    rescue: RescueFound,
    opened: Option<String>,
    restored: bool,
    /// Why something was not reopened.
    failed: Vec<String>,
    /// The last project, whose opening needs the window: a model of unknown rate waits for the
    /// user's agreement, or a file is to be looked for.
    to_open: Option<PathBuf>,
    /// Whether the starting chain stands in for one that is not reopened.
    starting_chain: bool,
    last_step: Option<LastStep>,
    /// The run before left the emergency mute on: to say, unlike one the user puts meanwhile, which
    /// its chord says.
    left_muted: bool,
}

impl MainWindow {
    /// Before the window shows: the changes kept for an update, otherwise the chain of a run that
    /// stopped unexpectedly, otherwise the last project, otherwise the starting chain, in the local
    /// tab. `no_first_launch`: `--no-first-launch`.
    pub(super) fn reopen(&self, moves: &Moves, no_first_launch: bool) -> AtStart {
        let rescue = self.restore_rescue(moves);
        let path = self.session_path.as_deref();
        let backup = path.and_then(last_session::read);
        let plan = {
            let settings = self.settings.borrow();
            last_session::plan(
                matches!(rescue, RescueFound::Restored),
                backup,
                last_session::last_project(&settings).map(|path| moves.follow(&path)),
                Sound::read(&settings),
            )
        };
        let applied = self.applied.get();
        let last_step = if plan.sound && applied {
            Some(LastStep::Sound)
        } else if !no_first_launch && !applied {
            Some(LastStep::Configuration)
        } else {
            None
        };
        // Before the window shows: what the user does of the sound from then on counts.
        self.kept
            .last_step
            .set(last_step.map(|step| (step, NOT_YET)));
        self.kept
            .welcomes
            .set(last_step == Some(LastStep::Configuration));
        let mut start = AtStart {
            rescue,
            opened: None,
            restored: false,
            failed: Vec::new(),
            to_open: None,
            starting_chain: !no_first_launch,
            last_step,
            left_muted: self.emergency.borrow().is_on(),
        };
        if let (Some(error), Some(path)) = (&plan.damaged, path) {
            let kept = match rescue::set_aside(path, last_session::DAMAGED_NAME) {
                Ok(aside) => format!("set aside as {}", aside.display()),
                Err(e) => format!("not set aside: {e}"),
            };
            app_log::write(
                LogKind::Error,
                &format!("backup refused: {error:?}; {kept}"),
            );
            start.failed.push(last_session::not_restored_text(error));
        }
        match plan.chain {
            Reopened::Rescue | Reopened::Nothing => {}
            Reopened::Backup(backup) => {
                self.give_back(backup.follow(moves));
                start.restored = true;
            }
            Reopened::Project(path) => self.reopen_last(path, &mut start),
        }
        // A sound the unexpected stop holds back is stopped from then on, as by F5.
        if !plan.sound {
            self.keep_sound(false);
        }
        if start.to_open.is_some() {
            self.kept.last_project_waits.set(true);
            return start;
        }
        let reopened = start.opened.is_some() || start.restored;
        if !reopened && !matches!(start.rescue, RescueFound::Restored) && start.starting_chain {
            self.give_the_starting_chain();
        }
        self.keep_the_local_tab();
        start
    }

    /// The local tab's chain is settled: its project is kept for the next start, and it is backed up
    /// from now on.
    fn keep_the_local_tab(&self) {
        self.keep_last_project();
        *self.kept.writer.borrow_mut() = self.session_path.clone().map(|path| {
            Writer::start(path, |error| {
                app_log::write(LogKind::Error, &format!("backup not written: {error:?}"));
            })
        });
        self.back_up();
    }

    /// The chain of a run that stopped unexpectedly, attached to its project file.
    fn give_back(&self, backup: Backup) {
        let Backup {
            kept: Rescue { project, origin },
            modified,
        } = backup;
        app_log::write(
            LogKind::Landmark,
            &format!(
                "the run before stopped unexpectedly: its chain is restored, modified {modified}, \
                 project {}",
                origin
                    .as_deref()
                    .map_or("none".to_string(), |p| p.display().to_string())
            ),
        );
        let chain = project.chain.clone();
        let document = match origin {
            Some(path) if !modified => Document::opened(path, project),
            // With no file, the backup alone holds the chain.
            origin => Document::restored(origin),
        };
        self.replace_local_chain(chain, document);
    }

    /// No chain to reopen: the example chain to start from, so that the guitar is heard right away.
    /// The user did not open it: nothing is said, and it is no recent project.
    fn give_the_starting_chain(&self) {
        let chains = self.user_folders().chains;
        match supplied::starting_chain(&chains, &self.kept_files, &self.consents.borrow()) {
            Ok((path, project)) => {
                app_log::write(LogKind::Event, "no chain to reopen: the starting chain");
                self.take_project(&path, project);
            }
            Err(error) => {
                app_log::write(LogKind::Error, &format!("no starting chain: {error}"));
            }
        }
    }

    /// The last project, at `path`. A refused one is told once: it is the last project no more.
    fn reopen_last(&self, path: PathBuf, start: &mut AtStart) {
        match project::open(&path, &self.kept_files) {
            Ok(opened)
                if opened.missing.is_empty()
                    && opened
                        .project
                        .rates_to_agree(&self.consents.borrow())
                        .is_empty() =>
            {
                start.opened = Some(project::opened_text(false));
                self.take_project(&path, opened.project);
            }
            Ok(_) => start.to_open = Some(path),
            Err(error) => {
                app_log::write(
                    LogKind::Error,
                    &format!("last project {} refused: {error:?}", path.display()),
                );
                start
                    .failed
                    .push(last_session::not_reopened_text(&path, &error));
            }
        }
    }

    /// Once the window is up and the event loop runs: the update's questions, then what the start
    /// did of the run before.
    pub(super) fn after_the_window(&self, start: AtStart) {
        let given_back = start.restored || matches!(start.rescue, RescueFound::Restored);
        self.updates_at_start(start.rescue);
        let say = |announcement, text: &str| self.announce(announcement, text, Priority::Ordinary);
        if !start.failed.is_empty() {
            say(Announcement::SessionNotReopened, &start.failed.join(" "));
        }
        if start.restored {
            say(
                Announcement::SessionRestored,
                &last_session::restored_text(),
            );
        }
        if given_back {
            self.look_for_files_given_back();
        }
        if start.left_muted && self.emergency.borrow().is_on() {
            let muted = Say::Muted;
            say(muted.announcement(), &muted.text(platform::current()));
        }
        // The end of the loading is the sound's, when it comes back.
        let sound = start.last_step == Some(LastStep::Sound);
        if let Some(opened) = start.opened.filter(|_| !sound) {
            say(Announcement::ProjectOpened, &opened);
        }
        if let Some(path) = start.to_open {
            self.open_the_last_project(&path, start.starting_chain);
        }
        if let Some((step, _)) = self.kept.last_step.get() {
            let until = self.now() + UPDATE_ANSWER_MS;
            self.kept.last_step.set(Some((step, until)));
        }
    }

    /// The last project, once its questions are asked. Until it is opened or refused, an unexpected
    /// end leaves it the last one, for the next start to ask again.
    fn open_the_last_project(&self, path: &Path, starting_chain: bool) {
        let opened = self.open_project_at(path, Origin::Chain, Opening::Chosen);
        if !opened && starting_chain {
            self.give_the_starting_chain();
            self.show_chain();
        }
        self.kept.last_project_waits.set(false);
        self.keep_the_local_tab();
    }

    /// The start's last step, once the update's questions are over and neither a dialog nor a menu
    /// is open.
    pub(super) fn pulse_after_the_questions(&self) {
        let Some((step, until)) = self.kept.last_step.get() else {
            return;
        };
        if until == NOT_YET {
            return;
        }
        // The devices are the local tab's to choose.
        let elsewhere = step == LastStep::Configuration && self.current_instance().is_some();
        let asks = self.updates.borrow().asks_at_start(self.now() < until);
        if elsewhere || asks || self.modal_depth.get() > 0 || self.menu_open.get() {
            return;
        }
        self.kept.last_step.set(None);
        match step {
            LastStep::Configuration => {
                app_log::write(
                    LogKind::Event,
                    "none was ever applied: the audio configuration opens",
                );
                self.configure_then_start();
            }
            LastStep::Sound => self.bring_the_sound_back(),
        }
    }

    /// Whether "Audio configuration…" is still to open by itself, or waits for the list of the
    /// devices.
    pub(super) fn audio_configuration_is_to_come(&self) -> bool {
        self.kept.last_step.get().is_some() || self.devices.borrow().is_some()
    }

    /// Whether `once` is shown now, for the first time: then kept as shown, even if the settings
    /// cannot be saved, so that this run shows it once.
    pub(super) fn shows_first(&self, once: Once) -> bool {
        if self.no_first_launch || !shown_once::is_due(&self.settings.borrow(), once) {
            return false;
        }
        shown_once::mark_shown(&mut self.settings.borrow_mut(), once);
        if let Err(error) = self.save_settings() {
            self.settings_not_saved(&error);
        }
        true
    }

    /// The sound of the run before comes back, through the same checks as F5.
    fn bring_the_sound_back(&self) {
        app_log::write(LogKind::Event, "the sound comes back, as it was left");
        self.kept.coming_back.set(true);
        self.once_input_access_is_known(|w| {
            w.kept.coming_back.set(false);
            let configuration = w.audio.borrow().clone();
            if !w.f5_opens_the_device() {
                return;
            }
            if !w.may_start(&configuration) {
                w.keep_sound(false);
                return;
            }
            let cut = w.emergency.borrow().is_on();
            let outcome = w.transport.borrow_mut().come_back(cut);
            w.follow(outcome);
        });
    }

    /// The user starts or stops the sound himself: the start does nothing more of it.
    pub(super) fn sound_taken_over(&self) {
        self.kept.last_step.set(None);
        self.kept.coming_back.set(false);
    }

    /// Whether the sound of the run before is still to come back.
    pub(super) fn sound_is_coming_back(&self) -> bool {
        let waits = matches!(self.kept.last_step.get(), Some((LastStep::Sound, _)));
        waits || self.kept.coming_back.get()
    }

    /// Keeps whether the sound is on, for the next start.
    pub(super) fn keep_sound(&self, on: bool) {
        self.keep_sound_as(Sound {
            on,
            cut: self.emergency.borrow().is_on(),
        });
    }

    /// Keeps whether the emergency mute holds the sound, for the next start.
    pub(super) fn keep_emergency(&self) {
        let on = Sound::read(&self.settings.borrow()).on;
        self.keep_sound(on);
    }

    fn keep_sound_as(&self, sound: Sound) {
        if sound.write_to(&mut self.settings.borrow_mut()) {
            self.save_unsaid();
        }
    }

    /// Keeps the project the local tab holds, for the next start.
    pub(super) fn keep_last_project(&self) {
        if self.kept.last_project_waits.get() {
            return;
        }
        let changed = last_session::set_last_project(
            &mut self.settings.borrow_mut(),
            self.document.borrow().path(),
        );
        if changed {
            self.save_unsaid();
        }
    }

    /// Saves the settings the user did not change himself: a failure goes to the log alone.
    pub(super) fn save_unsaid(&self) {
        if let Err(error) = self.save_settings() {
            app_log::write(LogKind::Error, &error.log_text());
        }
    }

    /// Writes the local chain's backup, at most once every [`BACKUP_MS`], when it changed.
    pub(super) fn pulse_backup(&self, now: u64) {
        if now.saturating_sub(self.kept.looked.get()) >= BACKUP_MS {
            self.kept.looked.set(now);
            self.back_up();
        }
    }

    fn back_up(&self) {
        let writer = self.kept.writer.borrow();
        let Some(writer) = writer.as_ref() else {
            return;
        };
        let project = self.current_project();
        let now = {
            let document = self.document.borrow();
            Backup {
                modified: document.is_modified(&project),
                kept: Rescue {
                    project,
                    origin: document.path().map(Path::to_path_buf),
                },
            }
        };
        let mut last = self.kept.backup.borrow_mut();
        if last.as_ref() != Some(&now) {
            writer.write(now.clone());
            *last = Some(now);
        }
    }

    /// The window closes. `asked`: the user was asked about the changes it held. Otherwise, as when
    /// the system ends Namplivi, they stay in the backup, which the next start gives back, unless
    /// the rescue has them.
    pub(super) fn end_backup(&self, asked: bool) {
        let rescued = self.rescue_path.as_deref().is_some_and(Path::exists);
        let lost = !asked && !rescued && self.is_modified();
        if lost {
            self.back_up();
        }
        let Some(writer) = self.kept.writer.borrow_mut().take() else {
            return;
        };
        if lost {
            writer.leave();
        } else if let Err(error) = writer.remove() {
            app_log::write(LogKind::Error, &format!("backup not removed: {error}"));
        }
    }
}
