//! Deleting a download: which blocks of the chains open still play a file of the tone folder, what is
//! asked before it goes, and what is said of it.

use std::collections::HashSet;
use std::path::Path;

use crate::chain::{Chain, Node, Processor};
use crate::meter::told_apart;
use crate::paths::below;
use crate::text::{fill, t};

/// The files of `folder` that a block of `chains` plays, as the chains write them. Read while the folder
/// is still there: one reached through a link is no longer known once it is gone.
pub fn files_played<'a>(
    folder: &Path,
    chains: impl IntoIterator<Item = &'a Chain>,
) -> HashSet<String> {
    chains
        .into_iter()
        .flat_map(Chain::nodes)
        .flat_map(|node| {
            let model = node.model.as_ref().map(|m| &m.path);
            let response = node.impulse_response.as_ref().map(|r| &r.path);
            model.into_iter().chain(response)
        })
        .filter(|file| is_under(folder, Path::new(file)))
        .cloned()
        .collect()
}

/// Whether `file` is under `folder`, each as the system or a project wrote it: one of the two may go
/// through a link.
fn is_under(folder: &Path, file: &Path) -> bool {
    below(file, folder).is_some()
        || match (folder.canonicalize(), file.canonicalize()) {
            (Ok(folder), Ok(file)) => below(&file, &folder).is_some(),
            _ => false,
        }
}

/// What becomes of a block whose files go.
#[derive(Debug, PartialEq)]
pub enum Without {
    /// The same block without them.
    Emptied(Box<Node>),
    /// A convolution block goes with its response: none exists without one.
    Deleted,
}

/// What becomes of `block` once the files `gone` says are: nothing when it plays none of them.
pub fn without(block: &Node, gone: impl Fn(&str) -> bool) -> Option<Without> {
    let mut left = block.clone();
    left.model = left.model.filter(|m| !gone(&m.path));
    left.impulse_response = left.impulse_response.filter(|r| !gone(&r.path));
    if block.impulse_response != left.impulse_response && block.processor == Processor::Convolution
    {
        return Some(Without::Deleted);
    }
    (left != *block).then(|| Without::Emptied(Box::new(left)))
}

/// The blocks that play a file of a tone folder, by their names in the order of the chain, two of one
/// name told apart by their lane's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Players {
    /// Those that stay, without the file.
    pub emptied: Vec<String>,
    /// The convolution blocks, which go: none exists without an impulse response.
    pub deleted: Vec<String>,
}

impl Players {
    /// Those of `chain`, for the files `taken` says.
    pub fn of(chain: &Chain, taken: impl Fn(&str) -> bool) -> Players {
        let nodes = chain.nodes();
        let playing: Vec<(&Node, Without)> = nodes
            .iter()
            .filter_map(|&node| Some((node, without(node, &taken)?)))
            .collect();
        let among: Vec<&Node> = playing.iter().map(|(node, _)| *node).collect();
        let mut players = Players::default();
        for (node, left) in &playing {
            let name = told_apart(node, &among, chain);
            match left {
                Without::Emptied(_) => players.emptied.push(name),
                Without::Deleted => players.deleted.push(name),
            }
        }
        players
    }

    pub fn is_empty(&self) -> bool {
        self.emptied.is_empty() && self.deleted.is_empty()
    }

    /// Adds `others`, the blocks of the tab `tab`, which each name then says.
    pub fn add_from(&mut self, others: Players, tab: &str) {
        let named = |name: String| format!("{name} ({tab})");
        self.emptied.extend(others.emptied.into_iter().map(named));
        self.deleted.extend(others.deleted.into_iter().map(named));
    }

    /// What is asked before the download goes; nothing when no block plays it.
    pub fn question(&self) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        let emptied = (!self.emptied.is_empty()).then(|| {
            let names = self.emptied.join(", ");
            match self.emptied.len() {
                // TRANSLATORS: {0} is the name of a block.
                1 => fill(
                    &t("This block will lose its file and keep its settings: {0}."),
                    &[&names],
                ),
                // TRANSLATORS: {0} is the names of blocks, separated by commas.
                _ => fill(
                    &t("These blocks will lose their files and keep their settings: {0}."),
                    &[&names],
                ),
            }
        });
        let deleted = (!self.deleted.is_empty()).then(|| {
            let names = self.deleted.join(", ");
            match self.deleted.len() {
                // TRANSLATORS: {0} is the name of a block.
                1 => fill(
                    &t(
                        "This convolution block, which cannot do without its impulse response, will be deleted: {0}.",
                    ),
                    &[&names],
                ),
                // TRANSLATORS: {0} is the names of blocks, separated by commas.
                _ => fill(
                    &t(
                        "These convolution blocks, which cannot do without their impulse responses, will be deleted: {0}.",
                    ),
                    &[&names],
                ),
            }
        });
        let sentences: Vec<String> = [
            Some(t("This download is still in the chain.")),
            emptied,
            deleted,
            Some(t("Delete the download?")),
        ]
        .into_iter()
        .flatten()
        .collect();
        Some(sentences.join("\n"))
    }
}

