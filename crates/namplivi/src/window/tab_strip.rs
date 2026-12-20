//! The tab strip in Tab's round of the window, on a Mac: wxWidgets gives the focus to the page of a
//! tab, never to the strip. The round is the one of Windows: the strip, the page, the Keyboard help
//! button. On the strip, Left and Right go from one tab to the other.

use super::global_settings::Global;
use super::*;

impl MainWindow {
    /// Binds the strip, in `panel` with the Keyboard help button.
    pub(super) fn bind_tab_strip(window: &Rc<MainWindow>, panel: &Panel) {
        platform::tab_strip_takes_the_focus(window.notebook.get_handle());
        // wxWidgets gives the focus of the strip to the page as soon as it comes.
        window.notebook.on_set_focus(|event| event.skip(false));
        let w = Rc::downgrade(window);
        // The hook, as wxWidgets moves the focus on Tab before any key-down handler.
        panel.on_char_hook(move |event| {
            let answered = match (&event, w.upgrade()) {
                (WindowEventData::Keyboard(key), Some(w)) => w.strip_key(&key.event),
                _ => false,
            };
            event.skip(!answered);
        });
    }

    /// Whether `key` was one of the strip's, or one that goes there.
    fn strip_key(&self, key: &KeyEventData) -> bool {
        let modified = key.control_down()
            || key.alt_down()
            || platform::mac_control_down(key.get_raw_key_flags());
        match key.get_key_code() {
            _ if modified => false,
            Some(WXK_TAB) => self.tab_by_the_strip(key.shift_down()),
            Some(WXK_LEFT) if !key.shift_down() => self.tab_beside(-1),
            Some(WXK_RIGHT) if !key.shift_down() => self.tab_beside(1),
            _ => false,
        }
    }

    /// Left or Right on the strip, which its native view leaves unanswered: shows the tab `step`
    /// away, if there is one. Whether the strip has the focus.
    fn tab_beside(&self, step: isize) -> bool {
        let on_the_strip = self.notebook.has_focus();
        let shown = self.session.tabs().borrow().current_index();
        if on_the_strip
            && let Some(beside) = shown.checked_add_signed(step)
            && beside < self.pages.borrow().len()
        {
            self.notebook.set_selection(beside);
        }
        on_the_strip
    }

    /// Tab, or Shift+Tab when `backward`, onto the strip or from it to its page: whether it was one
    /// of those. wxWidgets makes every other move.
    fn tab_by_the_strip(&self, backward: bool) -> bool {
        let page = self.page();
        if self.notebook.has_focus() {
            if !backward {
                page.focus_first();
            }
            return !backward;
        }
        let onto = if backward {
            page.first_has_focus()
        } else {
            self.help_button.has_focus()
        };
        onto && self.focus_tab_strip()
    }

    /// Gives the focus to the strip: whether it took it.
    pub(super) fn focus_tab_strip(&self) -> bool {
        platform::focus_tab_strip(self.notebook.get_handle())
    }
}

impl Page {
    /// Gives the focus to the first control of the page.
    fn focus_first(&self) {
        match &self.input_mode {
            Some(choice) => choice.set_focus(),
            None => self.global.focus(Global::FIRST),
        }
    }

    fn first_has_focus(&self) -> bool {
        match &self.input_mode {
            Some(choice) => choice.has_focus(),
            None => self.global.focused() == Some(Global::FIRST),
        }
    }
}
