//! The clipping of a tab's sound, at its input or at its output: when it is announced, and whether
//! the user wants it said.

use crate::announcements::{Announcement, Event, Priority};
use crate::levels::Levels;
use crate::settings::Settings;
use crate::tabs::InstanceId;
use crate::text::{fill, t};

/// What announces the clipping of the input of the tab named `tab`, at the converter's maximum.
pub fn input_text(tab: &str) -> String {
    fill(&t("Clipping at the input, tab {0}"), &[tab])
}

/// `text`, about `what`, said everywhere: a linked instance is played with its DAW in front. One
/// still waiting gives its place to the next about the same thing.
pub fn event(what: &str, text: &str) -> Event {
    Event::spoken(Announcement::Clipping, text, Priority::Everywhere).about(what)
}

/// What is said of the output of `tab`, the local one `None`, is about.
pub fn output_of(tab: Option<&InstanceId>) -> String {
    match tab {
        None => "output".to_string(),
        Some(instance) => format!("output {}", instance.0),
    }
}

/// While the input of one tab goes on clipping, its announcements are at least this far apart, and
/// nothing is announced this long after a listening.
pub const EVERY_MS: u64 = 5_000;

/// What clipped since the reading before and may be announced.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clipped {
    /// To be announced as such.
    pub input: bool,
    /// Announced only when the overshoot has something new to say (`OutputLevel::to_announce`).
    pub output: bool,
}

/// The clipping of one tab.
#[derive(Debug, Default)]
pub struct Watch {
    /// The counts last read; `None` before a first reading, which only says where they start.
    read: Option<Levels>,
    /// When the input was last announced.
    announced: Option<u64>,
    /// When a command last listened to the user playing.
    listened: Option<u64>,
}

impl Watch {
    /// A command listens to the user playing at `now`: nothing is announced for [`EVERY_MS`] from
    /// here, so that no clipping covers its result.
    pub fn hold_back(&mut self, now: u64) {
        self.listened = Some(now);
    }

    /// What clipped, read at `now`, in milliseconds. A tab whose output is cut announces nothing:
    /// nothing it clips is heard.
    pub fn read(&mut self, now: u64, levels: &Levels, cut: bool) -> Clipped {
        let before = self.read.replace(*levels);
        let recent = |at: Option<u64>| at.is_some_and(|at| now.saturating_sub(at) < EVERY_MS);
        let Some(before) = before.filter(|_| !cut && !recent(self.listened)) else {
            return Clipped::default();
        };
        let clipped = Clipped {
            input: levels.input_clipped > before.input_clipped && !recent(self.announced),
            output: levels.output_clipped > before.output_clipped,
        };
        if clipped.input {
            self.announced = Some(now);
        }
        clipped
    }
}

