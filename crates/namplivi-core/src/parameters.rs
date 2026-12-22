//! The settings of a node: each parameter describes itself once, here — its limits, its fine and
//! coarse steps, its default, its unit and how it is written.
//!
//! A parameter is designated by its node's identifier and its own `id`, which survive moves,
//! saves and undo: never by a position in the pane.

use std::collections::BTreeMap;

use crate::chain::{Node, NodeKind, Processor};
use crate::commands::{CommandId, standard_chord};
use crate::dialog_keys::{self, DialogKey};
use crate::impulse::ImpulseResponseAsset;
use crate::model::decimal;
use crate::platform::Platform;
use crate::text::{fill, t};

mod preset_lists;
pub(crate) use preset_lists::settle;
pub use preset_lists::{
    LISTS, ListedPreset, PresetList, follow, is_preset_list, preset_choices, preset_list,
};

pub const GAIN: &str = "gain.db";
pub const BOOST_TYPE: &str = "boost.type";
pub const BOOST_PRESET: &str = "boost.preset";
pub const MODULATION_PRESET: &str = "modulation.preset";
pub const GATE_PRESET: &str = "gate.preset";
pub const EQUALIZER_PRESET: &str = "equalizer.preset";
pub const WIDENER_PRESET: &str = "widener.preset";
pub const TONE_BASS: &str = "nam.tone.bass";
pub const TONE_MIDDLE: &str = "nam.tone.middle";
pub const TONE_TREBLE: &str = "nam.tone.treble";
pub const OUTPUT_MODE: &str = "nam.output.mode";
pub const OUTPUT_GAIN: &str = "nam.output.gain.db";
pub const NAM_MIX: &str = "nam.mix.percent";
pub const DELAY_TIME: &str = "delay.time.ms";
pub const DELAY_FEEDBACK: &str = "delay.feedback.percent";
pub const DELAY_MIX: &str = "delay.mix.percent";
pub const DELAY_MODE: &str = "delay.mode";
pub const DELAY_WIDTH: &str = "delay.width.percent";
pub const DELAY_RIGHT_FIRST: &str = "delay.right.first";
pub const DELAY_SPREAD: &str = "delay.spread.ms";
pub const DELAY_RIGHT_AHEAD: &str = "delay.right.ahead";
pub const DELAY_PRESET: &str = "delay.preset";
pub const DELAY_SYNC: &str = "delay.sync";
pub const DELAY_DIVISION: &str = "delay.division";
pub const DELAY_TEMPO: &str = "delay.tempo.bpm";
pub const DELAY_LOW_CUT: &str = "delay.lowcut.hz";
pub const DELAY_HIGH_CUT: &str = "delay.highcut.hz";
pub const DELAY_LOW_FREQUENCY: &str = "delay.low.hz";
pub const DELAY_LOW_GAIN: &str = "delay.low.db";
pub const DELAY_MID_FREQUENCY: &str = "delay.mid.hz";
pub const DELAY_MID_GAIN: &str = "delay.mid.db";
pub const DELAY_MID_Q: &str = "delay.mid.q";
pub const DELAY_HIGH_FREQUENCY: &str = "delay.high.hz";
pub const DELAY_HIGH_GAIN: &str = "delay.high.db";
pub const DELAY_MODEL_DRIVE: &str = "delay.model.input.db";
pub const DELAY_MODEL_LEVEL: &str = "delay.model.output.db";
pub const REVERB_DECAY: &str = "reverb.decay.percent";
pub const REVERB_DAMPING: &str = "reverb.damping.percent";
pub const REVERB_MIX: &str = "reverb.mix.percent";
pub const REVERB_TYPE: &str = "reverb.type";
pub const REVERB_WIDTH: &str = "reverb.width.percent";
pub const REVERB_PRESET: &str = "reverb.preset";
pub const MODULATION_TYPE: &str = "modulation.type";
pub const MODULATION_RATE: &str = "modulation.rate.hz";
pub const MODULATION_DEPTH: &str = "modulation.depth.percent";
pub const MODULATION_MIX: &str = "modulation.mix.percent";
pub const MODULATION_FEEDBACK: &str = "modulation.feedback.percent";
pub const MODULATION_MANUAL: &str = "modulation.manual.ms";
pub const MODULATION_STAGES: &str = "modulation.stages";
pub const MODULATION_WIDTH: &str = "modulation.width.percent";
pub const MODULATION_AGE: &str = "modulation.age.percent";
pub const MODULATION_DRIVE: &str = "modulation.drive.percent";
pub const MODULATION_COMPANDER: &str = "modulation.compander.percent";
pub const COMPRESSOR_THRESHOLD: &str = "compressor.threshold.db";
pub const COMPRESSOR_RATIO: &str = "compressor.ratio";
pub const COMPRESSOR_ATTACK: &str = "compressor.attack.ms";
pub const COMPRESSOR_RELEASE: &str = "compressor.release.ms";
pub const COMPRESSOR_OUTPUT_GAIN: &str = "compressor.output.gain.db";
pub const COMPRESSOR_MIX: &str = "compressor.mix.percent";
pub const COMPRESSOR_PRESET: &str = "compressor.preset";
pub const COMPRESSOR_TYPE: &str = "compressor.type";
pub const GATE_THRESHOLD: &str = "gate.threshold.db";
pub const GATE_RELEASE: &str = "gate.release.ms";
pub const GATE_HOLD: &str = "gate.hold.ms";
pub const GATE_RANGE: &str = "gate.range.db";
pub const PEDAL_SUSTAIN: &str = "pedal.compressor.sustain";
pub const PEDAL_ATTACK: &str = "pedal.compressor.attack";
pub const PEDAL_MIX: &str = "pedal.compressor.mix.percent";
pub const PEDAL_LEVEL: &str = "pedal.compressor.level.db";
pub const CONVOLUTION_LEVEL: &str = "convolution.level.db";
pub const CONVOLUTION_MIX: &str = "convolution.mix.percent";
pub const WIDENER_WIDTH: &str = "widener.width.percent";
pub const WIDENER_SPLIT: &str = "widener.split.hz";
pub const PITCH_SHIFT: &str = "pitch.semitones";
pub const PITCH_WINDOW: &str = "pitch.window.ms";
pub const PITCH_MIX: &str = "pitch.mix.percent";
/// Whether an attack waits for the delay the block declares.
pub const PITCH_ALIGNED: &str = "pitch.attack.aligned";
pub const PITCH_PRESET: &str = "pitch.preset";
/// A note without its octave, from 0 for C to 11 for B.
pub const HARMONIZER_TONIC: &str = "harmonizer.tonic";
pub const HARMONIZER_SCALE: &str = "harmonizer.scale";
/// Its rank in the scale, as musicians count it: 3 for a third.
pub const HARMONIZER_INTERVAL: &str = "harmonizer.interval";
pub const HARMONIZER_DIRECTION: &str = "harmonizer.direction";
pub const HARMONIZER_MIX: &str = "harmonizer.mix.percent";
pub const HARMONIZER_PRESET: &str = "harmonizer.preset";
/// A MIDI number: under it, the note played gets no voice.
pub const HARMONIZER_LOWEST: &str = "harmonizer.lowest.note";
/// Checked, the voice takes its interval pure, 5/4 of the note for a major third.
pub const HARMONIZER_JUST: &str = "harmonizer.just";
/// The frequency of A 4 that the notes played are named by.
pub const HARMONIZER_REFERENCE: &str = "harmonizer.reference.hz";
/// The time the added voice takes from one note to the next, 0 for a jump.
pub const HARMONIZER_GLIDE: &str = "harmonizer.glide.ms";
/// What the added voice's highs are raised by, lowered below 0.
pub const HARMONIZER_TONE: &str = "harmonizer.tone.db";
/// Whether the added voice keeps the guitar's spectral envelope.
pub const HARMONIZER_FORMANTS: &str = "harmonizer.formants";
/// Whether the notes played are recognized on the chain's input rather than on the sound reaching the block.
pub const HARMONIZER_DETECT_CLEAN: &str = "harmonizer.detect.clean";
/// An equalizer's frequencies, from its low shelf to its high shelf.
pub const EQUALIZER_FREQUENCY: [&str; 6] = [
    "equalizer.band1.hz",
    "equalizer.band2.hz",
    "equalizer.band3.hz",
    "equalizer.band4.hz",
    "equalizer.band5.hz",
    "equalizer.band6.hz",
];
pub const EQUALIZER_GAIN: [&str; 6] = [
    "equalizer.band1.db",
    "equalizer.band2.db",
    "equalizer.band3.db",
    "equalizer.band4.db",
    "equalizer.band5.db",
    "equalizer.band6.db",
];
/// The widths of the four bands between the shelves.
pub const EQUALIZER_WIDTH: [&str; 4] = [
    "equalizer.band2.q",
    "equalizer.band3.q",
    "equalizer.band4.q",
    "equalizer.band5.q",
];
pub const PAN: &str = "lane.pan";
pub const INVERT: &str = "lane.invert";
pub const MUTE: &str = "lane.mute";
pub const SOLO: &str = "lane.solo";
pub const LANE_DELAY: &str = "lane.delay.ms";
pub const COMPENSATE: &str = "parallel.compensate";
/// The volume of the whole chain, over all its blocks: no node holds it.
pub const CHAIN_VOLUME: &str = "chain.volume.db";
pub const INPUT_MAXIMUM_LEVEL: &str = "input.maximum.dbu";
pub const TUNER_UNDER: &str = "tuner.under";
pub const TUNER_WAVE: &str = "tuner.wave";
pub const TUNER_REFERENCE: &str = "tuner.reference.hz";
pub const TUNER_THRESHOLD: &str = "tuner.threshold.cents";
pub const TUNER_HOLD: &str = "tuner.hold.ms";
pub const TUNER_TONE: &str = "tuner.tone.db";
pub const TUNER_BASE: &str = "tuner.base.db";
pub const TUNER_OCTAVE_ONE: &str = "tuner.octave.one.db";
pub const TUNER_OCTAVE_TWO: &str = "tuner.octave.two.db";

/// The output modes of a NAM block, as the engine numbers them.
pub const RAW: f64 = 0.0;
pub const NORMALIZED: f64 = 1.0;

/// The boost's types, as the engine numbers them.
pub const CLEAN: f64 = 0.0;
pub const TREBLE: f64 = 1.0;
pub const MID: f64 = 2.0;

/// The delay's modes, as the engine numbers them.
pub const NORMAL: f64 = 0.0;
pub const PING_PONG: f64 = 1.0;
pub const OFFSET: f64 = 2.0;

/// The note values a synced delay plays, as the engine numbers them, from the whole note to the
/// thirty-second.
pub const DIVISIONS: [f64; 14] = [
    0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0,
];
pub const QUARTER: f64 = 5.0;
pub const DOTTED_EIGHTH: f64 = 7.0;
pub const EIGHTH: f64 = 8.0;

/// The places of the delay's presets in its list (`preset_lists`), as files record them.
pub const DELAY_CUSTOM: f64 = 0.0;
pub const SLAPBACK: f64 = 1.0;
pub const DOTTED_EIGHTHS: f64 = 2.0;
pub const QUARTER_NOTES: f64 = 3.0;
pub const TAPE_ECHO: f64 = 4.0;
pub const ANALOG: f64 = 5.0;
pub const PING_PONG_EIGHTHS: f64 = 6.0;
pub const AMBIENT: f64 = 7.0;
pub const OLD_TAPE_ECHO: f64 = 8.0;
pub const WIDE_DOTTED_EIGHTHS: f64 = 9.0;
pub const DISCREET_SOLO_DELAY: f64 = 10.0;

/// The reverb's types, as the engine numbers them.
pub const DIGITAL: f64 = 0.0;
pub const ROOM: f64 = 1.0;
pub const PLATE: f64 = 2.0;
pub const SPRING: f64 = 3.0;
pub const HALL: f64 = 4.0;

/// The places of the reverb's presets in its list (`preset_lists`), as files record them.
pub const SMALL_ROOM: f64 = 1.0;
pub const SURF_SPRING: f64 = 2.0;
pub const LARGE_PLATE: f64 = 3.0;
pub const AMP_SPRING: f64 = 4.0;
pub const SHORT_PLATE: f64 = 5.0;
pub const AMBIENT_WASH: f64 = 6.0;
pub const HALL_PRESET: f64 = 7.0;

/// A modulation's types, as the engine numbers them: three around a bucket-brigade delay's voices,
/// then the flanger, the phaser, the vibrato and three tremolos.
pub const CHORUS: f64 = 0.0;
pub const THREE_VOICE_CHORUS: f64 = 1.0;
pub const FLANGER: f64 = 2.0;
pub const PHASER: f64 = 3.0;
pub const VIBRATO: f64 = 4.0;
pub const OPTICAL_TREMOLO: f64 = 5.0;
pub const BIAS_TREMOLO: f64 = 6.0;
pub const HARMONIC_TREMOLO: f64 = 7.0;
/// A phaser's stages: 4, 6, 8 or 12.
const STAGES: [f64; 4] = [0.0, 1.0, 2.0, 3.0];

/// The compressor's types: a pedal's few settings, or a studio compressor's.
pub const PEDAL: f64 = 0.0;
pub const STUDIO: f64 = 1.0;

/// The places of the compressor's presets in its list (`preset_lists`), as files record them;
/// Custom settings is at 0 in every list.
pub const CUSTOM: f64 = 0.0;
pub const LIGHT: f64 = 1.0;
pub const SUSTAIN: f64 = 2.0;
pub const SQUASH: f64 = 3.0;
pub const LIMITER: f64 = 4.0;
pub const EVEN_RHYTHM: f64 = 5.0;
pub const LONG_SUSTAIN: f64 = 6.0;
pub const STEADY_BASS: f64 = 7.0;

/// The pedal compressor's attacks, as the engine numbers them.
pub const FAST: f64 = 0.0;
pub const SLOW: f64 = 1.0;

/// What plays under the tuner's reference tone, in the engine's numbering
/// (`NampliviTunerSettings`).
pub const UNDER_CHAIN: f64 = 0.0;
pub const UNDER_GUITAR: f64 = 1.0;
pub const UNDER_NOTHING: f64 = 2.0;

/// The tuner's waveforms, in the engine's numbering (`NampliviTunerSettings`).
pub const SQUARE: f64 = 0.0;
pub const SAWTOOTH: f64 = 1.0;
pub const SINE: f64 = 2.0;
pub const TRIANGLE: f64 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    None,
    Decibels,
    /// Decibels relative to full scale: a level, not a change of level.
    DecibelsFullScale,
    /// Decibels relative to 0.775 volt: the level of an electric signal.
    DecibelsUnloaded,
    Milliseconds,
    Hertz,
    BeatsPerMinute,
    Percent,
    /// Hundredths of a semitone: how far a note is from another.
    Cents,
    Semitones,
    /// A place between left and right, from -1 (all left) to 1 (all right), written as a
    /// percentage with its side.
    Side,
}

impl Unit {
    /// How a value is written after its number.
    fn symbol(self) -> &'static str {
        match self {
            Unit::None => "",
            Unit::Decibels => "dB",
            Unit::DecibelsFullScale => "dBFS",
            Unit::DecibelsUnloaded => "dBu",
            Unit::Milliseconds => "ms",
            Unit::Hertz => "Hz",
            Unit::BeatsPerMinute => "BPM",
            Unit::Percent | Unit::Side => "%",
            Unit::Cents => "cents",
            // A word, in the language's own: [`semitones_text`].
            Unit::Semitones => "",
        }
    }

    /// How the unit is said in the field's name.
    fn spoken(self) -> Option<String> {
        match self {
            Unit::None | Unit::Side => None,
            Unit::Decibels => Some(t("decibels")),
            Unit::DecibelsFullScale => Some(t("decibels full scale")),
            Unit::DecibelsUnloaded => Some("dBu".to_string()),
            Unit::Milliseconds => Some(t("milliseconds")),
            Unit::Hertz => Some(t("hertz")),
            Unit::BeatsPerMinute => Some(t("beats per minute")),
            Unit::Percent => Some(t("percent")),
            Unit::Cents => Some(t("cents")),
            Unit::Semitones => Some(t("semitones")),
        }
    }
}

