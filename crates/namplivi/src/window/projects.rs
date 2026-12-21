//! Projects: open (Ctrl+O), save (Ctrl+S), save as (Ctrl+Shift+S), and the question asked
//! before changes would be lost. The file format is the core's (`project`).

use std::path::{Path, PathBuf};

use namplivi_core::chain::NodeId;
use namplivi_core::chain_details::brought_back_missing;
use namplivi_core::examples;
use namplivi_core::kept_files::KeptFiles;
use namplivi_core::model::chain_consent_question;
use namplivi_core::project::{self, Document, Missing, Opened, Project};

use super::tone3000::erase;
use super::*;
use crate::platform::AlertButton;
use crate::search_dialog;

/// How a project came to be opened, which decides what is said of it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Opening {
    /// The user chose the file: that it is open.
    Chosen,
    /// The next or previous one of the folder, by this command: its name, at every level, once it is heard.
    Neighbour(CommandId),
}

impl MainWindow {
    /// The local tab's chain as it is now: what a save writes, and what closing protects. The
    /// audio configuration is the machine's, in the settings: no part of it. A remote tab's chain
    /// lives in its instance.
    pub(super) fn current_project(&self) -> Project {
        Project {
            chain: self
                .session
                .tabs()
                .borrow_mut()
                .local_mut()
                .session()
                .chain()
                .clone(),
        }
    }

    pub(super) fn is_modified(&self) -> bool {
        self.document.borrow().is_modified(&self.current_project())
    }

    /// Whether losing the local chain asks first: an empty one has nothing to lose.
    pub(super) fn has_changes_to_protect(&self) -> bool {
        self.document
            .borrow()
            .has_changes_to_protect(&self.current_project())
    }

    /// The folder the picker of chains starts in: the open project's, otherwise the last one a
    /// project was opened from or saved in, otherwise the projects folder.
    fn project_folder(&self) -> String {
        let own = self
            .document
            .borrow()
            .path()
            .and_then(Path::parent)
            .map(Path::to_path_buf);
        self.start_folder(folders::Kind::Project, own.as_deref())
            .display()
            .to_string()
    }

    /// Ctrl+O in the local tab: [`MainWindow::open_project_at`] on the file chosen.
    pub(super) fn open_project(&self) {
        // Before the dialog takes the focus: a refused text keeps it.
        if !self.accept_typed() {
            return;
        }
        let folder = self.project_folder();
        let own = self.document.borrow().path().map(Path::to_path_buf);
        self.choose_chain(&folder, own.as_deref());
    }

    /// The picker of chains on `folder`, its list on `own`, the file of the chain in the tab in
    /// front, if it is there, then [`MainWindow::open_project_at`] on the file chosen. A chain listened
    /// to plays until then, and the one open is heard again if none replaces it.
    pub(super) fn choose_chain(&self, folder: &str, own: Option<&Path>) {
        let origin = self.origin();
        let tab = self.current_instance();
        let listened = self.listened_tones.join(NodeId::new().to_string());
        self.browsing(|| match self.pick_chain(folder, own, listened.clone()) {
            Some(path) => {
                self.open_project_at(&path, origin, Opening::Chosen);
            }
            None => self.restore(origin),
        });
        self.end_preview(&tab);
        erase(listened);
    }

    /// The file chosen in the picker, the files of the chains listened to copied in `listened`.
    fn pick_chain(&self, folder: &str, own: Option<&Path>, listened: PathBuf) -> Option<PathBuf> {
        let previewer = Rc::new(preview::WholePreview::new(
            self.current_instance(),
            preview::Tried::Chain {
                files: KeptFiles::beside(listened, &self.kept_files),
                folders: self.user_folders(),
            },
        ));
        let choices = Choices::for_chains(&self.settings.borrow());
        let chosen = self.modal(|| {
            file_browser::show(
                &self.frame,
                FileKind::Chain,
                folder,
                own,
                choices,
                previewer.clone(),
                self.loudness.clone(),
            )
        });
        previewer.close();
        if chosen.choices.preview != choices.preview {
            (chosen.choices).write_for_chains(&mut self.settings.borrow_mut());
            if let Err(error) = self.save_settings() {
                self.settings_not_saved(&error);
            }
        }
        chosen.file.map(|file| PathBuf::from(file.path()))
    }

