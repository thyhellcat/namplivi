//! What the sound of each tab did between two readings, and the line the log keeps of it: enough to
//! tell, from a user's log, a processor too slow (a high load all along), a buffer too small (a low
//! load, with peaks and overruns) and a level too high (clipped frames).

/// The engine's counts, which only grow, and its peaks since the last reading.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Levels {
    /// Frames of the input at the converter's maximum.
    pub input_clipped: u64,
    /// Frames the chain's final clipping cut.
    pub output_clipped: u64,
    pub input_peak: f64,
    /// Before that clipping.
    pub output_peak: f64,
    /// The largest share of its period a callback took, 1 being all of it.
    pub load_peak: f64,
    pub busy_seconds: f64,
    pub played_seconds: f64,
    /// The gains the host of an instance puts around the chain; `None` for the local sound, and for
    /// an instance that does not tell them.
    pub host: Option<HostGains>,
}

/// An instance's own "Input gain" and "Output volume", in decibels, moved from the DAW.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HostGains {
    pub input: f64,
    pub output: f64,
}

impl Levels {
    /// `newer` read after this one, its peaks not below the ones already held.
    pub fn then(&self, newer: &Levels) -> Levels {
        Levels {
            input_peak: self.input_peak.max(newer.input_peak),
            output_peak: self.output_peak.max(newer.output_peak),
            load_peak: self.load_peak.max(newer.load_peak),
            ..*newer
        }
    }

    /// [`Levels::then`] for an instance, whose output peak is the one its host receives: both peaks are
    /// taken at the lower of the two output volumes. Lowered, the volume lowers what was heard;
    /// automated, it would otherwise give a loud passage the volume of a quiet one.
    pub fn then_from_the_host(&self, newer: &Levels) -> Levels {
        let volume = |levels: &Levels| levels.host.map_or(0.0, |host| host.output);
        let lower = volume(self).min(volume(newer));
        let at_the_lower = |levels: &Levels| Levels {
            output_peak: levels.output_peak * gain(lower - volume(levels)),
            ..*levels
        };
        at_the_lower(self).then(&at_the_lower(newer))
    }

    /// Reads the peaks: they start again from nothing, the counts stay.
    pub fn take(&mut self) -> Levels {
        let read = *self;
        self.input_peak = 0.0;
        self.output_peak = 0.0;
        self.load_peak = 0.0;
        read
    }
}

/// What `decibels` multiply a sample by.
pub fn gain(decibels: f64) -> f64 {
    10f64.powf(decibels / 20.0)
}

/// What the blocks of a lane gave since its plan plays, before the lane's own volume: both only grow,
/// and another plan's start again from nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LaneLevel {
    /// The sum, over the frames and both channels, of their squares under BS.1770's K-weighting.
    pub energy: f64,
    pub frames: u64,
}

impl LaneLevel {
    /// What was added since `before`; `None` when the counts are another plan's.
    pub fn since(&self, before: &LaneLevel) -> Option<LaneLevel> {
        Some(LaneLevel {
            frames: self.frames.checked_sub(before.frames)?,
            energy: Some(self.energy - before.energy).filter(|energy| *energy >= 0.0)?,
        })
    }

    /// Its loudness in LUFS, ungated; `None` without a frame.
    pub fn loudness(&self) -> Option<f64> {
        (self.frames > 0).then(|| -0.691 + 10.0 * (self.energy / self.frames as f64).log10())
    }
}

/// One reading of a tab's engine.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reading {
    pub callbacks: u64,
    /// Callbacks that took longer than their period.
    pub overruns: u64,
    pub sample_rate: f64,
    pub frames: u32,
    /// `None`: the instance does not tell them.
    pub levels: Option<Levels>,
}

/// How long the log waits between two lines of one tab.
pub const EVERY_MS: u64 = 60_000;
/// The same once something overran or clipped since the last line.
pub const EVERY_WHEN_WRONG_MS: u64 = 10_000;

/// The lines of one tab's sound.
#[derive(Debug, Default)]
pub struct SoundLog {
    /// When the last line was written, or the first reading came, and what it read.
    last: Option<(u64, Reading)>,
    /// The last reading, its peaks held since the last line.
    now: Reading,
}

