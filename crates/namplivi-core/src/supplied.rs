//! The amplifier models and the chains Namplivi comes with, held in the executable and put among the
//! user's at each start (`examples`). The licence of the models' authors lets anyone pass them on;
//! its text is in the third-party licences (`about`).

use std::path::{Path, PathBuf};

use crate::examples::{self, Example};
use crate::kept_files::KeptFiles;
use crate::model::Consents;
use crate::project::{self, Opened, Project};

/// A model whose file is named after its amplifier alone, the same in every language: the name a
/// model declares in its file can be another's.
macro_rules! model {
    ($name:literal, $file:literal) => {
        Example {
            name: concat!($name, ".nam"),
            content: include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../fixtures/amps/",
                $file
            )),
        }
    };
}

pub static MODELS: [Example; 7] = [
    model!("RiffSmith Clean", "riffsmith-clean.nam"),
    model!("RiffSmith Distorted", "riffsmith-distorted.nam"),
    model!("RiffSmith Bass Clean", "riffsmith-bass-clean.nam"),
    model!("RiffSmith Bass Distorted", "riffsmith-bass-distorted.nam"),
    model!("Marshall JCM800 Clean", "jcm800-clean.nam"),
    model!("Peavey 5150", "peavey-5150.nam"),
    model!("Fender Deluxe Reverb", "fender-deluxe-reverb.nam"),
];

/// A chain made to start from. Its file names its models from the examples' folder of the chains, as
/// `../../Models/examples/<name>.nam`, so that their blocks' lists offer the other examples.
macro_rules! chain {
    ($name:literal) => {
        Example {
            name: concat!($name, ".namplivi"),
            content: include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../fixtures/chains/",
                $name,
                ".namplivi"
            )),
        }
    };
}

const QUEEN_OF_CLEAN: Example = chain!("Queen of Clean");

/// The name of the chain [`starting_chain`] opens, as the window's title says it.
pub fn starting_chain_name() -> &'static str {
    let file = QUEEN_OF_CLEAN.name;
    file.strip_suffix(".namplivi").unwrap_or(file)
}

pub static CHAINS: [Example; 6] = [
    chain!("Classic Riffs In Stereo"),
    chain!("Contemplative 5150 lead"),
    chain!("Hold down the bass end"),
    QUEEN_OF_CLEAN,
    chain!("The 80s called"),
    chain!("Vintage Nashville Broadway"),
];

/// The example chain among the user's chains, `chains`, that a start with none to reopen opens, and
/// where it is, so that a guitar is heard right away. `Err`, the reason for the log, when it cannot
/// play as it is made without asking the user anything.
pub fn starting_chain(
    chains: &Path,
    kept: &KeptFiles,
    consents: &Consents,
) -> Result<(PathBuf, Project), String> {
    let path = examples::folder_in(chains).join(QUEEN_OF_CLEAN.name);
    let refused = |reason: String| format!("{}: {reason}", path.display());
    let Opened { project, missing } =
        project::open(&path, kept).map_err(|error| refused(format!("{error:?}")))?;
    if !missing.is_empty() {
        return Err(refused(format!("files not found: {missing:?}")));
    }
    let unknown = project.rates_to_agree(consents);
    if !unknown.is_empty() {
        return Err(refused(format!("models of unknown rate: {unknown:?}")));
    }
    Ok((path, project))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::Node;
    use crate::folder_models::{self, FolderModels};
    use crate::folders::UserFolders;

    /// Whatever it holds.
    #[test]
    fn the_starting_chain_is_the_example_opened_from_its_file_and_nothing_to_protect() {
        use crate::project::Document;
        let documents =
            std::env::temp_dir().join(format!("namplivi-starting-chain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&documents);
        let folders = UserFolders::in_documents(&documents);
        let kept = KeptFiles::new(documents.join("kept"));
        let start = || starting_chain(&folders.chains, &kept, &Consents::default());
        assert!(start().is_err(), "no example yet");

        examples::at_start(&documents);
        let (path, project) = start().unwrap();
        let file = folders.chains.join("examples/Queen of Clean.namplivi");
        assert_eq!(path, file);
        assert!(!project.chain.is_empty());
        let document = Document::opened(path, project.clone());
        assert!(!document.is_modified(&project));
        assert!(!document.has_changes_to_protect(&project));

        std::fs::remove_dir_all(&folders.models).unwrap();
        let missing = start().unwrap_err();
        assert!(missing.contains("files not found"), "{missing}");
        std::fs::write(&file, "damaged").unwrap();
        assert!(start().unwrap_err().contains("Damaged"));
        std::fs::remove_dir_all(&documents).unwrap();
    }

    /// Whatever they hold: each is read, plays only the examples of the models' folder, and copies
    /// none elsewhere.
    #[test]
    fn each_example_chain_opens_whole_on_the_example_models_and_its_list_offers_the_seven() {
        use crate::chain::NodeKind;
        let documents =
            std::env::temp_dir().join(format!("namplivi-example-chains-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&documents);
        examples::at_start(&documents);
        let folders = UserFolders::in_documents(&documents);
        let kept = documents.join("kept");
        for example in &CHAINS {
            let path = examples::folder_in(&folders.chains).join(example.name);
            let opened = project::open(&path, &KeptFiles::new(kept.clone()))
                .unwrap_or_else(|error| panic!("{}: {error:?}", example.name));
            assert_eq!(opened.missing, [], "{}", example.name);
            let nodes = opened.project.chain.nodes();
            let amplifiers: Vec<&Node> = nodes
                .into_iter()
                .filter(|node| node.kind == NodeKind::Block && node.model.is_some())
                .collect();
            assert!(!amplifiers.is_empty(), "{}", example.name);
            for amplifier in amplifiers {
                let folder = folder_models::folder_of(amplifier).unwrap();
                assert_eq!(folder, examples::folder_in(&folders.models));
                let list = folder_models::read(folder);
                let names = FolderModels::of(amplifier, &list).unwrap().names();
                assert_eq!(names.len(), MODELS.len(), "{}: {names:?}", example.name);
            }
        }
        assert!(!kept.exists(), "no copy of a model");
        std::fs::remove_dir_all(&documents).unwrap();
    }
}
