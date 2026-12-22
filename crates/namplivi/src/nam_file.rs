//! Reading `.nam` files: what one says about itself, and the models of a folder and its
//! subfolders. No engine is created and no device touched.
//!
//! The engine reads the file again when it loads it, and checks its fingerprint: what is read
//! here is for the browser and the sample-rate rule, never proof that the engine can play it.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use namplivi_core::model::{CatalogEntry, Facts, MAX_SIZES, ModelInfo, ModelSize};
use namplivi_core::text::{fill, system_words, t};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::folder_tree::unreadable;

const MAX_FILE: u64 = 128 * 1024 * 1024;
const MAX_TEXT: usize = 4096;
/// How deep the browser goes below the chosen folder.
const MAX_DEPTH: usize = 8;
const CONTAINER: &str = "SlimmableContainer";

/// Why a model or an impulse response was not read. As it is displayed, it is for the log: with the
/// system's error number and what the JSON reader says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unread {
    /// The system did not give the file, in its own words.
    System(String),
    /// Not JSON, for the reason its reader gives.
    NotJson(String),
    /// What the file holds cannot be used, in words for the user.
    Refused(String),
}

impl Unread {
    /// What went wrong, for the user.
    pub fn text(&self) -> String {
        match self {
            Unread::System(error) => system_words(error),
            Unread::NotJson(_) => t("This file is not a NAM model."),
            Unread::Refused(text) => text.clone(),
        }
    }
}

impl std::fmt::Display for Unread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unread::System(error) => f.write_str(error),
            Unread::NotJson(error) => write!(f, "JSON: {error}"),
            Unread::Refused(text) => f.write_str(text),
        }
    }
}

impl From<std::io::Error> for Unread {
    fn from(error: std::io::Error) -> Self {
        Unread::System(error.to_string())
    }
}

impl From<String> for Unread {
    fn from(text: String) -> Self {
        Unread::Refused(text)
    }
}

/// What the file at `path` says about itself: a container at its largest size, with every size
/// it offers.
pub fn inspect(path: &Path) -> Result<ModelInfo, Unread> {
    let size = std::fs::metadata(path)?.len();
    if size == 0 || size > MAX_FILE {
        let text = fill(
            &t("This NAM file is empty or larger than {0} MB."),
            &[&(MAX_FILE / (1024 * 1024)).to_string()],
        );
        return Err(text.into());
    }
    let bytes = std::fs::read(path)?;
    let full = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    inspect_bytes(&full.display().to_string(), &bytes)
}

/// What `bytes`, the content of the file at `path`, say about themselves.
pub fn inspect_bytes(path: &str, bytes: &[u8]) -> Result<ModelInfo, Unread> {
    let sha256 = hex(&Sha256::digest(bytes));
    let root: Value =
        serde_json::from_slice(bytes).map_err(|error| Unread::NotJson(error.to_string()))?;
    if !root.is_object() {
        return Err(t("This file is not a NAM model.").into());
    }
    fields(&root)?;
    let sizes = if root["architecture"] == CONTAINER {
        let submodels = root["config"]
            .get("submodels")
            .and_then(Value::as_array)
            .filter(|s| (1..=MAX_SIZES).contains(&s.len()))
            .ok_or_else(|| t("The list of sizes in this NAM file cannot be read."))?;
        let mut sizes = Vec::with_capacity(submodels.len());
        for entry in submodels {
            let model = entry.get("model").filter(|m| m.is_object());
            let bound = entry.get("max_value").and_then(Value::as_f64);
            let Some(model) = model.filter(|_| bound.is_some_and(f64::is_finite)) else {
                return Err(t("One of the sizes in this NAM file cannot be read.").into());
            };
            fields(model)?;
            if model["architecture"] == CONTAINER {
                return Err(t(
                    "One of the sizes in this NAM file itself holds several sizes. Namplivi cannot read it.",
                )
                .into());
            }
            sizes.push(declared(model, Some(&root))?);
        }
        sizes
    } else {
        Vec::new()
    };
    // A container is read at its largest size, the one the browser offers first.
    let (facts, submodel) = match sizes.last() {
        Some(largest) => (largest.clone(), u8::try_from(sizes.len() - 1).ok()),
        None => (declared(&root, None)?, None),
    };
    Ok(ModelInfo {
        path: path.to_string(),
        sha256,
        sample_rate: facts.sample_rate,
        name: facts.name,
        author: facts.author,
        architecture: facts.architecture,
        format_version: facts.format_version,
        loudness_db: facts.loudness_db,
        input_level_dbu: facts.input_level_dbu,
        output_level_dbu: facts.output_level_dbu,
        gear_type: facts.gear_type,
        sizes,
        submodel,
    })
}

