//! The two keys of the general volume, the chain's own, which move it from anywhere in the window and
//! beside it. Its field, in the global settings, answers as the settings pane's do (`parameter_event`).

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
            let held = self.registry.get(id).chord.is_some_and(chord_held);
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
        self.announce(
            Announcement::VolumeMoved,
            &parameters::volume_result_text(next, changed),
            Priority::Urgent,
        );
    }

    /// Ends the volume's gesture once its key is released, whatever control has the focus: no
    /// control receives the release of a key taken before it.
    pub(super) fn pulse_volume_key(&self) {
        if self.volume_key_held.get().is_none() {
            return;
        }
        let held = [CommandId::LowerVolume, CommandId::RaiseVolume]
            .iter()
            .any(|id| self.registry.get(*id).chord.is_some_and(chord_held));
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
