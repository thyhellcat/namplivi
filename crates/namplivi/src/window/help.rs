//! F1: one press says the help of the focused element; a second press on the same help within the
//! system's double-click time opens it, followed by every command, in a read-only text. The main
//! window gives the help of its elements; every other window of the application gives its own
//! through `help_keys`.

use namplivi_core::block_types::type_label;
use namplivi_core::chain::NodeKind;

use namplivi_core::parameters::Parameters;

use namplivi_core::dialog_keys::{self, DialogKey};
use namplivi_core::tabs::NUMBERED_TABS;

use super::*;
use crate::help_keys;

impl MainWindow {
    /// F1, pressed at `at` in the top-level window `root`: the main window, or one that has a help.
    pub(super) fn help_key(&self, root: usize, at: Instant) {
        if root == self.frame.get_handle() as usize {
            let help = self.focused_help();
            self.help_pressed(None, help, at);
        } else if let Some(found) = help_keys::of(root) {
            let help = found.help.clone();
            self.help_pressed(Some(found), help, at);
        }
    }

    /// `help` said, or opened in the help window over `over`'s window (the main window when
    /// `None`) when it is the second press of a pair and that window's help opens.
    fn help_pressed(&self, over: Option<help_keys::Found>, help: String, at: Instant) {
        let press = self
            .help_presses
            .borrow_mut()
            .press(at, platform::double_click_time(), help);
        let opens = over.as_ref().is_none_or(|found| found.opens);
        match press {
            HelpPress::Open(help) if opens => match over {
                None => self.open_help(&help),
                Some(found) => self.open_help_over(&found, &help),
            },
            HelpPress::Say(help) | HelpPress::Open(help) => self.say_help(&help),
        }
    }

    /// What F1 pressed twice in the window `root` opens, opened at once, without being said.
    pub(crate) fn open_window_help(&self, root: usize) {
        if let Some(found) = help_keys::of(root).filter(|found| found.opens) {
            self.open_help_over(&found, &found.help);
        }
    }

    /// `help`, after `found`'s preface, then every command, in the help window over `found`'s
    /// window. Closing it gives the focus back to the dialog's control that had it.
    fn open_help_over(&self, found: &help_keys::Found, help: &str) {
        let body = self.help_with_commands(&found.opened(help));
        self.modal(|| show_help_text(&found.window, &body));
    }

    /// Says `help` at once, at any announcement level, over a dialog too.
    fn say_help(&self, help: &str) {
        self.take_written();
        app_log::event(help);
        self.policy
            .borrow_mut()
            .help(help, self.now(), app_log::local_now());
        self.write_traces();
    }

    /// The Keyboard help command, from the menu, the button or the palette: the help of where the
    /// user is, opened at once.
    pub(super) fn show_help(&self) {
        let help = self.focused_help();
        self.open_help(&help);
    }

    /// `help` then every command, in the help window over the main window; closing it gives the
    /// focus back where it was.
    fn open_help(&self, help: &str) {
        let body = self.help_with_commands(help);
        let origin = self.origin();
        self.modal(|| show_help_text(&self.frame, &body));
        self.restore(origin);
    }

    fn help_with_commands(&self, help: &str) -> String {
        self.with_situation(|situation| {
            help_text(&self.registry, help, |id| situation.available(id))
        })
    }

