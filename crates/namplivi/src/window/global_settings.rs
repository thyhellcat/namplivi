//! The global settings of a tab's page, above its chain: what holds for the whole chain or the
//! whole machine. They stay with the compact settings.

use super::*;
use crate::platform::ButtonReading;
use crate::relabel::{Relabel, relabel_choice, relabel_control};

/// One of the global settings, in Tab's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Global {
    InputLevel,
    Tuner,
    AudioStatus,
    NamMeter,
    /// A remote tab's only: how its instance takes a stereo track.
    InputMode,
    /// The volume of the whole chain, the nearest to it.
    Volume,
}

impl Global {
    /// The first in Tab's order, the farthest from the chain.
    #[cfg(target_os = "macos")]
    pub(super) const FIRST: Global = Global::InputLevel;

    /// The buttons, in Tab's order.
    const BUTTONS: [Global; 4] = [
        Global::InputLevel,
        Global::Tuner,
        Global::AudioStatus,
        Global::NamMeter,
    ];

    /// The command a button runs.
    pub(super) fn command(self) -> Option<CommandId> {
        match self {
            Global::InputLevel => Some(CommandId::CheckInputLevel),
            Global::Tuner => Some(CommandId::Tuner),
            Global::AudioStatus => Some(CommandId::AudioStatus),
            Global::NamMeter => Some(CommandId::OpenNamMeter),
            Global::InputMode | Global::Volume => None,
        }
    }
}

/// A button of the section, the shortcut of its command, and what the screen readers read of it
/// beside its name.
struct CommandButton {
    global: Global,
    button: Button,
    shortcut: Option<Chord>,
    platform: Platform,
    reading: ButtonReading,
}

impl CommandButton {
    fn new(panel: &Panel, global: Global, registry: &Registry) -> CommandButton {
        let shortcut = global.command().and_then(|id| registry.get(id).chord);
        let platform = registry.platform();
        let button = Button::builder(panel)
            .with_label(&button_label_text(global, shortcut, platform))
            .build();
        let button = CommandButton {
            global,
            button,
            shortcut,
            platform,
            reading: ButtonReading::new(&button),
        };
        button.say_the_shortcut_apart();
        button
    }

    /// On a Mac the shortcut is the button's help, which VoiceOver says after the name. On Windows
    /// it is in the name.
    fn say_the_shortcut_apart(&self) {
        if self.platform == Platform::Mac
            && let Some(shortcut) = self.shortcut
        {
            self.button
                .set_accessibility_description(&shortcut.written(self.platform));
        }
    }
}

/// The section's controls, in Tab's order: Shift+Tab from the chain reaches the last one first.
pub(super) struct GlobalSettings {
    buttons: Vec<CommandButton>,
    /// A remote tab's input mode, and the label that names it.
    input_mode: Option<(StaticText, Choice)>,
    volume_label: StaticText,
    volume: ValueField,
}

impl GlobalSettings {
    /// The section made in `panel` and placed next in `sizer`, with the input mode when `remote`.
    /// The buttons' shortcuts are those of `registry`. Creation order is Tab's order, and a label created just before its control names it: it is
    /// made just before the chain's label.
    pub(super) fn new(
        panel: &Panel,
        sizer: &BoxSizer,
        registry: &Registry,
        remote: bool,
    ) -> GlobalSettings {
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        let buttons: Vec<CommandButton> = Global::BUTTONS
            .into_iter()
            .map(|global| {
                let command_button = CommandButton::new(panel, global, registry);
                row.add(&command_button.button, 0, SizerFlag::All, 8);
                command_button
            })
            .collect();
        let input_mode = remote.then(|| {
            let label = StaticText::builder(panel)
                .with_label(&input_mode_label_text())
                .build();
            let choice = Choice::builder(panel).build();
            crate::platform::keep_drop_down_from_a_still_pointer(choice.get_handle());
            for mode in InputMode::ALL {
                choice.append(&mode.label());
            }
            choice.set_selection(0);
            row.add(
                &label,
                0,
                SizerFlag::AlignCenterVertical | SizerFlag::All,
                8,
            );
            row.add(&choice, 0, SizerFlag::All, 8);
            (label, choice)
        });
        let volume_label = StaticText::builder(panel)
            .with_label(&parameters::VOLUME.label())
            .build();
        let volume = ValueField::new(panel);
        row.add(
            &volume_label,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::All,
            8,
        );
        row.add(&volume.control, 0, SizerFlag::All, 8);
        sizer.add_sizer(&row, 0, SizerFlag::Expand, 0);
        GlobalSettings {
            buttons,
            input_mode,
            volume_label,
            volume,
        }
    }

