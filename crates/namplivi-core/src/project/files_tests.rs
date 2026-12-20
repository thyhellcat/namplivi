//! The tests of the models and impulse responses a project file holds.

use super::*;
use crate::chain::Processor;
use crate::folders::UserFolders;
use crate::kept_files::fingerprint;
use crate::text::with_locale;
use std::sync::atomic::AtomicBool;

const MODEL: &[u8] = b"{\"a model\": 1}";
const RESPONSE: &[u8] = b"an impulse response";

/// An empty folder of the test's own.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "namplivi-project-files-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn model(path: &Path, content: &[u8]) -> ModelAsset {
    ModelAsset {
        path: path.display().to_string(),
        sha256: fingerprint(content),
        assumed_sample_rate: None,
        submodel: None,
    }
}

fn response(path: &Path, content: &[u8]) -> ImpulseResponseAsset {
    ImpulseResponseAsset {
        path: path.display().to_string(),
        sha256: fingerprint(content),
        sample_rate: 48_000,
        channels: 1,
        frames: 64,
        cabinet: false,
    }
}

/// Two NAM blocks of one model, then a convolution in a lane, their files written below `dir`.
fn chain_in(dir: &Path) -> Project {
    let (nam, wav) = (
        dir.join("Models").join("Lead.nam"),
        dir.join("IR").join("Room.wav"),
    );
    std::fs::create_dir_all(nam.parent().unwrap()).unwrap();
    std::fs::create_dir_all(wav.parent().unwrap()).unwrap();
    std::fs::write(&nam, MODEL).unwrap();
    std::fs::write(&wav, RESPONSE).unwrap();
    let amp = |name: &str| Node {
        model: Some(model(&nam, MODEL)),
        ..Node::block(name)
    };
    let room = Node::convolution("room", response(&wav, RESPONSE));
    let lanes = vec![
        Node::lane("left", vec![room]),
        Node::lane("right", Vec::new()),
    ];
    let mut chain = vec![amp("one"), amp("two"), Node::section("both", lanes)];
    let gain = parameters::find(&chain[0], parameters::GAIN).unwrap();
    chain[0].parameters.set(gain, -6.5);
    Project {
        chain: Chain::new(chain).unwrap(),
    }
}

fn save_here(path: &Path, project: &Project) -> Vec<String> {
    save(path, project, &|_| None).unwrap()
}

fn paths(project: &Project) -> Vec<PathBuf> {
    project
        .files()
        .iter()
        .map(|(path, _)| PathBuf::from(path))
        .collect()
}

/// The files below `folder`, however deep.
fn files_below(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.path().is_dir() {
            found.extend(files_below(&entry.path()));
        } else {
            found.push(entry.path());
        }
    }
    found
}

