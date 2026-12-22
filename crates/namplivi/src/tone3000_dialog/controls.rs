//! The dialog's controls, made zone by zone in reading order: the session's line, the sign-in, the
//! tabs and the filters, the tones with the sheet of the selected one, what acts on it, and the foot. Windows read, and Tab
//! goes, in the order the controls are made.
//!
//! A zone makes its controls, places them, and knows what shows and hides them, whether one has
//! the focus, and the help of each: a control added to a zone is written in that zone alone.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use namplivi_core::log::LogKind;
use namplivi_core::text::{fill, t};
use namplivi_core::tone3000::download::{Files, Stock};
use namplivi_core::tone3000::tones::{Architecture, Choices, Field, List, Tone, TonePage};
use namplivi_core::tone3000::{ACTIVATE, DeviceCode, SITE};
use wxdragon::prelude::*;

use super::check_list::CheckList;
use super::download::ModelsView;
use super::listing::Browse;
use super::tabs::TabStrip;
use super::texts::{self, Labels, signed_in_text};
use super::{ChainSide, Place};
use crate::app_log;
use crate::platform;
use crate::read_only_field::read_only_field;

/// Controls shown and hidden together, in the order they are added, each but the captions with
/// its own help.
#[derive(Default)]
pub(super) struct Group(Vec<Member>);

struct Member {
    window: Box<dyn WxWidget>,
    help: Option<fn() -> String>,
    /// Binds what hears each key pressed on it; none for a caption, or a list that hears its keys
    /// itself.
    keys: Option<Box<dyn Fn(Pressed)>>,
}

/// What hears a key pressed.
pub(super) type Pressed = Rc<dyn Fn(WindowEventData)>;

impl Group {
    pub(super) fn caption(&mut self, caption: StaticText) {
        self.0.push(Member {
            window: Box::new(caption),
            help: None,
            keys: None,
        });
    }

    pub(super) fn control(
        &mut self,
        control: impl WxWidget + WindowEvents + Copy + 'static,
        help: fn() -> String,
    ) {
        self.0.push(Member {
            window: Box::new(control),
            help: Some(help),
            keys: Some(Box::new(move |pressed| {
                control.on_key_down(move |event| pressed(event));
            })),
        });
    }

    /// A list of check boxes, whose keys `CheckList::bind` hears.
    pub(super) fn check_list(&mut self, list: &CheckList, help: fn() -> String) {
        self.0.push(Member {
            window: Box::new(list.control()),
            help: Some(help),
            keys: None,
        });
    }

    /// `pressed` hears each key of these controls.
    pub(super) fn on_key_down(&self, pressed: &Pressed) {
        for keys in self.0.iter().filter_map(|member| member.keys.as_ref()) {
            keys(pressed.clone());
        }
    }

    pub(super) fn show(&self, shown: bool) {
        for member in &self.0 {
            member.window.show(shown);
        }
    }

    pub(super) fn has_focus(&self) -> bool {
        self.0.iter().any(|member| member.window.has_focus())
    }

    /// The help of the control that has the focus, if it is one of these.
    pub(super) fn help(&self) -> Option<String> {
        self.0
            .iter()
            .find(|member| member.window.has_focus())
            .and_then(|member| member.help.map(|help| help()))
    }
}

fn caption(panel: &Panel, text: &str) -> StaticText {
    StaticText::builder(panel).with_label(text).build()
}

/// The least size of a list or a text that scrolls: several rows, whatever the others take. A list
/// lower than a row does not show the one selected, and a screen reader then gets the list in place
/// of the tone.
pub(super) const SCROLLED_MIN: Size = Size {
    width: 150,
    height: 80,
};

/// The flags of a control that takes the dialog's width.
fn grow() -> SizerFlag {
    SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom
}

/// The two ways to sign in, then the code once there is one, with its buttons.
pub(super) struct SignInZone {
    pub(super) sign_in: Button,
    pub(super) with_code: Button,
    pub(super) code: TextCtrl,
    pub(super) copy_code: Button,
    pub(super) open_page: Button,
    ways: Group,
    code_controls: Group,
}

