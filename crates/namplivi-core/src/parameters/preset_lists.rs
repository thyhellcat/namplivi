//! The lists named "Preset" among a block's settings: each describes its presets once, by their
//! names and the values they set, and everything that shows or applies a preset reads it here.
//!
//! A list stands among its block's settings, on Custom settings by default. Choosing a preset sets
//! every setting the list concerns at once: the values the preset names, and the defaults of the
//! others it leaves out. Touching a setting the list concerns makes it Custom settings again; any
//! other setting leaves it as it is. A list that concerns its block's type sets the type too.
//!
//! The list's value is the place of its preset, Custom settings at 0: files record it, so a new
//! preset goes at the end and the others keep theirs.
//!
//! A new list is a `PresetList` here, put in [`LISTS`], whose [`PresetList::descriptor`] goes first
//! among its block's settings. A preset applied to a block being created goes through
//! [`PresetList::apply`] before the block is added: the addition stays one undo step.

use super::*;

/// One preset of a list: its name, and the values it sets among those its list concerns.
#[derive(Debug)]
pub struct ListedPreset {
    pub name: fn() -> String,
    pub values: &'static [(&'static str, f64)],
}

/// A block type's list of presets.
#[derive(Debug)]
pub struct PresetList {
    /// The list's own setting, which files record.
    pub id: &'static str,
    pub processor: Processor,
    /// The settings a preset sets, and whose touch makes the list Custom settings.
    pub concerns: &'static [&'static str],
    /// In the list's order, after Custom settings.
    pub presets: &'static [ListedPreset],
    /// What the list does, for its help.
    pub purpose: fn() -> String,
}

/// Every block type's list.
pub static LISTS: [&PresetList; 10] = [
    &DELAY_LIST,
    &COMPRESSOR_LIST,
    &BOOST_LIST,
    &MODULATION_LIST,
    &GATE_LIST,
    &EQUALIZER_LIST,
    &WIDENER_LIST,
    &PITCH_LIST,
    &HARMONIZER_LIST,
    &REVERB_LIST,
];

/// A list's choices, by their places: Custom settings, then its presets.
const PLACES: [f64; 64] = {
    let mut places = [0.0; 64];
    let mut i = 0;
    while i < places.len() {
        places[i] = i as f64;
        i += 1;
    }
    places
};

impl PresetList {
    /// The list as a setting of its block.
    pub const fn descriptor(&self) -> Descriptor {
        let count = self.presets.len();
        Descriptor {
            id: self.id,
            unit: Unit::None,
            minimum: CUSTOM,
            maximum: count as f64,
            default: CUSTOM,
            fine: 1.0,
            coarse: 1.0,
            kind: Kind::Choice(PLACES.split_at(count + 1).0),
            activity: Activity::Always,
            in_plugin: None,
            holder: Holder::Block,
        }
    }

    /// The preset at `value`; none for Custom settings or a value the list does not have.
    pub fn preset(&self, value: f64) -> Option<&'static ListedPreset> {
        if value.fract() != 0.0 || value < 1.0 {
            return None;
        }
        self.presets.get(value as usize - 1)
    }

    /// The name of the choice `value`, as the list shows it.
    pub fn choice_name(&self, value: f64) -> String {
        match self.preset(value) {
            Some(preset) => (preset.name)(),
            None => custom_settings(),
        }
    }

    /// Puts `block`'s list on `value` and sets the values of its preset, on a block of the list's
    /// type, whether in the chain or being created. Custom settings keeps the values as they are.
    pub fn apply(&self, block: &mut Node, value: f64) {
        let list = find(block, self.id).expect("a block of the list's type");
        block.parameters.set(list, value);
        let Some(preset) = self.preset(value) else {
            return;
        };
        for id in self.concerns {
            let setting = find(block, id).expect("a setting of the list's block");
            let value = preset
                .values
                .iter()
                .find(|(named, _)| named == id)
                .map_or(setting.default, |(_, value)| *value);
            block.parameters.set(setting, value);
        }
    }
}

/// The list of the blocks of `processor`, if they have one.
pub fn preset_list(processor: Processor) -> Option<&'static PresetList> {
    LISTS.iter().copied().find(|l| l.processor == processor)
}

/// The name of the first choice of every list.
fn custom_settings() -> String {
    // TRANSLATORS: The first choice of every list of presets: the values as set by hand.
    t("Custom settings")
}

/// The names of the choices of the list of the blocks of `processor`, each at its value's place;
/// Custom settings alone for a type without a list.
pub fn preset_choices(processor: Processor) -> Vec<String> {
    match preset_list(processor) {
        Some(list) => (0..=list.presets.len())
            .map(|place| list.choice_name(place as f64))
            .collect(),
        None => vec![custom_settings()],
    }
}

/// The list whose setting is `id`.
pub(super) fn list_of_setting(id: &str) -> Option<&'static PresetList> {
    LISTS.iter().copied().find(|l| l.id == id)
}

/// Whether `id` is a preset list's own setting, which only sets the others: the engine has nothing
/// to do with it.
pub fn is_preset_list(id: &str) -> bool {
    list_of_setting(id).is_some()
}

