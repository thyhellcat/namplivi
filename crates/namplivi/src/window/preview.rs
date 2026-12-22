//! The preview of a browser (`namplivi_core::preview`): the trial chain played on the tab that was
//! in front when the browser opened, by the path of every change of the chain, and the project's
//! chain given back once the browser closes. A refusal of the engine is not said: it silences the
//! block, or gives the project's chain back when a whole chain is tried, and the browser shows why.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use namplivi_core::chain::NodeId;
use namplivi_core::folders::UserFolders;
use namplivi_core::kept_files::KeptFiles;
use namplivi_core::model::Facts;
use namplivi_core::preview::{Preview, Trial, alone_hindrance, journal_text, preset_trial};

use namplivi_core::project::search::find;
use namplivi_core::project::{self, Missing};

use super::tone3000::erase;
use super::*;
use crate::file_browser::{FileKind, Previewer};

/// The block a browser was opened for.
pub(super) enum BrowsedBlock {
    /// One of the project.
    InChain(NodeId),
    /// One being added.
    BeingAdded(Added),
}

/// A block being added, in the project with the block where adding puts it.
pub(super) struct Added {
    add: Box<dyn Fn(&mut Session) -> bool>,
    /// The project it was last put in, then the project with it, and the block.
    placed: RefCell<(Chain, Chain, NodeId)>,
}

impl Added {
    /// `None` when `add` adds nothing to `session`.
    fn new(session: &Session, add: impl Fn(&mut Session) -> bool + 'static) -> Option<Added> {
        let placed = RefCell::new(Self::put(session, &add)?);
        Some(Added {
            add: Box::new(add),
            placed,
        })
    }

    /// A block of the kind `processor`, as `add` adds it, before its file is chosen. A chain refuses a
    /// convolution block without a response, and the preview needs the whole chain `add` makes, a
    /// section around the selection included: the response given is never heard, each trial
    /// replacing it or muting its place.
    pub(super) fn of(session: &Session, processor: Processor, add: AddBlock) -> Option<Added> {
        let unheard = (processor == Processor::Convolution).then(|| {
            AddedFile::Response(ImpulseResponseAsset {
                path: String::new(),
                sha256: String::new(),
                sample_rate: namplivi_core::model::CHAIN_SAMPLE_RATE,
                channels: 1,
                frames: 1,
                cabinet: true,
            })
        });
        let block = NewBlock {
            processor,
            preset: parameters::CUSTOM,
            name: proposed_name(processor),
        };
        Added::new(session, move |session| {
            add(session, &block, unheard.clone())
        })
    }

    fn put(
        session: &Session,
        add: &dyn Fn(&mut Session) -> bool,
    ) -> Option<(Chain, Chain, NodeId)> {
        let mut placed = session.clone();
        let project = placed.chain().clone();
        let block = add(&mut placed).then(|| placed.selection()).flatten()?;
        Some((project, placed.chain().clone(), block))
    }

    /// The same block from one trial to the next, unless the project is no longer the one it was put
    /// in: the host of an instance may change it under the browser.
    fn placed(&self, session: &Session) -> (Chain, NodeId) {
        let mut placed = self.placed.borrow_mut();
        if placed.0 != *session.chain()
            && let Some(again) = Self::put(session, &self.add)
        {
            *placed = again;
        }
        (placed.1.clone(), placed.2)
    }
}

/// What a browser hears through: the block it was opened for, on the tab then in front, a remote
/// tab by its instance.
pub(super) struct WindowPreview {
    pub(super) tab: Option<InstanceId>,
    pub(super) target: BrowsedBlock,
    pub(super) kind: FileKind,
}

impl Previewer for WindowPreview {
    fn hear(&self, trial: Option<Trial>, file: &str, alone: bool) {
        crate::with_window(|w| {
            // Another tab in front hears nothing of it.
            if !w.in_front(&self.tab) {
                return;
            }
            let preview = trial.map(|trial| match &self.target {
                BrowsedBlock::InChain(block) => Preview::new(*block, alone, trial),
                BrowsedBlock::BeingAdded(added) => {
                    let (placed, block) = added.placed(&w.session.borrow());
                    Preview::new(block, alone, trial).in_chain(placed)
                }
            });
            w.hear(&self.tab, preview, file);
        });
    }

    fn alone_hindrance(&self) -> Option<String> {
        if !self.kind.description().alone_needs_a_model {
            return None;
        }
        crate::with_window(|w| {
            let session = w.session.borrow();
            match &self.target {
                BrowsedBlock::InChain(block) => alone_hindrance(session.chain(), *block),
                BrowsedBlock::BeingAdded(added) => {
                    let (placed, block) = added.placed(&session);
                    alone_hindrance(&placed, block)
                }
            }
        })
        .flatten()
    }

