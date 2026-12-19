//! The NAM numeric meter (Ctrl+L) and the audio status (Ctrl+I): measurements read on demand.
//!
//! The meter's calls to the local engine take its control lock, which the worker holds while it
//! publishes a chain: they are made only while the sound is open (Running or Muted), when the
//! worker has nothing to publish. Cancelling takes no lock and is made at any time. In the tab of
//! an instance, they go to the instance, whose sound is its host's.

use namplivi_core::meter::{self, Sound};

use super::*;

impl MainWindow {
    pub(super) fn origin(&self) -> Origin {
        if self.help_button.has_focus() {
            Origin::HelpButton
        } else if self.page().input_mode_has_focus() {
            Origin::InputMode
        } else {
            Origin::Chain
        }
    }

    pub(super) fn restore(&self, origin: Origin) {
        match origin {
            Origin::Chain => self.page().chain.tree.set_focus(),
            Origin::InputMode => match &self.page().input_mode {
                Some(choice) => choice.set_focus(),
                None => self.page().chain.tree.set_focus(),
            },
            Origin::HelpButton => self.help_button.set_focus(),
        }
    }

    /// The sound a measurement of `instance`, or of the local tab for `None`, listens to. An
    /// instance gone is played by no host.
    fn meter_sound(&self, instance: Option<&InstanceId>) -> Sound {
        match instance {
            None => Sound::Local(self.transport.borrow().state()),
            Some(instance) => Sound::Instance(
                self.remotes
                    .borrow()
                    .get(instance)
                    .map_or(Some(false), |worker| worker.remote().playing()),
            ),
        }
    }

    /// Ctrl+L: the meter's window, modeless, or the one already open brought forward.
    pub(super) fn open_meter(&self) {
        if let Some(view) = self.meter.borrow().as_ref() {
            view.window.bring_forward();
            return;
        }
        let origin = self.origin();
        let meter = Meter::new(self.meter_sound(self.current_instance().as_ref()).notice());
        let back = self.registry.get(CommandId::OpenNamMeter).chord;
        let window = MeterWindow::open(
            &self.frame,
            &meter.text(self.registry.platform()),
            back,
            |action| {
                crate::with_window(|w| w.meter_action(action));
            },
        );
        window.dialog.on_activate(|event| {
            if let WindowEventData::Activate(data) = &event {
                let active = data.is_active();
                crate::with_window(|w| {
                    w.meter_active.set(active);
                    w.gate.borrow_mut().focus_changed(w.now());
                });
            }
            event.skip(true);
        });
        *self.meter.borrow_mut() = Some(MeterView {
            window: window.clone(),
            meter,
            instance: None,
            origin,
            last_poll: 0,
        });
        window.show();
        self.render_meter();
    }

    pub(crate) fn meter_action(&self, action: Action) {
        match action {
            Action::Start => self.start_measurement(),
            Action::Cancel => {
                let cancelled = self
                    .meter
                    .borrow_mut()
                    .as_mut()
                    .and_then(|v| Some((v.meter.cancel()?, v.instance.clone())));
                self.cancel_measurement(cancelled);
                self.render_meter();
            }
            Action::Close => self.close_meter(true),
            Action::MainWindow => self.leave_meter(),
        }
    }

    /// Cancels the request of that identifier in the engine it was made to.
    fn cancel_measurement(&self, request: Option<(u64, Option<InstanceId>)>) {
        let Some((id, instance)) = request else {
            return;
        };
        if let Some(engine) = self.connection_of(instance.as_ref()) {
            app_log::write(LogKind::Event, &format!("meter cancel #{id}"));
            // Refused once another request replaced it: nothing to do.
            if let Err(engine::Failure::Error(error)) = engine.meter_cancel(id) {
                app_log::write(LogKind::Event, &format!("meter cancel: {error}"));
            }
        }
    }