/// What setting `id` of `node` to `value` brings with it, `value` already stored: a preset sets
/// its values, and touching one of them makes the list Custom settings.
pub fn follow(node: &mut Node, id: &str, value: f64) {
    if node.kind != NodeKind::Block {
        return;
    }
    let Some(list) = preset_list(node.processor) else {
        return;
    };
    if id == list.id {
        list.apply(node, value);
    } else if list.concerns.contains(&id) {
        let setting = find(node, list.id).expect("the list's own setting");
        node.parameters.set(setting, CUSTOM);
    }
}

/// Puts on Custom settings the list of `node`, just read, when its preset sets another type than the
/// block's: Namplivi 0.2.0 left it there, its compressor's list concerning the studio's settings
/// alone. No other list was recorded beside values its preset does not set.
pub(crate) fn settle(node: &mut Node) {
    let Some(kind) = find(node, COMPRESSOR_TYPE) else {
        return;
    };
    let list = find(node, COMPRESSOR_LIST.id).expect("the list's own setting");
    let chosen = COMPRESSOR_LIST.preset(node.parameters.value(list));
    let sets = |preset: &ListedPreset| {
        let mut values = preset.values.iter();
        values.find(|(id, _)| *id == kind.id).map(|(_, v)| *v)
    };
    if chosen
        .and_then(sets)
        .is_some_and(|v| v != node.parameters.value(kind))
    {
        node.parameters.set(list, CUSTOM);
    }
}

/// A delay preset sets the delay's character; the tempo, the width and the loop model's drive and
/// level stay the player's. A tape darkens and thickens its repeats; a bucket-brigade chip darkens
/// them more; the synced ones follow the tempo.
pub(super) const DELAY_LIST: PresetList = PresetList {
    id: DELAY_PRESET,
    processor: Processor::Delay,
    concerns: &[
        DELAY_MODE,
        DELAY_SYNC,
        DELAY_TIME,
        DELAY_DIVISION,
        DELAY_FEEDBACK,
        DELAY_MIX,
        DELAY_LOW_CUT,
        DELAY_HIGH_CUT,
        DELAY_LOW_FREQUENCY,
        DELAY_LOW_GAIN,
        DELAY_MID_FREQUENCY,
        DELAY_MID_GAIN,
        DELAY_MID_Q,
        DELAY_HIGH_FREQUENCY,
        DELAY_HIGH_GAIN,
    ],
    presets: &[
        ListedPreset {
            // TRANSLATORS: The delay's presets. Slapback: one short echo; Tape echo and Analog
            // darken their repeats like a tape or a bucket-brigade chip.
            name: || t("Slapback"),
            values: &[
                (DELAY_TIME, 110.0),
                (DELAY_FEEDBACK, 10.0),
                (DELAY_MIX, 30.0),
                (DELAY_LOW_CUT, 120.0),
                (DELAY_HIGH_CUT, 6000.0),
            ],
        },
        ListedPreset {
            name: || t("Dotted eighths"),
            values: &[
                (DELAY_SYNC, 1.0),
                (DELAY_DIVISION, DOTTED_EIGHTH),
                (DELAY_FEEDBACK, 35.0),
                (DELAY_MIX, 30.0),
                (DELAY_LOW_CUT, 150.0),
                (DELAY_HIGH_CUT, 8000.0),
            ],
        },
        ListedPreset {
            name: || t("Quarter notes"),
            values: &[(DELAY_SYNC, 1.0), (DELAY_FEEDBACK, 30.0)],
        },
        ListedPreset {
            name: || t("Tape echo"),
            values: &[
                (DELAY_TIME, 330.0),
                (DELAY_FEEDBACK, 45.0),
                (DELAY_MIX, 30.0),
                (DELAY_LOW_CUT, 150.0),
                (DELAY_HIGH_CUT, 4000.0),
                (DELAY_LOW_GAIN, -2.0),
                (DELAY_MID_FREQUENCY, 1500.0),
                (DELAY_MID_GAIN, 3.0),
            ],
        },
        ListedPreset {
            name: || t("Analog"),
            values: &[
                (DELAY_TIME, 300.0),
                (DELAY_FEEDBACK, 40.0),
                (DELAY_MIX, 30.0),
                (DELAY_LOW_CUT, 100.0),
                (DELAY_HIGH_CUT, 2500.0),
                (DELAY_MID_FREQUENCY, 800.0),
                (DELAY_MID_GAIN, 2.0),
            ],
        },
        ListedPreset {
            name: || t("Ping-pong eighths"),
            values: &[
                (DELAY_MODE, PING_PONG),
                (DELAY_SYNC, 1.0),
                (DELAY_DIVISION, EIGHTH),
                (DELAY_FEEDBACK, 40.0),
                (DELAY_MIX, 30.0),
                (DELAY_HIGH_CUT, 9000.0),
            ],
        },
        ListedPreset {
            name: || t("Ambient"),
            values: &[
                (DELAY_MODE, OFFSET),
                (DELAY_TIME, 600.0),
                (DELAY_FEEDBACK, 70.0),
                (DELAY_MIX, 35.0),
                (DELAY_LOW_CUT, 250.0),
                (DELAY_HIGH_CUT, 5000.0),
            ],
        },
        ListedPreset {
            name: || t("Old tape echo"),
            values: &[
                (DELAY_TIME, 380.0),
                (DELAY_FEEDBACK, 40.0),
                (DELAY_MIX, 28.0),
                (DELAY_LOW_CUT, 150.0),
                (DELAY_HIGH_CUT, 3500.0),
                (DELAY_LOW_GAIN, -2.0),
                (DELAY_MID_FREQUENCY, 1500.0),
                (DELAY_MID_GAIN, 2.0),
            ],
        },
        ListedPreset {
            name: || t("Wide dotted eighths"),
            values: &[
                (DELAY_MODE, PING_PONG),
                (DELAY_SYNC, 1.0),
                (DELAY_DIVISION, DOTTED_EIGHTH),
                (DELAY_FEEDBACK, 35.0),
                (DELAY_MIX, 28.0),
                (DELAY_LOW_CUT, 150.0),
                (DELAY_HIGH_CUT, 8000.0),
            ],
        },
        ListedPreset {
            name: || t("Discreet solo delay"),
            values: &[
                (DELAY_TIME, 450.0),
                (DELAY_FEEDBACK, 25.0),
                (DELAY_MIX, 18.0),
                (DELAY_LOW_CUT, 200.0),
                (DELAY_HIGH_CUT, 5000.0),
            ],
        },
    ],
    purpose: || {
        t(
            "Gives the delay a ready-made sound, without changing your tempo. If you then adjust it, the list shows Custom settings.",
        )
    },
};