impl SoundLog {
    /// Takes `reading`, made at `now` in milliseconds; the line to write, when one is due. The
    /// first reading is where the counts start: what came before it is not told.
    pub fn read(&mut self, now: u64, reading: Reading) -> Option<String> {
        let Some((written, before)) = self.last.filter(|(_, b)| !restarted(b, &reading)) else {
            self.start(now, reading);
            return None;
        };
        let held = match (&self.now.levels, &reading.levels) {
            (Some(held), Some(newer)) => Some(held.then(newer)),
            _ => reading.levels,
        };
        self.now = Reading {
            levels: held,
            ..reading
        };
        let wrong = reading.overruns > before.overruns
            || clipped(&reading).is_some_and(|now| Some(now) > clipped(&before));
        let every = if wrong { EVERY_WHEN_WRONG_MS } else { EVERY_MS };
        if now.saturating_sub(written) < every {
            return None;
        }
        self.line(now)
    }

    /// The sound ends here: the line of what no line has told yet, if it played.
    pub fn end(mut self) -> Option<String> {
        self.line(0)
    }

    fn start(&mut self, now: u64, reading: Reading) {
        self.now = reading;
        if let Some(levels) = &mut self.now.levels {
            levels.take();
        }
        self.last = Some((now, self.now));
    }

    /// The line from the last one to here, where the next one starts; none when nothing played.
    fn line(&mut self, now: u64) -> Option<String> {
        let (_, before) = self.last?;
        let reading = self.now;
        self.start(now, reading);
        (reading.callbacks != before.callbacks).then(|| text(&before, &reading))
    }
}

/// The counts are another engine's: the instance was made again.
fn restarted(before: &Reading, reading: &Reading) -> bool {
    let fell = |levels: &Levels, newer: &Levels| {
        newer.input_clipped < levels.input_clipped
            || newer.output_clipped < levels.output_clipped
            || newer.played_seconds < levels.played_seconds
    };
    reading.overruns < before.overruns
        || matches!((&before.levels, &reading.levels), (Some(b), Some(n)) if fell(b, n))
        || before.levels.is_some() != reading.levels.is_some()
}

fn clipped(reading: &Reading) -> Option<u64> {
    reading
        .levels
        .map(|levels| levels.input_clipped + levels.output_clipped)
}

/// Each count since the last line, its total in brackets.
fn text(before: &Reading, now: &Reading) -> String {
    let overruns = format!(
        "overruns {} ({})",
        now.overruns - before.overruns,
        now.overruns
    );
    let device = format!("{:.0} Hz, {} frames", now.sample_rate, now.frames);
    let (Some(b), Some(n)) = (before.levels, now.levels) else {
        return format!("{overruns}; load, peaks and clipping not told; {device}");
    };
    let played = n.played_seconds - b.played_seconds;
    let mean = if played > 0.0 {
        (n.busy_seconds - b.busy_seconds) / played
    } else {
        0.0
    };
    format!(
        "load {:.1} % on average, {:.1} % at most; {overruns}; \
         clipped frames: input {} ({}), output {} ({}); \
         peaks: input {}, output {} before clipping; {device}",
        mean * 100.0,
        n.load_peak * 100.0,
        n.input_clipped - b.input_clipped,
        n.input_clipped,
        n.output_clipped - b.output_clipped,
        n.output_clipped,
        decibels(n.input_peak),
        decibels(n.output_peak),
    )
}