impl SignInZone {
    fn new(panel: &Panel, labels: &Labels, sizer: &BoxSizer) -> SignInZone {
        let button = |text: &str| Button::builder(panel).with_label(text).build();
        let mut ways = Group::default();
        let sign_in = button(&labels.sign_in);
        ways.control(sign_in, texts::sign_in_help);
        let with_code = button(&labels.with_code);
        ways.control(with_code, texts::with_code_help);
        let mut code_controls = Group::default();
        let code_caption = caption(panel, &labels.code);
        code_controls.caption(code_caption);
        let code = read_only_field(panel, &labels.code);
        code_controls.control(code, texts::code_help);
        let copy_code = button(&labels.copy_code);
        code_controls.control(copy_code, texts::copy_code_help);
        let open_page = button(&labels.open_page);
        code_controls.control(open_page, texts::open_page_help);

        let buttons = BoxSizer::builder(Orientation::Horizontal).build();
        buttons.add(&sign_in, 0, SizerFlag::All, 4);
        buttons.add(&with_code, 0, SizerFlag::All, 4);
        sizer.add_sizer(&buttons, 0, SizerFlag::All, 4);
        sizer.add(&code_caption, 0, SizerFlag::All, 8);
        sizer.add(&code, 0, grow(), 8);
        let code_buttons = BoxSizer::builder(Orientation::Horizontal).build();
        code_buttons.add(&copy_code, 0, SizerFlag::All, 4);
        code_buttons.add(&open_page, 0, SizerFlag::All, 4);
        sizer.add_sizer(&code_buttons, 0, SizerFlag::All, 4);
        SignInZone {
            sign_in,
            with_code,
            code,
            copy_code,
            open_page,
            ways,
            code_controls,
        }
    }

    fn has_focus(&self) -> bool {
        self.ways.has_focus() || self.code_controls.has_focus()
    }

    fn help(&self) -> Option<String> {
        self.ways.help().or_else(|| self.code_controls.help())
    }

    pub(super) fn hide_code(&self) {
        self.code_controls.show(false);
        self.code.set_value("");
    }

    /// Puts the code shown in the clipboard: whether the clipboard took it.
    pub(super) fn copy_code(&self) -> bool {
        let copied = Clipboard::get().set_text(&self.code.get_value());
        if !copied {
            app_log::write(LogKind::Error, "TONE3000: the clipboard refused the code");
        }
        copied
    }
}

/// What chooses the tones shown: the tabs, a list each, then the type, the gears, the architecture,
/// the filter and the search's order, each beside its caption, then the verified creators and the calibrated
/// models alone.
pub(super) struct FiltersZone {
    panel: Panel,
    pub(super) tabs: TabStrip,
    kind: Choice,
    pub(super) gears: CheckList,
    architecture: Choice,
    filter_caption: StaticText,
    pub(super) filter: TextCtrl,
    sort: Choice,
    pub(super) verified: CheckBox,
    pub(super) calibrated: CheckBox,
    all: Group,
}

