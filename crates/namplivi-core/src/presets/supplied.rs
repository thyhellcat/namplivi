//! The presets Namplivi comes with: two or three for each effect whose sound needs no file, and
//! one for each supplied model ([`crate::supplied`]). They are in the application, never in the
//! user's folder.

use super::{Preset, PresetError};
use crate::chain::{Node, Processor};
use crate::kept_files::KeptFiles;
use crate::parameters::*;
use crate::supplied::{self, SuppliedModel};
use crate::text::t;

/// A preset Namplivi comes with: its type, its name in the interface's language, and the settings
/// it changes in a new block of that type, or the model it plays.
pub struct Supplied {
    pub processor: Processor,
    name: fn() -> String,
    sound: Sound,
}

enum Sound {
    Settings(&'static [(&'static str, f64)]),
    Model(&'static SuppliedModel),
}

const fn effect(
    processor: Processor,
    name: fn() -> String,
    settings: &'static [(&'static str, f64)],
) -> Supplied {
    Supplied {
        processor,
        name,
        sound: Sound::Settings(settings),
    }
}

const fn model(name: fn() -> String, model: &'static SuppliedModel) -> Supplied {
    Supplied {
        processor: Processor::Nam,
        name,
        sound: Sound::Model(model),
    }
}

/// A model's name is its amplifier's, the same in every language.
macro_rules! models {
    ($($model:ident)*) => {
        [$(model(|| supplied::$model.name.into(), &supplied::$model)),*]
    };
}

static MODELS: [Supplied; 7] = models![
    FENDER_DELUXE_REVERB JCM800_CLEAN PEAVEY_5150 RIFFSMITH_BASS_CLEAN RIFFSMITH_BASS_DISTORTED
    RIFFSMITH_CLEAN RIFFSMITH_DISTORTED
];