/// A compressor preset sets its type and that type's settings; the others go to their defaults,
/// and a studio compressor's mix stays the player's.
pub(super) const COMPRESSOR_LIST: PresetList = PresetList {
    id: COMPRESSOR_PRESET,
    processor: Processor::Compressor,
    concerns: &[
        COMPRESSOR_TYPE,
        COMPRESSOR_THRESHOLD,
        COMPRESSOR_RATIO,
        COMPRESSOR_ATTACK,
        COMPRESSOR_RELEASE,
        COMPRESSOR_OUTPUT_GAIN,
        PEDAL_SUSTAIN,
        PEDAL_ATTACK,
        PEDAL_MIX,
        PEDAL_LEVEL,
    ],
    presets: &[
        ListedPreset {
            // TRANSLATORS: The compressor's presets. Light smooths a clean sound; Sustain holds
            // the notes; Squash compresses hard (funk, country); Limiter only holds back the peaks.
            name: || t("Light"),
            values: &[
                (COMPRESSOR_TYPE, STUDIO),
                (COMPRESSOR_THRESHOLD, -24.0),
                (COMPRESSOR_RATIO, 2.0),
                (COMPRESSOR_ATTACK, 20.0),
                (COMPRESSOR_RELEASE, 200.0),
                (COMPRESSOR_OUTPUT_GAIN, 4.0),
            ],
        },
        ListedPreset {
            name: || t("Sustain"),
            values: &[
                (COMPRESSOR_TYPE, STUDIO),
                (COMPRESSOR_THRESHOLD, -30.0),
                (COMPRESSOR_RATIO, 6.0),
                (COMPRESSOR_ATTACK, 5.0),
                (COMPRESSOR_RELEASE, 500.0),
                (COMPRESSOR_OUTPUT_GAIN, 10.0),
            ],
        },
        ListedPreset {
            name: || t("Squash"),
            values: &[
                (COMPRESSOR_TYPE, STUDIO),
                (COMPRESSOR_THRESHOLD, -40.0),
                (COMPRESSOR_RATIO, 12.0),
                (COMPRESSOR_ATTACK, 1.0),
                (COMPRESSOR_RELEASE, 300.0),
                (COMPRESSOR_OUTPUT_GAIN, 18.0),
            ],
        },
        ListedPreset {
            name: || t("Limiter"),
            values: &[
                (COMPRESSOR_TYPE, STUDIO),
                (COMPRESSOR_THRESHOLD, -6.0),
                (COMPRESSOR_RATIO, 20.0),
                (COMPRESSOR_ATTACK, 0.1),
                (COMPRESSOR_RELEASE, 50.0),
                (COMPRESSOR_OUTPUT_GAIN, 0.0),
            ],
        },
        ListedPreset {
            name: || t("Even rhythm"),
            values: &[
                (COMPRESSOR_TYPE, PEDAL),
                (PEDAL_SUSTAIN, 3.5),
                (PEDAL_ATTACK, SLOW),
                (PEDAL_LEVEL, -3.0),
            ],
        },
        ListedPreset {
            name: || t("Long sustain"),
            values: &[
                (COMPRESSOR_TYPE, PEDAL),
                (PEDAL_SUSTAIN, 7.5),
                (PEDAL_ATTACK, FAST),
                (PEDAL_MIX, 85.0),
                (PEDAL_LEVEL, -5.0),
            ],
        },
        ListedPreset {
            name: || t("Steady bass"),
            values: &[
                (COMPRESSOR_TYPE, STUDIO),
                (COMPRESSOR_THRESHOLD, -26.0),
                (COMPRESSOR_RATIO, 4.0),
                (COMPRESSOR_ATTACK, 15.0),
                (COMPRESSOR_RELEASE, 180.0),
                (COMPRESSOR_OUTPUT_GAIN, 1.0),
            ],
        },
    ],
    purpose: || {
        t(
            "Gives the compressor a ready-made sound, with the type that suits it. If you then adjust it, the list shows Custom settings.",
        )
    },
};