    /// The help of the main window's focused element: a setting, the help button, the input mode,
    /// a global setting, the tabs, or the chain's selected block.
    fn focused_help(&self) -> String {
        let page = self.page();
        let setting = page
            .pane
            .focused_address()
            .filter(|_| page.pane.has_focus())
            .and_then(|address| {
                let session = self.session.borrow();
                let node = session.chain().node(address.node)?;
                let descriptor = namplivi_core::folder_models::find(node, address.id)?;
                Some((descriptor, node.parameters.clone()))
            });
        let platform = self.registry.platform();
        if let Some((descriptor, values)) = setting {
            return parameters::setting_help(descriptor, &values, platform);
        }
        if page.compact.has_focus()
            && let Some(descriptor) = page.compact.current_descriptor()
        {
            let session = self.session.borrow();
            let values = session
                .selected()
                .map(|node| node.parameters.clone())
                .unwrap_or_default();
            return if page.compact.field_has_focus() {
                parameters::setting_help(descriptor, &values, platform)
            } else {
                parameters::compact_help(descriptor, &values, platform)
            };
        }
        if self.help_button.has_focus() {
            return command_help(CommandId::Help, crate::platform::current());
        }
        if let Some(global) = page.global.focused() {
            return match (global, global.command()) {
                (_, Some(command)) => command_help(command, platform),
                (Global::InputMode, None) => {
                    t("Input mode of the plugin's instance: what it plays. Up and Down choose it.")
                }
                (_, None) => {
                    parameters::setting_help(&parameters::VOLUME, &Parameters::default(), platform)
                }
            };
        }
        if page.match_lanes.has_focus() {
            return command_help(CommandId::MatchLanes, crate::platform::current());
        }
        if page.reset_settings.has_focus() {
            return command_help(CommandId::ResetSettings, crate::platform::current());
        }
        if self.notebook.has_focus() {
            let written = |id| {
                let chord = self.registry.get(id).chord.expect("a tab chord");
                chord.written(self.registry.platform())
            };
            let last = u8::try_from(NUMBERED_TABS).expect("nine tabs");
            return fill(
                &t(
                    "Tabs: Left and Right go from one tab to the other. {0}, and {1} to {2}, reach them from anywhere in the window.",
                ),
                &[
                    &written(CommandId::NextTab),
                    &written(CommandId::GoToTab(1)),
                    &written(CommandId::GoToTab(last)),
                ],
            );
        }
        let session = self.session.borrow();
        match session.selected() {
            Some(node) => {
                let kind = match node.kind {
                    NodeKind::Block => type_label(node.processor),
                    NodeKind::Section => t("Parallel"),
                    NodeKind::Lane => t("Lane"),
                };
                let name = node.name.clone();
                drop(session);
                self.with_situation(|situation| {
                    block_help(&self.registry, &name, &kind, |id| situation.available(id))
                })
            }
            None => {
                let platform = self.registry.platform();
                let tab = fill(
                    &t(
                        "Tab and {0}: the chain, the Keyboard help button, the tabs, then the global settings.",
                    ),
                    &[&DialogKey::PreviousControl.written(platform)],
                );
                let keys = match dialog_keys::menu_bar(platform) {
                    Some(menu_bar) => fill(
                        &t(
                            "Arrows: move through the chain; Right and Left open and close a branch. A checked block is active, an unchecked one is bypassed. {0} {1}: the menu bar.",
                        ),
                        &[&tab, &menu_bar],
                    ),
                    None => fill(
                        &t(
                            "Arrows: move through the chain; Right and Left open and close a branch. A checked block is active, an unchecked one is bypassed. {0}",
                        ),
                        &[&tab],
                    ),
                };
                format!("{} {keys}", t("Empty chain."))
            }
        }
    }
}

/// The help window: `body` over `parent`, read-only. F1 there says what it holds, and opens no
/// second help over it.
pub(crate) fn show_help_text(parent: &dyn WxWidget, body: &str) {
    show_text(
        parent,
        &plain(&command_label(CommandId::Help)),
        &t("&Help text"),
        body,
        &t("&Close"),
        TextHelp::SaidOnly,
    );
}

/// What F1 does in a read-only text window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextHelp {
    /// Says what the window holds; pressed twice, opens it in the help window.
    Opens,
    /// As `Opens`, in a window that Enter closes too.
    OpensAndEnterCloses,
    /// Says what the window holds, however often: the help window itself.
    SaidOnly,
}

/// What F1 says in a read-only text window.
pub(crate) fn text_window_help() -> String {
    with_the_copy_chord(&t(
        "A read-only text: the arrows read it, Shift with the arrows selects, {0} copies. Escape closes the window.",
    ))
}

/// What F1 says in one that Enter closes too.
pub(crate) fn text_window_that_enter_closes_help() -> String {
    with_the_copy_chord(&t(
        "A read-only text: the arrows read it, Shift with the arrows selects, {0} copies. Enter or Escape closes the window.",
    ))
}

fn with_the_copy_chord(help: &str) -> String {
    fill(
        help,
        &[&DialogKey::Copy.written(crate::platform::current())],
    )
}