    /// Opens the project at `path` in the tab in front: into the instance in a remote tab,
    /// otherwise in place of the local chain. There, the file is read and validated in full first: a
    /// refused one leaves the open chain as it was. Then the changes are protected, and the project,
    /// as the file holds it after that, replaces the chain, its history and the internal clipboard.
    /// Sound that plays goes on with the new chain; stopped, it stays stopped. The audio
    /// configuration stays as it was. Refused or given up, the focus goes back to `origin`.
    /// Whether it was opened.
    pub(super) fn open_project_at(&self, path: &Path, origin: Origin, opening: Opening) -> bool {
        if self.current_instance().is_some() {
            return self.open_into_instance_at(path, origin, opening);
        }
        let before = project::load(path);
        let Some(opened) = self.read_project(path) else {
            self.pass_over(path, opening);
            self.restore(origin);
            return false;
        };
        if !self.protect_changes() {
            self.restore(origin);
            return false;
        }
        // Read again only if the question saved the changes onto this very file.
        let opened = if project::load(path) == before {
            Some(opened)
        } else {
            self.read_project(path)
        };
        let Some(opened) = opened else {
            self.restore(origin);
            return false;
        };
        let Opened { project, missing } = opened;
        self.close_meter(false);
        self.take_project(path, project);
        self.remember_project(path);
        self.show_chain();
        self.page().chain.tree.set_focus();
        // After the session: the work takes the chain it holds now.
        let outcome = self.transport.borrow_mut().project_opened();
        self.to_name.take();
        match opening {
            Opening::Chosen => self.announce(
                Announcement::ProjectOpened,
                &project::opened_text(outcome.work.is_some()),
                Priority::Ordinary,
            ),
            Opening::Neighbour(_) => self.to_name.set(Some(path.to_path_buf())),
        }
        self.follow(outcome);
        self.name_opened_project();
        self.say_missing(&missing);
        true
    }

    /// `chain`, held by `document`, in place of the local chain, its history and the internal
    /// clipboard. Nothing is shown nor said.
    pub(super) fn replace_local_chain(&self, chain: Chain, document: Document) {
        *self.session.borrow_mut() = Session::new(chain);
        *self.document.borrow_mut() = document;
        self.name_local_tab();
    }

    /// `project`, read from `path`, in place of the local chain.
    pub(super) fn take_project(&self, path: &Path, project: Project) {
        let chain = project.chain.clone();
        self.replace_local_chain(chain, Document::opened(path.to_path_buf(), project));
        app_log::write(
            LogKind::Event,
            &format!("project {} opened", path.display()),
        );
    }

    /// Names the files that an undo or a redo brought back into the chain, `before` without them, and
    /// that are no longer in their place: a download may have gone to the bin since.
    pub(super) fn say_brought_back_missing(&self, before: &Chain) {
        let text = brought_back_missing(before, self.session.borrow().chain());
        if let Some(text) = text {
            app_log::write(LogKind::Error, &text);
            self.announce(Announcement::ProjectFilesMissing, &text, Priority::Ordinary);
        }
    }

    /// Names the files of the chain just opened that are nowhere, if any: a failure, said at every
    /// level.
    pub(super) fn say_missing(&self, missing: &[Missing]) {
        if missing.is_empty() {
            return;
        }
        for file in missing {
            app_log::write(
                LogKind::Error,
                &format!(
                    "file of the project not found: {} ({})",
                    file.path, file.sha256
                ),
            );
        }
        self.announce(
            Announcement::ProjectFilesMissing,
            &Missing::text(missing),
            Priority::Ordinary,
        );
    }

