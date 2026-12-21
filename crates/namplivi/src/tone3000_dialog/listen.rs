//! Listening to a tone before it is kept: it plays in place of the block selected in the chain, or
//! as a new block where that block takes no such file, outside the undo history and the project
//! (`namplivi_core::preview`). Its file, when it is not on the disk, goes into a folder that lasts as
//! long as the dialog.
//!
//! The button starts it and stops it. It also stops once another tone is chosen, or another model of
//! the tone opened, and as the dialog closes.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use namplivi_core::model::Facts;
use namplivi_core::preview::{Trial, model_trial, response_trial};
use namplivi_core::tone3000::download::{Files, ToneFolder, nothing_to_download_text};
use namplivi_core::tone3000::{Error, Service, Session};
use wxdragon::prelude::*;

use super::controls::{Controls, relabel};
use super::download::{Downloader, Target, read};
use super::listing::Browse;
use super::{ChainSide, Outcome, Place, texts};
use crate::file_browser::Previewer;

/// What a worker found to play.
struct Found {
    number: u64,
    /// The model and its trial; `None` when the tone offers none.
    result: Result<Option<(u64, PathBuf, Trial)>, Error>,
}

/// The tone listened to, from the press on.
struct Heard {
    number: u64,
    tone: u64,
    files: Files,
    /// Known once it is found, when the press came from the list.
    model: Option<u64>,
    cancel: Arc<AtomicBool>,
    playing: Option<Rc<dyn Previewer>>,
}

pub(super) struct Listener {
    controls: Rc<Controls>,
    downloader: Rc<Downloader>,
    browse: Rc<RefCell<Browse>>,
    chain: Rc<dyn ChainSide>,
    on: Rc<dyn Fn(&Outcome)>,
    base: String,
    /// Where the files listened to go.
    folder: PathBuf,
    heard: RefCell<Option<Heard>>,
    /// The number of the last press: what another one found is dropped.
    number: Cell<u64>,
    sender: Sender<Found>,
    receiver: Receiver<Found>,
}

impl Listener {
    pub(super) fn new(
        controls: Rc<Controls>,
        downloader: Rc<Downloader>,
        browse: Rc<RefCell<Browse>>,
        chain: Rc<dyn ChainSide>,
        on: Rc<dyn Fn(&Outcome)>,
        base: &str,
        folder: PathBuf,
    ) -> Rc<Listener> {
        let (sender, receiver) = channel();
        let me = Rc::new(Listener {
            controls,
            downloader,
            browse,
            chain,
            on,
            base: base.to_string(),
            folder,
            heard: RefCell::new(None),
            number: Cell::new(0),
            sender,
            receiver,
        });
        me.controls.actions.listen.button.on_click({
            let me = me.clone();
            move |_| {
                if me.heard.borrow().is_some() {
                    me.stop();
                } else {
                    me.start();
                }
            }
        });
        me
    }

    fn start(&self) {
        let refuse = |reason: String| (self.on)(&Outcome::Refused(reason));
        let Some(target) = self.downloader.target() else {
            return refuse(texts::no_tone_text());
        };
        // Where the selected block takes no such file, the tone plays as a new one.
        let files = Files::of(&target.tone);
        if self.chain.hindrance(files, Place::SelectedBlock).is_some()
            && let Some(reason) = self.chain.hindrance(files, Place::NewBlock)
        {
            return refuse(reason);
        }
        let Some(session) = self.browse.borrow().session.clone() else {
            return (self.on)(&Outcome::NoSession);
        };
        self.number.set(self.number.get() + 1);
        let number = self.number.get();
        let cancel = Arc::new(AtomicBool::new(false));
        *self.heard.borrow_mut() = Some(Heard {
            number,
            tone: target.tone.id,
            files: Files::of(&target.tone),
            model: target.model.as_ref().map(|model| model.id),
            cancel: cancel.clone(),
            playing: None,
        });
        self.show_button();
        let (service, folder) = (Service::new(&self.base), self.folder.clone());
        let root = self.downloader.root_of(&target.tone);
        let sender = self.sender.clone();
        std::thread::spawn(move || {
            let result = find(&service, &session, target, &root, &folder, &cancel);
            let _ = sender.send(Found { number, result });
        });
    }

    /// The project's chain is heard again, and what is not there yet is not waited for.
    pub(super) fn stop(&self) {
        let Some(heard) = self.heard.borrow_mut().take() else {
            return;
        };
        heard.cancel.store(true, Ordering::SeqCst);
        if let Some(playing) = heard.playing {
            playing.hear(None, "", false);
        }
        self.show_button();
        self.note(None);
    }

