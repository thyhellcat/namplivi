//! The layout of a project file from version 8 on: the project's document, then the models and the
//! impulse responses its chain plays.
//!
//! Little-endian: the magic [`MAGIC`], the project's version (u32), the length of the document
//! (u32), the document (JSON), the length of the list of files (u32), that list (JSON: the
//! fingerprint and the size of each), then the content of each, in its order, with nothing after.
//! Each content is stored once, however many blocks play it. The document comes first and names its
//! files by their fingerprints, so that it reads without them: a folder of chains is listed without
//! reading its models.
//!
//! An earlier version is the document alone, with no magic.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{MAX_BYTES, ProjectError, VERSION, damaged};
use crate::kept_files::{fingerprint, hex};

const MAGIC: &[u8; 8] = b"NPLVCHN\0";
/// The first version laid out so.
const FIRST_VERSION: i64 = 8;

/// One file a project holds, and where its content is in the project's file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// SHA-256 of the content, in lower-case hexadecimal.
    pub sha256: String,
    size: u64,
    offset: u64,
}

/// What a project file says before the content of its files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    /// The project's document (JSON), not yet read.
    pub document: Vec<u8>,
    /// The files it holds; none before version 8.
    pub files: Vec<Held>,
    /// Where the last content ends; `None` for a document alone.
    end: Option<u64>,
}

fn failed(error: io::Error) -> ProjectError {
    if error.kind() == io::ErrorKind::UnexpectedEof {
        damaged("cut short")
    } else {
        ProjectError::Read(error.to_string())
    }
}

/// Reads the head of a project file from its start; no content of a file is read.
pub fn head(reader: &mut impl Read) -> Result<Head, ProjectError> {
    // Bounded by what is read, whatever size the file system reports.
    let mut start = Vec::new();
    reader
        .by_ref()
        .take(MAGIC.len() as u64)
        .read_to_end(&mut start)
        .map_err(failed)?;
    if start != MAGIC {
        let left = (MAX_BYTES + 1 - start.len()) as u64;
        reader.take(left).read_to_end(&mut start).map_err(failed)?;
        if start.len() > MAX_BYTES {
            return Err(ProjectError::TooLarge);
        }
        return Ok(Head {
            document: start,
            files: Vec::new(),
            end: None,
        });
    }
    // The version before the rest, whose layout depends on it.
    let version = i64::from(number(reader)?);
    if version > VERSION {
        return Err(ProjectError::LaterVersion);
    }
    if version < FIRST_VERSION {
        return Err(damaged(format!("version {version} holds no files")));
    }
    let document = part(reader)?;
    let list = part(reader)?;
    let mut offset = (MAGIC.len() + 4 + 4 + document.len() + 4 + list.len()) as u64;
    let list: Value =
        serde_json::from_slice(&list).map_err(|e| damaged(format!("list of files: {e}")))?;
    let list = list
        .as_array()
        .ok_or_else(|| damaged("list of files: expected an array"))?;
    let mut files: Vec<Held> = Vec::with_capacity(list.len());
    for file in list {
        let map = super::object(file, &["sha256", "size"])?;
        let sha256 = super::sha256(map)?;
        let size = map["size"]
            .as_u64()
            .ok_or_else(|| damaged("list of files: size"))?;
        if files.iter().any(|f| f.sha256 == sha256) {
            return Err(damaged(format!("file {sha256} twice")));
        }
        files.push(Held {
            sha256,
            size,
            offset,
        });
        offset = offset
            .checked_add(size)
            .ok_or_else(|| damaged("list of files: size"))?;
    }
    Ok(Head {
        document,
        files,
        end: Some(offset),
    })
}

fn number(reader: &mut impl Read) -> Result<u32, ProjectError> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes).map_err(failed)?;
    Ok(u32::from_le_bytes(bytes))
}

/// A length, then that many bytes.
fn part(reader: &mut impl Read) -> Result<Vec<u8>, ProjectError> {
    let length = number(reader)? as usize;
    if length > MAX_BYTES {
        return Err(ProjectError::TooLarge);
    }
    let mut bytes = Vec::new();
    reader
        .take(length as u64)
        .read_to_end(&mut bytes)
        .map_err(failed)?;
    if bytes.len() < length {
        return Err(damaged("cut short"));
    }
    Ok(bytes)
}

/// Reads every content `head` lists, from `file`, and checks it: the fingerprint of the first that
/// is not its own, if any. A file too short or too long is refused.
pub fn check(head: &Head, file: &mut File) -> Result<Option<String>, ProjectError> {
    let Some(end) = head.end else {
        return Ok(None);
    };
    if file.metadata().map_err(failed)?.len() != end {
        return Err(damaged("length"));
    }
    let mut buffer = vec![0; 256 * 1024];
    for held in &head.files {
        file.seek(SeekFrom::Start(held.offset)).map_err(failed)?;
        let mut content = file.take(held.size);
        let mut digest = Sha256::new();
        loop {
            let read = content.read(&mut buffer).map_err(failed)?;
            if read == 0 {
                break;
            }
            digest.update(&buffer[..read]);
        }
        if hex(&digest.finalize()) != held.sha256 {
            return Ok(Some(held.sha256.clone()));
        }
    }
    Ok(None)
}

/// The content of the file of fingerprint `sha256` that the project at `path` holds; `None` when
/// it holds none, or a damaged one.
pub fn content(path: &Path, sha256: &str) -> Option<Vec<u8>> {
    let mut file = File::open(path).ok()?;
    let head = head(&mut file).ok()?;
    let held = head
        .files
        .iter()
        .find(|f| f.sha256.eq_ignore_ascii_case(sha256))?;
    file.seek(SeekFrom::Start(held.offset)).ok()?;
    let mut bytes = Vec::new();
    file.take(held.size).read_to_end(&mut bytes).ok()?;
    (fingerprint(&bytes) == held.sha256).then_some(bytes)
}

/// The whole project file: `document`, then `files`, each by its fingerprint.
pub fn write(document: &[u8], files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let list: Vec<Value> = files
        .iter()
        .map(|(sha256, bytes)| json!({ "sha256": sha256, "size": bytes.len() }))
        .collect();
    let list = serde_json::to_vec(&list).expect("a JSON value always writes");
    let contents: usize = files.iter().map(|(_, bytes)| bytes.len()).sum();
    let mut out = Vec::with_capacity(MAGIC.len() + 12 + document.len() + list.len() + contents);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(VERSION as u32).to_le_bytes());
    out.extend_from_slice(&(document.len() as u32).to_le_bytes());
    out.extend_from_slice(document);
    out.extend_from_slice(&(list.len() as u32).to_le_bytes());
    out.extend_from_slice(&list);
    for (_, bytes) in files {
        out.extend_from_slice(bytes);
    }
    out
}