    /// The project at `path`, validated in full, its files given a place on this computer; a refused
    /// one is said, and none is given. None is given either without this user's agreement to each
    /// model of unknown rate. The files that are no longer in their place are looked for in the
    /// user's folders.
    pub(super) fn read_project(&self, path: &Path) -> Option<Opened> {
        match project::open(path, &self.kept_files) {
            Ok(opened) => self
                .agree_to_project(&opened.project)
                .then(|| self.look_for_files(path.parent(), opened)),
            Err(error) => {
                app_log::write(
                    LogKind::Error,
                    &format!("project {} refused: {error:?}", path.display()),
                );
                self.warn(&project::refused_text(&error));
                None
            }
        }
    }

    /// The local chain a start gave back from a file of the data folder, which holds none of its
    /// files: those no longer in their place are looked for, as at the opening of a project, and
    /// those still missing are named. What is found is no change to save.
    pub(super) fn look_for_files_given_back(&self) {
        let project = self.current_project();
        let origin = self.document.borrow().path().map(Path::to_path_buf);
        let opened = match project::settle(project.clone(), origin.as_deref(), &self.kept_files) {
            Ok(opened) => opened,
            Err(error) => {
                app_log::write(LogKind::Error, &format!("files not given back: {error:?}"));
                return;
            }
        };
        let beside = origin.as_deref().and_then(Path::parent);
        let Opened {
            project: found,
            missing,
        } = self.look_for_files(beside, opened);
        if found != project {
            let modified = self.document.borrow().is_modified(&project);
            let chain = found.chain.clone();
            let document = match origin {
                Some(path) if !modified => Document::opened(path, found),
                _ => self.document.take(),
            };
            self.replace_local_chain(chain, document);
            self.show_chain();
        }
        self.say_missing(&missing);
    }

    /// `beside`: the folder of the project's file, if it has one.
    fn look_for_files(&self, beside: Option<&Path>, opened: Opened) -> Opened {
        if opened.missing.is_empty() {
            return opened;
        }
        let found = search_dialog::find(
            &self.frame,
            opened.missing.clone(),
            beside.map(Path::to_path_buf).unwrap_or_default(),
            self.user_folders(),
            |show| self.modal(show),
        );
        for (sha256, place) in &found {
            app_log::write(
                LogKind::Event,
                &format!("file of the project found: {} ({sha256})", place.display()),
            );
        }
        opened.with_found(&found)
    }

    /// Whether the user agrees to the rate of every model of unknown rate `project` plays, each
    /// asked once for its content.
    fn agree_to_project(&self, project: &Project) -> bool {
        let rates = project.rates_to_agree(&self.consents.borrow());
        rates.iter().all(|(path, sha256, rate)| {
            let question = chain_consent_question(project::file_name(path), *rate);
            let agreed = self.agree_to_rate(&question, path, sha256, *rate);
            if !agreed {
                app_log::write(
                    LogKind::Event,
                    &format!("project not opened: {path} not agreed at {rate} Hz"),
                );
            }
            agreed
        })
    }

    /// The content of fingerprint `sha256` where a save may still find it once it is gone from its
    /// place: among the files projects brought, in the project open, or in what an instance sent.
    pub(super) fn content_elsewhere(&self, sha256: &str) -> Option<Vec<u8>> {
        let of_instance = || {
            let remotes = self.remotes.borrow();
            remotes
                .values()
                .find_map(|worker| worker.remote().content(sha256))
        };
        let of_project = || {
            let document = self.document.borrow();
            project::held_content(document.path()?, sha256)
        };
        self.kept_files
            .content(sha256)
            .or_else(of_instance)
            .or_else(of_project)
    }

    /// Says that the chain is saved at `path`, and names the files at `missing` the project does not
    /// hold: a failure, said at every level, and shown when the window is about to close, which would
    /// take the announcement with it.
    pub(super) fn say_saved(&self, path: &Path, missing: &[String]) {
        if missing.is_empty() {
            let text = project::saved_text(path);
            return self.announce(Announcement::ProjectSaved, &text, Priority::Ordinary);
        }
        for file in missing {
            app_log::write(LogKind::Error, &format!("not saved in the project: {file}"));
        }
        let text = project::saved_without_text(path, missing);
        if self.closing.get() {
            return self.warn(&text);
        }
        self.announce(
            Announcement::ProjectSavedIncomplete,
            &text,
            Priority::Ordinary,
        );
    }

