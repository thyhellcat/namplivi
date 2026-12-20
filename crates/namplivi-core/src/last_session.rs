//! What a start finds of the run before: the project the local tab held, the sound and the
//! emergency mute, kept in the settings as they change, and a backup of the local chain.
//!
//! The backup is written while Namplivi runs and removed as it closes: one found at a start tells
//! that the run before stopped unexpectedly. It is a rescue's document (`updates::rescue`), in a
//! file of its own, with whether the chain held unsaved changes.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use serde_json::{Value, json};

use crate::folders::Moves;
use crate::project::ProjectError;
use crate::settings::Settings;
use crate::text::{fill, t};
use crate::updates::rescue::{self, Rescue};

/// The backup, in the data folder; `installer/namplivi.iss` erases it by this name.
pub const FILE_NAME: &str = "session.json";
/// A backup that could not be read, kept aside rather than written over; the uninstaller knows it
/// too.
pub const DAMAGED_NAME: &str = "session.damaged.json";

const PROJECT: &str = "last_project";
const SOUND: &str = "last_sound";
const EMERGENCY: &str = "last_emergency";

/// The project file the local tab held; `None` when its chain had no file.
pub fn last_project(settings: &Settings) -> Option<PathBuf> {
    settings
        .value(PROJECT)
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
}

/// Keeps `path`, whole, as the project the local tab holds. Whether the settings changed. A path
/// they cannot hold on one line as it is, is kept as none.
pub fn set_last_project(settings: &mut Settings, path: Option<&Path>) -> bool {
    let path = path
        .and_then(|path| std::path::absolute(path).ok())
        .and_then(|path| path.to_str().map(str::to_string))
        .filter(|path| path.trim() == path && !path.contains(['\n', '\r']));
    set(settings, PROJECT, path.as_deref())
}

/// The sound as the run before left it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sound {
    /// It was on, even cut, and the user had not stopped it.
    pub on: bool,
    /// The emergency mute held it.
    pub cut: bool,
}

impl Sound {
    pub fn read(settings: &Settings) -> Sound {
        Sound {
            on: settings.value(SOUND) == Some("on"),
            cut: settings.value(EMERGENCY) == Some("on"),
        }
    }

    /// Whether the settings changed.
    pub fn write_to(self, settings: &mut Settings) -> bool {
        let sound = set(settings, SOUND, self.on.then_some("on"));
        let emergency = set(settings, EMERGENCY, self.cut.then_some("on"));
        sound || emergency
    }
}

fn set(settings: &mut Settings, key: &str, value: Option<&str>) -> bool {
    if settings.value(key) == value {
        return false;
    }
    match value {
        Some(value) => settings.set_value(key, value),
        None => settings.remove_value(key),
    }
    true
}

/// The local tab as it was at a moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    /// Its chain and its project file.
    pub kept: Rescue,
    /// Whether the chain held changes its file does not.
    pub modified: bool,
}

impl Backup {
    /// Whether there is nothing to give back: an empty chain that was never anything else.
    fn is_blank(&self) -> bool {
        !self.modified && self.kept.origin.is_none() && self.kept.project.chain.is_empty()
    }

    /// The same backup once the start has moved files ([`Rescue::follow`]).
    pub fn follow(self, moves: &Moves) -> Backup {
        Backup {
            kept: self.kept.follow(moves),
            ..self
        }
    }
}

fn to_json(backup: &Backup) -> Vec<u8> {
    let document = json!({
        "chain": rescue::to_value(&backup.kept),
        "modified": backup.modified,
    });
    serde_json::to_vec_pretty(&document).expect("a JSON value always writes")
}

fn parse(bytes: &[u8], folder: &Path) -> Result<Backup, ProjectError> {
    let damaged = |reason: String| ProjectError::Damaged(format!("session: {reason}"));
    let root: Value = serde_json::from_slice(bytes).map_err(|e| damaged(e.to_string()))?;
    let modified = root
        .get("modified")
        .and_then(Value::as_bool)
        .ok_or_else(|| damaged("missing \"modified\"".to_string()))?;
    let chain = root
        .get("chain")
        .ok_or_else(|| damaged("missing \"chain\"".to_string()))?;
    Ok(Backup {
        kept: rescue::from_value(chain, folder)?,
        modified,
    })
}

/// Writes the backup at `path`, never seen half written.
pub fn write(path: &Path, backup: &Backup) -> Result<(), ProjectError> {
    rescue::write_bytes(path, &to_json(backup))
}

