//! How far a tab's output is over its ceiling, and by how much the general volume is lowered to bring
//! it back under: one [`OutputLevel`] per tab, read by whatever tells the user of the output's level or
//! acts on it.

use crate::chain::{Chain, Node};
use crate::commands::{CommandId, standard_chord};
use crate::levels::{HostGains, Levels};
use crate::parameters::{VOLUME, decimal_round};
use crate::plan::{parameters_json, structure_json};
use crate::platform::Platform;
use crate::session::Session;
use crate::state_package::InputMode;
use crate::text::{fill, t};

/// Where the engine cuts the output, on either side of zero: its `OutputCeiling`.
pub const CEILING: f64 = 0.944_060_876;

/// What a correction takes off besides the overshoot, in decibels, so that playing a little harder
/// does not clip at once.
const MARGIN: f64 = 1.0;

/// How much worse than the last overshoot announced the next one is, in decibels. Two identical
/// renderings of a chain with a modulation or a reverb differ by up to 0.94 dB.
const WORSE: f64 = 1.0;

/// An overshoot and its correction are rounded up to the volume's own fine step.
const STEPS_PER_DECIBEL: f64 = 1.0 / VOLUME.fine;

/// The highest peak of one tab's output before the ceiling, held since the last correction, the last
/// check of the level or the last change to what the chain plays, whichever came later.
///
/// It is held without the general volume, which the engine applies right before the peak is read: the
/// volume moved since is then taken into account without another reading.
#[derive(Debug, Default)]
pub struct OutputLevel {
    /// What the peak held was played by; `None` before the first reading.
    plays: Option<Plays>,
    /// The general volume as it was last seen.
    volume: f64,
    /// The highest volume that may have made what the next reading tells.
    loudest: f64,
    /// The gains of the instance's host as they were last read; `None` for the local tab.
    host: Option<HostGains>,
    phase: Phase,
    /// The readings to come still tell of another chain.
    another_chain: bool,
    /// The peak, in decibels of full scale at a general volume of 0 dB.
    held: Option<f64>,
    /// The overshoot last announced, in fine steps of the volume; `None` when the next one is
    /// the first.
    announced: Option<f64>,
}

/// What makes the sound, the general volume apart.
#[derive(Debug)]
struct Plays {
    roots: Vec<Node>,
    input_mode: InputMode,
}

impl Plays {
    /// Whether `chain` sounds the same. A name does not count.
    fn sounds_as(&self, chain: &Chain, input_mode: InputMode) -> bool {
        if self.input_mode != input_mode {
            return false;
        }
        self.roots == chain.roots()
            || Chain::new(self.roots.clone()).is_ok_and(|own| {
                structure_json(&own) == structure_json(chain)
                    && parameters_json(&own) == parameters_json(chain)
            })
    }
}

/// Whether what a reading tells was all played by the chain as it is. A reading covers the time since
/// the one before, and one that comes from an instance is up to a period old.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    /// The chain changed, and its engine may not have it yet.
    #[default]
    Changed,
    /// The engine had it by the reading made at these seconds played: the next one may still tell of
    /// before.
    Given(f64),
    Settled,
}

impl OutputLevel {
    /// The chain of `session` may have changed: called at every change, and by each reading for those
    /// made elsewhere.
    pub fn follow(&mut self, session: &Session) {
        let chain = session.heard();
        let input_mode = session.input_mode();
        let same = self
            .plays
            .as_ref()
            .is_some_and(|plays| plays.sounds_as(&chain, input_mode));
        if !same {
            self.changed();
        }
        // Another name alone: kept, so that the chains are not compared in full at each reading.
        if !same
            || self
                .plays
                .as_ref()
                .is_some_and(|p| p.roots != chain.roots())
        {
            self.plays = Some(Plays {
                roots: chain.roots().to_vec(),
                input_mode,
            });
        }
        if self.volume != chain.volume() {
            self.volume = chain.volume();
            self.loudest = self.loudest.max(self.volume);
            self.phase = Phase::Changed;
            // Lowered by hand to where nothing clips, it is corrected too.
            if self.overshoot(session).is_none() {
                self.announced = None;
            }
        }
    }

    /// The chain gives another sound from here on: what was held says nothing of it.
    pub fn changed(&mut self) {
        self.held = None;
        self.announced = None;
        self.another_chain = true;
        self.phase = Phase::Changed;
    }

