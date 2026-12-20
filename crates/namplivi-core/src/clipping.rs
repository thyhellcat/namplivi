//! The clipping of a tab's sound, at its input or at its output: when it is announced, in which
//! words, and whether the user wants it said.

use crate::levels::Levels;
use crate::settings::Settings;
use crate::text::{fill, t};

/// Where the sound clips: its input, at the converter's maximum, or its output, which the chain's
/// final clipping cuts. The user lowers another level for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Input,
    Output,
}

impl Side {
    const ALL: [Side; 2] = [Side::Input, Side::Output];

    /// What is announced, for the tab named `tab`.
    pub fn text(self, tab: &str) -> String {
        match self {
            Side::Input => fill(&t("Clipping at the input, tab {0}"), &[tab]),
            Side::Output => fill(&t("Clipping at the output, tab {0}"), &[tab]),
        }
    }

    fn count(self, levels: &Levels) -> u64 {
        match self {
            Side::Input => levels.input_clipped,
            Side::Output => levels.output_clipped,
        }
    }
}

/// While one side of one tab goes on clipping, its announcements are at least this far apart.
pub const EVERY_MS: u64 = 5_000;

/// The clipping of one tab.
#[derive(Debug, Default)]
pub struct Watch {
    /// The counts last read; `None` before a first reading, which only says where they start.
    read: Option<Levels>,
    /// When each side was last announced.
    announced: [Option<u64>; 2],
}

impl Watch {
    /// A command listens to the user playing at `now`: nothing is announced for [`EVERY_MS`] from
    /// here, so that no clipping covers its result.
    pub fn hold_back(&mut self, now: u64) {
        self.announced = [Some(now); 2];
    }

    /// The sides to announce at `now`, in milliseconds. A tab whose output is cut announces none:
    /// nothing it clips is heard.
    pub fn read(&mut self, now: u64, levels: &Levels, cut: bool) -> Vec<Side> {
        let before = self.read.replace(*levels);
        let Some(before) = before.filter(|_| !cut) else {
            return Vec::new();
        };
        let mut sides = Vec::new();
        for (side, announced) in Side::ALL.into_iter().zip(&mut self.announced) {
            let held_back = announced.is_some_and(|at| now.saturating_sub(at) < EVERY_MS);
            if side.count(levels) > side.count(&before) && !held_back {
                *announced = Some(now);
                sides.push(side);
            }
        }
        sides
    }
}

/// The key in the settings file of whether clipping is announced.
const SETTING: &str = "announce_clipping";

/// Whether the settings have clipping announced: they do unless they say otherwise.
pub fn announced(settings: &Settings) -> bool {
    settings.value(SETTING) != Some("off")
}

pub fn set_announced(settings: &mut Settings, on: bool) {
    settings.set_value(SETTING, if on { "on" } else { "off" });
}

/// The answer to the command that switches it.
pub fn answer(on: bool) -> String {
    if on {
        t("Clipping announcements on.")
    } else {
        t("Clipping announcements off.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::with_locale;

    fn counts(input_clipped: u64, output_clipped: u64) -> Levels {
        Levels {
            input_clipped,
            output_clipped,
            ..Levels::default()
        }
    }

    #[test]
    fn clipping_is_announced_at_once_then_every_five_seconds_while_it_goes_on() {
        let mut watch = Watch::default();
        assert_eq!(watch.read(0, &counts(0, 0), false), []);
        // Read four times a second, more frames clipped each time for 12 seconds.
        let announced: Vec<u64> = (1..=48)
            .map(|reading| reading * 250)
            .filter(|now| watch.read(*now, &counts(0, *now), false) == [Side::Output])
            .collect();
        assert_eq!(announced, [250, 5250, 10_250]);
    }

    #[test]
    fn each_side_keeps_its_own_time_and_clipping_that_ended_is_not_announced_late() {
        let mut watch = Watch::default();
        watch.read(0, &counts(0, 0), false);
        assert_eq!(watch.read(1000, &counts(0, 1), false), [Side::Output]);
        assert_eq!(watch.read(2000, &counts(1, 2), false), [Side::Input]);
        assert_eq!(watch.read(6000, &counts(1, 2), false), [], "ended");
        assert_eq!(watch.read(6250, &counts(2, 3), false), [Side::Output]);
        assert_eq!(
            watch.read(20_000, &counts(3, 4), false),
            [Side::Input, Side::Output]
        );
    }

    #[test]
    fn what_clipped_before_the_first_reading_or_while_cut_is_not_announced() {
        let mut watch = Watch::default();
        assert_eq!(watch.read(0, &counts(5, 5), false), []);
        assert_eq!(watch.read(250, &counts(6, 6), true), []);
        assert_eq!(watch.read(500, &counts(6, 6), false), []);
        // An engine made again counts from nothing.
        assert_eq!(watch.read(750, &counts(0, 1), false), []);
        assert_eq!(watch.read(1000, &counts(0, 2), false), [Side::Output]);
    }

    #[test]
    fn held_back_by_a_listening_clipping_is_announced_again_five_seconds_after_it_ends() {
        let mut watch = Watch::default();
        watch.read(0, &counts(0, 0), false);
        let announced: Vec<u64> = (1..=48)
            .map(|reading| reading * 250)
            .filter(|now| {
                if *now <= 4000 {
                    watch.hold_back(*now);
                }
                !watch.read(*now, &counts(*now, *now), false).is_empty()
            })
            .collect();
        assert_eq!(announced, [9000]);
    }

    #[test]
    fn the_sentence_names_the_side_and_the_tab() {
        with_locale("fr", || {
            assert_eq!(
                [Side::Input, Side::Output].map(|side| side.text("Guitare (REAPER)")),
                [
                    "Saturation en entrée, onglet Guitare (REAPER)",
                    "Saturation en sortie, onglet Guitare (REAPER)"
                ]
            );
        });
    }

    #[test]
    fn clipping_is_announced_until_the_settings_say_otherwise() {
        assert!(announced(&Settings::parse("")));
        let mut settings = Settings::parse("language=fr\n");
        set_announced(&mut settings, false);
        assert_eq!(settings.to_text(), "language=fr\nannounce_clipping=off\n");
        assert!(!announced(&Settings::parse(&settings.to_text())));
        set_announced(&mut settings, true);
        assert!(announced(&settings));
    }
}