impl FiltersZone {
    fn new(panel: &Panel, labels: &Labels, choices: &Choices, sizer: &BoxSizer) -> FiltersZone {
        let filled = |labels: Vec<String>, selected: usize| {
            let choice = Choice::builder(panel).build();
            for label in &labels {
                choice.append(label);
            }
            choice.set_selection(selected as u32);
            choice
        };
        let grid = FlexGridSizer::builder(0, 4)
            .with_gap(Size::new(8, 4))
            .build();
        grid.add_growable_col(1, 1);
        grid.add_growable_col(3, 1);
        let centred = SizerFlag::AlignCenterVertical;
        let mut all = Group::default();

        let tabs_caption = caption(panel, &labels.list);
        let tabs = TabStrip::new(panel, labels, choices.list);
        all.caption(tabs_caption);
        all.control(tabs.control(), TabStrip::help);
        sizer.add(&tabs_caption, 0, SizerFlag::Left | SizerFlag::Right, 8);
        sizer.add(&tabs.control(), 0, grow(), 8);

        let kind_caption = caption(panel, &labels.kind);
        let kind = filled(Choices::labels(Field::Kind), choices.kind.index());
        place(
            &grid,
            &mut all,
            kind_caption,
            centred,
            kind,
            texts::kind_help,
        );

        let gears_caption = caption(panel, &labels.gears);
        let gears = CheckList::new(panel);
        #[cfg(target_os = "macos")]
        gears.set_label(&namplivi_core::text::plain(&labels.gears));
        gears.set_rows(&choices.gears.rows());
        gears.control().set_min_size(SCROLLED_MIN);
        grid.add(&gears_caption, 0, SizerFlag::Top, 0);
        grid.add(&gears.control(), 0, SizerFlag::Expand, 0);
        all.caption(gears_caption);
        all.check_list(&gears, texts::gears_help);

        let architecture_caption = caption(panel, &labels.architecture);
        let architecture = filled(
            Choices::labels(Field::Architecture),
            choices.architecture.index(),
        );
        place(
            &grid,
            &mut all,
            architecture_caption,
            centred,
            architecture,
            texts::architecture_help,
        );

        let filter_caption = caption(panel, &labels.filter);
        let filter = TextCtrl::builder(panel)
            .with_style(TextCtrlStyle::ProcessEnter)
            .build();
        place(
            &grid,
            &mut all,
            filter_caption,
            centred,
            filter,
            texts::filter_help,
        );

        let sort_caption = caption(panel, &labels.sort);
        let sort = filled(Choices::labels(Field::Sort), choices.sort.index());
        place(
            &grid,
            &mut all,
            sort_caption,
            centred,
            sort,
            texts::sort_help,
        );

        sizer.add_sizer(&grid, 0, SizerFlag::All | SizerFlag::Expand, 8);
        let boxes = BoxSizer::builder(Orientation::Horizontal).build();
        let mut check_box = |label: &str, checked: bool, help: fn() -> String| {
            let made = CheckBox::builder(panel)
                .with_label(label)
                .with_value(checked)
                .build();
            all.control(made, help);
            boxes.add(&made, 0, SizerFlag::Left | SizerFlag::Right, 8);
            made
        };
        let verified = check_box(&labels.verified, choices.verified, texts::verified_help);
        let calibrated = check_box(
            &labels.calibrated,
            choices.calibrated,
            texts::calibrated_help,
        );
        sizer.add_sizer(&boxes, 0, SizerFlag::Bottom, 8);
        FiltersZone {
            panel: *panel,
            tabs,
            kind,
            gears,
            architecture,
            filter_caption,
            filter,
            sort,
            verified,
            calibrated,
            all,
        }
    }

    pub(super) fn list_of(&self, field: Field) -> Choice {
        match field {
            Field::Kind => self.kind,
            Field::Architecture => self.architecture,
            Field::Sort => self.sort,
        }
    }

    /// The filter is offered only for a list the service filters by text, and is the search's
    /// text for the search; the order and the calibrated models are offered for the search alone.
    /// A control that has the focus and is not offered any more leaves it to the tabs.
    pub(super) fn offer(&self, choices: &Choices) {
        let (list, calibrated) = (choices.list, choices.offers_calibrated());
        let loses_the_focus = (!list.filters_text() && self.filter.has_focus())
            || (!list.sorts() && self.sort.has_focus())
            || (!calibrated && self.calibrated.has_focus());
        if loses_the_focus {
            self.tabs.take_the_focus();
        }
        self.filter.enable(list.filters_text());
        let labels = Labels::new();
        let caption = if list == List::Search {
            &labels.search
        } else {
            &labels.filter
        };
        if self.filter_caption.get_label() != *caption {
            self.filter_caption.set_label(caption);
            self.panel.layout();
        }
        self.sort.enable(list.sorts());
        self.calibrated.enable(calibrated);
    }
}

/// Adds a filter to its zone: its caption, set against it by `aligned`, the control and its help.
fn place<W: WxWidget + WindowEvents + Copy + 'static>(
    grid: &FlexGridSizer,
    zone: &mut Group,
    caption: StaticText,
    aligned: SizerFlag,
    control: W,
    help: fn() -> String,
) {
    grid.add(&caption, 0, aligned, 0);
    grid.add(&control, 0, SizerFlag::Expand, 0);
    zone.caption(caption);
    zone.control(control, help);
}

/// A button that acts on some tones alone. It is unavailable for the others, but not while it has the
/// focus, which a disabled control loses: it then says why it does nothing.
pub(super) struct Offered {
    pub(super) button: Button,
    available: Cell<bool>,
}

