//! The commands that listen to the user playing (`namplivi_core::listening`): one at a time, on the
//! sound of the tab it started in, until it has heard enough, gives up, or is stopped, by Escape
//! from anywhere in the window, by the sound stopping, by leaving its tab or by trying a file.

use std::collections::HashMap;

use namplivi_core::chain::NodeId;
use namplivi_core::clipping::output_of;
use namplivi_core::harmonizer_tonic::{self, TonicListening};
use namplivi_core::lane_levels::{self, Matching};
use namplivi_core::levels::LaneLevel;
use namplivi_core::listening::{self, InputLevel, Listening, Progress};
use namplivi_core::output_level::{OutputLevel, checked_text};

use crate::engine::LevelReader;

use super::*;

/// What is done with what a listening heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Purpose {
    InputLevel,
    OutputLevel,
    /// The lanes of this section are to be matched.
    Lanes(NodeId),
    /// The note this harmonizer recognizes is to become its tonic.
    Tonic(NodeId),
}

/// The listening under way.
#[derive(Debug)]
pub(super) struct Underway {
    purpose: Purpose,
    /// The tab it listens to, the local one `None`.
    tab: Option<InstanceId>,
    listening: Listening,
    /// What the output gives meanwhile, when its level is what is checked.
    output: Option<OutputLevel>,
    /// The notes the harmonizer recognizes, when its tonic is what is set.
    tonic: Option<TonicListening>,
}

impl MainWindow {
    /// "Check the input level": the verdict on what the interface gives, or in an instance's tab on
    /// its track's input.
    pub(super) fn check_input_level(&self) {
        self.listen(Purpose::InputLevel, &listening::play_hard_text());
    }

    /// "Check the output level": how far what the chain gives is under clipping or over it, before the
    /// ceiling, at the volume in force.
    pub(super) fn check_output_level(&self) {
        self.listen(Purpose::OutputLevel, &listening::play_hard_text());
    }

    /// "Match the lane levels": the volumes of the lanes of the section that holds the selection.
    pub(super) fn match_lanes(&self) {
        let section = lane_levels::section(&self.session.borrow()).map(|section| section.id);
        if let Some(section) = section {
            self.listen(Purpose::Lanes(section), &lane_levels::play_text());
        }
    }

    /// "Set the tonic by playing a note": the note the selected harmonizer recognizes becomes its
    /// tonic.
    pub(super) fn tonic_by_ear(&self) {
        let block = harmonizer_tonic::selected(&self.session.borrow()).map(|n| n.id);
        if let Some(block) = block {
            self.listen(Purpose::Tonic(block), &harmonizer_tonic::ask_text());
        }
    }

    /// Starts listening to the tab in front, in place of a listening under way, and says `ask`.
    fn listen(&self, purpose: Purpose, ask: &str) {
        app_log::write(LogKind::Event, &format!("listening: {purpose:?}"));
        // What came in before is no part of it.
        if let Some(engine) = self.connection() {
            engine.levels(LevelReader::LISTENING);
        }
        let output = (purpose == Purpose::OutputLevel)
            .then(|| self.session.tabs().borrow().current().output_from_here());
        *self.listening.borrow_mut() = Some(Underway {
            purpose,
            tab: self.current_instance(),
            listening: Listening::new(self.now()),
            output,
            tonic: matches!(purpose, Purpose::Tonic(_)).then(|| TonicListening::new(self.now())),
        });
        self.say_of_the_listening(ask);
    }

    /// Escape in the main window, or what the listening cannot go on through: stops it, with nothing
    /// done. What stops it while a dialog is open, a file tried or the sound stopping, answers none
    /// of the listening's keys: what the reader says of that dialog, such as a browser that opens on
    /// a file tried, comes first.
    pub(super) fn stop_listening(&self) {
        if self.listening.borrow_mut().take().is_some() {
            app_log::write(LogKind::Event, "listening stopped");
            self.announce(
                Announcement::Listening,
                &listening::stopped_text(),
                Priority::Everywhere,
            );
        }
    }