    /// Calls `pressed` with the command of a button pressed, and `entered` as the focus enters one.
    pub(super) fn on_press(
        &self,
        pressed: impl Fn(CommandId) + 'static,
        entered: impl Fn() + 'static,
    ) {
        let (pressed, entered) = (Rc::new(pressed), Rc::new(entered));
        for command_button in &self.buttons {
            let Some(command) = command_button.global.command() else {
                continue;
            };
            let pressed = pressed.clone();
            command_button.button.on_click(move |_| pressed(command));
            let entered = entered.clone();
            command_button.button.on_set_focus(move |event| {
                entered();
                event.skip(true);
            });
        }
    }

    /// Whether each button's command can act, from `available`.
    pub(super) fn show_available(&self, available: &dyn Fn(CommandId) -> bool) {
        for command_button in &self.buttons {
            if let Some(command) = command_button.global.command() {
                command_button.reading.set_available(available(command));
            }
        }
    }

    /// Calls `chosen` with the input mode the user chooses.
    pub(super) fn on_input_mode(&self, chosen: impl Fn(InputMode) + 'static) {
        if let Some((_, choice)) = &self.input_mode {
            let handle = *choice;
            choice.on_selection_changed(move |_| {
                let mode = handle
                    .get_selection()
                    .and_then(|at| InputMode::ALL.get(at as usize));
                if let Some(mode) = mode {
                    chosen(*mode);
                }
            });
        }
    }

    /// The input mode shown as `mode`, without the event of a choice by the user.
    pub(super) fn show_input_mode(&self, mode: InputMode) {
        let at = InputMode::ALL.iter().position(|m| *m == mode).unwrap_or(0) as u32;
        if let Some((_, choice)) = &self.input_mode
            && choice.get_selection() != Some(at)
        {
            choice.set_selection(at);
        }
    }

    /// Calls `asked` with what a key asks of the volume.
    pub(super) fn on_volume_event(&self, asked: impl Fn(PaneEvent) + 'static) {
        let field = self.volume.clone();
        self.volume.on_key(move |key| {
            asked(PaneEvent::of_key(
                key,
                ParameterAddress::VOLUME,
                field.text(),
            ));
            true
        });
    }

    /// The volume shown, unless a text typed in its field waits to be accepted.
    pub(super) fn show_volume(&self, value: f64) {
        if !self.volume.has_typed() {
            self.volume.show_selected(
                &parameters::VOLUME.format(value),
                self.volume.control.has_focus(),
            );
        }
    }

    /// The volume's field, which tells a text typed from the value shown.
    pub(super) fn volume_field(&self) -> &ValueField {
        &self.volume
    }

    /// The text typed in the volume's field that waits to be accepted.
    pub(super) fn typed_volume(&self) -> Option<String> {
        self.volume.has_typed().then(|| self.volume.text())
    }

    /// The one that has the focus.
    pub(super) fn focused(&self) -> Option<Global> {
        self.buttons
            .iter()
            .find(|command_button| command_button.button.has_focus())
            .map(|command_button| command_button.global)
            .or_else(|| {
                self.input_mode
                    .as_ref()
                    .is_some_and(|(_, choice)| choice.has_focus())
                    .then_some(Global::InputMode)
            })
            .or_else(|| self.volume.control.has_focus().then_some(Global::Volume))
    }