    /// Ctrl+N. Once the changes are protected, an empty chain replaces the chain, its history and
    /// the internal clipboard, and the project's file is forgotten: the next Ctrl+S asks where.
    /// The sound goes on, through the empty chain.
    pub(super) fn new_chain(&self) {
        let origin = self.origin();
        if !self.protect_changes() {
            self.restore(origin);
            return;
        }
        let plan = engine::snapshot(&self.session.borrow().heard());
        self.replace_local_chain(Chain::empty(), Document::default());
        self.to_name.take();
        app_log::write(LogKind::Event, "new chain");
        self.show_chain();
        self.reload_if_changed(&plan);
        self.page().chain.tree.set_focus();
        self.announce(
            Announcement::NewChain,
            &project::new_chain_text(),
            Priority::Ordinary,
        );
    }

    /// Ctrl+S, or Ctrl+Shift+S with `choose`: writes the chain,
    /// keeping the previous save as `.bak`. A first save asks where, and so does the first save
    /// of a project opened from a name without an extension: the name with the project's
    /// extension is proposed, never written over unasked. It asks too once nothing of the saved
    /// chain is left: another chain made in its place would replace it. An example is never written:
    /// its name is proposed among the user's chains. Whether it was saved.
    pub(super) fn save_project(&self, choose: bool) -> bool {
        // Text typed in a setting is part of the chain to save; a refused one keeps the focus.
        if !self.accept_typed() {
            return false;
        }
        let (rewritten, known) = {
            let document = self.document.borrow();
            let chains = self.user_folders().chains;
            let rewritten = document.to_rewrite(&self.current_project(), &chains);
            (
                rewritten.filter(|_| !choose).map(Path::to_path_buf),
                document.path().map(Path::to_path_buf),
            )
        };
        let path = match rewritten {
            Some(path) => path,
            None => {
                let own = known.as_deref().and_then(Path::parent);
                let Some(path) = self.ask_where_to_save_chain(own, known.as_deref()) else {
                    return false;
                };
                path
            }
        };
        let project = self.current_project();
        match project::save(&path, &project, &|sha256| self.content_elsewhere(sha256)) {
            Ok(missing) => {
                app_log::write(LogKind::Event, &format!("project {} saved", path.display()));
                self.say_saved(&path, &missing);
                self.remember_project(&path);
                self.document.borrow_mut().saved(path, project);
                self.name_local_tab();
                true
            }
            Err(error) => {
                app_log::write(
                    LogKind::Error,
                    &format!("project {} not saved: {error:?}", path.display()),
                );
                self.warn(&error.text());
                false
            }
        }
    }

    /// Where to save a chain: the save dialog on `own`, as [`examples::folder_to_save_in`] has it,
    /// the name of `proposed` offered. The examples' folder is refused with its reason, then the
    /// dialog comes back on the user's folder for chains, the name kept. `None` when the user gives up.
    pub(super) fn ask_where_to_save_chain(
        &self,
        own: Option<&Path>,
        proposed: Option<&Path>,
    ) -> Option<PathBuf> {
        let folders = self.user_folders();
        let mut folder = examples::folder_to_save_in(&self.settings.borrow(), &folders, own);
        let mut proposed = proposed.map(project::save_path);
        loop {
            // Written to the log, which is where a test reads it.
            let start = self.start_folder(folders::Kind::Project, Some(&folder));
            let file = proposed
                .as_deref()
                .and_then(Path::file_name)
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let path = self.ask_where_to_save(
                CommandId::SaveAs,
                &start.display().to_string(),
                &file,
                &project::filter(),
                project::save_path,
            )?;
            if !examples::is_among(&folders.chains, &path) {
                return Some(path);
            }
            app_log::write(
                LogKind::Event,
                &format!("project {} not saved: among the examples", path.display()),
            );
            self.warn(&examples::not_among_text());
            folder = folders.chains.clone();
            proposed = Some(path);
        }
    }