/// How a value is set: typed in a field, ticked in a box, or chosen in a list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Continuous,
    /// Typed in a field like a continuous value, in whole numbers only.
    Whole,
    Boolean,
    /// One of these values.
    Choice(&'static [f64]),
    /// Chosen in a list of models, by its place there: [`MODEL_IN_FOLDER`].
    FolderModel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Descriptor {
    pub id: &'static str,
    pub unit: Unit,
    pub minimum: f64,
    pub maximum: f64,
    pub default: f64,
    pub fine: f64,
    pub coarse: f64,
    pub kind: Kind,
    pub activity: Activity,
    /// The value a setting that starts otherwise in the plugin starts at there. It is then recorded
    /// as soon as it is set, even where it starts, to follow the chain from one place to the other.
    pub in_plugin: Option<f64>,
    /// What holds the setting: a lane's gain and a boost's share the id `gain.db` with a NAM
    /// block's input gain, which the engine and saved projects read, but a lane's acts after the
    /// lane's blocks and a boost's sets how much it boosts.
    holder: Holder,
}

/// When a setting acts on the sound. An inactive setting keeps its value; the pane shows it
/// unavailable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Activity {
    Always,
    /// Only while the setting `id` of the same node holds one of these values.
    While(&'static str, &'static [f64]),
    /// Only while the node has a NAM model: a delay's loop model.
    WithModel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holder {
    Block,
    Boost,
    Lane,
    Chain,
}

/// A typed value that is not a number within the limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

const fn continuous(
    id: &'static str,
    unit: Unit,
    (minimum, maximum, default): (f64, f64, f64),
    (fine, coarse): (f64, f64),
) -> Descriptor {
    Descriptor {
        id,
        unit,
        minimum,
        maximum,
        default,
        fine,
        coarse,
        kind: Kind::Continuous,
        activity: Activity::Always,
        in_plugin: None,
        holder: Holder::Block,
    }
}

const fn boolean(id: &'static str) -> Descriptor {
    Descriptor {
        id,
        unit: Unit::None,
        minimum: 0.0,
        maximum: 1.0,
        default: 0.0,
        fine: 1.0,
        coarse: 1.0,
        kind: Kind::Boolean,
        activity: Activity::Always,
        in_plugin: None,
        holder: Holder::Block,
    }
}

const fn tone(id: &'static str) -> Descriptor {
    continuous(id, Unit::None, (0.0, 10.0, 5.0), (0.1, 1.0))
}

const INPUT_GAIN: Descriptor = continuous(GAIN, Unit::Decibels, (-60.0, 24.0, 0.0), (0.1, 1.0));

/// A boost's preset, then its type, which sets its character, then the gain it doses: the NAM
/// block's input gain, so a boost given a model keeps its gain. A new boost starts at +6 dB, to be
/// heard.
static BOOST: [Descriptor; 3] = [
    preset_lists::BOOST_LIST.descriptor(),
    Descriptor {
        id: BOOST_TYPE,
        unit: Unit::None,
        minimum: CLEAN,
        maximum: MID,
        default: CLEAN,
        fine: 1.0,
        coarse: 1.0,
        kind: Kind::Choice(&[CLEAN, TREBLE, MID]),
        activity: Activity::Always,
        in_plugin: None,
        holder: Holder::Block,
    },
    Descriptor {
        default: 6.0,
        holder: Holder::Boost,
        ..INPUT_GAIN
    },
];

/// `descriptor`, acting only while the setting `id` of its node holds one of `values`.
const fn acting_while(
    descriptor: Descriptor,
    id: &'static str,
    values: &'static [f64],
) -> Descriptor {
    Descriptor {
        activity: Activity::While(id, values),
        ..descriptor
    }
}

/// `descriptor`, acting only while its block has a NAM model.
const fn with_model(descriptor: Descriptor) -> Descriptor {
    Descriptor {
        activity: Activity::WithModel,
        ..descriptor
    }
}

/// A delay's EQ band's gain, from -12 to +12 dB.
const fn band_gain(id: &'static str) -> Descriptor {
    continuous(id, Unit::Decibels, (-12.0, 12.0, 0.0), (0.1, 1.0))
}

/// The delay's preset first, which sets the others; then its mode, which says which stereo
/// settings act; its time, by hand or synced to the tempo; then the EQ of its repeats and its loop
/// model's drive and level.
static DELAY: [Descriptor; 23] = [
    preset_lists::DELAY_LIST.descriptor(),
    Descriptor {
        id: DELAY_MODE,
        unit: Unit::None,
        minimum: NORMAL,
        maximum: OFFSET,
        default: NORMAL,
        fine: 1.0,
        coarse: 1.0,
        kind: Kind::Choice(&[NORMAL, PING_PONG, OFFSET]),
        activity: Activity::Always,
        in_plugin: None,
        holder: Holder::Block,
    },
    boolean(DELAY_SYNC),
    acting_while(
        continuous(
            DELAY_TIME,
            Unit::Milliseconds,
            (1.0, 2000.0, 400.0),
            (1.0, 10.0),
        ),
        DELAY_SYNC,
        &[0.0],
    ),
    acting_while(
        Descriptor {
            id: DELAY_DIVISION,
            unit: Unit::None,
            minimum: 0.0,
            maximum: 13.0,
            default: QUARTER,
            fine: 1.0,
            coarse: 1.0,
            kind: Kind::Choice(&DIVISIONS),
            activity: Activity::Always,
            in_plugin: None,
            holder: Holder::Block,
        },
        DELAY_SYNC,
        &[1.0],
    ),
    acting_while(
        continuous(
            DELAY_TEMPO,
            Unit::BeatsPerMinute,
            (20.0, 300.0, 120.0),
            (0.1, 1.0),
        ),
        DELAY_SYNC,
        &[1.0],
    ),
    continuous(DELAY_FEEDBACK, Unit::Percent, (0.0, 95.0, 25.0), (0.1, 1.0)),
    continuous(DELAY_MIX, Unit::Percent, (0.0, 100.0, 25.0), (0.1, 1.0)),
    acting_while(
        continuous(DELAY_WIDTH, Unit::Percent, (0.0, 100.0, 100.0), (0.1, 1.0)),
        DELAY_MODE,
        &[PING_PONG, OFFSET],
    ),
    acting_while(boolean(DELAY_RIGHT_FIRST), DELAY_MODE, &[PING_PONG]),
    acting_while(
        Descriptor {
            kind: Kind::Whole,
            ..continuous(
                DELAY_SPREAD,
                Unit::Milliseconds,
                (0.0, 1000.0, 20.0),
                (1.0, 10.0),
            )
        },
        DELAY_MODE,
        &[OFFSET],
    ),
    acting_while(boolean(DELAY_RIGHT_AHEAD), DELAY_MODE, &[OFFSET]),
    continuous(
        DELAY_LOW_CUT,
        Unit::Hertz,
        (20.0, 1000.0, 20.0),
        (1.0, 10.0),
    ),
    continuous(
        DELAY_HIGH_CUT,
        Unit::Hertz,
        (1000.0, 20000.0, 20000.0),
        (10.0, 100.0),
    ),
    continuous(
        DELAY_LOW_FREQUENCY,
        Unit::Hertz,
        (50.0, 500.0, 200.0),
        (1.0, 10.0),
    ),
    band_gain(DELAY_LOW_GAIN),
    continuous(
        DELAY_MID_FREQUENCY,
        Unit::Hertz,
        (200.0, 5000.0, 1000.0),
        (10.0, 100.0),
    ),
    band_gain(DELAY_MID_GAIN),
    continuous(DELAY_MID_Q, Unit::None, (0.3, 4.0, 0.7), (0.1, 0.5)),
    continuous(
        DELAY_HIGH_FREQUENCY,
        Unit::Hertz,
        (1000.0, 10000.0, 4000.0),
        (10.0, 100.0),
    ),
    band_gain(DELAY_HIGH_GAIN),
    with_model(continuous(
        DELAY_MODEL_DRIVE,
        Unit::Decibels,
        (-24.0, 24.0, 0.0),
        (0.1, 1.0),
    )),
    with_model(continuous(
        DELAY_MODEL_LEVEL,
        Unit::Decibels,
        (-24.0, 24.0, 0.0),
        (0.1, 1.0),
    )),
];

/// The reverb's preset first, which sets its type and the others.
static REVERB: [Descriptor; 6] = [
    preset_lists::REVERB_LIST.descriptor(),
    Descriptor {
        id: REVERB_TYPE,
        unit: Unit::None,
        minimum: DIGITAL,
        maximum: HALL,
        default: DIGITAL,
        fine: 1.0,
        coarse: 1.0,
        kind: Kind::Choice(&[DIGITAL, ROOM, PLATE, SPRING, HALL]),
        activity: Activity::Always,
        in_plugin: None,
        holder: Holder::Block,
    },
    continuous(REVERB_DECAY, Unit::Percent, (0.0, 100.0, 50.0), (0.1, 1.0)),
    continuous(
        REVERB_DAMPING,
        Unit::Percent,
        (0.0, 100.0, 50.0),
        (0.1, 1.0),
    ),
    continuous(REVERB_MIX, Unit::Percent, (0.0, 100.0, 25.0), (0.1, 1.0)),
    continuous(REVERB_WIDTH, Unit::Percent, (0.0, 100.0, 100.0), (0.1, 1.0)),
];

/// The types around a bucket-brigade delay: they have its compander.
const BUCKET_TYPES: &[f64] = &[CHORUS, THREE_VOICE_CHORUS, FLANGER, VIBRATO];

/// A modulation's preset first, then its type: it says which of the settings after Rate and Depth
/// act. Age, Drive and Compander are the circuit's character: its bandwidth, noise and drift, its
/// saturation, and its compander's squash and breath.
static MODULATION: [Descriptor; 12] = [
    preset_lists::MODULATION_LIST.descriptor(),
    Descriptor {
        id: MODULATION_TYPE,
        unit: Unit::None,
        minimum: CHORUS,
        maximum: HARMONIC_TREMOLO,
        default: CHORUS,
        fine: 1.0,
        coarse: 1.0,
        kind: Kind::Choice(&[
            CHORUS,
            THREE_VOICE_CHORUS,
            FLANGER,
            PHASER,
            VIBRATO,
            OPTICAL_TREMOLO,
            BIAS_TREMOLO,
            HARMONIC_TREMOLO,
        ]),
        activity: Activity::Always,
        in_plugin: None,
        holder: Holder::Block,
    },
    continuous(MODULATION_RATE, Unit::Hertz, (0.05, 10.0, 0.8), (0.01, 0.1)),
    continuous(
        MODULATION_DEPTH,
        Unit::Percent,
        (0.0, 100.0, 50.0),
        (0.1, 1.0),
    ),
    acting_while(
        continuous(
            MODULATION_MIX,
            Unit::Percent,
            (0.0, 100.0, 50.0),
            (0.1, 1.0),
        ),
        MODULATION_TYPE,
        &[CHORUS, THREE_VOICE_CHORUS, FLANGER, PHASER],
    ),
    acting_while(
        continuous(
            MODULATION_FEEDBACK,
            Unit::Percent,
            (-95.0, 95.0, 0.0),
            (0.1, 1.0),
        ),
        MODULATION_TYPE,
        &[FLANGER, PHASER],
    ),
    acting_while(
        continuous(
            MODULATION_MANUAL,
            Unit::Milliseconds,
            (0.2, 10.0, 2.0),
            (0.01, 0.1),
        ),
        MODULATION_TYPE,
        &[FLANGER],
    ),
    acting_while(
        Descriptor {
            id: MODULATION_STAGES,
            unit: Unit::None,
            minimum: 0.0,
            maximum: 3.0,
            default: 0.0,
            fine: 1.0,
            coarse: 1.0,
            kind: Kind::Choice(&STAGES),
            activity: Activity::Always,
            in_plugin: None,
            holder: Holder::Block,
        },
        MODULATION_TYPE,
        &[PHASER],
    ),
    acting_while(
        continuous(
            MODULATION_WIDTH,
            Unit::Percent,
            (0.0, 100.0, 100.0),
            (0.1, 1.0),
        ),
        MODULATION_TYPE,
        &[CHORUS, THREE_VOICE_CHORUS],
    ),
    continuous(
        MODULATION_AGE,
        Unit::Percent,
        (0.0, 100.0, 50.0),
        (0.1, 1.0),
    ),
    acting_while(
        continuous(
            MODULATION_DRIVE,
            Unit::Percent,
            (0.0, 100.0, 25.0),
            (0.1, 1.0),
        ),
        MODULATION_TYPE,
        &[
            CHORUS,
            THREE_VOICE_CHORUS,
            FLANGER,
            PHASER,
            VIBRATO,
            BIAS_TREMOLO,
        ],
    ),
    acting_while(
        continuous(
            MODULATION_COMPANDER,
            Unit::Percent,
            (0.0, 100.0, 50.0),
            (0.1, 1.0),
        ),
        MODULATION_TYPE,
        BUCKET_TYPES,
    ),
];

/// A compressor's type, which chooses the settings it shows after it.
const COMPRESSOR_KIND: Descriptor = Descriptor {
    id: COMPRESSOR_TYPE,
    unit: Unit::None,
    minimum: PEDAL,
    maximum: STUDIO,
    default: PEDAL,
    fine: 1.0,
    coarse: 1.0,
    kind: Kind::Choice(&[PEDAL, STUDIO]),
    activity: Activity::Always,
    in_plugin: None,
    holder: Holder::Block,
};

const STUDIO_THRESHOLD: Descriptor = continuous(
    COMPRESSOR_THRESHOLD,
    Unit::DecibelsFullScale,
    (-60.0, 0.0, -18.0),
    (0.1, 1.0),
);
const STUDIO_RATIO: Descriptor =
    continuous(COMPRESSOR_RATIO, Unit::None, (1.0, 20.0, 4.0), (0.1, 1.0));
const STUDIO_ATTACK: Descriptor = continuous(
    COMPRESSOR_ATTACK,
    Unit::Milliseconds,
    (0.1, 100.0, 10.0),
    (0.1, 1.0),
);
const STUDIO_RELEASE: Descriptor = continuous(
    COMPRESSOR_RELEASE,
    Unit::Milliseconds,
    (10.0, 2000.0, 100.0),
    (1.0, 10.0),
);
const STUDIO_OUTPUT_GAIN: Descriptor = continuous(
    COMPRESSOR_OUTPUT_GAIN,
    Unit::Decibels,
    (-24.0, 24.0, 0.0),
    (0.1, 1.0),
);
const STUDIO_MIX: Descriptor = continuous(
    COMPRESSOR_MIX,
    Unit::Percent,
    (0.0, 100.0, 100.0),
    (0.1, 1.0),
);

/// A compressor set like a pedal: the engine derives threshold, ratio, times and makeup from these.
const PEDAL_SUSTAIN_SETTING: Descriptor =
    continuous(PEDAL_SUSTAIN, Unit::None, (0.0, 10.0, 5.0), (0.1, 1.0));
const PEDAL_ATTACK_SETTING: Descriptor = Descriptor {
    id: PEDAL_ATTACK,
    unit: Unit::None,
    minimum: FAST,
    maximum: SLOW,
    default: FAST,
    fine: 1.0,
    coarse: 1.0,
    kind: Kind::Choice(&[FAST, SLOW]),
    activity: Activity::Always,
    in_plugin: None,
    holder: Holder::Block,
};
const PEDAL_MIX_SETTING: Descriptor =
    continuous(PEDAL_MIX, Unit::Percent, (0.0, 100.0, 100.0), (0.1, 1.0));
const PEDAL_LEVEL_SETTING: Descriptor =
    continuous(PEDAL_LEVEL, Unit::Decibels, (-24.0, 24.0, 0.0), (0.1, 1.0));

/// `first` then `then`, in one array of their two lengths.
const fn joined<const N: usize>(first: &[Descriptor], then: &[Descriptor]) -> [Descriptor; N] {
    assert!(first.len() + then.len() == N);
    let mut all = [COMPRESSOR_KIND; N];
    let mut i = 0;
    while i < N {
        all[i] = if i < first.len() {
            first[i]
        } else {
            then[i - first.len()]
        };
        i += 1;
    }
    all
}

const PEDAL_SETTINGS: [Descriptor; 4] = [
    PEDAL_SUSTAIN_SETTING,
    PEDAL_ATTACK_SETTING,
    PEDAL_MIX_SETTING,
    PEDAL_LEVEL_SETTING,
];

const STUDIO_SETTINGS: [Descriptor; 6] = [
    STUDIO_THRESHOLD,
    STUDIO_RATIO,
    STUDIO_ATTACK,
    STUDIO_RELEASE,
    STUDIO_OUTPUT_GAIN,
    STUDIO_MIX,
];

/// What every compressor shows first: its preset, which may set its type, then its type.
const COMPRESSOR_FIRST: [Descriptor; 2] =
    [preset_lists::COMPRESSOR_LIST.descriptor(), COMPRESSOR_KIND];

/// What a compressor of the type Pedal shows.
static COMPRESSOR_PEDAL: [Descriptor; 6] = joined(&COMPRESSOR_FIRST, &PEDAL_SETTINGS);

/// What a compressor of the type Studio shows.
static COMPRESSOR_STUDIO: [Descriptor; 8] = joined(&COMPRESSOR_FIRST, &STUDIO_SETTINGS);

/// Every setting a compressor holds, whichever its type: each type keeps its values while the
/// other is shown.
static COMPRESSOR_HELD: [Descriptor; 12] = joined(&COMPRESSOR_STUDIO, &PEDAL_SETTINGS);

static NOISE_GATE: [Descriptor; 5] = [
    preset_lists::GATE_LIST.descriptor(),
    continuous(
        GATE_THRESHOLD,
        Unit::DecibelsFullScale,
        (-100.0, 0.0, -80.0),
        (0.1, 1.0),
    ),
    continuous(
        GATE_RELEASE,
        Unit::Milliseconds,
        (5.0, 500.0, 50.0),
        (1.0, 10.0),
    ),
    continuous(
        GATE_HOLD,
        Unit::Milliseconds,
        (0.0, 200.0, 20.0),
        (1.0, 10.0),
    ),
    continuous(GATE_RANGE, Unit::Decibels, (20.0, 80.0, 80.0), (0.1, 1.0)),
];

/// A convolution's level, in the steps of a block's gain, then its mix, by the reverb's and the
/// delay's law. At 0 dB the response plays as loud as on a NAM block. The mix's default fits a
/// cabinet; a new block with a longer response starts at [`start_convolution_mix`].
static CONVOLUTION: [Descriptor; 2] = [
    continuous(
        CONVOLUTION_LEVEL,
        Unit::Decibels,
        (-24.0, 24.0, 0.0),
        (0.1, 1.0),
    ),
    continuous(
        CONVOLUTION_MIX,
        Unit::Percent,
        (0.0, 100.0, 100.0),
        (0.1, 1.0),
    ),
];

const fn band_frequency(id: &'static str, default: f64, steps: (f64, f64)) -> Descriptor {
    continuous(id, Unit::Hertz, (20.0, 20000.0, default), steps)
}

const fn band_level(id: &'static str) -> Descriptor {
    continuous(id, Unit::Decibels, (-15.0, 15.0, 0.0), (0.1, 1.0))
}

const fn band_width(id: &'static str, default: f64) -> Descriptor {
    continuous(id, Unit::None, (0.1, 10.0, default), (0.1, 0.5))
}

/// An equalizer's preset, then band after band, all flat: a low shelf, four bells and a high shelf.
static EQUALIZER: [Descriptor; 17] = [
    preset_lists::EQUALIZER_LIST.descriptor(),
    band_frequency(EQUALIZER_FREQUENCY[0], 100.0, (1.0, 10.0)),
    band_level(EQUALIZER_GAIN[0]),
    band_frequency(EQUALIZER_FREQUENCY[1], 250.0, (1.0, 10.0)),
    band_level(EQUALIZER_GAIN[1]),
    band_width(EQUALIZER_WIDTH[0], 1.0),
    band_frequency(EQUALIZER_FREQUENCY[2], 650.0, (10.0, 100.0)),
    band_level(EQUALIZER_GAIN[2]),
    band_width(EQUALIZER_WIDTH[1], 1.0),
    band_frequency(EQUALIZER_FREQUENCY[3], 1600.0, (10.0, 100.0)),
    band_level(EQUALIZER_GAIN[3]),
    band_width(EQUALIZER_WIDTH[2], 1.0),
    band_frequency(EQUALIZER_FREQUENCY[4], 3500.0, (10.0, 100.0)),
    band_level(EQUALIZER_GAIN[4]),
    band_width(EQUALIZER_WIDTH[3], 1.4),
    band_frequency(EQUALIZER_FREQUENCY[5], 8000.0, (10.0, 100.0)),
    band_level(EQUALIZER_GAIN[5]),
];

static STEREO_WIDENER: [Descriptor; 3] = [
    preset_lists::WIDENER_LIST.descriptor(),
    continuous(WIDENER_WIDTH, Unit::Percent, (0.0, 100.0, 60.0), (0.1, 1.0)),
    continuous(
        WIDENER_SPLIT,
        Unit::Hertz,
        (32.5, 520.0, 130.0),
        (1.0, 10.0),
    ),
];

/// A pitch shifter's preset first, which sets the others; then its transposition, stepped by
/// semitones and octaves, its window, which sets its delay, and its mix; last, whether its attacks
/// wait for that delay, checked from the start in the plugin ([`Descriptor::start`]).
static PITCH: [Descriptor; 5] = [
    preset_lists::PITCH_LIST.descriptor(),
    continuous(
        PITCH_SHIFT,
        Unit::Semitones,
        (-24.0, 24.0, 0.0),
        (1.0, 12.0),
    ),
    Descriptor {
        id: PITCH_WINDOW,
        unit: Unit::None,
        minimum: 20.0,
        maximum: 60.0,
        default: 30.0,
        fine: 1.0,
        coarse: 1.0,
        kind: Kind::Choice(&[20.0, 30.0, 40.0, 60.0]),
        activity: Activity::Always,
        in_plugin: None,
        holder: Holder::Block,
    },
    continuous(PITCH_MIX, Unit::Percent, (0.0, 100.0, 100.0), (0.1, 1.0)),
    // The plugin's host takes back the delay a pitch shifter declares, and a take played again falls in
    // time only if its attacks wait for it; in the application nothing takes it back, and they come at
    // once. The plugin alone starts it so too (`plugin/state_package.cpp`).
    Descriptor {
        in_plugin: Some(1.0),
        ..boolean(PITCH_ALIGNED)
    },
];

/// A setting chosen in a list of whole values, held by the block.
const fn harmonizer_list(
    id: &'static str,
    (minimum, maximum, default): (f64, f64, f64),
    values: &'static [f64],
) -> Descriptor {
    Descriptor {
        id,
        unit: Unit::None,
        minimum,
        maximum,
        default,
        fine: 1.0,
        coarse: 1.0,
        kind: Kind::Choice(values),
        activity: Activity::Always,
        in_plugin: None,
        holder: Holder::Block,
    }
}

/// The values of a harmonizer's scale, as files record them.
pub const MAJOR: f64 = 0.0;
pub const NATURAL_MINOR: f64 = 1.0;
pub const DORIAN: f64 = 2.0;
pub const HARMONIC_MINOR: f64 = 3.0;

/// The values of a harmonizer's direction, as files record them.
pub const ABOVE: f64 = 0.0;
pub const BELOW: f64 = 1.0;

/// The lowest note harmonized, G sharp 1 to the E of a guitar's 24th fret: from the first, the lowest
/// the engine finds, every note gets a voice (`engine/effects/harmonizer.h`).
const HARMONIZER_LOWEST_NOTES: [f64; 57] = {
    let mut notes = [0.0; 57];
    let mut i = 0;
    while i < notes.len() {
        notes[i] = (32 + i) as f64;
        i += 1;
    }
    notes
};

/// A harmonizer's preset first, which sets its voice and its mix; its key, then the voice it adds, then its mix, then what refines it,
/// then how the voice moves and sounds. A new one is on E natural minor, a guitar's own key, a third above; the settings after
/// the reference pitch start where the sound is the first harmonizer's.
static HARMONIZER: [Descriptor; 13] = [
    preset_lists::HARMONIZER_LIST.descriptor(),
    harmonizer_list(
        HARMONIZER_TONIC,
        (0.0, 11.0, 4.0),
        &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0],
    ),
    harmonizer_list(
        HARMONIZER_SCALE,
        (MAJOR, HARMONIC_MINOR, NATURAL_MINOR),
        &[MAJOR, NATURAL_MINOR, DORIAN, HARMONIC_MINOR],
    ),
    harmonizer_list(HARMONIZER_INTERVAL, (3.0, 6.0, 3.0), &[3.0, 4.0, 5.0, 6.0]),
    harmonizer_list(HARMONIZER_DIRECTION, (ABOVE, BELOW, ABOVE), &[ABOVE, BELOW]),
    continuous(
        HARMONIZER_MIX,
        Unit::Percent,
        (0.0, 100.0, 50.0),
        (0.1, 1.0),
    ),
    harmonizer_list(
        HARMONIZER_LOWEST,
        (32.0, 88.0, 32.0),
        &HARMONIZER_LOWEST_NOTES,
    ),
    boolean(HARMONIZER_JUST),
    continuous(
        HARMONIZER_REFERENCE,
        Unit::Hertz,
        (392.0, 494.0, 440.0),
        (0.1, 1.0),
    ),
    continuous(
        HARMONIZER_GLIDE,
        Unit::Milliseconds,
        (0.0, 1000.0, 0.0),
        (1.0, 10.0),
    ),
    continuous(
        HARMONIZER_TONE,
        Unit::Decibels,
        (-12.0, 12.0, 0.0),
        (0.1, 1.0),
    ),
    boolean(HARMONIZER_FORMANTS),
    boolean(HARMONIZER_DETECT_CLEAN),
];

/// Each band's width, from the low shelf to the high shelf: a shelf has none.
const EQUALIZER_BAND_WIDTH: [Option<&str>; 6] = [
    None,
    Some(EQUALIZER_WIDTH[0]),
    Some(EQUALIZER_WIDTH[1]),
    Some(EQUALIZER_WIDTH[2]),
    Some(EQUALIZER_WIDTH[3]),
    None,
];

/// The descriptor of the frequency of the band `id`, a band's gain or width, belongs to; none for any
/// other setting.
fn band_of(id: &str) -> Option<&'static Descriptor> {
    let band = EQUALIZER_GAIN
        .iter()
        .position(|gain| *gain == id)
        .or_else(|| {
            EQUALIZER_BAND_WIDTH
                .iter()
                .position(|width| *width == Some(id))
        })?;
    described(&EQUALIZER, EQUALIZER_FREQUENCY[band])
}

/// An equalizer's band without a width, which raises or lowers all the sound on one side of its
/// frequency.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shelf {
    Low,
    High,
}

/// The shelf whose frequency or gain `id` is; none for a bell's setting or any other setting.
fn shelf_of(id: &str) -> Option<Shelf> {
    let band = EQUALIZER_FREQUENCY
        .iter()
        .position(|frequency| *frequency == id)
        .or_else(|| EQUALIZER_GAIN.iter().position(|gain| *gain == id))?;
    if EQUALIZER_BAND_WIDTH[band].is_some() {
        return None;
    }
    // The shelf under every band with a width is the low one.
    if EQUALIZER_BAND_WIDTH[..band].iter().all(Option::is_none) {
        Some(Shelf::Low)
    } else {
        Some(Shelf::High)
    }
}

/// A NAM block's settings, in the order they are read and tabbed through.
static NAM: [Descriptor; 7] = [
    INPUT_GAIN,
    continuous(OUTPUT_GAIN, Unit::Decibels, (-40.0, 40.0, 0.0), (0.1, 1.0)),
    tone(TONE_BASS),
    tone(TONE_MIDDLE),
    tone(TONE_TREBLE),
    Descriptor {
        id: OUTPUT_MODE,
        unit: Unit::None,
        minimum: 0.0,
        maximum: 1.0,
        default: RAW,
        fine: 1.0,
        coarse: 1.0,
        kind: Kind::Choice(&[RAW, NORMALIZED]),
        activity: Activity::Always,
        in_plugin: None,
        holder: Holder::Block,
    },
    continuous(NAM_MIX, Unit::Percent, (0.0, 100.0, 100.0), (0.1, 1.0)),
];

/// The list of the models in the folder of a NAM block's own (`folder_models`), described as the
/// settings beside which it stands. No node holds it, so nothing saves it: its values are places in
/// the list.
pub static MODEL_IN_FOLDER: Descriptor = Descriptor {
    id: "nam.model.in.folder",
    unit: Unit::None,
    minimum: 0.0,
    maximum: 0.0,
    default: 0.0,
    fine: 1.0,
    coarse: 1.0,
    kind: Kind::FolderModel,
    activity: Activity::WithModel,
    in_plugin: None,
    holder: Holder::Block,
};

const fn on_lane(descriptor: Descriptor) -> Descriptor {
    Descriptor {
        holder: Holder::Lane,
        ..descriptor
    }
}

/// The volume of the whole chain. The engine applies it before the output's limit, and not to the tuner.
pub static VOLUME: Descriptor = Descriptor {
    holder: Holder::Chain,
    ..continuous(CHAIN_VOLUME, Unit::Decibels, (-60.0, 24.0, 0.0), (0.1, 1.0))
};