#[test]
fn a_project_taken_to_another_computer_brings_its_files_there() {
    let dir = scratch("shared");
    let project = chain_in(&dir.join("author"));
    let written = dir.join("author/song.namplivi");
    assert_eq!(save_here(&written, &project), Vec::<String>::new());
    let received = dir.join("friend/song.namplivi");
    std::fs::create_dir_all(received.parent().unwrap()).unwrap();
    std::fs::rename(&written, &received).unwrap();
    std::fs::remove_dir_all(dir.join("author")).unwrap();

    let kept = KeptFiles::new(dir.join("data/project-files"));
    let opened = open(&received, &kept).unwrap().project;
    let found = paths(&opened);
    assert_eq!(found.len(), 2, "one place for the model of both blocks");
    assert_eq!(std::fs::read(&found[0]).unwrap(), MODEL);
    assert_eq!(std::fs::read(&found[1]).unwrap(), RESPONSE);
    let names: Vec<_> = found.iter().map(|p| p.file_name().unwrap()).collect();
    assert_eq!(names, ["Lead.nam", "Room.wav"]);
    // Nothing else is in the folder of a copy.
    assert_eq!(files_below(found[0].parent().unwrap()), [found[0].clone()]);
    // All the rest of the chain is the author's.
    let author = paths(&project);
    let back = opened.clone().placed(&mut |path, _, _| {
        let place = found.iter().position(|f| f == Path::new(path)).unwrap();
        Some(author[place].display().to_string())
    });
    assert_eq!(back, project);

    // Opened again, the copies serve again: none is added.
    assert_eq!(open(&received, &kept).unwrap().project, opened);
    assert_eq!(files_below(&dir.join("data")).len(), 2);
    // Saved from there, the project still holds them.
    let again = dir.join("friend/again.namplivi");
    assert_eq!(save_here(&again, &opened), Vec::<String>::new());
    assert_eq!(
        held_content(&again, &fingerprint(MODEL)).as_deref(),
        Some(MODEL)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_file_still_in_its_place_is_played_from_there_and_one_changed_there_from_the_project() {
    let dir = scratch("in-place");
    let project = chain_in(&dir);
    let path = dir.join("song.namplivi");
    save_here(&path, &project);
    let kept = KeptFiles::new(dir.join("data"));
    assert_eq!(open(&path, &kept).unwrap().project, project);
    assert_eq!(files_below(&dir.join("data")), Vec::<PathBuf>::new());

    let nam = dir.join("Models").join("Lead.nam");
    std::fs::write(&nam, b"another model of the same name").unwrap();
    let found = paths(&open(&path, &kept).unwrap().project);
    assert_ne!(found[0], nam);
    assert_eq!(std::fs::read(&found[0]).unwrap(), MODEL);
    assert_eq!(found[1], paths(&project)[1]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_file_not_found_stops_no_save_is_named_and_goes_in_once_it_is_back() {
    let dir = scratch("missing");
    let project = chain_in(&dir);
    let nam = dir.join("Models").join("Lead.nam");
    std::fs::write(&nam, b"changed").unwrap();
    let path = dir.join("song.namplivi");
    let missing = save_here(&path, &project);
    assert_eq!(missing, [nam.display().to_string()]);
    with_locale("en", || {
        assert_eq!(
            saved_without_text(Path::new("song.namplivi"), &missing),
            "Chain saved: song.namplivi. Not found or changed, so not saved with it: Lead.nam."
        );
    });
    // The settings and the place of the file are kept.
    let kept = KeptFiles::new(dir.join("data"));
    assert_eq!(open(&path, &kept).unwrap().project, project);
    assert_eq!(held_content(&path, &fingerprint(MODEL)), None);

    std::fs::write(&nam, MODEL).unwrap();
    assert_eq!(save_here(&path, &project), Vec::<String>::new());
    assert_eq!(
        held_content(&path, &fingerprint(MODEL)).as_deref(),
        Some(MODEL)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_file_gone_since_the_last_save_stays_in_the_project_and_one_found_elsewhere_goes_in() {
    let dir = scratch("gone");
    let project = chain_in(&dir);
    let path = dir.join("song.namplivi");
    save_here(&path, &project);
    std::fs::remove_file(dir.join("Models").join("Lead.nam")).unwrap();
    // The next save over the same file takes it from there.
    let mut roots = project.chain.roots().to_vec();
    roots[0].name = "renamed".into();
    let changed = Project {
        chain: Chain::new(roots).unwrap(),
    };
    assert_eq!(save_here(&path, &changed), Vec::<String>::new());
    assert_eq!(
        held_content(&path, &fingerprint(MODEL)).as_deref(),
        Some(MODEL)
    );
    // Another file does not have it: what the caller knows gives it.
    let copy = dir.join("copy.namplivi");
    let missing = save(&copy, &changed, &|sha256| held_content(&path, sha256)).unwrap();
    assert_eq!(missing, Vec::<String>::new());
    assert_eq!(
        held_content(&copy, &fingerprint(MODEL)).as_deref(),
        Some(MODEL)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_damaged_copy_of_a_file_refuses_the_project_and_names_the_file() {
    let dir = scratch("damaged");
    let path = dir.join("song.namplivi");
    save_here(&path, &chain_in(&dir));
    let bytes = std::fs::read(&path).unwrap();
    let kept = KeptFiles::new(dir.join("data"));

    let mut changed = bytes.clone();
    *changed.last_mut().unwrap() ^= 1;
    std::fs::write(&path, &changed).unwrap();
    let error = open(&path, &kept).expect_err("refused");
    with_locale("en", || {
        assert_eq!(
            refused_text(&error),
            "Project not opened: this file is damaged: its copy of Room.wav is not the one that was saved. The open chain is unchanged."
        );
    });

    let mut longer = bytes.clone();
    longer.push(0);
    for (case, file) in [
        ("cut short", &bytes[..bytes.len() - 1]),
        ("cut in its document", &bytes[..40]),
        ("cut in its lengths", &bytes[..14]),
        ("longer", &longer[..]),
    ] {
        std::fs::write(&path, file).unwrap();
        assert!(
            matches!(open(&path, &kept), Err(ProjectError::Damaged(_))),
            "{case}"
        );
    }
    let mut later = bytes.clone();
    later[8] = VERSION as u8 + 1;
    std::fs::write(&path, &later).unwrap();
    assert_eq!(open(&path, &kept), Err(ProjectError::LaterVersion));
    assert_eq!(files_below(&dir.join("data")), Vec::<PathBuf>::new());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_document_reads_without_the_files_after_it() {
    let dir = scratch("document");
    let project = chain_in(&dir);
    let path = dir.join("song.namplivi");
    save_here(&path, &project);
    let bytes = std::fs::read(&path).unwrap();
    let files = MODEL.len() + RESPONSE.len();
    std::fs::write(&path, &bytes[..bytes.len() - files]).unwrap();
    assert_eq!(load(&path), Ok(project));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The document `project` had in `version`, which knew the places of its files alone.
fn written_by(version: i64, project: &Project, folder: &Path) -> Vec<u8> {
    fn older(nodes: &mut Value, version: i64) {
        for node in nodes.as_array_mut().unwrap() {
            let node = node.as_object_mut().unwrap();
            if version < 7 {
                let chosen = node.remove(OUTPUT_MODE_CHOSEN).unwrap();
                if version == 6 {
                    node.insert(RAW_OUTPUT_CHOSEN.into(), chosen);
                }
            }
            older(&mut node["children"], version);
        }
    }
    let mut document = to_value(project, Some(folder));
    document["version"] = json!(version);
    document.as_object_mut().unwrap().remove("volumeDb");
    older(&mut document["board"]["roots"], version);
    serde_json::to_vec(&document).unwrap()
}

#[test]
fn a_project_of_each_earlier_version_opens_unchanged_and_its_next_save_holds_its_files() {
    for version in [5, 6, 7] {
        let dir = scratch(&format!("version-{version}"));
        let project = chain_in(&dir);
        let path = dir.join("song.namplivi");
        std::fs::write(&path, written_by(version, &project, &dir)).unwrap();
        let kept = KeptFiles::new(dir.join("data"));
        let opened = open(&path, &kept).unwrap().project;
        assert_eq!(opened, project, "version {version}");
        assert!(!Document::opened(path.clone(), opened.clone()).is_modified(&opened));

        assert_eq!(save_here(&path, &opened), Vec::<String>::new());
        std::fs::remove_file(dir.join("Models").join("Lead.nam")).unwrap();
        let found = paths(&open(&path, &kept).unwrap().project);
        assert_eq!(std::fs::read(&found[0]).unwrap(), MODEL);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn a_rate_its_author_agreed_to_is_asked_of_each_user_once_for_each_content() {
    let amp = |name: &str, content: &[u8], rate: Option<u32>| Node {
        model: Some(ModelAsset {
            assumed_sample_rate: rate,
            ..model(Path::new(name), content)
        }),
        ..Node::block(name)
    };
    let mut echo = Node::block_of(Processor::Delay, "echo");
    echo.model = amp("loop.nam", b"loop", Some(48_000)).model;
    let project = Project {
        chain: Chain::new(vec![
            amp("a.nam", b"a", Some(48_000)),
            amp("same.nam", b"a", Some(48_000)),
            amp("declared.nam", b"b", None),
            echo,
        ])
        .unwrap(),
    };
    let mut consents = Consents::default();
    let asked = |consents: &Consents| -> Vec<String> {
        project
            .rates_to_agree(consents)
            .into_iter()
            .map(|(path, _, rate)| format!("{path} {rate}"))
            .collect()
    };
    assert_eq!(asked(&consents), ["a.nam 48000", "loop.nam 48000"]);
    consents.grant(&fingerprint(b"a"), 48_000);
    assert_eq!(asked(&consents), ["loop.nam 48000"]);
    consents.grant(&fingerprint(b"loop"), 48_000);
    assert_eq!(asked(&consents), Vec::<String>::new());
}

/// The folders of a user whose documents are in `dir`.
fn folders_in(dir: &Path) -> UserFolders {
    UserFolders::in_documents(dir)
}

/// `path` opened, what it misses looked for in the folders of `dir`: the project and what is still
/// missing.
fn open_and_search(path: &Path, dir: &Path) -> Opened {
    let opened = open(path, &KeptFiles::new(dir.join("data"))).unwrap();
    let found = search::find(
        &opened.missing,
        path.parent().unwrap(),
        &folders_in(dir),
        &AtomicBool::new(false),
    );
    opened.with_found(&found)
}

fn write_at(path: &Path, content: &[u8]) -> PathBuf {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
    path.to_path_buf()
}

#[test]
fn a_chain_of_each_earlier_version_moved_alone_finds_its_files_in_the_users_folders() {
    for version in [5, 6, 7] {
        let dir = scratch(&format!("moved-{version}"));
        let project = chain_in(&dir.join("before"));
        let document = written_by(version, &project, &dir.join("before"));
        std::fs::remove_dir_all(dir.join("before")).unwrap();
        let path = write_at(&dir.join("chains").join("song.namplivi"), &document);
        let folders = folders_in(&dir);
        // Under another name, in a subfolder; and a false one under the right name.
        let nam = write_at(&folders.models.join("tone").join("renamed.NAM"), MODEL);
        write_at(&folders.models.join("Lead.nam"), b"another model");
        let wav = write_at(&folders.impulse_responses.join("Room 2.wav"), RESPONSE);
        write_at(&dir.join("chains").join("Room.wav"), b"another response");

        let opened = open_and_search(&path, &dir);
        assert_eq!(opened.missing, [], "version {version}");
        assert_eq!(paths(&opened.project), [nam, wav]);
        assert_eq!(opened.project.chain.roots()[0].name, "one");
        // Found, a file is no change to save.
        let document = Document::opened(path, opened.project.clone());
        assert!(!document.is_modified(&opened.project));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn a_file_beside_the_chain_is_taken_first_and_the_folders_below_it_are_not_read() {
    let dir = scratch("beside");
    let project = chain_in(&dir.join("before"));
    let document = written_by(7, &project, &dir.join("before"));
    std::fs::remove_dir_all(dir.join("before")).unwrap();
    let chains = dir.join("chains");
    let path = write_at(&chains.join("song.namplivi"), &document);
    let nam = write_at(&chains.join("anything.nam"), MODEL);
    write_at(&folders_in(&dir).models.join("Lead.nam"), MODEL);
    write_at(&chains.join("below").join("Room.wav"), RESPONSE);
    let opened = open_and_search(&path, &dir);
    assert_eq!(paths(&opened.project)[0], nam);
    assert_eq!(opened.missing.len(), 1, "{:?}", opened.missing);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_files_still_missing_are_all_named_once_with_their_blocks_and_the_settings_stay() {
    let dir = scratch("nowhere");
    let project = chain_in(&dir.join("before"));
    let document = written_by(7, &project, &dir.join("before"));
    std::fs::remove_dir_all(dir.join("before")).unwrap();
    // A file of the same name and another content is not it.
    write_at(&folders_in(&dir).models.join("Lead.nam"), b"another model");
    let path = write_at(&dir.join("song.namplivi"), &document);
    let opened = open_and_search(&path, &dir);
    with_locale("en", || {
        assert_eq!(
            Missing::text(&opened.missing),
            "Models or impulse responses not found: Lead.nam, in one and two; Room.wav, in room."
        );
    });
    let amp = &opened.project.chain.roots()[0];
    let gain = parameters::find(amp, parameters::GAIN).unwrap();
    assert_eq!(amp.parameters.value(gain), -6.5);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn two_blocks_of_one_name_that_miss_a_file_are_told_apart_by_their_lane() {
    let dir = scratch("same-name");
    let amp = || Node {
        model: Some(model(&dir.join("Lead.nam"), MODEL)),
        ..Node::block("amp")
    };
    let lanes = vec![
        Node::lane("left", vec![amp()]),
        Node::lane("right", vec![amp()]),
    ];
    let project = Project {
        chain: Chain::new(vec![Node::section("both", lanes)]).unwrap(),
    };
    let path = dir.join("song.namplivi");
    save_here(&path, &project);
    with_locale("en", || {
        let opened = open(&path, &KeptFiles::new(dir.join("data"))).unwrap();
        assert_eq!(
            Missing::text(&opened.missing),
            "Models or impulse responses not found: Lead.nam, in amp, left, both and amp, right, both."
        );
    });
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_search_stopped_gives_back_what_it_found_so_far() {
    let dir = scratch("stopped");
    let wanted = [Missing {
        path: "Lead.nam".into(),
        sha256: fingerprint(MODEL),
        kind: AssetKind::Model,
        blocks: vec!["one".into()],
    }];
    write_at(&dir.join("Lead.nam"), MODEL);
    let find = |stopped| search::find(&wanted, &dir, &folders_in(&dir), &AtomicBool::new(stopped));
    assert_eq!(find(true).len(), 0);
    assert_eq!(find(false).len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}
