//! The dialog's side of downloading a tone. From the list, the button downloads what is missing of
//! the selected tone, or all of it again once the user agrees to replace it; its models are asked
//! for first, since the disk alone does not say which are missing. Enter on a tone opens it: the
//! lists give way to its models, a check box each, above its sheet, which stays, with the same
//! button, which downloads what is checked and says exactly what that is. The progress shows once a
//! download runs. A tone of models goes into the models folder, a tone of impulse responses into
//! the impulse responses folder. Escape goes back to the tones, on the same tone; during a download
//! it cancels the download instead.
//!
//! The models are asked for, and the files downloaded, off the interface thread; the dialog's
//! timer brings the results back (`Downloader::poll`). A download writes its end to the log
//! itself, so that one cut short by closing the dialog is logged too.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use namplivi_core::folders::UserFolders;
use namplivi_core::log::LogKind;
use namplivi_core::model::Facts;
use namplivi_core::text::{fill, t};
use namplivi_core::tone3000::download::{
    Files, Held, Model, Step, Stock, Summary, ToneFolder, button_text, nothing_to_download_text,
    on_disk, progress_text, replace_question,
};
use namplivi_core::tone3000::tones::{Architecture, List, Tone};
use namplivi_core::tone3000::{Error, Service};
use wxdragon::prelude::*;

use super::check_list::CheckList;
use super::controls::{Controls, Group, Pressed, SCROLLED_MIN, relabel};
use super::listing::Browse;
use super::sign_in::session_ended;
use super::texts::{self, Labels, favorite_button_text};
use super::{ChainSide, Chosen, Outcome, Place, agreed};
use crate::app_log;
use crate::engine::Loudness;

/// What is on the disk of `tone` for `architecture`.
pub(super) fn stock(
    tone: &Tone,
    architecture: Architecture,
    on_disk: &HashMap<u64, Held>,
) -> Stock {
    on_disk
        .get(&tone.id)
        .map_or(Stock::Nothing, |held| held.stock(tone, architecture))
}

/// The row of a tone in the list of tones: its row, and how much of it is on the disk.
pub(super) fn row(tone: &Tone, architecture: Architecture, on_disk: &HashMap<u64, Held>) -> String {
    let row = tone.row(architecture);
    let stock = stock(tone, architecture, on_disk);
    match stock.row_text(tone.count(architecture), Files::of(tone)) {
        // TRANSLATORS: A row of the list of tones for a tone on the disk: {0} is its row, {1}
        // how much of it was downloaded.
        Some(downloaded) => fill(&t("{0}, {1}"), &[&row, &downloaded]),
        None => row,
    }
}

/// The controls of an opened tone alone: its models before the sheet, its favorite button after it.
pub(super) struct ModelsView {
    /// Adds the opened tone to the favorites, or removes it: its label says which.
    favorite: Button,
    caption: StaticText,
    models: CheckList,
    shown: Group,
}

impl ModelsView {
    /// Made hidden, the models before what `sheet` makes and the button after it: windows read,
    /// and Tab goes, in the order they are made.
    pub(super) fn new<T>(
        panel: &Panel,
        labels: &Labels,
        sheet: impl FnOnce() -> T,
    ) -> (ModelsView, T) {
        let caption = StaticText::builder(panel)
            .with_label(&labels.models)
            .build();
        let models = CheckList::new(panel);
        #[cfg(target_os = "macos")]
        models.set_label(&namplivi_core::text::plain(&labels.models));
        let made = sheet();
        let favorite = Button::builder(panel)
            .with_label(&favorite_button_text(false))
            .build();
        let mut shown = Group::default();
        shown.control(favorite, texts::favorite_help);
        shown.caption(caption);
        shown.check_list(&models, texts::models_help);
        let view = ModelsView {
            favorite,
            caption,
            models,
            shown,
        };
        view.shown.show(false);
        (view, made)
    }

    /// The models, above the sheet.
    pub(super) fn add_models_to(&self, sizer: &BoxSizer) {
        let grow = SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom;
        self.models.control().set_min_size(SCROLLED_MIN);
        sizer.add(&self.caption, 0, SizerFlag::Left | SizerFlag::Right, 8);
        sizer.add(&self.models.control(), 1, grow, 8);
    }