/// The backup at `path`, read and validated; none when there is no file.
pub fn read(path: &Path) -> Option<Result<Backup, ProjectError>> {
    let bytes = match rescue::read_bytes(path)? {
        Ok(bytes) => bytes,
        Err(error) => return Some(Err(error)),
    };
    Some(parse(&bytes, path.parent().unwrap_or(Path::new(""))))
}

/// What a start reopens in the local tab.
#[derive(Debug, PartialEq, Eq)]
pub enum Reopened {
    /// The changes kept for an update, which the start has already put back.
    Rescue,
    /// The chain of a run that stopped unexpectedly.
    Backup(Backup),
    /// The last project, still to be read.
    Project(PathBuf),
    /// Nothing: no chain to reopen.
    Nothing,
}

/// What a start does of the run before.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub chain: Reopened,
    /// Whether the sound comes back by itself. Not after an unexpected stop: what stopped Namplivi
    /// could do it again at each start.
    pub sound: bool,
    /// Why the backup found gives nothing back.
    pub damaged: Option<ProjectError>,
}

/// Decides what a start does: `rescued`, the changes kept for an update are back; `backup`, what
/// [`read`] gave; `last`, the last project; `sound`, as the run before left it. A run that left its
/// changes for an update ended on purpose, whatever backup it left.
pub fn plan(
    rescued: bool,
    backup: Option<Result<Backup, ProjectError>>,
    last: Option<PathBuf>,
    sound: Sound,
) -> Plan {
    let unexpected = backup.is_some() && !rescued;
    let (backup, damaged) = match backup.filter(|_| !rescued) {
        Some(Ok(backup)) => (Some(backup), None),
        Some(Err(error)) => (None, Some(error)),
        None => (None, None),
    };
    let chain = match (backup, last) {
        _ if rescued => Reopened::Rescue,
        (Some(backup), _) if backup.is_blank() => Reopened::Nothing,
        (Some(backup), _) => Reopened::Backup(backup),
        (None, Some(path)) => Reopened::Project(path),
        (None, None) => Reopened::Nothing,
    };
    Plan {
        chain,
        sound: sound.on && !unexpected,
        damaged,
    }
}

/// Writes the backups on a thread of its own, the latest alone when several wait.
pub struct Writer {
    path: PathBuf,
    sender: Sender<Backup>,
    thread: JoinHandle<()>,
}

impl Writer {
    /// `failed` is told, on the writer's thread, why a backup was not written.
    pub fn start(path: PathBuf, failed: impl Fn(&ProjectError) + Send + 'static) -> Writer {
        let (sender, receiver): (_, Receiver<Backup>) = channel();
        let file = path.clone();
        let thread = std::thread::spawn(move || {
            while let Ok(backup) = receiver.recv() {
                let latest = receiver.try_iter().last().unwrap_or(backup);
                if let Err(error) = write(&file, &latest) {
                    failed(&error);
                }
            }
        });
        Writer {
            path,
            sender,
            thread,
        }
    }

    pub fn write(&self, backup: Backup) {
        // The thread ends only once this end is dropped.
        let _ = self.sender.send(backup);
    }

    /// Waits for the last backup to be written, then leaves it for the next start.
    pub fn leave(self) -> PathBuf {
        drop(self.sender);
        let _ = self.thread.join();
        self.path
    }

