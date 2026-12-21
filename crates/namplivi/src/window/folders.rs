//! The user's folders in the window (`namplivi_core::folders`): where each file dialog starts,
//! what it remembers, and the commands of File, Open a folder.

use std::path::Path;

pub(super) use namplivi_core::folders::Kind;
use namplivi_core::folders::{self, UserFolders};

use super::*;

impl MainWindow {
    pub(super) fn user_folders(&self) -> UserFolders {
        UserFolders::in_documents(&self.documents)
    }

    /// The folder a dialog choosing a file of `kind` starts in, `own` the folder of the block's
    /// file or of the open project. Written to the log, which is where a test reads it.
    pub(super) fn start_folder(&self, kind: Kind, own: Option<&Path>) -> PathBuf {
        self.start_folder_in(kind, own, self.user_folders().of(kind))
    }

    /// As [`MainWindow::start_folder`], in `usual` rather than the user's folder for that kind.
    pub(super) fn start_folder_in(&self, kind: Kind, own: Option<&Path>, usual: &Path) -> PathBuf {
        let folder = folders::start_in(&self.settings.borrow(), kind, own, usual);
        app_log::write(
            LogKind::Event,
            &format!("{} dialog starts in {}", kind.log_name(), folder.display()),
        );
        folder
    }

    /// Remembers `folder` as the last one a file of `kind` was chosen from, in the settings.
    pub(super) fn remember_folder(&self, kind: Kind, folder: &Path) {
        folders::remember(&mut self.settings.borrow_mut(), kind, folder);
        if let Err(error) = self.save_settings() {
            self.settings_not_saved(&error);
        }
    }

    /// "Open the chains folder", "Open the models folder" or "Open the impulse responses
    /// folder".
    pub(super) fn open_user_folder(&self, kind: Kind) {
        self.open_made_folder(self.user_folders().of(kind));
    }

    /// "Open the Namplivi folder".
    pub(super) fn open_namplivi_folder(&self) {
        self.open_made_folder(&folders::in_documents(&self.documents));
    }

    /// The Explorer or the Finder on `folder`, made first if it is missing.
    pub(super) fn open_made_folder(&self, folder: &Path) {
        let opened = std::fs::create_dir_all(folder).is_ok() && platform::open_folder(folder);
        if !opened {
            self.folder_not_opened(folder);
        }
    }

    /// Logs and says that the system did not open `folder`.
    pub(super) fn folder_not_opened(&self, folder: &std::path::Path) {
        app_log::write(
            LogKind::Error,
            &format!("folder not opened: {}", folder.display()),
        );
        self.announce(
            Announcement::FolderNotOpened,
            &namplivi_core::folders::not_opened_text(folder),
            Priority::Ordinary,
        );
    }
}
