//! What a project file says of its chain before it is opened: its blocks in the order of the signal,
//! the files it plays, those that are not found, and when it was last changed.

use std::collections::HashSet;
use std::path::Path;

use crate::block_types::type_label;
use crate::chain::{Chain, Node, NodeKind, same_name};
use crate::log::LocalTime;
use crate::meter::told_apart;
use crate::project::search::missing_text;
use crate::project::{self, ProjectError, file_name};
use crate::state_package::assets;
use crate::text::{fill, t};

/// The chain of a project file that has not been opened.
#[derive(Clone, Debug, PartialEq)]
pub struct ChainInfo {
    pub path: String,
    pub chain: Chain,
    /// The files it plays that the project does not hold and that are not in their place: the path of
    /// each, once, and the names of the blocks that play it. Opening the chain may still find them in
    /// the user's folders.
    pub missing: Vec<(String, Vec<String>)>,
    /// The last change of the file, at this computer's time; `None` when the system gives none.
    pub modified: Option<LocalTime>,
}

impl ChainInfo {
    /// What the project at `path`, last changed at `modified`, says of its chain. The models and
    /// impulse responses it holds are not read: opening it may still refuse it for one of them.
    pub fn read(path: &Path, modified: Option<LocalTime>) -> Result<ChainInfo, ProjectError> {
        let (project, held) = project::describe(path)?;
        Ok(ChainInfo {
            path: path.display().to_string(),
            missing: missing(&project.chain, &held),
            chain: project.chain,
            modified,
        })
    }