    /// Takes the gains an instance's host puts around its chain. The rule is the plugin's own
    /// (`Overshoot`, `plugin/overshoot.h`): another input gain gives another sound, and the output
    /// volume lowers what was heard but never raises it.
    fn follow_host(&mut self, session: &Session, host: Option<HostGains>) {
        let Some(now) = host else { return };
        let Some(before) = self.host.replace(now) else {
            return;
        };
        if now.input != before.input {
            self.changed();
        }
        if now.output < before.output {
            self.held = self.held.map(|held| held + now.output - before.output);
            if self.overshoot(session).is_none() {
                self.announced = None;
            }
        }
    }

    /// One reading of the tab's engine, on the chain of `session`. `given`: the engine has taken every
    /// change made so far, as it was before `levels` was read. `cut`: the output is cut, nothing of
    /// it is heard.
    pub fn read(&mut self, session: &Session, levels: &Levels, given: bool, cut: bool) {
        self.follow(session);
        self.follow_host(session, levels.host);
        if !self.another_chain && !cut && levels.output_peak > 0.0 {
            // At the highest volume of the period: the peak of a volume since lowered would
            // otherwise pass for an overshoot of the one in force.
            let peak = decibels(levels.output_peak) - self.loudest;
            self.held = Some(self.held.map_or(peak, |held| held.max(peak)));
        }
        match self.phase {
            Phase::Changed if given => self.phase = Phase::Given(levels.played_seconds),
            Phase::Given(played) if played != levels.played_seconds => {
                self.phase = Phase::Settled;
                self.another_chain = false;
                self.loudest = self.volume;
            }
            _ => {}
        }
    }

    /// How far the peak held is over the ceiling at the general volume in force, in decibels, negative
    /// under it; `None` when nothing was heard of the chain of `session`.
    pub fn over(&self, session: &Session) -> Option<f64> {
        let chain = session.heard();
        let plays = self.plays.as_ref()?;
        if !plays.sounds_as(&chain, session.input_mode()) {
            return None;
        }
        Some(self.held? + chain.volume() - decibels(CEILING))
    }

    /// [`OutputLevel::over`] when the output clips; `None` when it does not.
    pub fn overshoot(&self, session: &Session) -> Option<f64> {
        self.over(session).filter(|over| *over > 0.0)
    }

    /// The general volume that brings the output back under the ceiling; `None` when nothing is over
    /// it.
    pub fn correction(&self, session: &Session) -> Option<f64> {
        let over = self.overshoot(session)?;
        Some(lowered(session.chain().volume(), over))
    }

    /// A level of its own on the same chain, which holds nothing of what was played before.
    pub fn from_here(&self) -> OutputLevel {
        OutputLevel {
            volume: self.volume,
            loudest: self.loudest,
            host: self.host,
            ..OutputLevel::default()
        }
    }

    /// Whether what a reading tells was all played since [`OutputLevel::from_here`], by the chain as it
    /// is: before, no reading is held.
    pub fn hears(&self) -> bool {
        !self.another_chain
    }

    /// The user was told the level that `heard` holds: it takes the place of the one held, higher or
    /// not, so that whatever tells the level or corrects it goes by the same number. An overshoot told
    /// counts as announced, whatever was announced before.
    pub fn checked(&mut self, heard: &OutputLevel, session: &Session) {
        self.held = heard.held;
        self.announced = self.overshoot(session).map(steps);
    }

    /// The overshoot was corrected: only what is played from here on counts.
    pub fn corrected(&mut self) {
        self.held = None;
        self.announced = None;
    }

    /// The overshoot to announce now, in decibels rounded up to the tenth, which then counts as
    /// announced: the first one since the last correction or the last change to the chain, then only
    /// one worse than the number last announced by [`WORSE`] at least. `None`: nothing new to say.
    pub fn to_announce(&mut self, session: &Session) -> Option<f64> {
        let steps = steps(self.overshoot(session)?);
        if self
            .announced
            .is_some_and(|announced| steps < announced + WORSE * STEPS_PER_DECIBEL)
        {
            return None;
        }
        self.announced = Some(steps);
        Some(steps / STEPS_PER_DECIBEL)
    }

    /// The overshoot last given to announce was never said: the next one is the first.
    pub fn not_announced(&mut self) {
        self.announced = None;
    }
}