    /// "Measure two seconds": a request for the selected block, on the chain the engine plays.
    fn start_measurement(&self) {
        let notice = self.try_start_measurement().err();
        if let Some(notice) = notice
            && let Some(view) = self.meter.borrow_mut().as_mut()
        {
            if let Notice::Failed(error) = &notice {
                app_log::write(LogKind::Error, &format!("meter: {error}"));
            }
            view.meter.notice(notice);
        }
        self.render_meter();
    }

    fn try_start_measurement(&self) -> Result<(), Notice> {
        if self
            .meter
            .borrow()
            .as_ref()
            .is_none_or(|v| v.meter.measuring().is_some())
        {
            return Ok(());
        }
        let (node, name, model) = {
            let session = self.session.borrow();
            let node = session
                .selected()
                .filter(|n| n.kind == namplivi_core::chain::NodeKind::Block)
                .ok_or(Notice::NoSelection)?;
            (node.id, node.name.clone(), node.model.clone())
        };
        let instance = self.current_instance();
        match self.meter_sound(instance.as_ref()).notice() {
            Notice::Ready => {}
            other => return Err(other),
        }
        let engine = self
            .connection_of(instance.as_ref())
            .ok_or(Notice::Stopped)?;
        let published = engine.parameter_poll().ok_or(Notice::Stale)?;
        // The engine of an instance, which has no device, never says it runs.
        let telemetry = match instance {
            Some(_) => engine.poll().ok_or(Notice::Stale)?,
            None => engine
                .poll()
                .filter(|t| t.running != 0)
                .ok_or(Notice::Stopped)?,
        };
        // The report is at the chain's rate, the counters at the device's or the host's.
        let rate = engine.rate().ok_or(Notice::Stale)?;
        if published.published_sequence == 0
            || published.applied_sequence != published.published_sequence
            || telemetry.applied_revision != published.structure_revision
        {
            return Err(Notice::Stale);
        }
        let id = engine
            .meter_start(
                &node.to_string(),
                published.structure_revision,
                published.published_sequence,
            )
            .map_err(|failure| match failure {
                engine::Failure::Cancelled => Notice::Stale,
                engine::Failure::Error(error) => Notice::Failed(error),
            })?;
        app_log::write(LogKind::Event, &format!("meter start #{id} {name}"));
        if let Some(view) = self.meter.borrow_mut().as_mut() {
            view.instance = instance;
            view.meter.begin(
                id,
                Context {
                    node,
                    name,
                    structure_revision: published.structure_revision,
                    parameter_sequence: published.published_sequence,
                    sample_rate: rate.chain_rate,
                    model_sha256: model.map(|m| m.sha256),
                },
            );
            view.last_poll = 0;
        }
        Ok(())
    }

    /// The main window activated from the meter, which stays open with its request. On its
    /// activation wxWidgets gives the focus back to the control the user left; if that one is
    /// gone, it goes where closing the meter would put it. `raise` alone leaves the meter active
    /// (measured): the frame is activated, not only brought up.
    fn leave_meter(&self) {
        let Some(origin) = self.meter.borrow().as_ref().map(|v| v.origin) else {
            return;
        };
        platform::activate(self.frame.get_handle());
        if !platform::focus_within(self.frame.get_handle()) {
            self.restore(origin);
        }
    }

    /// Closes the meter's window and cancels its request; the focus goes back where it was in
    /// the main window, unless the application is closing or a project is being opened.
    pub(super) fn close_meter(&self, restore: bool) {
        let Some(mut view) = self.meter.borrow_mut().take() else {
            return;
        };
        let id = view.meter.cancel();
        self.cancel_measurement(id.map(|id| (id, view.instance)));
        view.window.close();
        self.meter_active.set(false);
        if restore {
            self.restore(view.origin);
        }
    }

