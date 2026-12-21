//! What the engines count while they play, read every period: the local sound's faults, which mute
//! it, and for each tab, the local one and every linked instance's, the announcement of its clipping
//! and the lines the log keeps of its load, its overruns and its clipping.

use std::sync::mpsc::Receiver;

use namplivi_core::audio::test_sound;
use namplivi_core::clipping::{self, Clipped};
use namplivi_core::levels::SoundLog;
use namplivi_core::output_level;
use namplivi_core::tabs::Tab;

use crate::engine::{LevelReader, Telemetry, reading};

use super::*;

/// One tab's sound, under the name the tab last had.
#[derive(Default)]
pub(super) struct TabSound {
    name: String,
    log: SoundLog,
    clipping: clipping::Watch,
    /// An announcement of its output's overshoot was published since the user last checked the level.
    output_told: bool,
    /// The last one was not said: the overshoot is still to be announced.
    output_unsaid: bool,
}

impl MainWindow {
    /// The test sound of the Audio configuration with the choices `shown` in its window: over the
    /// chain when they pass the sound, otherwise alone on the device opened with them, the answer
    /// arriving once it has played. `Err`: why it did not start.
    pub(crate) fn play_the_test_sound(
        &self,
        shown: &AudioConfiguration,
    ) -> Result<Option<Receiver<Result<(), String>>>, String> {
        let play = test_sound::play(&self.transport.borrow(), &self.audio.borrow(), shown);
        if play == test_sound::Play::OverTheChain
            && let Some(engine) = self.engine.borrow().as_ref()
        {
            let played = engine.play_the_test_sound();
            app_log::write(LogKind::Event, &format!("test sound {played:?}"));
            return played.map(|()| None);
        }
        self.engine()?;
        let heard = self
            .session
            .tabs()
            .borrow()
            .local()
            .session()
            .heard()
            .into_owned();
        let applied = self.audio.borrow().clone();
        let worker = self.worker.borrow();
        let worker = worker.as_ref().expect("loaded with the engine");
        Ok(Some(worker.test_sound(shown.clone(), applied, heard)))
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
        // Before the levels: they then tell of nothing older than what the engine had taken.
        let given = self.changes_given(tab.as_ref());
        let reading = reading(telemetry, engine.levels(LevelReader::LOG));
        if let Some(levels) = &reading.levels {
            self.with_sound_tab(tab.as_ref(), |tab| {
                tab.read_output(levels, given, telemetry.muted != 0);
            });
        }
        let (clipped, unsaid, line) = {
            let mut sounds = self.sounds.borrow_mut();
            let sound = sounds.entry(tab.clone()).or_default();
            sound.name.clone_from(&name);
            if self.listening.borrow().is_some() {
                sound.clipping.hold_back(now);
            }
            let clipped = reading.levels.map_or_else(Clipped::default, |levels| {
                sound.clipping.read(now, &levels, telemetry.muted != 0)
            });
            let unsaid = std::mem::take(&mut sound.output_unsaid);
            (clipped, unsaid, sound.log.read(now, reading))
        };
        if clipped.input {
            let text = clipping::input_text(&name);
            self.tell_clipping(clipping::event(&text, &text));
        }
        self.tell_overshoot(tab, &name, clipped.output, unsaid);
        self.log_sound(&name, line);
    }

    /// Whether the engine of `tab`, the local one `None`, has taken every change made to its chain.
    pub(super) fn changes_given(&self, tab: Option<&InstanceId>) -> bool {
        match tab {
            None => self.worker.borrow().as_ref().is_none_or(Worker::is_idle),
            Some(instance) => self
                .remotes
                .borrow()
                .get(instance)
                .is_none_or(RemoteWorker::is_idle),
        }
    }

    /// Runs `f` on the tab `tab`, the local one `None`; `None` for an instance whose tab is closing.
    fn with_sound_tab<R>(
        &self,
        tab: Option<&InstanceId>,
        f: impl FnOnce(&mut Tab<Origin>) -> R,
    ) -> Option<R> {
        let mut tabs = self.session.tabs().borrow_mut();
        let tab = match tab {
            None => tabs.local_mut(),
            Some(instance) => {
                let at = tabs.find_remote(instance)?;
                tabs.get_mut(at)?
            }
        };
        Some(f(tab))
    }

    /// Announces the overshoot of the output of `tab`, named `name`, when it `clipped` in this reading
    /// and there is something new to say. `unsaid`: the last one was not said.
    fn tell_overshoot(&self, tab: Option<InstanceId>, name: &str, clipped: bool, unsaid: bool) {
        let over = self.with_sound_tab(tab.as_ref(), |tab| {
            if unsaid {
                tab.overshoot_not_announced();
            }
            clipped.then(|| tab.overshoot_to_announce()).flatten()
        });
        let Some(over) = over.flatten() else {
            return;
        };
        let said = output_level::clipping_text(over, name, platform::current());
        if let Some(sound) = self.sounds.borrow_mut().get_mut(&tab) {
            sound.output_told = true;
        }
        let mut event = clipping::event(&clipping::output_of(tab.as_ref()), &said.text);
        event.advising = said.with_the_key;
        self.tell_clipping(event);
    }

    fn tell_clipping(&self, event: Event) {
        if clipping::announced(&self.settings.borrow()) {
            self.publish(event);
        } else {
            self.journal(&event.text);
        }
    }

    /// An announcement of clipping, about `what`, left the queue unsaid: if it is a tab's overshoot, it
    /// is still to be announced.
    pub(super) fn clipping_unsaid(&self, what: &str) {
        for (tab, sound) in self.sounds.borrow_mut().iter_mut() {
            if sound.output_told && clipping::output_of(tab.as_ref()) == what {
                sound.output_unsaid = true;
            }
        }
    }

    /// The user was told the level of `tab` by a check: an announcement from before that is still
    /// waiting, if it goes unsaid, is no longer to be made again.
    pub(super) fn overshoot_told(&self, tab: &Option<InstanceId>) {
        if let Some(sound) = self.sounds.borrow_mut().get_mut(tab) {
            sound.output_told = false;
            sound.output_unsaid = false;
        }
    }

    /// Switches the clipping announcements, keeps the choice and says it.
    pub(super) fn switch_clipping_announcements(&self) {
        let on = !clipping::announced(&self.settings.borrow());
        clipping::set_announced(&mut self.settings.borrow_mut(), on);
        // What went to the Journal alone was not announced.
        for sound in self.sounds.borrow_mut().values_mut() {
            sound.output_unsaid = true;
        }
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
