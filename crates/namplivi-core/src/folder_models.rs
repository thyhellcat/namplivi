//! The models in the folder of a NAM block's own, offered in its settings: going from one capture
//! to another of the same tone needs no browser.
//!
//! The list stands among the block's settings ([`shown`]) without being one of them: the block
//! holds a model, which a choice in the list replaces, and no value.

use std::path::{Path, PathBuf};

use crate::chain::{Node, NodeKind, Processor};
use crate::parameters::{self, Descriptor, MODEL_IN_FOLDER, OUTPUT_MODE};
use crate::paths::same_name;

/// The models of one folder, in the order of their names, and the one the block plays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderModels {
    files: Vec<PathBuf>,
    current: usize,
}

/// What the models of a folder are sorted by: the case says nothing.
fn order(path: &Path) -> String {
    name(path).to_lowercase()
}

fn name(path: &Path) -> String {
    let name = path.file_stem().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// The folder whose models `node` offers: that of the model of a NAM block.
pub fn folder_of(node: &Node) -> Option<&Path> {
    if node.kind != NodeKind::Block || node.processor != Processor::Nam {
        return None;
    }
    Path::new(&node.model.as_ref()?.path).parent()
}

/// The `.nam` files of `folder`, its subfolders aside; none when it cannot be read.
pub fn read(folder: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| !kind.is_dir()))
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("nam"))
        })
        .collect()
}

impl FolderModels {
    /// What `node` offers, `files` being what its folder was read to hold, in any order. Its own
    /// model is always there, its file gone or its folder not read yet. `None` for a node that
    /// plays no model of its own.
    pub fn of(node: &Node, files: &[PathBuf]) -> Option<FolderModels> {
        folder_of(node)?;
        let own = PathBuf::from(&node.model.as_ref()?.path);
        let same = |path: &PathBuf| {
            let names = path.file_name().zip(own.file_name());
            names.is_some_and(|(a, b)| same_name(a, b))
        };
        let mut files: Vec<PathBuf> = files.iter().filter(|f| !same(f)).cloned().collect();
        files.push(own.clone());
        files.sort_by_cached_key(|path| (order(path), path.clone()));
        let current = files.iter().position(|f| *f == own)?;
        Some(FolderModels { files, current })
    }

    /// The names the list shows, without their extension.
    pub fn names(&self) -> Vec<String> {
        self.files.iter().map(|path| name(path)).collect()
    }

    /// The place of the block's model.
    pub fn current(&self) -> usize {
        self.current
    }

    pub fn file(&self, index: usize) -> Option<&Path> {
        self.files.get(index).map(PathBuf::as_path)
    }

    pub fn last(&self) -> usize {
        self.files.len() - 1
    }
}

/// The settings `node` shows, in reading order: its own, and right before the output mode the list
/// of its folder's models when it has one.
pub fn shown(node: &Node, models: Option<&FolderModels>) -> Vec<&'static Descriptor> {
    let mut shown: Vec<&'static Descriptor> = parameters::for_node(node).iter().collect();
    if models.is_some()
        && let Some(at) = shown.iter().position(|d| d.id == OUTPUT_MODE)
    {
        shown.insert(at, &MODEL_IN_FOLDER);
    }
    shown
}

/// The setting `id` of `node`, the list of its folder's models among them.
pub fn find(node: &Node, id: &str) -> Option<&'static Descriptor> {
    let list = (id == MODEL_IN_FOLDER.id).then_some(&MODEL_IN_FOLDER);
    list.or_else(|| parameters::find(node, id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ModelAsset;

    fn amp(path: &Path) -> Node {
        Node {
            model: Some(ModelAsset {
                path: path.display().to_string(),
                sha256: "ab".repeat(32),
                assumed_sample_rate: None,
                submodel: None,
            }),
            ..Node::block("amp")
        }
    }

    #[test]
    fn a_nam_block_offers_the_models_of_its_folder_by_name_its_own_among_them() {
        let dir =
            std::env::temp_dir().join(format!("namplivi-folder-models-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("below")).unwrap();
        for file in ["Crunch.nam", "b.NAM", "a clean.nam", "notes.txt"] {
            std::fs::write(dir.join(file), "x").unwrap();
        }
        std::fs::write(dir.join("below").join("hidden.nam"), "x").unwrap();
        let node = amp(&dir.join("Crunch.nam"));
        let models = FolderModels::of(&node, &read(&dir)).unwrap();
        assert_eq!(models.names(), ["a clean", "b", "Crunch"]);
        assert_eq!(models.current(), 2);
        assert_eq!(models.file(0), Some(&*dir.join("a clean.nam")));
        // Its file gone, or the folder not read yet, the block's own model is still there.
        let gone = amp(&dir.join("B side.nam"));
        let models = FolderModels::of(&gone, &read(&dir)).unwrap();
        assert_eq!(models.names(), ["a clean", "b", "B side", "Crunch"]);
        assert_eq!(models.current(), 2);
        assert_eq!(
            FolderModels::of(&node, &[]).unwrap().names(),
            ["Crunch"],
            "alone"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_list_stands_right_before_the_output_mode_of_a_nam_block_that_has_a_model() {
        let ids = |node: &Node| -> Vec<&str> {
            let models = FolderModels::of(node, &[]);
            shown(node, models.as_ref()).iter().map(|d| d.id).collect()
        };
        let with = ids(&amp(Path::new("a.nam")));
        let at = with.iter().position(|id| *id == OUTPUT_MODE).unwrap();
        assert_eq!(with[at - 1], MODEL_IN_FOLDER.id);
        assert!(!ids(&Node::block("empty")).contains(&MODEL_IN_FOLDER.id));
        // A delay's loop model has its own command.
        let mut delay = Node::block_of(Processor::Delay, "echo");
        delay.model = amp(Path::new("a.nam")).model;
        assert!(!ids(&delay).contains(&MODEL_IN_FOLDER.id));
    }
}