/// The key in the settings file of whether clipping is announced, which the plugin reads there too
/// (`Processor::sentence`, `plugin/processor.cpp`).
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
    use crate::announcements::{
        AnnouncementPolicy, EXPIRY_MS, EventKey, GROUPING_MS, RATE_MS, REPEAT_MS, Trace,
    };
    use crate::log::LocalTime;
    use crate::text::with_locale;

    const T0: LocalTime = LocalTime {
        year: 2026,
        month: 10,
        day: 28,
        hour: 9,
        minute: 5,
        second: 3,
    };

    fn counts(input_clipped: u64, output_clipped: u64) -> Levels {
        Levels {
            input_clipped,
            output_clipped,
            ..Levels::default()
        }
    }

    const INPUT: Clipped = Clipped {
        input: true,
        output: false,
    };
    const OUTPUT: Clipped = Clipped {
        input: false,
        output: true,
    };
    const NOTHING: Clipped = Clipped {
        input: false,
        output: false,
    };

    /// The moments at which `wanted` is announced, read four times a second for 12 seconds.
    fn times(mut read: impl FnMut(u64) -> bool) -> Vec<u64> {
        let readings = (1..=48).map(|reading| reading * 250);
        readings.filter(|now| read(*now)).collect()
    }

    #[test]
    fn the_input_is_announced_at_once_then_every_five_seconds_while_it_goes_on_clipping() {
        let mut watch = Watch::default();
        assert_eq!(watch.read(0, &counts(0, 0), false), NOTHING);
        let announced = times(|now| watch.read(now, &counts(now, 0), false) == INPUT);
        assert_eq!(announced, [250, 5250, 10_250]);
    }

    #[test]
    fn the_output_has_no_time_of_its_own_and_clipping_that_ended_is_not_announced_late() {
        let mut watch = Watch::default();
        watch.read(0, &counts(0, 0), false);
        assert_eq!(watch.read(1000, &counts(0, 1), false), OUTPUT);
        assert_eq!(watch.read(1250, &counts(0, 2), false), OUTPUT);
        assert_eq!(watch.read(2000, &counts(1, 2), false), INPUT);
        assert_eq!(watch.read(3000, &counts(2, 2), false), NOTHING);
        assert_eq!(watch.read(7250, &counts(2, 2), false), NOTHING, "ended");
        assert_eq!(watch.read(7500, &counts(3, 2), false), INPUT);
    }

    #[test]
    fn what_clipped_before_the_first_reading_or_while_cut_is_not_announced() {
        let mut watch = Watch::default();
        assert_eq!(watch.read(0, &counts(5, 5), false), NOTHING);
        assert_eq!(watch.read(250, &counts(6, 6), true), NOTHING);
        assert_eq!(watch.read(500, &counts(6, 6), false), NOTHING);
        // An engine made again counts from nothing.
        assert_eq!(watch.read(750, &counts(0, 1), false), NOTHING);
        assert_eq!(watch.read(1000, &counts(0, 2), false), OUTPUT);
    }

    #[test]
    fn held_back_by_a_listening_both_sides_are_announced_again_five_seconds_after_it_ends() {
        let mut watch = Watch::default();
        watch.read(0, &counts(0, 0), false);
        let (mut input, mut output) = (Vec::new(), Vec::new());
        times(|now| {
            if now <= 4000 {
                watch.hold_back(now);
            }
            let clipped = watch.read(now, &counts(now, now), false);
            input.extend(clipped.input.then_some(now));
            output.extend(clipped.output.then_some(now));
            false
        });
        assert_eq!(input, [9000]);
        assert_eq!(output[..2], [9000, 9250]);
    }

    #[test]
    fn a_sentence_still_waiting_gives_its_place_to_the_next_of_its_tab_which_waits_for_nothing() {
        let mut policy = AnnouncementPolicy::default();
        let publish = |policy: &mut AnnouncementPolicy, what: &str, text: &str, now| {
            policy.publish(event(what, text), now, T0);
        };
        publish(&mut policy, "a", "by 2 dB, tab a", 0);
        publish(&mut policy, "b", "by 5 dB, tab b", 0);
        publish(&mut policy, "a", "by 4 dB, tab a", 100);
        let mut said = Vec::new();
        for now in [200, 200 + RATE_MS] {
            said.push(policy.take(now).expect("a sentence").text);
        }
        assert_eq!(said, ["by 4 dB, tab a", "by 5 dB, tab b"]);
        // Sooner than another announcement of its key would be said again.
        let now = 200 + 2 * RATE_MS;
        assert!(now < REPEAT_MS);
        publish(&mut policy, "a", "by 6 dB, tab a", now - GROUPING_MS);
        assert_eq!(policy.take(now).expect("at once").text, "by 6 dB, tab a");
    }

    #[test]
    fn the_key_is_named_where_it_acts_as_the_sentence_is_taken_and_the_journal_keeps_what_was_said()
    {
        let guitar = InstanceId("guitar".into());
        let (local, guitar) = (output_of(None), output_of(Some(&guitar)));
        // What the tab in front is as each sentence is taken: `None` with another program in front.
        for (front, said) in [
            (Some(&local), "Clips. Press the key."),
            (Some(&guitar), "Clips."),
            (None, "Clips."),
        ] {
            let mut policy = AnnouncementPolicy::default();
            let clips = event(&local, "Clips.").advising("Clips. Press the key.".into());
            policy.publish(clips, 0, T0);
            assert_eq!(policy.journal().count(), 0, "not said yet");
            let front = front.map(String::as_str);
            let taken = policy.take_advising(Priority::Everywhere, GROUPING_MS, front);
            assert_eq!(taken.expect("a sentence").text, said);
            let kept: Vec<_> = policy.journal().map(|entry| &*entry.event.text).collect();
            assert_eq!(kept, [said]);
        }
    }

    #[test]
    fn the_answer_of_the_check_names_the_key_only_where_it_acts() {
        let local = output_of(None);
        for (front, said) in [(Some(&*local), "Clips. Press the key."), (None, "Clips.")] {
            let mut policy = AnnouncementPolicy::default();
            let answer = Event::spoken(Announcement::Listening, "Clips.", Priority::Everywhere)
                .about(&local)
                .advising("Clips. Press the key.".into());
            policy.answer_event(answer, 0, T0);
            let taken = policy.take_advising(Priority::Everywhere, GROUPING_MS, front);
            assert_eq!(taken.expect("the answer").text, said);
            let kept: Vec<_> = policy.journal().map(|entry| &*entry.event.text).collect();
            assert_eq!(kept, [said]);
        }
    }

    #[test]
    fn a_sentence_that_goes_unsaid_leaves_its_line_in_the_journal_at_the_time_it_happened() {
        let mut policy = AnnouncementPolicy::default();
        let local = output_of(None);
        let clips = |text: &str| event(&local, text).advising(format!("{text} Press the key."));
        policy.publish(clips("By 2 dB."), 0, T0);
        let later = LocalTime { second: 4, ..T0 };
        policy.publish(clips("By 4 dB."), 100, later);
        assert!(policy.take(EXPIRY_MS + 1).is_none(), "expired");
        let kept: Vec<_> = policy
            .journal()
            .map(|entry| (&*entry.event.text, entry.time))
            .collect();
        assert_eq!(kept, [("By 2 dB.", T0), ("By 4 dB.", later)]);
    }

    #[test]
    fn an_overshoot_that_goes_unsaid_tells_which_output_it_was_about() {
        let mut policy = AnnouncementPolicy::default();
        let outputs = [output_of(None), output_of(Some(&InstanceId("e5a1".into())))];
        for output in &outputs {
            policy.publish(event(output, "The same words."), 0, T0);
        }
        assert!(policy.take(EXPIRY_MS + 1).is_none(), "expired");
        let unsaid: Vec<_> = policy
            .take_traces()
            .into_iter()
            .filter_map(|trace| match trace {
                Trace::Dropped { key, about, .. } => Some((key, about)),
                _ => None,
            })
            .collect();
        assert_eq!(unsaid, outputs.map(|output| (EventKey::CLIPPING, output)));
    }

    #[test]
    fn the_input_s_sentence_names_the_tab() {
        with_locale("fr", || {
            assert_eq!(
                input_text("Guitare (REAPER)"),
                "Saturation en entrée, onglet Guitare (REAPER)"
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
