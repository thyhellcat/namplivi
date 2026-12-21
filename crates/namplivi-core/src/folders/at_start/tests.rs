use super::super::{Kind, remember, start};
use super::*;
use crate::chain::{Chain, Node};
use crate::project::{self, Project};

/// The user's documents, of one test, holding `files`: paths in `Namplivi`, with their content.
fn documents(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("namplivi-start-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("Namplivi")).unwrap();
    for (path, content) in files {
        let file = dir.join("Namplivi").join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
    }
    dir
}

/// The files under `Namplivi`, with their content, in order.
fn files(documents: &Path) -> Vec<(String, String)> {
    fn walk(root: &Path, folder: &Path, files: &mut Vec<(String, String)>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                let parts = path.strip_prefix(root).unwrap().iter();
                let name: Vec<_> = parts.map(|part| part.to_string_lossy()).collect();
                files.push((name.join("/"), fs::read_to_string(&path).unwrap()));
            }
        }
    }
    let mut files = Vec::new();
    let root = documents.join("Namplivi");
    walk(&root, &root, &mut files);
    files.sort();
    files
}

fn expected(files: &[(&str, &str)]) -> Vec<(String, String)> {
    files
        .iter()
        .map(|(name, content)| (name.to_string(), content.to_string()))
        .collect()
}

#[test]
fn the_former_folder_alone_is_renamed_with_all_it_holds() {
    let docs = documents(
        "alone",
        &[
            ("Projects/a.namplivi", "a"),
            ("Projects/live/b.namplivi", "b"),
        ],
    );
    let mut settings = Settings::default();
    let last = docs.join("Namplivi/Projects/live");
    remember(&mut settings, Kind::Project, &last);
    remember(&mut settings, Kind::Model, &docs.join("elsewhere"));
    let done = at_start(&mut settings, &docs);
    assert_eq!(
        files(&docs),
        expected(&[("Chains/a.namplivi", "a"), ("Chains/live/b.namplivi", "b")])
    );
    assert!(!docs.join("Namplivi/Projects").exists());
    assert!(done.settings_changed);
    let folder_of = |settings: &Settings, key| PathBuf::from(settings.value(key).unwrap());
    assert_eq!(
        folder_of(&settings, "last_project_folder"),
        docs.join("Namplivi/Chains/live")
    );
    assert_eq!(
        folder_of(&settings, "last_model_folder"),
        docs.join("elsewhere")
    );
    // The next start finds nothing to do.
    let again = at_start(&mut settings, &docs);
    assert!(!again.settings_changed);
    assert_eq!(again.log, Vec::<String>::new());
    let _ = fs::remove_dir_all(&docs);
}

#[test]
fn both_folders_are_merged_and_nothing_is_written_over() {
    let docs = documents(
        "both",
        &[
            ("Chains/different.namplivi", "new"),
            ("Chains/live/common.namplivi", "new"),
            ("Chains/live/kept.namplivi", "kept"),
            ("Chains/same.namplivi", "same"),
            ("Chains/taken.namplivi", "new"),
            ("Chains/taken (2).namplivi", "second"),
            ("Projects/different.namplivi", "old"),
            ("Projects/different.namplivi.bak", "older"),
            ("Projects/live/common.namplivi", "old"),
            ("Projects/live/other.namplivi", "other"),
            ("Projects/same.namplivi", "same"),
            ("Projects/studio/alone.namplivi", "alone"),
            ("Projects/taken.namplivi", "old"),
        ],
    );
    let done = at_start(&mut Settings::default(), &docs);
    assert_eq!(
        files(&docs),
        expected(&[
            ("Chains/different (2).namplivi", "old"),
            ("Chains/different (2).namplivi.bak", "older"),
            ("Chains/different.namplivi", "new"),
            ("Chains/live/common (2).namplivi", "old"),
            ("Chains/live/common.namplivi", "new"),
            ("Chains/live/kept.namplivi", "kept"),
            ("Chains/live/other.namplivi", "other"),
            ("Chains/same.namplivi", "same"),
            ("Chains/studio/alone.namplivi", "alone"),
            ("Chains/taken (2).namplivi", "second"),
            ("Chains/taken (3).namplivi", "old"),
            ("Chains/taken.namplivi", "new"),
        ])
    );
    assert!(!docs.join("Namplivi/Projects").exists());
    // Each file is followed to where it went, under its new name if it has one.
    let former = docs.join("Namplivi/Projects");
    let chains = docs.join("Namplivi/Chains");
    for (from, to) in [
        ("different.namplivi", "different (2).namplivi"),
        ("live/common.namplivi", "live/common (2).namplivi"),
        ("same.namplivi", "same.namplivi"),
        ("studio/alone.namplivi", "studio/alone.namplivi"),
    ] {
        assert_eq!(done.moves.follow(&former.join(from)), chains.join(to));
    }
    let elsewhere = docs.join("Namplivi/Models/a.nam");
    assert_eq!(done.moves.follow(&elsewhere), elsewhere);
    let _ = fs::remove_dir_all(&docs);
}

