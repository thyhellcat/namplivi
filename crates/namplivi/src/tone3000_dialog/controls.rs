//! The dialog's controls, made zone by zone in reading order: the session's line, the sign-in, the
//! filters, the tones with the sheet of the selected one, and the foot. Windows read, and Tab
//! goes, in the order the controls are made.
//!
//! A zone makes its controls, places them, and knows what shows and hides them, whether one has
//! the focus, and the help of each: a control added to a zone is written in that zone alone.

use namplivi_core::log::LogKind;
use namplivi_core::text::{fill, t};
use namplivi_core::tone3000::tones::{Choices, Field, Gear, List, Listing};
use namplivi_core::tone3000::{ACTIVATE, DeviceCode, SITE};
use wxdragon::prelude::*;

use super::check_list::CheckList;
use super::download::ModelsView;
use super::texts::{self, Labels, signed_in_text};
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
}

impl Group {
    pub(super) fn caption(&mut self, caption: StaticText) {
        self.0.push(Member {
            window: Box::new(caption),
            help: None,
        });
    }

    pub(super) fn control(&mut self, control: impl WxWidget, help: fn() -> String) {
        self.0.push(Member {
            window: Box::new(control),
            help: Some(help),
        });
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

/// What chooses the tones shown: the list, the type, the gears, the architecture, the filter and
/// the search's order, each beside its caption.
pub(super) struct FiltersZone {
    panel: Panel,
    list: Choice,
    kind: Choice,
    pub(super) gears: CheckList,
    architecture: Choice,
    filter_caption: StaticText,
    pub(super) filter: TextCtrl,
    sort: Choice,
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
        let grid = FlexGridSizer::builder(0, 2)
            .with_gap(Size::new(8, 4))
            .build();
        grid.add_growable_col(1, 1);
        let centred = SizerFlag::AlignCenterVertical;
        let mut all = Group::default();

        let list_caption = caption(panel, &labels.list);
        let list = filled(Choices::labels(Field::List), choices.list.index());
        place(
            &grid,
            &mut all,
            list_caption,
            centred,
            list,
            texts::list_help,
        );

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
        gears.set_rows(
            &Gear::ALL
                .iter()
                .map(|gear| (gear.label(), choices.gears.contains(*gear)))
                .collect::<Vec<_>>(),
        );
        place(
            &grid,
            &mut all,
            gears_caption,
            SizerFlag::Top,
            gears.control(),
            texts::gears_help,
        );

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
        FiltersZone {
            panel: *panel,
            list,
            kind,
            gears,
            architecture,
            filter_caption,
            filter,
            sort,
            all,
        }
    }

    pub(super) fn list_of(&self, field: Field) -> Choice {
        match field {
            Field::List => self.list,
            Field::Kind => self.kind,
            Field::Architecture => self.architecture,
            Field::Sort => self.sort,
        }
    }

    /// The filter is offered only for a list the service filters by text, and is the search's
    /// text for the search; the order is offered for the search alone.
    pub(super) fn offer_filter(&self, list: List) {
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
    }
}

/// Adds a filter to its zone: its caption, set against it by `aligned`, the control and its help.
fn place<W: WxWidget + Copy>(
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

/// The tones of the list, and the sheet of the selected one, which stays with a tone open.
pub(super) struct TonesZone {
    pub(super) list: ListBox,
    sheet: TextCtrl,
    tones: Group,
    sheet_controls: Group,
}

impl TonesZone {
    /// Made with the controls of an opened tone, which stand around the sheet.
    fn new(panel: &Panel, labels: &Labels, sizer: &BoxSizer) -> (TonesZone, ModelsView) {
        let mut tones = Group::default();
        let tones_caption = caption(panel, &labels.tones);
        tones.caption(tones_caption);
        let list = ListBox::builder(panel).build();
        tones.control(list, texts::tones_help);
        let mut sheet_controls = Group::default();
        let (models_view, (sheet_caption, sheet)) = ModelsView::new(panel, labels, || {
            let sheet_caption = caption(panel, &labels.sheet);
            sheet_controls.caption(sheet_caption);
            let sheet = TextCtrl::builder(panel)
                .with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly)
                .build();
            sheet_controls.control(sheet, texts::sheet_help);
            (sheet_caption, sheet)
        });

        sizer.add(&tones_caption, 0, SizerFlag::Left | SizerFlag::Right, 8);
        sizer.add(&list, 1, grow(), 8);
        models_view.add_models_to(sizer);
        sizer.add(&sheet_caption, 0, SizerFlag::Left | SizerFlag::Right, 8);
        sizer.add(&sheet, 1, grow(), 8);
        models_view.add_buttons_to(sizer);
        let zone = TonesZone {
            list,
            sheet,
            tones,
            sheet_controls,
        };
        (zone, models_view)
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

    /// No list: the search before its text is typed.
    pub(super) fn show_nothing(&self) {
        self.list.clear();
        self.sheet.set_value("");
    }

    /// The selected tone's sheet, or nothing without one.
    pub(super) fn show_sheet(&self, listing: Option<&Listing>) {
        let text = listing
            .and_then(|listing| {
                let tone = listing.tones.get(self.list.get_selection()? as usize)?;
                Some(tone.sheet(listing.query.choices.architecture))
            })
            .unwrap_or_default();
        self.sheet.set_value(&text.replace('\n', "\r\n"));
    }

    /// `pressed` hears each key of the controls that stay with a tone open.
    fn on_key_down_of_opened(&self, pressed: impl Fn(WindowEventData) + Clone + 'static) {
        self.sheet.on_key_down(pressed);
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
    powered: Link,
    close: Button,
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
        FooterZone {
            powered,
            close,
            helped,
        }
    }

    /// `pressed` hears each key of the zone's controls.
    fn on_key_down(&self, pressed: impl Fn(WindowEventData) + Clone + 'static) {
        self.powered.on_key_down(pressed.clone());
        self.close.on_key_down(pressed);
    }
}

pub(super) struct Controls {
    pub(super) panel: Panel,
    /// What the dialog says of the session.
    pub(super) status: StaticText,
    pub(super) sign_in: SignInZone,
    pub(super) filters: FiltersZone,
    pub(super) tones: TonesZone,
    footer: FooterZone,
}

impl Controls {
    /// Makes the dialog's controls in `panel`, and those of an opened tone.
    pub(super) fn new(dialog: &Dialog, panel: &Panel, choices: &Choices) -> (Controls, ModelsView) {
        let labels = Labels::new();
        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        let status = caption(panel, "");
        sizer.add(&status, 0, SizerFlag::All | SizerFlag::Expand, 8);
        let sign_in = SignInZone::new(panel, &labels, &sizer);
        let filters = FiltersZone::new(panel, &labels, choices, &sizer);
        let (tones, models_view) = TonesZone::new(panel, &labels, &sizer);
        let footer = FooterZone::new(dialog, panel, &sizer);
        panel.set_sizer(sizer, true);
        let controls = Controls {
            panel: *panel,
            status,
            sign_in,
            filters,
            tones,
            footer,
        };
        (controls, models_view)
    }

    /// The help of the control that has the focus, if it has one of its own.
    pub(super) fn help(&self) -> Option<String> {
        self.sign_in
            .help()
            .or_else(|| self.filters.all.help())
            .or_else(|| self.tones.help())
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
        self.filters.all.has_focus() || self.tones.has_focus()
    }

    /// The filters, the tones and their sheet.
    pub(super) fn show_browsing(&self, shown: bool) {
        self.filters.all.show(shown);
        self.tones.show(shown);
    }

    /// A tone opened: of the lists, only its sheet stays.
    pub(super) fn show_opened(&self) {
        self.show_browsing(false);
        self.tones.sheet_controls.show(true);
    }

    /// `pressed` hears each key of these controls that the focus can reach with a tone open.
    pub(super) fn on_key_down_of_opened(
        &self,
        pressed: impl Fn(WindowEventData) + Clone + 'static,
    ) {
        self.tones.on_key_down_of_opened(pressed.clone());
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