/// `decibels` in whole steps, rounded up.
fn steps(decibels: f64) -> f64 {
    // What floating point adds to a whole number of steps is no step more.
    const NOISE: f64 = 1e-6;
    (decibels * STEPS_PER_DECIBEL - NOISE).ceil()
}

/// `volume` lowered by `over` and the margin, on the tenth of a decibel under, or at its lower limit.
fn lowered(volume: f64, over: f64) -> f64 {
    decimal_round(volume - steps(over + MARGIN) / STEPS_PER_DECIBEL).max(VOLUME.minimum)
}

/// How far the output is over its ceiling as it is told, on the same tenth as a correction: the margin
/// under it is never told larger than it is, and an overshoot is never told as none.
enum Told {
    Under(f64),
    Over(f64),
}

impl Told {
    fn of(over: f64) -> Told {
        let over = steps(over) / STEPS_PER_DECIBEL;
        if over > 0.0 {
            Told::Over(over)
        } else {
            Told::Under(decimal_round(-over))
        }
    }
}

/// A sentence on the output's level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence {
    pub text: String,
    /// The same with the key that corrects, for where that key acts; `None` when nothing is to be
    /// corrected.
    pub with_the_key: Option<String>,
}

/// What the command that checks the output's level says of an output `over` decibels over the ceiling.
pub fn checked_text(over: f64, platform: Platform) -> Sentence {
    match Told::of(over) {
        Told::Under(margin) => Sentence {
            // TRANSLATORS: {0} is a level, as in "2.4 dB". The output is not named: the user asked for it.
            text: fill(&t("Peak {0} below clipping."), &[&VOLUME.format(margin)]),
            with_the_key: None,
        },
        Told::Over(over) => Sentence {
            // TRANSLATORS: {0} is by how much, as in "6.8 dB".
            text: fill(&t("The output clips by {0}."), &[&VOLUME.format(over)]),
            with_the_key: Some(fill(
                // TRANSLATORS: {0} is by how much, as in "6.8 dB", and {1} the name of a key.
                &t("The output clips by {0}. Press the {1} key to correct it automatically."),
                &[&VOLUME.format(over), &correction_key(platform)],
            )),
        },
    }
}

/// The same in the audio status, after "output:".
pub fn status_text(over: f64) -> String {
    match Told::of(over) {
        // TRANSLATORS: the output's peak in the audio status. {0} is a level, as in "2.4 dB".
        Told::Under(margin) => fill(&t("{0} below clipping"), &[&VOLUME.format(margin)]),
        // TRANSLATORS: the output's peak in the audio status. {0} is a level, as in "6.8 dB".
        Told::Over(over) => fill(&t("{0} above clipping"), &[&VOLUME.format(over)]),
    }
}

fn decibels(peak: f64) -> f64 {
    20.0 * peak.log10()
}

/// What announces that the output of the tab named `tab` clips by `over` decibels
/// ([`OutputLevel::to_announce`]).
pub fn clipping_text(over: f64, tab: &str, platform: Platform) -> Sentence {
    let over = VOLUME.format(over);
    Sentence {
        // TRANSLATORS: {0} is by how much, as in "6.8 dB", {1} the tab's name.
        text: fill(&t("Clipping at the output by {0}, tab {1}."), &[&over, tab]),
        with_the_key: Some(fill(
            &t(
                // TRANSLATORS: {0} is by how much, as in "6.8 dB", {1} the tab's name, {2} the key's name.
                "Clipping at the output by {0}, tab {1}. Press the {2} key to correct it automatically.",
            ),
            &[&over, tab, &correction_key(platform)],
        )),
    }
}

/// The name of the key that corrects, as the keyboard in use gives it.
fn correction_key(platform: Platform) -> String {
    standard_chord(CommandId::CorrectOutput, platform)
        .map_or_else(String::new, |chord| chord.written(platform))
}

/// What the command that corrects says: how far it lowered the general volume, in decibels.
pub fn corrected_text(by: f64) -> String {
    // TRANSLATORS: {0} is by how much, as in "7.5 dB".
    fill(&t("General volume lowered by {0}."), &[&VOLUME.format(by)])
}

/// What a correction takes off besides the overshoot, as in "1 dB".
pub fn margin_text() -> String {
    VOLUME.format(MARGIN)
}

/// What it says when nothing is to be corrected.
pub fn not_clipping_text() -> String {
    t("The output is not clipping.")
}