    /// The favorite button, below the sheet.
    pub(super) fn add_favorite_to(&self, sizer: &BoxSizer) {
        sizer.add(&self.favorite, 0, SizerFlag::All, 8);
    }

    fn checked(&self) -> Vec<bool> {
        self.models.checked()
    }
}

/// What a button acts on: the tone opened and its model selected, or the tone selected in the list,
/// whose first model is then taken.
pub(super) struct Target {
    pub(super) tone: Tone,
    pub(super) architecture: Architecture,
    pub(super) model: Option<Model>,
}

/// The tone opened: its models, and which of them are on the disk.
struct Opened {
    tone: Tone,
    architecture: Architecture,
    models: Vec<Model>,
    present: Vec<bool>,
}

/// What a worker sends back.
enum Message {
    /// The models of a tone to open.
    Models(Box<Listed>),
    /// The models of the tone selected in the list, to download.
    Wanted(Box<Listed>),
    Progress(Files, usize, usize),
    Done(Box<Result<Summary, Error>>),
}

/// The models of a tone, as asked for under the number `number`.
struct Listed {
    number: u64,
    tone: Tone,
    architecture: Architecture,
    result: Result<Vec<Model>, Error>,
}

/// What a button of the list asked the models of the tone for.
#[derive(Clone, Copy)]
enum Purpose {
    /// To keep them on the disk; `replace` once the user agreed to take again what is there.
    Keep { replace: bool },
    /// To load the first of them.
    Load(Place),
}

/// What is under way.
enum Running {
    /// The models of the tone are asked for, under this number.
    Listing {
        number: u64,
        files: Files,
        purpose: Purpose,
    },
    /// Files are coming, until `cancel` is set; then one of them is loaded, if it was asked for.
    Files {
        cancel: Arc<AtomicBool>,
        then: Option<Load>,
        /// The models asked for, in the order they come.
        models: Vec<u64>,
    },
}

/// A model of a tone to load into the chain.
#[derive(Clone, Copy)]
struct Load {
    place: Place,
    files: Files,
    tone: u64,
    model: u64,
}

/// The end of a download, sent to the dialog and written to the log when the worker ends, even
/// by a panic: the dialog then never waits for a download that is gone.
struct Finish {
    sender: Sender<Message>,
    result: Option<Result<Summary, Error>>,
}

impl Drop for Finish {
    fn drop(&mut self) {
        let result = self
            .result
            .take()
            .unwrap_or_else(|| Err(Error::Internal("the download thread stopped".into())));
        log(&result);
        let _ = self.sender.send(Message::Done(Box::new(result)));
    }
}

/// What a download came to, in the log: each failure with its reason, then its end.
fn log(result: &Result<Summary, Error>) {
    match result {
        Ok(summary) => {
            for (model, error) in &summary.failed {
                app_log::write(
                    LogKind::Error,
                    &format!("TONE3000: model {} not downloaded: {error}", model.id),
                );
            }
            app_log::write(
                LogKind::Event,
                &format!(
                    "TONE3000: {} models downloaded into {}, {} failed{}",
                    summary.done,
                    summary.folder,
                    summary.failed.len(),
                    if summary.cancelled { ", cancelled" } else { "" }
                ),
            );
        }
        Err(error) => app_log::write(LogKind::Error, &format!("TONE3000: {error}")),
    }
}

/// What each tone has on the disk, in the models folder and the impulse responses
/// folder, by tone identifier.
fn on_disk_in(folders: &UserFolders) -> HashMap<u64, Held> {
    let mut found = on_disk(&folders.impulse_responses);
    // The same folder twice would count each tone twice.
    if folders.models != folders.impulse_responses {
        found.extend(on_disk(&folders.models));
    }
    found
}

/// Those of `models` that are not `present`.
fn missing(models: &[Model], present: &[bool]) -> Vec<Model> {
    models
        .iter()
        .zip(present)
        .filter(|(_, present)| !**present)
        .map(|(model, _)| model.clone())
        .collect()
}

/// What the file of a tone of `files` at `path` says about itself, or why it cannot be read.
pub(super) fn read(files: Files, path: &std::path::Path) -> Result<Facts, String> {
    match files {
        Files::Models => crate::nam_file::inspect(path).map(Facts::Model),
        Files::ImpulseResponses => crate::ir_file::inspect(path).map(Facts::Response),
    }
}

