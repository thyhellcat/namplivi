//! A listening: a command asks the user to play and follows what comes in until it has heard enough
//! real playing, the silences left out, or gives up when nobody plays. What it heard is then the
//! command's to judge: [`InputLevel`] judges the level of the input, `lane_levels` those of the lanes.

use std::collections::HashMap;

use crate::chain::NodeId;
use crate::levels::{LaneLevel, Levels};
use crate::model::decimal;
use crate::text::{fill, t};

/// The playing a listening needs, in seconds of sound.
pub const ENOUGH_SECONDS: f64 = 4.0;
/// A listening gives up after this long without playing.
pub const GIVE_UP_MS: u64 = 10_000;
/// Under this peak, -50 dBFS, the input is silent: above the hum and the hiss a guitar at rest gives
/// an interface, under a guitar played into an interface set too low.
const SILENCE: f64 = 0.003_162_277_660_168_379;

/// What a listening heard while the user played.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    pub seconds: f64,
    /// The input's, 1 being full scale.
    pub peak: f64,
    /// Frames of the input at the converter's maximum.
    pub clipped: u64,
    /// What the blocks of each lane listened to gave meanwhile.
    pub lanes: HashMap<NodeId, LaneLevel>,
}

/// Where a listening is after a reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    Listening,
    Enough,
    /// Nobody plays, or not for long enough.
    GaveUp,
}

/// One listening, fed with each reading of the engine's levels.
#[derive(Debug)]
pub struct Listening {
    /// The last reading; `None` before the first, which only says where the counts start.
    before: Option<Levels>,
    lanes_before: HashMap<NodeId, LaneLevel>,
    heard: Heard,
    /// When the user was last heard playing, or the listening started.
    played: u64,
}

impl Listening {
    /// A listening that starts at `now`, in milliseconds.
    pub fn new(now: u64) -> Listening {
        Listening {
            before: None,
            lanes_before: HashMap::new(),
            heard: Heard::default(),
            played: now,
        }
    }

    /// Takes the levels read at `now`, their peaks those since the reading before, and those of the
    /// lanes listened to.
    pub fn read(
        &mut self,
        now: u64,
        levels: &Levels,
        lanes: HashMap<NodeId, LaneLevel>,
    ) -> Progress {
        let before = self.before.replace(*levels);
        let lanes_before = std::mem::replace(&mut self.lanes_before, lanes);
        // Counts that fell are another engine's, made again: this reading is where they start.
        if let Some(before) = before
            && levels.played_seconds >= before.played_seconds
            && let Some(clipped) = levels.input_clipped.checked_sub(before.input_clipped)
            && levels.input_peak > SILENCE
        {
            self.played = now;
            self.heard.seconds += levels.played_seconds - before.played_seconds;
            self.heard.peak = self.heard.peak.max(levels.input_peak);
            self.heard.clipped += clipped;
            for (lane, level) in &self.lanes_before {
                // A lane of another plan, or a new one, counts from its next reading.
                if let Some(added) = lanes_before.get(lane).and_then(|b| level.since(b)) {
                    let heard = self.heard.lanes.entry(*lane).or_default();
                    heard.energy += added.energy;
                    heard.frames += added.frames;
                }
            }
        }
        if self.heard.seconds >= ENOUGH_SECONDS {
            Progress::Enough
        } else if now.saturating_sub(self.played) >= GIVE_UP_MS {
            Progress::GaveUp
        } else {
            Progress::Listening
        }
    }

    pub fn heard(&self) -> &Heard {
        &self.heard
    }
}

/// A peak less than this far under full scale is too loud: a harder strum would clip.
const TOO_LOUD_MARGIN_DB: f64 = 3.0;
/// A peak further than this under full scale is too quiet, the user playing hard: the interface's
/// noise comes near the guitar.
const TOO_QUIET_MARGIN_DB: f64 = 20.0;

