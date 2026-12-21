//! The example files Namplivi comes with, held in the executable: no installer, bundle or archive
//! has them to carry. Each start puts them in an `examples` folder of the user's folder for their
//! kind, writes the missing ones again and gives back its content to one that changed. No other
//! file is touched. Namplivi saves no chain among the example chains: a changed one is saved as a
//! chain of the user's, elsewhere.

use std::io;
use std::path::{Path, PathBuf};

use crate::chain::NodeId;
use crate::folders::{self, Kind, UserFolders};
use crate::paths::below;
use crate::project::{holds, write_through};
use crate::settings::Settings;
use crate::supplied;
use crate::text::t;

/// The folder of the examples, in the user's folder for their kind. Its name is not translated: a
/// change of language would otherwise leave them in the old one's folder.
const FOLDER: &str = "examples";

/// A file Namplivi comes with.
pub struct Example {
    /// Its name in the examples' folder, extension included.
    pub name: &'static str,
    pub content: &'static [u8],
}

/// The examples' folder in `users`, the user's folder for their kind.
pub fn folder_in(users: &Path) -> PathBuf {
    users.join(FOLDER)
}

/// Whether `path` is in the examples' folder of `users` or below it, whatever way it is written,
/// links included.
pub fn is_among(users: &Path, path: &Path) -> bool {
    let folder = folder_in(users);
    if below(path, &folder).is_some() {
        return true;
    }
    // A file not written yet is where its folder is.
    let real = path
        .canonicalize()
        .or_else(|_| path.parent().unwrap_or(Path::new("")).canonicalize());
    matches!((real, folder.canonicalize()), (Ok(real), Ok(folder)) if real.starts_with(&folder))
}

/// The folder a dialog saving a chain starts in: as [`folders::start`], but the user's folder for
/// chains rather than the examples' folder.
pub fn folder_to_save_in(
    settings: &Settings,
    folders: &UserFolders,
    own: Option<&Path>,
) -> PathBuf {
    let folder = folders::start(settings, folders, Kind::Project, own);
    if is_among(&folders.chains, &folder) {
        folders.chains.clone()
    } else {
        folder
    }
}

/// What the application says when the user chose to save a chain in the examples' folder.
pub fn not_among_text() -> String {
    t(
        // TRANSLATORS: "examples" is the name of the folder on the disk: it stays as it is.
        "Chain not saved: the examples folder is reserved for the example chains that come with Namplivi. Choose another folder.",
    )
}

/// Puts every example in the user's folders of `documents`. What the diagnostic log says of it, one
/// line each: nothing when they are all there already.
pub fn at_start(documents: &Path) -> Vec<String> {
    let folders = UserFolders::in_documents(documents);
    let mut log = restore(&folders.models, &supplied::MODELS);
    log.extend(restore(&folders.chains, &supplied::CHAINS));
    log
}

/// Puts `examples` in the examples' folder of `users`. One that fails does not keep the others from
/// being written.
fn restore(users: &Path, examples: &[Example]) -> Vec<String> {
    let folder = folder_in(users);
    let mut log = Vec::new();
    for example in examples {
        let path = folder.join(example.name);
        if holds(&path, example.content) {
            continue;
        }
        log.push(match write(&folder, &path, example.content) {
            Ok(()) => format!("examples: {} written", path.display()),
            Err(error) => format!("examples: {} not written: {error}", path.display()),
        });
    }
    log
}

