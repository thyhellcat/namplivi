//! The tuner (Ctrl+T): it runs while its modal dialog is open. The dialog keeps each setting as
//! soon as it changes and sends it to the tuner; the notes it says go through the announcements,
//! urgent so that they are heard while the dialog is open, each in place of one still waiting.
//!
//! The tuner is the engine's of the tab in front: the local engine, or in a remote tab its
//! instance's, which hears its track and plays the reference tone into it.

use namplivi_core::shown_once::Once;
use namplivi_core::tuner::{Heard, TunerSettings};

use super::*;
use crate::tuner_dialog::{self, TunerHost};

/// The window's side of the tuner's dialog: the engine that runs it.
struct WindowTuner {
    engine: Arc<dyn Contract>,
    /// The last error written to the log: a remote instance gone fails every poll, and the log
    /// keeps one line of it.
    logged: RefCell<Option<String>>,
    /// The window's count of open dialogs while the tuner's is the top one.
    depth: u32,
}

impl WindowTuner {
    fn log(&self, error: String) {
        if self.logged.borrow().as_ref() != Some(&error) {
            app_log::write(LogKind::Error, &format!("tuner: {error}"));
            *self.logged.borrow_mut() = Some(error);
        }
    }
}

impl TunerHost for WindowTuner {
    fn apply(&self, settings: &TunerSettings) {
        if let Err(error) = self.engine.set_tuner(true, settings) {
            self.log(error);
        }
        crate::with_window(|w| {
            settings.write(&mut w.settings.borrow_mut());
            if let Err(error) = w.save_settings() {
                w.settings_not_saved(&error);
            }
        });
    }

    fn reading(&self) -> Option<Heard> {
        match self.engine.tuner_reading() {
            Ok(reading) => reading,
            Err(error) => {
                self.log(error);
                None
            }
        }
    }

    /// Nothing is said while a window, the help, is over the dialog: an urgent note would cut its
    /// reading. The tuner still hears the guitar and plays its tone under it.
    fn say(&self, text: &str) {
        crate::with_window(|w| {
            if w.modal_depth.get() > self.depth {
                app_log::write(
                    LogKind::Event,
                    &format!("tuner note not said, a window over the tuner: {text:?}"),
                );
            } else {
                w.announce(Announcement::TunerNote, text, Priority::Urgent);
            }
        });
    }
}

impl MainWindow {
    /// Ctrl+T: the tuner's dialog, the tuner running until it closes. In the local tab the sound
    /// starts if it was stopped: the tuner hears the input only while the device runs. In a
    /// remote tab the host holds the sound.
    ///
    /// Nothing opens when the user does not let the sound start. macOS asks for the input as it
    /// opens, the dialog then already there: where it never has, it asks first.
    pub(super) fn open_tuner(&self) {
        // With a device to propose, it is applied first: the tuner has nothing to hear before.
        if self.current_instance().is_none() && self.sound_awaits_a_configuration() {
            self.configure_then_start();
            return;
        }
        // While macOS asks, no control of the window has the focus.
        let origin = self.origin();
        if self.tuner_starts_the_sound() {
            self.once_input_access_is_known(move |w| {
                // Another dialog opened while macOS asked: Ctrl+T was not meant for it.
                if w.modal_depth.get() == 0 {
                    w.open_tuner_once_asked(origin);
                }
            });
        } else {
            self.open_tuner_once_asked(origin);
        }
    }

    /// Whether the tuner opened now starts the sound: not in a remote tab, nor with no device.
    fn tuner_starts_the_sound(&self) -> bool {
        self.current_instance().is_none() && self.f5_opens_the_device()
    }

    /// `origin`: where the focus goes back as the dialog closes.
    fn open_tuner_once_asked(&self, origin: Origin) {
        let configuration = self.audio.borrow().clone();
        if self.tuner_starts_the_sound() && !self.may_start(&configuration) {
            return;
        }
        let remote = self.current_instance().is_some();
        let engine: Arc<dyn Contract> = if remote {
            match self.connection() {
                Some(engine) => engine,
                None => return,
            }
        } else {
            match self.engine() {
                Ok(engine) => engine,
                Err(error) => {
                    self.say(Say::EngineUnavailable(error));
                    self.refresh_menu();
                    return;
                }
            }
        };
        let settings = TunerSettings::read(&self.settings.borrow());
        if let Err(error) = engine.set_tuner(true, &settings) {
            app_log::write(LogKind::Error, &format!("tuner: {error}"));
            self.say(Say::Error(error));
            return;
        }
        app_log::write(
            LogKind::Event,
            if remote {
                "tuner on, remote"
            } else {
                "tuner on"
            },
        );
        if !remote && self.transport.borrow().state() == State::Stopped {
            self.toggle_sound();
        }
        let explained = self.shows_first(Once::TunerExplanation);
        if explained {
            app_log::write(LogKind::Event, "tuner explanation opens");
        }
        let host = Rc::new(WindowTuner {
            engine: engine.clone(),
            logged: RefCell::new(None),
            depth: self.modal_depth.get() + 1,
        });
        self.modal(|| tuner_dialog::show(&self.frame, settings, host, explained));
        let kept = TunerSettings::read(&self.settings.borrow());
        if let Err(error) = engine.set_tuner(false, &kept) {
            app_log::write(LogKind::Error, &format!("tuner: {error}"));
        }
        app_log::write(LogKind::Event, "tuner off");
        self.restore(origin);
    }
}