    /// On every pulse: a request the chain, the selection or its sound no longer matches is
    /// retired, the report read while it collects, and the window shown up to date.
    pub(super) fn pulse_meter(&self, now: u64) {
        let mut cancel = None;
        let mut completed = None;
        let instance;
        {
            let mut guard = self.meter.borrow_mut();
            let Some(view) = guard.as_mut() else { return };
            instance = view.instance.clone();
            let sound = self.meter_sound(view.instance.as_ref());
            if let Some(node) = view.meter.measured_node() {
                let change = sound.retires().or_else(|| {
                    (self.session.borrow().selection() != Some(node))
                        .then_some(meter::Change::Selection)
                });
                if let Some(change) = change {
                    app_log::write(LogKind::Event, &format!("meter retired: {change:?}"));
                    cancel = view.meter.retire(change);
                }
            }
            let engine = self.connection_of(view.instance.as_ref());
            if sound.notice() == Notice::Ready
                && cancel.is_none()
                && now.saturating_sub(view.last_poll) >= METER_POLL_MS
                && view.meter.to_poll().is_some()
                && let Some(engine) = engine
            {
                view.last_poll = now;
                match engine.meter_poll() {
                    Ok(report) => match view.meter.accept(report) {
                        Accepted::Completed(text) => completed = Some(text),
                        Accepted::Stale(id) => cancel = id,
                        Accepted::Ignored | Accepted::Updated => {}
                    },
                    Err(error) => {
                        app_log::write(LogKind::Error, &format!("meter: {error}"));
                        cancel = view.meter.fail(error);
                    }
                }
            }
        }
        self.cancel_measurement(cancel.map(|id| (id, instance)));
        if let Some(text) = completed {
            self.announce(Announcement::MeterComplete, &text, Priority::Ordinary);
        }
        self.render_meter();
    }

    fn render_meter(&self) {
        if let Some(view) = self.meter.borrow().as_ref() {
            let measuring = view.meter.measuring().is_some();
            view.window.present(
                &view.meter.text(crate::platform::current()),
                !measuring,
                measuring,
            );
        }
    }

    /// Ctrl+I: the engine's counters, read once, its rates, and the selected block's model; in a
    /// remote tab, what its instance reported last, and the host's names.
    pub(super) fn show_audio_status(&self) {
        let origin = self.origin();
        let status = self
            .connection()
            .and_then(|c| Some((c.poll()?, c.rate()?)))
            .map(|(t, rate)| AudioStatus {
                sounding: t.running != 0 && t.muted == 0,
                device_rate: rate.device_rate,
                chain_rate: rate.chain_rate,
                boundary_active: rate.boundary_active != 0,
                boundary_latency: rate.boundary_latency,
                total_latency: rate.total_latency,
                effective_frames: t.effective_frames,
                block_frames: t.block_frames,
                input_latency: t.input_latency,
                output_latency: t.output_latency,
                input_peak: t.input_peak,
                output_peak: t.output_peak,
                cpu_last: t.cpu_last,
                cpu_max: t.cpu_max,
                overloads: t.overloads,
                faults: t.faults,
                rt_allocations: t.rt_allocations,
                applied_revision: t.applied_revision,
            });
        let names = self.current_instance().map(|instance| {
            self.remotes
                .borrow()
                .get(&instance)
                .map(|worker| worker.remote().names())
                .unwrap_or_default()
        });
        let model = self
            .session
            .borrow()
            .selected()
            .and_then(|n| n.model.clone());
        let body = match names {
            Some(names) => meter::instance_status_text(status.as_ref(), &names, model.as_ref()),
            None => {
                // Said in the local tab only: a remote instance plays through its host. Applying
                // another configuration stops the device: the one open is the one configured.
                let audio = self.audio.borrow();
                let configured = audio.has_driver().then_some(&*audio);
                let system = crate::platform::current();
                let text =
                    meter::audio_status_text(status.as_ref(), configured, model.as_ref(), system);
                // The wait comes first: the counters below are the device's last ones.
                if self.transport.borrow().state() == State::Waiting {
                    format!("{}\n{text}", Say::Waiting.text(system))
                } else {
                    text
                }
            }
        };
        self.modal(|| {
            show_text(
                &self.frame,
                &t("Audio and model status"),
                &t("&Status text"),
                &body,
                &t("&Close"),
                TextHelp::Opens,
            )
        });
        self.restore(origin);
    }
}