/// What `document`, a model or one size of a container, declares; what it does not, the
/// container `shared` declares for all of its sizes.
fn declared(document: &Value, shared: Option<&Value>) -> Result<ModelSize, String> {
    let metadata = metadata_of(document)?;
    let shared_metadata = shared.map(metadata_of).transpose()?.flatten();
    let declared_text = |key: &str| -> Result<Option<String>, String> {
        Ok(match text(metadata, key)? {
            Some(value) => Some(value),
            None => text(shared_metadata, key)?,
        })
    };
    let declared_number = |key: &str| -> Result<Option<f64>, String> {
        Ok(match number(metadata, key)? {
            Some(value) => Some(value),
            None => number(shared_metadata, key)?,
        })
    };
    let sample_rate = match rate(document)? {
        Some(rate) => Some(rate),
        None => shared.map(rate).transpose()?.flatten(),
    };
    Ok(ModelSize {
        sample_rate,
        name: declared_text("name")?,
        author: declared_text("modeled_by")?,
        architecture: text(Some(document), "architecture")?,
        format_version: text(Some(document), "version")?,
        loudness_db: declared_number("loudness")?,
        input_level_dbu: declared_number("input_level_dbu")?,
        output_level_dbu: declared_number("output_level_dbu")?,
        gear_type: label(metadata, "gear_type").or_else(|| label(shared_metadata, "gear_type")),
    })
}

/// A label the file declares: none when absent, null, blank or not a text. Unlike the other
/// texts, a malformed label does not refuse the file: it only says nothing of the model.
fn label(value: Option<&Value>, key: &str) -> Option<String> {
    let text = value?.get(key)?.as_str()?.trim();
    (!text.is_empty() && text.chars().count() <= MAX_TEXT).then(|| text.to_string())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The four fields every model has.
fn fields(value: &Value) -> Result<(), String> {
    let ok = value["architecture"].is_string()
        && value["version"].is_string()
        && value["config"].is_object()
        && value["weights"].is_array();
    ok.then_some(())
        .ok_or_else(|| t("This NAM file is incomplete: required information is missing."))
}

/// The declared sample rate: none when absent or null, an error when not a positive number.
fn rate(value: &Value) -> Result<Option<f64>, String> {
    match value.get("sample_rate") {
        None | Some(Value::Null) => Ok(None),
        Some(rate) => rate
            .as_f64()
            .filter(|r| r.is_finite() && *r > 0.0)
            .map(Some)
            .ok_or_else(|| t("The sample rate in this NAM file is not a positive number.")),
    }
}

fn metadata_of(value: &Value) -> Result<Option<&Value>, String> {
    match value.get("metadata") {
        None | Some(Value::Null) => Ok(None),
        Some(object @ Value::Object(_)) => Ok(Some(object)),
        Some(_) => Err(t("The metadata in this NAM file cannot be read.")),
    }
}

/// A text the file declares: none when absent, null or blank.
fn text(value: Option<&Value>, key: &str) -> Result<Option<String>, String> {
    match value.and_then(|v| v.get(key)) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.chars().count() > MAX_TEXT => Err(fill(
            &t("In this NAM file, the text of {0} is too long."),
            &[key],
        )),
        Some(Value::String(text)) => Ok((!text.trim().is_empty()).then(|| text.clone())),
        Some(_) => Err(fill(&t("In this NAM file, {0} is not a text."), &[key])),
    }
}