fn decibels(peak: f64) -> String {
    // Under -120 dBFS: a filter's tail, which takes long to reach zero.
    if peak > 1e-6 {
        format!("{:.1} dBFS", 20.0 * peak.log10())
    } else {
        "silent".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sound read at `second`, at 375 callbacks a second, a tenth of the time busy.
    fn at(second: u64, levels: Levels) -> Reading {
        Reading {
            callbacks: second * 375,
            overruns: 0,
            sample_rate: 48_000.0,
            frames: 128,
            levels: Some(Levels {
                busy_seconds: second as f64 / 10.0,
                played_seconds: second as f64,
                ..levels
            }),
        }
    }

    fn quiet() -> Levels {
        Levels {
            input_peak: 0.1,
            output_peak: 0.5,
            load_peak: 0.2,
            ..Levels::default()
        }
    }

    /// The line, read each second from the start, and the second it came at.
    fn first_line(log: &mut SoundLog, reading: impl Fn(u64) -> Reading) -> (u64, String) {
        (0..=120)
            .find_map(|s| log.read(s * 1000, reading(s)).map(|line| (s, line)))
            .expect("a line")
    }

    #[test]
    fn a_sound_with_nothing_wrong_has_a_line_a_minute_with_its_load_and_its_held_peaks() {
        let mut log = SoundLog::default();
        // The one loud moment, at 7 s, is in no later reading.
        let reading = |s: u64| {
            at(
                s,
                if s == 7 {
                    Levels {
                        input_peak: 0.5,
                        output_peak: 0.8,
                        load_peak: 0.61,
                        ..Levels::default()
                    }
                } else {
                    quiet()
                },
            )
        };
        assert_eq!(
            first_line(&mut log, reading),
            (
                60,
                "load 10.0 % on average, 61.0 % at most; overruns 0 (0); clipped frames: input 0 (0), \
                 output 0 (0); peaks: input -6.0 dBFS, output -1.9 dBFS before clipping; 48000 Hz, \
                 128 frames"
                    .into()
            )
        );
        // Told once: the next line has its own peaks.
        let next = (61..=120).find_map(|s| log.read(s * 1000, at(s, quiet())));
        assert!(next.unwrap().contains("20.0 % at most"), "its own peaks");
    }

    #[test]
    fn an_overrun_or_a_clipped_frame_brings_the_line_within_ten_seconds_with_its_count() {
        // Before the first reading, 5 overruns and 7 clipped frames: told in the totals only.
        let reading = |overruns: u64, input: u64, output: u64| {
            move |s: u64| {
                let wrong = u64::from(s >= 3);
                Reading {
                    overruns: 5 + wrong * overruns,
                    ..at(
                        s,
                        Levels {
                            input_clipped: 7 + wrong * input,
                            output_clipped: wrong * output,
                            ..quiet()
                        },
                    )
                }
            }
        };
        for (case, told) in [
            (
                (2, 0, 0),
                "overruns 2 (7); clipped frames: input 0 (7), output 0 (0)",
            ),
            (
                (0, 4, 0),
                "overruns 0 (5); clipped frames: input 4 (11), output 0 (0)",
            ),
            (
                (0, 0, 512),
                "overruns 0 (5); clipped frames: input 0 (7), output 512 (512)",
            ),
        ] {
            let mut log = SoundLog::default();
            let (second, line) = first_line(&mut log, reading(case.0, case.1, case.2));
            assert_eq!(second, 10, "{line}");
            assert!(line.contains(told), "{line}");
        }
    }

    #[test]
    fn a_sound_that_does_not_play_has_no_line_and_one_that_ends_has_its_last() {
        let mut log = SoundLog::default();
        for s in 0..=120 {
            assert_eq!(log.read(s * 1000, at(0, quiet())), None);
        }
        assert_eq!(log.end(), None);
        let mut log = SoundLog::default();
        log.read(0, at(0, quiet()));
        log.read(1000, at(1, quiet()));
        assert!(log.end().unwrap().starts_with("load 10.0 %"));
    }

    #[test]
    fn an_output_volume_moved_between_two_readings_gives_no_peak_louder_than_what_was_heard() {
        let at = |peak: f64, volume: f64| Levels {
            output_peak: peak * gain(volume),
            host: Some(HostGains {
                input: 0.0,
                output: volume,
            }),
            ..Levels::default()
        };
        let peak = |held: Levels, newer: Levels| held.then_from_the_host(&newer).output_peak;
        // The volume goes down: what was heard goes down with it.
        assert!((peak(at(1.0, 0.0), at(0.5, -20.0)) - 0.1).abs() < 1e-9);
        // It goes up under a passage that ends: the passage was heard at the volume before.
        assert!((peak(at(0.0, -20.0), at(1.0, 0.0)) - 0.1).abs() < 1e-9);
        assert_eq!(peak(at(0.5, 6.0), at(0.4, 6.0)), 0.5 * gain(6.0));
    }

    #[test]
    fn a_peak_no_converter_could_give_is_told_as_silence() {
        assert_eq!(decibels(0.0), "silent");
        assert_eq!(decibels(1e-118), "silent");
        assert_eq!(decibels(1e-5), "-100.0 dBFS");
    }

    #[test]
    fn counts_that_fall_are_another_engine_s_and_start_again() {
        let mut log = SoundLog::default();
        log.read(
            0,
            Reading {
                overruns: 9,
                ..at(50, quiet())
            },
        );
        assert_eq!(
            log.read(
                20_000,
                Reading {
                    overruns: 3,
                    ..at(1, quiet())
                }
            ),
            None
        );
        let line = log.read(
            80_000,
            Reading {
                overruns: 4,
                ..at(61, quiet())
            },
        );
        assert!(line.unwrap().contains("overruns 1 (4)"));
    }

    #[test]
    fn an_instance_that_tells_no_level_still_has_its_overruns() {
        let mut log = SoundLog::default();
        let reading = |s: u64| Reading {
            overruns: s,
            levels: None,
            ..at(s, quiet())
        };
        let (second, line) = first_line(&mut log, reading);
        assert_eq!(second, 10);
        assert_eq!(
            line,
            "overruns 10 (10); load, peaks and clipping not told; 48000 Hz, 128 frames"
        );
    }
}