/// The verdict on the level of the input, the user playing hard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputLevel {
    /// The signal was at its maximum before it reached the application.
    Clipped,
    /// The others with their margin: how far the peak is under clipping, in decibels.
    TooLoud(f64),
    Right(f64),
    TooQuiet(f64),
}

impl InputLevel {
    pub fn of(heard: &Heard) -> InputLevel {
        // The margin as it is said, so that the verdict and its number agree.
        let margin = (-20.0 * heard.peak.log10() * 10.0).round() / 10.0;
        if heard.clipped > 0 {
            InputLevel::Clipped
        } else if margin < TOO_LOUD_MARGIN_DB {
            InputLevel::TooLoud(margin.max(0.0))
        } else if margin > TOO_QUIET_MARGIN_DB {
            InputLevel::TooQuiet(margin)
        } else {
            InputLevel::Right(margin)
        }
    }

    pub fn text(self) -> String {
        let (sentence, margin) = match self {
            InputLevel::Clipped => {
                return t(
                    "The input clips before it reaches Namplivi. Turn down the gain of the audio interface.",
                );
            }
            InputLevel::TooLoud(margin) => (
                t(
                    "Input too loud: its peak is {0} dB below clipping. Turn down the gain of the audio interface.",
                ),
                margin,
            ),
            InputLevel::Right(margin) => (
                t("Input level right: its peak is {0} dB below clipping."),
                margin,
            ),
            InputLevel::TooQuiet(margin) => (
                t(
                    "Input too quiet: its peak is {0} dB below clipping. Turn up the gain of the audio interface.",
                ),
                margin,
            ),
        };
        fill(&sentence, &[&decimal(margin)])
    }
}

/// What the input level check asks as it starts to listen.
pub fn play_hard_text() -> String {
    t("Play hard.")
}

/// A listening stopped before it heard enough: by Escape, the sound stopped, or its tab left.
pub fn stopped_text() -> String {
    t("Listening stopped.")
}