/// A lane's settings, applied after its blocks, in reading order.
static LANE: [Descriptor; 6] = [
    on_lane(continuous(
        GAIN,
        Unit::Decibels,
        (-60.0, 24.0, 0.0),
        (0.1, 1.0),
    )),
    on_lane(continuous(PAN, Unit::Side, (-1.0, 1.0, 0.0), (0.01, 0.1))),
    on_lane(boolean(INVERT)),
    on_lane(boolean(MUTE)),
    on_lane(boolean(SOLO)),
    on_lane(continuous(
        LANE_DELAY,
        Unit::Milliseconds,
        (0.0, 250.0, 0.0),
        (0.1, 1.0),
    )),
];

/// A parallel section's setting: its lanes are aligned in time and in polarity unless it is turned off.
static SECTION: [Descriptor; 1] = [Descriptor {
    default: 1.0,
    ..boolean(COMPENSATE)
}];

/// The level in dBu that reaches the maximum of the interface's input (`sound_settings`): the
/// machine's, not a block's. It may not be known, and has no default. Copied from a data sheet, it is
/// only entered: no key steps it.
pub static INPUT_MAXIMUM: Descriptor = continuous(
    INPUT_MAXIMUM_LEVEL,
    Unit::DecibelsUnloaded,
    (-20.0, 40.0, 0.0),
    (0.0, 0.0),
);

/// The tuner's settings that are numbers or a choice, in the order of its dialog: they belong to
/// the application, not to a block. The dialog's boxes are `tuner::TunerSettings`'s own.
pub static TUNER: [Descriptor; 9] = [
    Descriptor {
        id: TUNER_UNDER,
        unit: Unit::None,
        minimum: UNDER_CHAIN,
        maximum: UNDER_NOTHING,
        default: UNDER_NOTHING,
        fine: 1.0,
        coarse: 1.0,
        kind: Kind::Choice(&[UNDER_NOTHING, UNDER_GUITAR, UNDER_CHAIN]),
        activity: Activity::Always,
        in_plugin: None,
        holder: Holder::Block,
    },
    Descriptor {
        id: TUNER_WAVE,
        unit: Unit::None,
        minimum: SQUARE,
        maximum: TRIANGLE,
        default: SAWTOOTH,
        fine: 1.0,
        coarse: 1.0,
        kind: Kind::Choice(&[SQUARE, SAWTOOTH, SINE, TRIANGLE]),
        activity: Activity::Always,
        in_plugin: None,
        holder: Holder::Block,
    },
    continuous(
        TUNER_REFERENCE,
        Unit::Hertz,
        (400.0, 480.0, 440.0),
        (0.1, 1.0),
    ),
    continuous(TUNER_THRESHOLD, Unit::Cents, (1.0, 10.0, 3.0), (0.1, 1.0)),
    Descriptor {
        kind: Kind::Whole,
        ..continuous(
            TUNER_HOLD,
            Unit::Milliseconds,
            (50.0, 500.0, 100.0),
            (10.0, 50.0),
        )
    },
    continuous(TUNER_TONE, Unit::Decibels, (-60.0, 6.0, -18.0), (0.5, 3.0)),
    continuous(TUNER_BASE, Unit::Decibels, (-60.0, 0.0, -12.0), (0.5, 3.0)),
    continuous(
        TUNER_OCTAVE_ONE,
        Unit::Decibels,
        (-60.0, 0.0, -8.0),
        (0.5, 3.0),
    ),
    continuous(
        TUNER_OCTAVE_TWO,
        Unit::Decibels,
        (-60.0, 0.0, -6.0),
        (0.5, 3.0),
    ),
];

/// The settings `node` shows, in reading order: a block's follow its processor, and a
/// compressor's its type.
pub fn for_node(node: &Node) -> &'static [Descriptor] {
    match node.kind {
        NodeKind::Block => match node.processor {
            Processor::Nam => &NAM,
            Processor::Gain => &BOOST,
            Processor::Delay => &DELAY,
            Processor::Reverb => &REVERB,
            Processor::Modulation => &MODULATION,
            Processor::Compressor if is_studio_compressor(node) => &COMPRESSOR_STUDIO,
            Processor::Compressor => &COMPRESSOR_PEDAL,
            Processor::NoiseGate => &NOISE_GATE,
            Processor::Convolution => &CONVOLUTION,
            Processor::Equalizer => &EQUALIZER,
            Processor::StereoWidener => &STEREO_WIDENER,
            Processor::Pitch => &PITCH,
            Processor::Harmonizer => &HARMONIZER,
        },
        NodeKind::Section => &SECTION,
        NodeKind::Lane => &LANE,
    }
}

/// Whether `node` is a compressor block of the type Studio, which the engine plays as its
/// compressor; one of the type Pedal plays as its pedal compressor.
pub fn is_studio_compressor(node: &Node) -> bool {
    node.kind == NodeKind::Block
        && node.processor == Processor::Compressor
        && node.parameters.value(&COMPRESSOR_KIND) == STUDIO
}

/// The mix a new convolution block playing `response` starts at: the descriptor's default for a
/// cabinet, which replaces the sound, the reverb block's default for a room or a reverb, which adds
/// to it.
fn convolution_mix(response: &ImpulseResponseAsset) -> f64 {
    if response.cabinet {
        described(&CONVOLUTION, CONVOLUTION_MIX)
    } else {
        // A room's response starts like the Reverb block: one default for both.
        described(&REVERB, REVERB_MIX)
    }
    .expect("a described mix")
    .default
}

/// Sets the mix of `block`, a new convolution block, to the one `response` starts at.
pub fn start_convolution_mix(block: &mut Node, response: &ImpulseResponseAsset) {
    let mix = find(block, CONVOLUTION_MIX).expect("a convolution block holds a mix");
    block.parameters.set(mix, convolution_mix(response));
}

/// A harmonizer's settings that follow the song rather than the sound: no preset sets them.
pub const SONG_SETTINGS: [&str; 4] = [
    HARMONIZER_TONIC,
    HARMONIZER_SCALE,
    HARMONIZER_REFERENCE,
    HARMONIZER_LOWEST,
];

/// Whether a reset puts back a harmonizer's [`SONG_SETTINGS`] too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Song {
    Reset,
    Kept,
}

/// Whether one of `block`'s [`SONG_SETTINGS`] is away from its start: a reset that keeps them
/// then differs from one that does not.
pub fn song_changed(block: &Node) -> bool {
    reset(block, Song::Kept) != reset(block, Song::Reset)
}

/// `block`'s settings as resetting them leaves them: those of its preset when its list is on one,
/// else the values it starts with, a harmonizer's [`SONG_SETTINGS`] kept as they are when `song`
/// says so. Every value the preset does not set goes back to its start, never
/// touched, so that one whose start depends on the place follows the place again. A convolution
/// block's mix starts where its response puts it, and a NAM block with a model keeps its output
/// mode: the gear type that gave it its start is not kept. Its name, files and bypass stay.
pub fn reset(block: &Node, song: Song) -> Node {
    let mut reset = block.clone();
    let list = preset_lists::preset_list(block.processor).filter(|_| block.kind == NodeKind::Block);
    let chosen = list.map(|list| {
        let setting = find(block, list.id).expect("the list's own setting");
        block.parameters.value(setting)
    });
    reset.parameters.forget_given();
    if let Some(response) = &block.impulse_response
        && block.processor == Processor::Convolution
    {
        start_convolution_mix(&mut reset, response);
    }
    if block.model.is_some()
        && let Some(mode) = find(block, OUTPUT_MODE)
    {
        reset.parameters.set(mode, block.parameters.value(mode));
    } else {
        reset.output_mode_chosen = false;
    }
    if let (Some(list), Some(chosen)) = (list, chosen) {
        list.apply(&mut reset, chosen);
    }
    if song == Song::Kept {
        for id in SONG_SETTINGS {
            if let Some(setting) = find(block, id) {
                reset
                    .parameters
                    .set(setting, block.parameters.value(setting));
            }
        }
    }
    reset
}

/// What is asked before a harmonizer's settings are put back while one of its
/// [`SONG_SETTINGS`] is away from its start.
pub fn song_reset_question() -> String {
    // TRANSLATORS: Asked before a harmonizer's settings are reset. Yes resets these four too, No
    // resets only the others. The names are those of the four settings in the harmonizer's pane.
    t("Also reset the song settings: tonic, scale, reference pitch and lowest note?")
}

/// What is said once a block's settings are put back.
pub fn reset_text() -> String {
    t("Settings reset.")
}

/// Whether the Preset list of `node` is on one of its presets, not on Custom settings.
pub fn on_a_preset(node: &Node) -> bool {
    preset_lists::preset_list(node.processor)
        .and_then(|list| find(node, list.id))
        .is_some_and(|list| node.parameters.value(list) != CUSTOM)
}

/// Every setting `node` holds: those it shows, and a compressor's of its other type too.
fn held(node: &Node) -> &'static [Descriptor] {
    match (node.kind, node.processor) {
        (NodeKind::Block, Processor::Compressor) => &COMPRESSOR_HELD,
        _ => for_node(node),
    }
}

/// The descriptor `id` of `node`, if `node` holds that setting, shown or not.
pub fn find(node: &Node, id: &str) -> Option<&'static Descriptor> {
    described(held(node), id)
}