/// A boost preset sets its type and its gain.
pub(super) const BOOST_LIST: PresetList = PresetList {
    id: BOOST_PRESET,
    processor: Processor::Gain,
    concerns: &[BOOST_TYPE, GAIN],
    presets: &[
        ListedPreset {
            name: || t("Clean boost"),
            values: &[(BOOST_TYPE, CLEAN), (GAIN, 5.0)],
        },
        ListedPreset {
            name: || t("Treble booster"),
            values: &[(BOOST_TYPE, TREBLE), (GAIN, 9.0)],
        },
        ListedPreset {
            name: || t("Middle push"),
            values: &[(BOOST_TYPE, MID), (GAIN, 7.0)],
        },
    ],
    purpose: || {
        t(
            "Boosts the whole sound, the highs or the mids, with the gain already set. If you then change a setting, the list shows Custom settings.",
        )
    },
};

/// A modulation preset sets its type and its sound; the width, which depends on whether the rig
/// is in stereo, stays the player's.
pub(super) const MODULATION_LIST: PresetList = PresetList {
    id: MODULATION_PRESET,
    processor: Processor::Modulation,
    concerns: &[
        MODULATION_TYPE,
        MODULATION_RATE,
        MODULATION_DEPTH,
        MODULATION_MIX,
        MODULATION_FEEDBACK,
        MODULATION_MANUAL,
        MODULATION_STAGES,
        MODULATION_AGE,
        MODULATION_DRIVE,
        MODULATION_COMPANDER,
    ],
    presets: &[
        ListedPreset {
            name: || t("Slow chorus"),
            values: &[
                (MODULATION_TYPE, CHORUS),
                (MODULATION_RATE, 0.5),
                (MODULATION_DEPTH, 45.0),
                (MODULATION_MIX, 35.0),
                (MODULATION_AGE, 30.0),
            ],
        },
        ListedPreset {
            name: || t("Slow phaser"),
            values: &[
                (MODULATION_TYPE, PHASER),
                (MODULATION_RATE, 0.3),
                (MODULATION_DEPTH, 70.0),
                (MODULATION_MIX, 45.0),
                (MODULATION_FEEDBACK, 30.0),
                (MODULATION_AGE, 20.0),
            ],
        },
        ListedPreset {
            name: || t("Amp tremolo"),
            values: &[
                (MODULATION_TYPE, BIAS_TREMOLO),
                (MODULATION_RATE, 5.0),
                (MODULATION_DEPTH, 55.0),
                (MODULATION_AGE, 20.0),
            ],
        },
    ],
    purpose: || {
        t(
            "Gives the modulation a ready-made sound: a chorus, a phaser or a tremolo. If you then adjust it, the list shows Custom settings.",
        )
    },
};

/// A noise gate preset sets all four of its settings.
pub(super) const GATE_LIST: PresetList = PresetList {
    id: GATE_PRESET,
    processor: Processor::NoiseGate,
    concerns: &[GATE_THRESHOLD, GATE_RELEASE, GATE_HOLD, GATE_RANGE],
    presets: &[
        ListedPreset {
            name: || t("Gentle gate"),
            values: &[
                (GATE_THRESHOLD, -70.0),
                (GATE_RELEASE, 150.0),
                (GATE_HOLD, 60.0),
                (GATE_RANGE, 30.0),
            ],
        },
        ListedPreset {
            name: || t("Tight gate"),
            values: &[
                (GATE_THRESHOLD, -55.0),
                (GATE_RELEASE, 25.0),
                (GATE_HOLD, 15.0),
                (GATE_RANGE, 80.0),
            ],
        },
    ],
    purpose: || {
        t(
            "Chooses how the noise gate closes: gently, for a clean sound, or fast and almost completely, for a distorted one. If you then change a setting, the list shows Custom settings.",
        )
    },
};