impl Offered {
    fn new(panel: &Panel, label: &str) -> Offered {
        let button = Button::builder(panel).with_label(label).build();
        button.enable(false);
        Offered {
            button,
            available: Cell::new(false),
        }
    }

    fn offer(&self, available: bool) {
        self.available.set(available);
        self.settle();
    }

    /// Follows the focus, read by the dialog's timer: left, the button is unavailable at last.
    fn settle(&self) {
        let enabled = self.available.get() || self.button.has_focus();
        if self.button.is_enabled() != enabled {
            self.button.enable(enabled);
        }
    }
}

/// What acts on the tone selected, or on the one opened: its buttons download it, play it and load it
/// into the chain.
pub(super) struct ActionsZone {
    chain: Rc<dyn ChainSide>,
    pub(super) download: Offered,
    pub(super) listen: Offered,
    pub(super) load: Offered,
    pub(super) add: Offered,
    /// Shown only once a download runs.
    pub(super) progress: StaticText,
    buttons: Group,
}

impl ActionsZone {
    fn new(panel: &Panel, sizer: &BoxSizer, chain: Rc<dyn ChainSide>) -> ActionsZone {
        let mut buttons = Group::default();
        let download = Offered::new(panel, &Stock::Nothing.button_text(Files::Models));
        buttons.control(download.button, texts::download_help);
        let listen = Offered::new(panel, &texts::listen_text(false));
        buttons.control(listen.button, texts::listen_help);
        let load = Offered::new(panel, &texts::load_text());
        buttons.control(load.button, texts::load_help);
        let add = Offered::new(panel, &texts::add_text());
        buttons.control(add.button, texts::add_help);
        let progress = caption(panel, "");

        let row = BoxSizer::builder(Orientation::Horizontal).build();
        for button in [&download, &listen, &load, &add] {
            row.add(&button.button, 0, SizerFlag::All, 4);
        }
        sizer.add_sizer(&row, 0, SizerFlag::All, 4);
        sizer.add(&progress, 0, SizerFlag::All | SizerFlag::Expand, 8);
        ActionsZone {
            chain,
            download,
            listen,
            load,
            add,
            progress,
            buttons,
        }
    }

    /// The buttons alone: the progress waits for a download.
    fn show(&self, shown: bool) {
        self.buttons.show(shown);
        self.progress.show(false);
    }

    /// Offers the buttons for a tone of `files`, or for none.
    fn offer(&self, files: Option<Files>) {
        let takes = |place| files.is_some_and(|files| self.chain.hindrance(files, place).is_none());
        self.download.offer(files.is_some());
        self.listen
            .offer(takes(Place::SelectedBlock) || takes(Place::NewBlock));
        self.load.offer(takes(Place::SelectedBlock));
        self.add.offer(takes(Place::NewBlock));
    }
}

/// Sets the label of `button` if it changes: the screen reader says the one set on a button that
/// has the focus.
pub(super) fn relabel(button: &Button, label: &str) {
    if button.get_label() != label {
        button.set_label(label);
        // As wide as its new text.
        if let Some(panel) = button.get_parent() {
            panel.layout();
        }
    }
}

/// The tones of the list, the sheet of the selected one and what opens its page on the site, which
/// both stay with a tone open.
pub(super) struct TonesZone {
    pub(super) list: ListBox,
    sheet: TextCtrl,
    pub(super) open_on_site: Offered,
    /// The page that button opens.
    page: RefCell<Option<TonePage>>,
    /// What the sheet says first: how the tone heard plays.
    note: RefCell<Option<String>>,
    tones: Group,
    sheet_controls: Group,
}

impl TonesZone {
    /// Made with the controls of an opened tone, which stand around the sheet.
    fn new(
        panel: &Panel,
        labels: &Labels,
        sizer: &BoxSizer,
        chain: Rc<dyn ChainSide>,
    ) -> (TonesZone, ModelsView, ActionsZone) {
        let mut tones = Group::default();
        let tones_caption = caption(panel, &labels.tones);
        tones.caption(tones_caption);
        let list = ListBox::builder(panel).build();
        crate::file_browser::keep_chords_from_selecting(&list);
        tones.control(list, texts::tones_help);
        let mut sheet_controls = Group::default();
        let (models_view, (sheet_caption, sheet, open_on_site)) =
            ModelsView::new(panel, labels, || {
                let sheet_caption = caption(panel, &labels.sheet);
                sheet_controls.caption(sheet_caption);
                let sheet = TextCtrl::builder(panel)
                    .with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly)
                    .build();
                sheet_controls.control(sheet, texts::sheet_help);
                let open_on_site = Offered::new(panel, &texts::open_on_site());
                sheet_controls.control(open_on_site.button, texts::open_on_site_help);
                (sheet_caption, sheet, open_on_site)
            });