/// The descriptor `id` among `settings`.
fn described(settings: &'static [Descriptor], id: &str) -> Option<&'static Descriptor> {
    settings.iter().find(|d| d.id == id)
}

/// Whether `descriptor`, a setting of `node`, acts on the sound with the node's other values.
pub fn is_active(node: &Node, descriptor: &Descriptor) -> bool {
    match descriptor.activity {
        Activity::Always => true,
        Activity::While(id, values) => find(node, id)
            .is_some_and(|governing| values.contains(&node.parameters.value(governing))),
        Activity::WithModel => node.model.is_some(),
    }
}

/// Rounds away the binary noise of a sum of decimal steps; typed digits up to the ninth decimal
/// are kept.
pub(crate) fn decimal_round(value: f64) -> f64 {
    // Adding zero turns -0 into 0, which is written without a sign.
    (value * 1e9).round() / 1e9 + 0.0
}

impl Descriptor {
    /// The value of the setting in `place` as long as the user never set it.
    pub fn start(&self, place: HeardIn) -> f64 {
        match place {
            HeardIn::Plugin => self.in_plugin.unwrap_or(self.default),
            HeardIn::Application => self.default,
        }
    }

    pub fn is_valid(&self, value: f64) -> bool {
        value.is_finite()
            && value >= self.minimum
            && value <= self.maximum
            && match self.kind {
                Kind::Continuous => true,
                Kind::Whole => value.fract() == 0.0,
                Kind::Boolean => value == 0.0 || value == 1.0,
                Kind::Choice(values) => values.contains(&value),
                Kind::FolderModel => false,
            }
    }

    /// The value one fine step, or one coarse step, from `value` in `direction` (1 up, -1
    /// down), within the limits. A box or a list goes to its next value.
    pub fn step(&self, value: f64, direction: i32, coarse: bool) -> f64 {
        let up = direction > 0;
        match self.kind {
            Kind::Continuous | Kind::Whole => {
                let step = if coarse { self.coarse } else { self.fine };
                let next = decimal_round(value + f64::from(direction.signum()) * step);
                next.clamp(self.minimum, self.maximum)
            }
            Kind::Boolean => {
                if up {
                    1.0
                } else {
                    0.0
                }
            }
            Kind::Choice(values) => {
                let next = if up {
                    values.iter().copied().find(|v| *v > value)
                } else {
                    values.iter().rev().copied().find(|v| *v < value)
                };
                next.unwrap_or(value)
            }
            Kind::FolderModel => value,
        }
    }

    /// What the setting is for, in one sentence: the start of its help, with the chords of
    /// `platform`.
    pub fn purpose(&self, platform: Platform) -> String {
        if let Some(list) = preset_lists::list_of_setting(self.id) {
            return (list.purpose)();
        }
        if let Some(shelf) = shelf_of(self.id) {
            return match (shelf, EQUALIZER_FREQUENCY.contains(&self.id)) {
                (Shelf::Low, true) => {
                    t("Sets the frequency under which this shelf raises or lowers all the sound.")
                }
                (Shelf::High, true) => {
                    t("Sets the frequency above which this shelf raises or lowers all the sound.")
                }
                (Shelf::Low, false) => t(
                    "Raises or lowers all the sound under this shelf's frequency; at 0 dB it is off.",
                ),
                (Shelf::High, false) => t(
                    "Raises or lowers all the sound above this shelf's frequency; at 0 dB it is off.",
                ),
            };
        }
        match (self.id, self.holder) {
            (CHAIN_VOLUME, _) => {
                let key = |id| {
                    standard_chord(id, platform)
                        .map_or_else(String::new, |chord| chord.written(platform))
                };
                fill(
                    &t(
                        // TRANSLATORS: {0} and {1} are the keys that lower and raise it, {2} the change one press makes, as in "1 dB".
                        "Sets the volume of the whole chain, over the volumes of its blocks and lanes. Lowered, it ends the clipping of the output. From anywhere in the window, the {0} key lowers it and the {1} key raises it, by {2}.",
                    ),
                    &[
                        &key(CommandId::LowerVolume),
                        &key(CommandId::RaiseVolume),
                        &volume_step_text(),
                    ],
                )
            }
            (GAIN, Holder::Lane) => t("Sets the lane's level in the mix of its parallel section."),
            (GAIN, Holder::Boost) => {
                t("Sets how much the boost raises the level, to push what follows it.")
            }
            (GAIN, Holder::Block) => {
                t("Sets how hard the signal drives the model: the more gain, the more saturation.")
            }
            (OUTPUT_GAIN, _) => t(
                "Sets the block's level after the model and its impulse response, to match it with the other blocks.",
            ),
            (id, _) if id == MODEL_IN_FOLDER.id => t(
                "Chooses the model among those of the same folder, in alphabetical order: each choice loads it.",
            ),
            (TONE_BASS, _) => t("Raises or lowers the low frequencies of the model's sound."),
            (TONE_MIDDLE, _) => t("Raises or lowers the middle frequencies of the model's sound."),
            (TONE_TREBLE, _) => t("Raises or lowers the high frequencies of the model's sound."),
            (OUTPUT_MODE, _) => t(
                "Raw plays the model at the level it was recorded at; Normalized brings its loudness to a common level, so that models can be compared. With the maximum input level set, a block that plays into another NAM model gives it its real level instead, in either mode, when both models declare their levels.",
            ),
            (NAM_MIX, _) => t(
                "Sets the balance between the sound that enters the block, before its input gain, and the model's sound: at 0 % the input alone, at 100 % the model alone.",
            ),
            (BOOST_TYPE, _) => t(
                "Sets the boost's character: Clean only raises the level; Treble cuts the bass and Middle stresses the middle frequencies, both saturating softly.",
            ),
            (DELAY_TIME, _) => t("Sets the time between a note and its echo."),
            (DELAY_FEEDBACK, _) => t(
                "Sets how much of each echo comes back as a new one: the more, the longer the repeats last.",
            ),
            (DELAY_MIX, _) => t(
                "Sets the balance between the original sound and the echoes: at the minimum the original alone, at the maximum the echoes alone.",
            ),
            (DELAY_MODE, _) => t(
                "Chooses how the echoes use the two sides: Normal leaves the sound where it is; Ping-pong sends the echoes from one side to the other; Offset delays one side a little more than the other.",
            ),
            (DELAY_WIDTH, _) => t(
                "Sets how far apart the echoes of the two sides sit, in Ping-pong and Offset: at the minimum they meet in the middle.",
            ),
            (DELAY_RIGHT_FIRST, _) => {
                t("In Ping-pong, starts the echoes on the right instead of the left.")
            }
            (DELAY_SPREAD, _) => t(
                "In Offset, sets how much later the echo of one side comes than the other's: a little widens the echo, more splits it in two.",
            ),
            (DELAY_RIGHT_AHEAD, _) => t(
                "In Offset, makes the echo on the right come first instead of the one on the left.",
            ),
            (DELAY_SYNC, _) => t(
                "Makes the time a note value at the tempo: the music software's when the delay plays in it, otherwise the delay's own.",
            ),
            (DELAY_DIVISION, _) => {
                t("Chooses the note value the echoes follow, synced to the tempo.")
            }
            (DELAY_TEMPO, _) => {
                t("Sets the tempo the synced echoes follow when no music software gives its own.")
            }
            (DELAY_LOW_CUT, _) => t(
                "Removes the low frequencies under this one from the echoes, a little more at each repeat; at 20 Hz it is off.",
            ),
            (DELAY_HIGH_CUT, _) => t(
                "Removes the high frequencies over this one from the echoes, a little more at each repeat, as on a tape or an analog delay; at 20000 Hz it is off.",
            ),
            (DELAY_LOW_FREQUENCY, _) => {
                t("Sets where the echoes' low shelf starts: it acts under this frequency.")
            }
            (DELAY_LOW_GAIN, _) => t(
                "Raises or lowers the echoes' low frequencies, again at each repeat; at 0 dB it is off.",
            ),
            (DELAY_MID_FREQUENCY, _) => t("Sets the center of the echoes' middle band."),
            (DELAY_MID_GAIN, _) => t(
                "Raises or lowers the echoes' middle frequencies, again at each repeat; at 0 dB it is off.",
            ),
            (DELAY_MID_Q, _) => {
                t("Sets how narrow the middle band is: low is wide and gentle, high is narrow.")
            }
            (DELAY_HIGH_FREQUENCY, _) => {
                t("Sets where the echoes' high shelf starts: it acts over this frequency.")
            }
            (DELAY_HIGH_GAIN, _) => t(
                "Raises or lowers the echoes' high frequencies, again at each repeat; at 0 dB it is off.",
            ),
            (DELAY_MODEL_DRIVE, _) => t(
                "Sets how hard the echoes drive the delay's loop model, a NAM model they pass through at each repeat: the more, the more it saturates.",
            ),
            (DELAY_MODEL_LEVEL, _) => t(
                "Raises or lowers the echoes after the loop model, which already plays them back at the level they went in.",
            ),
            (REVERB_TYPE, _) => t(
                "Chooses the character of the reverb: digital, a room, a plate, a spring or a concert hall.",
            ),
            (REVERB_DECAY, _) => t("Sets how long the reverb lasts."),
            (REVERB_DAMPING, _) => t(
                "Sets how fast the high frequencies fade in the reverb: the more, the darker it sounds.",
            ),
            (REVERB_MIX, _) => t("Sets the balance between the original sound and the reverb."),
            (REVERB_WIDTH, _) => t(
                "Sets how far the reverb spreads to the left and right: at the minimum it stays in the centre; the original sound does not move.",
            ),
            (MODULATION_TYPE, _) => t(
                "Chooses the effect: chorus, three-voice chorus, flanger, phaser, vibrato, or an optical, bias or harmonic tremolo; the settings that act change with it.",
            ),
            (MODULATION_RATE, _) => t("Sets how fast the effect sweeps, in cycles per second."),
            (MODULATION_DEPTH, _) => {
                t("Sets how far the effect sweeps: at the minimum it stays still.")
            }
            (MODULATION_MIX, _) => t(
                "Sets the balance between the original sound and the effect's: at the minimum the original alone.",
            ),
            (MODULATION_FEEDBACK, _) => t(
                "Sets how much of the flanger's or phaser's sound comes back into it, below 0 upside down: the more, the sharper its ring.",
            ),
            (MODULATION_MANUAL, _) => t(
                "Sets the flanger's delay at the middle of its sweep: short is high and metallic, long is low and hollow.",
            ),
            (MODULATION_STAGES, _) => t(
                "Chooses how many stages the phaser has: more stages, more notches and a thicker sweep.",
            ),
            (MODULATION_WIDTH, _) => t(
                "Sets how far apart the chorus's voices sit to the left and right: at the minimum they meet in the middle.",
            ),
            (MODULATION_AGE, _) => t(
                "Sets how worn the circuit is: the more, the darker and noisier its delay, and the more its sweep and its parts wander; at 0 it is clean.",
            ),
            (MODULATION_DRIVE, _) => t(
                "Sets how hard the sound drives the circuit: the more, the more it saturates, at about the same level.",
            ),
            (MODULATION_COMPANDER, _) => t(
                "Sets how much the circuit squashes the sound before its delay and expands it after: the more, the more the effect breathes and its hiss rises and falls with the playing.",
            ),
            (COMPRESSOR_TYPE, _) => t(
                "Chooses between a pedal compressor, with a few simple settings, and a studio compressor, with all of them; the settings that follow change with it, and each type keeps its values.",
            ),
            (PEDAL_SUSTAIN, _) => {
                t("Sets how much the compressor evens out the level and holds the notes.")
            }
            (PEDAL_ATTACK, _) => {
                t("Fast catches the start of each note; Slow lets the attack of the pick through.")
            }
            (PEDAL_MIX, _) | (COMPRESSOR_MIX, _) => {
                t("Sets the balance between the original sound and the compressed one.")
            }
            (PEDAL_LEVEL, _) => t(
                "Sets the compressor's output level, to make up for the level the compression takes away.",
            ),
            (COMPRESSOR_THRESHOLD, _) => {
                t("Sets the level above which the compressor starts lowering the sound.")
            }
            (COMPRESSOR_RATIO, _) => t(
                "Sets how strongly the level over the threshold is reduced: at 4, 4 dB over the threshold come out as 1 dB.",
            ),
            (COMPRESSOR_ATTACK, _) => {
                t("Sets how fast the compressor reacts once the level goes over the threshold.")
            }
            (COMPRESSOR_RELEASE, _) => t(
                "Sets how fast the compressor lets go once the level falls back under the threshold.",
            ),
            (COMPRESSOR_OUTPUT_GAIN, _) => t(
                "Raises or lowers the level after the compression, to make up for the level it takes away.",
            ),
            (GATE_THRESHOLD, _) => t(
                "Sets the level the signal must reach for the gate to open; under it, the gate closes and silences the noise.",
            ),
            (GATE_RELEASE, _) => {
                t("Sets how fast the gate closes once the signal falls under the threshold.")
            }
            (GATE_HOLD, _) => t(
                "Sets how long the gate stays open after the signal falls under the threshold, so that the ends of notes are not cut.",
            ),
            (GATE_RANGE, _) => t("Sets how much the gate lowers the sound while it is closed."),
            (CONVOLUTION_LEVEL, _) => t(
                "Raises or lowers the level of the impulse response alone; the original sound does not change.",
            ),
            (CONVOLUTION_MIX, _) => t(
                "Sets the balance between the original sound and the impulse response: at the minimum the original alone, at the maximum the response alone.",
            ),
            (id, _) if EQUALIZER_FREQUENCY.contains(&id) => {
                t("Sets the frequency this band raises or lowers the sound around.")
            }
            (id, _) if EQUALIZER_GAIN.contains(&id) => {
                t("Raises or lowers the band; at 0 dB it is off.")
            }
            (id, _) if EQUALIZER_WIDTH.contains(&id) => {
                t("Sets how narrow the band is: low is wide and gentle, high is narrow.")
            }
            (WIDENER_WIDTH, _) => t(
                "Sets how far the sound spreads between left and right: at 0% it passes as it came.",
            ),
            (WIDENER_SPLIT, _) => t(
                "Sets the frequency under which the sound stays in the centre; what is above it spreads.",
            ),
            (PITCH_SHIFT, _) => t(
                "Sets how far the sound is transposed, down or up: 12 semitones make an octave. Part of a semitone can be typed.",
            ),
            (PITCH_WINDOW, _) => t(
                "Sets how much of the sound the block looks at to transpose it: a longer window follows low notes better and delays the sound more.",
            ),
            (PITCH_MIX, _) => t(
                "Sets the balance between the original sound and the transposed one: at the minimum the original alone, at the maximum the transposed one alone.",
            ),
            (PITCH_ALIGNED, _) => t(
                "Unchecked, a note comes under your fingers as early as it can. Checked, it falls in time when you play back a take in your music software, but comes later while you play.",
            ),
            (HARMONIZER_TONIC, _) => t(
                "Sets the note the scale of the song starts on: E for a song in E minor. The added voice stays in that scale.",
            ),
            (HARMONIZER_SCALE, _) => {
                t("Sets the scale of the song, which the added voice takes its notes from.")
            }
            (HARMONIZER_INTERVAL, _) => t(
                "Sets how far the added voice is from the note played, in notes of the scale, both counted: a third is two notes further. The number of semitones changes with the note.",
            ),
            (HARMONIZER_DIRECTION, _) => {
                t("Sets whether the added voice is higher or lower than the note played.")
            }
            (HARMONIZER_MIX, _) => t(
                "Sets the balance between the original sound and the added voice: at the minimum the original alone, at the maximum the voice alone.",
            ),
            (HARMONIZER_REFERENCE, _) => t(
                "Sets the frequency of the A your guitar is tuned to, so that the harmonizer recognizes the notes you play: 440 hertz in the usual tuning.",
            ),
            (HARMONIZER_JUST, _) => t(
                "Checked, the added voice takes its interval pure, at 5/4 of the frequency of the note played for a major third, and blends with it without beating. Unchecked, it takes the interval of a tuned guitar.",
            ),
            (HARMONIZER_LOWEST, _) => t(
                "Sets the lowest note that gets a voice: under it, the original sound alone is heard, so that a riff on the low strings stays without harmony. At the lowest, every note gets one.",
            ),
            (HARMONIZER_GLIDE, _) => t(
                "Sets the time the added voice takes to slide from one note to the next; at 0 it jumps at once.",
            ),
            (HARMONIZER_TONE, _) => t(
                "Darkens the added voice below 0 dB and brightens it above, by lowering or raising its highs; the guitar does not change.",
            ),
            (HARMONIZER_FORMANTS, _) => t(
                "Checked, the added voice keeps the timbre of the guitar instead of growing thinner as it goes up or duller as it goes down.",
            ),
            (HARMONIZER_DETECT_CLEAN, _) => t(
                "Checked, the harmonizer recognizes the note on the guitar as it enters the chain, before any block, and still transposes the sound that reaches it: useful behind a distortion.",
            ),
            (PAN, _) => {
                let written = |id: CommandId| {
                    standard_chord(id, platform)
                        .expect("a pan chord")
                        .written(platform)
                };
                fill(
                    &t(
                        "At the centre, both sides play at full volume. Towards one side, the other side gets quieter, down to silence at 100%. The lane's stereo sound is kept. {0} and {1} move it from the chain, {2} brings it back to the centre.",
                    ),
                    &[
                        &written(CommandId::PanLeft),
                        &written(CommandId::PanRight),
                        &written(CommandId::CentrePan),
                    ],
                )
            }
            (INVERT, _) => t(
                "Turns the lane's waveform upside down, for two lanes that cancel each other out.",
            ),
            (MUTE, _) => t("Silences this lane without removing it."),
            (SOLO, _) => t("Silences the lanes of the section that are not in solo."),
            (LANE_DELAY, _) => t("Delays the lane's sound, to shift it against the other lanes."),
            (COMPENSATE, _) => t(
                "Delays the faster lanes and turns the inverted ones the right way up, as measured on their models, so that the lanes of the section do not cancel each other out. A model whose delay or polarity is not clear is left as it is.",
            ),
            (TUNER_UNDER, _) => t(
                "Chooses what you hear while the tuner runs: the reference tone alone, or with the dry guitar or the chain under it. The tuner always hears the guitar before the chain.",
            ),
            (TUNER_WAVE, _) => t("Chooses the waveform of the tuner's reference tone."),
            (TUNER_REFERENCE, _) => {
                t("Sets the frequency of A4 that the tuner counts the notes from.")
            }
            (TUNER_THRESHOLD, _) => t(
                "Sets how close to its note the guitar must be for the tuner to call it in tune: within it, the tone two octaves up is heard whole.",
            ),
            (TUNER_HOLD, _) => t(
                "Sets how long a new note must hold before the tuner takes it, so that the attack of a note does not move it.",
            ),
            (TUNER_TONE, _) => t("Sets the level of the whole reference tone."),
            (TUNER_BASE, _) => t("Sets the level of the reference tone at the note itself."),
            (TUNER_OCTAVE_ONE, _) => t(
                "Sets the level of the octave above the note, which comes in as the guitar gets closer to it.",
            ),
            (TUNER_OCTAVE_TWO, _) => t(
                "Sets the level of the note two octaves above, which comes in once the guitar is nearly in tune.",
            ),
            (other, _) => other.to_string(),
        }
    }

    /// The setting's name, as the screen reader says it with its field: the unit spoken after a
    /// comma.
    pub fn label(&self) -> String {
        self.label_on(&Parameters::default())
    }

    /// [`Descriptor::label`], for a node that holds `values`.
    pub fn label_on(&self, values: &Parameters) -> String {
        let name = self.name_on(values);
        match (self.kind, self.unit.spoken()) {
            (Kind::Continuous | Kind::Whole, Some(unit)) => fill(&t("{0}, {1}"), &[&name, &unit]),
            _ => name,
        }
    }

    /// The setting's name alone, without its unit, as a new node gives it.
    pub fn name(&self) -> String {
        self.name_on(&Parameters::default())
    }

    /// The setting's name alone, for a node that holds `values`: the gain and the width of an
    /// equalizer's band are named after the frequency it has.
    pub fn name_on(&self, values: &Parameters) -> String {
        let shelf = shelf_of(self.id);
        if let Some(frequency) = band_of(self.id) {
            let name = if shelf == Some(Shelf::Low) {
                // TRANSLATORS: The gain of an equalizer's low shelf, {0} its frequency, as in "120 Hz".
                t("Gain, low shelf {0}")
            } else if shelf == Some(Shelf::High) {
                // TRANSLATORS: The gain of an equalizer's high shelf, {0} its frequency, as in "8000 Hz".
                t("Gain, high shelf {0}")
            } else if EQUALIZER_GAIN.contains(&self.id) {
                // TRANSLATORS: The gain of an equalizer's band, {0} its frequency, as in "850 Hz".
                t("Gain, band {0}")
            } else {
                // TRANSLATORS: The width of an equalizer's band, {0} its frequency, as in "850 Hz".
                t("Width, band {0}")
            };
            return fill(&name, &[&frequency.format(values.value(frequency))]);
        }
        if shelf == Some(Shelf::Low) {
            // TRANSLATORS: The frequency of an equalizer's first band, which raises or lowers everything under it.
            return t("Frequency, low shelf");
        }
        if shelf == Some(Shelf::High) {
            // TRANSLATORS: The frequency of an equalizer's last band, which raises or lowers everything above it.
            return t("Frequency, high shelf");
        }
        if let Some(band) = EQUALIZER_FREQUENCY.iter().position(|id| *id == self.id) {
            // TRANSLATORS: The frequency of an equalizer's middle band, {0} its number, from 2 to 5.
            return fill(&t("Frequency, band {0}"), &[&(band + 1).to_string()]);
        }
        match self.id {
            GAIN if self.holder == Holder::Lane => t("Lane volume"),
            CHAIN_VOLUME => t("General volume"),
            GAIN => t("Input gain"),
            TONE_BASS => t("Bass"),
            TONE_MIDDLE => t("Middle"),
            TONE_TREBLE => t("Treble"),
            // TRANSLATORS: The list of the NAM models in the folder of the block's own.
            id if id == MODEL_IN_FOLDER.id => t("Model"),
            OUTPUT_MODE => t("NAM output mode"),
            OUTPUT_GAIN => t("Output volume"),
            // TRANSLATORS: A NAM block's balance between the sound that enters it and its model's.
            NAM_MIX => t("Input / model mix"),
            DELAY_TIME => t("Time"),
            DELAY_FEEDBACK | MODULATION_FEEDBACK => t("Feedback"),
            DELAY_MIX | REVERB_MIX | COMPRESSOR_MIX | PEDAL_MIX | CONVOLUTION_MIX | PITCH_MIX
            | MODULATION_MIX | HARMONIZER_MIX => t("Mix"),
            // TRANSLATORS: How a delay places its echoes: Normal, Ping-pong or Offset.
            DELAY_MODE => t("Mode"),
            DELAY_RIGHT_FIRST => t("First echo on the right"),
            // TRANSLATORS: In a delay's Offset mode, how much later one side's echo comes.
            DELAY_SPREAD => t("Spread"),
            DELAY_RIGHT_AHEAD => t("Right side ahead"),
            // TRANSLATORS: Whether a delay's time follows the tempo, as a note value.
            DELAY_SYNC => t("Sync to tempo"),
            // TRANSLATORS: The note value a delay synced to the tempo plays: quarter, dotted eighth…
            DELAY_DIVISION => t("Note value"),
            DELAY_TEMPO => t("Tempo"),
            DELAY_LOW_CUT => t("Repeats low cut"),
            DELAY_HIGH_CUT => t("Repeats high cut"),
            DELAY_LOW_FREQUENCY => t("Low shelf frequency"),
            DELAY_LOW_GAIN => t("Low shelf gain"),
            DELAY_MID_FREQUENCY => t("Middle band frequency"),
            DELAY_MID_GAIN => t("Middle band gain"),
            // TRANSLATORS: How narrow the delay EQ's middle band is: the more, the narrower.
            DELAY_MID_Q => t("Middle band width (Q)"),
            DELAY_HIGH_FREQUENCY => t("High shelf frequency"),
            DELAY_HIGH_GAIN => t("High shelf gain"),
            // TRANSLATORS: How hard a delay drives the NAM model its repeats pass through.
            DELAY_MODEL_DRIVE => t("Loop model drive"),
            DELAY_MODEL_LEVEL => t("Loop model level"),
            REVERB_DECAY => t("Decay"),
            REVERB_DAMPING => t("High-frequency damping"),
            // TRANSLATORS: The stereo width of a reverb's tail, or how far apart a delay's echoes
            // sit between left and right, in percent.
            REVERB_WIDTH | DELAY_WIDTH | MODULATION_WIDTH | WIDENER_WIDTH => t("Width"),
            // TRANSLATORS: The frequency under which a stereo widener keeps the sound in the centre.
            WIDENER_SPLIT => t("Split frequency"),
            // TRANSLATORS: By how many semitones a pitch shifter moves the sound.
            PITCH_SHIFT => t("Transposition"),
            // TRANSLATORS: How much of the sound a pitch shifter looks at, a list from 20 to 60 ms.
            PITCH_WINDOW => t("Analysis window"),
            // TRANSLATORS: A pitch shifter's check box: checked, the start of each note waits for the
            // delay the music software makes up for, so that a take played back falls in time.
            PITCH_ALIGNED => t("Align the attack for playback"),
            // TRANSLATORS: The note a scale starts on, chosen among the twelve.
            HARMONIZER_TONIC => t("Tonic"),
            // TRANSLATORS: The musical scale of a harmonizer: Major, Natural minor, Dorian or Harmonic minor.
            HARMONIZER_SCALE => t("Scale"),
            // TRANSLATORS: The musical interval of a harmonizer's voice: Third, Fourth, Fifth, Sixth.
            HARMONIZER_INTERVAL => t("Interval"),
            // TRANSLATORS: Whether a harmonizer's voice is Above or Below the note played.
            HARMONIZER_DIRECTION => t("Direction"),
            // TRANSLATORS: A harmonizer's lowest note that gets a voice, chosen in a list of notes: G sharp 1, A 1...
            HARMONIZER_LOWEST => t("Lowest note"),
            // TRANSLATORS: A harmonizer's check box: its voice takes pure intervals, 5/4 of the note for a major third, rather than equal temperament.
            HARMONIZER_JUST => t("Just intervals"),
            // TRANSLATORS: The time a harmonizer's voice takes to slide from one note to the next.
            HARMONIZER_GLIDE => t("Glide"),
            // TRANSLATORS: How dark or bright a harmonizer's added voice is, in decibels.
            HARMONIZER_TONE => t("Voice tone"),
            // TRANSLATORS: A check box: the harmonizer's added voice keeps the timbre of the guitar.
            HARMONIZER_FORMANTS => t("Correct the formants"),
            // TRANSLATORS: A check box: the harmonizer recognizes the notes on the guitar's sound before any effect.
            HARMONIZER_DETECT_CLEAN => t("Detect on the clean sound"),
            // TRANSLATORS: The kind of a reverb block (Digital, Room, Plate, Spring or Hall), of a
            // boost (Clean, Treble or Middle), of a compressor (Pedal or Studio), or of a modulation
            // (Chorus, Phaser, Tremolo...).
            REVERB_TYPE | BOOST_TYPE | COMPRESSOR_TYPE | MODULATION_TYPE => t("Type"),
            // TRANSLATORS: How fast a modulation sweeps, in hertz.
            MODULATION_RATE => t("Rate"),
            // TRANSLATORS: How far a modulation sweeps, in percent.
            MODULATION_DEPTH => t("Depth"),
            // TRANSLATORS: A flanger's own delay, which a pedal sets by a knob named "Manual".
            MODULATION_MANUAL => t("Manual"),
            // TRANSLATORS: How many all-pass stages a phaser has: 4, 6, 8 or 12.
            MODULATION_STAGES => t("Stages"),
            // TRANSLATORS: How worn a vintage circuit sounds: darker, noisier, its parts drifting.
            MODULATION_AGE => t("Age"),
            // TRANSLATORS: How hard the sound drives a circuit into saturation.
            MODULATION_DRIVE => t("Drive"),
            // TRANSLATORS: A compander squashes the sound before a delay chip and expands it
            // after, as analog chorus and flanger pedals do.
            MODULATION_COMPANDER => t("Compander"),
            // TRANSLATORS: A block's list of presets: Custom settings, then sounds it sets at once.
            id if is_preset_list(id) => t("Preset"),
            COMPRESSOR_THRESHOLD | GATE_THRESHOLD => t("Threshold"),
            COMPRESSOR_RATIO => t("Ratio"),
            COMPRESSOR_ATTACK | PEDAL_ATTACK => t("Attack"),
            // TRANSLATORS: How long a pedal compressor holds a note, from 0 to 10.
            PEDAL_SUSTAIN => t("Sustain"),
            // TRANSLATORS: A pedal compressor's output volume, or the volume of a convolution
            // block's impulse response.
            PEDAL_LEVEL | CONVOLUTION_LEVEL => t("Level"),
            COMPRESSOR_RELEASE | GATE_RELEASE => t("Release"),
            GATE_HOLD => t("Hold"),
            GATE_RANGE => t("Range"),
            COMPRESSOR_OUTPUT_GAIN => t("Output gain"),
            // TRANSLATORS: A lane's place between left and right, the word a mixing desk uses.
            PAN => t("Pan"),
            INVERT => t("Invert polarity"),
            MUTE => t("Mute this lane"),
            SOLO => t("Solo this lane"),
            LANE_DELAY => t("Lane delay"),
            COMPENSATE => t("Compensate delay and polarity differences"),
            // TRANSLATORS: The tuner's list of what is heard while it runs.
            TUNER_UNDER => t("What you hear"),
            // TRANSLATORS: The waveform of the tuner's reference tone.
            TUNER_WAVE => t("Waveform"),
            // TRANSLATORS: The frequency of A4 the tuner and the harmonizer count their notes from, usually 440 Hz.
            TUNER_REFERENCE | HARMONIZER_REFERENCE => t("Reference pitch of A4"),
            TUNER_THRESHOLD => t("In-tune threshold"),
            // TRANSLATORS: How long a new note must hold before the tuner takes it.
            TUNER_HOLD => t("Note hold"),
            TUNER_TONE => t("Reference tone volume"),
            TUNER_BASE => t("Base note volume"),
            TUNER_OCTAVE_ONE => t("First octave volume"),
            TUNER_OCTAVE_TWO => t("Second octave volume"),
            other => other.to_string(),
        }
    }

    /// The name of the choice `value`, as its list shows it.
    pub fn choice_label(&self, value: f64) -> String {
        if let Some(list) = preset_lists::list_of_setting(self.id) {
            return list.choice_name(value);
        }
        match (self.id, value) {
            (OUTPUT_MODE, RAW) => t("Raw"),
            (OUTPUT_MODE, NORMALIZED) => t("Normalized"),
            // TRANSLATORS: A boost's type: Clean only raises the level, as the gain block did.
            (BOOST_TYPE, CLEAN) => t("Clean"),
            (BOOST_TYPE, TREBLE) => t("Treble"),
            (BOOST_TYPE, MID) => t("Middle"),
            // TRANSLATORS: A delay's modes. Normal leaves the sound where it is; Ping-pong sends
            // the echoes from one side to the other; Offset delays one side more than the other.
            (DELAY_MODE, NORMAL) => t("Normal"),
            (DELAY_MODE, PING_PONG) => t("Ping-pong"),
            (DELAY_MODE, OFFSET) => t("Offset"),
            // TRANSLATORS: The note values a delay synced to the tempo plays.
            (DELAY_DIVISION, 0.0) => t("Whole note"),
            (DELAY_DIVISION, 1.0) => t("Dotted half note"),
            (DELAY_DIVISION, 2.0) => t("Half note"),
            (DELAY_DIVISION, 3.0) => t("Half note triplet"),
            (DELAY_DIVISION, 4.0) => t("Dotted quarter note"),
            (DELAY_DIVISION, 5.0) => t("Quarter note"),
            (DELAY_DIVISION, 6.0) => t("Quarter note triplet"),
            (DELAY_DIVISION, 7.0) => t("Dotted eighth note"),
            (DELAY_DIVISION, 8.0) => t("Eighth note"),
            (DELAY_DIVISION, 9.0) => t("Eighth note triplet"),
            (DELAY_DIVISION, 10.0) => t("Dotted sixteenth note"),
            (DELAY_DIVISION, 11.0) => t("Sixteenth note"),
            (DELAY_DIVISION, 12.0) => t("Sixteenth note triplet"),
            (DELAY_DIVISION, 13.0) => t("32nd note"),
            // TRANSLATORS: The five kinds of reverb; Digital imitates no place and no device, Hall
            // is a concert hall.
            (REVERB_TYPE, DIGITAL) => t("Digital"),
            (REVERB_TYPE, ROOM) => t("Room"),
            (REVERB_TYPE, PLATE) => t("Plate"),
            (REVERB_TYPE, SPRING) => t("Spring"),
            (REVERB_TYPE, HALL) => t("Hall"),
            // TRANSLATORS: A compressor's types: Pedal has a pedal's few settings (sustain,
            // attack, mix, level); Studio those of a studio compressor (threshold, ratio, times).
            (COMPRESSOR_TYPE, PEDAL) => t("Pedal"),
            (COMPRESSOR_TYPE, STUDIO) => t("Studio"),
            // TRANSLATORS: A pedal compressor's attack, the feminine "attaque" in French: Slow lets
            // the pick through.
            // TRANSLATORS: A modulation's types. Three-voice chorus: three chorus voices, as in
            // string machines. The tremolos: Optical (a lamp and a photoresistor, soft and uneven), Bias
            // (the level swings into a saturating stage), Harmonic (lows and highs swing against
            // each other).
            (MODULATION_TYPE, CHORUS) => t("Chorus"),
            (MODULATION_TYPE, THREE_VOICE_CHORUS) => t("Three-voice chorus"),
            (MODULATION_TYPE, FLANGER) => t("Flanger"),
            (MODULATION_TYPE, PHASER) => t("Phaser"),
            (MODULATION_TYPE, VIBRATO) => t("Vibrato"),
            (MODULATION_TYPE, OPTICAL_TREMOLO) => t("Optical tremolo"),
            (MODULATION_TYPE, BIAS_TREMOLO) => t("Bias tremolo"),
            (MODULATION_TYPE, HARMONIC_TREMOLO) => t("Harmonic tremolo"),
            (MODULATION_STAGES, 0.0) => t("4 stages"),
            (MODULATION_STAGES, 1.0) => t("6 stages"),
            (MODULATION_STAGES, 2.0) => t("8 stages"),
            (MODULATION_STAGES, 3.0) => t("12 stages"),
            (PEDAL_ATTACK, FAST) => t("Fast"),
            (PEDAL_ATTACK, SLOW) => t("Slow"),
            // TRANSLATORS: What is heard while the tuner runs; dry is without the chain's effects.
            (TUNER_UNDER, UNDER_NOTHING) => t("Reference tone only"),
            (TUNER_UNDER, UNDER_GUITAR) => t("Reference tone and dry guitar"),
            (TUNER_UNDER, UNDER_CHAIN) => t("Reference tone and chain"),
            // TRANSLATORS: The waveforms of the tuner's reference tone.
            (TUNER_WAVE, SQUARE) => t("Square"),
            (TUNER_WAVE, SAWTOOTH) => t("Sawtooth"),
            (TUNER_WAVE, SINE) => t("Sine"),
            (TUNER_WAVE, TRIANGLE) => t("Triangle"),
            (PITCH_WINDOW, _) => format!("{} ms", decimal(value)),
            (HARMONIZER_TONIC, _) => crate::tuner::pitch_class_name(value as i32),
            (HARMONIZER_LOWEST, _) => crate::tuner::note_name(value as i32),
            // TRANSLATORS: The scales of a harmonizer, a feminine "gamme" in French.
            (HARMONIZER_SCALE, MAJOR) => t("Major"),
            (HARMONIZER_SCALE, NATURAL_MINOR) => t("Natural minor"),
            (HARMONIZER_SCALE, DORIAN) => t("Dorian"),
            (HARMONIZER_SCALE, HARMONIC_MINOR) => t("Harmonic minor"),
            // TRANSLATORS: The musical intervals of a harmonizer's voice.
            (HARMONIZER_INTERVAL, 3.0) => t("Third"),
            (HARMONIZER_INTERVAL, 4.0) => t("Fourth"),
            (HARMONIZER_INTERVAL, 5.0) => t("Fifth"),
            (HARMONIZER_INTERVAL, 6.0) => t("Sixth"),
            // TRANSLATORS: A harmonizer's voice is higher (Above) or lower (Below) than the note.
            (HARMONIZER_DIRECTION, ABOVE) => t("Above"),
            (HARMONIZER_DIRECTION, BELOW) => t("Below"),
            _ => decimal(value),
        }
    }

    /// `value` as its field shows it: the language's decimal separator, then the unit.
    pub fn format(&self, value: f64) -> String {
        if self.unit == Unit::Side {
            return side_text(value);
        }
        if self.unit == Unit::Semitones {
            return semitones_text(value);
        }
        let number = decimal(value);
        match self.unit.symbol() {
            "" => number,
            unit => format!("{number} {unit}"),
        }
    }

    /// The value typed in the field: a number with a decimal comma or point, the unit optional.
    pub fn parse(&self, text: &str) -> Result<f64, Refused> {
        if self.unit == Unit::Side {
            return parse_side(text)
                .filter(|v| self.is_valid(*v))
                .ok_or(Refused);
        }
        let mut text = text.trim();
        let units = if self.unit == Unit::Semitones {
            semitones_words().to_vec()
        } else {
            vec![self.unit.symbol().to_string()]
        };
        for unit in units {
            if !unit.is_empty()
                && text.len() >= unit.len()
                && text.is_char_boundary(text.len() - unit.len())
                && text[text.len() - unit.len()..].eq_ignore_ascii_case(&unit)
            {
                text = text[..text.len() - unit.len()].trim_end();
            }
        }
        let value = typed_number(text).ok_or(Refused)?;
        if self.is_valid(value) {
            Ok(value)
        } else {
            Err(Refused)
        }
    }

    /// What is said when a typed value is refused: the limits, with the unit.
    pub fn refusal_text(&self) -> String {
        fill(
            &t("Enter a value between {0} and {1}. The unit is optional."),
            &[&self.format(self.minimum), &self.format(self.maximum)],
        )
    }
}

/// Where a chain is heard: from the application's own audio, or from a plugin instance, alone or
/// driven from its tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeardIn {
    #[default]
    Application,
    Plugin,
}