    /// One reading of the sound listened to. Once enough was heard, the result.
    pub(super) fn pulse_listening(&self, now: u64) {
        let Some(tab) = self.listening.borrow().as_ref().map(|u| u.tab.clone()) else {
            return;
        };
        // A file only tried plays in the chain in place of what it would match.
        let trying = self.session.borrow().preview().is_some();
        if trying
            || tab != self.current_instance()
            || self.with_situation(|s| s.no_sound()).is_some()
        {
            self.stop_listening();
            return;
        }
        let engine = self.connection();
        let purpose = self.listening.borrow().as_ref().map(|u| u.purpose);
        if let Some(Purpose::Tonic(block)) = purpose {
            let note = engine
                .as_ref()
                .and_then(|engine| engine.harmonizer_note(block));
            return self.read_tonic(now, block, note);
        }
        let lanes = engine
            .as_ref()
            .map(|engine| self.lanes_listened_to(&**engine))
            .unwrap_or_default();
        // Before the levels, as in `read_sound`.
        let given = self.changes_given(tab.as_ref());
        let cut = engine
            .as_ref()
            .and_then(|engine| engine.poll())
            .is_some_and(|telemetry| telemetry.muted != 0);
        let levels = engine.and_then(|engine| engine.levels(LevelReader::LISTENING));
        let ended = {
            let mut listening = self.listening.borrow_mut();
            let underway = listening.as_mut().expect("read above");
            if let (Some(output), Some(levels)) = (&mut underway.output, &levels) {
                output.read(&self.session.borrow(), levels, given, cut);
                // Nothing is held yet of the chain as it is: the playing counts from then on.
                if !output.hears() {
                    underway.listening = Listening::new(now);
                    return;
                }
            }
            let levels = levels.unwrap_or_default();
            match underway.listening.read(now, &levels, lanes) {
                Progress::Listening => return,
                Progress::Enough => Some(listening.take().expect("read above")),
                Progress::GaveUp => {
                    *listening = None;
                    None
                }
            }
        };
        let Some(ended) = ended else {
            app_log::write(LogKind::Event, "listening gave up");
            self.say_of_the_listening(&listening::too_little_text());
            return;
        };
        let heard = ended.listening.heard();
        app_log::write(LogKind::Event, &format!("listening heard {heard:?}"));
        match ended.purpose {
            Purpose::InputLevel => self.say_of_the_listening(&InputLevel::of(heard).text()),
            Purpose::OutputLevel => self.tell_the_output(&ended.output.unwrap_or_default()),
            Purpose::Tonic(_) => {}
            Purpose::Lanes(section) => {
                let matching = self
                    .session
                    .borrow()
                    .chain()
                    .node(section)
                    .and_then(|section| Matching::of(section, heard));
                match matching {
                    Some(matching) => self.set_matching(&matching),
                    None => self.say_of_the_listening(&listening::too_little_text()),
                }
            }
        }
    }

    /// One reading of the note the harmonizer `block` recognizes; once one is held, the tonic.
    fn read_tonic(&self, now: u64, block: NodeId, note: Option<i32>) {
        let progress = {
            let mut listening = self.listening.borrow_mut();
            let tonic = listening.as_mut().and_then(|u| u.tonic.as_mut());
            tonic.map(|tonic| tonic.read(now, note))
        };
        let note = match progress {
            Some(harmonizer_tonic::Progress::Heard(note)) => note,
            Some(harmonizer_tonic::Progress::GaveUp) => {
                *self.listening.borrow_mut() = None;
                app_log::write(LogKind::Event, "listening gave up: no note");
                self.say_of_the_listening(&harmonizer_tonic::none_text());
                return;
            }
            _ => return,
        };
        *self.listening.borrow_mut() = None;
        app_log::write(LogKind::Event, &format!("listening heard the note {note}"));
        let plan = engine::snapshot(&self.session.borrow().heard());
        let said = harmonizer_tonic::set(&mut self.session.borrow_mut(), block, note);
        let Some(said) = said else {
            self.say_of_the_listening(&harmonizer_tonic::none_text());
            return;
        };
        self.sync_pane();
        self.reload_if_changed(&plan);
        self.refresh_menu();
        self.say_of_the_listening(&said);
    }

    /// Says the level `heard`, which the audio status and the correction go by from now on.
    fn tell_the_output(&self, heard: &OutputLevel) {
        // Muted, the output gives nothing to measure.
        let Some(over) = heard.over(&self.session.borrow()) else {
            self.say_of_the_listening(&listening::too_little_text());
            return;
        };
        let tabs = self.session.tabs();
        tabs.borrow_mut().current_mut().output_checked(heard);
        self.refresh_menu();
        self.overshoot_told(&self.current_instance());
        // The user may have gone to the DAW while they played, where the key does nothing.
        let said = checked_text(over, platform::current());
        let mut event = Event::spoken(
            Announcement::Listening,
            &said.text,
            self.listening_priority(),
        )
        .about(&output_of(self.current_instance().as_ref()));
        event.advising = said.with_the_key;
        self.answer_event(event);
    }

    /// What `engine` tells now of the lanes of the section listened to.
    fn lanes_listened_to(&self, engine: &dyn Contract) -> HashMap<NodeId, LaneLevel> {
        let listening = self.listening.borrow();
        let Some(Purpose::Lanes(section)) = listening.as_ref().map(|u| u.purpose) else {
            return HashMap::new();
        };
        let session = self.session.borrow();
        let section = session.chain().node(section);
        section
            .map_or(&[][..], |section| &section.children)
            .iter()
            .filter_map(|lane| Some((lane.id, engine.lane_level(lane.id)?)))
            .collect()
    }

    /// Sets the volumes that match the lanes, as one undo step, and says them.
    fn set_matching(&self, matching: &Matching) {
        let plan = engine::snapshot(&self.session.borrow().heard());
        let changed = self
            .session
            .borrow_mut()
            .set_lane_volumes(&matching.volumes());
        if changed {
            self.sync_pane();
            self.reload_if_changed(&plan);
            self.refresh_menu();
        }
        let text = matching.text(&self.session.borrow());
        self.say_of_the_listening(&text);
    }

    /// Said everywhere: the user may play with the DAW in front.
    fn say_of_the_listening(&self, text: &str) {
        self.announce(Announcement::Listening, text, self.listening_priority());
    }

    /// Everywhere, and at once in a dialog where the listening's keys act, which says nothing else:
    /// the check of the output's level may be asked from a file browser. In any other dialog, opened
    /// over the window where the listening started, it waits.
    fn listening_priority(&self) -> Priority {
        if crate::any_control_keys::in_front() {
            Priority::Urgent
        } else {
            Priority::Everywhere
        }
    }
}