    /// Namplivi closes as it should: the next start finds no backup.
    pub fn remove(self) -> std::io::Result<()> {
        match std::fs::remove_file(self.leave()) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

/// Said once a start has given back the chain of a run that stopped unexpectedly.
pub fn restored_text() -> String {
    t("Chain restored after an unexpected stop.")
}

/// Said when the backup of a run that stopped unexpectedly cannot be read.
pub fn not_restored_text(error: &ProjectError) -> String {
    fill(
        &t("The chain could not be restored after an unexpected stop: {0}"),
        &[&error.text()],
    )
}

/// Said when the last project, at `path`, cannot be reopened.
pub fn not_reopened_text(path: &Path, error: &ProjectError) -> String {
    fill(
        &t("The last project, {0}, was not opened: {1}"),
        &[&crate::project_files::name_of(path), &error.text()],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::{Chain, Node};
    use crate::project::Project;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "namplivi-last-session-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn backup(blocks: &[&str], origin: Option<PathBuf>, modified: bool) -> Backup {
        let nodes = blocks.iter().map(|name| Node::block(name)).collect();
        Backup {
            kept: Rescue {
                project: Project {
                    chain: Chain::new(nodes).unwrap(),
                },
                origin,
            },
            modified,
        }
    }

    const ON: Sound = Sound {
        on: true,
        cut: false,
    };

    #[test]
    fn a_start_reopens_the_rescue_then_the_backup_then_the_last_project() {
        let song = || Some(PathBuf::from("Song.namplivi"));
        let backed_up = backup(&["amp"], song(), true);
        let changed = || backed_up.clone();
        let chain = |rescued, backup, last| plan(rescued, backup, last, ON).chain;
        assert_eq!(chain(true, Some(Ok(changed())), song()), Reopened::Rescue);
        assert_eq!(
            chain(false, Some(Ok(changed())), song()),
            Reopened::Backup(changed())
        );
        assert_eq!(
            chain(false, None, song()),
            Reopened::Project("Song.namplivi".into())
        );
        assert_eq!(chain(false, None, None), Reopened::Nothing);
        assert_eq!(
            chain(false, Some(Ok(backup(&[], None, false))), None),
            Reopened::Nothing
        );
    }

    #[test]
    fn a_damaged_backup_gives_way_to_the_last_project_and_is_told() {
        let damaged = || ProjectError::Damaged("half a file".into());
        let last = PathBuf::from("Song.namplivi");
        let plan = plan(false, Some(Err(damaged())), Some(last.clone()), ON);
        assert_eq!(plan.chain, Reopened::Project(last));
        assert_eq!(plan.damaged, Some(damaged()));
        assert!(!plan.sound);
    }

    #[test]
    fn the_sound_comes_back_if_it_was_on_but_waits_after_an_unexpected_stop() {
        let sound = |rescued, stopped: bool, left| {
            let backup = stopped.then(|| Ok(backup(&["amp"], None, true)));
            plan(rescued, backup, None, left).sound
        };
        assert!(sound(false, false, ON));
        assert!(sound(false, false, Sound { cut: true, ..ON }));
        assert!(!sound(false, false, Sound::default()));
        assert!(!sound(false, true, ON));
        assert!(sound(true, true, ON), "an update is no unexpected stop");
    }

    #[test]
    fn the_settings_keep_the_project_and_the_sound_and_say_whether_they_changed() {
        let mut settings = Settings::parse("future=1\n");
        assert_eq!(last_project(&settings), None);
        assert_eq!(Sound::read(&settings), Sound::default());
        let path = scratch("settings").join("Été = 1.namplivi");
        let cut = Sound { cut: true, ..ON };
        assert!(set_last_project(&mut settings, Some(&path)));
        assert!(!set_last_project(&mut settings, Some(&path)));
        assert!(cut.write_to(&mut settings));
        assert!(!cut.write_to(&mut settings));
        let read = Settings::parse(&settings.to_text());
        assert_eq!(last_project(&read), Some(path));
        assert_eq!(Sound::read(&read), cut);
        assert!(set_last_project(&mut settings, None));
        assert!(Sound::default().write_to(&mut settings));
        assert_eq!(settings.to_text(), "future=1\n");
    }

    #[test]
    fn the_writer_leaves_the_last_backup_whole_and_removes_it_at_a_close() {
        let dir = scratch("writer");
        let path = dir.join(FILE_NAME);
        let origin = Some(dir.join("Song.namplivi"));
        let last = backup(&["amp", "room"], origin, true);
        let writer = || Writer::start(path.clone(), |error| panic!("{error:?}"));
        let first = writer();
        first.write(backup(&["amp"], None, false));
        first.write(last.clone());
        first.leave();
        assert_eq!(read(&path), Some(Ok(last.clone())));
        let files = std::fs::read_dir(&dir).unwrap().count();
        assert_eq!(files, 1, "no temporary file left");

        let second = writer();
        second.write(last);
        second.remove().unwrap();
        assert_eq!(read(&path), None);
        writer().remove().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_backup_cut_short_is_refused() {
        let dir = scratch("damaged");
        let path = dir.join(FILE_NAME);
        let whole = to_json(&backup(&["amp"], None, true));
        std::fs::write(&path, &whole[..whole.len() / 2]).unwrap();
        assert!(matches!(read(&path), Some(Err(ProjectError::Damaged(_)))));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