/// The values a node was given, by parameter id. A value equal to its default is not stored, so
/// that two nodes with the same settings compare equal; one that starts otherwise in the plugin is.
#[derive(Clone, Debug, Default)]
pub struct Parameters {
    given: BTreeMap<String, f64>,
    /// Where the node is heard, which its session says ([`crate::session::Session::heard_in`]): no
    /// file holds it, and it tells no two nodes apart.
    place: HeardIn,
}

impl PartialEq for Parameters {
    fn eq(&self, other: &Parameters) -> bool {
        self.given == other.given
    }
}

/// Every stored value is finite: equality is total.
impl Eq for Parameters {}

impl Parameters {
    pub fn value(&self, descriptor: &Descriptor) -> f64 {
        self.given
            .get(descriptor.id)
            .copied()
            .unwrap_or(descriptor.start(self.place))
    }

    /// Stores `value`, which the caller has checked with [`Descriptor::is_valid`].
    pub fn set(&mut self, descriptor: &Descriptor, value: f64) {
        debug_assert!(descriptor.is_valid(value));
        if value == descriptor.default && descriptor.in_plugin.is_none() {
            self.given.remove(descriptor.id);
        } else {
            self.given.insert(descriptor.id.to_string(), value);
        }
    }

    /// Forgets every value given: each setting is at its start in the node's place.
    fn forget_given(&mut self) {
        self.given.clear();
    }

    /// The values the user never gave are from now on those of `place`.
    pub(crate) fn hear_in(&mut self, place: HeardIn) {
        self.place = place;
    }

    /// The stored values, by id.
    pub fn iter(&self) -> impl Iterator<Item = (&str, f64)> {
        self.given.iter().map(|(id, value)| (id.as_str(), *value))
    }
}

/// A step of `descriptor` with its unit.
fn step_text(descriptor: &Descriptor, value: f64) -> String {
    match descriptor.unit {
        Unit::Side => format!("{} %", decimal(percent(value))),
        Unit::Semitones => semitones_text(value),
        _ => match descriptor.unit.symbol() {
            "" => decimal(value),
            unit => format!("{} {unit}", decimal(value)),
        },
    }
}

/// How a number of semitones is written: one, then any other.
fn semitones_templates() -> [String; 2] {
    // TRANSLATORS: A transposition, {0} a number other than 1 and -1, such as 0, -12 or 2.5.
    [t("{0} semitone"), t("{0} semitones")]
}

fn semitones_text(value: f64) -> String {
    let [one, others] = semitones_templates();
    let template = if value.abs() == 1.0 { one } else { others };
    fill(&template, &[&decimal(value)])
}

/// The words that may follow a typed number of semitones.
fn semitones_words() -> [String; 2] {
    semitones_templates().map(|template| template.replace("{0}", "").trim().to_string())
}

/// A place from -1 to 1 as a percentage, without its sign.
fn percent(value: f64) -> f64 {
    decimal_round(value.abs() * 100.0)
}

/// A place from -1 (all left) to 1 (all right) as the user reads it: the centre, or a
/// percentage and its side.
fn side_text(value: f64) -> String {
    let template = if value < 0.0 {
        t("{0}% left")
    } else if value > 0.0 {
        t("{0}% right")
    } else {
        // TRANSLATORS: A lane's pan in the middle, between left and right.
        return t("Centre");
    };
    fill(&template, &[&decimal(percent(value))])
}

/// The decimal separators a typed value takes, in every language.
pub const DECIMAL_SEPARATORS: [char; 2] = [',', '.'];

/// `text` read as a number written with either of the [`DECIMAL_SEPARATORS`].
fn typed_number(text: &str) -> Option<f64> {
    text.replace(DECIMAL_SEPARATORS, ".").parse().ok()
}