/// A file another program holds open cannot be moved out of its folder.
#[cfg(windows)]
#[test]
fn a_file_that_cannot_be_moved_stays_and_the_next_start_moves_it() {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 1;
    let docs = documents(
        "held",
        &[
            ("Projects/free.namplivi", "free"),
            ("Projects/held.namplivi", "held"),
        ],
    );
    let held = docs.join("Namplivi/Projects/held.namplivi");
    let holder = fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&held)
        .unwrap();
    let mut settings = Settings::default();
    let done = at_start(&mut settings, &docs);
    assert_eq!(
        files(&docs),
        expected(&[
            ("Chains/free.namplivi", "free"),
            ("Projects/held.namplivi", "held")
        ])
    );
    assert!(
        done.log
            .iter()
            .any(|l| l.contains("held.namplivi not moved: ")),
        "{:?}",
        done.log
    );
    assert_eq!(done.moves.follow(&held), held);

    drop(holder);
    at_start(&mut settings, &docs);
    assert_eq!(
        files(&docs),
        expected(&[
            ("Chains/free.namplivi", "free"),
            ("Chains/held.namplivi", "held")
        ])
    );
    assert!(!docs.join("Namplivi/Projects").exists());
    let _ = fs::remove_dir_all(&docs);
}

/// A folder closed to writing lets nothing leave it.
#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_moved_stays_and_the_next_start_moves_it() {
    use std::os::unix::fs::PermissionsExt;
    let docs = documents(
        "held",
        &[
            ("Chains/live/new.namplivi", "new"),
            ("Projects/free.namplivi", "free"),
            ("Projects/live/held.namplivi", "held"),
        ],
    );
    let closed = docs.join("Namplivi/Projects/live");
    let allow = |mode| fs::set_permissions(&closed, fs::Permissions::from_mode(mode)).unwrap();
    allow(0o555);
    let mut settings = Settings::default();
    let done = at_start(&mut settings, &docs);
    let held = closed.join("held.namplivi");
    assert_eq!(
        files(&docs),
        expected(&[
            ("Chains/free.namplivi", "free"),
            ("Chains/live/new.namplivi", "new"),
            ("Projects/live/held.namplivi", "held"),
        ])
    );
    assert!(
        done.log
            .iter()
            .any(|l| l.contains("held.namplivi not moved: ")),
        "{:?}",
        done.log
    );
    assert_eq!(done.moves.follow(&held), held);

    allow(0o755);
    at_start(&mut settings, &docs);
    assert!(docs.join("Namplivi/Chains/live/held.namplivi").is_file());
    assert!(!docs.join("Namplivi/Projects").exists());
    let _ = fs::remove_dir_all(&docs);
}

/// `Chains` made by hand as a link to `Projects`: each file would be its own double.
#[cfg(unix)]
#[test]
fn a_link_from_one_folder_to_the_other_loses_no_file() {
    let docs = documents("link", &[("Projects/a.namplivi", "a")]);
    let root = docs.join("Namplivi");
    std::os::unix::fs::symlink(root.join("Projects"), root.join("Chains")).unwrap();
    at_start(&mut Settings::default(), &docs);
    assert_eq!(
        fs::read_to_string(root.join("Projects/a.namplivi")).unwrap(),
        "a"
    );
    let _ = fs::remove_dir_all(&docs);
}