fn write(folder: &Path, path: &Path, content: &[u8]) -> io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let temporary = folder.join(format!(".{}.tmp", NodeId::new()));
    write_through(&temporary, content, |temporary| {
        std::fs::rename(temporary, path)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::fs;

    /// A documents folder of its own for the test `name`, empty at first.
    fn documents(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("namplivi-examples-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// What `log` says of the files of `extension`.
    fn of_kind(log: Vec<String>, extension: &str) -> Vec<String> {
        let mut log = log;
        log.retain(|line| line.contains(extension));
        log
    }

    /// The files of `folder`, each name with its content.
    fn files(folder: &Path) -> BTreeMap<String, Vec<u8>> {
        fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap())
            .map(|entry| {
                let name = entry.file_name().into_string().unwrap();
                (name, fs::read(entry.path()).unwrap())
            })
            .collect()
    }

    #[test]
    fn the_seven_models_are_put_at_a_start_and_put_back_when_gone_or_changed_and_no_other_file_is()
    {
        let documents = documents("models");
        let models = documents.join("Namplivi/Models");
        let folder = models.join("examples");
        assert_eq!(of_kind(at_start(&documents), ".nam ").len(), 7);
        let first = files(&folder);
        assert_eq!(
            first.keys().map(String::as_str).collect::<Vec<_>>(),
            [
                "Fender Deluxe Reverb.nam",
                "Marshall JCM800 Clean.nam",
                "Peavey 5150.nam",
                "RiffSmith Bass Clean.nam",
                "RiffSmith Bass Distorted.nam",
                "RiffSmith Clean.nam",
                "RiffSmith Distorted.nam",
            ]
        );
        for (name, content) in &first {
            serde_json::from_slice::<serde_json::Value>(content)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
        }

        fs::remove_file(folder.join("Peavey 5150.nam")).unwrap();
        fs::write(folder.join("RiffSmith Clean.nam"), "changed").unwrap();
        fs::write(folder.join("mine.nam"), "mine").unwrap();
        fs::write(models.join("RiffSmith Clean.nam"), "mine too").unwrap();
        assert_eq!(at_start(&documents).len(), 2);
        let mut expected = first;
        expected.insert("mine.nam".into(), b"mine".to_vec());
        assert_eq!(files(&folder), expected);
        assert_eq!(
            fs::read(models.join("RiffSmith Clean.nam")).unwrap(),
            b"mine too"
        );

        assert_eq!(at_start(&documents), [] as [String; 0], "all there");
        fs::remove_dir_all(&documents).unwrap();
    }

    #[test]
    fn examples_that_cannot_be_written_are_logged_and_the_user_file_in_the_way_stays() {
        let documents = documents("refused");
        let models = documents.join("Namplivi/Models");
        fs::create_dir_all(&models).unwrap();
        let in_the_way = models.join("examples");
        fs::write(&in_the_way, "a file in the folder's place").unwrap();
        let log = of_kind(at_start(&documents), ".nam ");
        assert_eq!(log.len(), 7);
        for line in &log {
            assert!(line.contains(".nam not written: "), "{line}");
        }
        assert_eq!(
            fs::read(&in_the_way).unwrap(),
            b"a file in the folder's place"
        );
        fs::remove_dir_all(&documents).unwrap();
    }

    #[test]
    fn the_example_chains_are_put_at_a_start_and_put_back_when_gone_or_changed_and_no_other_file_is()
     {
        let documents = documents("chains");
        let chains = documents.join("Namplivi/Chains");
        let folder = chains.join("examples");
        assert_eq!(of_kind(at_start(&documents), ".namplivi ").len(), 6);
        let first = files(&folder);
        assert_eq!(
            first.keys().map(String::as_str).collect::<Vec<_>>(),
            [
                "Classic Riffs In Stereo.namplivi",
                "Contemplative 5150 lead.namplivi",
                "Hold down the bass end.namplivi",
                "Queen of Clean.namplivi",
                "The 80s called.namplivi",
                "Vintage Nashville Broadway.namplivi",
            ]
        );

        fs::remove_file(folder.join("Queen of Clean.namplivi")).unwrap();
        fs::write(folder.join("The 80s called.namplivi"), "changed").unwrap();
        fs::write(folder.join("mine.namplivi"), "mine").unwrap();
        fs::write(chains.join("Queen of Clean.namplivi"), "mine too").unwrap();
        assert_eq!(at_start(&documents).len(), 2);
        let mut expected = first;
        expected.insert("mine.namplivi".into(), b"mine".to_vec());
        assert_eq!(files(&folder), expected);
        assert_eq!(
            fs::read(chains.join("Queen of Clean.namplivi")).unwrap(),
            b"mine too"
        );
        assert_eq!(at_start(&documents), [] as [String; 0], "all there");
        fs::remove_dir_all(&documents).unwrap();
    }

    #[test]
    fn a_save_never_writes_an_example_and_starts_among_the_users_chains() {
        use crate::project::{Document, load};
        let documents = documents("saves");
        at_start(&documents);
        let folders = UserFolders::in_documents(&documents);
        let folder = folder_in(&folders.chains);
        let example = folder.join("Queen of Clean.namplivi");
        let project = load(&example).unwrap();

        let opened = Document::opened(example.clone(), project.clone());
        assert_eq!(opened.to_rewrite(&project, &folders.chains), None);
        let given_back = Document::restored(Some(example.clone()));
        assert_eq!(given_back.to_rewrite(&project, &folders.chains), None);
        let mine = folders.chains.join("Queen of Clean.namplivi");
        let mut saved = opened;
        saved.saved(mine.clone(), project.clone());
        assert_eq!(
            saved.to_rewrite(&project, &folders.chains),
            Some(mine.as_path())
        );

        for among in [
            example,
            folder.join("new.namplivi"),
            folder.join("below/new.namplivi"),
            folders.chains.join("../Chains/examples/new.namplivi"),
            folders.chains.join("EXAMPLES/new.namplivi"),
        ] {
            assert!(is_among(&folders.chains, &among), "{}", among.display());
        }
        for elsewhere in [
            mine,
            folders.chains.join("examples.namplivi"),
            folders.chains.join("examples 2/new.namplivi"),
            folders.models.join("examples/new.namplivi"),
        ] {
            assert!(
                !is_among(&folders.chains, &elsewhere),
                "{}",
                elsewhere.display()
            );
        }

        let mut settings = Settings::default();
        let start =
            |settings: &Settings, own: Option<&Path>| folder_to_save_in(settings, &folders, own);
        assert_eq!(start(&settings, Some(&folder)), folders.chains);
        folders::remember(&mut settings, Kind::Project, &folder);
        assert_eq!(start(&settings, None), folders.chains, "the last folder");
        assert_eq!(start(&settings, Some(&documents)), documents);
        fs::remove_dir_all(&documents).unwrap();
    }
}
