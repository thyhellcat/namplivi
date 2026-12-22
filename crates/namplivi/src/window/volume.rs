//! The two keys of the general volume, the chain's own, which move it from anywhere in the window and
//! beside it, and the one that lowers it by as much as the output clips. Its field, in the global
//! settings, answers as the settings pane's do (`parameter_event`).

use namplivi_core::clipping::output_of;
use namplivi_core::commands::Held;
use namplivi_core::output_level::{corrected_text, not_clipping_text};
use namplivi_core::parameters::VOLUME;

use super::*;
use crate::platform::chord_held;

const HERE: ParameterAddress = ParameterAddress::VOLUME;

impl MainWindow {
    /// One large step of the volume by one of its two keys, the focus left where it is: one undo
    /// step, or the gesture's while the key is held. The new value is said, unless the screen
    /// reader says it by itself.
    pub(super) fn move_volume(&self, id: CommandId) {
        if let Some(text) = self.page().global.typed_volume()
            && !self.commit_parameter(HERE, &text)
        {
            return;
        }
        // The other key's step is over, even when its release is not seen yet.
        if self.volume_key_held.get() != Some(id) {
            self.end_the_volume_keys_gesture();
        }
        let direction = if id == CommandId::RaiseVolume { 1 } else { -1 };
        let value = self.session.borrow().chain().volume();
        let next = VOLUME.step(value, direction, true);
        let changed = next != value;
        if changed {
            // A repeat may be run once its key is up, the Mac's key state being the keyboard's own
            // and not the message's: it still belongs to the gesture its press opened.
            let held = self.volume_key_held.get() == Some(id)
                || self.registry.get(id).chord.is_some_and(chord_held);
            {
                let mut session = self.session.borrow_mut();
                if !held {
                    session.end_gesture(true);
                } else if session.gesture() != Some(HERE) {
                    session.begin_gesture(HERE);
                }
            }
            self.volume_key_held.set(held.then_some(id));
            self.set_parameter(HERE, next);
            self.refresh_menu();
        }
        // VoiceOver says the value written in the field it is on. The Windows readers say it after a
        // key of the field's own only: nothing is heard after these two, measured under JAWS.
        let read = platform::current() == Platform::Mac
            && self.page().global.focused() == Some(Global::Volume);
        if changed && read {
            return;
        }
        self.announce_journaled(
            Announcement::VolumeMoved,
            &parameters::volume_said_text(next, changed),
            &parameters::volume_journal_text(next, changed),
            Priority::Urgent,
        );
    }

    /// Lowers the volume of the tab in front to where its output no longer clips, as one undo step, the
    /// focus left where it is, and says by how much. `run` refuses it when nothing clips.
    pub(super) fn correct_output(&self) {
        if let Some(text) = self.page().global.typed_volume()
            && !self.commit_parameter(HERE, &text)
        {
            return;
        }
        let correction = {
            let tabs = self.session.tabs().borrow();
            let tab = tabs.current();
            tab.output_correction()
                .map(|next| (tab.session().chain().volume(), next))
        };
        // The volume typed has ended the clipping by itself.
        let Some((before, next)) = correction else {
            self.announce(
                Announcement::OutputCorrected,
                &not_clipping_text(),
                self.answer_priority(CommandId::CorrectOutput, Priority::Ordinary),
            );
            return;
        };
        self.end_the_volume_keys_gesture();
        self.session.borrow_mut().end_gesture(true);
        self.set_parameter(HERE, next);
        self.session
            .tabs()
            .borrow_mut()
            .current_mut()
            .output_corrected();
        self.refresh_menu();
        // Already at its lower limit, there is no drop to tell.
        let said = if next == before {
            parameters::volume_said_text(next, false)
        } else {
            corrected_text(before - next)
        };
        self.announce(Announcement::OutputCorrected, &said, Priority::Urgent);
    }

    /// What a sentence that names the key that corrects is about where that key acts now: the output of
    /// the tab in front, from the windows whose keys reach it. `None`: it does nothing here.
    pub(super) fn correction_within_reach(&self) -> Option<String> {
        const ID: CommandId = CommandId::CorrectOutput;
        if self.front() != Front::Window || self.hindrance(ID).is_some() {
            return None;
        }
        let place = if self.active.get() {
            Place::Main(self.key_focus())
        } else {
            Place::Beside
        };
        let chord = self.registry.get(ID).chord?;
        (key_fate::fate(&self.registry, chord, place) == Fate::Run(ID))
            .then(|| output_of(self.current_instance().as_ref()))
    }

    /// Whether `id` is a command one press of whose key acts once, sent again by that key held down.
    pub(super) fn output_key_repeated(&self, id: CommandId) -> bool {
        if self.registry.get(id).from_any_control != Some(Held::Once) {
            return false;
        }
        // The key may be up already when its last repeat is run: `pulse_volume_key` ends the press.
        let repeated = self.output_key_held.get() == Some(id);
        if self.registry.get(id).chord.is_some_and(chord_held) {
            self.output_key_held.set(Some(id));
        }
        repeated
    }

    /// Ends the volume's gesture once its key is released, whatever control has the focus: no
    /// control receives the release of a key taken before it.
    pub(super) fn pulse_volume_key(&self) {
        let down = |id: CommandId| self.registry.get(id).chord.is_some_and(chord_held);
        if self.output_key_held.get().is_some_and(|id| !down(id)) {
            self.output_key_held.set(None);
        }
        if self.volume_key_held.get().is_none() {
            return;
        }
        let held = self
            .registry
            .commands()
            .iter()
            .any(|c| c.from_any_control == Some(Held::Repeats) && down(c.id));
        if !held {
            self.end_the_volume_keys_gesture();
        }
    }

    /// What the volume's two keys have changed is over, and stays: it was said. Before a setting's own
    /// key too, which may come before theirs is let go or their release is seen.
    pub(super) fn end_the_volume_keys_gesture(&self) {
        if self.volume_key_held.take().is_some() && self.session.borrow().gesture() == Some(HERE) {
            self.session.borrow_mut().end_gesture(true);
            self.refresh_menu();
        }
    }
}