/// What the check of the output's level says when nothing of the output is heard, which it then
/// cannot measure.
pub fn cut_text() -> String {
    t("The output is muted.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::Processor;
    use crate::chord::{KeyboardLayout, PlacedKey, with_layout};
    use crate::parameters;
    use crate::session::ParameterAddress;
    use crate::text::with_locale;

    /// An output and the engine that plays it: each reading comes a quarter of a second after the one
    /// before, every change taken.
    struct Played {
        session: Session,
        output: OutputLevel,
        seconds: f64,
        /// The gains of the instance's host; `None` for the local tab.
        host: Option<HostGains>,
    }

    impl Played {
        fn at(volume: f64) -> Played {
            Played::in_a_host(volume, None)
        }

        fn in_a_host(volume: f64, host: Option<HostGains>) -> Played {
            let chain = Chain::new(vec![Node::block_of(Processor::Gain, "Boost")]).unwrap();
            let mut played = Played {
                session: Session::new(chain.with_volume(volume)),
                output: OutputLevel::default(),
                seconds: 0.0,
                host,
            };
            played.settle();
            played
        }

        /// A reading whose peak is `over` decibels over the ceiling.
        fn read(&mut self, over: f64) {
            self.read_as(over, true, false);
        }

        fn read_as(&mut self, over: f64, given: bool, cut: bool) {
            self.seconds += 0.25;
            let levels = Levels {
                output_peak: CEILING * 10f64.powf(over / 20.0),
                played_seconds: self.seconds,
                host: self.host,
                ..Levels::default()
            };
            self.output.read(&self.session, &levels, given, cut);
        }

        /// The readings that may still tell of before the last change, of silence.
        fn settle(&mut self) {
            for _ in 0..3 {
                self.read(-200.0);
            }
        }

        fn set(&mut self, address: ParameterAddress, value: f64) {
            self.session.set_parameter(address, value).unwrap();
        }

        fn overshoot(&self) -> Option<f64> {
            let tenths = |over: f64| (over * 10.0).round() / 10.0;
            self.output.overshoot(&self.session).map(tenths)
        }
    }

    #[test]
    fn the_volume_goes_down_by_the_overshoot_and_a_decibel_rounded_up_to_the_tenth() {
        for (volume, over, expected) in [
            (0.0, 6.5, -7.5),
            (0.0, 6.41, -7.5),
            (0.0, 6.8, -7.8),
            (-3.0, 0.02, -4.1),
            (24.0, 30.0, -7.0),
            (-0.3, 0.1, -1.4),
            // The lower limit stops it.
            (-55.0, 10.0, -60.0),
            (-60.0, 10.0, -60.0),
        ] {
            assert_eq!(lowered(volume, over), expected, "{volume} dB, {over} over");
        }
        let mut played = Played::at(-2.0);
        played.read(6.5);
        assert_eq!(played.output.correction(&played.session), Some(-9.5));
    }

    #[test]
    fn the_largest_overshoot_is_held_until_it_is_corrected() {
        let mut played = Played::at(0.0);
        assert_eq!(played.overshoot(), None);
        played.read(-3.0);
        assert_eq!(played.overshoot(), None);
        assert_eq!(played.output.correction(&played.session), None);
        for over in [2.0, 6.8, 4.0, -20.0] {
            played.read(over);
        }
        assert_eq!(played.overshoot(), Some(6.8));
        let next = played.output.correction(&played.session).unwrap();
        played.set(ParameterAddress::VOLUME, next);
        played.output.corrected();
        assert_eq!(played.overshoot(), None);
        // The reading under way still holds the sound of the volume before.
        played.read(6.8);
        assert_eq!(played.overshoot(), None);
        played.settle();
        played.read(0.5);
        assert_eq!(played.overshoot(), Some(0.5));
    }

    #[test]
    fn a_change_to_the_chain_forgets_the_overshoot_and_a_new_name_does_not() {
        let gain = |played: &Played| ParameterAddress {
            node: played.session.chain().roots()[0].id,
            id: parameters::GAIN,
        };
        type Change = fn(&mut Played);
        let changes: [(&str, Change); 5] = [
            ("a block added", |p| drop(p.session.add("Amp"))),
            ("the block removed", |p| assert!(p.session.delete())),
            ("the block bypassed", |p| assert!(p.session.toggle_bypass())),
            ("another chain", |p| p.session.replace(Chain::empty())),
            ("the input mode", |p| {
                assert!(p.session.set_input_mode(InputMode::Left));
            }),
        ];
        for (what, change) in changes {
            let mut played = Played::at(0.0);
            played.read(6.0);
            assert_eq!(played.overshoot(), Some(6.0));
            change(&mut played);
            assert_eq!(played.overshoot(), None, "{what}, before any reading");
            // Until the engine has the change, then in the reading under way, the sound is the
            // former chain's.
            played.read_as(6.0, false, false);
            played.read(6.0);
            played.read(6.0);
            assert_eq!(played.overshoot(), None, "{what}");
            played.read(2.0);
            assert_eq!(played.overshoot(), Some(2.0), "{what}");
        }
        let mut played = Played::at(0.0);
        played.read(6.0);
        let address = gain(&played);
        played.set(address, -3.0);
        assert_eq!(played.overshoot(), None, "a setting");
        // Back to what it was, it was changed all the same.
        played.output.follow(&played.session);
        played.set(address, 0.0);
        played.output.follow(&played.session);
        assert_eq!(played.overshoot(), None, "a setting and back");

        let mut played = Played::at(0.0);
        played.read(6.0);
        played.session.rename("Drive").unwrap();
        played.read(1.0);
        assert_eq!(played.overshoot(), Some(6.0));
    }

    #[test]
    fn a_volume_moved_by_hand_leaves_only_what_is_still_over() {
        let mut played = Played::at(0.0);
        played.read(6.0);
        played.set(ParameterAddress::VOLUME, -4.0);
        assert_eq!(played.overshoot(), Some(2.0));
        assert_eq!(played.output.correction(&played.session), Some(-7.0));
        // The reading under way holds the sound of 0 dB, not an overshoot of 6 dB at -4.
        played.read(6.0);
        assert_eq!(played.overshoot(), Some(2.0));
        played.set(ParameterAddress::VOLUME, -10.0);
        assert_eq!(played.overshoot(), None);
        played.set(ParameterAddress::VOLUME, 1.0);
        assert_eq!(played.overshoot(), Some(7.0));
    }

    #[test]
    fn the_output_volume_of_an_instance_lowers_what_was_heard_and_its_input_gain_forgets_it() {
        let gains = |input, output| Some(HostGains { input, output });
        let mut played = Played::in_a_host(0.0, gains(0.0, 10.0));
        played.read(7.0);
        assert_eq!(played.overshoot(), Some(7.0));
        assert_eq!(played.output.correction(&played.session), Some(-8.0));
        played.host = gains(0.0, 6.0);
        played.read(-20.0);
        assert_eq!(played.overshoot(), Some(3.0));
        // Raised, nothing was heard at that level yet.
        played.host = gains(0.0, 12.0);
        played.read(-20.0);
        assert_eq!(played.overshoot(), Some(3.0));
        played.host = gains(-3.0, 12.0);
        // The reading under way may still hold the sound of the gain before.
        played.read(7.0);
        assert_eq!(played.overshoot(), None);
        played.settle();
        played.read(1.0);
        assert_eq!(played.overshoot(), Some(1.0));
    }

    #[test]
    fn what_clips_while_the_output_is_muted_is_not_held() {
        let mut played = Played::at(0.0);
        played.read_as(6.0, true, true);
        assert_eq!(played.overshoot(), None);
        played.read(1.0);
        assert_eq!(played.overshoot(), Some(1.0));
    }

    /// Plays `over` and gives what is then announced.
    fn announced(played: &mut Played, over: f64) -> Option<f64> {
        played.read(over);
        played.output.to_announce(&played.session)
    }

    #[test]
    fn an_overshoot_is_announced_first_then_only_when_it_is_a_decibel_worse() {
        let mut played = Played::at(0.0);
        let mut said = |over| announced(&mut played, over);
        assert_eq!(said(-0.5), None);
        // Rounded up to the tenth, as the correction is: never 0 dB.
        assert_eq!(said(2.02), Some(2.1));
        assert_eq!(said(2.02), None, "the same");
        assert_eq!(said(3.0), None, "0.9 dB worse than what was said");
        assert_eq!(said(3.1), Some(3.1), "1 dB worse");
        assert_eq!(said(4.0), None);
        assert_eq!(said(6.8), Some(6.8), "at the very next reading");
        assert_eq!(said(1.0), None, "the largest is held");
    }

    #[test]
    fn a_correction_or_a_change_to_the_chain_makes_the_next_overshoot_the_first() {
        let mut played = Played::at(0.0);
        assert_eq!(announced(&mut played, 6.8), Some(6.8));
        let next = played.output.correction(&played.session).unwrap();
        played.set(ParameterAddress::VOLUME, next);
        played.output.corrected();
        // The very next reading, played harder than what was corrected.
        assert_eq!(announced(&mut played, 8.3), Some(0.5));

        let mut played = Played::at(0.0);
        assert_eq!(announced(&mut played, 6.8), Some(6.8));
        played.session.add("Amp").unwrap();
        played.settle();
        assert_eq!(announced(&mut played, 2.0), Some(2.0));

        // By hand: still clipping, nothing is worse; no longer clipping, it is a correction.
        for (volume, said) in [(-4.0, None), (-7.0, Some(0.6))] {
            let mut played = Played::at(0.0);
            assert_eq!(announced(&mut played, 6.8), Some(6.8));
            played.set(ParameterAddress::VOLUME, volume);
            played.output.follow(&played.session);
            played.settle();
            assert_eq!(announced(&mut played, 0.6), said, "{volume} dB");
        }
    }

    /// The plugin has the rule in its own code (`plugin/overshoot.h`), and its tests play these same
    /// readings.
    #[test]
    fn the_readings_the_plugin_is_held_to_are_announced_as_they_say() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/plugin/overshoot.json"
        )))
        .unwrap();
        // Moved in the application, or in the DAW, the volume counts alike.
        let hosts = [None, Some(HostGains::default())];
        for (case, host) in cases
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|case| hosts.map(|host| (case, host)))
        {
            let mut played = Played::in_a_host(0.0, host);
            for (at, step) in case["steps"].as_array().unwrap().iter().enumerate() {
                if let Some(over) = step["plays"].as_f64() {
                    let cut = step["muted"] == true;
                    played.read_as(over, true, cut);
                    // The window looks for something to announce only when the reading clips.
                    let said = (over > 0.0 && !cut)
                        .then(|| played.output.to_announce(&played.session))
                        .flatten();
                    assert_eq!(said, step["says"].as_f64(), "{}, step {at}", case["case"]);
                } else if let Some(volume) = step["volume"].as_f64() {
                    match &mut played.host {
                        Some(host) => host.output = volume,
                        None => played.set(ParameterAddress::VOLUME, volume),
                    }
                    played.settle();
                } else if step["chain"] == true {
                    played.session.add("Amp").unwrap();
                    played.settle();
                } else {
                    assert_eq!(step["unsaid"], true, "{}, step {at}", case["case"]);
                    played.output.not_announced();
                }
            }
        }
    }

    #[test]
    fn an_overshoot_that_was_never_said_is_announced_again() {
        let mut played = Played::at(0.0);
        assert_eq!(announced(&mut played, 6.8), Some(6.8));
        played.output.not_announced();
        assert_eq!(announced(&mut played, 2.0), Some(6.8));
    }

    /// The sign a layout gives the key that corrects, and no other key.
    struct Typing(char);
    impl KeyboardLayout for Typing {
        fn sign(&self, key: PlacedKey) -> Option<char> {
            (key == PlacedKey::LeftBracket).then_some(self.0)
        }
    }

    #[test]
    fn the_announcement_gives_the_overshoot_the_tab_and_the_key_as_the_keyboard_names_it() {
        let said = |sign, platform| {
            with_layout(Box::new(Typing(sign)), || {
                with_locale("fr", || clipping_text(6.8, "Guitare (REAPER)", platform))
            })
        };
        // The Belgian and the French layouts type the same sign there.
        for (sign, key) in [('^', "accent circonflexe"), ('[', "crochet ouvrant")] {
            for platform in [Platform::Windows, Platform::Mac] {
                let said = said(sign, platform);
                assert_eq!(
                    said.text,
                    "Saturation en sortie de 6,8 dB, onglet Guitare (REAPER)."
                );
                assert_eq!(
                    said.with_the_key.unwrap(),
                    format!(
                        "Saturation en sortie de 6,8 dB, onglet Guitare (REAPER). Appuyez sur la touche {key} pour corriger automatiquement."
                    )
                );
            }
        }
    }

    #[test]
    fn the_correction_is_one_undo_step_that_gives_back_the_volume_and_the_selection() {
        let mut played = Played::at(-2.0);
        let block = played.session.selection();
        assert!(block.is_some());
        played.read(6.5);
        let next = played.output.correction(&played.session).unwrap();
        played.set(ParameterAddress::VOLUME, next);
        assert_eq!(played.session.chain().volume(), -9.5);
        played.session.select(None);
        assert!(played.session.undo());
        assert_eq!(played.session.chain().volume(), -2.0);
        assert_eq!(played.session.selection(), block);
        assert!(!played.session.undo(), "a single step");
    }

    #[test]
    fn a_check_hears_only_what_is_played_from_it_on_and_the_correction_follows_what_it_told() {
        for (before, heard, corrected) in [(9.0, 6.8, Some(-7.8)), (2.0, -2.4, None)] {
            let mut played = Played::at(0.0);
            played.read(before);
            let mut check = Played {
                output: played.output.from_here(),
                session: played.session.clone(),
                seconds: played.seconds,
                host: played.host,
            };
            // The first readings may hold what was played before.
            for _ in 0..2 {
                check.read(before);
            }
            assert_eq!(check.output.over(&check.session), None);
            assert!(check.output.hears());
            check.read(heard);
            check.read(heard - 3.0);
            played.output.checked(&check.output, &played.session);
            let over = played.output.over(&played.session).unwrap();
            assert!((over - heard).abs() < 1e-9, "{over}");
            assert_eq!(played.output.correction(&played.session), corrected);
        }
    }

    /// Whatever was announced before, what the check told is what the next announcement is compared to.
    #[test]
    fn an_overshoot_a_check_told_is_not_announced_again_until_it_is_a_decibel_worse() {
        for before in [0.0, 6.8, 12.0] {
            let mut played = Played::at(0.0);
            if before > 0.0 {
                assert_eq!(announced(&mut played, before), Some(before));
            }
            let mut check = Played {
                output: played.output.from_here(),
                session: played.session.clone(),
                seconds: played.seconds,
                host: played.host,
            };
            check.settle();
            check.read(6.8);
            played.output.checked(&check.output, &played.session);
            assert_eq!(announced(&mut played, 6.8), None, "after {before}");
            assert_eq!(announced(&mut played, 7.7), None, "after {before}");
            assert_eq!(announced(&mut played, 7.8), Some(7.8), "after {before}");
        }
        // Told under clipping, the next overshoot is the first.
        let mut played = Played::at(0.0);
        assert_eq!(announced(&mut played, 6.8), Some(6.8));
        let mut check = Played {
            output: played.output.from_here(),
            session: played.session.clone(),
            seconds: played.seconds,
            host: played.host,
        };
        check.settle();
        check.read(-2.0);
        played.output.checked(&check.output, &played.session);
        assert_eq!(announced(&mut played, 0.5), Some(0.5));
    }

    #[test]
    fn the_level_is_told_under_clipping_or_over_it_with_the_key_that_corrects() {
        with_locale("fr", || {
            let told = |over| {
                with_layout(Box::new(Typing('^')), || {
                    checked_text(over, Platform::Windows)
                })
            };
            let under = |text: &str| Sentence {
                text: text.into(),
                with_the_key: None,
            };
            assert_eq!(told(-2.4), under("Crête à 2,4 dB sous la saturation."));
            assert_eq!(told(6.8).text, "La sortie sature de 6,8 dB.");
            assert_eq!(
                told(6.8).with_the_key.unwrap(),
                "La sortie sature de 6,8 dB. Appuyez sur la touche accent circonflexe pour corriger automatiquement."
            );
            // A tenth never hides an overshoot nor adds to a margin.
            assert_eq!(told(-2.49), under("Crête à 2,4 dB sous la saturation."));
            assert_eq!(told(-0.01), under("Crête à 0 dB sous la saturation."));
            assert_eq!(told(0.01).text, "La sortie sature de 0,1 dB.");
        });
    }

    #[test]
    fn the_answers_give_the_drop_made_or_say_that_nothing_clips() {
        with_locale("fr", || {
            assert_eq!(corrected_text(7.5), "Volume général baissé de 7,5 dB.");
            assert_eq!(not_clipping_text(), "La sortie ne sature pas.");
        });
    }
}
