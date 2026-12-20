//! The global settings of a tab's page, above its chain: what holds for the whole chain or the
//! whole machine. They stay with the compact settings.

use super::*;
use crate::relabel::{Relabel, relabel_control};

/// One of the global settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Global {
    InputLevel,
    Tuner,
    /// The volume of the whole chain, the nearest to it.
    Volume,
}

impl Global {
    /// The first in Tab's order, the farthest from the chain.
    #[cfg(target_os = "macos")]
    pub(super) const FIRST: Global = Global::InputLevel;

    /// The command a button runs.
    pub(super) fn command(self) -> Option<CommandId> {
        match self {
            Global::InputLevel => Some(CommandId::CheckInputLevel),
            Global::Tuner => Some(CommandId::Tuner),
            Global::Volume => None,
        }
    }
}

/// The section's controls, in Tab's order: Shift+Tab from the chain reaches the last one first.
pub(super) struct GlobalSettings {
    input_level: Button,
    tuner: Button,
    volume_label: StaticText,
    volume: ValueField,
}

impl GlobalSettings {
    /// The section made in `panel` and placed next in `sizer`. Creation order is Tab's order: it is
    /// made just before the chain's label.
    pub(super) fn new(panel: &Panel, sizer: &BoxSizer) -> GlobalSettings {
        let input_level = Button::builder(panel)
            .with_label(&input_level_label_text())
            .build();
        let tuner = Button::builder(panel)
            .with_label(&tuner_label_text())
            .build();
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        row.add(&input_level, 0, SizerFlag::All, 8);
        row.add(&tuner, 0, SizerFlag::All, 8);
        // Created just before the field, which it names.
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
            input_level,
            tuner,
            volume_label,
            volume,
        }
    }

    fn buttons(&self) -> [(&Button, Global); 2] {
        [
            (&self.input_level, Global::InputLevel),
            (&self.tuner, Global::Tuner),
        ]
    }

    /// Calls `pressed` with the command of a button pressed.
    pub(super) fn on_press(&self, pressed: impl Fn(CommandId) + 'static) {
        let pressed = std::rc::Rc::new(pressed);
        for (button, global) in self.buttons() {
            let pressed = pressed.clone();
            button.on_click(move |_| {
                if let Some(command) = global.command() {
                    pressed(command);
                }
            });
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
        let pressed = self.buttons().into_iter();
        pressed
            .filter(|(button, _)| button.has_focus())
            .map(|(_, global)| global)
            .next()
            .or_else(|| self.volume.control.has_focus().then_some(Global::Volume))
    }

    pub(super) fn focus(&self, global: Global) {
        match global {
            Global::InputLevel => self.input_level.set_focus(),
            Global::Tuner => self.tuner.set_focus(),
            Global::Volume => self.volume.focus(),
        }
    }
}

impl Relabel for GlobalSettings {
    fn relabel(&self) {
        relabel_control(&self.input_level, &input_level_label_text());
        relabel_control(&self.tuner, &tuner_label_text());
        relabel_control(&self.volume_label, &parameters::VOLUME.label());
    }
}

fn input_level_label_text() -> String {
    plain(&command_label(CommandId::CheckInputLevel))
}

fn tuner_label_text() -> String {
    t("Tuner")
}