static EFFECTS: [Supplied; 25] = [
    effect(
        Processor::Gain,
        || t("Clean boost"),
        &[(BOOST_TYPE, CLEAN), (GAIN, 5.0)],
    ),
    effect(
        Processor::Gain,
        || t("Treble booster"),
        &[(BOOST_TYPE, TREBLE), (GAIN, 9.0)],
    ),
    effect(
        Processor::Gain,
        || t("Middle push"),
        &[(BOOST_TYPE, MID), (GAIN, 7.0)],
    ),
    effect(
        Processor::Delay,
        || t("Old tape echo"),
        &[
            (DELAY_TIME, 380.0),
            (DELAY_FEEDBACK, 40.0),
            (DELAY_MIX, 28.0),
            (DELAY_LOW_CUT, 150.0),
            (DELAY_HIGH_CUT, 3500.0),
            (DELAY_LOW_GAIN, -2.0),
            (DELAY_MID_FREQUENCY, 1500.0),
            (DELAY_MID_GAIN, 2.0),
        ],
    ),
    effect(
        Processor::Delay,
        || t("Wide dotted eighths"),
        &[
            (DELAY_MODE, PING_PONG),
            (DELAY_SYNC, 1.0),
            (DELAY_DIVISION, DOTTED_EIGHTH),
            (DELAY_FEEDBACK, 35.0),
            (DELAY_MIX, 28.0),
            (DELAY_LOW_CUT, 150.0),
            (DELAY_HIGH_CUT, 8000.0),
        ],
    ),
    effect(
        Processor::Delay,
        || t("Discreet solo delay"),
        &[
            (DELAY_TIME, 450.0),
            (DELAY_FEEDBACK, 25.0),
            (DELAY_MIX, 18.0),
            (DELAY_LOW_CUT, 200.0),
            (DELAY_HIGH_CUT, 5000.0),
        ],
    ),
    effect(
        Processor::Reverb,
        || t("Small room"),
        &[
            (REVERB_TYPE, ROOM),
            (REVERB_DECAY, 30.0),
            (REVERB_DAMPING, 55.0),
            (REVERB_MIX, 20.0),
        ],
    ),
    effect(
        Processor::Reverb,
        || t("Surf spring"),
        &[
            (REVERB_TYPE, SPRING),
            (REVERB_DECAY, 50.0),
            (REVERB_DAMPING, 40.0),
            (REVERB_MIX, 35.0),
        ],
    ),
    effect(
        Processor::Reverb,
        || t("Large plate"),
        &[
            (REVERB_TYPE, PLATE),
            (REVERB_DECAY, 75.0),
            (REVERB_DAMPING, 40.0),
            (REVERB_MIX, 30.0),
        ],
    ),
    effect(
        Processor::Modulation,
        || t("Slow chorus"),
        &[
            (MODULATION_TYPE, CHORUS),
            (MODULATION_RATE, 0.5),
            (MODULATION_DEPTH, 45.0),
            (MODULATION_MIX, 35.0),
            (MODULATION_AGE, 30.0),
        ],
    ),
    effect(
        Processor::Modulation,
        || t("Slow phaser"),
        &[
            (MODULATION_TYPE, PHASER),
            (MODULATION_RATE, 0.3),
            (MODULATION_DEPTH, 70.0),
            (MODULATION_MIX, 45.0),
            (MODULATION_FEEDBACK, 30.0),
            (MODULATION_AGE, 20.0),
        ],
    ),
    effect(
        Processor::Modulation,
        || t("Amp tremolo"),
        &[
            (MODULATION_TYPE, BIAS_TREMOLO),
            (MODULATION_RATE, 5.0),
            (MODULATION_DEPTH, 55.0),
            (MODULATION_AGE, 20.0),
        ],
    ),
    effect(
        Processor::Compressor,
        || t("Even rhythm"),
        &[
            (COMPRESSOR_TYPE, PEDAL),
            (PEDAL_SUSTAIN, 3.5),
            (PEDAL_ATTACK, SLOW),
            (PEDAL_LEVEL, -3.0),
        ],
    ),
    effect(
        Processor::Compressor,
        || t("Long sustain"),
        &[
            (COMPRESSOR_TYPE, PEDAL),
            (PEDAL_SUSTAIN, 7.5),
            (PEDAL_ATTACK, FAST),
            (PEDAL_MIX, 85.0),
            (PEDAL_LEVEL, -5.0),
        ],
    ),
    effect(
        Processor::Compressor,
        || t("Steady bass"),
        &[
            (COMPRESSOR_TYPE, STUDIO),
            (COMPRESSOR_THRESHOLD, -26.0),
            (COMPRESSOR_RATIO, 4.0),
            (COMPRESSOR_ATTACK, 15.0),
            (COMPRESSOR_RELEASE, 180.0),
            (COMPRESSOR_OUTPUT_GAIN, 1.0),
        ],
    ),
    effect(
        Processor::NoiseGate,
        || t("Gentle gate"),
        &[
            (GATE_THRESHOLD, -70.0),
            (GATE_RELEASE, 150.0),
            (GATE_HOLD, 60.0),
            (GATE_RANGE, 30.0),
        ],
    ),
    effect(
        Processor::NoiseGate,
        || t("Tight gate"),
        &[
            (GATE_THRESHOLD, -55.0),
            (GATE_RELEASE, 25.0),
            (GATE_HOLD, 15.0),
            (GATE_RANGE, 80.0),
        ],
    ),
    effect(
        Processor::Equalizer,
        || t("More presence"),
        &[
            (EQUALIZER_GAIN[1], -1.5),
            (EQUALIZER_GAIN[4], 3.0),
            (EQUALIZER_GAIN[5], 1.5),
        ],
    ),
    effect(
        Processor::Equalizer,
        || t("Tighter bass"),
        &[
            (EQUALIZER_GAIN[0], -5.0),
            (EQUALIZER_GAIN[1], -2.0),
            (EQUALIZER_GAIN[3], 1.0),
        ],
    ),
    effect(
        Processor::Equalizer,
        || t("Solo middles"),
        &[
            (EQUALIZER_GAIN[0], -3.0),
            (EQUALIZER_FREQUENCY[2], 800.0),
            (EQUALIZER_GAIN[2], 3.5),
            (EQUALIZER_GAIN[3], 2.0),
        ],
    ),
    effect(
        Processor::StereoWidener,
        || t("Slight widening"),
        &[(WIDENER_WIDTH, 35.0)],
    ),
    effect(
        Processor::StereoWidener,
        || t("Headphone widening"),
        &[(WIDENER_WIDTH, 80.0), (WIDENER_SPLIT, 180.0)],
    ),
    effect(
        Processor::Pitch,
        || t("Half step down"),
        &[(PITCH_SHIFT, -1.0)],
    ),
    effect(
        Processor::Pitch,
        || t("Octave below"),
        &[
            (PITCH_SHIFT, -12.0),
            (PITCH_WINDOW, 40.0),
            (PITCH_MIX, 40.0),
        ],
    ),
    effect(
        Processor::Pitch,
        || t("Twelve strings"),
        &[(PITCH_SHIFT, 12.0), (PITCH_MIX, 30.0)],
    ),
];

/// Every supplied preset.
pub fn all() -> impl Iterator<Item = &'static Supplied> {
    MODELS.iter().chain(&EFFECTS)
}

impl Supplied {
    pub fn name(&self) -> String {
        (self.name)()
    }

    /// Its sound. A model is copied among `kept` the first time; `Err` when it cannot be.
    pub fn preset(&self, kept: &KeptFiles) -> Result<Preset, PresetError> {
        let block = match &self.sound {
            Sound::Model(model) => model
                .block(kept)
                .map_err(|error| PresetError::Read(error.to_string()))?,
            Sound::Settings(settings) => {
                let mut block = Node::block_of(self.processor, "preset");
                for (id, value) in *settings {
                    let setting = find(&block, id).expect("a setting of the type");
                    block.parameters.set(setting, *value);
                }
                block
            }
        };
        Ok(Preset::of(&block).expect("a block"))
    }
}

/// One supplied preset is the same as another where it is the same one of the lists above.
impl PartialEq for Supplied {
    fn eq(&self, other: &Supplied) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for Supplied {}

impl std::fmt::Debug for Supplied {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "supplied preset {}", self.name())
    }
}
