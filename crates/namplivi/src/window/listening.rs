//! The commands that listen to the user playing (`namplivi_core::listening`): one at a time, on the
//! sound of the tab it started in, until it has heard enough, gives up, or is stopped, by Escape
//! from anywhere in the window, by the sound stopping, by leaving its tab or by trying a file.

use std::collections::HashMap;

use namplivi_core::chain::NodeId;
use namplivi_core::lane_levels::{self, Matching};
use namplivi_core::listening::{self, InputLevel, Listening, Progress};

use namplivi_core::levels::LaneLevel;

use crate::engine::LevelReader;

use super::*;

/// What is done with what a listening heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Purpose {
    InputLevel,
    /// The lanes of this section are to be matched.
    Lanes(NodeId),
}

/// The listening under way.
#[derive(Debug)]
pub(super) struct Underway {
    purpose: Purpose,
    /// The tab it listens to, the local one `None`.
    tab: Option<InstanceId>,
    listening: Listening,
}

impl MainWindow {
    /// "Check the input level": the verdict on what the interface gives, or in an instance's tab on
    /// its track's input.
    pub(super) fn check_input_level(&self) {
        self.listen(Purpose::InputLevel, &listening::play_hard_text());
    }

    /// "Match the lane levels": the volumes of the lanes of the section that holds the selection.
    pub(super) fn match_lanes(&self) {
        let section = lane_levels::section(&self.session.borrow()).map(|section| section.id);
        if let Some(section) = section {
            self.listen(Purpose::Lanes(section), &lane_levels::play_text());
        }
    }

    /// Starts listening to the tab in front, in place of a listening under way, and says `ask`.
    fn listen(&self, purpose: Purpose, ask: &str) {
        app_log::write(LogKind::Event, &format!("listening: {purpose:?}"));
        // What came in before is no part of it.
        if let Some(engine) = self.connection() {
            engine.levels(LevelReader::LISTENING);
        }
        *self.listening.borrow_mut() = Some(Underway {
            purpose,
            tab: self.current_instance(),
            listening: Listening::new(self.now()),
        });
        self.say_of_the_listening(ask);
    }

    /// Escape in the main window: stops the listening, with nothing done.
    pub(super) fn stop_listening(&self) {
        if self.listening.borrow_mut().take().is_some() {
            app_log::write(LogKind::Event, "listening stopped");
            self.say_of_the_listening(&listening::stopped_text());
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
        let lanes = engine
            .as_ref()
            .map(|engine| self.lanes_listened_to(&**engine))
            .unwrap_or_default();
        let levels = engine
            .and_then(|engine| engine.levels(LevelReader::LISTENING))
            .unwrap_or_default();
        let ended = {
            let mut listening = self.listening.borrow_mut();
            let underway = listening.as_mut().expect("read above");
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
        self.announce(Announcement::Listening, text, Priority::Everywhere);
    }
}