    fn show_button(&self) {
        relabel(
            &self.controls.actions.listen.button,
            &texts::listen_text(self.heard.borrow().is_some()),
        );
    }

    /// What the details of the tone say first while it plays.
    fn note(&self, note: Option<String>) {
        self.controls.note(note, &self.browse.borrow());
    }

    /// Stops, and says why.
    fn refuse(&self, reason: String) {
        self.stop();
        (self.on)(&Outcome::Refused(reason));
    }

    /// What the workers found, the engine's refusals and the user's other choices, read by the
    /// dialog's timer.
    pub(super) fn poll(&self) {
        if self
            .heard
            .borrow()
            .as_ref()
            .is_some_and(|heard| !self.still_chosen(heard))
        {
            self.stop();
        }
        while let Ok(Found { number, result }) = self.receiver.try_recv() {
            let files = match self.heard.borrow().as_ref() {
                Some(heard) if heard.number == number => heard.files,
                _ => continue,
            };
            match result {
                Ok(Some((model, path, trial))) => self.play(model, &path, trial, files),
                Ok(None) => self.refuse(nothing_to_download_text(files)),
                Err(Error::SessionEnded) => {
                    self.stop();
                    self.downloader.end();
                }
                Err(error) => {
                    self.stop();
                    (self.on)(&Outcome::Failed(error));
                }
            }
        }
        let playing = self
            .heard
            .borrow()
            .as_ref()
            .and_then(|heard| heard.playing.clone());
        match playing.map(|playing| playing.in_force()) {
            // The engine refused the file.
            Some(Some(trial)) if !trial.is_file() => {
                self.refuse(trial.note().unwrap_or_default());
            }
            // The host of an instance gave it another chain: the trial went with the former one.
            Some(None) => self.stop(),
            _ => {}
        }
    }

    /// Plays `trial`, read from the file at `path`, or says why it cannot play.
    fn play(&self, model: u64, path: &std::path::Path, trial: Trial, files: Files) {
        if !trial.is_file() {
            return self.refuse(trial.note().unwrap_or_default());
        }
        let Some(previewer) = self.chain.previewer(files) else {
            return self.stop();
        };
        let note = trial.note();
        previewer.hear(Some(trial), &path.display().to_string(), false);
        if let Some(heard) = self.heard.borrow_mut().as_mut() {
            heard.model = Some(model);
            heard.playing = Some(previewer);
        }
        self.note(note);
    }

    /// Whether the tone heard is still the one chosen, and the model heard that of the tone opened.
    fn still_chosen(&self, heard: &Heard) -> bool {
        let Some(target) = self.downloader.target() else {
            return false;
        };
        target.tone.id == heard.tone
            && match (&target.model, heard.model) {
                (Some(model), Some(id)) => model.id == id,
                _ => true,
            }
    }

    /// The dialog closes: a file still coming is given up. The window ends what plays, once it has
    /// what the dialog was closed on.
    pub(super) fn abandon(&self) {
        if let Some(heard) = self.heard.borrow().as_ref() {
            heard.cancel.store(true, Ordering::SeqCst);
        }
    }
}

/// The model of `target` to play, or the first of its tone, read from the disk, under `root`, or
/// else downloaded into `folder`.
fn find(
    service: &Service,
    session: &Session,
    target: Target,
    root: &std::path::Path,
    folder: &std::path::Path,
    cancel: &AtomicBool,
) -> Result<Option<(u64, PathBuf, Trial)>, Error> {
    let Target {
        tone,
        architecture,
        model,
    } = target;
    let model = match model {
        Some(model) => Some(model),
        None => service
            .models(session, &tone, architecture)?
            .into_iter()
            .next(),
    };
    let Some(model) = model else {
        return Ok(None);
    };
    let kept = ToneFolder::find(root, tone.id).and_then(|folder| folder.file_of(model.id));
    let path = match kept {
        Some(path) => path,
        None => service.fetch_into(session, folder, &model, cancel)?,
    };
    let trial = match read(Files::of(&tone), &path) {
        Ok(Facts::Model(info)) => model_trial(&Ok(info)),
        Ok(Facts::Response(asset)) => response_trial(&Ok(asset)),
        Ok(Facts::Chain(_) | Facts::Preset(_)) => {
            unreachable!("a tone holds models and impulse responses")
        }
        Err(reason) => Trial::Silent { reason },
    };
    Ok(Some((model.id, path, trial)))
}