    fn gone(&self) -> bool {
        link_is_gone(&self.tab)
    }

    fn in_force(&self) -> Option<Trial> {
        trial_in_force(&self.tab)
    }
}

/// What plays in place of the project's chain on `tab`, if it is in front.
fn trial_in_force(tab: &Option<InstanceId>) -> Option<Trial> {
    crate::with_window(|w| {
        w.in_front(tab)
            .then(|| w.session.borrow().preview().map(|p| p.trial().clone()))
            .flatten()
    })
    .flatten()
}

/// Whether `tab` is going: its instance closed its link. The local tab never is.
fn link_is_gone(tab: &Option<InstanceId>) -> bool {
    let Some(instance) = tab else {
        return false;
    };
    // A new link of the same instance takes the tab over: the tab stays.
    crate::with_window(|w| {
        !w.remotes
            .borrow()
            .get(instance)
            .is_some_and(|worker| worker.remote().is_open())
    })
    .unwrap_or(true)
}

/// How long the arrows rest on a chain or a preset before it is read and played: longer than the keyboard's
/// repeat, so that a key held plays none of those it passes.
const RESTS_FOR: Duration = Duration::from_millis(100);

/// What the pickers of chains and of presets hear through, on the tab they were opened on. The file
/// is read with those it plays off the UI thread, then heard as a whole chain by the path of every
/// preview; until then, what played goes on.
pub(super) struct WholePreview {
    tab: Option<InstanceId>,
    tried: Tried,
    asked: RefCell<Option<Asked>>,
    /// The number of the last chain asked for: what was read of another one is dropped.
    number: Cell<u64>,
    sender: Sender<(u64, Trial)>,
    receiver: Receiver<(u64, Trial)>,
    /// The picker is closed, and the files listened to are about to be erased.
    closed: Arc<AtomicBool>,
}

/// What a picker tries.
pub(super) enum Tried {
    /// The chain of a project.
    Chain {
        /// Where the files that only a chain listened to holds are copied.
        files: KeptFiles,
        /// Where those that moved are looked for.
        folders: UserFolders,
    },
    /// A preset on this block of the tab's chain, or added to it as a new block for `None`.
    Preset(Option<NodeId>),
}

/// A trial read off the UI thread, until it is given up, and the folder of the files it copied.
type Read = Box<dyn FnOnce(&AtomicBool) -> (Trial, Option<PathBuf>) + Send>;

impl Tried {
    /// How the file at `path` is read. `None` when there is no window.
    fn reading(&self, path: PathBuf) -> Option<Read> {
        match self {
            Tried::Chain { files, folders } => {
                let (files, folders) = (files.clone(), folders.clone());
                Some(Box::new(move |given_up| {
                    let trial = whole_trial(&path, &files, &folders, given_up);
                    (trial, Some(files.folder().to_path_buf()))
                }))
            }
            Tried::Preset(block) => {
                let block = *block;
                let session = crate::with_window(|w| w.session.borrow().clone())?;
                Some(Box::new(move |_| {
                    let facts = |model: &Path| crate::nam_file::inspect(model).ok();
                    (preset_trial(session, block, &path, facts), None)
                }))
            }
        }
    }
}

/// The chain the picker asks for.
struct Asked {
    number: u64,
    trial: Trial,
    path: String,
    since: Instant,
    step: Step,
    /// Set once another chain is asked for.
    given_up: Arc<AtomicBool>,
}

impl Drop for Asked {
    fn drop(&mut self) {
        self.given_up.store(true, Ordering::Relaxed);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    /// The arrows have just come on it.
    Resting,
    Reading,
    /// Given to the window, heard or not.
    Given,
}

impl WholePreview {
    pub(super) fn new(tab: Option<InstanceId>, tried: Tried) -> WholePreview {
        let (sender, receiver) = mpsc::channel();
        WholePreview {
            tab,
            tried,
            asked: RefCell::default(),
            number: Cell::new(0),
            sender,
            receiver,
            closed: Arc::default(),
        }
    }

    /// The picker is closed: what is still read is given up, and erases after itself what it copied.
    /// To call before the files listened to are erased.
    pub(super) fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        *self.asked.borrow_mut() = None;
    }

    fn give(&self, trial: Option<Trial>, path: &str) {
        crate::with_window(|w| w.hear(&self.tab, trial.map(Preview::whole), path));
    }