#[test]
fn the_missing_folders_are_made_and_what_is_there_stays() {
    let docs = documents("missing", &[("Models/a.nam", "a model")]);
    let done = at_start(&mut Settings::default(), &docs);
    for name in ["Models", "Impulse responses", "Chains", "Presets"] {
        assert!(docs.join("Namplivi").join(name).is_dir(), "{name}");
    }
    assert_eq!(files(&docs), expected(&[("Models/a.nam", "a model")]));
    assert!(!done.settings_changed);
    assert_eq!(done.log, Vec::<String>::new());
    let _ = fs::remove_dir_all(&docs);
}

/// The settings of an earlier version may name a models folder, an impulse responses folder and a
/// presets folder elsewhere: they are read, kept as they are, and not followed.
#[test]
fn the_folders_set_in_an_earlier_version_are_not_followed_and_nothing_else_is_lost() {
    const EARLIER: [&str; 3] = [
        "models_folder",
        "impulse_responses_folder",
        "presets_folder",
    ];
    let docs = documents("set", &[]);
    let set = docs.join("unplugged");
    let last = docs.join("last");
    fs::create_dir_all(&last).unwrap();
    let mut text = String::from("language=fr\nverbosity=minimal\n");
    for key in EARLIER {
        text.push_str(&format!("{key}={}\n", set.join(key).display()));
    }
    text.push_str(&format!("last_project_folder={}\n", last.display()));
    let mut settings = Settings::parse(&text);

    let done = at_start(&mut settings, &docs);
    assert!(!set.exists());
    let namplivi = docs.join("Namplivi");
    let folders = UserFolders::in_documents(&docs);
    for (kind, name) in [
        (Kind::Model, "Models"),
        (Kind::ImpulseResponse, "Impulse responses"),
        (Kind::Preset, "Presets"),
    ] {
        assert!(namplivi.join(name).is_dir(), "{name} made");
        assert_eq!(
            start(&settings, &folders, kind, None),
            namplivi.join(name),
            "{kind:?}"
        );
    }
    assert_eq!(start(&settings, &folders, Kind::Project, None), last);
    assert!(!done.settings_changed);
    assert_eq!(settings.to_text(), text);
    let _ = fs::remove_dir_all(&docs);
}

#[test]
fn a_folder_that_cannot_be_made_is_logged_and_the_others_are_made() {
    let docs = documents("refused", &[("Models", "a file in the folder's place")]);
    let done = at_start(&mut Settings::default(), &docs);
    assert!(docs.join("Namplivi/Presets").is_dir());
    assert_eq!(done.log.len(), 1, "{:?}", done.log);
    assert!(done.log[0].contains("Models not made: "), "{:?}", done.log);
    let _ = fs::remove_dir_all(&docs);
}

/// The project of the tests' fixtures, its first block's model in `model`.
fn project_playing(model: &Path) -> Project {
    const PROJECT: &[u8] = include_bytes!("../../../tests/fixtures/project.json");
    let mut roots: Vec<Node> = project::parse(PROJECT, model.parent().unwrap())
        .unwrap()
        .chain
        .roots()
        .to_vec();
    roots[0].model.as_mut().expect("a model").path = model.display().to_string();
    Project {
        chain: Chain::new(roots).unwrap(),
    }
}

#[test]
fn a_chain_of_the_former_folder_finds_its_models_after_the_renaming() {
    let docs = documents("models", &[("Models/dumble/1.nam", "a model")]);
    let model = docs.join("Namplivi/Models/dumble/1.nam");
    let former = docs.join("Namplivi/Projects");
    fs::create_dir(&former).unwrap();
    project::save(
        &former.join("a.namplivi"),
        &project_playing(&model),
        &|_| None,
    )
    .unwrap();

    at_start(&mut Settings::default(), &docs);
    let read = project::load(&docs.join("Namplivi/Chains/a.namplivi")).unwrap();
    let found = PathBuf::from(&read.chain.roots()[0].model.as_ref().unwrap().path);
    assert_eq!(
        fs::canonicalize(found).unwrap(),
        fs::canonicalize(model).unwrap()
    );
    let _ = fs::remove_dir_all(&docs);
}