        list.set_min_size(SCROLLED_MIN);
        sheet.set_min_size(SCROLLED_MIN);
        sizer.add(&tones_caption, 0, SizerFlag::Left | SizerFlag::Right, 8);
        sizer.add(&list, 1, grow(), 8);
        models_view.add_models_to(sizer);
        sizer.add(&sheet_caption, 0, SizerFlag::Left | SizerFlag::Right, 8);
        sizer.add(&sheet, 1, grow(), 8);
        sizer.add(
            &open_on_site.button,
            0,
            SizerFlag::Left | SizerFlag::Right,
            8,
        );
        models_view.add_favorite_to(sizer);
        let actions = ActionsZone::new(panel, sizer, chain);
        let zone = TonesZone {
            list,
            sheet,
            open_on_site,
            page: RefCell::new(None),
            note: RefCell::new(None),
            tones,
            sheet_controls,
        };
        (zone, models_view, actions)
    }

    fn show(&self, shown: bool) {
        self.tones.show(shown);
        self.sheet_controls.show(shown);
    }

    fn has_focus(&self) -> bool {
        self.tones.has_focus() || self.sheet_controls.has_focus()
    }

    fn help(&self) -> Option<String> {
        self.tones.help().or_else(|| self.sheet_controls.help())
    }

    /// The selected tone's sheet, or nothing without one.
    fn show_sheet(&self, selected: Option<(&Tone, Architecture)>) {
        let text = selected
            .map(|(tone, architecture)| {
                let sheet = tone.sheet(architecture);
                match self.note.borrow().as_deref() {
                    Some(note) => [note, &sheet].join("\n"),
                    None => sheet,
                }
            })
            .unwrap_or_default();
        self.sheet.set_value(&text.replace('\n', "\r\n"));
        let page = selected.and_then(|(tone, _)| tone.page.clone());
        self.open_on_site.offer(page.is_some());
        *self.page.borrow_mut() = page;
    }

    /// Opens the page of the tone: whether it has one.
    pub(super) fn open_the_page(&self) -> bool {
        let page = self.page.borrow();
        if let Some(page) = page.as_ref()
            && !platform::open_in_browser(page.address())
        {
            app_log::write(LogKind::Error, "browser refused the page of a tone");
        }
        page.is_some()
    }
}

/// wxWidgets draws its link itself on a Mac, where the accessibility API then knows nothing of it:
/// a button shown and read as a link stands there.
#[cfg(target_os = "macos")]
type Link = Button;
#[cfg(not(target_os = "macos"))]
type Link = HyperlinkCtrl;

/// The link to [`SITE`], opened by [`platform::open_in_browser`].
fn site_link(panel: &Panel) -> Link {
    let label = t("Powered by TONE3000");
    let open = || {
        if !platform::open_in_browser(SITE) {
            app_log::write(LogKind::Error, &format!("browser refused {SITE}"));
        }
    };
    #[cfg(target_os = "macos")]
    {
        let link = Button::builder(panel).with_label(&label).build();
        platform::show_as_a_link(link.get_handle());
        link.on_click(move |_| open());
        link
    }
    #[cfg(not(target_os = "macos"))]
    {
        let link = HyperlinkCtrl::builder(panel)
            .with_label(&label)
            .with_url(SITE)
            .build();
        // Not skipped: wxWidgets would otherwise open the page itself, past `--fake-browser`.
        link.bind_internal(EventType::COMMAND_HYPERLINK, move |event| {
            event.skip(false);
            open();
        });
        link
    }
}

/// The mention TONE3000's terms ask for, and Close: always shown.
pub(super) struct FooterZone {
    close: Button,
    /// The link alone has a help of its own.
    helped: Group,
}