/// What is said once the download is in the system's bin.
pub fn deleted_text() -> String {
    t("Download deleted.")
}

/// What is said when it could not go there, for `reason`, the system's own words.
pub fn not_deleted_text(reason: &str) -> String {
    fill(&t("The download was not deleted: {0}"), &[reason])
}

/// What is said of a tone that has no file here, when its deletion is asked for.
pub fn nothing_to_delete_text() -> String {
    t("This tone is not on this computer.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::impulse::ImpulseResponseAsset;
    use crate::model::ModelAsset;
    use crate::text::with_locale;

    fn playing(processor: Processor, name: &str, model: Option<&str>, ir: Option<&str>) -> Node {
        let mut node = Node::block_of(processor, name);
        node.model = model.map(|path| ModelAsset {
            path: path.into(),
            sha256: String::new(),
            assumed_sample_rate: None,
            submodel: None,
        });
        node.impulse_response = ir.map(|path| ImpulseResponseAsset {
            path: path.into(),
            sha256: String::new(),
            sample_rate: 48_000,
            channels: 1,
            frames: 1,
            cabinet: true,
        });
        node
    }

    #[test]
    fn a_file_is_under_its_folder_whatever_the_case_and_not_under_one_of_a_longer_name() {
        let folder = Path::new("/Models/Amp Lab - JCM800");
        assert!(is_under(
            folder,
            Path::new("/models/amp lab - jcm800/Gain 3.nam")
        ));
        assert!(!is_under(
            folder,
            Path::new("/Models/Amp Lab - JCM800 (2)/Gain 3.nam")
        ));
        assert!(!is_under(folder, Path::new("/Models/Gain 3.nam")));
    }

    #[test]
    fn the_question_tells_two_blocks_of_one_name_apart_by_their_lanes() {
        let lane = |name: &str, model: &str| {
            let amp = playing(Processor::Nam, "amp", Some(model), None);
            Node::lane(name, vec![amp])
        };
        let section = |lanes| Chain::new(vec![Node::section("split", lanes)]).unwrap();
        let taken = |path: &str| path.starts_with("tone/");
        let both = section(vec![
            lane("left", "tone/a.nam"),
            lane("right", "tone/b.nam"),
        ]);
        let names = ["amp, left, split", "amp, right, split"];
        with_locale("en", || {
            assert_eq!(Players::of(&both, taken).emptied, names);
        });
        let one = section(vec![
            lane("left", "tone/a.nam"),
            lane("right", "other/b.nam"),
        ]);
        assert_eq!(Players::of(&one, taken).emptied, ["amp"]);
    }

    #[test]
    fn the_question_names_the_blocks_that_stay_and_the_convolutions_that_go() {
        let chain = Chain::new(vec![
            playing(
                Processor::Nam,
                "amp",
                Some("tone/a.nam"),
                Some("other/b.wav"),
            ),
            playing(Processor::Delay, "echo", Some("tone/a.nam"), None),
            playing(Processor::Nam, "clean", Some("other/a.nam"), None),
            playing(Processor::Convolution, "cab", None, Some("tone/b.wav")),
        ])
        .unwrap();
        let taken = |path: &str| path.starts_with("tone/");
        let mut players = Players::of(&chain, taken);
        assert_eq!(players.emptied, ["amp", "echo"]);
        assert_eq!(players.deleted, ["cab"]);
        assert_eq!(Players::of(&chain, |_| false).question(), None);
        with_locale("en", || {
            assert_eq!(
                players.question().unwrap(),
                "This download is still in the chain.\n\
                 These blocks will lose their files and keep their settings: amp, echo.\n\
                 This convolution block, which cannot do without its impulse response, will be deleted: cab.\n\
                 Delete the download?"
            );
        });
        let other = Players {
            emptied: vec!["lead".into()],
            deleted: Vec::new(),
        };
        players.add_from(other, "Guitar (REAPER)");
        assert_eq!(players.emptied, ["amp", "echo", "lead (Guitar (REAPER))"]);
    }
}