/// The answer of a listening that gave up.
pub fn too_little_text() -> String {
    t("Namplivi did not hear enough playing. Try again, and play for several seconds.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::with_locale;

    /// Levels read `second` seconds of sound after the start.
    fn at(second: f64, input_peak: f64, input_clipped: u64) -> Levels {
        Levels {
            played_seconds: second,
            input_peak,
            input_clipped,
            ..Levels::default()
        }
    }

    /// Reads `peak(quarter)` every quarter of a second until the listening ends: when, and how.
    fn until_the_end(listening: &mut Listening, peak: impl Fn(u64) -> f64) -> (u64, Progress) {
        (0..400)
            .find_map(|quarter| {
                let levels = at(quarter as f64 / 4.0, peak(quarter), 0);
                let progress = listening.read(quarter * 250, &levels, HashMap::new());
                (progress != Progress::Listening).then_some((quarter * 250, progress))
            })
            .expect("an end")
    }

    #[test]
    fn four_seconds_of_playing_are_enough_and_the_silences_do_not_count() {
        let mut listening = Listening::new(0);
        assert_eq!(
            until_the_end(&mut listening, |_| 0.25),
            (4000, Progress::Enough)
        );
        // One second played out of three, the hum of a guitar at rest between: the fourth one ends
        // at 10 seconds, the first reading only saying where the counts start.
        let mut listening = Listening::new(0);
        let strums = |quarter: u64| {
            if quarter > 0 && (quarter - 1) % 12 < 4 {
                0.25
            } else {
                0.001
            }
        };
        assert_eq!(
            until_the_end(&mut listening, strums),
            (10_000, Progress::Enough)
        );
        assert_eq!(listening.heard().peak, 0.25);
    }

    #[test]
    fn a_listening_nobody_plays_to_gives_up_after_ten_seconds_without_playing() {
        let mut listening = Listening::new(0);
        assert_eq!(
            until_the_end(&mut listening, |_| 0.001),
            (10_000, Progress::GaveUp)
        );
        let mut listening = Listening::new(0);
        let once = |quarter: u64| if quarter == 8 { 0.5 } else { 0.0 };
        assert_eq!(
            until_the_end(&mut listening, once),
            (12_000, Progress::GaveUp)
        );
    }

    #[test]
    fn what_came_before_the_listening_is_not_heard_and_an_engine_made_again_goes_on() {
        let mut listening = Listening::new(0);
        listening.read(0, &at(90.0, 1.0, 500), HashMap::new());
        listening.read(250, &at(90.25, 0.25, 500), HashMap::new());
        assert_eq!(listening.heard().clipped, 0);
        assert_eq!(listening.heard().peak, 0.25);
        // Counted from nothing again: no negative time, no count of its own.
        listening.read(500, &at(0.5, 0.25, 3), HashMap::new());
        listening.read(750, &at(0.75, 0.25, 5), HashMap::new());
        assert_eq!(listening.heard().seconds, 0.5);
        assert_eq!(listening.heard().clipped, 2);
    }

    #[test]
    fn the_lanes_are_heard_only_while_the_user_plays_and_through_a_new_plan() {
        let lane = NodeId::new();
        let level =
            |energy: f64, frames: u64| HashMap::from([(lane, LaneLevel { energy, frames })]);
        let mut listening = Listening::new(0);
        listening.read(0, &at(1.0, 0.25, 0), level(5.0, 100));
        listening.read(250, &at(1.25, 0.25, 0), level(7.0, 110));
        // A silence: the noise of an amp between two notes is not its level.
        listening.read(500, &at(1.5, 0.0, 0), level(8.0, 120));
        // Another plan plays, its counts from nothing.
        listening.read(750, &at(1.75, 0.25, 0), level(1.0, 4));
        listening.read(1000, &at(2.0, 0.25, 0), level(4.0, 14));
        let heard = listening.heard().lanes[&lane];
        assert_eq!((heard.energy, heard.frames), (5.0, 20));
    }

    #[test]
    fn each_verdict_follows_the_peak_heard_with_its_margin_under_clipping() {
        let verdict = |peak: f64, clipped: u64| {
            InputLevel::of(&Heard {
                seconds: 4.0,
                peak,
                clipped,
                ..Heard::default()
            })
        };
        // -6 dBFS is a peak of 0.5012, -2.9 of 0.7161, -20 of 0.1.
        assert_eq!(verdict(0.5012, 0), InputLevel::Right(6.0));
        assert_eq!(verdict(0.7161, 0), InputLevel::TooLoud(2.9));
        assert_eq!(verdict(0.7079, 0), InputLevel::Right(3.0));
        assert_eq!(verdict(0.1, 0), InputLevel::Right(20.0));
        assert_eq!(verdict(0.0988, 0), InputLevel::TooQuiet(20.1));
        assert_eq!(verdict(1.0, 1), InputLevel::Clipped);
        // One frame at the converter's maximum is enough.
        assert_eq!(verdict(0.99997, 1), InputLevel::Clipped);
        assert_eq!(verdict(0.99995, 0), InputLevel::TooLoud(0.0));
    }

    #[test]
    fn each_verdict_is_said_with_its_margin_in_the_interface_s_language() {
        with_locale("fr", || {
            assert_eq!(
                [
                    InputLevel::Clipped,
                    InputLevel::TooLoud(1.2),
                    InputLevel::Right(7.5),
                    InputLevel::TooQuiet(31.0),
                ]
                .map(InputLevel::text),
                [
                    "L’entrée sature avant d’arriver dans Namplivi. Baissez le gain de l’interface audio.",
                    "Entrée trop forte : sa crête est à 1,2 dB sous la saturation. Baissez le gain de l’interface audio.",
                    "Niveau d’entrée correct : sa crête est à 7,5 dB sous la saturation.",
                    "Entrée trop faible : sa crête est à 31 dB sous la saturation. Montez le gain de l’interface audio.",
                ]
            );
        });
    }
}
