//! The kinds of block the chain can add, described once: the "Type" list of the add dialogs, the
//! command that adds each kind from the menu and the palette, and the name each proposes. A new
//! [`Processor`] must say here how it is added before the code compiles, and then appears in the
//! list and has its command.

use crate::chain::{MAX_NAME, Processor, checked_name};
use crate::commands::CommandId;
use crate::features::Features;
use crate::parameters::{CUSTOM, preset_list};
use crate::text::t;

/// The command that adds a block of the kind `processor`, its type already chosen in the dialog.
pub fn add_command(processor: Processor) -> CommandId {
    match processor {
        Processor::Nam => CommandId::Add,
        Processor::Gain => CommandId::AddGain,
        Processor::Delay => CommandId::AddDelay,
        Processor::Reverb => CommandId::AddReverb,
        Processor::Modulation => CommandId::AddModulation,
        Processor::Compressor => CommandId::AddCompressor,
        Processor::NoiseGate => CommandId::AddNoiseGate,
        Processor::Convolution => CommandId::AddConvolution,
        Processor::Equalizer => CommandId::AddEqualizer,
        Processor::StereoWidener => CommandId::AddStereoWidener,
        Processor::Pitch => CommandId::AddPitch,
        Processor::Harmonizer => CommandId::AddHarmonizer,
    }
}

/// The kind of block `command` adds, for `Add` and the commands that add an effect; `None` for
/// any other command, `AddParallel` included: its type is chosen in its dialog.
pub fn added_processor(command: CommandId) -> Option<Processor> {
    Processor::ALL
        .into_iter()
        .find(|p| add_command(*p) == command)
}

/// The kind's entry in the "Type" list.
pub fn type_label(processor: Processor) -> String {
    match processor {
        Processor::Nam => t("NAM"),
        Processor::Gain => t("Boost"),
        Processor::Delay => t("Delay"),
        Processor::Reverb => t("Reverb"),
        Processor::Modulation => t("Modulation"),
        Processor::Compressor => t("Compressor"),
        Processor::NoiseGate => t("Noise gate"),
        Processor::Convolution => t("Convolution"),
        Processor::Equalizer => t("Equalizer"),
        Processor::StereoWidener => t("Stereo widener"),
        // TRANSLATORS: A block that transposes the sound.
        Processor::Pitch => t("Pitch shifter"),
        // TRANSLATORS: The block that adds to each note another voice, in a musical scale.
        Processor::Harmonizer => t("Harmonizer"),
    }
}

/// The name the add dialog proposes for a new block of the kind `processor`: its type's.
pub fn proposed_name(processor: Processor) -> String {
    type_label(processor)
}

/// The name the add dialog proposes for a new block of the kind `processor` on the preset
/// `preset` of its list: the preset's, or the type's on Custom settings.
fn proposed_name_on(processor: Processor, preset: f64) -> String {
    preset_list(processor)
        .and_then(|list| list.preset(preset))
        .map_or_else(
            || proposed_name(processor),
            |chosen| (chosen.name)().chars().take(MAX_NAME).collect(),
        )
}

/// The name the add dialog proposes, which follows the type and the preset chosen while the
/// field still holds it; a name the user typed stays.
pub struct Proposal {
    processor: Processor,
    preset: f64,
}

impl Proposal {
    /// The proposal of a new block of the kind `processor`, on Custom settings.
    pub fn new(processor: Processor) -> Proposal {
        Proposal {
            processor,
            preset: CUSTOM,
        }
    }

    /// The type last chosen.
    pub fn processor(&self) -> Processor {
        self.processor
    }

    /// The name proposed for the type and the preset last chosen.
    pub fn name(&self) -> String {
        proposed_name_on(self.processor, self.preset)
    }

    /// Records the choice of `processor` on `preset`, the field holding `field`: the name to put
    /// in the field, when it still holds the name proposed before.
    pub fn follow(&mut self, processor: Processor, preset: f64, field: &str) -> Option<String> {
        let before = self.name();
        (self.processor, self.preset) = (processor, preset);
        let after = self.name();
        (field == before && after != before).then_some(after)
    }
}

/// The name a block of the kind `processor` takes from the file `path` it is added with: the file's
/// name without its extension, cut to the longest name a block may have. A file named by its
/// extension alone gives the type's name.
pub fn name_from_file(path: &str, processor: Processor) -> String {
    let file = path.rsplit(['\\', '/']).next().unwrap_or(path);
    let stem = match file.rfind('.') {
        Some(dot) => &file[..dot],
        None => file,
    };
    let name: String = stem.trim().chars().take(MAX_NAME).collect();
    checked_name(&name).unwrap_or_else(|_| type_label(processor))
}

