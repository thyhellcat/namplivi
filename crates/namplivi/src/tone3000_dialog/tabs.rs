//! The dialog's tabs, a list of tones each. Their native strip stands first among the lists'
//! controls, which are the same in every tab: its pages are empty and take no focus. Ctrl+Tab and
//! Ctrl+Shift+Tab go from one tab to the other from any of these controls, which keeps the focus.

use namplivi_core::log::LogKind;
use namplivi_core::text::plain;
use namplivi_core::tone3000::tones::List;
use wxdragon::prelude::*;

use super::texts::{self, Labels};
use crate::app_log;
use crate::platform;

#[derive(Clone, Copy)]
pub(super) struct TabStrip {
    notebook: Notebook,
}

impl TabStrip {
    /// Made where it is read: windows read, and Tab goes, in the order they are made.
    pub(super) fn new(panel: &Panel, labels: &Labels, shown: List) -> TabStrip {
        let notebook = Notebook::builder(panel).build();
        let name = plain(&labels.list);
        notebook.set_label(&name);
        platform::name_by_its_label(&notebook, &name);
        for list in List::ALL {
            let page = Panel::builder(&notebook).build();
            page.set_label("");
            // wxWidgets gives the focus to a page it can: the strip, and the control that has the
            // focus as the tab changes, would lose it.
            page.enable(false);
            notebook.add_page(&page, &list.label(), false, None);
        }
        notebook.change_selection(shown.index());
        #[cfg(target_os = "macos")]
        {
            platform::tab_strip_takes_the_focus(notebook.get_handle());
            // wxWidgets gives the focus of the strip to the page as soon as it comes.
            notebook.on_set_focus(|event| event.skip(false));
        }
        TabStrip { notebook }
    }

    pub(super) fn control(&self) -> Notebook {
        self.notebook
    }

    /// Goes to the next tab, the first after the last, or to the previous one.
    pub(super) fn turn(&self, forward: bool) {
        if self.notebook.is_shown() {
            self.notebook.advance_selection(forward);
        }
    }

    pub(super) fn has_focus(&self) -> bool {
        self.notebook.has_focus()
    }

    pub(super) fn take_the_focus(&self) {
        #[cfg(target_os = "macos")]
        platform::focus_tab_strip(self.notebook.get_handle());
        #[cfg(not(target_os = "macos"))]
        self.notebook.set_focus();
    }

    /// The keys wxWidgets leaves unanswered on a Mac, or answers by giving the focus to the empty
    /// page: the arrows on the strip, and Tab onto the strip or from it.
    /// `before` says whether the control before the strip has the focus, `after` is the one after
    /// it.
    #[cfg(target_os = "macos")]
    pub(super) fn bind_keys(
        &self,
        panel: &Panel,
        before: impl Fn() -> bool + 'static,
        after: Choice,
    ) {
        let me = *self;
        // The hook, as wxWidgets moves the focus on Tab before any key-down handler.
        panel.on_char_hook(move |event| {
            let answered = match &event {
                WindowEventData::Keyboard(key) if me.notebook.is_shown() => {
                    me.key(&key.event, &before, after)
                }
                _ => false,
            };
            event.skip(!answered);
        });
    }

    /// Whether `key` was one of those.
    #[cfg(target_os = "macos")]
    fn key(&self, key: &KeyEventData, before: &dyn Fn() -> bool, after: Choice) -> bool {
        if key.control_down()
            || key.alt_down()
            || platform::mac_control_down(key.get_raw_key_flags())
        {
            return false;
        }
        let shift = key.shift_down();
        let on_the_strip = self.has_focus();
        match key.get_key_code() {
            Some(WXK_TAB) if on_the_strip => {
                if !shift {
                    after.set_focus();
                }
                !shift
            }
            Some(WXK_TAB) => {
                let onto = if shift { after.has_focus() } else { before() };
                if onto {
                    self.take_the_focus();
                }
                onto
            }
            Some(code @ (WXK_LEFT | WXK_RIGHT)) if on_the_strip && !shift => {
                let beside = match (code, self.notebook.selection()) {
                    (WXK_LEFT, shown) => shown - 1,
                    (_, shown) => shown + 1,
                };
                if let Ok(beside) = usize::try_from(beside)
                    && beside < List::ALL.len()
                {
                    self.notebook.set_selection(beside);
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn help() -> String {
        texts::list_help()
    }

    /// `turned` hears the list of each tab the user goes to.
    pub(super) fn bind(&self, turned: impl Fn(List) + 'static) {
        let notebook = self.notebook;
        // wxWidgets answers Ctrl+Tab for the strip of the window even while it is hidden, with a
        // tone open or no session.
        notebook.on_page_changing(move |event| {
            if !notebook.is_shown() {
                app_log::write(LogKind::Event, "TONE3000: no tab is shown to change");
                event.base.veto();
            }
        });
        notebook.on_page_changed(move |event| {
            let list = event
                .get_selection()
                .and_then(|at| List::ALL.get(usize::try_from(at).ok()?));
            if let Some(list) = list {
                turned(*list);
            }
        });
    }
}