/// An equalizer preset sets every band; the bands it names nothing of stay flat.
pub(super) const EQUALIZER_LIST: PresetList = PresetList {
    id: EQUALIZER_PRESET,
    processor: Processor::Equalizer,
    concerns: &[
        EQUALIZER_FREQUENCY[0],
        EQUALIZER_GAIN[0],
        EQUALIZER_FREQUENCY[1],
        EQUALIZER_GAIN[1],
        EQUALIZER_WIDTH[0],
        EQUALIZER_FREQUENCY[2],
        EQUALIZER_GAIN[2],
        EQUALIZER_WIDTH[1],
        EQUALIZER_FREQUENCY[3],
        EQUALIZER_GAIN[3],
        EQUALIZER_WIDTH[2],
        EQUALIZER_FREQUENCY[4],
        EQUALIZER_GAIN[4],
        EQUALIZER_WIDTH[3],
        EQUALIZER_FREQUENCY[5],
        EQUALIZER_GAIN[5],
    ],
    presets: &[
        ListedPreset {
            name: || t("More presence"),
            values: &[
                (EQUALIZER_GAIN[1], -1.5),
                (EQUALIZER_GAIN[4], 3.0),
                (EQUALIZER_GAIN[5], 1.5),
            ],
        },
        ListedPreset {
            name: || t("Tighter bass"),
            values: &[
                (EQUALIZER_GAIN[0], -5.0),
                (EQUALIZER_GAIN[1], -2.0),
                (EQUALIZER_GAIN[3], 1.0),
            ],
        },
        ListedPreset {
            name: || t("Solo middles"),
            values: &[
                (EQUALIZER_GAIN[0], -3.0),
                (EQUALIZER_FREQUENCY[2], 800.0),
                (EQUALIZER_GAIN[2], 3.5),
                (EQUALIZER_GAIN[3], 2.0),
            ],
        },
    ],
    purpose: || {
        t(
            "Gives the equalizer a ready-made correction, for example to stand out in a solo. If you then adjust it, the list shows Custom settings.",
        )
    },
};

/// A stereo widener preset sets its width and the frequency under which it stays mono.
pub(super) const WIDENER_LIST: PresetList = PresetList {
    id: WIDENER_PRESET,
    processor: Processor::StereoWidener,
    concerns: &[WIDENER_WIDTH, WIDENER_SPLIT],
    presets: &[
        ListedPreset {
            name: || t("Slight widening"),
            values: &[(WIDENER_WIDTH, 35.0)],
        },
        ListedPreset {
            name: || t("Headphone widening"),
            values: &[(WIDENER_WIDTH, 80.0), (WIDENER_SPLIT, 180.0)],
        },
    ],
    purpose: || {
        t(
            "Widens the sound a little, or more for playing with headphones. If you then change a setting, the list shows Custom settings.",
        )
    },
};

/// A reverb preset sets the type, the algorithm, with the decay, the damping, the mix and the
/// width. A tail longer than the room's or the hall's needs the digital type or the plate.
pub(super) const REVERB_LIST: PresetList = PresetList {
    id: REVERB_PRESET,
    processor: Processor::Reverb,
    concerns: &[
        REVERB_TYPE,
        REVERB_DECAY,
        REVERB_DAMPING,
        REVERB_MIX,
        REVERB_WIDTH,
    ],
    presets: &[
        ListedPreset {
            // TRANSLATORS: The reverb's presets. Surf spring: a very marked spring; Amp spring: a
            // short, discreet one, like an amplifier's own; Short plate: brief, for a rhythm part;
            // Ambient wash: very long, wide and strong, for ambient sounds; Hall: a concert hall, like the
            // hall reverb of an amplifier.
            name: || t("Small room"),
            values: &[
                (REVERB_TYPE, ROOM),
                (REVERB_DECAY, 30.0),
                (REVERB_DAMPING, 55.0),
                (REVERB_MIX, 20.0),
            ],
        },
        ListedPreset {
            name: || t("Surf spring"),
            values: &[
                (REVERB_TYPE, SPRING),
                (REVERB_DAMPING, 40.0),
                (REVERB_MIX, 35.0),
            ],
        },
        ListedPreset {
            name: || t("Large plate"),
            values: &[
                (REVERB_TYPE, PLATE),
                (REVERB_DECAY, 75.0),
                (REVERB_DAMPING, 40.0),
                (REVERB_MIX, 30.0),
            ],
        },
        ListedPreset {
            name: || t("Amp spring"),
            values: &[
                (REVERB_TYPE, SPRING),
                (REVERB_DECAY, 30.0),
                (REVERB_MIX, 18.0),
            ],
        },
        ListedPreset {
            name: || t("Short plate"),
            values: &[
                (REVERB_TYPE, PLATE),
                (REVERB_DECAY, 35.0),
                (REVERB_DAMPING, 45.0),
                (REVERB_MIX, 20.0),
            ],
        },
        ListedPreset {
            name: || t("Ambient wash"),
            values: &[
                (REVERB_DECAY, 92.0),
                (REVERB_DAMPING, 30.0),
                (REVERB_MIX, 50.0),
            ],
        },
        ListedPreset {
            name: || t("Hall"),
            values: &[
                (REVERB_TYPE, HALL),
                (REVERB_DECAY, 55.0),
                (REVERB_DAMPING, 45.0),
            ],
        },
    ],
    purpose: || {
        t(
            "Gives the reverb a ready-made sound, such as a small room, the spring of an amp or a concert hall. If you then adjust it, the list shows Custom settings.",
        )
    },
};