/// The kinds the "Type" list offers, in its order: every kind the chain can add, less those the
/// loaded engine says it cannot play. Before an engine is loaded, nothing is denied.
pub fn addable(features: Option<Features>) -> Vec<Processor> {
    Processor::ALL
        .into_iter()
        .filter(|p| features.is_none_or(|f| f.plays(*p)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{Menu, Registry};
    use crate::platform::Platform;
    use crate::text::with_locale;

    #[test]
    fn the_type_list_and_the_add_commands_come_from_one_description() {
        let listed = addable(None);
        assert_eq!(
            listed,
            [
                Processor::Nam,
                Processor::Gain,
                Processor::Delay,
                Processor::Reverb,
                Processor::Modulation,
                Processor::Compressor,
                Processor::NoiseGate,
                Processor::Convolution,
                Processor::Equalizer,
                Processor::StereoWidener,
                Processor::Pitch,
                Processor::Harmonizer,
            ]
        );
        // Every listed type has its command, which adds that type.
        for processor in &listed {
            assert_eq!(added_processor(add_command(*processor)), Some(*processor));
        }
        // Every command of the Chain menu that adds a block names a listed type, and every
        // listed type has its command in that menu.
        let registry = Registry::standard(1, Platform::Windows);
        let in_menu: Vec<Processor> = registry
            .commands()
            .iter()
            .filter(|c| c.menu == Some(Menu::Chain))
            .filter_map(|c| added_processor(c.id))
            .collect();
        assert_eq!(in_menu, listed);
        assert_eq!(added_processor(CommandId::AddParallel), None);
        assert_eq!(added_processor(CommandId::Paste), None);
    }

    #[test]
    fn each_type_is_listed_and_proposes_the_name_its_command_proposed() {
        with_locale("fr", || {
            let entries: Vec<(String, String)> = addable(None)
                .into_iter()
                .map(|p| (type_label(p), proposed_name(p)))
                .collect();
            let expected = [
                ("NAM", "NAM"),
                ("Boost", "Boost"),
                ("Delay", "Delay"),
                ("Réverbération", "Réverbération"),
                ("Modulation", "Modulation"),
                ("Compresseur", "Compresseur"),
                ("Noise gate", "Noise gate"),
                ("Convolution", "Convolution"),
                ("Égaliseur", "Égaliseur"),
                ("Élargisseur stéréo", "Élargisseur stéréo"),
                ("Pitch shifter", "Pitch shifter"),
                ("Harmoniseur", "Harmoniseur"),
            ];
            assert_eq!(
                entries,
                expected.map(|(a, b)| (a.to_string(), b.to_string()))
            );
        });
    }

    #[test]
    fn the_proposed_name_follows_the_preset_until_the_user_types_one() {
        with_locale("fr", || {
            let mut proposal = Proposal::new(Processor::Reverb);
            assert_eq!(proposal.name(), "Réverbération");
            // The reverb's first preset, then back on Custom settings.
            assert_eq!(
                proposal.follow(Processor::Reverb, 1.0, "Réverbération"),
                Some("Petite pièce".to_string())
            );
            assert_eq!(
                proposal.follow(Processor::Reverb, CUSTOM, "Petite pièce"),
                Some("Réverbération".to_string())
            );
            // Another type puts its list on Custom settings: the type's name.
            proposal.follow(Processor::Reverb, 1.0, "Réverbération");
            assert_eq!(
                proposal.follow(Processor::Delay, CUSTOM, "Petite pièce"),
                Some("Delay".to_string())
            );
            // A name the user typed stays, through presets and types.
            assert_eq!(proposal.follow(Processor::Delay, 2.0, "fuzz"), None);
            assert_eq!(proposal.follow(Processor::Gain, CUSTOM, "fuzz"), None);
            assert_eq!(proposal.follow(Processor::Gain, 1.0, "fuzz"), None);
        });
    }

    #[test]
    fn a_preset_name_already_in_the_chain_is_numbered() {
        use crate::chain::Chain;
        use crate::session::Session;
        with_locale("fr", || {
            let mut session = Session::new(Chain::empty());
            let mut proposal = Proposal::new(Processor::Reverb);
            let name = proposal
                .follow(Processor::Reverb, 1.0, &proposal.name())
                .unwrap();
            let first = session.add_block_on_preset(Processor::Reverb, 1.0, &name);
            let second = session.add_block_on_preset(Processor::Reverb, 1.0, &name);
            let names: Vec<String> = [first, second]
                .map(|id| session.chain().node(id.unwrap()).unwrap().name.clone())
                .into();
            assert_eq!(names, ["Petite pièce", "Petite pièce (2)"]);
        });
    }

    #[test]
    fn a_type_the_engine_cannot_play_is_not_offered() {
        // The bits of api.h: reverb 128, noise gate 1024.
        assert_eq!(
            addable(Some(Features(128 | 1024))),
            [
                Processor::Nam,
                Processor::Gain,
                Processor::Reverb,
                Processor::NoiseGate,
            ]
        );
    }
}