impl FooterZone {
    fn new(dialog: &Dialog, panel: &Panel, sizer: &BoxSizer) -> FooterZone {
        let powered = site_link(panel);
        let close = Button::builder(panel)
            .with_id(ID_CANCEL)
            .with_label(&t("Close"))
            .build();
        let mut helped = Group::default();
        helped.control(powered, texts::powered_help);
        // Closes the dialog itself: with a tone open, the dialog's Escape is off, and wxWidgets
        // then no longer takes this button for its cancel.
        let dialog = *dialog;
        close.on_click(move |_| dialog.end_modal(ID_CANCEL));

        sizer.add(&powered, 0, SizerFlag::All, 8);
        sizer.add(&close, 0, SizerFlag::AlignRight | SizerFlag::All, 8);
        FooterZone { close, helped }
    }

    /// `pressed` hears each key of the zone's controls.
    fn on_key_down(&self, pressed: &Pressed) {
        self.helped.on_key_down(pressed);
        let pressed = pressed.clone();
        self.close.on_key_down(move |event| pressed(event));
    }
}

pub(super) struct Controls {
    pub(super) panel: Panel,
    /// What the dialog says of the session.
    pub(super) status: StaticText,
    pub(super) sign_in: SignInZone,
    pub(super) filters: FiltersZone,
    pub(super) tones: TonesZone,
    pub(super) actions: ActionsZone,
    footer: FooterZone,
    /// The tone open, if one is: the sheet, its page and the buttons are then its own, whatever the
    /// list behind it does.
    opened: RefCell<Option<(Tone, Architecture)>>,
}

impl Controls {
    /// Makes the dialog's controls in `panel`, and those of an opened tone.
    pub(super) fn new(
        dialog: &Dialog,
        panel: &Panel,
        choices: &Choices,
        chain: Rc<dyn ChainSide>,
    ) -> (Controls, ModelsView) {
        let labels = Labels::new();
        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        let status = caption(panel, "");
        sizer.add(&status, 0, SizerFlag::All | SizerFlag::Expand, 8);
        let sign_in = SignInZone::new(panel, &labels, &sizer);
        let filters = FiltersZone::new(panel, &labels, choices, &sizer);
        let (tones, models_view, actions) = TonesZone::new(panel, &labels, &sizer, chain);
        let footer = FooterZone::new(dialog, panel, &sizer);
        panel.set_sizer(sizer, true);
        let controls = Controls {
            panel: *panel,
            status,
            sign_in,
            filters,
            tones,
            actions,
            footer,
            opened: RefCell::new(None),
        };
        // No tone yet.
        controls.show_actions(None);
        (controls, models_view)
    }

    /// The keys of the tabs that a Mac leaves to the application.
    #[cfg(target_os = "macos")]
    pub(super) fn bind_tab_keys(&self) {
        let (with_code, open_page) = (self.sign_in.with_code, self.sign_in.open_page);
        let close = self.footer.close;
        self.filters.tabs.bind_keys(
            &self.panel,
            move || {
                if open_page.is_shown() {
                    open_page.has_focus()
                } else if with_code.is_shown() {
                    with_code.has_focus()
                } else {
                    close.has_focus()
                }
            },
            self.filters.kind,
        );
    }

    /// The help of the control that has the focus, if it has one of its own.
    pub(super) fn help(&self) -> Option<String> {
        self.sign_in
            .help()
            .or_else(|| self.filters.all.help())
            .or_else(|| self.tones.help())
            .or_else(|| self.actions.buttons.help())
            .or_else(|| self.footer.helped.help())
    }

    /// Signed in: the sign-in controls go, the lists come, the dialog names the account.
    pub(super) fn show_signed_in(&self, account: &str) {
        self.status.set_label(&signed_in_text(account));
        let focus_was_leaving = self.sign_in.has_focus();
        self.sign_in.ways.show(false);
        self.sign_in.hide_code();
        self.show_browsing(true);
        self.panel.layout();
        if focus_was_leaving {
            self.tones.list.set_focus();
        }
    }

