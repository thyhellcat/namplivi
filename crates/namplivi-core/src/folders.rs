//! The user's folders, in `Documents\Namplivi`: the chains', the models folder, the impulse
//! responses folder and the presets folder. A file dialog starts in the folder of the block's file
//! or of the open project, otherwise in the last folder a file of that type was chosen from,
//! otherwise in the user's folder for that type. The model browser has no folder of its own: it
//! starts in the last folder it read, otherwise in the models folder. The last folders are in the
//! settings. Those of versions up to 0.2.0 may also hold `models_folder`,
//! `impulse_responses_folder` and `presets_folder`, folders chosen elsewhere: they are not followed.

use std::path::{Path, PathBuf};

use crate::settings::Settings;

mod at_start;
pub use at_start::{AtStart, Moves, at_start};

/// The folder of Namplivi in the user's documents. Its subfolders' names are not translated: a
/// change of language would otherwise leave the files in the old one's folders.
const IN_DOCUMENTS: &str = "Namplivi";

/// The folder of Namplivi in `documents`, the user's documents: it holds the user's folders.
pub fn in_documents(documents: &Path) -> PathBuf {
    documents.join(IN_DOCUMENTS)
}

/// The kind of file a dialog chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Model,
    ImpulseResponse,
    Project,
    Preset,
}

impl Kind {
    /// The setting that remembers the last folder a file of this kind was chosen from; for a
    /// model, the last folder the browser read.
    fn last_setting(self) -> &'static str {
        match self {
            Kind::Model => "last_model_folder",
            Kind::ImpulseResponse => "last_impulse_response_folder",
            Kind::Project => "last_project_folder",
            Kind::Preset => "last_preset_folder",
        }
    }

    /// Its name in the log.
    pub fn log_name(self) -> &'static str {
        match self {
            Kind::Model => "model",
            Kind::ImpulseResponse => "impulse response",
            Kind::Project => "project",
            Kind::Preset => "preset",
        }
    }
}

/// The user's folder for each kind of file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserFolders {
    pub models: PathBuf,
    pub impulse_responses: PathBuf,
    pub chains: PathBuf,
    /// One subfolder per type of block (`presets::folder_of`).
    pub presets: PathBuf,
}

impl UserFolders {
    /// The folders `documents`, the user's documents, holds.
    pub fn in_documents(documents: &Path) -> UserFolders {
        let root = in_documents(documents);
        UserFolders {
            models: root.join("Models"),
            impulse_responses: root.join("Impulse responses"),
            chains: root.join("Chains"),
            presets: root.join("Presets"),
        }
    }

    pub fn of(&self, kind: Kind) -> &Path {
        match kind {
            Kind::Model => &self.models,
            Kind::ImpulseResponse => &self.impulse_responses,
            Kind::Project => &self.chains,
            Kind::Preset => &self.presets,
        }
    }
}

/// What the application says when the system did not open `folder` in its file manager.
pub fn not_opened_text(folder: &Path) -> String {
    crate::text::fill(
        &crate::text::t("The folder {0} did not open."),
        &[&folder.display().to_string()],
    )
}

/// Remembers `folder` as the last one a file of `kind` was chosen from.
pub fn remember(settings: &mut Settings, kind: Kind, folder: &Path) {
    settings.set_value(kind.last_setting(), &folder.display().to_string());
}

/// The folder a dialog choosing a file of `kind` starts in: `own`, the folder of the block's file
/// or of the open project; otherwise the last folder a file of that kind was chosen from;
/// otherwise the user's folder for that kind, made if it is missing. A folder that no longer
/// exists is passed over without a word.
pub fn start(
    settings: &Settings,
    folders: &UserFolders,
    kind: Kind,
    own: Option<&Path>,
) -> PathBuf {
    start_in(settings, kind, own, folders.of(kind))
}

/// As [`start`], in `usual` rather than the user's folder for that kind.
pub fn start_in(settings: &Settings, kind: Kind, own: Option<&Path>, usual: &Path) -> PathBuf {
    let last = settings
        .value(kind.last_setting())
        .filter(|v| !v.is_empty())
        .map(PathBuf::from);
    own.map(Path::to_path_buf)
        .into_iter()
        .chain(last)
        .find(|folder| folder.is_dir())
        .unwrap_or_else(|| {
            // A folder that cannot be made leaves the dialog where the system puts it.
            let _ = std::fs::create_dir_all(usual);
            usual.to_path_buf()
        })
}

#[cfg(test)]
mod tests;