    /// Reads the chain the arrows rest on, and gives the one read.
    fn step(&self) {
        if let Some(asked) = self.asked.borrow_mut().as_mut()
            && asked.step == Step::Resting
            && asked.since.elapsed() >= RESTS_FOR
        {
            asked.step = Step::Reading;
            let (number, path) = (asked.number, asked.path.clone());
            let reading = self.tried.reading(PathBuf::from(path));
            if asked.trial.is_file()
                && let Some(read) = reading
            {
                let (given_up, sender) = (asked.given_up.clone(), self.sender.clone());
                let closed = self.closed.clone();
                std::thread::spawn(move || {
                    let (trial, copied) = read(&given_up);
                    let _ = sender.send((number, trial));
                    // The picker's own erasing may have come before the last copy.
                    if let Some(copied) = copied
                        && closed.load(Ordering::SeqCst)
                    {
                        erase(copied);
                    }
                });
            } else {
                // Nothing to read: the picker already knows why it cannot play.
                let _ = self.sender.send((number, asked.trial.clone()));
            }
        }
        while let Ok((number, trial)) = self.receiver.try_recv() {
            let (path, since) = match self.asked.borrow_mut().as_mut() {
                Some(asked) if asked.number == number => {
                    asked.step = Step::Given;
                    (asked.path.clone(), asked.since)
                }
                _ => continue,
            };
            let plays = trial.is_file();
            self.give(Some(trial), &path);
            crate::with_window(|w| w.chain_awaited.set(plays.then_some(since)));
        }
    }
}

/// What is heard of the project at `path`, read in full, its files given a place among `files`, those
/// that moved looked for as its opening does, until it is `given_up`. A model of unknown rate plays at
/// the one its author agreed to: opening the chain asks its user.
fn whole_trial(
    path: &Path,
    files: &KeptFiles,
    folders: &UserFolders,
    given_up: &AtomicBool,
) -> Trial {
    let opened = project::open(path, files).map(|opened| {
        let beside = path.parent().unwrap_or(Path::new(""));
        let found = find(&opened.missing, beside, folders, given_up);
        opened.with_found(&found)
    });
    match opened {
        Ok(opened) if opened.missing.is_empty() => Trial::Chain {
            path: path.display().to_string(),
            chain: opened.project.chain,
        },
        Ok(opened) => Trial::Unheard {
            reason: Missing::text(&opened.missing),
        },
        Err(error) => Trial::Unheard {
            reason: error.text(),
        },
    }
}

impl Previewer for WholePreview {
    fn hear(&self, trial: Option<Trial>, file: &str, _alone: bool) {
        if self.asked.borrow().as_ref().map(|asked| &asked.trial) == trial.as_ref() {
            return;
        }
        self.number.set(self.number.get() + 1);
        // Nothing is tried any more: the project's chain is heard at once.
        if trial.is_none() {
            self.give(None, "");
        }
        let path = match &trial {
            Some(Trial::Chain { path, .. } | Trial::Preset { path, .. }) => path.clone(),
            _ => file.to_string(),
        };
        *self.asked.borrow_mut() = trial.map(|trial| Asked {
            number: self.number.get(),
            trial,
            path,
            since: Instant::now(),
            step: Step::Resting,
            given_up: Arc::default(),
        });
    }

    /// The chain asked for, until it is known that it cannot play: the picker asks at each step of
    /// its timer, which moves the reading on.
    fn in_force(&self) -> Option<Trial> {
        self.step();
        let asked = self.asked.borrow();
        let asked = asked.as_ref()?;
        if asked.step != Step::Given {
            return Some(asked.trial.clone());
        }
        match trial_in_force(&self.tab)? {
            Trial::Chain { .. } => Some(asked.trial.clone()),
            other => Some(other),
        }
    }

    fn alone_hindrance(&self) -> Option<String> {
        None
    }

    /// Only a preset loaded into a block: another choice sends the focus to the chain.
    fn take(&self, chosen: &Facts) -> bool {
        let (Tried::Preset(Some(block)), Facts::Preset(info)) = (&self.tried, chosen) else {
            return false;
        };
        crate::with_window(|w| w.in_front(&self.tab) && w.set_preset_unasked(*block, info))
            .unwrap_or(false)
    }

    fn gone(&self) -> bool {
        link_is_gone(&self.tab)
    }
}

/// The name of the file at `path`, as the Journal names it.
fn file_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map_or_else(|| path.to_string(), |f| f.to_string_lossy().into_owned())
}

impl MainWindow {
    /// The engine plays what it was given last: writes how long a chain listened to took, from the
    /// arrow on.
    pub(super) fn chain_heard(&self) {
        if let Some(since) = self.chain_awaited.take() {
            let took = since.elapsed().as_millis();
            app_log::write(LogKind::Event, &format!("chain heard after {took} ms"));
        }
    }

    /// Whether the tab in front is `tab`, the local tab for `None`.
    pub(super) fn in_front(&self, tab: &Option<InstanceId>) -> bool {
        self.current_instance() == *tab
    }