/// A number the file declares: none when absent or null.
fn number(value: Option<&Value>, key: &str) -> Result<Option<f64>, String> {
    match value.and_then(|v| v.get(key)) {
        None | Some(Value::Null) => Ok(None),
        Some(number) => number
            .as_f64()
            .filter(|n| n.is_finite())
            .map(Some)
            .ok_or_else(|| fill(&t("In this NAM file, {0} is not a number."), &[key])),
    }
}

/// What a scan of a folder found: its models.
#[derive(Debug)]
pub struct Scan {
    pub folder: PathBuf,
    pub entries: Vec<CatalogEntry>,
}

/// The files of `folder` and its subfolders whose extension is `extension`, whatever its case,
/// sorted by their path below `folder` whatever the case, each read by `read`. `None` once
/// `cancelled` is set.
pub fn scan_files(
    folder: &Path,
    extension: &str,
    read: impl Fn(&Path) -> Result<Facts, String>,
    cancelled: &AtomicBool,
) -> Option<Result<Scan, String>> {
    let folder = match std::path::absolute(folder) {
        Ok(folder) => folder,
        Err(error) => return Some(Err(error.to_string())),
    };
    let mut files = Vec::new();
    let mut pending = vec![(folder.clone(), 0)];
    while let Some((dir, depth)) = pending.pop() {
        if cancelled.load(Ordering::Relaxed) {
            return None;
        }
        let reading = match std::fs::read_dir(&dir) {
            Ok(reading) => reading,
            // The chosen folder must be readable; a subfolder that is not is skipped.
            Err(error) if depth == 0 => return Some(Err(unreadable(&dir, &error))),
            Err(_) => continue,
        };
        for entry in reading.flatten() {
            // Not followed: a link or a junction could lead back up.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() && depth < MAX_DEPTH {
                pending.push((path, depth + 1));
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(extension))
            {
                files.push(path);
            }
        }
    }
    let relative = |path: &Path| {
        path.strip_prefix(&folder)
            .unwrap_or(path)
            .display()
            .to_string()
    };
    files.sort_by_key(|path| relative(path).to_lowercase());
    let mut entries = Vec::with_capacity(files.len());
    for path in files {
        if cancelled.load(Ordering::Relaxed) {
            return None;
        }
        entries.push(CatalogEntry {
            relative: relative(&path),
            info: read(&path),
        });
    }
    Some(Ok(Scan { folder, entries }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The models of `folder`, as the browser scans them.
    fn scan(folder: &Path, cancelled: &AtomicBool) -> Option<Result<Scan, String>> {
        scan_files(
            folder,
            "nam",
            |path| inspect(path).map(Facts::Model).map_err(|e| e.text()),
            cancelled,
        )
    }
    use namplivi_core::text::with_locale;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/models")
            .join(name)
    }

    #[test]
    fn a_fixture_is_read_with_its_rate_and_the_engines_fingerprint() {
        let info = inspect(&fixture("fir.nam")).unwrap();
        // The fingerprint the fixtures' manifest records, as the engine computes it.
        assert_eq!(
            info.sha256,
            "a6daefdf495b4e9b65c43fa86d0854748a8983c647314923ad667ed9cbe21213"
        );
        assert_eq!(info.sample_rate, Some(48_000.0));
        assert_eq!(info.architecture.as_deref(), Some("Linear"));
        assert_eq!(info.format_version.as_deref(), Some("0.5.4"));
        assert!(info.sizes.is_empty());
        assert!(Path::new(&info.path).is_absolute());
        assert_eq!(
            inspect(&fixture("44100.nam")).unwrap().sample_rate,
            Some(44_100.0)
        );
    }

    #[test]
    fn what_a_file_does_not_declare_stays_unknown() {
        let info = inspect(&fixture("unknown-rate.nam")).unwrap();
        assert_eq!(info.sample_rate, None);
        assert_eq!(info.name, None);
        assert_eq!(info.author, None);
        assert_eq!(info.loudness_db, None);
        let blank = inspect_bytes(
            "x.nam",
            br#"{"architecture":"Linear","version":"0.5.4","config":{},"weights":[],
                "sample_rate":null,"metadata":{"name":"  ","loudness":null,"modeled_by":"Ada"}}"#,
        )
        .unwrap();
        assert_eq!(blank.sample_rate, None);
        assert_eq!(blank.name, None);
        assert_eq!(blank.loudness_db, None);
        assert_eq!(blank.author.as_deref(), Some("Ada"));
    }

    #[test]
    fn the_gear_type_is_read_as_the_file_writes_it_and_unknown_when_it_says_none() {
        let gear = |metadata: &str| {
            inspect_bytes(
                "x.nam",
                format!(
                    r#"{{"architecture":"Linear","version":"0.5.4","config":{{}},"weights":[],"metadata":{metadata}}}"#
                )
                .as_bytes(),
            )
            .unwrap()
            .gear_type
        };
        assert_eq!(gear(r#"{"gear_type":"pedal"}"#).as_deref(), Some("pedal"));
        // A value outside NAM's list is kept as written.
        assert_eq!(
            gear(r#"{"gear_type":"full-rig"}"#).as_deref(),
            Some("full-rig")
        );
        assert_eq!(gear(r#"{"gear_type":null}"#), None);
        assert_eq!(gear(r#"{"gear_type":" "}"#), None);
        assert_eq!(gear("{}"), None);
        // A label that is not a text says nothing of the gear; the model stays playable.
        assert_eq!(gear(r#"{"gear_type":3}"#), None);
        assert_eq!(inspect(&fixture("fir.nam")).unwrap().gear_type, None);
        // A container's size says its own, else the container's.
        let container = inspect_bytes(
            "x.nam",
            br#"{"architecture":"SlimmableContainer","version":"0.7.0","weights":[],
                "metadata":{"gear_type":"amp"},
                "config":{"submodels":[
                  {"max_value":0.5,"model":{"architecture":"Linear","version":"0.7.0",
                    "config":{},"weights":[1],"metadata":{"gear_type":"pedal"}}},
                  {"max_value":1.0,"model":{"architecture":"Linear","version":"0.7.0",
                    "config":{},"weights":[1,2]}}]}}"#,
        )
        .unwrap();
        assert_eq!(container.sizes[0].gear_type.as_deref(), Some("pedal"));
        assert_eq!(container.sizes[1].gear_type.as_deref(), Some("amp"));
        assert_eq!(container.gear_type.as_deref(), Some("amp"));
        assert_eq!(
            container.at_size(0).unwrap().gear_type.as_deref(),
            Some("pedal")
        );
    }

    #[test]
    fn a_malformed_declaration_is_refused_never_guessed() {
        with_locale(
            "en",
            a_malformed_declaration_is_refused_never_guessed_in_english,
        );
    }

    fn a_malformed_declaration_is_refused_never_guessed_in_english() {
        assert!(inspect(&fixture("rate-zero.nam")).is_err());
        assert!(inspect(&fixture("rate-negative.nam")).is_err());
        let error = |json: &str| {
            let unread = inspect_bytes("x.nam", json.as_bytes()).unwrap_err();
            unread.text()
        };
        assert_eq!(error("[]"), "This file is not a NAM model.");
        assert_eq!(
            error(r#"{"architecture":"Linear"}"#),
            "This NAM file is incomplete: required information is missing."
        );
        assert_eq!(
            error(
                r#"{"architecture":"Linear","version":"0.5.4","config":{},"weights":[],"metadata":{"loudness":"loud"}}"#
            ),
            "In this NAM file, loudness is not a number."
        );
    }

    #[test]
    fn a_file_missing_or_not_json_is_told_in_plain_words_and_its_cause_kept_for_the_log() {
        with_locale("en", || {
            let missing = inspect(&fixture("no such file.nam")).unwrap_err();
            assert!(!missing.text().contains("os error"), "{missing}");
            assert!(missing.to_string().contains("(os error 2)"), "{missing}");
            let text = inspect_bytes("x.nam", b"not a model").unwrap_err();
            assert_eq!(text.text(), "This file is not a NAM model.");
            assert!(text.to_string().contains("line 1 column"), "{text}");
        });
    }

    #[test]
    fn a_container_is_read_at_its_largest_size_with_what_it_shares() {
        let info = inspect(&fixture("container.nam")).unwrap();
        assert_eq!(info.sizes.len(), 2, "{info:?}");
        assert_eq!(info.submodel, Some(1));
        assert_eq!(info.sample_rate, Some(48_000.0));
        // The largest declares no loudness of its own: the container's, shared by its sizes.
        assert_eq!(info.loudness_db, Some(-26.5));
        assert_eq!(info.input_level_dbu, Some(14.76));
        assert_eq!(info.architecture.as_deref(), Some("Linear"));
        assert_eq!(info.format_version.as_deref(), Some("0.7.0"));
    }

    #[test]
    fn each_size_of_a_container_says_its_own_facts_completed_by_the_shared_ones() {
        let info = inspect(&fixture("container.nam")).unwrap();
        let [reduced, largest] = &info.sizes[..] else {
            panic!("two sizes: {info:?}")
        };
        assert_eq!(reduced.loudness_db, Some(-24.5));
        assert_eq!(reduced.input_level_dbu, Some(14.76));
        assert_eq!(reduced.sample_rate, Some(48_000.0));
        assert_eq!(reduced.architecture.as_deref(), Some("Linear"));
        assert_eq!(largest.loudness_db, Some(-26.5));
        let at_reduced = info.at_size(0).unwrap();
        assert_eq!(at_reduced.loudness_db, Some(-24.5));
        assert_eq!(at_reduced.submodel, Some(0));
        let ordinary = inspect(&fixture("fir.nam")).unwrap();
        assert!(ordinary.sizes.is_empty());
        assert_eq!(ordinary.submodel, None);
        // A size's rate wins over the container's; a container's rate fills a size's silence.
        let mixed = inspect_bytes(
            "x.nam",
            br#"{"architecture":"SlimmableContainer","version":"0.7.0","weights":[],
                "sample_rate":48000,"metadata":{"name":"Plexi"},
                "config":{"submodels":[
                  {"max_value":0.5,"model":{"architecture":"Linear","version":"0.7.0",
                    "config":{},"weights":[1,2,3],"sample_rate":44100,
                    "metadata":{"name":"Plexi light"}}},
                  {"max_value":1.0,"model":{"architecture":"Linear","version":"0.7.0",
                    "config":{},"weights":[1,2,3,4,5]}}]}}"#,
        )
        .unwrap();
        assert_eq!(mixed.sizes[0].sample_rate, Some(44_100.0));
        assert_eq!(mixed.sizes[0].name.as_deref(), Some("Plexi light"));
        assert_eq!(mixed.sizes[1].sample_rate, Some(48_000.0));
        assert_eq!(mixed.sizes[1].name.as_deref(), Some("Plexi"));
        assert_eq!(mixed.name.as_deref(), Some("Plexi"));
    }

    // Windows paths and the Windows installer: Windows only.
    #[cfg(windows)]
    #[test]
    fn a_scan_reads_the_subfolders_sorted_and_says_what_it_cannot_read() {
        // A file it cannot read comes with its reason, in words.
        with_locale("en", || {
            let root = std::env::temp_dir().join(format!("namplivi-scan-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(root.join("Marshall Plexi").join("Deep")).unwrap();
            std::fs::copy(
                fixture("fir.nam"),
                root.join("Marshall Plexi").join("crunch.nam"),
            )
            .unwrap();
            std::fs::copy(
                fixture("bias.nam"),
                root.join("Marshall Plexi/Deep/LEAD.NAM"),
            )
            .unwrap();
            std::fs::copy(fixture("unknown-rate.nam"), root.join("amp.nam")).unwrap();
            std::fs::write(root.join("broken.nam"), "{").unwrap();
            std::fs::write(root.join("notes.txt"), "not a model").unwrap();
            let scan = scan(&root, &AtomicBool::new(false)).unwrap().unwrap();
            let listed: Vec<&str> = scan.entries.iter().map(|e| e.relative.as_str()).collect();
            // A subfolder is named with the system's own separator.
            let in_folders = |parts: &[&str]| parts.join(std::path::MAIN_SEPARATOR_STR);
            assert_eq!(
                listed,
                [
                    "amp.nam".to_string(),
                    "broken.nam".to_string(),
                    in_folders(&["Marshall Plexi", "crunch.nam"]),
                    in_folders(&["Marshall Plexi", "Deep", "LEAD.NAM"])
                ]
            );
            assert!(scan.entries[1].info.is_err());
            assert!(self::scan(&root, &AtomicBool::new(true)).is_none());
            assert!(
                self::scan(&root.join("nowhere"), &AtomicBool::new(false))
                    .unwrap()
                    .is_err()
            );
            let _ = std::fs::remove_dir_all(&root);
        });
    }

    /// `count` copies of `bytes` named `<n>.<extension>`, spread over nested subfolders of a
    /// fresh `root` down to the browser's depth; their paths below `root`, in the scan's order.
    fn spread(root: &Path, count: usize, extension: &str, bytes: &[u8]) -> Vec<String> {
        let _ = std::fs::remove_dir_all(root);
        let mut written = Vec::new();
        for n in 0..count {
            let mut dir = PathBuf::new();
            for level in 0..n % (MAX_DEPTH + 1) {
                dir.push(format!("d{level}-{}", n % 7));
            }
            std::fs::create_dir_all(root.join(&dir)).unwrap();
            let file = dir.join(format!("{n:04}.{extension}"));
            std::fs::write(root.join(&file), bytes).unwrap();
            written.push(file.display().to_string());
        }
        written.sort_by_key(|path| path.to_lowercase());
        written
    }

    #[test]
    fn a_folder_of_more_than_512_models_in_subfolders_is_read_whole() {
        let root = std::env::temp_dir().join(format!("namplivi-many-nam-{}", std::process::id()));
        let bytes = std::fs::read(fixture("fir.nam")).unwrap();
        let written = spread(&root, 1200, "nam", &bytes);
        let scan = scan(&root, &AtomicBool::new(false)).unwrap().unwrap();
        let listed: Vec<&str> = scan.entries.iter().map(|e| e.relative.as_str()).collect();
        assert_eq!(listed.len(), 1200);
        assert_eq!(listed, written);
        assert!(scan.entries.iter().all(|e| e.info.is_ok()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_folder_of_more_than_512_impulse_responses_in_subfolders_is_read_whole() {
        let root = std::env::temp_dir().join(format!("namplivi-many-wav-{}", std::process::id()));
        let bytes = crate::ir_file::wav(48_000, &[16_384, 0, -8_192]);
        let written = spread(&root, 1200, "wav", &bytes);
        let scan = scan_files(
            &root,
            "wav",
            |path| {
                let read = crate::ir_file::inspect(path);
                read.map(Facts::Response).map_err(|e| e.text())
            },
            &AtomicBool::new(false),
        )
        .unwrap()
        .unwrap();
        let listed: Vec<&str> = scan.entries.iter().map(|e| e.relative.as_str()).collect();
        assert_eq!(listed.len(), 1200);
        assert_eq!(listed, written);
        assert!(scan.entries.iter().all(|e| e.info.is_ok()));
        let _ = std::fs::remove_dir_all(&root);
    }
}