/// A pitch shifter's presets: a transposition plays alone; a doubling keeps the guitar and adds a
/// fixed interval, more quietly, following no key. The low octave doubling, like an octave pedal,
/// takes a longer window, which follows low notes better.
pub(super) const PITCH_LIST: PresetList = PresetList {
    id: PITCH_PRESET,
    processor: Processor::Pitch,
    concerns: &[PITCH_SHIFT, PITCH_WINDOW, PITCH_MIX],
    presets: &[
        ListedPreset {
            // TRANSLATORS: The pitch shifter's presets. The first four transpose the guitar, which
            // is no longer heard. A doubling keeps the guitar and adds the interval it names to
            // every note, more quietly: above it, except the low octave doubling, an octave under it,
            // like an octave pedal.
            name: || t("Half step down"),
            values: &[(PITCH_SHIFT, -1.0)],
        },
        ListedPreset {
            name: || t("Whole step down"),
            values: &[(PITCH_SHIFT, -2.0)],
        },
        ListedPreset {
            name: || t("Octave below"),
            values: &[(PITCH_SHIFT, -12.0)],
        },
        ListedPreset {
            name: || t("Octave above"),
            values: &[(PITCH_SHIFT, 12.0)],
        },
        ListedPreset {
            name: || t("Octave doubling"),
            values: &[(PITCH_SHIFT, 12.0), (PITCH_MIX, 30.0)],
        },
        ListedPreset {
            name: || t("Low octave doubling"),
            values: &[
                (PITCH_SHIFT, -12.0),
                (PITCH_WINDOW, 40.0),
                (PITCH_MIX, 40.0),
            ],
        },
        ListedPreset {
            name: || t("Fifth doubling"),
            values: &[(PITCH_SHIFT, 7.0), (PITCH_MIX, 30.0)],
        },
        ListedPreset {
            name: || t("Fourth doubling"),
            values: &[(PITCH_SHIFT, 5.0), (PITCH_MIX, 30.0)],
        },
        ListedPreset {
            name: || t("Major third doubling"),
            values: &[(PITCH_SHIFT, 4.0), (PITCH_MIX, 30.0)],
        },
        ListedPreset {
            name: || t("Minor third doubling"),
            values: &[(PITCH_SHIFT, 3.0), (PITCH_MIX, 30.0)],
        },
    ],
    purpose: || {
        t(
            "Transposes your guitar, or doubles each of your notes at a fixed interval. If you then change a setting, the list shows Custom settings.",
        )
    },
};