    /// Plays `preview` on the tab in front, or the project's chain for `None`. Another tab in
    /// front than the browser's, after an instance linked meanwhile, hears nothing of it.
    /// `file` is the path of the file tried, which the Journal names.
    fn hear(&self, tab: &Option<InstanceId>, preview: Option<Preview>, file: &str) {
        if !self.in_front(tab) {
            return;
        }
        // The same trial asked again, as the list is filled again, is not written twice.
        let changed = self.session.borrow().preview().map(Preview::trial)
            != preview.as_ref().map(Preview::trial);
        if changed && let Some(preview) = &preview {
            self.journal(&journal_text(&file_name(file), preview.trial()));
        }
        let plan = engine::snapshot(&self.session.borrow().heard());
        self.chain_awaited.set(None);
        self.session.borrow_mut().set_preview(preview);
        self.reload_if_changed(&plan);
    }

    /// Ends the preview of the tab `tab`: its project's chain is heard again. On the tab in front,
    /// by the path of every change; on another, its instance gets its chain.
    pub(super) fn end_preview(&self, tab: &Option<InstanceId>) {
        self.chain_awaited.set(None);
        if self.in_front(tab) {
            self.hear(tab, None, "");
            return;
        }
        let chain = {
            let mut tabs = self.session.tabs().borrow_mut();
            let index = match tab {
                Some(instance) => tabs.find_remote(instance),
                None => Some(0),
            };
            let Some(session) = index.and_then(|i| tabs.get_mut(i)).map(|t| t.session_mut()) else {
                return;
            };
            if session.preview().is_none() {
                return;
            }
            session.set_preview(None);
            session.chain().clone()
        };
        if let Some(instance) = tab
            && let Some(worker) = self.remotes.borrow().get(instance)
        {
            worker.publish(chain.clone(), &chain);
        }
    }

    /// The engine refused the chain published under `generation`: when it is the preview's trial
    /// of a file, the block falls silent with the engine's reason, and the device opens again,
    /// unsaid. `false` when the refusal is not the preview's.
    pub(super) fn preview_refused(&self, generation: u64, error: &str) -> bool {
        let silenced = match self.session.borrow().preview() {
            Some(preview) if preview.trial().is_file() => {
                (preview.trial().clone(), preview.silenced(error.to_string()))
            }
            _ => return false,
        };
        let outcome = self.transport.borrow_mut().trial_refused(generation);
        if outcome.work.is_none() {
            return false;
        }
        let (refused, silenced) = silenced;
        self.journal_refusal(&refused, &silenced);
        self.session.borrow_mut().set_preview(Some(silenced));
        self.follow(outcome);
        true
    }

    /// The instance `instance` refused a chain: when its tab is in front and tries that one, the
    /// block falls silent with the plugin's reason. `false` when the refusal is not the preview's,
    /// or is that of a trial another has replaced since.
    pub(super) fn remote_preview_refused(&self, instance: &InstanceId, refusal: &Refusal) -> bool {
        if !self.in_front(&Some(instance.clone()))
            || *self.session.borrow().heard() != refusal.chain
        {
            return false;
        }
        let error = &refusal.error;
        let silenced = match self.session.borrow().preview() {
            Some(preview) if preview.trial().is_file() => {
                (preview.trial().clone(), preview.silenced(error.to_string()))
            }
            _ => return false,
        };
        let (refused, silenced) = silenced;
        self.journal_refusal(&refused, &silenced);
        let plan = engine::snapshot(&self.session.borrow().heard());
        self.session.borrow_mut().set_preview(Some(silenced));
        self.reload_if_changed(&plan);
        true
    }

    fn journal_refusal(&self, refused: &Trial, silenced: &Preview) {
        // What plays next is not the chain that was awaited.
        self.chain_awaited.set(None);
        let path = match refused {
            Trial::Model { asset, .. } => &asset.path,
            Trial::Response { asset } => &asset.path,
            Trial::Chain { path, .. } | Trial::Preset { path, .. } => path,
            Trial::Silent { .. } | Trial::Unheard { .. } => return,
        };
        app_log::write(
            LogKind::Error,
            &format!("preview refused by the engine: {path}"),
        );
        self.journal(&journal_text(&file_name(path), silenced.trial()));
    }

    /// Before the application closes: no instance keeps a trial chain. Each remote tab that
    /// previews gets its project's chain, sent at once.
    pub(super) fn end_remote_previews(&self) {
        let mut tabs = self.session.tabs().borrow_mut();
        for index in 0..tabs.len() {
            let Some(tab) = tabs.get_mut(index) else {
                continue;
            };
            let TabKind::Remote(instance) = tab.kind().clone() else {
                continue;
            };
            if tab.session().preview().is_none() {
                continue;
            }
            tab.session_mut().set_preview(None);
            let chain = tab.session().chain().clone();
            if let Some(worker) = self.remotes.borrow().get(&instance)
                && let Err(error) = worker.remote().publish(&chain)
            {
                app_log::write(LogKind::Error, &format!("instance: {error:?}"));
            }
        }
    }
}