    /// The details, one fact a line.
    pub fn details(&self) -> String {
        let blocks = if self.chain.is_empty() {
            t("Empty chain.")
        } else {
            fill(&t("Blocks: {0}"), &[&in_series(self.chain.roots())])
        };
        let nodes = self.chain.nodes();
        let models = nodes.iter().filter_map(|n| Some(&n.model.as_ref()?.path));
        let responses = nodes
            .iter()
            .filter_map(|n| Some(&n.impulse_response.as_ref()?.path));
        [
            Some(blocks),
            files(models).map(|names| fill(&t("Models: {0}"), &[&names])),
            files(responses).map(|names| fill(&t("Impulse responses: {0}"), &[&names])),
            (!self.missing.is_empty()).then(|| {
                missing_text(
                    self.missing
                        .iter()
                        .map(|(path, blocks)| (&**path, &**blocks)),
                )
            }),
            Some(fill(
                // TRANSLATORS: When a file was last changed: {0} is a date and a time, or "Unknown".
                &t("Modified: {0}"),
                &[&self.modified.map_or_else(|| t("Unknown"), moment)],
            )),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n")
    }
}

/// The files `chain` plays that are neither in `held`, by fingerprint, nor in their place. Only their
/// places are looked at: reading them all would make listing a folder of chains slow.
fn missing(chain: &Chain, held: &HashSet<String>) -> Vec<(String, Vec<String>)> {
    let mut blocks = chain.nodes();
    blocks.retain(|node| node.kind == NodeKind::Block);
    let mut missing: Vec<(String, Vec<String>)> = Vec::new();
    for &block in &blocks {
        for (path, sha256) in assets(block) {
            if held.contains(sha256) || Path::new(path).is_file() {
                continue;
            }
            let name = told_apart(block, &blocks, chain);
            match missing.iter_mut().find(|(known, _)| known == path) {
                Some((_, names)) => names.push(name),
                None => missing.push((path.to_string(), vec![name])),
            }
        }
    }
    missing
}

/// Names the files that `after` plays and `before` did not, and that are not in their place: an undo
/// may bring back one deleted since. `None` when there is none.
pub fn brought_back_missing(before: &Chain, after: &Chain) -> Option<String> {
    let played: HashSet<&str> = before
        .nodes()
        .into_iter()
        .flat_map(assets)
        .map(|(path, _)| path)
        .collect();
    let mut missing = missing(after, &HashSet::new());
    missing.retain(|(path, _)| !played.contains(path.as_str()));
    (!missing.is_empty())
        .then(|| missing_text(missing.iter().map(|(path, blocks)| (&**path, &**blocks))))
}

/// The names of the files at `paths`, each once, in their order; `None` without any.
fn files<'a>(paths: impl Iterator<Item = &'a String>) -> Option<String> {
    let mut names: Vec<&str> = Vec::new();
    for path in paths {
        let name = file_name(path);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    (!names.is_empty()).then(|| names.join(", "))
}

/// The blocks and sections of `nodes`, which play one after the other.
fn in_series(nodes: &[Node]) -> String {
    nodes.iter().map(described).collect::<Vec<_>>().join(", ")
}

/// A block by its name, and its type unless the name says it; a section by its name and its lanes.
fn described(node: &Node) -> String {
    let inside = match node.kind {
        NodeKind::Block => {
            let kind = type_label(node.processor);
            if same_name(&node.name, &kind) {
                return node.name.clone();
            }
            kind
        }
        NodeKind::Section | NodeKind::Lane => {
            crate::text::list(node.children.iter().map(|lane| {
                let blocks = if lane.children.is_empty() {
                    t("empty")
                } else {
                    in_series(&lane.children)
                };
                // TRANSLATORS: A lane of a parallel section: its name, then its blocks.
                fill(&t("{0}: {1}"), &[&lane.name, &blocks])
            }))
        }
    };
    // TRANSLATORS: {0} is the name of a block, {1} its type; or the name of a parallel section, and
    // its lanes.
    fill(&t("{0} ({1})"), &[&node.name, &inside])
}

/// A date and the time of day, in the interface's short format.
fn moment(at: LocalTime) -> String {
    let date = crate::text::short_date(
        &format!("{:04}", at.year),
        &format!("{:02}", at.month),
        &format!("{:02}", at.day),
    );
    format!("{date} {:02}:{:02}", at.hour, at.minute)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::Processor;
    use crate::impulse::ImpulseResponseAsset;
    use crate::model::{CatalogEntry, Facts, ModelAsset};
    use crate::project::Project;
    use crate::text::with_locale;

    fn amp(name: &str, model: &str) -> Node {
        let mut amp = Node::block(name);
        amp.model = Some(ModelAsset {
            path: model.into(),
            sha256: "ab".repeat(32),
            assumed_sample_rate: None,
            submodel: None,
        });
        amp
    }

    /// A boost, two amps in parallel, the second beside an empty lane, then a reverb.
    fn chain() -> Chain {
        let mut clean = amp("Clean", r"C:\models\Twin\clean.nam");
        clean.impulse_response = Some(ImpulseResponseAsset {
            path: "/sounds/cab 4x12.wav".into(),
            sha256: "cd".repeat(32),
            sample_rate: 48_000,
            channels: 1,
            frames: 4_800,
            cabinet: true,
        });
        let lead = amp("Lead", "/models/plexi.nam");
        let again = amp("Lead 2", "/models/plexi.nam");
        Chain::new(vec![
            Node::block_of(Processor::Gain, "boost"),
            Node::section(
                "Amps",
                vec![
                    Node::lane("Lane 1", vec![clean]),
                    Node::lane("Lane 2", vec![lead, again]),
                    Node::lane("Lane 3", vec![]),
                ],
            ),
            Node::block_of(Processor::Reverb, "Hall"),
        ])
        .expect("a chain")
    }

    fn info() -> ChainInfo {
        ChainInfo {
            path: "/chains/evening.namplivi".into(),
            chain: chain(),
            missing: Vec::new(),
            modified: Some(LocalTime {
                year: 2026,
                month: 3,
                day: 9,
                hour: 7,
                minute: 5,
                second: 40,
            }),
        }
    }

    #[test]
    fn the_details_give_the_blocks_in_order_the_files_and_the_last_change() {
        with_locale("en", || {
            assert_eq!(
                info().details(),
                format!(
                    "Blocks: boost, Amps (Lane 1: Clean (NAM); Lane 2: Lead (NAM), Lead 2 (NAM); \
                 Lane 3: empty), Hall (Reverb)\n\
                 Models: clean.nam, plexi.nam\n\
                 Impulse responses: cab 4x12.wav\n\
                 Modified: {} 07:05",
                    ["03", "09", "2026"].join("/")
                )
            );
            let empty = ChainInfo {
                chain: Chain::empty(),
                modified: None,
                ..info()
            };
            assert_eq!(empty.details(), "Empty chain.\nModified: Unknown");
        });
    }

    #[test]
    fn the_details_read_in_french() {
        with_locale("fr", || {
            assert_eq!(
                info().details(),
                format!(
                    "Blocs : boost, Amps (Lane 1 : Clean (NAM) ; Lane 2 : Lead (NAM), Lead 2 (NAM) ; \
                 Lane 3 : vide), Hall (Réverbération)\n\
                 Modèles : clean.nam, plexi.nam\n\
                 Réponses impulsionnelles : cab 4x12.wav\n\
                 Modifié : {} 07:05",
                    ["09", "03", "2026"].join("/")
                )
            );
        });
    }

    #[test]
    fn the_files_not_found_are_named_with_their_blocks_unless_the_project_holds_them() {
        with_locale("en", || {
            let folder =
                std::env::temp_dir().join(format!("namplivi-chain-missing-{}", std::process::id()));
            std::fs::create_dir_all(&folder).expect("a folder");
            let content = b"a model";
            let place = |name: &str| folder.join(name).display().to_string();
            std::fs::write(place("held.nam"), content).expect("a model");
            let mut held = amp("Rhythm", &place("held.nam"));
            held.model.as_mut().expect("its model").sha256 =
                crate::kept_files::fingerprint(content);
            let lead = [
                amp("Lead", &place("gone.nam")),
                amp("Lead", &place("gone.nam")),
            ];
            let [first, second] = lead.map(|block| Node::lane("Side", vec![block]));
            let mut second = second;
            second.name = "Other side".into();
            let chain = Chain::new(vec![held, Node::section("Amps", vec![first, second])])
                .expect("a chain");
            let path = folder.join("evening.namplivi");
            project::save(&path, &Project { chain }, &|_| None).expect("saved");
            // The project holds this one, wherever the original went.
            std::fs::remove_file(place("held.nam")).expect("the model removed");

            let details = ChainInfo::read(&path, None).expect("read").details();
            assert_eq!(
                details.lines().nth(2),
                Some(
                    "Models or impulse responses not found: gone.nam, in Lead, Side, Amps and \
                     Lead, Other side, Amps."
                ),
                "{details}"
            );
            let _ = std::fs::remove_dir_all(&folder);
        });
    }

    #[test]
    fn a_chain_is_found_by_its_file_its_folder_its_blocks_and_the_models_it_plays() {
        with_locale("en", || {
            let found = CatalogEntry {
                relative: ["Gigs", "evening.namplivi"].join(std::path::MAIN_SEPARATOR_STR),
                info: Ok(Facts::Chain(info())),
            };
            let damaged = CatalogEntry {
                relative: "broken.namplivi".into(),
                info: Err(ProjectError::Damaged("{".into()).text()),
            };
            for query in ["evening", "gigs/eve", "PLEXI", "cab 4x12", "hall reverb"] {
                assert!(found.matches(query), "{query}");
                assert!(!damaged.matches(query), "{query}");
            }
            assert!(damaged.matches("damaged"));
            assert_eq!(
                damaged.details(),
                "Unreadable file\nbroken.namplivi\nthis file is damaged or is not a Namplivi project."
            );
        });
    }

    #[test]
    fn a_chain_is_read_without_the_files_it_holds() {
        let folder =
            std::env::temp_dir().join(format!("namplivi-chain-details-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let path = folder.join("evening.namplivi");
        let model = folder.join("plexi.nam");
        let content = vec![b'x'; 100_000];
        std::fs::write(&model, &content).expect("a model");
        let mut lead = amp("Lead", &model.display().to_string());
        lead.model.as_mut().expect("its model").sha256 = crate::kept_files::fingerprint(&content);
        let chain = Chain::new(vec![lead]).expect("a chain");
        let project = Project {
            chain: chain.clone(),
        };
        project::save(&path, &project, &|_| None).expect("saved");
        // Cut in the middle of its model, the file still says what its chain is.
        let whole = std::fs::read(&path).expect("the file");
        std::fs::write(&path, &whole[..whole.len() - 50_000]).expect("the file cut");
        let read = ChainInfo::read(&path, None).expect("its document is whole");
        assert_eq!(read.chain, chain);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
