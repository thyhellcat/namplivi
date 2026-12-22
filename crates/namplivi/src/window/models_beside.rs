//! The models in the folder of the selected NAM block's own (`namplivi_core::folder_models`), listed
//! among its settings: the folder read off the UI thread, and a choice in the list loaded.

use std::path::{Path, PathBuf};

use namplivi_core::chain::{Node, NodeId};
use namplivi_core::folder_models::{self, FolderModels};

use super::*;

/// The folder read for the selection.
#[derive(Default)]
pub(super) struct Beside {
    /// The block it was read for, and that block's folder.
    read: Option<(NodeId, PathBuf)>,
    /// What the folder held; nothing until the first reading of it ends.
    files: Vec<PathBuf>,
}

impl MainWindow {
    /// What `node` offers, as far as its folder is read; `None` for a node that plays no model of
    /// its own.
    pub(super) fn models_beside(&self, node: &Node) -> Option<FolderModels> {
        let beside = self.models_beside.borrow();
        let folder = folder_models::folder_of(node)?;
        let files = match &beside.read {
            Some((_, read)) if read == folder => &beside.files[..],
            _ => &[],
        };
        FolderModels::of(node, files)
    }

    /// Reads the folder of the selected block's model, off the UI thread, once for each time the
    /// block is selected: another program, or a download, may add to it. What was read of the same
    /// folder stays shown meanwhile.
    pub(super) fn read_models_beside(&self) {
        let wanted = self.session.borrow().selected().and_then(|node| {
            let folder = folder_models::folder_of(node)?;
            Some((node.id, folder.to_path_buf()))
        });
        let folder = {
            let mut beside = self.models_beside.borrow_mut();
            if beside.read == wanted {
                return;
            }
            let before = std::mem::replace(&mut beside.read, wanted);
            let now = beside.read.as_ref().map(|(_, folder)| folder.clone());
            if before.map(|(_, folder)| folder) != now {
                beside.files.clear();
            }
            now
        };
        let Some(folder) = folder else {
            return;
        };
        std::thread::spawn(move || {
            let files = folder_models::read(&folder);
            call_after(Box::new(move || {
                crate::with_window(|w| w.take_models_beside(&folder, files));
            }));
            wake_up_idle();
        });
    }

    fn take_models_beside(&self, folder: &Path, files: Vec<PathBuf>) {
        {
            let mut beside = self.models_beside.borrow_mut();
            let awaited = beside.read.as_ref().is_some_and(|(_, read)| read == folder);
            if !awaited || beside.files == files {
                return;
            }
            beside.files = files;
        }
        self.sync_pane();
    }

    /// `value` chosen in the setting at `address`, when that setting is the list of the models beside
    /// the block's; `false` for any other.
    pub(super) fn chosen_beside(&self, address: ParameterAddress, value: f64) -> bool {
        let is_the_list = address.id == parameters::MODEL_IN_FOLDER.id;
        if is_the_list {
            self.choose_model_beside(address, value);
        }
        is_the_list
    }

    /// The model at the place `value` of the list, for the block of `address`: through the
    /// sample-rate rule, then set on it, as one undo step. Nothing is said but a refusal, after
    /// which the list is back on the block's model, with the focus.
    fn choose_model_beside(&self, address: ParameterAddress, value: f64) {
        let file = {
            let session = self.session.borrow();
            let models = session
                .chain()
                .node(address.node)
                .and_then(|node| self.models_beside(node));
            let index = value as usize;
            models
                .filter(|models| models.current() != index)
                .and_then(|models| models.file(index).map(Path::to_path_buf))
        };
        let Some(file) = file else {
            return;
        };
        self.session.borrow_mut().end_gesture(true);
        let set = match crate::nam_file::inspect(&file) {
            Ok(info) => self.admit_model(address.node, info, Said::Nothing),
            Err(error) => {
                app_log::write(
                    LogKind::Error,
                    &format!("model not read: {}: {error}", file.display()),
                );
                self.warn(&format!(
                    "{}\n{}\n{}",
                    t("Unreadable file"),
                    file.display(),
                    error.text()
                ));
                false
            }
        };
        if !set {
            self.sync_pane();
            self.page().settings().focus_setting(address);
        }
    }
}