pub(super) struct Downloader {
    dialog: Dialog,
    controls: Rc<Controls>,
    view: ModelsView,
    browse: Rc<RefCell<Browse>>,
    on: Rc<dyn Fn(&Outcome)>,
    chain: Rc<dyn ChainSide>,
    base: String,
    folders: UserFolders,
    /// Measures each model downloaded.
    loudness: Loudness,
    opened: RefCell<Option<Opened>>,
    /// The number of the models asked for last.
    asked: Cell<u64>,
    /// The number of the tone asked for last to be opened: the models of another one are dropped.
    opening: Cell<u64>,
    /// The download under way.
    running: RefCell<Option<Running>>,
    sender: Sender<Message>,
    receiver: Receiver<Message>,
    /// Whether Enter was down as the tones took the focus: its release is not the user's.
    enter_elsewhere: Cell<bool>,
    /// The file to load once the dialog is closed.
    chosen: RefCell<Option<Chosen>>,
    /// Whether the download button still says what was chosen before the last download's end.
    button_behind: Cell<bool>,
}

impl Downloader {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        dialog: &Dialog,
        controls: Rc<Controls>,
        view: ModelsView,
        browse: Rc<RefCell<Browse>>,
        on: Rc<dyn Fn(&Outcome)>,
        chain: Rc<dyn ChainSide>,
        base: &str,
        folders: UserFolders,
        loudness: Loudness,
    ) -> Rc<Downloader> {
        let (sender, receiver) = channel();
        browse.borrow_mut().on_disk = on_disk_in(&folders);
        let me = Rc::new(Downloader {
            dialog: *dialog,
            controls,
            view,
            browse,
            on,
            chain,
            base: base.to_string(),
            folders,
            loudness,
            opened: RefCell::new(None),
            asked: Cell::new(0),
            opening: Cell::new(0),
            running: RefCell::new(None),
            sender,
            receiver,
            enter_elsewhere: Cell::new(false),
            chosen: RefCell::new(None),
            button_behind: Cell::new(false),
        });
        me.bind();
        me
    }

    fn bind(self: &Rc<Self>) {
        let tones = self.controls.tones.list;
        // The panel's keyboard navigation takes Enter's key-down: the list answers its release,
        // unless the press happened before the focus arrived.
        tones.on_set_focus({
            let me = self.clone();
            move |event| {
                me.enter_elsewhere.set(get_key_state(WXK_RETURN));
                event.skip(true);
            }
        });
        tones.on_key_up({
            let me = self.clone();
            move |event| {
                if let WindowEventData::Keyboard(key) = &event
                    && key.get_key_code() == Some(WXK_RETURN)
                    && !me.enter_elsewhere.replace(false)
                {
                    me.open_selected();
                    return;
                }
                event.skip(true);
            }
        });
        // macOS: Enter's press opens the tone; a double click, or VoiceOver's press, too.
        #[cfg(not(windows))]
        {
            super::answer_enter_press(&tones, {
                let me = self.clone();
                move || {
                    me.enter_elsewhere.set(true);
                    me.open_selected();
                }
            });
            tones.on_item_double_clicked({
                let me = self.clone();
                move |_| me.open_selected()
            });
        }
        #[cfg(target_os = "macos")]
        {
            let on = self.on.clone();
            self.view
                .models
                .on_space_toggled(move |checked| on(&Outcome::CheckState(checked)));
        }
        // The button follows the boxes.
        self.view.models.bind(
            {
                let me = self.clone();
                move |_| me.show_button()
            },
            {
                let me = self.clone();
                move |code| me.answers(code)
            },
        );
        self.controls.actions.download.button.on_click({
            let me = self.clone();
            move |_| me.start()
        });
        let actions = &self.controls.actions;
        for (button, place) in [
            (actions.load.button, Place::SelectedBlock),
            (actions.add.button, Place::NewBlock),
        ] {
            let me = self.clone();
            button.on_click(move |_| me.load(place));
        }
        self.controls.tones.open_on_site.button.on_click({
            let me = self.clone();
            move |_| {
                if !me.controls.tones.open_the_page() {
                    let reason = match me.target() {
                        Some(_) => texts::no_page_text(),
                        None => texts::no_tone_text(),
                    };
                    (me.on)(&Outcome::Refused(reason));
                }
            }
        });
        // Escape on each control, not by a char hook: wxWidgets makes that hook from the physical
        // keyboard only. The dialog's own Escape is off while this one answers, and a control
        // without this handler would ignore Escape.
        let me = self.clone();
        let pressed: Pressed = Rc::new(move |event: WindowEventData| {
            let answered = matches!(&event, WindowEventData::Keyboard(key)
                if key.get_key_code().is_some_and(|code| me.answers(code)));
            event.skip(!answered);
        });
        self.view.shown.on_key_down(&pressed);
        self.controls.on_key_down(&pressed);
    }

    /// Whether `code` was an Escape for the download or the tone opened.
    pub(super) fn answers(&self, code: i32) -> bool {
        code == WXK_ESCAPE && self.escape()
    }

    /// The dialog's own Escape closes it, unless Escape cancels a download or leaves a tone opened.
    fn follow_escape(&self) {
        let taken = self.running.borrow().is_some() || self.opened.borrow().is_some();
        self.dialog.set_escape_id(if taken {
            wxdragon::id::ID_NONE
        } else {
            ID_CANCEL
        });
    }

    /// Opens the selected tone: its models are asked for, and shown once they arrive.
    fn open_selected(&self) {
        let Some((tone, architecture, _)) = self.selected() else {
            return;
        };
        if let Some(number) = self.ask_models(tone, architecture, Message::Models) {
            self.opening.set(number);
        }
    }

    /// The tone selected in the list, the architecture it was asked for with, and what is on the disk
    /// of it.
    fn selected(&self) -> Option<(Tone, Architecture, Stock)> {
        let state = self.browse.borrow();
        let (tone, architecture, stock) = state.selected(&self.controls.tones.list)?;
        Some((tone.clone(), architecture, stock))
    }

    /// Asks for the models of `tone`, which come back as `message`: the number they are asked for
    /// under. `None` without a session.
    fn ask_models(
        &self,
        tone: Tone,
        architecture: Architecture,
        message: fn(Box<Listed>) -> Message,
    ) -> Option<u64> {
        let session = self.browse.borrow().session.clone()?;
        self.asked.set(self.asked.get() + 1);
        let (number, base, sender) = (self.asked.get(), self.base.clone(), self.sender.clone());
        std::thread::spawn(move || {
            let result = Service::new(&base).models(&session, &tone, architecture);
            let _ = sender.send(message(Box::new(Listed {
                number,
                tone,
                architecture,
                result,
            })));
        });
        Some(number)
    }

    /// Which of `models` of `tone` are in its folder, whose record learns their architecture.
    fn present(&self, tone: &Tone, models: &[Model]) -> Vec<bool> {
        let on_disk = ToneFolder::find(self.root(Files::of(tone)), tone.id)
            .map(|mut folder| {
                if let Err(error) = folder.learn(models) {
                    app_log::write(
                        LogKind::Error,
                        &format!("TONE3000: {}: {error}", folder.path.display()),
                    );
                }
                folder.present()
            })
            .unwrap_or_default();
        models.iter().map(|m| on_disk.contains(&m.id)).collect()
    }

    /// The models' rows and boxes: what `checked` says, otherwise what is missing.
    fn fill(&self, opened: &Opened, checked: Option<Vec<bool>>) {
        let checked = checked.unwrap_or_else(|| opened.present.iter().map(|p| !p).collect());
        let rows: Vec<(String, bool)> = opened
            .models
            .iter()
            .zip(&opened.present)
            .zip(checked)
            .map(|((model, present), checked)| (model.row(*present), checked))
            .collect();
        self.view.models.set_rows(&rows);
    }

    fn show_button(&self) {
        self.button_behind.set(false);
        if let Some(opened) = self.opened.borrow().as_ref() {
            relabel(
                &self.controls.actions.download.button,
                &button_text(
                    opened.tone.title.as_deref(),
                    Files::of(&opened.tone),
                    &self.view.checked(),
                    &opened.present,
                ),
            );
        } else {
            let state = self.browse.borrow();
            self.controls
                .show_actions(state.selected(&self.controls.tones.list));
        }
    }

    /// The button's text after a download. A screen reader says the new name of the control that
    /// has the focus, which would come before what the download gave: the button, focused, keeps
    /// its text until the focus leaves it (`poll`) or it is pressed again (`start`).
    fn show_button_once_left(&self) {
        if self.controls.actions.download.button.has_focus() {
            self.button_behind.set(true);
        } else {
            self.show_button();
        }
    }

    fn show_opened(&self, tone: Tone, architecture: Architecture, models: Vec<Model>) {
        let present = self.present(&tone, &models);
        let opened = Opened {
            tone,
            architecture,
            models,
            present,
        };
        self.view.models.clear();
        self.fill(&opened, None);
        self.controls.show_opened(&opened.tone, opened.architecture);
        *self.opened.borrow_mut() = Some(opened);
        self.show_button();
        self.show_favorite();
        self.view.shown.show(true);
        self.controls.actions.progress.set_label("");
        self.controls.panel.layout();
        self.follow_escape();
        self.view.models.control().set_focus();
    }

    /// The help of the opened tone's control that has the focus, if one has it.
    pub(super) fn help(&self) -> Option<String> {
        self.view.shown.help()
    }

    pub(super) fn favorite_button(&self) -> Button {
        self.view.favorite
    }

    /// The tone opened: its identifier, and whether it is in the favorites.
    pub(super) fn opened_favorite(&self) -> Option<(u64, bool)> {
        let list = {
            let state = self.browse.borrow();
            state
                .listing
                .as_ref()
                .map_or(state.choices.list, |listing| listing.query.choices.list)
        };
        let opened = self.opened.borrow();
        let tone = &opened.as_ref()?.tone;
        Some((tone.id, tone.is_favorite_in(list)))
    }

    /// The tone `id` added to the favorites or removed from them: the button follows if it is
    /// the tone opened.
    pub(super) fn set_favorite(&self, id: u64, favorite: bool) {
        if let Some(opened) = self.opened.borrow_mut().as_mut()
            && opened.tone.id == id
        {
            opened.tone.favorite = Some(favorite);
        }
        self.show_favorite();
    }

    fn show_favorite(&self) {
        if let Some((_, favorite)) = self.opened_favorite() {
            let label = favorite_button_text(favorite);
            if self.view.favorite.get_label() != label {
                self.view.favorite.set_label(&label);
            }
        }
    }

    /// Back to the tones, on the tone that was opened.
    fn back(&self) {
        *self.opened.borrow_mut() = None;
        self.view.shown.show(false);
        self.controls.show_browsing(true);
        self.controls.panel.layout();
        self.follow_escape();
        self.controls.tones.list.set_focus();
        self.controls.show_selected(&self.browse.borrow());
        self.show_button();
    }

    /// Cancels the download under way, or leaves the tone opened: whether there was one.
    fn escape(&self) -> bool {
        let listing = match self.running.borrow().as_ref() {
            Some(Running::Files { cancel, .. }) => {
                cancel.store(true, Ordering::SeqCst);
                return true;
            }
            Some(Running::Listing { files, .. }) => Some(*files),
            None => None,
        };
        if let Some(files) = listing {
            self.cancel_listing(files);
            return true;
        }
        let opened = self.opened.borrow().is_some();
        if opened {
            self.back();
        }
        opened
    }

    /// Cancelled before its first file: the models asked for are dropped when they come.
    fn cancel_listing(&self, files: Files) {
        *self.running.borrow_mut() = None;
        self.follow_escape();
        let result = Ok(Summary::cancelled_at_once(files));
        log(&result);
        (self.on)(&Outcome::Downloaded(result));
    }

    /// The folder tones of `files` are downloaded into.
    fn root(&self, files: Files) -> &std::path::Path {
        match files {
            Files::Models => &self.folders.models,
            Files::ImpulseResponses => &self.folders.impulse_responses,
        }
    }

    /// What is on the disk, read again: the rows of the tones and of the opened tone.
    pub(super) fn refresh_disk(&self) {
        self.refresh_rows(None);
    }

    /// The boxes of the tone opened after a download cancelled, of which `came` did come: as the user
    /// set them, but for those.
    fn boxes_without(&self, came: &[u64]) -> Option<Vec<bool>> {
        let opened = self.opened.borrow();
        let models = &opened.as_ref()?.models;
        let boxes = self.view.checked().into_iter().zip(models);
        Some(
            boxes
                .map(|(checked, model)| checked && !came.contains(&model.id))
                .collect(),
        )
    }

    /// [`Downloader::refresh_disk`], the opened tone's boxes as `checked` says.
    fn refresh_rows(&self, checked: Option<Vec<bool>>) {
        let found = on_disk_in(&self.folders);
        {
            let mut state = self.browse.borrow_mut();
            state.on_disk = found;
            if let Some(listing) = &state.listing {
                let architecture = listing.query.choices.architecture;
                for (i, tone) in listing.tones.iter().enumerate() {
                    let text = row(tone, architecture, &state.on_disk);
                    if self.controls.tones.list.get_string(i as u32).as_deref() != Some(&text) {
                        self.controls.tones.list.set_string(i as u32, &text);
                    }
                }
            }
        }
        let mut opened = self.opened.borrow_mut();
        if let Some(opened) = opened.as_mut() {
            opened.present = self.present(&opened.tone, &opened.models);
            self.fill(opened, checked);
        }
        drop(opened);
        self.show_button_once_left();
    }

    /// The download button: what is checked of the tone opened, or the tone selected in the list.
    fn start(&self) {
        if self.running.borrow().is_some() {
            return;
        }
        if self.button_behind.get() {
            self.show_button();
        }
        if self.browse.borrow().session.is_none() {
            (self.on)(&Outcome::NoSession);
        } else if self.opened.borrow().is_some() {
            self.start_opened();
        } else {
            self.start_selected();
        }
    }

    /// Asks whether files already on the disk are replaced. No is the default.
    fn agreed_to_replace(&self, files: Files) -> bool {
        agreed(
            &self.dialog,
            &replace_question(files),
            "replace what is downloaded",
        )
    }

    /// The tone selected in the list: asks for its models, once the user agreed if all of them are
    /// there.
    fn start_selected(&self) {
        let Some((tone, architecture, stock)) = self.selected() else {
            return (self.on)(&Outcome::Refused(texts::no_tone_text()));
        };
        let replace = stock == Stock::All;
        if replace && !self.agreed_to_replace(Files::of(&tone)) {
            return;
        }
        // The selection may have moved behind the question.
        self.list_models(tone, architecture, Purpose::Keep { replace });
    }

    /// Asks for the models of `tone`, chosen in the list.
    fn list_models(&self, tone: Tone, architecture: Architecture, purpose: Purpose) {
        let files = Files::of(&tone);
        if let Some(number) = self.ask_models(tone, architecture, Message::Wanted) {
            *self.running.borrow_mut() = Some(Running::Listing {
                number,
                files,
                purpose,
            });
            self.follow_escape();
        }
    }

    /// The buttons that load: the model selected of the tone opened, or the first of the tone
    /// selected in the list.
    fn load(&self, place: Place) {
        if self.running.borrow().is_some() {
            return;
        }
        if self.browse.borrow().session.is_none() {
            return (self.on)(&Outcome::NoSession);
        }
        let Some(target) = self.target() else {
            return (self.on)(&Outcome::Refused(texts::no_tone_text()));
        };
        let Target {
            tone,
            architecture,
            model,
        } = target;
        if let Some(reason) = self.chain.hindrance(Files::of(&tone), place) {
            return (self.on)(&Outcome::Refused(reason));
        }
        let models = self
            .opened
            .borrow()
            .as_ref()
            .map(|opened| opened.models.clone());
        match models {
            Some(models) => self.load_model(place, tone, models, model.map(|model| model.id)),
            None => self.list_models(tone, architecture, Purpose::Load(place)),
        }
    }

    /// An Enter pressed in a menu of the tones: its release is not for them.
    #[cfg(not(target_os = "macos"))]
    pub(super) fn enter_taken(&self) {
        self.enter_elsewhere.set(true);
    }

    pub(super) fn is_running(&self) -> bool {
        self.running.borrow().is_some()
    }

    /// The folder of `tone`, if it is on the disk.
    pub(super) fn folder_of(&self, tone: &Tone) -> Option<std::path::PathBuf> {
        ToneFolder::find(self.root(Files::of(tone)), tone.id).map(|folder| folder.path)
    }

    /// What the buttons act on now.
    pub(super) fn target(&self) -> Option<Target> {
        if let Some(opened) = self.opened.borrow().as_ref() {
            let focused = self.view.models.focused();
            return Some(Target {
                tone: opened.tone.clone(),
                architecture: opened.architecture,
                model: focused.and_then(|at| opened.models.get(at)).cloned(),
            });
        }
        let (tone, architecture, _) = self.selected()?;
        Some(Target {
            tone,
            architecture,
            model: None,
        })
    }

    /// The folder the files of `tone` are downloaded into.
    pub(super) fn root_of(&self, tone: &Tone) -> std::path::PathBuf {
        self.root(Files::of(tone)).to_path_buf()
    }

    /// Loads the model `model` of `tone`, of `models`: from the disk, or once what is missing of the
    /// tone is downloaded, that model first.
    fn load_model(&self, place: Place, tone: Tone, models: Vec<Model>, model: Option<u64>) {
        let files = Files::of(&tone);
        let Some(model) = model else {
            return (self.on)(&Outcome::Refused(nothing_to_download_text(files)));
        };
        let load = Load {
            place,
            files,
            tone: tone.id,
            model,
        };
        let present = self.present(&tone, &models);
        if self.close_on(load) {
            return;
        }
        let mut missing = missing(&models, &present);
        missing.sort_by_key(|missing| missing.id != model);
        self.download(tone, missing, Some(load));
    }

    /// Closes the dialog on the file of `load`, or says why it cannot be loaded: whether the file is
    /// on the disk.
    fn close_on(&self, load: Load) -> bool {
        let Some(path) = ToneFolder::find(self.root(load.files), load.tone)
            .and_then(|folder| folder.file_of(load.model))
        else {
            return false;
        };
        match read(load.files, &path) {
            Ok(file) => {
                *self.chosen.borrow_mut() = Some(Chosen {
                    place: load.place,
                    file,
                });
                self.dialog.end_modal(ID_OK);
            }
            Err(reason) => (self.on)(&Outcome::Refused(texts::unreadable_text(
                &path.file_name().unwrap_or_default().to_string_lossy(),
                &reason,
            ))),
        }
        true
    }

    /// The file to load, once the dialog is closed.
    pub(super) fn chosen(&self) -> Option<Chosen> {
        self.chosen.borrow_mut().take()
    }

    /// The models of the tone selected in the list, for what they were asked for. To keep them, those
    /// missing are downloaded, or all of them when they replace those there.
    fn wanted(&self, listed: Listed) {
        let Listed {
            number: given,
            tone,
            result,
            ..
        } = listed;
        let purpose = match self.running.borrow().as_ref() {
            Some(Running::Listing {
                number, purpose, ..
            }) if *number == given => *purpose,
            _ => return,
        };
        *self.running.borrow_mut() = None;
        self.follow_escape();
        let models = match result {
            Ok(models) => models,
            Err(Error::SessionEnded) => return self.end(),
            Err(error) => return (self.on)(&Outcome::Failed(error)),
        };
        let files = Files::of(&tone);
        if models.is_empty() {
            return (self.on)(&Outcome::Refused(nothing_to_download_text(files)));
        }
        let replace = match purpose {
            Purpose::Keep { replace } => replace,
            Purpose::Load(place) => {
                let first = models.first().map(|model| model.id);
                return self.load_model(place, tone, models, first);
            }
        };
        let present = self.present(&tone, &models);
        // A record of version 1 says which models it holds only now.
        if present.iter().all(|p| *p) && !replace && !self.agreed_to_replace(files) {
            self.refresh_disk();
            return;
        }
        let missing = missing(&models, &present);
        let chosen = if replace || missing.is_empty() {
            models
        } else {
            missing
        };
        self.download(tone, chosen, None);
    }

    /// What is checked of the tone opened, once the user agreed to replace what is there.
    fn start_opened(&self) {
        let (tone, chosen, replaces) = {
            let opened = self.opened.borrow();
            let Some(opened) = opened.as_ref() else {
                return;
            };
            let checked = self.view.checked();
            let replaces = checked.iter().zip(&opened.present).any(|(c, p)| *c && *p);
            let chosen: Vec<Model> = opened
                .models
                .iter()
                .zip(checked)
                .filter(|(_, c)| *c)
                .map(|(m, _)| m.clone())
                .collect();
            (opened.tone.clone(), chosen, replaces)
        };
        if chosen.is_empty() || (replaces && !self.agreed_to_replace(Files::of(&tone))) {
            return;
        }
        self.download(tone, chosen, None);
    }

    /// Downloads `chosen`, models of `tone`, into the folder of the tone's files, then loads the one
    /// `then` names.
    fn download(&self, tone: Tone, chosen: Vec<Model>, then: Option<Load>) {
        let root = self.root(Files::of(&tone)).to_path_buf();
        let Some(session) = self.browse.borrow().session.clone() else {
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        *self.running.borrow_mut() = Some(Running::Files {
            cancel: cancel.clone(),
            then,
            models: chosen.iter().map(|model| model.id).collect(),
        });
        self.follow_escape();
        self.controls.actions.progress.set_label("");
        self.controls.actions.progress.show(true);
        self.controls.panel.layout();
        let (base, sender) = (self.base.clone(), self.sender.clone());
        let loudness = self.loudness.clone();
        let files = Files::of(&tone);
        std::thread::spawn(move || {
            let mut finish = Finish {
                sender: sender.clone(),
                result: None,
            };
            finish.result = Some(Service::new(&base).download(
                &session,
                &root,
                &tone,
                &chosen,
                &cancel,
                |step| match step {
                    Step::Started(n, total) => {
                        let _ = sender.send(Message::Progress(files, n, total));
                    }
                    Step::Finished(path) => {
                        if files == Files::Models {
                            loudness.measure_file(path);
                        }
                    }
                },
            ));
        });
    }

    /// The service refused the session: back to the tones, signed out.
    pub(super) fn end(&self) {
        if self.opened.borrow().is_some() {
            self.back();
        }
        session_ended(&self.controls, &self.browse, &*self.on);
    }

    /// The workers' results, read by the dialog's timer.
    pub(super) fn poll(&self) {
        if self.button_behind.get() && !self.controls.actions.download.button.has_focus() {
            self.show_button();
        }
        while let Ok(message) = self.receiver.try_recv() {
            match message {
                Message::Models(listed) => {
                    let Listed {
                        number,
                        tone,
                        architecture,
                        result,
                    } = *listed;
                    if number != self.opening.get() || self.opened.borrow().is_some() {
                        continue;
                    }
                    match result {
                        Ok(models) => self.show_opened(tone, architecture, models),
                        Err(Error::SessionEnded) => self.end(),
                        Err(error) => (self.on)(&Outcome::Failed(error)),
                    }
                }
                Message::Wanted(listed) => self.wanted(*listed),
                Message::Progress(files, n, total) => {
                    self.controls
                        .actions
                        .progress
                        .set_label(&progress_text(files, n, total));
                }
                Message::Done(result) => {
                    let (then, models) = match self.running.borrow_mut().take() {
                        Some(Running::Files { then, models, .. }) => (then, models),
                        _ => (None, Vec::new()),
                    };
                    self.follow_escape();
                    let mut cancelled = false;
                    let ended = match &*result {
                        Ok(summary) => {
                            cancelled = summary.cancelled;
                            self.controls.actions.progress.set_label(&summary.text());
                            if summary.done > 0 {
                                // The account's downloads hold one more tone, maybe.
                                self.browse.borrow_mut().tabs.forget(List::Downloaded);
                            }
                            let boxes = cancelled
                                .then(|| self.boxes_without(&summary.came(&models)))
                                .flatten();
                            self.refresh_rows(boxes);
                            summary.ended
                        }
                        Err(error) => {
                            self.controls.actions.progress.set_label(&error.text());
                            false
                        }
                    };
                    (self.on)(&Outcome::Downloaded(*result));
                    if ended {
                        self.end();
                    } else if let Some(load) = then.filter(|_| !cancelled)
                        && self.close_on(load)
                    {
                        return;
                    }
                }
            }
        }
    }

    /// The dialog closes: a download under way stops, its file under way deleted; its worker
    /// still logs its end and keeps a session it refreshed.
    pub(super) fn abandon(&self) {
        if let Some(Running::Files { cancel, .. }) = self.running.borrow().as_ref() {
            cancel.store(true, Ordering::SeqCst);
        }
    }
}