    /// Signed out: the sign-in controls come back. A list already shown stays, as it was.
    pub(super) fn show_signed_out(&self, status: &str, keep_list: bool) {
        self.status.set_label(status);
        let focus_was_leaving =
            self.sign_in.code_controls.has_focus() || (!keep_list && self.browsing_has_focus());
        self.sign_in.ways.show(true);
        self.sign_in.hide_code();
        self.show_browsing(keep_list);
        self.panel.layout();
        if focus_was_leaving {
            self.sign_in.with_code.set_focus();
        }
    }

    fn browsing_has_focus(&self) -> bool {
        self.filters.all.has_focus() || self.tones.has_focus() || self.actions.buttons.has_focus()
    }

    /// The filters, the tones, their sheet and what acts on them.
    pub(super) fn show_browsing(&self, shown: bool) {
        self.filters.all.show(shown);
        self.tones.show(shown);
        self.actions.show(shown);
        *self.opened.borrow_mut() = None;
    }

    /// `tone` opened: of the lists, only its sheet and what acts on it stay.
    pub(super) fn show_opened(&self, tone: &Tone, architecture: Architecture) {
        self.show_browsing(false);
        self.tones.sheet_controls.show(true);
        self.actions.show(true);
        self.actions.offer(Some(Files::of(tone)));
        self.tones.show_sheet(Some((tone, architecture)));
        *self.opened.borrow_mut() = Some((tone.clone(), architecture));
    }

    /// No tone: no list, or the search before its text is typed.
    pub(super) fn show_nothing(&self) {
        self.tones.list.clear();
        self.tones.show_sheet(None);
        self.show_actions(None);
    }

    /// What the sheet says first, above what TONE3000 says of the tone selected.
    pub(super) fn note(&self, note: Option<String>, state: &Browse) {
        if *self.tones.note.borrow() == note {
            return;
        }
        *self.tones.note.borrow_mut() = note;
        if let Some((tone, architecture)) = self.opened.borrow().as_ref() {
            return self.tones.show_sheet(Some((tone, *architecture)));
        }
        let selected = state.selected(&self.tones.list);
        self.tones
            .show_sheet(selected.map(|(tone, architecture, _)| (tone, architecture)));
    }

    /// The sheet of the tone selected in the list, and what its buttons do, unless one is open.
    pub(super) fn show_selected(&self, state: &Browse) {
        if self.opened.borrow().is_some() {
            return;
        }
        let selected = state.selected(&self.tones.list);
        self.tones
            .show_sheet(selected.map(|(tone, architecture, _)| (tone, architecture)));
        self.show_actions(selected);
    }

    /// The buttons that do not act and that the focus left are unavailable at last.
    pub(super) fn settle(&self) {
        let actions = &self.actions;
        for button in [
            &self.tones.open_on_site,
            &actions.download,
            &actions.listen,
            &actions.load,
            &actions.add,
        ] {
            button.settle();
        }
    }

    /// The buttons of the tone selected in the list, unless one is open.
    pub(super) fn show_actions(&self, selected: Option<(&Tone, Architecture, Stock)>) {
        if self.opened.borrow().is_some() {
            return;
        }
        let files = selected.map(|(tone, ..)| Files::of(tone));
        let stock = selected.map(|(_, _, stock)| stock).unwrap_or_default();
        relabel(
            &self.actions.download.button,
            &stock.button_text(files.unwrap_or(Files::Models)),
        );
        self.actions.offer(files);
    }

    /// `pressed` hears each key of these controls, but those of the list of gears.
    pub(super) fn on_key_down(&self, pressed: &Pressed) {
        self.sign_in.ways.on_key_down(pressed);
        self.sign_in.code_controls.on_key_down(pressed);
        self.filters.all.on_key_down(pressed);
        self.tones.tones.on_key_down(pressed);
        self.tones.sheet_controls.on_key_down(pressed);
        self.actions.buttons.on_key_down(pressed);
        self.footer.on_key_down(pressed);
    }

    /// The code to type, in its read-only field, which takes the focus: the user hears it at once.
    pub(super) fn show_code(&self, code: &DeviceCode) {
        self.status.set_label(&fill(
            &t("Type the code at {0}. Namplivi waits for it, and stops when it expires."),
            &[ACTIVATE],
        ));
        self.sign_in.code.set_value(&code.user_code);
        self.sign_in.code_controls.show(true);
        self.panel.layout();
        self.sign_in.code.set_focus();
    }
}
