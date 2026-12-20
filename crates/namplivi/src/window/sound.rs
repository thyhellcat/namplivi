//! What the engines count while they play, read every period: the local sound's faults, which mute
//! it, and for each tab, the local one and every linked instance's, the announcement of its clipping
//! and the lines the log keeps of its load, its overruns and its clipping.

use namplivi_core::audio::test_sound;
use namplivi_core::clipping::{self, Side};
use namplivi_core::levels::SoundLog;

use crate::engine::{LevelReader, Telemetry, reading};

use super::*;

/// One tab's sound, under the name the tab last had.
#[derive(Default)]
pub(super) struct TabSound {
    name: String,
    log: SoundLog,
    clipping: clipping::Watch,
}

impl MainWindow {
    /// The test sound of the Audio configuration, whose window shows the choices `shown`, or why it
    /// does not play.
    pub(crate) fn play_the_test_sound(&self, shown: &AudioConfiguration) -> Result<(), String> {
        let refusal = test_sound::refusal(&self.transport.borrow(), &self.audio.borrow(), shown);
        if let Some(why) = refusal {
            app_log::write(LogKind::Event, "test sound refused");
            return Err(why);
        }
        let played = self
            .engine
            .borrow()
            .as_ref()
            .map_or(Ok(()), |engine| engine.play_the_test_sound());
        app_log::write(LogKind::Event, &format!("test sound {played:?}"));
        played
    }

    /// Reads every engine once. `open`: the local sound's device is open. The local sound is judged
    /// on its own engine alone, whichever tab is in front.
    pub(super) fn read_sounds(&self, open: bool, now: u64) {
        let local = self.engine.borrow().clone().filter(|_| open);
        if let Some(telemetry) = local.as_ref().and_then(|engine| engine.poll()) {
            self.local_faults(&telemetry);
            self.read_sound(None, &telemetry, &*local.expect("just read"), now);
        }
        let remotes: Vec<_> = self
            .remotes
            .borrow()
            .iter()
            .map(|(instance, worker)| (instance.clone(), worker.remote().clone()))
            .collect();
        for (instance, remote) in &remotes {
            if let Some(telemetry) = remote.poll() {
                self.read_sound(Some(instance.clone()), &telemetry, &**remote, now);
            }
        }
        let ended: Vec<_> = self
            .sounds
            .borrow_mut()
            .extract_if(|tab, _| match tab {
                None => !open,
                Some(instance) => !remotes.iter().any(|(linked, _)| linked == instance),
            })
            .collect();
        for (_, sound) in ended {
            self.log_sound(&sound.name, sound.log.end());
        }
    }

    fn local_faults(&self, telemetry: &Telemetry) {
        let outcome = self
            .transport
            .borrow_mut()
            .telemetry(telemetry.fault_count());
        if outcome != Outcome::default() {
            app_log::write(LogKind::Event, &format!("audio {telemetry:?}"));
        }
        self.follow(outcome);
    }

    /// One reading of the sound of `tab`, the local one `None`.
    fn read_sound(
        &self,
        tab: Option<InstanceId>,
        telemetry: &Telemetry,
        engine: &dyn Contract,
        now: u64,
    ) {
        let Some(name) = self.sound_name(tab.as_ref()) else {
            return;
        };
        let reading = reading(telemetry, engine.levels(LevelReader::LOG));
        let (clipped, line) = {
            let mut sounds = self.sounds.borrow_mut();
            let sound = sounds.entry(tab).or_default();
            sound.name.clone_from(&name);
            if self.listening.borrow().is_some() {
                sound.clipping.hold_back(now);
            }
            let clipped = reading.levels.map_or_else(Vec::new, |levels| {
                sound.clipping.read(now, &levels, telemetry.muted != 0)
            });
            (clipped, sound.log.read(now, reading))
        };
        for side in clipped {
            self.tell_clipping(side, &name);
        }
        self.log_sound(&name, line);
    }

    /// Each side of each tab is said: none takes the place of another still waiting. Said everywhere:
    /// a linked instance is played with its DAW in front.
    fn tell_clipping(&self, side: Side, name: &str) {
        let text = side.text(name);
        if clipping::announced(&self.settings.borrow()) {
            let event = Event::spoken(Announcement::Clipping, &text, Priority::Everywhere);
            self.publish(event.about(&text));
        } else {
            self.journal(&text);
        }
    }

    /// Switches the clipping announcements, keeps the choice and says it.
    pub(super) fn switch_clipping_announcements(&self) {
        let on = !clipping::announced(&self.settings.borrow());
        clipping::set_announced(&mut self.settings.borrow_mut(), on);
        self.check_settings();
        if let Err(error) = self.save_settings() {
            self.settings_not_saved(&error);
        }
        self.announce(
            Announcement::ClippingSwitched,
            &clipping::answer(on),
            Priority::Ordinary,
        );
    }

    /// The name of the tab `tab`; `None` for an instance whose tab is closing.
    fn sound_name(&self, tab: Option<&InstanceId>) -> Option<String> {
        let tabs = self.session.tabs().borrow();
        let tab = match tab {
            None => tabs.local(),
            Some(instance) => tabs.get(tabs.find_remote(instance)?)?,
        };
        Some(tab.name().to_string())
    }

    /// In the log whatever the Detailed journal, which alone lists it in the Journal.
    fn log_sound(&self, name: &str, line: Option<String>) {
        if let Some(line) = line {
            app_log::write(LogKind::Landmark, &format!("sound of {name:?}: {line}"));
        }
    }
}