/// A harmonizer preset sets the added voice; the tonic and the scale are the song's and stay. The
/// presets keep the note played as the root or the melody: a fourth above or a fifth below would
/// make the added note the root.
pub(super) const HARMONIZER_LIST: PresetList = PresetList {
    id: HARMONIZER_PRESET,
    processor: Processor::Harmonizer,
    concerns: &[HARMONIZER_INTERVAL, HARMONIZER_DIRECTION, HARMONIZER_MIX],
    presets: &[
        ListedPreset {
            // TRANSLATORS: The harmonizer's presets: the musical interval of the added voice, and
            // whether it is higher or lower than the note played. Quiet: softer than the guitar.
            name: || t("Third above"),
            values: &[(HARMONIZER_INTERVAL, 3.0), (HARMONIZER_DIRECTION, ABOVE)],
        },
        ListedPreset {
            name: || t("Third below"),
            values: &[(HARMONIZER_INTERVAL, 3.0), (HARMONIZER_DIRECTION, BELOW)],
        },
        ListedPreset {
            name: || t("Sixth above"),
            values: &[(HARMONIZER_INTERVAL, 6.0), (HARMONIZER_DIRECTION, ABOVE)],
        },
        ListedPreset {
            name: || t("Sixth below"),
            values: &[(HARMONIZER_INTERVAL, 6.0), (HARMONIZER_DIRECTION, BELOW)],
        },
        ListedPreset {
            name: || t("Fifth above"),
            values: &[(HARMONIZER_INTERVAL, 5.0), (HARMONIZER_DIRECTION, ABOVE)],
        },
        ListedPreset {
            name: || t("Fourth below"),
            values: &[(HARMONIZER_INTERVAL, 4.0), (HARMONIZER_DIRECTION, BELOW)],
        },
        ListedPreset {
            name: || t("Quiet third above"),
            values: &[
                (HARMONIZER_INTERVAL, 3.0),
                (HARMONIZER_DIRECTION, ABOVE),
                (HARMONIZER_MIX, 30.0),
            ],
        },
    ],
    purpose: || {
        t(
            "Chooses the interval added to your notes, above or below them. If you then change it, the list shows Custom settings. Set the tonic and the scale of your song separately.",
        )
    },
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Every list's choices are Custom settings then its presets, by their places; a preset names
    /// only settings its list concerns, once each, within their limits; each list has its own
    /// setting and its own block type.
    #[test]
    fn every_preset_sets_only_settings_its_list_concerns_within_their_limits() {
        crate::text::with_locale("en", every_list_holds_together);
    }

    fn every_list_holds_together() {
        for list in LISTS {
            let block = Node::block_of(list.processor, "fx");
            let descriptor = find(&block, list.id).expect("the list is a setting of its block");
            assert_eq!(*descriptor, list.descriptor());
            let places: Vec<f64> = (0..=list.presets.len()).map(|i| i as f64).collect();
            let Kind::Choice(choices) = descriptor.kind else {
                panic!("{} is a list", list.id);
            };
            assert_eq!(choices, places, "{}", list.id);
            for preset in list.presets {
                let name = (preset.name)();
                for (i, &(id, value)) in preset.values.iter().enumerate() {
                    assert!(list.concerns.contains(&id), "{name}: {id}");
                    assert!(
                        preset.values[..i].iter().all(|(named, _)| *named != id),
                        "{name}: {id} twice"
                    );
                    let setting = find(&block, id).expect("a setting of the block");
                    assert!(setting.is_valid(value), "{name}: {id} = {value}");
                }
            }
            assert_eq!(
                LISTS
                    .iter()
                    .filter(|l| l.id == list.id || l.processor == list.processor)
                    .count(),
                1
            );
        }
    }

    /// The seven types whose supplied presets became a list's choices.
    const LISTED: [Processor; 7] = [
        Processor::Gain,
        Processor::Delay,
        Processor::Modulation,
        Processor::Compressor,
        Processor::NoiseGate,
        Processor::Equalizer,
        Processor::StereoWidener,
    ];

    /// A setting's value, set as the pane sets it: what it brings with it follows.
    fn set(node: &mut Node, id: &str, value: f64) {
        let setting = find(node, id).expect("a setting of the block");
        node.parameters.set(setting, value);
        follow(node, id, value);
    }

    fn value(node: &Node, id: &str) -> f64 {
        node.parameters
            .value(find(node, id).expect("a setting of the block"))
    }

    /// A valid value of `setting` other than `than`.
    fn other_value(setting: &Descriptor, than: f64) -> f64 {
        match setting.kind {
            Kind::Choice(values) => *values.iter().find(|v| **v != than).unwrap(),
            _ if than < setting.maximum => setting.maximum,
            _ => setting.minimum,
        }
    }

    #[test]
    fn each_of_the_seven_types_shows_its_list_first_on_custom_settings() {
        for processor in LISTED {
            let block = Node::block_of(processor, "fx");
            let list = preset_list(processor).expect("a list");
            assert_eq!(for_node(&block)[0].id, list.id, "{processor:?}");
            assert_eq!(value(&block, list.id), CUSTOM, "{processor:?}");
        }
        // A compressor shows its list in both its types.
        let mut studio = Node::block_of(Processor::Compressor, "fx");
        set(&mut studio, COMPRESSOR_TYPE, STUDIO);
        assert!(is_studio_compressor(&studio));
        assert_eq!(for_node(&studio)[0].id, COMPRESSOR_PRESET);
    }

    /// Each preset sets the values it names and the defaults of the other settings its list
    /// concerns, within their limits, and leaves the rest of the block as it was; touching any
    /// setting it concerns makes the list Custom settings again.
    #[test]
    fn each_preset_sets_its_values_and_touching_one_makes_the_list_custom() {
        for list in LISTS {
            for (place, preset) in list.presets.iter().enumerate() {
                let place = (place + 1) as f64;
                let mut block = Node::block_of(list.processor, "fx");
                // Every setting away from its default, to see what the preset sets and keeps.
                for setting in described_settings(&block) {
                    if setting.id != list.id {
                        let away = other_value(setting, setting.default);
                        block.parameters.set(setting, away);
                    }
                }
                let before = block.clone();
                set(&mut block, list.id, place);
                assert_eq!(value(&block, list.id), place);
                for setting in described_settings(&block) {
                    let id = setting.id;
                    let named = preset.values.iter().find(|(named, _)| *named == id);
                    let expected = match named {
                        Some((_, v)) => *v,
                        None if list.concerns.contains(&id) => setting.default,
                        None if id == list.id => place,
                        None => value(&before, id),
                    };
                    assert_eq!(value(&block, id), expected, "{}: {id}", list.id);
                    assert!(setting.is_valid(value(&block, id)), "{}: {id}", list.id);
                }
                for id in list.concerns {
                    let mut touched = block.clone();
                    let setting = find(&touched, id).unwrap();
                    let other = other_value(setting, value(&touched, id));
                    set(&mut touched, id, other);
                    assert_eq!(value(&touched, list.id), CUSTOM, "{}: {id}", list.id);
                }
                for setting in described_settings(&block) {
                    if setting.id != list.id && !list.concerns.contains(&setting.id) {
                        let mut touched = block.clone();
                        set(
                            &mut touched,
                            setting.id,
                            other_value(setting, value(&block, setting.id)),
                        );
                        assert_eq!(
                            value(&touched, list.id),
                            place,
                            "{}: {}",
                            list.id,
                            setting.id
                        );
                    }
                }
            }
        }
    }

    /// Every setting a block of `block`'s type holds, whichever its compressor type.
    fn described_settings(block: &Node) -> Vec<&'static Descriptor> {
        let mut all: Vec<&'static Descriptor> = Vec::new();
        let mut node = block.clone();
        for kind in [PEDAL, STUDIO] {
            if node.processor == Processor::Compressor {
                let setting = find(&node, COMPRESSOR_TYPE).unwrap();
                node.parameters.set(setting, kind);
            }
            for setting in for_node(&node) {
                if all.iter().all(|d| d.id != setting.id) {
                    all.push(setting);
                }
            }
        }
        all
    }

    /// The choices of each list, Custom settings first, then the presets it had, then the ones
    /// added after them.
    #[test]
    fn each_list_offers_its_presets_in_english_and_in_french() {
        let names = |locale, processor| {
            crate::text::with_locale(locale, || {
                let list = preset_list(processor).unwrap();
                (0..=list.presets.len())
                    .map(|v| list.choice_name(v as f64))
                    .collect::<Vec<String>>()
            })
        };
        let expected: [(Processor, &[&str], &[&str]); 7] = [
            (
                Processor::Gain,
                &[
                    "Custom settings",
                    "Clean boost",
                    "Treble booster",
                    "Middle push",
                ],
                &[
                    "Personnalisé",
                    "Boost clair",
                    "Boost d’aigus",
                    "Boost de médiums",
                ],
            ),
            (
                Processor::Delay,
                &[
                    "Custom settings",
                    "Slapback",
                    "Dotted eighths",
                    "Quarter notes",
                    "Tape echo",
                    "Analog",
                    "Ping-pong eighths",
                    "Ambient",
                    "Old tape echo",
                    "Wide dotted eighths",
                    "Discreet solo delay",
                ],
                &[
                    "Personnalisé",
                    "Slapback",
                    "Croches pointées",
                    "Noires",
                    "Écho à bande",
                    "Analogique",
                    "Croches en ping-pong",
                    "Ambiance",
                    "Vieil écho à bande",
                    "Croches pointées larges",
                    "Delay discret pour solo",
                ],
            ),
            (
                Processor::Modulation,
                &[
                    "Custom settings",
                    "Slow chorus",
                    "Slow phaser",
                    "Amp tremolo",
                ],
                &[
                    "Personnalisé",
                    "Chorus lent",
                    "Phaser lent",
                    "Trémolo d’ampli",
                ],
            ),
            (
                Processor::Compressor,
                &[
                    "Custom settings",
                    "Light",
                    "Sustain",
                    "Squash",
                    "Limiter",
                    "Even rhythm",
                    "Long sustain",
                    "Steady bass",
                ],
                &[
                    "Personnalisé",
                    "Léger",
                    "Sustain",
                    "Squash",
                    "Limiteur",
                    "Rythmique régulière",
                    "Long sustain",
                    "Basse régulière",
                ],
            ),
            (
                Processor::NoiseGate,
                &["Custom settings", "Gentle gate", "Tight gate"],
                &["Personnalisé", "Noise gate doux", "Noise gate serré"],
            ),
            (
                Processor::Equalizer,
                &[
                    "Custom settings",
                    "More presence",
                    "Tighter bass",
                    "Solo middles",
                ],
                &[
                    "Personnalisé",
                    "Plus de présence",
                    "Basses plus serrées",
                    "Médiums pour solo",
                ],
            ),
            (
                Processor::StereoWidener,
                &["Custom settings", "Slight widening", "Headphone widening"],
                &[
                    "Personnalisé",
                    "Léger élargissement",
                    "Élargissement pour casque",
                ],
            ),
        ];
        for (processor, english, french) in expected {
            assert_eq!(names("en", processor), english, "{processor:?}");
            assert_eq!(names("fr", processor), french, "{processor:?}");
        }
    }

    /// A compressor preset sets the type it is of, from either type.
    #[test]
    fn a_compressor_preset_sets_its_type() {
        let mut compressor = Node::block_of(Processor::Compressor, "fx");
        set(&mut compressor, COMPRESSOR_PRESET, LIGHT);
        assert!(is_studio_compressor(&compressor));
        set(&mut compressor, COMPRESSOR_PRESET, EVEN_RHYTHM);
        assert!(!is_studio_compressor(&compressor));
        assert_eq!(value(&compressor, PEDAL_ATTACK), SLOW);
        set(&mut compressor, COMPRESSOR_PRESET, STEADY_BASS);
        assert!(is_studio_compressor(&compressor));
        assert_eq!(value(&compressor, COMPRESSOR_RATIO), 4.0);
        set(&mut compressor, COMPRESSOR_TYPE, PEDAL);
        assert_eq!(value(&compressor, COMPRESSOR_PRESET), CUSTOM);
    }

    /// Each list's help says what its presets do to the sound.
    #[test]
    fn each_list_says_in_its_help_what_its_presets_do() {
        crate::text::with_locale("en", || {
            let helps: Vec<(Processor, String)> = LISTED
                .map(|p| {
                    let block = Node::block_of(p, "fx");
                    let list = &for_node(&block)[0];
                    (p, list.purpose(crate::platform::Platform::Windows))
                })
                .to_vec();
            let said = [
                (Processor::Gain, "the whole sound, the highs or the mids"),
                (Processor::Delay, "without changing your tempo"),
                (Processor::Modulation, "a chorus, a phaser or a tremolo"),
                (Processor::Compressor, "with the type that suits it"),
                (
                    Processor::NoiseGate,
                    "how the noise gate closes: gently, for a clean sound, or fast",
                ),
                (Processor::Equalizer, "a ready-made correction"),
                (
                    Processor::StereoWidener,
                    "Widens the sound a little, or more",
                ),
            ];
            for ((processor, help), (named, words)) in helps.iter().zip(said) {
                assert_eq!(*processor, named);
                assert!(help.contains(words), "{processor:?}: {help}");
                assert!(help.ends_with("the list shows Custom settings."), "{help}");
            }
        });
    }
}