    /// The system's save dialog of the command `title`, on `folder`, the name `file` proposed: the
    /// file to write, `written` giving a name without the extension its own. `None` when the user
    /// cancels, or refuses to replace a file.
    pub(super) fn ask_where_to_save(
        &self,
        title: CommandId,
        folder: &str,
        file: &str,
        wildcard: &str,
        written: fn(&Path) -> PathBuf,
    ) -> Option<PathBuf> {
        let chosen = self.modal(|| {
            let picker = FileDialog::builder(&self.frame)
                .with_message(&plain(&command_label(title)))
                .with_default_dir(folder)
                .with_default_file(file)
                .with_wildcard(wildcard)
                .with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
                .build();
            (picker.show_modal() == ID_OK)
                .then(|| picker.get_path())
                .flatten()
        });
        let chosen = PathBuf::from(chosen?);
        let path = written(&chosen);
        // Under the filter of the files saved the dialog itself appends their extension; under "All
        // files" it does not, and it asked about the name typed, not this one.
        (path == chosen || !path.exists() || self.confirm_replace(&path)).then_some(path)
    }

    /// Whether the user agrees to write over `path`. No is the default.
    pub(super) fn confirm_replace(&self, path: &Path) -> bool {
        let answer = self.modal(|| {
            MessageDialog::builder(&self.frame, &project::replace_question(path), "Namplivi")
                .with_style(
                    MessageDialogStyle::YesNo
                        | MessageDialogStyle::NoDefault
                        | MessageDialogStyle::IconQuestion,
                )
                .build()
                .show_modal()
        });
        app_log::write(
            LogKind::Event,
            &format!("replace {}: answer {answer}", path.display()),
        );
        answer == ID_YES
    }

    /// Before what would lose unsaved changes: asks whether to save them. `false` when the user
    /// cancels, or a save fails or is cancelled. Nothing is asked without changes, nor over an
    /// empty chain. Text typed in a setting is one of them, accepted first; a refused one keeps the
    /// focus: `false`.
    pub(super) fn protect_changes(&self) -> bool {
        if !self.accept_typed() {
            return false;
        }
        if !self.has_changes_to_protect() {
            return true;
        }
        app_log::write(LogKind::Event, "unsaved changes: asked");
        let answer = self.modal(|| self.ask_to_save());
        app_log::write(LogKind::Event, &format!("unsaved changes: answer {answer}"));
        match answer {
            ID_YES => self.save_project(false),
            ID_NO => true,
            _ => false,
        }
    }

    /// Puts the question on unsaved changes: `ID_YES`, `ID_NO`, or `ID_CANCEL`, which Escape answers.
    fn ask_to_save(&self) -> i32 {
        let question = project::unsaved_question();
        if platform::current() == Platform::Mac {
            let titles = [plain(&t("&Yes")), plain(&t("&No")), t("Cancel")];
            let titles = titles.each_ref().map(String::as_str);
            return match platform::alert(&question, &titles, AlertButton::Third, None).pressed {
                AlertButton::First => ID_YES,
                AlertButton::Second => ID_NO,
                AlertButton::Third => ID_CANCEL,
            };
        }
        MessageDialog::builder(&self.frame, &question, "Namplivi")
            .with_style(
                MessageDialogStyle::YesNo
                    | MessageDialogStyle::Cancel
                    | MessageDialogStyle::IconQuestion,
            )
            .build()
            .show_modal()
    }

    pub(super) fn warn(&self, text: &str) {
        self.modal(|| {
            MessageDialog::builder(&self.frame, text, "Namplivi")
                .with_style(MessageDialogStyle::OK | MessageDialogStyle::IconWarning)
                .build()
                .show_modal()
        });
    }
}