    /// Gives the focus to `global`: `false` when the page has no such control.
    pub(super) fn focus(&self, global: Global) -> bool {
        match global {
            Global::InputMode => match &self.input_mode {
                Some((_, choice)) => choice.set_focus(),
                None => return false,
            },
            Global::Volume => self.volume.focus(),
            button => {
                let found = self.buttons.iter().find(|b| b.global == button);
                found.expect("every button is made").button.set_focus();
            }
        }
        true
    }
}

impl Relabel for GlobalSettings {
    fn relabel(&self) {
        for command_button in &self.buttons {
            relabel_control(
                &command_button.button,
                &button_label_text(
                    command_button.global,
                    command_button.shortcut,
                    command_button.platform,
                ),
            );
            command_button.say_the_shortcut_apart();
        }
        if let Some((label, choice)) = &self.input_mode {
            relabel_control(label, &input_mode_label_text());
            let modes: Vec<String> = InputMode::ALL.iter().map(|mode| mode.label()).collect();
            relabel_choice(choice, &modes);
        }
        relabel_control(&self.volume_label, &parameters::VOLUME.label());
    }
}

/// A button's label, which is its name: its command's, without the ellipsis nor the mnemonic of a
/// menu item, the tuner's being its own; then, on Windows, its shortcut. JAWS says of a native
/// button its label and its role alone: a shortcut or a description its accessible object gives is
/// not said.
fn button_label_text(global: Global, shortcut: Option<Chord>, platform: Platform) -> String {
    let name = match global {
        Global::Tuner => t("Tuner"),
        _ => {
            let command = global.command().expect("a button runs a command");
            namplivi_core::text::without_mnemonic(&command_label(command))
                .trim_end_matches('…')
                .to_string()
        }
    };
    match shortcut {
        Some(shortcut) if platform == Platform::Windows => {
            format!("{name} ({})", shortcut.written(platform))
        }
        _ => name,
    }
}

pub(super) fn input_mode_label_text() -> String {
    t("Input mode")
}

#[cfg(test)]
mod tests {
    use namplivi_core::commands::Command;
    use namplivi_core::text::with_locale;

    use super::*;

    /// The buttons' labels with the shortcuts of `registry`, in Tab's order.
    fn labels(registry: &Registry) -> [String; 4] {
        Global::BUTTONS.map(|global| {
            let command = global.command().expect("a button");
            button_label_text(global, registry.get(command).chord, registry.platform())
        })
    }

    #[test]
    fn a_buttons_label_has_on_windows_the_shortcut_of_the_registry_in_the_language_in_use() {
        let standard = Registry::standard(1, Platform::Windows);
        let commands: Vec<Command> = standard
            .commands()
            .iter()
            .cloned()
            .map(|command| match command.id {
                CommandId::Tuner => command.chord("Ctrl+Shift+U"),
                _ => command,
            })
            .collect();
        let changed = Registry::new(commands, Platform::Windows).expect("a valid registry");
        with_locale("en", || {
            assert_eq!(
                labels(&standard),
                [
                    "Check the input level",
                    "Tuner (Ctrl+T)",
                    "Audio and model status (Ctrl+I)",
                    "NAM numeric meter (Ctrl+L)",
                ]
            );
            assert_eq!(labels(&changed)[1], "Tuner (Ctrl+Shift+U)");
            assert_eq!(
                labels(&Registry::standard(1, Platform::Mac)),
                [
                    "Check the input level",
                    "Tuner",
                    "Audio and model status",
                    "NAM numeric meter",
                ]
            );
        });
        with_locale("fr", || {
            assert_eq!(labels(&changed)[1], "Accordeur (Ctrl+Maj+U)");
        });
        with_locale("ja", || {
            assert_eq!(labels(&standard)[3], "NAM 数値メーター (Ctrl+L)");
        });
    }
}