/// `text` lowered, without its spaces: what is compared when a side is typed.
fn squeezed(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// A place typed as a percentage: its side given by a letter before or after it, by its written
/// form, or by a sign, minus for the left. Without any, the right. A sign and a side together
/// are refused.
fn parse_side(text: &str) -> Option<f64> {
    let text = squeezed(text);
    if text == squeezed(&t("Centre")) {
        return Some(0.0);
    }
    let written = |template: String| {
        let (before, after) = template.split_once("{0}").unwrap_or_default();
        (squeezed(before), squeezed(after))
    };
    // TRANSLATORS: The letter typed before or after a pan's percentage for the left side, as
    // "25 l" or "l25".
    let left_letter = squeezed(&t("l"));
    // TRANSLATORS: The letter typed before or after a pan's percentage for the right side.
    let right_letter = squeezed(&t("r"));
    let sides = [
        (-1.0, written(t("{0}% left"))),
        (1.0, written(t("{0}% right"))),
        (-1.0, (String::new(), left_letter.clone())),
        (-1.0, (left_letter, String::new())),
        (1.0, (String::new(), right_letter.clone())),
        (1.0, (right_letter, String::new())),
    ];
    let (side, number) = sides
        .iter()
        .find_map(|(side, (before, after))| {
            let inner = text
                .strip_prefix(before.as_str())?
                .strip_suffix(after.as_str())?;
            (!inner.is_empty() && inner.len() < text.len()).then_some((Some(*side), inner))
        })
        .unwrap_or((None, text.as_str()));
    let number = number.strip_suffix('%').unwrap_or(number);
    let signed = number.starts_with(['-', '+']);
    if side.is_some() && signed {
        return None;
    }
    let value = typed_number(number)?;
    if !value.is_finite() {
        return None;
    }
    Some(decimal_round(side.unwrap_or(1.0) * value / 100.0))
}

/// How far the pan commands move a lane's pan: its setting's coarse step.
pub fn pan_step_text() -> String {
    let pan = LANE.iter().find(|d| d.id == PAN).expect("a lane has a pan");
    step_text(pan, pan.coarse)
}

/// What a pan command says: the lane's name and its pan, `value`; `changed` false when the pan
/// stayed where it was, at a limit or already in the centre.
pub fn pan_result_text(lane: &str, value: f64, changed: bool) -> String {
    let template = if changed {
        t("{0}: {1}.")
    } else {
        // TRANSLATORS: A lane's name, then its pan, which a pan command left where it was; or the
        // general volume's name and its value.
        t("{0}: {1}, no change.")
    };
    fill(&template, &[lane, &side_text(value)])
}

/// How far one press of the volume's two keys moves it, as in "1 dB".
pub fn volume_step_text() -> String {
    step_text(&VOLUME, VOLUME.coarse)
}

/// What the volume's two keys say: its `value` alone, which the user knows the keys of; `changed`
/// false at a limit, where it stayed.
pub fn volume_said_text(value: f64, changed: bool) -> String {
    if changed {
        VOLUME.format(value)
    } else {
        // TRANSLATORS: A value, which the key just pressed left where it was: "24 dB, no change."
        fill(&t("{0}, no change."), &[&VOLUME.format(value)])
    }
}

/// What the Journal records of the same press, read out of its context: the volume's name and its
/// `value`.
pub fn volume_journal_text(value: f64, changed: bool) -> String {
    let template = if changed {
        t("{0}: {1}.")
    } else {
        t("{0}: {1}, no change.")
    };
    fill(&template, &[&VOLUME.name(), &VOLUME.format(value)])
}

/// What F1 says of the setting `descriptor` in the parameters pane: what it is for, its name,
/// then its keys, steps and limits, with the keys of `platform`.
pub fn setting_help(descriptor: &Descriptor, values: &Parameters, platform: Platform) -> String {
    format!(
        "{} {}. {}",
        descriptor.purpose(platform),
        descriptor.label_on(values),
        help_text(descriptor, platform)
    )
}

/// The keys, steps and limits of the setting `descriptor`, in the parameters pane, with the keys
/// of `platform`.
pub fn help_text(descriptor: &Descriptor, platform: Platform) -> String {
    let step = |value: f64| step_text(descriptor, value);
    let keys = match descriptor.kind {
        Kind::Continuous | Kind::Whole => fill(
            &t(
                "Up and Down change the value by {0}; Page Up and Page Down by {1}. The limits go from {2} to {3}. Type an exact value, the unit optional, then Enter. Holding a key makes one change, undone in one step.",
            ),
            &[
                &step(descriptor.fine),
                &step(descriptor.coarse),
                &descriptor.format(descriptor.minimum),
                &descriptor.format(descriptor.maximum),
            ],
        ),
        Kind::Boolean => t("Space turns this setting on or off."),
        Kind::Choice(_) | Kind::FolderModel => match dialog_keys::open_list_sentence(platform) {
            Some(list) => format!("{} {list}", t("Up and Down choose a value.")),
            None => t("Up and Down choose a value."),
        },
    };
    let written = |id: CommandId| {
        standard_chord(id, platform)
            .expect("an undo chord")
            .written(platform)
    };
    if descriptor.holder == Holder::Chain {
        let around = fill(
            &t(
                "Each change can be undone: {0} and {1} undo and redo it when no typed text waits. Escape goes to the chain.",
            ),
            &[&written(CommandId::Undo), &written(CommandId::Redo)],
        );
        return format!("{keys} {around}");
    }
    let around = fill(
        &t(
            "Each change can be undone: {0} and {1} undo and redo it when no typed text waits. Tab and {2}: the other settings, then the journal or the chain. Escape goes back to the block.",
        ),
        &[
            &written(CommandId::Undo),
            &written(CommandId::Redo),
            &DialogKey::PreviousControl.written(platform),
        ],
    );
    format!("{keys} {around}")
}

/// What F1 says of the setting `descriptor` in the compact row: what it is for, its
/// name, then its keys, steps and limits; the chords those of `platform`.
pub fn compact_help(descriptor: &Descriptor, values: &Parameters, platform: Platform) -> String {
    let name = descriptor.name_on(values);
    let keys = match descriptor.kind {
        Kind::Continuous | Kind::Whole => {
            fill(
                &t(
                    "{0}, from {1} to {2}. Up and Down change it by {3}, Page Up and Page Down by {4}; Home and End go to its limits.",
                ),
                &[
                    &name,
                    &descriptor.format(descriptor.minimum),
                    &descriptor.format(descriptor.maximum),
                    &step_text(descriptor, descriptor.fine),
                    &step_text(descriptor, descriptor.coarse),
                ],
            ) + " "
                + &t("Typing a number, or Enter, opens a field for its value.")
        }
        Kind::Boolean => fill(&t("{0}. Up ticks it, Down clears it."), &[&name]),
        Kind::Choice(_) | Kind::FolderModel => fill(
            &t(
                "{0}. Up and Down go through its values; Home and End go to the first and the last.",
            ),
            &[&name],
        ),
    };
    format!(
        "{} {keys} {}",
        descriptor.purpose(platform),
        t("Left and Right: the other settings. Escape goes back to the block.")
    )
}

/// Why a NAM block may not play normalized, or nothing when it may: only a model is needed, since
/// the engine measures the loudness of every model itself.
pub fn normalized_refusal(has_model: bool) -> Option<String> {
    (!has_model).then(|| {
        fill(
            &t("Normalized is unavailable: {0}"),
            &[&t("No NAM model is set on this block.")],
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::Node;
    use crate::text::with_locale;

    fn nam(id: &str) -> &'static Descriptor {
        for_node(&Node::block("amp"))
            .iter()
            .find(|d| d.id == id)
            .unwrap()
    }

    #[test]
    fn a_nam_block_has_its_gains_three_bands_output_mode_and_mix_in_reading_order_and_no_switch() {
        let ids: Vec<&str> = for_node(&Node::block("amp")).iter().map(|d| d.id).collect();
        assert_eq!(
            ids,
            [
                GAIN,
                OUTPUT_GAIN,
                TONE_BASS,
                TONE_MIDDLE,
                TONE_TREBLE,
                OUTPUT_MODE,
                NAM_MIX
            ]
        );
        for gone in [
            "nam.tone.enabled",
            "nam.gate.enabled",
            "nam.gate.threshold.db",
        ] {
            assert_eq!(find(&Node::block("amp"), gone), None);
        }
    }

    #[test]
    fn a_lane_has_its_gain_balance_polarity_mute_solo_and_delay_and_a_section_its_compensation() {
        let lane = Node::lane("A", vec![]);
        let ids: Vec<&str> = for_node(&lane).iter().map(|d| d.id).collect();
        assert_eq!(ids, [GAIN, PAN, INVERT, MUTE, SOLO, LANE_DELAY]);
        let section = Node::section("par", vec![lane.clone()]);
        let compensate = find(&section, COMPENSATE).unwrap();
        // The alignment is on until the user turns it off.
        assert_eq!((compensate.kind, compensate.default), (Kind::Boolean, 1.0));
        assert_eq!(for_node(&section).len(), 1);
        let pan = find(&lane, PAN).unwrap();
        assert_eq!((pan.minimum, pan.maximum, pan.default), (-1.0, 1.0, 0.0));
        assert_eq!(pan.step(0.0, 1, false), 0.01);
        assert_eq!(pan.step(0.0, -1, true), -0.1);
        let delay = find(&lane, LANE_DELAY).unwrap();
        assert_eq!(
            (delay.minimum, delay.maximum, delay.default),
            (0.0, 250.0, 0.0)
        );
        assert_eq!(find(&lane, MUTE).unwrap().kind, Kind::Boolean);
        assert_eq!(find(&lane, OUTPUT_GAIN), None);
        assert_eq!(find(&Node::block("amp"), PAN), None);
    }

    #[test]
    fn the_lane_settings_are_named_in_french_with_their_unit() {
        with_locale("fr", || {
            let lane = Node::lane("A", vec![]);
            let labels: Vec<String> = for_node(&lane).iter().map(|d| d.label()).collect();
            assert_eq!(
                labels,
                [
                    "Volume de la voie, décibels",
                    "Panoramique",
                    "Inverser la polarité",
                    "Couper cette voie",
                    "Écouter cette voie seule",
                    "Retard de la voie, millisecondes",
                ]
            );
            let delay = find(&lane, LANE_DELAY).unwrap();
            assert_eq!(delay.format(12.5), "12,5 ms");
            assert_eq!(delay.parse("12,5 ms"), Ok(12.5));
            assert_eq!(find(&lane, PAN).unwrap().format(-0.25), "25 % à gauche");
            let section = Node::section("par", vec![lane]);
            assert_eq!(
                find(&section, COMPENSATE).unwrap().label(),
                "Compenser les différences de retard et de polarité"
            );
        });
    }

    fn pan() -> &'static Descriptor {
        find(&Node::lane("A", vec![]), PAN).unwrap()
    }

    #[test]
    fn a_lanes_pan_is_read_with_its_side_in_french_and_in_english() {
        with_locale("fr", || {
            assert_eq!(pan().label(), "Panoramique");
            assert_eq!(pan().format(0.0), "Centre");
            assert_eq!(pan().format(-0.3), "30 % à gauche");
            assert_eq!(pan().format(1.0), "100 % à droite");
            assert_eq!(pan().format(0.125), "12,5 % à droite");
        });
        with_locale("en", || {
            assert_eq!(pan().label(), "Pan");
            assert_eq!(pan().format(0.0), "Centre");
            assert_eq!(pan().format(-0.3), "30% left");
            assert_eq!(pan().format(1.0), "100% right");
            assert_eq!(pan().format(0.125), "12.5% right");
        });
    }

    #[test]
    fn a_typed_pan_takes_its_side_from_a_letter_a_sign_or_its_written_form() {
        with_locale("fr", || {
            for (typed, value) in [
                ("25 g", -0.25),
                ("g25", -0.25),
                ("25 d", 0.25),
                ("d25", 0.25),
                ("-25", -0.25),
                ("25", 0.25),
                ("12,5 G", -0.125),
                ("25 %", 0.25),
                ("30 % à gauche", -0.3),
                ("100 % à droite", 1.0),
                ("Centre", 0.0),
                ("0", 0.0),
            ] {
                assert_eq!(pan().parse(typed), Ok(value), "{typed:?}");
            }
            for refused in ["101", "101 g", "abc", "25 x", "-25 g", "g", "", "25 l"] {
                assert_eq!(pan().parse(refused), Err(Refused), "{refused:?}");
            }
            assert_eq!(
                pan().refusal_text(),
                "Saisissez une valeur comprise entre 100 % à gauche et 100 % à droite. L’unité est facultative."
            );
        });
        with_locale("en", || {
            for (typed, value) in [
                ("25 l", -0.25),
                ("l25", -0.25),
                ("25 R", 0.25),
                ("r25", 0.25),
                ("12.5% left", -0.125),
                ("centre", 0.0),
            ] {
                assert_eq!(pan().parse(typed), Ok(value), "{typed:?}");
            }
            assert_eq!(pan().parse("25 g"), Err(Refused));
        });
    }

    #[test]
    fn the_pans_help_says_what_is_heard_then_its_steps_and_limits_with_their_side() {
        with_locale("fr", || {
            let help = setting_help(pan(), &Parameters::default(), Platform::Windows);
            assert!(
                help.starts_with(
                    "Au centre, les deux côtés jouent à plein volume. Vers un côté, l’autre côté baisse, jusqu’au silence à 100 %. \
                     Le son stéréo de la voie est conservé. Ctrl+Maj+gauche et Ctrl+Maj+droite le déplacent depuis la chaîne, \
                     Ctrl+Maj+Origine le remet au centre. Panoramique. Haut et Bas changent la valeur de 1 % ; \
                     Page précédente et Page suivante de 10 %. Les limites vont de 100 % à gauche à 100 % à droite."
                ),
                "{help}"
            );
        });
    }

    #[test]
    fn a_pan_command_says_the_lane_and_its_pan_and_when_nothing_changed() {
        with_locale("fr", || {
            assert_eq!(
                pan_result_text("Voie 2", -0.3, true),
                "Voie 2 : 30 % à gauche."
            );
            assert_eq!(
                pan_result_text("Voie 2", -1.0, false),
                "Voie 2 : 100 % à gauche, pas de changement."
            );
        });
        with_locale("en", || {
            assert_eq!(pan_result_text("Lane 2", 0.0, true), "Lane 2: Centre.");
        });
    }

    #[test]
    fn the_volumes_keys_say_the_value_alone_and_the_journal_keeps_its_name() {
        with_locale("fr", || {
            assert_eq!(volume_said_text(-3.0, true), "-3 dB");
            assert_eq!(volume_said_text(24.0, false), "24 dB, pas de changement.");
            assert_eq!(volume_journal_text(-3.0, true), "Volume général : -3 dB.");
            assert_eq!(
                volume_journal_text(24.0, false),
                "Volume général : 24 dB, pas de changement."
            );
        });
        with_locale("en", || {
            assert_eq!(volume_said_text(-60.0, false), "-60 dB, no change.");
        });
    }

    /// `(id, minimum, maximum, default, fine, coarse)` of each setting `node` shows.
    fn described_node(node: &Node) -> Vec<(&'static str, f64, f64, f64, f64, f64)> {
        for_node(node)
            .iter()
            .map(|d| (d.id, d.minimum, d.maximum, d.default, d.fine, d.coarse))
            .collect()
    }

    /// `(id, minimum, maximum, default, fine, coarse)` of each setting of a new `processor`.
    fn described(processor: Processor) -> Vec<(&'static str, f64, f64, f64, f64, f64)> {
        described_node(&Node::block_of(processor, "fx"))
    }

    #[test]
    fn an_equalizer_has_six_bands_flat_at_first_whose_four_middle_ones_have_a_width() {
        let hz = |id, default, fine, coarse| (id, 20.0, 20000.0, default, fine, coarse);
        let db = |id| (id, -15.0, 15.0, 0.0, 0.1, 1.0);
        let q = |id, default| (id, 0.1, 10.0, default, 0.1, 0.5);
        assert_eq!(
            described(Processor::Equalizer),
            [
                ("equalizer.preset", 0.0, 3.0, 0.0, 1.0, 1.0),
                hz("equalizer.band1.hz", 100.0, 1.0, 10.0),
                db("equalizer.band1.db"),
                hz("equalizer.band2.hz", 250.0, 1.0, 10.0),
                db("equalizer.band2.db"),
                q("equalizer.band2.q", 1.0),
                hz("equalizer.band3.hz", 650.0, 10.0, 100.0),
                db("equalizer.band3.db"),
                q("equalizer.band3.q", 1.0),
                hz("equalizer.band4.hz", 1600.0, 10.0, 100.0),
                db("equalizer.band4.db"),
                q("equalizer.band4.q", 1.0),
                hz("equalizer.band5.hz", 3500.0, 10.0, 100.0),
                db("equalizer.band5.db"),
                q("equalizer.band5.q", 1.4),
                hz("equalizer.band6.hz", 8000.0, 10.0, 100.0),
                db("equalizer.band6.db"),
            ]
        );
    }

    #[test]
    fn a_stereo_widener_has_its_width_and_the_frequency_under_which_the_sound_stays_in_the_centre()
    {
        assert_eq!(
            described(Processor::StereoWidener),
            [
                ("widener.preset", 0.0, 2.0, 0.0, 1.0, 1.0),
                ("widener.width.percent", 0.0, 100.0, 60.0, 0.1, 1.0),
                ("widener.split.hz", 32.5, 520.0, 130.0, 1.0, 10.0),
            ]
        );
        with_locale("fr", || {
            let node = Node::block_of(Processor::StereoWidener, "fx");
            let labels: Vec<String> = for_node(&node).iter().map(|d| d.label()).collect();
            assert_eq!(
                labels,
                [
                    "Préréglage",
                    "Largeur, pour cent",
                    "Fréquence de séparation, hertz"
                ]
            );
        });
    }

    #[test]
    fn a_harmonizer_reads_its_presets_then_its_key_then_its_voice_then_its_mix() {
        let node = Node::block_of(Processor::Harmonizer, "fx");
        let settings = for_node(&node);
        let told = |language: &str| {
            with_locale(language, || {
                // What refines the voice comes after the mix.
                settings
                    .iter()
                    .take(6)
                    .map(|d| match d.kind {
                        Kind::Choice(values) => (
                            d.label(),
                            d.choice_label(d.default),
                            values.iter().map(|&v| d.choice_label(v)).collect(),
                        ),
                        _ => (d.label(), d.format(d.default), vec![]),
                    })
                    .collect::<Vec<(String, String, Vec<String>)>>()
            })
        };
        let expected = |rows: [(&str, &str, &[&str]); 6]| {
            rows.map(|(label, first, choices)| {
                (
                    label.to_string(),
                    first.to_string(),
                    choices.iter().map(|c| c.to_string()).collect(),
                )
            })
        };
        assert_eq!(
            told("en"),
            expected([
                (
                    "Preset",
                    "Custom settings",
                    &[
                        "Custom settings",
                        "Third above",
                        "Third below",
                        "Sixth above",
                        "Sixth below",
                        "Fifth above",
                        "Fourth below",
                        "Quiet third above"
                    ]
                ),
                (
                    "Tonic",
                    "E",
                    &[
                        "C", "C sharp", "D", "D sharp", "E", "F", "F sharp", "G", "G sharp", "A",
                        "A sharp", "B",
                    ],
                ),
                (
                    "Scale",
                    "Natural minor",
                    &["Major", "Natural minor", "Dorian", "Harmonic minor"]
                ),
                ("Interval", "Third", &["Third", "Fourth", "Fifth", "Sixth"]),
                ("Direction", "Above", &["Above", "Below"]),
                ("Mix, percent", "50 %", &[]),
            ])
        );
        assert_eq!(
            told("fr"),
            expected([
                (
                    "Préréglage",
                    "Personnalisé",
                    &[
                        "Personnalisé",
                        "Tierce au-dessus",
                        "Tierce en dessous",
                        "Sixte au-dessus",
                        "Sixte en dessous",
                        "Quinte au-dessus",
                        "Quarte en dessous",
                        "Tierce discrète au-dessus"
                    ]
                ),
                (
                    "Tonique",
                    "Mi",
                    &[
                        "Do",
                        "Do dièse",
                        "Ré",
                        "Ré dièse",
                        "Mi",
                        "Fa",
                        "Fa dièse",
                        "Sol",
                        "Sol dièse",
                        "La",
                        "La dièse",
                        "Si",
                    ],
                ),
                (
                    "Gamme",
                    "Mineure naturelle",
                    &[
                        "Majeure",
                        "Mineure naturelle",
                        "Dorienne",
                        "Mineure harmonique"
                    ]
                ),
                (
                    "Intervalle",
                    "Tierce",
                    &["Tierce", "Quarte", "Quinte", "Sixte"]
                ),
                ("Sens", "Au-dessus", &["Au-dessus", "En dessous"]),
                ("Mélange, pour cent", "50 %", &[]),
            ])
        );
        let mix = find(&node, HARMONIZER_MIX).unwrap();
        assert_eq!((mix.minimum, mix.maximum), (0.0, 100.0));
        let tonic = find(&node, HARMONIZER_TONIC).unwrap();
        assert!(!tonic.is_valid(12.0) && !tonic.is_valid(4.5));
    }

    /// After the mix, the lowest note harmonized, in a list of notes named in the language, from G
    /// sharp 1, where it starts, to E 6.
    #[test]
    fn a_harmonizers_lowest_note_is_chosen_among_named_notes_from_the_lowest_it_finds() {
        let node = Node::block_of(Processor::Harmonizer, "fx");
        let settings = for_node(&node);
        let lowest = find(&node, HARMONIZER_LOWEST).unwrap();
        let after_mix = settings
            .iter()
            .position(|d| d.id == HARMONIZER_MIX)
            .unwrap()
            + 1;
        assert_eq!(settings[after_mix].id, HARMONIZER_LOWEST);
        let Kind::Choice(notes) = lowest.kind else {
            panic!("a list")
        };
        assert_eq!((notes.len(), notes[0], notes[56]), (57, 32.0, 88.0));
        assert_eq!(lowest.default, 32.0);
        assert!(!lowest.is_valid(31.0) && !lowest.is_valid(89.0) && !lowest.is_valid(40.5));
        for (language, label, first, low_e, last) in [
            ("en", "Lowest note", "G sharp 1", "E 2", "E 6"),
            ("fr", "Note la plus grave", "Sol dièse 1", "Mi 2", "Mi 6"),
            ("de", "Tiefster Ton", "Gis 1", "E 2", "E 6"),
        ] {
            with_locale(language, || {
                assert_eq!(lowest.label(), label);
                assert_eq!(
                    (
                        lowest.choice_label(32.0),
                        lowest.choice_label(40.0),
                        lowest.choice_label(88.0)
                    ),
                    (first.into(), low_e.into(), last.into())
                );
            });
        }
    }

    /// After the lowest note, a check box for just intervals, unchecked at the start.
    #[test]
    fn a_harmonizers_just_intervals_are_a_check_box_unchecked_at_the_start() {
        let node = Node::block_of(Processor::Harmonizer, "fx");
        let settings = for_node(&node);
        let lowest = settings
            .iter()
            .position(|d| d.id == HARMONIZER_LOWEST)
            .unwrap();
        let just = settings[lowest + 1];
        assert_eq!(just.id, HARMONIZER_JUST);
        assert_eq!((just.kind, just.default), (Kind::Boolean, 0.0));
        with_locale("fr", || assert_eq!(just.label(), "Intervalles justes"));
    }

    /// After its reference pitch, a harmonizer reads how its voice moves and sounds, each at the start
    /// under which it sounds as the first harmonizer did.
    #[test]
    fn after_its_reference_pitch_a_harmonizer_reads_how_its_voice_moves_and_sounds() {
        let node = Node::block_of(Processor::Harmonizer, "fx");
        let settings = for_node(&node);
        let after = settings
            .iter()
            .position(|d| d.id == HARMONIZER_REFERENCE)
            .unwrap()
            + 1;
        let told = |language: &str| {
            with_locale(language, || {
                settings[after..]
                    .iter()
                    .map(|d| (d.label(), d.format(d.default)))
                    .collect::<Vec<_>>()
            })
        };
        let expected = |rows: &[(&str, &str)]| {
            rows.iter()
                .map(|(label, first)| (label.to_string(), first.to_string()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            told("en"),
            expected(&[
                ("Glide, milliseconds", "0 ms"),
                ("Voice tone, decibels", "0 dB"),
                ("Correct the formants", "0"),
                ("Detect on the clean sound", "0"),
            ])
        );
        assert_eq!(
            told("fr"),
            expected(&[
                ("Glissement, millisecondes", "0 ms"),
                ("Tonalité de la voix, décibels", "0 dB"),
                ("Corriger les formants", "0"),
                ("Détecter sur le son clair", "0"),
            ])
        );
    }

    /// After the just intervals, the reference pitch: a number typed in hertz, from 392 to 494, 440 at
    /// the start, by tenths.
    #[test]
    fn a_harmonizers_reference_pitch_is_typed_in_hertz_from_392_to_494() {
        let node = Node::block_of(Processor::Harmonizer, "fx");
        let settings = for_node(&node);
        let lowest = settings
            .iter()
            .position(|d| d.id == HARMONIZER_LOWEST)
            .unwrap();
        let reference = settings[lowest + 2];
        assert_eq!(reference.id, HARMONIZER_REFERENCE);
        assert_eq!(
            (
                reference.kind,
                reference.unit,
                reference.minimum,
                reference.maximum,
                reference.default,
                reference.fine
            ),
            (Kind::Continuous, Unit::Hertz, 392.0, 494.0, 440.0, 0.1)
        );
        with_locale("fr", || {
            assert_eq!(reference.label(), "Diapason du La 4, hertz");
            assert_eq!(reference.format(440.0), "440 Hz");
            assert_eq!(reference.parse("415,3"), Ok(415.3));
            assert_eq!(reference.parse("391"), Err(Refused));
        });
    }

    #[test]
    fn a_pitch_block_is_transposed_by_semitones_and_octaves_and_takes_a_part_of_a_semitone() {
        let node = Node::block_of(Processor::Pitch, "fx");
        let shift = find(&node, PITCH_SHIFT).unwrap();
        let window = find(&node, PITCH_WINDOW).unwrap();
        let mix = find(&node, PITCH_MIX).unwrap();
        let preset = find(&node, PITCH_PRESET).unwrap();
        let aligned = find(&node, PITCH_ALIGNED).unwrap();
        assert_eq!(for_node(&node), [*preset, *shift, *window, *mix, *aligned]);
        assert_eq!(aligned.kind, Kind::Boolean);
        assert_eq!(
            (shift.minimum, shift.maximum, shift.default),
            (-24.0, 24.0, 0.0)
        );
        assert_eq!(shift.step(0.0, 1, false), 1.0);
        assert_eq!(shift.step(-2.5, -1, true), -14.5);
        assert_eq!(shift.step(20.0, 1, true), 24.0);
        assert_eq!(window.kind, Kind::Choice(&[20.0, 30.0, 40.0, 60.0]));
        assert_eq!((window.default, mix.default), (30.0, 100.0));
        with_locale("fr", || {
            assert_eq!(shift.label(), "Transposition, demi-tons");
            assert_eq!(window.label(), "Fenêtre d’analyse");
            assert_eq!(aligned.label(), "Caler l’attaque pour la réécoute");
            assert_eq!(window.choice_label(30.0), "30 ms");
            for (value, shown) in [
                (0.0, "0 demi-tons"),
                (1.0, "1 demi-ton"),
                (-1.0, "-1 demi-ton"),
                (-12.0, "-12 demi-tons"),
                (2.5, "2,5 demi-tons"),
            ] {
                assert_eq!(shift.format(value), shown);
                assert_eq!(shift.parse(shown), Ok(value), "{shown}");
            }
            assert_eq!(shift.parse("-7,25"), Ok(-7.25));
            assert_eq!(shift.parse("25"), Err(Refused));
            let help = help_text(shift, Platform::Windows);
            assert!(
                help.contains("1 demi-ton") && help.contains("12 demi-tons"),
                "{help}"
            );
        });
    }

    /// The voice each preset sets, in the list's order; the song's key stays, and changing it keeps
    /// the preset.
    #[test]
    fn a_harmonizer_preset_sets_the_voice_and_keeps_the_songs_key() {
        let value = |node: &Node, id| node.parameters.value(find(node, id).unwrap());
        let set = |node: &mut Node, id, v| {
            node.parameters.set(find(node, id).unwrap(), v);
            follow(node, id, v);
        };
        // (interval, direction, mix), in the list's order.
        let expected = [
            (3.0, ABOVE, 50.0),
            (3.0, BELOW, 50.0),
            (6.0, ABOVE, 50.0),
            (6.0, BELOW, 50.0),
            (5.0, ABOVE, 50.0),
            (4.0, BELOW, 50.0),
            (3.0, ABOVE, 30.0),
        ];
        assert_eq!(
            preset_list(Processor::Harmonizer).unwrap().presets.len(),
            expected.len()
        );
        let mut block = Node::block_of(Processor::Harmonizer, "fx");
        set(&mut block, HARMONIZER_TONIC, 9.0);
        set(&mut block, HARMONIZER_SCALE, MAJOR);
        set(&mut block, HARMONIZER_MIX, 80.0);
        for (place, voice) in (1..).zip(expected) {
            set(&mut block, HARMONIZER_PRESET, f64::from(place));
            let got = (
                value(&block, HARMONIZER_INTERVAL),
                value(&block, HARMONIZER_DIRECTION),
                value(&block, HARMONIZER_MIX),
            );
            assert_eq!(got, voice, "preset {place}");
            assert_eq!(value(&block, HARMONIZER_TONIC), 9.0);
            assert_eq!(value(&block, HARMONIZER_SCALE), MAJOR);
            let mut other_song = block.clone();
            set(&mut other_song, HARMONIZER_TONIC, 2.0);
            set(&mut other_song, HARMONIZER_SCALE, NATURAL_MINOR);
            assert_eq!(value(&other_song, HARMONIZER_PRESET), f64::from(place));
            for (id, other) in [
                (HARMONIZER_INTERVAL, if voice.0 == 5.0 { 6.0 } else { 5.0 }),
                (HARMONIZER_DIRECTION, ABOVE + BELOW - voice.1),
                (HARMONIZER_MIX, 45.0),
            ] {
                let mut touched = block.clone();
                set(&mut touched, id, other);
                assert_eq!(value(&touched, HARMONIZER_PRESET), CUSTOM, "{id}");
            }
        }
    }

    /// A pitch shifter's first setting is its list of presets: Custom settings, then nine presets
    /// in their order, named in English and in French.
    #[test]
    fn a_pitch_shifters_first_setting_is_its_preset_list_of_eleven_choices() {
        let node = Node::block_of(Processor::Pitch, "fx");
        let list = for_node(&node)[0];
        assert_eq!(list.id, PITCH_PRESET);
        assert_eq!(
            node.parameters.value(&list),
            0.0,
            "Custom settings by default"
        );
        let names = |locale| {
            with_locale(locale, || {
                let mut all = vec![list.label()];
                all.extend((0..11).map(|v| list.choice_label(f64::from(v))));
                all
            })
        };
        assert_eq!(
            names("en"),
            [
                "Preset",
                "Custom settings",
                "Half step down",
                "Whole step down",
                "Octave below",
                "Octave above",
                "Octave doubling",
                "Low octave doubling",
                "Fifth doubling",
                "Fourth doubling",
                "Major third doubling",
                "Minor third doubling",
            ]
        );
        assert_eq!(
            names("fr"),
            [
                "Préréglage",
                "Personnalisé",
                "Un demi-ton plus bas",
                "Un ton plus bas",
                "Octave en dessous",
                "Octave au-dessus",
                "Doublure à l’octave",
                "Doublure à l’octave grave",
                "Doublure à la quinte",
                "Doublure à la quarte",
                "Doublure à la tierce majeure",
                "Doublure à la tierce mineure",
            ]
        );
        assert!(!list.is_valid(11.0));
    }

    /// Each pitch preset sets the transposition, the window and the mix, within their limits, from
    /// any values set before; touching one of the three makes the list Custom settings again.
    #[test]
    fn a_pitch_preset_sets_its_three_values_and_a_touch_makes_it_custom() {
        let value = |node: &Node, id| node.parameters.value(find(node, id).unwrap());
        let set = |node: &mut Node, id, v| {
            let d = find(node, id).unwrap();
            node.parameters.set(d, v);
            follow(node, id, v);
        };
        // (transposition, window, mix), in the list's order.
        let expected = [
            (-1.0, 30.0, 100.0),
            (-2.0, 30.0, 100.0),
            (-12.0, 30.0, 100.0),
            (12.0, 30.0, 100.0),
            (12.0, 30.0, 30.0),
            (-12.0, 40.0, 40.0),
            (7.0, 30.0, 30.0),
            (5.0, 30.0, 30.0),
            (4.0, 30.0, 30.0),
            (3.0, 30.0, 30.0),
        ];
        for (place, (shift, window, mix)) in (1..).zip(expected) {
            let mut pitch = Node::block_of(Processor::Pitch, "fx");
            set(&mut pitch, PITCH_SHIFT, 19.5);
            set(&mut pitch, PITCH_WINDOW, 60.0);
            set(&mut pitch, PITCH_MIX, 55.0);
            set(&mut pitch, PITCH_PRESET, f64::from(place));
            let got = (
                value(&pitch, PITCH_SHIFT),
                value(&pitch, PITCH_WINDOW),
                value(&pitch, PITCH_MIX),
            );
            assert_eq!(got, (shift, window, mix), "preset {place}");
            for id in [PITCH_SHIFT, PITCH_WINDOW, PITCH_MIX] {
                assert!(find(&pitch, id).unwrap().is_valid(value(&pitch, id)));
            }
            assert_eq!(value(&pitch, PITCH_PRESET), f64::from(place));
            for id in [PITCH_SHIFT, PITCH_WINDOW, PITCH_MIX] {
                let mut touched = pitch.clone();
                let other = if id == PITCH_WINDOW { 20.0 } else { 1.5 };
                set(&mut touched, id, other);
                assert_eq!(value(&touched, PITCH_PRESET), 0.0, "{id} after {place}");
            }
        }
    }

    /// The other settings of a band say which one they act on by its frequency, as it is now.
    #[test]
    fn an_equalizers_band_is_named_by_its_frequency() {
        with_locale("fr", || {
            let mut node = Node::block_of(Processor::Equalizer, "fx");
            let names = |node: &Node| -> Vec<String> {
                let all = for_node(node).iter();
                all.map(|d| d.name_on(&node.parameters)).collect()
            };
            assert_eq!(
                names(&node)[..9],
                [
                    "Préréglage",
                    "Fréquence, plateau grave",
                    "Gain, plateau grave 100 Hz",
                    "Fréquence, bande 2",
                    "Gain, bande 250 Hz",
                    "Largeur, bande 250 Hz",
                    "Fréquence, bande 3",
                    "Gain, bande 650 Hz",
                    "Largeur, bande 650 Hz",
                ]
            );
            assert_eq!(
                names(&node)[14..],
                [
                    "Largeur, bande 3500 Hz",
                    "Fréquence, plateau aigu",
                    "Gain, plateau aigu 8000 Hz",
                ]
            );
            let before = names(&node);
            let frequency = find(&node, "equalizer.band3.hz").unwrap();
            node.parameters.set(frequency, 850.5);
            let after = names(&node);
            assert_eq!(
                after[6..9],
                [
                    "Fréquence, bande 3",
                    "Gain, bande 850,5 Hz",
                    "Largeur, bande 850,5 Hz",
                ]
            );
            assert_eq!((&after[..6], &after[9..]), (&before[..6], &before[9..]));
            let gain = find(&node, "equalizer.band3.db").unwrap();
            assert_eq!(
                gain.label_on(&node.parameters),
                "Gain, bande 850,5 Hz, décibels"
            );
            let help = setting_help(gain, &node.parameters, Platform::Windows);
            assert!(help.contains("Gain, bande 850,5 Hz, décibels."), "{help}");
            let help = compact_help(gain, &node.parameters, Platform::Windows);
            assert!(help.contains("Gain, bande 850,5 Hz, de -15 dB"), "{help}");
        });
    }

    /// The first and the last band are shelves, named and explained as such; the four bells between
    /// them keep their name and help.
    #[test]
    fn an_equalizers_first_and_last_bands_are_named_and_explained_as_shelves() {
        let node = Node::block_of(Processor::Equalizer, "fx");
        let read = |id: &str| {
            let descriptor = find(&node, id).unwrap();
            (
                descriptor.name_on(&node.parameters),
                descriptor.purpose(Platform::Windows),
            )
        };
        let bands = |language: &str| -> Vec<[(String, String); 2]> {
            with_locale(language, || {
                (0..6)
                    .map(|band| [read(EQUALIZER_FREQUENCY[band]), read(EQUALIZER_GAIN[band])])
                    .collect()
            })
        };
        let owned = |rows: [[(&str, &str); 2]; 6]| -> Vec<[(String, String); 2]> {
            let own = |(name, help): (&str, &str)| (name.to_string(), help.to_string());
            rows.into_iter().map(|[f, g]| [own(f), own(g)]).collect()
        };
        let bell = |n: &'static str, hz: &'static str| {
            [
                (
                    n,
                    "Sets the frequency this band raises or lowers the sound around.",
                ),
                (hz, "Raises or lowers the band; at 0 dB it is off."),
            ]
        };
        assert_eq!(
            bands("en"),
            owned([
                [
                    (
                        "Frequency, low shelf",
                        "Sets the frequency under which this shelf raises or lowers all the sound.",
                    ),
                    (
                        "Gain, low shelf 100 Hz",
                        "Raises or lowers all the sound under this shelf's frequency; at 0 dB it is off.",
                    ),
                ],
                bell("Frequency, band 2", "Gain, band 250 Hz"),
                bell("Frequency, band 3", "Gain, band 650 Hz"),
                bell("Frequency, band 4", "Gain, band 1600 Hz"),
                bell("Frequency, band 5", "Gain, band 3500 Hz"),
                [
                    (
                        "Frequency, high shelf",
                        "Sets the frequency above which this shelf raises or lowers all the sound.",
                    ),
                    (
                        "Gain, high shelf 8000 Hz",
                        "Raises or lowers all the sound above this shelf's frequency; at 0 dB it is off.",
                    ),
                ],
            ])
        );
        let cloche = |n: &'static str, hz: &'static str| {
            [
                (
                    n,
                    "Règle la fréquence autour de laquelle cette bande renforce ou atténue le son.",
                ),
                (
                    hz,
                    "Renforce ou atténue la bande ; à 0 dB, elle est sans effet.",
                ),
            ]
        };
        assert_eq!(
            bands("fr"),
            owned([
                [
                    (
                        "Fréquence, plateau grave",
                        "Règle la fréquence sous laquelle ce plateau monte ou baisse tout le son.",
                    ),
                    (
                        "Gain, plateau grave 100 Hz",
                        "Monte ou baisse tout le son sous la fréquence de ce plateau ; à 0 dB, il est sans effet.",
                    ),
                ],
                cloche("Fréquence, bande 2", "Gain, bande 250 Hz"),
                cloche("Fréquence, bande 3", "Gain, bande 650 Hz"),
                cloche("Fréquence, bande 4", "Gain, bande 1600 Hz"),
                cloche("Fréquence, bande 5", "Gain, bande 3500 Hz"),
                [
                    (
                        "Fréquence, plateau aigu",
                        "Règle la fréquence au-dessus de laquelle ce plateau monte ou baisse tout le son.",
                    ),
                    (
                        "Gain, plateau aigu 8000 Hz",
                        "Monte ou baisse tout le son au-dessus de la fréquence de ce plateau ; à 0 dB, il est sans effet.",
                    ),
                ],
            ])
        );
    }

    /// A new compressor of the type Studio.
    fn studio() -> Node {
        let mut node = Node::block_of(Processor::Compressor, "fx");
        let kind = find(&node, COMPRESSOR_TYPE).unwrap();
        node.parameters.set(kind, STUDIO);
        node
    }

    #[test]
    fn a_modulation_has_its_preset_then_its_eleven_settings_each_read_with_its_unit() {
        assert_eq!(
            described(Processor::Modulation),
            [
                ("modulation.preset", 0.0, 3.0, 0.0, 1.0, 1.0),
                ("modulation.type", 0.0, 7.0, 0.0, 1.0, 1.0),
                ("modulation.rate.hz", 0.05, 10.0, 0.8, 0.01, 0.1),
                ("modulation.depth.percent", 0.0, 100.0, 50.0, 0.1, 1.0),
                ("modulation.mix.percent", 0.0, 100.0, 50.0, 0.1, 1.0),
                ("modulation.feedback.percent", -95.0, 95.0, 0.0, 0.1, 1.0),
                ("modulation.manual.ms", 0.2, 10.0, 2.0, 0.01, 0.1),
                ("modulation.stages", 0.0, 3.0, 0.0, 1.0, 1.0),
                ("modulation.width.percent", 0.0, 100.0, 100.0, 0.1, 1.0),
                ("modulation.age.percent", 0.0, 100.0, 50.0, 0.1, 1.0),
                ("modulation.drive.percent", 0.0, 100.0, 25.0, 0.1, 1.0),
                ("modulation.compander.percent", 0.0, 100.0, 50.0, 0.1, 1.0),
            ]
        );
        let node = Node::block_of(Processor::Modulation, "fx");
        with_locale("en", || {
            let read: Vec<(String, Vec<String>)> = for_node(&node)
                .iter()
                .map(|d| {
                    let choices = match d.kind {
                        Kind::Choice(values) => values.iter().map(|&v| d.choice_label(v)).collect(),
                        _ => vec![],
                    };
                    (d.label(), choices)
                })
                .collect();
            let none = Vec::<String>::new;
            assert_eq!(
                read,
                [
                    (
                        "Preset".to_string(),
                        [
                            "Custom settings",
                            "Slow chorus",
                            "Slow phaser",
                            "Amp tremolo"
                        ]
                        .map(String::from)
                        .to_vec()
                    ),
                    (
                        "Type".to_string(),
                        [
                            "Chorus",
                            "Three-voice chorus",
                            "Flanger",
                            "Phaser",
                            "Vibrato",
                            "Optical tremolo",
                            "Bias tremolo",
                            "Harmonic tremolo",
                        ]
                        .map(String::from)
                        .to_vec()
                    ),
                    ("Rate, hertz".to_string(), none()),
                    ("Depth, percent".to_string(), none()),
                    ("Mix, percent".to_string(), none()),
                    ("Feedback, percent".to_string(), none()),
                    ("Manual, milliseconds".to_string(), none()),
                    (
                        "Stages".to_string(),
                        ["4 stages", "6 stages", "8 stages", "12 stages"]
                            .map(String::from)
                            .to_vec()
                    ),
                    ("Width, percent".to_string(), none()),
                    ("Age, percent".to_string(), none()),
                    ("Drive, percent".to_string(), none()),
                    ("Compander, percent".to_string(), none()),
                ]
            );
        });
    }

    #[test]
    fn each_effect_has_its_settings_in_reading_order() {
        assert_eq!(
            described(Processor::Gain),
            [
                ("boost.preset", 0.0, 3.0, 0.0, 1.0, 1.0),
                ("boost.type", 0.0, 2.0, 0.0, 1.0, 1.0),
                ("gain.db", -60.0, 24.0, 6.0, 0.1, 1.0),
            ]
        );
        assert_eq!(
            described(Processor::Delay),
            [
                ("delay.preset", 0.0, 10.0, 0.0, 1.0, 1.0),
                ("delay.mode", 0.0, 2.0, 0.0, 1.0, 1.0),
                ("delay.sync", 0.0, 1.0, 0.0, 1.0, 1.0),
                ("delay.time.ms", 1.0, 2000.0, 400.0, 1.0, 10.0),
                ("delay.division", 0.0, 13.0, 5.0, 1.0, 1.0),
                ("delay.tempo.bpm", 20.0, 300.0, 120.0, 0.1, 1.0),
                ("delay.feedback.percent", 0.0, 95.0, 25.0, 0.1, 1.0),
                ("delay.mix.percent", 0.0, 100.0, 25.0, 0.1, 1.0),
                ("delay.width.percent", 0.0, 100.0, 100.0, 0.1, 1.0),
                ("delay.right.first", 0.0, 1.0, 0.0, 1.0, 1.0),
                ("delay.spread.ms", 0.0, 1000.0, 20.0, 1.0, 10.0),
                ("delay.right.ahead", 0.0, 1.0, 0.0, 1.0, 1.0),
                ("delay.lowcut.hz", 20.0, 1000.0, 20.0, 1.0, 10.0),
                ("delay.highcut.hz", 1000.0, 20000.0, 20000.0, 10.0, 100.0),
                ("delay.low.hz", 50.0, 500.0, 200.0, 1.0, 10.0),
                ("delay.low.db", -12.0, 12.0, 0.0, 0.1, 1.0),
                ("delay.mid.hz", 200.0, 5000.0, 1000.0, 10.0, 100.0),
                ("delay.mid.db", -12.0, 12.0, 0.0, 0.1, 1.0),
                ("delay.mid.q", 0.3, 4.0, 0.7, 0.1, 0.5),
                ("delay.high.hz", 1000.0, 10000.0, 4000.0, 10.0, 100.0),
                ("delay.high.db", -12.0, 12.0, 0.0, 0.1, 1.0),
                ("delay.model.input.db", -24.0, 24.0, 0.0, 0.1, 1.0),
                ("delay.model.output.db", -24.0, 24.0, 0.0, 0.1, 1.0),
            ]
        );
        assert_eq!(
            described(Processor::Reverb),
            [
                ("reverb.preset", 0.0, 7.0, 0.0, 1.0, 1.0),
                ("reverb.type", 0.0, 4.0, 0.0, 1.0, 1.0),
                ("reverb.decay.percent", 0.0, 100.0, 50.0, 0.1, 1.0),
                ("reverb.damping.percent", 0.0, 100.0, 50.0, 0.1, 1.0),
                ("reverb.mix.percent", 0.0, 100.0, 25.0, 0.1, 1.0),
                ("reverb.width.percent", 0.0, 100.0, 100.0, 0.1, 1.0),
            ]
        );
        // A new compressor is of the type Pedal.
        assert_eq!(
            described(Processor::Compressor),
            [
                ("compressor.preset", 0.0, 7.0, 0.0, 1.0, 1.0),
                ("compressor.type", 0.0, 1.0, 0.0, 1.0, 1.0),
                ("pedal.compressor.sustain", 0.0, 10.0, 5.0, 0.1, 1.0),
                ("pedal.compressor.attack", 0.0, 1.0, 0.0, 1.0, 1.0),
                ("pedal.compressor.mix.percent", 0.0, 100.0, 100.0, 0.1, 1.0),
                ("pedal.compressor.level.db", -24.0, 24.0, 0.0, 0.1, 1.0),
            ]
        );
        assert_eq!(
            described_node(&studio()),
            [
                ("compressor.preset", 0.0, 7.0, 0.0, 1.0, 1.0),
                ("compressor.type", 0.0, 1.0, 0.0, 1.0, 1.0),
                ("compressor.threshold.db", -60.0, 0.0, -18.0, 0.1, 1.0),
                ("compressor.ratio", 1.0, 20.0, 4.0, 0.1, 1.0),
                ("compressor.attack.ms", 0.1, 100.0, 10.0, 0.1, 1.0),
                ("compressor.release.ms", 10.0, 2000.0, 100.0, 1.0, 10.0),
                ("compressor.output.gain.db", -24.0, 24.0, 0.0, 0.1, 1.0),
                ("compressor.mix.percent", 0.0, 100.0, 100.0, 0.1, 1.0),
            ]
        );
        assert_eq!(
            described(Processor::NoiseGate),
            [
                ("gate.preset", 0.0, 2.0, 0.0, 1.0, 1.0),
                ("gate.threshold.db", -100.0, 0.0, -80.0, 0.1, 1.0),
                ("gate.release.ms", 5.0, 500.0, 50.0, 1.0, 10.0),
                ("gate.hold.ms", 0.0, 200.0, 20.0, 1.0, 10.0),
                ("gate.range.db", 20.0, 80.0, 80.0, 0.1, 1.0),
            ]
        );
        // The level in a block gain's steps, the mix at 100 % to play the response alone.
        assert_eq!(
            described(Processor::Convolution),
            [
                ("convolution.level.db", -24.0, 24.0, 0.0, 0.1, 1.0),
                ("convolution.mix.percent", 0.0, 100.0, 100.0, 0.1, 1.0),
            ]
        );
        let all = [
            Node::block_of(Processor::Gain, "fx"),
            Node::block_of(Processor::Delay, "fx"),
            Node::block_of(Processor::Reverb, "fx"),
            Node::block_of(Processor::Compressor, "fx"),
            studio(),
            Node::block_of(Processor::NoiseGate, "fx"),
            Node::block_of(Processor::Convolution, "fx"),
        ];
        for node in &all {
            assert!(for_node(node).iter().all(|d| {
                d.kind == Kind::Continuous
                    || [
                        BOOST_TYPE,
                        BOOST_PRESET,
                        GATE_PRESET,
                        REVERB_TYPE,
                        REVERB_PRESET,
                        COMPRESSOR_TYPE,
                        COMPRESSOR_PRESET,
                        PEDAL_ATTACK,
                        DELAY_MODE,
                        DELAY_PRESET,
                        DELAY_SYNC,
                        DELAY_DIVISION,
                        DELAY_RIGHT_FIRST,
                        DELAY_SPREAD,
                        DELAY_RIGHT_AHEAD,
                    ]
                    .contains(&d.id)
            }));
        }
    }

    #[test]
    fn a_delay_chooses_its_mode_among_normal_ping_pong_and_offset_normal_by_default() {
        let delay = Node::block_of(Processor::Delay, "fx");
        let mode = find(&delay, DELAY_MODE).unwrap();
        assert_eq!(mode.kind, Kind::Choice(&[0.0, 1.0, 2.0]));
        assert_eq!(delay.parameters.value(mode), NORMAL);
        assert!(!mode.is_valid(0.5));
        assert!(!mode.is_valid(3.0));
        let names = |locale| {
            with_locale(locale, || {
                let mut all = vec![mode.label()];
                all.extend([NORMAL, PING_PONG, OFFSET].map(|v| mode.choice_label(v)));
                all
            })
        };
        assert_eq!(names("en"), ["Mode", "Normal", "Ping-pong", "Offset"]);
        assert_eq!(names("fr"), ["Mode", "Normal", "Ping-pong", "Décalage"]);
        // The spread is a whole number of milliseconds, stepped by 1 and by 10.
        let spread = find(&delay, DELAY_SPREAD).unwrap();
        assert_eq!(spread.kind, Kind::Whole);
        assert_eq!(spread.parse("35 ms"), Ok(35.0));
        assert_eq!(spread.parse("20.5"), Err(Refused));
        assert_eq!(spread.parse("1001"), Err(Refused));
        assert_eq!(spread.step(20.0, 1, false), 21.0);
        assert_eq!(spread.step(20.0, -1, true), 10.0);
        assert_eq!(spread.step(0.0, -1, false), 0.0);
    }

    /// The loop model's drive and level act only while the delay has a loop model: without one
    /// they are shown unavailable, and keep their values for when one comes.
    #[test]
    fn a_delays_loop_model_drive_and_level_act_only_with_a_loop_model() {
        let mut delay = Node::block_of(Processor::Delay, "fx");
        let drive = find(&delay, DELAY_MODEL_DRIVE).unwrap();
        let level = find(&delay, DELAY_MODEL_LEVEL).unwrap();
        delay.parameters.set(drive, 6.0);
        assert!(!is_active(&delay, drive), "no model, no drive");
        assert!(!is_active(&delay, level), "no model, no level");
        delay.model = Some(crate::model::ModelAsset {
            path: "tape.nam".into(),
            sha256: "1".repeat(64),
            assumed_sample_rate: None,
            submodel: None,
        });
        assert!(is_active(&delay, drive));
        assert!(is_active(&delay, level));
        assert_eq!(delay.parameters.value(drive), 6.0, "its value kept");
        // The rest of the delay acts with or without a model.
        assert!(is_active(&delay, find(&delay, DELAY_HIGH_CUT).unwrap()));
    }

    /// A delay preset sets the delay's mode, time and EQ; touching one of them makes it Custom,
    /// and the others (tempo, width, the loop model's drive and level) stay as they are.
    #[test]
    fn a_delay_preset_sets_its_values_and_a_touch_makes_it_custom() {
        let mut delay = Node::block_of(Processor::Delay, "fx");
        let value = |node: &Node, id| node.parameters.value(find(node, id).unwrap());
        let set = |node: &mut Node, id, v| {
            let d = find(node, id).unwrap();
            node.parameters.set(d, v);
            follow(node, id, v);
        };
        set(&mut delay, DELAY_TEMPO, 96.0);
        set(&mut delay, DELAY_MODEL_DRIVE, 6.0);
        set(&mut delay, DELAY_PRESET, TAPE_ECHO);
        assert_eq!(value(&delay, DELAY_TIME), 330.0);
        assert_eq!(value(&delay, DELAY_HIGH_CUT), 4000.0);
        assert_eq!(value(&delay, DELAY_MID_GAIN), 3.0);
        assert_eq!(value(&delay, DELAY_SYNC), 0.0);
        assert_eq!(
            value(&delay, DELAY_TEMPO),
            96.0,
            "the tempo is the player's"
        );
        assert_eq!(value(&delay, DELAY_MODEL_DRIVE), 6.0, "so is the drive");
        set(&mut delay, DELAY_PRESET, PING_PONG_EIGHTHS);
        assert_eq!(value(&delay, DELAY_MODE), PING_PONG);
        assert_eq!(value(&delay, DELAY_SYNC), 1.0);
        assert_eq!(value(&delay, DELAY_DIVISION), EIGHTH);
        assert_eq!(value(&delay, DELAY_PRESET), PING_PONG_EIGHTHS);
        set(&mut delay, DELAY_WIDTH, 50.0);
        assert_eq!(
            value(&delay, DELAY_PRESET),
            PING_PONG_EIGHTHS,
            "width is not the preset's"
        );
        set(&mut delay, DELAY_HIGH_CUT, 5000.0);
        assert_eq!(value(&delay, DELAY_PRESET), DELAY_CUSTOM);
        // Every preset's values are within their settings' limits.
        for preset in preset_list(Processor::Delay).unwrap().presets {
            for &(id, v) in preset.values {
                assert!(find(&delay, id).unwrap().is_valid(v), "{id} {v}");
            }
        }
        // The compressor's presets are not the delay's.
        assert!(find(&delay, COMPRESSOR_PRESET).is_none());
    }

    /// Which of a delay's settings act, in each of its modes.
    #[test]
    fn a_modulations_settings_act_according_to_its_type() {
        let mut modulation = Node::block_of(Processor::Modulation, "fx");
        let kind = find(&modulation, MODULATION_TYPE).unwrap();
        let active = |node: &Node| -> Vec<&str> {
            for_node(node)
                .iter()
                .filter(|d| is_active(node, d))
                .map(|d| d.id)
                .collect()
        };
        let (rate, depth, age) = (MODULATION_RATE, MODULATION_DEPTH, MODULATION_AGE);
        let expected: [(f64, Vec<&str>); 8] = [
            (
                CHORUS,
                vec![
                    MODULATION_MIX,
                    MODULATION_WIDTH,
                    MODULATION_DRIVE,
                    MODULATION_COMPANDER,
                ],
            ),
            (
                THREE_VOICE_CHORUS,
                vec![
                    MODULATION_MIX,
                    MODULATION_WIDTH,
                    MODULATION_DRIVE,
                    MODULATION_COMPANDER,
                ],
            ),
            (
                FLANGER,
                vec![
                    MODULATION_MIX,
                    MODULATION_FEEDBACK,
                    MODULATION_MANUAL,
                    MODULATION_DRIVE,
                    MODULATION_COMPANDER,
                ],
            ),
            (
                PHASER,
                vec![
                    MODULATION_MIX,
                    MODULATION_FEEDBACK,
                    MODULATION_STAGES,
                    MODULATION_DRIVE,
                ],
            ),
            (VIBRATO, vec![MODULATION_DRIVE, MODULATION_COMPANDER]),
            (OPTICAL_TREMOLO, vec![]),
            (BIAS_TREMOLO, vec![MODULATION_DRIVE]),
            (HARMONIC_TREMOLO, vec![]),
        ];
        for (value, own) in expected {
            modulation.parameters.set(kind, value);
            let acting = active(&modulation);
            let mut wanted = vec![MODULATION_PRESET, MODULATION_TYPE, rate, depth];
            wanted.extend(own);
            wanted.push(age);
            let mut sorted_acting = acting.clone();
            sorted_acting.sort_unstable();
            wanted.sort_unstable();
            assert_eq!(sorted_acting, wanted, "type {value}");
        }
        assert_eq!(for_node(&modulation).len(), 12);
        // A type and a phaser's stages are chosen from lists; the type names its effect.
        with_locale("en", || {
            assert_eq!(kind.choice_label(BIAS_TREMOLO), "Bias tremolo");
            let stages = find(&modulation, MODULATION_STAGES).unwrap();
            assert_eq!(stages.choice_label(3.0), "12 stages");
            let rate = find(&modulation, MODULATION_RATE).unwrap();
            assert_eq!(rate.format(0.8), "0.8 Hz");
        });
    }

    #[test]
    fn a_delays_settings_act_according_to_its_mode_and_keep_their_values_while_they_do_not() {
        let mut delay = Node::block_of(Processor::Delay, "fx");
        let mode = find(&delay, DELAY_MODE).unwrap();
        let spread = find(&delay, DELAY_SPREAD).unwrap();
        delay.parameters.set(spread, 150.0);
        let active = |node: &Node| -> Vec<&str> {
            for_node(node)
                .iter()
                .filter(|d| is_active(node, d))
                .map(|d| d.id)
                .collect()
        };
        // The EQ always acts; without a loop model, its drive and level do not.
        const TAIL: [&str; 9] = [
            DELAY_LOW_CUT,
            DELAY_HIGH_CUT,
            DELAY_LOW_FREQUENCY,
            DELAY_LOW_GAIN,
            DELAY_MID_FREQUENCY,
            DELAY_MID_GAIN,
            DELAY_MID_Q,
            DELAY_HIGH_FREQUENCY,
            DELAY_HIGH_GAIN,
        ];
        let with_tail = |head: &[&'static str]| -> Vec<&'static str> {
            head.iter().copied().chain(TAIL).collect()
        };
        assert_eq!(
            active(&delay),
            with_tail(&[
                DELAY_PRESET,
                DELAY_MODE,
                DELAY_SYNC,
                DELAY_TIME,
                DELAY_FEEDBACK,
                DELAY_MIX
            ])
        );
        delay.parameters.set(mode, PING_PONG);
        assert_eq!(
            active(&delay),
            with_tail(&[
                DELAY_PRESET,
                DELAY_MODE,
                DELAY_SYNC,
                DELAY_TIME,
                DELAY_FEEDBACK,
                DELAY_MIX,
                DELAY_WIDTH,
                DELAY_RIGHT_FIRST
            ])
        );
        delay.parameters.set(mode, OFFSET);
        assert_eq!(
            active(&delay),
            with_tail(&[
                DELAY_PRESET,
                DELAY_MODE,
                DELAY_SYNC,
                DELAY_TIME,
                DELAY_FEEDBACK,
                DELAY_MIX,
                DELAY_WIDTH,
                DELAY_SPREAD,
                DELAY_RIGHT_AHEAD
            ])
        );
        // Synced, the note value and the tempo take the time's place.
        delay.parameters.set(mode, NORMAL);
        let sync = find(&delay, DELAY_SYNC).unwrap();
        delay.parameters.set(sync, 1.0);
        assert_eq!(
            active(&delay),
            with_tail(&[
                DELAY_PRESET,
                DELAY_MODE,
                DELAY_SYNC,
                DELAY_DIVISION,
                DELAY_TEMPO,
                DELAY_FEEDBACK,
                DELAY_MIX
            ])
        );
        delay.parameters.set(sync, 0.0);
        // Every mode shows all the settings, and an inactive one keeps its value.
        assert_eq!(for_node(&delay).len(), 23);
        assert_eq!(delay.parameters.value(spread), 150.0);
        // The other blocks' settings always act.
        for node in [
            Node::block("amp"),
            Node::block_of(Processor::Reverb, "fx"),
            studio(),
            Node::block_of(Processor::Compressor, "fx"),
        ] {
            assert!(for_node(&node).iter().all(|d| is_active(&node, d)));
        }
    }

    #[test]
    fn a_new_boost_has_a_gain_of_6_db_and_a_new_nam_block_an_input_gain_of_0_db() {
        let gain = |processor| {
            let node = Node::block_of(processor, "fx");
            node.parameters.value(find(&node, GAIN).unwrap())
        };
        assert_eq!(gain(Processor::Gain), 6.0);
        assert_eq!(gain(Processor::Nam), 0.0);
    }

    #[test]
    fn a_boost_chooses_its_type_among_clean_treble_and_mid_clean_by_default() {
        let boost = Node::block_of(Processor::Gain, "fx");
        let kind = find(&boost, BOOST_TYPE).unwrap();
        assert_eq!(kind.kind, Kind::Choice(&[0.0, 1.0, 2.0]));
        assert_eq!(boost.parameters.value(kind), CLEAN);
        assert_eq!(kind.step(CLEAN, 1, false), TREBLE);
        assert_eq!(kind.step(MID, 1, false), MID);
        assert!(!kind.is_valid(0.5));
        assert!(!kind.is_valid(3.0));
        let names = |locale| {
            with_locale(locale, || {
                let mut all = vec![kind.label()];
                all.extend([CLEAN, TREBLE, MID].map(|v| kind.choice_label(v)));
                all
            })
        };
        assert_eq!(names("en"), ["Type", "Clean", "Treble", "Middle"]);
        assert_eq!(names("fr"), ["Type", "Propre", "Aigus", "Médiums"]);
        // The NAM block keeps its input gain and has no type.
        let nam = Node::block_of(Processor::Nam, "amp");
        assert_eq!(find(&nam, BOOST_TYPE), None);
        with_locale("fr", || {
            assert_eq!(find(&nam, GAIN).unwrap().label(), "Gain d’entrée, décibels")
        });
    }

    #[test]
    fn a_reverb_chooses_its_type_among_five_digital_by_default() {
        let reverb = Node::block_of(Processor::Reverb, "fx");
        let kind = find(&reverb, REVERB_TYPE).unwrap();
        assert_eq!(kind.kind, Kind::Choice(&[0.0, 1.0, 2.0, 3.0, 4.0]));
        assert_eq!(reverb.parameters.value(kind), DIGITAL);
        assert_eq!(kind.step(DIGITAL, 1, false), ROOM);
        assert_eq!(kind.step(HALL, 1, false), HALL);
        assert!(!kind.is_valid(1.5));
        assert!(!kind.is_valid(5.0));
        let names = |locale| {
            with_locale(locale, || {
                let mut all = vec![kind.label()];
                all.extend([DIGITAL, ROOM, PLATE, SPRING, HALL].map(|v| kind.choice_label(v)));
                all
            })
        };
        assert_eq!(
            names("en"),
            ["Type", "Digital", "Room", "Plate", "Spring", "Hall"]
        );
        assert_eq!(
            names("fr"),
            ["Type", "Numérique", "Pièce", "Plaque", "Ressort", "Hall"]
        );
    }

    /// A reverb's first setting is its preset, on Custom settings; each preset sets the type, the
    /// decay, the damping, the mix and the width, and touching one of them makes it Custom again.
    #[test]
    fn a_reverb_preset_sets_its_type_and_four_values_and_a_touch_makes_it_custom() {
        let mut reverb = Node::block_of(Processor::Reverb, "fx");
        assert_eq!(for_node(&reverb)[0].id, REVERB_PRESET);
        let value = |node: &Node, id| node.parameters.value(find(node, id).unwrap());
        assert_eq!(value(&reverb, REVERB_PRESET), CUSTOM);
        let set = |node: &mut Node, id, v| {
            let d = find(node, id).unwrap();
            node.parameters.set(d, v);
            follow(node, id, v);
        };
        // Type, decay, damping, mix, width.
        let expected = [
            (SMALL_ROOM, [ROOM, 30.0, 55.0, 20.0, 100.0]),
            (SURF_SPRING, [SPRING, 50.0, 40.0, 35.0, 100.0]),
            (LARGE_PLATE, [PLATE, 75.0, 40.0, 30.0, 100.0]),
            (AMP_SPRING, [SPRING, 30.0, 50.0, 18.0, 100.0]),
            (SHORT_PLATE, [PLATE, 35.0, 45.0, 20.0, 100.0]),
            (AMBIENT_WASH, [DIGITAL, 92.0, 30.0, 50.0, 100.0]),
            (HALL_PRESET, [HALL, 55.0, 45.0, 25.0, 100.0]),
        ];
        let five = [
            REVERB_TYPE,
            REVERB_DECAY,
            REVERB_DAMPING,
            REVERB_MIX,
            REVERB_WIDTH,
        ];
        for (preset, values) in expected {
            // Away from every value first, so that each one is seen set by the preset.
            for id in five {
                set(&mut reverb, id, if id == REVERB_TYPE { ROOM } else { 1.0 });
            }
            set(&mut reverb, REVERB_PRESET, preset);
            assert_eq!(five.map(|id| value(&reverb, id)), values, "preset {preset}");
            assert_eq!(value(&reverb, REVERB_PRESET), preset);
        }
        for id in five {
            set(&mut reverb, REVERB_PRESET, SMALL_ROOM);
            let d = find(&reverb, id).unwrap();
            let touched = d.step(value(&reverb, id), -1, false);
            assert_ne!(touched, value(&reverb, id), "{id}");
            set(&mut reverb, id, touched);
            assert_eq!(value(&reverb, REVERB_PRESET), CUSTOM, "{id}");
        }
        let list = find(&reverb, REVERB_PRESET).unwrap();
        let names = |locale| {
            with_locale(locale, || {
                let mut all = vec![list.label()];
                all.extend((0..=7).map(|v| list.choice_label(f64::from(v))));
                all
            })
        };
        assert_eq!(
            names("en"),
            [
                "Preset",
                "Custom settings",
                "Small room",
                "Surf spring",
                "Large plate",
                "Amp spring",
                "Short plate",
                "Ambient wash",
                "Hall"
            ]
        );
        assert_eq!(
            names("fr"),
            [
                "Préréglage",
                "Personnalisé",
                "Petite pièce",
                "Ressort surf",
                "Grande plaque",
                "Ressort d’ampli",
                "Plaque courte",
                "Nappe d’ambiance",
                "Hall"
            ]
        );
        assert!(!list.is_valid(8.0));
    }

    #[test]
    fn a_compressor_chooses_its_type_between_pedal_and_studio_pedal_by_default() {
        let compressor = Node::block_of(Processor::Compressor, "fx");
        let kind = find(&compressor, COMPRESSOR_TYPE).unwrap();
        assert_eq!(kind.kind, Kind::Choice(&[0.0, 1.0]));
        assert_eq!(compressor.parameters.value(kind), PEDAL);
        assert_eq!(kind.step(PEDAL, 1, false), STUDIO);
        assert_eq!(kind.step(STUDIO, 1, false), STUDIO);
        assert!(!kind.is_valid(0.5));
        assert!(!kind.is_valid(2.0));
        let names = |locale| {
            with_locale(locale, || {
                let mut all = vec![kind.label()];
                all.extend([PEDAL, STUDIO].map(|v| kind.choice_label(v)));
                all
            })
        };
        assert_eq!(names("en"), ["Type", "Pedal", "Studio"]);
        assert_eq!(names("fr"), ["Type", "Pédale", "Studio"]);
    }

    #[test]
    fn a_compressor_keeps_the_values_of_the_type_it_does_not_show() {
        let mut node = Node::block_of(Processor::Compressor, "fx");
        let sustain = find(&node, PEDAL_SUSTAIN).unwrap();
        node.parameters.set(sustain, 7.5);
        let kind = find(&node, COMPRESSOR_TYPE).unwrap();
        node.parameters.set(kind, STUDIO);
        // Studio shows none of Pedal's settings, but holds them, and they stay settable.
        assert!(for_node(&node).iter().all(|d| d.id != PEDAL_SUSTAIN));
        assert_eq!(find(&node, PEDAL_SUSTAIN), Some(sustain));
        let ratio = find(&node, COMPRESSOR_RATIO).unwrap();
        node.parameters.set(ratio, 8.0);
        node.parameters.set(kind, PEDAL);
        assert!(for_node(&node).iter().all(|d| d.id != COMPRESSOR_RATIO));
        assert_eq!(node.parameters.value(sustain), 7.5);
        node.parameters.set(kind, STUDIO);
        assert_eq!(node.parameters.value(ratio), 8.0);
        // Another block holds neither.
        assert_eq!(
            find(&Node::block_of(Processor::Delay, "fx"), PEDAL_SUSTAIN),
            None
        );
    }

    #[test]
    fn effect_settings_say_their_units_in_french() {
        with_locale("fr", || {
            let labels = |processor| -> Vec<(String, String)> {
                for_node(&Node::block_of(processor, "fx"))
                    .iter()
                    .map(|d| (d.label(), d.format(d.default)))
                    .collect()
            };
            let pairs = |list: &[(&str, &str)]| -> Vec<(String, String)> {
                list.iter()
                    .map(|(a, b)| (a.to_string(), b.to_string()))
                    .collect()
            };
            assert_eq!(
                labels(Processor::Gain),
                pairs(&[
                    ("Préréglage", "0"),
                    ("Type", "0"),
                    ("Gain d’entrée, décibels", "6 dB")
                ])
            );
            assert_eq!(
                labels(Processor::Delay),
                pairs(&[
                    ("Préréglage", "0"),
                    ("Mode", "0"),
                    ("Synchro au tempo", "0"),
                    ("Durée, millisecondes", "400 ms"),
                    ("Valeur de note", "5"),
                    ("Tempo, battements par minute", "120 BPM"),
                    ("Réinjection, pour cent", "25 %"),
                    ("Mélange, pour cent", "25 %"),
                    ("Largeur, pour cent", "100 %"),
                    ("Premier écho à droite", "0"),
                    ("Écart, millisecondes", "20 ms"),
                    ("Droite en avance", "0"),
                    ("Coupe-bas des répétitions, hertz", "20 Hz"),
                    ("Coupe-haut des répétitions, hertz", "20000 Hz"),
                    ("Fréquence du plateau grave, hertz", "200 Hz"),
                    ("Gain du plateau grave, décibels", "0 dB"),
                    ("Fréquence de la bande médium, hertz", "1000 Hz"),
                    ("Gain de la bande médium, décibels", "0 dB"),
                    ("Largeur de la bande médium (Q)", "0,7"),
                    ("Fréquence du plateau aigu, hertz", "4000 Hz"),
                    ("Gain du plateau aigu, décibels", "0 dB"),
                    ("Gain d’entrée du modèle de boucle, décibels", "0 dB"),
                    ("Niveau du modèle de boucle, décibels", "0 dB"),
                ])
            );
            assert_eq!(
                labels(Processor::Reverb),
                pairs(&[
                    ("Préréglage", "0"),
                    ("Type", "0"),
                    ("Persistance, pour cent", "50 %"),
                    ("Amortissement des aigus, pour cent", "50 %"),
                    ("Mélange, pour cent", "25 %"),
                    ("Largeur, pour cent", "100 %"),
                ])
            );
            let shown = |node: &Node| -> Vec<(String, String)> {
                for_node(node)
                    .iter()
                    .map(|d| (d.label(), d.format(d.default)))
                    .collect()
            };
            assert_eq!(
                shown(&studio()),
                pairs(&[
                    ("Préréglage", "0"),
                    ("Type", "0"),
                    ("Seuil, décibels pleine échelle", "-18 dBFS"),
                    ("Ratio", "4"),
                    ("Attaque, millisecondes", "10 ms"),
                    ("Relâchement, millisecondes", "100 ms"),
                    ("Gain de sortie, décibels", "0 dB"),
                    ("Mélange, pour cent", "100 %"),
                ])
            );
            let preset = find(
                &Node::block_of(Processor::Compressor, "fx"),
                COMPRESSOR_PRESET,
            );
            let preset = preset.unwrap();
            assert_eq!(
                [CUSTOM, LIGHT, SUSTAIN, SQUASH, LIMITER, STEADY_BASS]
                    .map(|v| preset.choice_label(v)),
                [
                    "Personnalisé",
                    "Léger",
                    "Sustain",
                    "Squash",
                    "Limiteur",
                    "Basse régulière"
                ]
            );
            assert_eq!(
                labels(Processor::NoiseGate),
                pairs(&[
                    ("Préréglage", "0"),
                    ("Seuil, décibels pleine échelle", "-80 dBFS"),
                    ("Relâchement, millisecondes", "50 ms"),
                    ("Maintien, millisecondes", "20 ms"),
                    ("Plage, décibels", "80 dB"),
                ])
            );
            assert_eq!(
                labels(Processor::Compressor),
                pairs(&[
                    ("Préréglage", "0"),
                    ("Type", "0"),
                    ("Sustain", "5"),
                    ("Attaque", "0"),
                    ("Mélange, pour cent", "100 %"),
                    ("Niveau, décibels", "0 dB"),
                ])
            );
            assert_eq!(
                labels(Processor::Convolution),
                pairs(&[
                    ("Niveau, décibels", "0 dB"),
                    ("Mélange, pour cent", "100 %")
                ])
            );
            let attack = find(&Node::block_of(Processor::Compressor, "fx"), PEDAL_ATTACK).unwrap();
            assert_eq!(
                [FAST, SLOW].map(|v| attack.choice_label(v)),
                ["Rapide", "Lente"]
            );
            let time = find(&Node::block_of(Processor::Delay, "fx"), DELAY_TIME).unwrap();
            assert_eq!(time.parse("250 ms"), Ok(250.0));
            assert_eq!(time.parse("0,5"), Err(Refused));
            let mix = find(&Node::block_of(Processor::Delay, "fx"), DELAY_MIX).unwrap();
            assert_eq!(mix.parse("12,5 %"), Ok(12.5));
            let threshold = &for_node(&studio())[2];
            assert_eq!(threshold.parse("-20 dBFS"), Ok(-20.0));
            assert_eq!(
                threshold.refusal_text(),
                "Saisissez une valeur comprise entre -60 dBFS et 0 dBFS. L’unité est facultative."
            );
        });
    }

    #[test]
    fn the_output_gain_describes_its_limits_steps_and_default() {
        let gain = nam(OUTPUT_GAIN);
        assert_eq!(
            (gain.minimum, gain.maximum, gain.default),
            (-40.0, 40.0, 0.0)
        );
        assert_eq!(gain.step(0.0, 1, false), 0.1);
        assert_eq!(gain.step(0.0, -1, true), -1.0);
        // Steps add up in decimal: no 0.30000000000000004.
        let three = (0..3).fold(0.0, |v, _| gain.step(v, 1, false));
        assert_eq!(three, 0.3);
        // An exact value typed off the grid keeps its digits.
        assert_eq!(gain.step(1.234, 1, false), 1.334);
        assert_eq!(gain.step(39.95, 1, true), 40.0);
        assert_eq!(gain.step(-40.0, -1, false), -40.0);
        assert_eq!(gain.step(40.0, 1, true), 40.0);
        assert_eq!(gain.step(-39.5, -1, true), -40.0);
        assert_eq!(gain.step(-40.0, -1, true), -40.0);
    }

    #[test]
    fn a_nam_blocks_mix_says_what_it_mixes_and_starts_at_the_model_alone() {
        let mix = nam(NAM_MIX);
        assert_eq!((mix.minimum, mix.maximum, mix.default), (0.0, 100.0, 100.0));
        assert_eq!(
            with_locale("en", || mix.label()),
            "Input / model mix, percent"
        );
        with_locale("fr", || {
            assert_eq!(mix.label(), "Mélange entrée / modèle, pour cent");
            assert_eq!(mix.format(62.5), "62,5 %");
        });
    }

    #[test]
    fn booleans_and_choices_step_through_their_values() {
        let mute = find(&Node::lane("A", vec![]), MUTE).unwrap();
        assert_eq!(mute.kind, Kind::Boolean);
        assert_eq!(mute.step(0.0, 1, false), 1.0);
        assert_eq!(mute.step(1.0, 1, true), 1.0);
        let mode = nam(OUTPUT_MODE);
        assert_eq!(mode.step(0.0, 1, false), 1.0);
        assert_eq!(mode.step(1.0, -1, false), 0.0);
        assert!(mode.is_valid(1.0));
        assert!(!mode.is_valid(0.5));
        assert!(!mute.is_valid(2.0));
        assert!(!nam(GAIN).is_valid(f64::NAN));
    }

    #[test]
    fn values_are_written_and_read_with_the_languages_separator() {
        with_locale("fr", || {
            let gain = nam(OUTPUT_GAIN);
            assert_eq!(gain.format(-17.9), "-17,9 dB");
            assert_eq!(gain.format(0.0), "0 dB");
            assert_eq!(nam(TONE_BASS).format(5.5), "5,5");
            assert_eq!(gain.label(), "Volume de sortie, décibels");
            assert_eq!(nam(TONE_BASS).label(), "Basses");
            assert_eq!(gain.parse("-17,9"), Ok(-17.9));
            assert_eq!(gain.parse(" 3,5 dB "), Ok(3.5));
            assert_eq!(gain.parse("+2db"), Ok(2.0));
            // A point is no thousands separator here: it is taken for a decimal one too.
            assert_eq!(gain.parse("1.5"), Ok(1.5));
            assert_eq!(nam(OUTPUT_MODE).choice_label(1.0), "Normalisé");
        });
    }

    #[test]
    fn values_are_written_and_read_with_the_languages_separator_in_english() {
        with_locale("en", || {
            let gain = nam(OUTPUT_GAIN);
            assert_eq!(gain.format(-17.9), "-17.9 dB");
            assert_eq!(gain.label(), "Output volume, decibels");
            assert_eq!(nam(OUTPUT_MODE).choice_label(0.0), "Raw");
        });
    }

    #[test]
    fn a_typed_value_out_of_limits_or_not_a_number_is_refused_and_says_the_limits() {
        with_locale("fr", || {
            let gain = nam(OUTPUT_GAIN);
            assert_eq!(gain.parse("41"), Err(Refused));
            assert_eq!(gain.parse("abc"), Err(Refused));
            assert_eq!(gain.parse("inf"), Err(Refused));
            assert_eq!(gain.parse(""), Err(Refused));
            assert_eq!(
                gain.refusal_text(),
                "Saisissez une valeur comprise entre -40 dB et 40 dB. L’unité est facultative."
            );
        });
    }

    #[test]
    fn a_node_reads_its_default_until_a_value_is_set_and_a_default_is_not_stored() {
        let mut parameters = Parameters::default();
        let gain = nam(OUTPUT_GAIN);
        assert_eq!(parameters.value(gain), 0.0);
        parameters.set(gain, 6.0);
        assert_eq!(parameters.value(gain), 6.0);
        parameters.set(gain, 0.0);
        assert_eq!(parameters, Parameters::default());
    }

    #[test]
    fn the_help_of_a_setting_gives_its_steps_and_limits_from_its_descriptor() {
        with_locale("fr", || {
            let help = setting_help(nam(OUTPUT_GAIN), &Parameters::default(), Platform::Windows);
            assert!(
                help.contains(
                    ". Volume de sortie, décibels. Haut et Bas changent la valeur de 0,1 dB ; Page précédente et Page suivante de 1 dB. \
                     Les limites vont de -40 dB à 40 dB."
                ),
                "{help}"
            );
            assert!(help.ends_with("Échap revient au bloc."), "{help}");
            assert!(!help.contains("F6"), "{help}");
            let mute = find(&Node::lane("A", vec![]), MUTE).unwrap();
            assert!(help_text(mute, Platform::Windows).starts_with("Espace"));
        });
    }

    #[test]
    fn no_setting_help_names_f6_in_any_language() {
        for language in std::iter::once("en").chain(crate::lexicon::LANGUAGES) {
            with_locale(language, || {
                for descriptor in every_setting() {
                    let help = setting_help(descriptor, &Parameters::default(), Platform::Windows);
                    assert!(!help.contains("F6"), "{language} {}: {help}", descriptor.id);
                }
            });
        }
    }

    /// Every setting of every node, both compressor types included.
    fn every_setting() -> Vec<&'static Descriptor> {
        [
            &NAM[..],
            &BOOST,
            &DELAY,
            &REVERB,
            &COMPRESSOR_HELD,
            &NOISE_GATE,
            &MODULATION,
            &CONVOLUTION,
            &EQUALIZER,
            &STEREO_WIDENER,
            &PITCH,
            &HARMONIZER,
            &LANE,
            &SECTION,
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    #[test]
    fn every_setting_says_what_it_is_for_then_its_name_and_keys_in_every_language() {
        for language in ["en", "fr"] {
            with_locale(language, || {
                for descriptor in every_setting() {
                    let purpose = descriptor.purpose(Platform::Windows);
                    assert!(
                        purpose.len() > 1 && purpose.ends_with('.'),
                        "{language} {}: {purpose:?}",
                        descriptor.id
                    );
                    let help = setting_help(descriptor, &Parameters::default(), Platform::Windows);
                    assert!(
                        help.starts_with(&format!("{purpose} {}. ", descriptor.label())),
                        "{language}: {help}"
                    );
                    assert!(
                        help.ends_with(&help_text(descriptor, Platform::Windows)),
                        "{help}"
                    );
                }
            });
        }
        for descriptor in every_setting() {
            let english = with_locale("en", || descriptor.purpose(Platform::Windows));
            let french = with_locale("fr", || descriptor.purpose(Platform::Windows));
            assert_ne!(english, french, "{} untranslated", descriptor.id);
        }
    }

    /// A boost's gain, a NAM block's input gain and a lane's volume share the id `gain.db`.
    #[test]
    fn a_boosts_gain_a_nam_blocks_input_gain_and_a_lanes_volume_each_say_their_own_purpose() {
        with_locale("en", || {
            let boost = BOOST[1].purpose(Platform::Windows);
            let input = nam(GAIN).purpose(Platform::Windows);
            let lane = LANE[0].purpose(Platform::Windows);
            assert_ne!(boost, input);
            assert_ne!(lane, input);
            assert_ne!(lane, boost);
        });
    }

    /// F1 in the compact row: the setting's purpose, then its keys by its kind, then the way back to
    /// the block.
    #[test]
    fn the_compact_help_of_a_setting_gives_its_purpose_then_its_keys_by_its_kind() {
        with_locale("fr", || {
            assert_eq!(
                compact_help(nam(OUTPUT_GAIN), &Parameters::default(), Platform::Windows),
                "Règle le niveau du bloc après le modèle et sa réponse impulsionnelle, pour l’accorder aux autres blocs. \
                 Volume de sortie, de -40 dB à 40 dB. Haut et Bas le changent de 0,1 dB, Page précédente et Page suivante de 1 dB ; \
                 Origine et Fin le mettent à ses limites. Taper un nombre, ou Entrée, ouvre un champ pour sa valeur. \
                 Gauche et Droite : les autres réglages. Échap ramène au bloc."
            );
            let mute = LANE.iter().find(|d| d.id == MUTE).unwrap();
            assert!(
                compact_help(mute, &Parameters::default(), Platform::Windows).ends_with(
                    "Couper cette voie. Haut le coche, Bas le décoche. Gauche et Droite : les autres réglages. Échap ramène au bloc."
                ),
                "{}",
                compact_help(mute, &Parameters::default(), Platform::Windows)
            );
            assert!(
                compact_help(nam(OUTPUT_MODE), &Parameters::default(), Platform::Windows).contains(
                    "Mode de sortie NAM. Haut et Bas parcourent ses valeurs ; Origine et Fin vont à la première et à la dernière."
                ),
                "{}",
                compact_help(nam(OUTPUT_MODE), &Parameters::default(), Platform::Windows)
            );
        });
    }

    #[test]
    fn normalized_needs_only_a_model_even_one_that_declares_no_loudness() {
        with_locale("en", || {
            assert_eq!(
                normalized_refusal(false).as_deref(),
                Some("Normalized is unavailable: No NAM model is set on this block.")
            );
            assert_eq!(normalized_refusal(true), None);
        });
    }

    #[test]
    fn a_lists_help_names_f4_and_alt_down_on_windows_and_no_key_to_open_it_on_a_mac() {
        let mode = nam(OUTPUT_MODE);
        with_locale("en", || {
            let windows = help_text(mode, Platform::Windows);
            let mac = help_text(mode, Platform::Mac);
            assert!(
                windows.starts_with("Up and Down choose a value. F4 or Alt+Down opens the list. "),
                "{windows}"
            );
            assert!(
                windows.contains("Ctrl+Z and Ctrl+Y undo and redo it"),
                "{windows}"
            );
            assert!(
                mac.starts_with("Up and Down choose a value. Each change"),
                "{mac}"
            );
            assert!(
                mac.contains("Command-Z and Shift-Command-Z undo and redo it"),
                "{mac}"
            );
            assert!(
                mac.contains("Tab and Shift-Tab: the other settings"),
                "{mac}"
            );
            let pan = setting_help(
                LANE.iter().find(|d| d.id == PAN).unwrap(),
                &Parameters::default(),
                Platform::Mac,
            );
            assert!(
                pan.contains("Shift-Command-Left Arrow and Shift-Command-Right Arrow move it"),
                "{pan}"
            );
        });
    }
}
