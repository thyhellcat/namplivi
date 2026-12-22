//! Where the focus comes back in the main window once a window opened over it, or beside it, closes.

use super::global_settings::Global;
use super::*;

/// A control of the main window the focus can come back to.
#[derive(Clone, Copy, Debug)]
pub(super) enum Origin {
    Chain,
    /// A setting, in the pane or in the compact row, whichever is shown as the focus comes back.
    Setting(ParameterAddress),
    /// One of the global settings.
    Global(Global),
    /// The button that matches the lanes, on a lane.
    MatchLanes,
    /// The button that resets a block's settings.
    ResetSettings,
    HelpButton,
    /// The tab strip.
    Tabs,
}

impl MainWindow {
    /// Where the focus is in the main window, or would come back there.
    pub(super) fn origin(&self) -> Origin {
        if self.help_button.has_focus() {
            Origin::HelpButton
        } else if self.notebook.has_focus() {
            Origin::Tabs
        } else if let Some(global) = self.page().global.focused() {
            Origin::Global(global)
        } else if self.page().match_lanes.has_focus() {
            Origin::MatchLanes
        } else if self.page().reset_settings.has_focus() {
            Origin::ResetSettings
        } else if let Some(address) = self.page().settings().focused_setting() {
            Origin::Setting(address)
        } else if self.page().chain.tree.has_focus() {
            Origin::Chain
        } else {
            self.origin_behind().unwrap_or(Origin::Chain)
        }
    }

    /// Where the meter or the Journal, in front, would give the focus back: the Mac's menu bar runs
    /// the window's commands from there too.
    fn origin_behind(&self) -> Option<Origin> {
        if self.meter_active.get() {
            self.meter.borrow().as_ref().map(|view| view.origin)
        } else if self.journal_active.get() {
            self.journal.borrow().as_ref().map(|(_, origin)| *origin)
        } else {
            None
        }
    }

    /// Gives the focus back to `origin`, or to the chain when it can no longer take it.
    pub(super) fn restore(&self, origin: Origin) {
        match origin {
            Origin::Chain => self.page().chain.tree.set_focus(),
            Origin::Setting(address) => {
                if !self.page().settings().focus_setting(address) {
                    self.page().chain.tree.set_focus();
                }
            }
            Origin::Global(global) => {
                if !self.page().global.focus(global) {
                    self.page().chain.tree.set_focus();
                }
            }
            Origin::MatchLanes => {
                let page = self.page();
                if page.match_lanes.is_shown() {
                    page.match_lanes.set_focus();
                } else {
                    page.chain.tree.set_focus();
                }
            }
            Origin::ResetSettings => {
                let page = self.page();
                if page.reset_settings.is_shown() {
                    page.reset_settings.set_focus();
                } else {
                    page.chain.tree.set_focus();
                }
            }
            Origin::HelpButton => self.help_button.set_focus(),
            #[cfg(target_os = "macos")]
            Origin::Tabs => {
                if !self.focus_tab_strip() {
                    self.page().chain.tree.set_focus();
                }
            }
            #[cfg(not(target_os = "macos"))]
            Origin::Tabs => self.notebook.set_focus(),
        }
    }

    /// After a dialog that chooses a sound for the selected block: back at `origin`, as a dialog
    /// given up, where it is a setting or nothing was chosen; on the chain otherwise.
    pub(super) fn focus_after_choice(&self, done: bool, origin: Origin) {
        let back = !done || matches!(origin, Origin::Setting(_));
        self.restore(if back { origin } else { Origin::Chain });
    }
}
