//! The NAM numeric meter (Ctrl+L) and the audio status (Ctrl+I): measurements read on demand,
//! never spoken continuously.
//!
//! [`Meter`] owns the one request of the meter window: which engine request it is, for which
//! block and which published chain, and what the window says about it. A request made stale by a
//! change of selection, chain or audio state is retired: its terminal result stays readable, with
//! the change that interrupted it, and never revives.

use crate::audio::{AudioConfiguration, Say, State};
use crate::chain::{Chain, Node, NodeId, same_name};
use crate::dialog_keys::{DialogKey, with_close_window};
use crate::model::ModelAsset;
use crate::output_level;
use crate::platform::Platform;
use crate::text::{fill, t};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeterState {
    Idle,
    Waiting,
    Measuring,
    Completed,
    Cancelled,
    Unavailable,
}

impl MeterState {
    pub fn from_code(code: u64) -> Option<MeterState> {
        use MeterState::*;
        [Idle, Waiting, Measuring, Completed, Cancelled, Unavailable]
            .get(usize::try_from(code).ok()?)
            .copied()
    }

    pub fn terminal(self) -> bool {
        matches!(
            self,
            MeterState::Completed | MeterState::Cancelled | MeterState::Unavailable
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeterReason {
    None,
    UserCancelled,
    Replaced,
    StructureChanged,
    ParametersChanged,
    Stopped,
    ConfigurationChanged,
    DeviceChanged,
    DeviceFault,
    NonFinite,
    ProcessingFault,
    InputUnavailable,
    FrameCounterOverflow,
}

impl MeterReason {
    pub fn from_code(code: u64) -> Option<MeterReason> {
        use MeterReason::*;
        [
            None,
            UserCancelled,
            Replaced,
            StructureChanged,
            ParametersChanged,
            Stopped,
            ConfigurationChanged,
            DeviceChanged,
            DeviceFault,
            NonFinite,
            ProcessingFault,
            InputUnavailable,
            FrameCounterOverflow,
        ]
        .get(usize::try_from(code).ok()?)
        .copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    None,
    Offline,
    /// The plugin's engine, in its host.
    Host,
    Asio,
    /// The application's engine on macOS, which the engine reports as it reports ASIO.
    CoreAudio,
}

impl SourceKind {
    pub fn from_code(code: u64) -> Option<SourceKind> {
        [
            SourceKind::None,
            SourceKind::Offline,
            SourceKind::Host,
            SourceKind::Asio,
        ]
        .get(usize::try_from(code).ok()?)
        .copied()
    }

    /// The source as `platform` has it: the engine's own device is Core Audio on macOS.
    pub fn on(self, platform: Platform) -> SourceKind {
        match (self, platform) {
            (SourceKind::Asio, Platform::Mac) => SourceKind::CoreAudio,
            (source, _) => source,
        }
    }
}

/// Where in the block the meter listens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    EngineInput,
    NamInput,
    BlockOutput,
}

impl Tap {
    pub fn from_code(code: u64) -> Option<Tap> {
        [Tap::EngineInput, Tap::NamInput, Tap::BlockOutput]
            .get(usize::try_from(code).ok()?)
            .copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    Available,
    Bypassed,
    ModelNotPrepared,
    InputUnavailable,
    NotObserved,
    Incomplete,
}

impl Availability {
    pub fn from_code(code: u64) -> Option<Availability> {
        use Availability::*;
        [
            Available,
            Bypassed,
            ModelNotPrepared,
            InputUnavailable,
            NotObserved,
            Incomplete,
        ]
        .get(usize::try_from(code).ok()?)
        .copied()
    }
}

/// One channel of a tap. Unpaired non-finite values were seen beyond the common complete-channel
/// prefix: they never count as samples.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub count: u64,
    pub peak: Option<f64>,
    pub rms: Option<f64>,
    pub full_scale_count: u64,
    pub non_finite_count: u64,
    pub unpaired_non_finite_count: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TapResult {
    pub tap: Tap,
    pub availability: Availability,
    pub channels: Vec<Channel>,
}

/// What `namplivi_nam_meter_poll` says, field for field.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub request_id: u64,
    pub state: MeterState,
    pub reason: MeterReason,
    pub configuration_revision: u64,
    pub structure_revision: u64,
    pub parameter_sequence: u64,
    pub source: SourceKind,
    pub node_id: Option<String>,
    pub model_sha256: Option<String>,
    pub sample_rate: Option<f64>,
    pub target_frames: u64,
    pub first_frame: Option<u64>,
    pub frames_observed: u64,
    pub taps: Vec<TapResult>,
}

/// `value` with at most `places` decimals, trailing zeros dropped when `trim`, and the decimal
/// separator of the interface's language.
fn number(value: f64, places: usize, trim: bool) -> String {
    let mut written = format!("{value:.places$}");
    if trim && written.contains('.') {
        written = written
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string();
    }
    if written == "-0" {
        written = "0".into();
    }
    match written.split_once('.') {
        Some((whole, fraction)) => fill(&t("{0}.{1}"), &[whole, fraction]),
        None => written,
    }
}

/// A level from `count` samples whose amplitude is `amplitude` (1 is full scale): unknown without
/// a usable sample, digital silence at zero, otherwise in dBFS.
pub fn level(count: u64, amplitude: Option<f64>) -> String {
    match amplitude {
        Some(value) if count > 0 && value.is_finite() && value >= 0.0 => {
            if value == 0.0 {
                t("Total silence")
            } else {
                format!("{} dBFS", number(20.0 * value.log10(), 1, true))
            }
        }
        _ => t("Not measured"),
    }
}

fn state_text(state: MeterState, block: &str) -> String {
    match state {
        MeterState::Idle => t("No measurement started."),
        MeterState::Waiting => t("The measurement is about to start."),
        MeterState::Measuring => t("Measurement in progress."),
        MeterState::Completed => done_text(block),
        MeterState::Cancelled => t("The measurement stopped before the end."),
        MeterState::Unavailable => t("Nothing could be measured."),
    }
}

/// The block is named: the levels stay readable once another one is selected.
fn done_text(block: &str) -> String {
    fill(&t("Measurement done: {0}."), &[block])
}

fn reason_text(reason: MeterReason) -> String {
    match reason {
        MeterReason::None => String::new(),
        MeterReason::UserCancelled => t("It was canceled."),
        MeterReason::Replaced => t("Another measurement replaced it."),
        MeterReason::StructureChanged => t("The chain changed."),
        MeterReason::ParametersChanged => t("A setting changed."),
        MeterReason::Stopped => t("The sound stopped."),
        MeterReason::ConfigurationChanged => t("Audio configuration changed."),
        MeterReason::DeviceChanged => t("The audio device changed its settings."),
        MeterReason::DeviceFault => t("The audio device had an error."),
        MeterReason::NonFinite => t("A calculation gave an impossible number."),
        MeterReason::ProcessingFault => t("The sound could not be calculated."),
        MeterReason::InputUnavailable => t("The audio input was missing."),
        MeterReason::FrameCounterOverflow => t("The sample counter limit was reached."),
    }
}

fn tap_text(tap: Tap) -> String {
    match tap {
        Tap::EngineInput => t("Input of Namplivi"),
        Tap::NamInput => t("Input of the model"),
        Tap::BlockOutput => t("Output of the block"),
    }
}

/// Why a tap has no level; empty for one that has.
fn availability_text(availability: Availability) -> String {
    match availability {
        Availability::Available => String::new(),
        Availability::Bypassed => t("The block or its lane is bypassed."),
        Availability::ModelNotPrepared => t("No model loaded."),
        Availability::InputUnavailable => t("No audio input."),
        Availability::NotObserved => t("Not measured."),
        Availability::Incomplete => t("Measured in part."),
    }
}

pub fn progress_help() -> String {
    t(
        "Measures the levels of the selected NAM block for five seconds. Press this button, then play.",
    )
}

/// What F1 says on the report: where it measures, under the names it gives them, and what the levels
/// mean.
pub fn report_help() -> String {
    let taps = [Tap::EngineInput, Tap::NamInput, Tap::BlockOutput].map(tap_text);
    let places = fill(
        // TRANSLATORS: {0}, {1} and {2} are the names the report gives the points: "Input of
        // Namplivi", "Input of the model" and "Output of the block".
        &t("The levels measured at three points: {0}, {1} and {2}."),
        &[&taps[0], &taps[1], &taps[2]],
    );
    let levels = t(
        "The peak is the highest level, RMS the average level. The closer the number is to 0 dBFS, the louder the sound.",
    );
    format!("{places} {levels}")
}

/// What the window is for, and the chord of `platform` that closes it, if it has one.
pub fn window_help(platform: Platform) -> String {
    with_close_window(
        t(
            "Compares the level before and after the model of the selected NAM block, to find where the sound becomes too quiet or too loud. You can keep using the chain while this window is open.",
        ),
        platform,
    )
}

/// The engine's report on the block named `block`, as the meter window reads it.
pub fn format(snapshot: &Snapshot, block: &str) -> String {
    let mut lines = vec![
        state_text(snapshot.state, block),
        reason_text(snapshot.reason),
    ];
    lines.extend(level_lines(snapshot));
    join(lines)
}

/// The levels of a final report, tap by tap; none while it still collects, nor when it stopped
/// before the first sample.
fn level_lines(snapshot: &Snapshot) -> Vec<String> {
    let mut lines = Vec::new();
    if !snapshot.state.terminal() {
        return lines;
    }
    if snapshot.state != MeterState::Completed {
        if snapshot.frames_observed == 0 {
            return lines;
        }
        lines.push(t(
            "The levels below only cover what was measured before it stopped.",
        ));
    }
    for tap in &snapshot.taps {
        let named = format!(
            "{}. {}",
            tap_text(tap.tap),
            availability_text(tap.availability)
        );
        lines.push(named.trim_end().to_string());
        if tap.channels.is_empty() && tap.availability == Availability::Available {
            lines.push(t("No level here."));
        }
        for (index, channel) in tap.channels.iter().enumerate() {
            let label = match (tap.channels.len(), index) {
                (1, _) => t("Mono channel"),
                (_, 0) => t("Left channel"),
                _ => t("Right channel"),
            };
            lines.push(fill(
                &t("{0}. Peak: {1}. RMS: {2}."),
                &[
                    &label,
                    &level(channel.count, channel.peak),
                    &level(channel.count, channel.rms),
                ],
            ));
        }
    }
    lines
}

fn join(lines: Vec<String>) -> String {
    lines
        .into_iter()
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// What the meter window says before, or instead of, a result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    Ready,
    Stopped,
    /// The device lost is awaited: starting or stopping the sound would end the wait.
    DeviceAwaited,
    /// In the tab of an instance its host does not play.
    HostStopped,
    Busy,
    Stale,
    NoSelection,
    Cancelled,
    Failed(String),
}

impl Notice {
    pub fn text(&self) -> String {
        match self {
            Notice::Ready => t("Choose Measure five seconds, then play."),
            Notice::Stopped => {
                t("Audio is stopped. Start it with F5, then choose Measure five seconds.")
            }
            Notice::DeviceAwaited => t(
                "The audio device is not responding. Check that it is connected and wait for the sound to come back, then choose Measure five seconds.",
            ),
            Notice::HostStopped => t(
                "Your music software is not playing this track. Start playback there, then choose Measure five seconds.",
            ),
            Notice::Busy => {
                t("The chain is loading. Wait a moment, then choose Measure five seconds.")
            }
            Notice::Stale => {
                t("The chain is not ready yet. Wait a moment, then choose Measure five seconds.")
            }
            Notice::NoSelection => t("Select a NAM block, then choose Measure five seconds."),
            Notice::Cancelled => t("Measurement canceled."),
            Notice::Failed(error) => fill(&t("The measurement failed: {0}"), &[error]),
        }
    }
}

/// The sound a measurement listens to: the application's own in the local tab, its host's in the
/// tab of an instance, where the application's own changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Local(State),
    /// Whether the host plays the instance; `None` while it cannot be told yet.
    Instance(Option<bool>),
}

impl Sound {
    /// What the meter says of it before any request: [`Notice::Ready`] when one can be made.
    pub fn notice(self) -> Notice {
        match self {
            Sound::Local(State::Running | State::Muted) | Sound::Instance(Some(true)) => {
                Notice::Ready
            }
            Sound::Local(State::Starting) => Notice::Busy,
            Sound::Local(State::Stopped | State::Stopping) => Notice::Stopped,
            Sound::Local(State::Waiting) => Notice::DeviceAwaited,
            Sound::Instance(Some(false)) => Notice::HostStopped,
            Sound::Instance(None) => Notice::Stale,
        }
    }

    /// Why it retires a request still collecting, if it does.
    pub fn retires(self) -> Option<Change> {
        match self {
            Sound::Local(State::Running | State::Muted) | Sound::Instance(Some(true) | None) => {
                None
            }
            Sound::Local(State::Starting) => Some(Change::Chain),
            Sound::Local(State::Stopped | State::Stopping | State::Waiting)
            | Sound::Instance(Some(false)) => Some(Change::Audio),
        }
    }
}

/// Why a request no longer describes what is playing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Selection,
    Chain,
    Audio,
}

impl Change {
    fn text(self) -> String {
        match self {
            Change::Selection => t("the selection changed"),
            Change::Chain => t("the chain or its settings changed"),
            Change::Audio => t("the sound stopped"),
        }
    }
}

/// What a request was made for: a block of the chain as the engine had it published.
#[derive(Clone, Debug, PartialEq)]
pub struct Context {
    pub node: NodeId,
    pub name: String,
    pub structure_revision: u64,
    pub parameter_sequence: u64,
    pub sample_rate: f64,
    pub model_sha256: Option<String>,
}

#[derive(Clone, Debug)]
struct Request {
    id: u64,
    context: Context,
    snapshot: Option<Snapshot>,
    retired: bool,
    historical: Option<Change>,
    cancel_sent: bool,
    completion_said: bool,
    read_failed: bool,
}

impl Request {
    fn terminal(&self) -> bool {
        self.snapshot.as_ref().is_some_and(|s| s.state.terminal())
    }

    /// Whether `snapshot` is the engine's report on this very request.
    fn matches(&self, snapshot: &Snapshot) -> bool {
        let context = &self.context;
        if snapshot.request_id != self.id
            || snapshot.request_id == 0
            || snapshot.node_id.as_deref() != Some(&context.node.to_string())
            || snapshot.structure_revision != context.structure_revision
            || snapshot.parameter_sequence != context.parameter_sequence
            || snapshot.configuration_revision == 0
            || snapshot.sample_rate != Some(context.sample_rate)
        {
            return false;
        }
        let nothing_prepared = snapshot.model_sha256.is_none()
            && snapshot.taps.iter().any(|tap| {
                tap.tap == Tap::NamInput
                    && matches!(
                        tap.availability,
                        Availability::Bypassed | Availability::ModelNotPrepared
                    )
            });
        nothing_prepared
            || snapshot
                .model_sha256
                .as_deref()
                .zip(context.model_sha256.as_deref())
                .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
    }
}

/// What a poll's report did to the meter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Accepted {
    /// Not for this request, or a late report the window no longer wants.
    Ignored,
    Updated,
    /// The measurement just completed: say this, once.
    Completed(String),
    /// The engine reports another request than this one: the window says so, and this
    /// request's engine side is to be cancelled, if it is given.
    Stale(Option<u64>),
}

/// The meter window's one request and what the window says.
#[derive(Clone, Debug)]
pub struct Meter {
    notice: Option<Notice>,
    request: Option<Request>,
}

impl Meter {
    pub fn new(notice: Notice) -> Meter {
        Meter {
            notice: Some(notice),
            request: None,
        }
    }

    pub fn notice(&mut self, notice: Notice) {
        self.notice = Some(notice);
    }

    /// The engine admitted request `id` for `context`: it replaces any earlier one.
    pub fn begin(&mut self, id: u64, context: Context) {
        self.notice = None;
        self.request = Some(Request {
            id,
            context,
            snapshot: None,
            retired: false,
            historical: None,
            cancel_sent: false,
            completion_said: false,
            read_failed: false,
        });
    }

    /// The request still collecting, which the user may cancel: none once it is retired or its
    /// result is final.
    pub fn measuring(&self) -> Option<u64> {
        self.request
            .as_ref()
            .filter(|r| !r.retired && !r.terminal())
            .map(|r| r.id)
    }

    /// The block the request collecting is for.
    pub fn measured_node(&self) -> Option<NodeId> {
        self.request
            .as_ref()
            .filter(|r| !r.retired && !r.terminal())
            .map(|r| r.context.node)
    }

    /// The request whose report is still to read, retired or not: until its result is final or a
    /// read of it fails.
    pub fn to_poll(&self) -> Option<u64> {
        self.request
            .as_ref()
            .filter(|r| !r.terminal() && !r.read_failed)
            .map(|r| r.id)
    }

    pub fn accept(&mut self, snapshot: Snapshot) -> Accepted {
        let Some(request) = self.request.as_mut() else {
            return Accepted::Ignored;
        };
        if request.terminal() {
            return Accepted::Ignored;
        }
        if !request.matches(&snapshot) {
            if request.retired {
                return Accepted::Ignored;
            }
            let cancel = self.retire_with(None);
            self.notice = Some(Notice::Stale);
            return Accepted::Stale(cancel);
        }
        // A retired request keeps a final report, never a late one still collecting.
        if request.retired && !snapshot.state.terminal() {
            return Accepted::Ignored;
        }
        let completed = snapshot.state == MeterState::Completed;
        request.snapshot = Some(snapshot);
        self.notice = None;
        if completed && !request.retired && !request.completion_said {
            request.completion_said = true;
            return Accepted::Completed(done_text(&request.context.name));
        }
        Accepted::Updated
    }

    /// The request no longer describes what plays, because of `change`: its final result stays
    /// readable, with that change when it came before the end. The engine request to cancel, if it
    /// still collects.
    pub fn retire(&mut self, change: Change) -> Option<u64> {
        self.retire_with(Some(change))
    }

    /// The user cancelled: the window says so and the request's state stays readable.
    pub fn cancel(&mut self) -> Option<u64> {
        self.measuring()?;
        self.notice = Some(Notice::Cancelled);
        self.retire_with(None)
    }

    /// The report could not be read: the window says why, and the request is not read again.
    pub fn fail(&mut self, error: String) -> Option<u64> {
        let cancel = self.retire_with(None);
        if let Some(request) = self.request.as_mut() {
            request.read_failed = true;
        }
        self.notice = Some(Notice::Failed(error));
        cancel
    }

    fn retire_with(&mut self, change: Option<Change>) -> Option<u64> {
        let request = self.request.as_mut()?;
        if request.retired && change.is_none() {
            return None;
        }
        request.retired = true;
        if change.is_some() {
            request.historical = change;
        }
        if request.cancel_sent || request.terminal() {
            return None;
        }
        request.cancel_sent = true;
        Some(request.id)
    }

    /// The window's text: what it says now, then the result if there is one.
    pub fn text(&self) -> String {
        let mut parts = Vec::new();
        if let Some(notice) = &self.notice {
            parts.push(notice.text());
        }
        if let Some(request) = &self.request {
            let snapshot = request
                .snapshot
                .as_ref()
                .filter(|s| !request.retired || s.state.terminal());
            // A report the change found complete is whole: nothing interrupted it.
            let interrupted = request
                .historical
                .filter(|_| snapshot.is_none_or(|s| s.state != MeterState::Completed));
            if let Some(change) = interrupted {
                parts.push(fill(
                    &t("The measurement stopped before the end: {0}."),
                    &[&change.text()],
                ));
                parts.extend(snapshot.map(level_lines).unwrap_or_default());
            } else {
                parts.extend(snapshot.map(|s| format(s, &request.context.name)));
            }
        }
        join(parts)
    }
}

/// What a block of the chain that plays takes of the time available, 1 being all of it.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockCost {
    /// The block's identifier.
    pub node: String,
    pub share: f64,
}

impl BlockCost {
    /// Reads an engine's list, `[{"id","share"}]`; empty when it gives none.
    pub fn listed(blocks: Option<&serde_json::Value>) -> Vec<BlockCost> {
        let read = |block: &serde_json::Value| {
            Some(BlockCost {
                node: block.get("id")?.as_str()?.to_string(),
                share: block.get("share")?.as_f64()?,
            })
        };
        blocks
            .and_then(serde_json::Value::as_array)
            .map(|blocks| blocks.iter().filter_map(read).collect())
            .unwrap_or_default()
    }
}

/// The name of `block`, followed by its lane's, then the section's, when another of `among` has that
/// name too.
pub(crate) fn told_apart(block: &Node, among: &[&Node], chain: &Chain) -> String {
    let mut name = block.name.clone();
    let shared = |other: &&&Node| same_name(&other.name, &block.name);
    if among.iter().filter(shared).count() > 1 {
        let mut inner = block.id;
        while let Some(parent) = chain.locate(inner).and_then(|place| place.parent) {
            let container = &chain.node(parent).expect("a parent in its chain").name;
            name = fill(&t("{0}, {1}"), &[&name, container]);
            inner = parent;
        }
    }
    name
}

/// Neither `node` nor a lane or section around it is bypassed.
fn plays(node: &Node, chain: &Chain) -> bool {
    let mut inner = node;
    loop {
        if inner.bypassed {
            return false;
        }
        match chain.locate(inner.id).and_then(|place| place.parent) {
            Some(parent) => inner = chain.node(parent).expect("a parent in its chain"),
            None => return true,
        }
    }
}

/// What a block of the chain costs, under the name the chain gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedCost {
    /// The block's identifier.
    pub node: String,
    pub name: String,
    /// Of the time available, 1 being all of it.
    pub share: f64,
}

/// `costs` by the names `chain` gives the blocks, the costliest first, those of one cost in the
/// chain's order. A name two of them have is followed by the lane's, then the section's. A block the
/// chain no longer has is left out: the engine may play its last moments. So is a block that does not
/// play, bypassed itself or by its lane or section: the list tells which block to remove when the
/// sound crackles, and a light active block also reads 0.0 %.
pub fn named_costs(costs: &[BlockCost], chain: &Chain) -> Vec<NamedCost> {
    let nodes = chain.nodes();
    let blocks: Vec<(&Node, f64)> = nodes
        .iter()
        .filter(|&&node| plays(node, chain))
        .filter_map(|&node| {
            let id = node.id.to_string();
            let cost = costs.iter().find(|cost| cost.node == id)?;
            Some((node, cost.share))
        })
        .collect();
    let among: Vec<&Node> = blocks.iter().map(|(block, _)| *block).collect();
    let mut named: Vec<NamedCost> = blocks
        .iter()
        .map(|(block, share)| NamedCost {
            node: block.id.to_string(),
            name: told_apart(block, &among, chain),
            share: *share,
        })
        .collect();
    named.sort_by(|a, b| b.share.total_cmp(&a.share));
    named
}

/// What the audio status says, as plain values: the engine's counters (`NampliviTelemetry`) and its
/// rates (`NampliviRateInfo`), whichever engine reports them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioStatus {
    pub device_rate: f64,
    pub chain_rate: f64,
    /// A resampling boundary stands between the device and the chain.
    pub boundary_active: bool,
    /// The boundary's delay as the engine measured it, in device samples.
    pub boundary_latency: u32,
    /// The delays of the boundary, of the block adapter and of the chain's blocks together, in device
    /// samples: what a plugin announces to its host, and the engine's part of the local total.
    pub total_latency: u32,
    pub effective_frames: u32,
    /// The driver's own, in device samples.
    pub input_latency: u32,
    pub output_latency: u32,
    /// The strongest since the status opened, `None` when the engine tells none.
    pub input_peak: Option<f64>,
    /// How far the output's peak is over its ceiling, before it, in decibels: negative under it, `None`
    /// when nothing was heard of the chain ([`output_level::OutputLevel::over`]).
    pub output_over: Option<f64>,
    pub cpu_last: f64,
    pub cpu_max: f64,
    /// What each block costs ([`named_costs`]), the costliest first.
    pub blocks: Vec<NamedCost>,
    pub overloads: u64,
    /// Every time the engine cut the sound: a fault of a block, or memory taken while it played.
    pub faults: u64,
    /// The device runs and the output is not muted.
    pub sounding: bool,
}

/// What the audio status keeps from one reading to the next while it is open.
#[derive(Clone, Debug, Default)]
pub struct StatusMemory {
    input_peak: Option<f64>,
    last: Option<AudioStatus>,
}

impl StatusMemory {
    /// The measurements to show. `heard` is the input's peak since the last reading. `read` is `None`
    /// when they could not be read, the engine writing them for example, or are no longer told, and
    /// `blocks` when the blocks' costs could not: the last ones stay.
    pub fn take(
        &mut self,
        heard: Option<f64>,
        read: Option<AudioStatus>,
        blocks: Option<Vec<NamedCost>>,
    ) -> Option<AudioStatus> {
        if let Some(heard) = heard {
            self.input_peak = Some(self.input_peak.map_or(heard, |peak| peak.max(heard)));
        }
        if let Some(read) = read {
            let blocks = blocks
                .or_else(|| self.last.take().map(|last| last.blocks))
                .unwrap_or_default();
            self.last = Some(AudioStatus { blocks, ..read });
        }
        let last = self.last.clone()?;
        Some(AudioStatus {
            input_peak: self.input_peak,
            ..last
        })
    }
}

fn peak(amplitude: f64) -> String {
    if amplitude.is_finite() && amplitude > 0.0 {
        format!("{} dBFS", number(20.0 * amplitude.log10(), 1, false))
    } else if amplitude == 0.0 {
        t("Total silence")
    } else {
        t("Unknown")
    }
}

fn milliseconds(samples: u32, rate: f64) -> f64 {
    if rate > 0.0 {
        f64::from(samples) * 1000.0 / rate
    } else {
        0.0
    }
}

fn percent(fraction: f64) -> String {
    format!("{} %", number(fraction * 100.0, 1, false))
}

/// Which information a line of the audio status gives: the line stays the same one while its text
/// changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineId {
    /// Whether an instance's measurements still come.
    Link,
    MusicSoftware,
    Track,
    State,
    Driver,
    InputDevice,
    OutputDevice,
    DeviceRate,
    ChainRate,
    Conversion,
    Period,
    Latency,
    InputPeak,
    OutputPeak,
    Load,
    Overloads,
    /// The cost of the block of that identifier.
    Block(String),
    Errors,
    Model,
    ModelRate,
}

/// One information of the audio status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusLine {
    pub id: LineId,
    pub text: String,
}

fn status_line(id: LineId, text: String) -> StatusLine {
    StatusLine { id, text }
}

/// The sound's state as the audio status says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundState {
    /// The device runs and the output is not muted.
    Sounding,
    Silent,
    /// The device lost is awaited: the counters are its last ones.
    DeviceAwaited,
}

fn state_line(state: SoundState, platform: Platform) -> StatusLine {
    let state = match state {
        SoundState::DeviceAwaited => {
            return status_line(LineId::State, Say::Waiting.text(platform));
        }
        SoundState::Sounding => t("running"),
        SoundState::Silent => t("muted or stopped"),
    };
    status_line(LineId::State, fill(&t("State: {0}."), &[&state]))
}

/// The devices configured: the ASIO driver on Windows, the input and output devices on macOS.
fn driver_lines(configured: &AudioConfiguration, platform: Platform) -> Vec<StatusLine> {
    match (platform, &configured.input_device) {
        (Platform::Windows, _) => vec![status_line(
            LineId::Driver,
            fill(&t("Driver: {0}, {1}."), &["ASIO", &configured.driver]),
        )],
        (Platform::Mac, None) => vec![status_line(
            LineId::Driver,
            fill(&t("Device: {0}."), &[&configured.driver]),
        )],
        (Platform::Mac, Some(input)) => vec![
            status_line(
                LineId::InputDevice,
                fill(&t("Input device: {0}."), &[input]),
            ),
            status_line(
                LineId::OutputDevice,
                fill(&t("Output device: {0}."), &[&configured.driver]),
            ),
        ],
    }
}

fn chain_rate_line(s: &AudioStatus) -> StatusLine {
    status_line(
        LineId::ChainRate,
        fill(
            &t("Chain sample rate: {0} Hz."),
            &[&number(s.chain_rate, 3, true)],
        ),
    )
}

fn boundary_line(s: &AudioStatus) -> StatusLine {
    let text = if s.boundary_active {
        fill(
            &t("Sample rate conversion: on. Delay added: {0} samples, {1} ms."),
            &[
                &s.boundary_latency.to_string(),
                &number(milliseconds(s.boundary_latency, s.device_rate), 2, true),
            ],
        )
    } else {
        t("Sample rate conversion: off.")
    };
    status_line(LineId::Conversion, text)
}

/// The driver's latencies and the engine's whole delay, all in device samples, summed: the block
/// adapter's own count is in chain samples and would mean another duration at another rate.
fn total_latency_line(s: &AudioStatus) -> StatusLine {
    let total = s.input_latency + s.output_latency + s.total_latency;
    status_line(
        LineId::Latency,
        fill(
            &t("Total latency: {0} ms, or {1} samples: input {2}, output {3}, Namplivi {4}."),
            &[
                &number(milliseconds(total, s.device_rate), 2, true),
                &total.to_string(),
                &s.input_latency.to_string(),
                &s.output_latency.to_string(),
                &s.total_latency.to_string(),
            ],
        ),
    )
}

/// The engine's peaks, load, blocks' costs and faults, wherever it runs.
fn engine_lines(s: &AudioStatus) -> Vec<StatusLine> {
    let mut lines = vec![
        status_line(
            LineId::InputPeak,
            fill(
                &t("Input peak: {0}."),
                &[&s.input_peak.map_or_else(|| t("Unknown"), peak)],
            ),
        ),
        status_line(
            LineId::OutputPeak,
            fill(
                &t("Output peak: {0}."),
                &[&s.output_over
                    .map_or_else(|| t("Unknown"), output_level::status_text)],
            ),
        ),
        status_line(
            LineId::Load,
            fill(
                &t("Computer load: {0}, at most {1}."),
                &[&percent(s.cpu_last), &percent(s.cpu_max)],
            ),
        ),
        status_line(
            LineId::Overloads,
            fill(&t("Times over 100%: {0}."), &[&s.overloads.to_string()]),
        ),
    ];
    lines.extend(s.blocks.iter().map(|block| {
        status_line(
            LineId::Block(block.node.clone()),
            fill(
                &t("Load of the block {0}: {1}."),
                &[&block.name, &percent(block.share)],
            ),
        )
    }));
    lines.push(status_line(
        LineId::Errors,
        fill(&t("Errors: {0}."), &[&s.faults.to_string()]),
    ));
    lines
}

fn model_lines(model: Option<&ModelAsset>) -> Vec<StatusLine> {
    let Some(model) = model else {
        return vec![status_line(
            LineId::Model,
            t("The selected block has no model."),
        )];
    };
    let rate = match model.assumed_sample_rate {
        Some(rate) => fill(
            &t("Sample rate unknown, model played at {0} Hz."),
            &[&rate.to_string()],
        ),
        None => t("Sample rate declared by the file."),
    };
    vec![
        status_line(
            LineId::Model,
            fill(&t("Selected model: {0}"), &[&model.path]),
        ),
        status_line(LineId::ModelRate, rate),
    ]
}

/// Ctrl+I: the sound's state, the devices configured, `None` when there is none, the audio counters,
/// `None` before the engine is loaded, then the selected block's model, in the words of `platform`.
/// The latency is a sum of what is reported, never a measured round trip.
pub fn audio_status_lines(
    state: SoundState,
    status: Option<&AudioStatus>,
    configured: Option<&AudioConfiguration>,
    model: Option<&ModelAsset>,
    platform: Platform,
) -> Vec<StatusLine> {
    let mut lines = match (status, configured) {
        (None, None) => vec![status_line(LineId::State, t("Audio not configured."))],
        _ => vec![state_line(state, platform)],
    };
    if let Some(configured) = configured {
        lines.extend(driver_lines(configured, platform));
    }
    if let Some(s) = status {
        lines.extend([
            status_line(
                LineId::DeviceRate,
                fill(
                    &t("Device sample rate: {0} Hz."),
                    &[&number(s.device_rate, 3, true)],
                ),
            ),
            chain_rate_line(s),
            boundary_line(s),
            status_line(
                LineId::Period,
                fill(
                    &t("Period: {0} samples."),
                    &[&s.effective_frames.to_string()],
                ),
            ),
            total_latency_line(s),
        ]);
        lines.extend(engine_lines(s));
    }
    lines.extend(model_lines(model));
    lines
}

/// What the host tells an instance of the plugin about itself, when it tells it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InstanceNames {
    pub host: Option<String>,
    pub track: Option<String>,
}

/// Whether an instance's measurements still come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstanceLink {
    Linked,
    /// The host has released the instance's audio, or not prepared it yet: it measures nothing.
    AudioStopped,
    Closed,
}

fn link_line(link: InstanceLink, measured: bool) -> StatusLine {
    let text = match (link, measured) {
        (InstanceLink::Linked, true) => t("The plugin is linked to Namplivi."),
        (InstanceLink::Linked, false) => t("The plugin has not sent its measurements yet."),
        (InstanceLink::AudioStopped, true) => {
            t("The audio of your music software is stopped. These are the last measurements.")
        }
        (InstanceLink::AudioStopped, false) => t("The audio of your music software is stopped."),
        (InstanceLink::Closed, true) => {
            t("The plugin is no longer linked to Namplivi. These are its last measurements.")
        }
        (InstanceLink::Closed, false) => t("The plugin is no longer linked to Namplivi."),
    };
    status_line(LineId::Link, text)
}

/// Ctrl+I in a remote tab: what the instance reports, said as the local status says it, without
/// what only a device has (its period, its own latencies, its running state: the plugin's engine
/// reports itself stopped while the host renders through it). The host gives the device's rate,
/// and the instance's whole delay is the one it announces to the host.
pub fn instance_status_lines(
    link: InstanceLink,
    status: Option<&AudioStatus>,
    names: &InstanceNames,
    model: Option<&ModelAsset>,
) -> Vec<StatusLine> {
    let mut lines = vec![link_line(link, status.is_some())];
    if let Some(host) = &names.host {
        lines.push(status_line(
            LineId::MusicSoftware,
            fill(&t("Music software: {0}."), &[host]),
        ));
    }
    if let Some(track) = &names.track {
        lines.push(status_line(
            LineId::Track,
            fill(&t("Track: {0}."), &[track]),
        ));
    }
    if let Some(s) = status {
        lines.extend([
            status_line(
                LineId::DeviceRate,
                fill(
                    &t("Music software sample rate: {0} Hz."),
                    &[&number(s.device_rate, 3, true)],
                ),
            ),
            chain_rate_line(s),
            boundary_line(s),
            status_line(
                LineId::Latency,
                fill(
                    &t("Plugin latency: {0} samples, {1} ms."),
                    &[
                        &s.total_latency.to_string(),
                        &number(milliseconds(s.total_latency, s.device_rate), 2, true),
                    ],
                ),
            ),
        ]);
        lines.extend(engine_lines(s));
    }
    lines.extend(model_lines(model));
    lines
}

/// The label of the audio status's list, which names it and tells how to copy it on `platform`.
pub fn status_list_label(platform: Platform) -> String {
    fill(
        // TRANSLATORS: {0} is a shortcut, as in "Ctrl+C".
        &t("&Status. {0} copies everything."),
        &[&DialogKey::Copy.written(platform)],
    )
}

/// What F1 says in the audio status.
pub fn status_help() -> String {
    t(
        "The values stay up to date. The line you are on only changes once you leave it. The input peak is the highest level since you opened this window.",
    )
}

/// What copying the list says, by whether the clipboard took it.
pub fn status_copied_text(copied: bool) -> String {
    if copied {
        t("List copied.")
    } else {
        t("The list could not be copied.")
    }
}

/// A change to make to the list shown, at a row counted from 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowChange {
    Insert(usize, String),
    Rewrite(usize, String),
    Remove(usize),
}

/// The audio status as its list shows it, kept in step with the measurements around the row the user
/// is on: that row keeps its text, even once its information is gone.
///
/// A row that appears or goes above the user's would give theirs another number, by which a screen
/// reader knows it: it waits until the user has gone to another row. The
/// blocks keep the order they appeared in: sorted again at each measurement, they would change places
/// under the user.
#[derive(Clone, Debug, Default)]
pub struct StatusList {
    shown: Vec<StatusLine>,
    latest: Vec<StatusLine>,
}

impl StatusList {
    /// Takes the latest lines. The changes to make, in order, none of which moves the row `selected`.
    pub fn update(&mut self, latest: Vec<StatusLine>, selected: Option<usize>) -> Vec<RowChange> {
        self.latest = latest;
        let (shown, changes, _) = self.merged(selected, false);
        self.shown = shown;
        changes
    }

    /// The user has gone to the row `selected`: every change still to make, the row left first of
    /// all, and the number to select their row by when rows appeared or went above it.
    pub fn moved(&mut self, selected: usize) -> (Vec<RowChange>, Option<usize>) {
        let (shown, changes, now) = self.merged(Some(selected), true);
        self.shown = shown;
        let above = changes.iter().any(|change| match change {
            RowChange::Insert(at, _) | RowChange::Remove(at) => Some(*at) < now.max(Some(selected)),
            RowChange::Rewrite(..) => false,
        });
        (changes, now.filter(|_| above))
    }

    /// The whole list, a line for each information, the row `selected` as the user reads it.
    pub fn text(&self, selected: Option<usize>) -> String {
        let (rows, ..) = self.merged(selected, true);
        let texts: Vec<String> = rows.into_iter().map(|row| row.text).collect();
        texts.join("\n")
    }

    /// The rows once in step with the latest lines, the changes that lead there, and where the row
    /// `selected` ends. `above`: whether it may move.
    fn merged(
        &self,
        mut selected: Option<usize>,
        above: bool,
    ) -> (Vec<StatusLine>, Vec<RowChange>, Option<usize>) {
        let mut rows = self.shown.clone();
        let mut changes = Vec::new();
        let is_latest = |row: &StatusLine| self.latest.iter().any(|line| line.id == row.id);
        for at in (0..rows.len()).rev() {
            let before = selected.is_some_and(|selected| at < selected);
            if is_latest(&rows[at]) || selected == Some(at) || (before && !above) {
                continue;
            }
            rows.remove(at);
            changes.push(RowChange::Remove(at));
            if before {
                selected = selected.map(|selected| selected - 1);
            }
        }
        // Where the next line goes if it is new: after the one before it.
        let mut next = 0;
        for line in &self.latest {
            if let Some(at) = rows.iter().position(|row| row.id == line.id) {
                if rows[at].text != line.text && selected != Some(at) {
                    rows[at].text.clone_from(&line.text);
                    changes.push(RowChange::Rewrite(at, line.text.clone()));
                }
                next = at + 1;
                continue;
            }
            // What replaces the information gone from the user's row comes under it.
            if selected == Some(next) && !is_latest(&rows[next]) {
                next += 1;
            }
            if selected.is_some_and(|selected| next <= selected) {
                if !above {
                    continue;
                }
                selected = selected.map(|selected| selected + 1);
            }
            rows.insert(next, line.clone());
            changes.push(RowChange::Insert(next, line.text.clone()));
            next += 1;
        }
        (rows, changes, selected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::NodeKind;
    use crate::text::with_locale;

    fn flexasio() -> AudioConfiguration {
        AudioConfiguration {
            driver: "FlexASIO".into(),
            ..AudioConfiguration::default()
        }
    }

    fn joined(lines: &[StatusLine]) -> String {
        let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
        texts.join("\n")
    }

    /// The local tab's lines, the sound running once there are counters.
    fn local_text(
        status: Option<&AudioStatus>,
        configured: Option<&AudioConfiguration>,
        model: Option<&ModelAsset>,
        platform: Platform,
    ) -> String {
        let state = match status {
            Some(_) => SoundState::Sounding,
            None => SoundState::Silent,
        };
        joined(&audio_status_lines(
            state, status, configured, model, platform,
        ))
    }

    fn instance_text(
        status: Option<&AudioStatus>,
        names: &InstanceNames,
        model: Option<&ModelAsset>,
    ) -> String {
        let link = InstanceLink::Linked;
        joined(&instance_status_lines(link, status, names, model))
    }

    #[test]
    fn on_the_mac_the_status_names_the_devices_and_never_a_driver() {
        let built_in = AudioConfiguration {
            driver: "MacBook Pro Speakers".into(),
            input_device: Some("MacBook Pro Microphone".into()),
            ..AudioConfiguration::default()
        };
        let text = with_locale("fr", || {
            local_text(
                Some(&status_at_48_khz()),
                Some(&built_in),
                None,
                Platform::Mac,
            )
        });
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines[1..3],
            [
                "Périphérique d’entrée : MacBook Pro Microphone.",
                "Périphérique de sortie : MacBook Pro Speakers."
            ]
        );
        assert_eq!(
            lines[7],
            "Latence totale : 4,67 ms, soit 224 échantillons : 64 à l’entrée, 96 à la sortie, 64 dans Namplivi."
        );
        let one = AudioConfiguration {
            input_device: None,
            ..built_in
        };
        let text = with_locale("fr", || local_text(None, Some(&one), None, Platform::Mac));
        assert_eq!(
            text.lines().nth(1),
            Some("Périphérique : MacBook Pro Speakers.")
        );
        // The meter's source, which only the log tells: the engine's device is Core Audio.
        assert_eq!(SourceKind::Asio.on(Platform::Mac), SourceKind::CoreAudio);
        assert_eq!(SourceKind::Asio.on(Platform::Windows), SourceKind::Asio);
        assert_eq!(SourceKind::Host.on(Platform::Mac), SourceKind::Host);
    }

    fn channel(count: u64, peak: f64, rms: f64) -> Channel {
        Channel {
            count,
            peak: (count > 0).then_some(peak),
            rms: (count > 0).then_some(rms),
            full_scale_count: 0,
            non_finite_count: 0,
            unpaired_non_finite_count: 0,
        }
    }

    fn context(node: NodeId) -> Context {
        Context {
            node,
            name: "amp".into(),
            structure_revision: 4,
            parameter_sequence: 1,
            sample_rate: 48_000.0,
            model_sha256: Some("ab".repeat(32)),
        }
    }

    fn snapshot(id: u64, node: NodeId, state: MeterState) -> Snapshot {
        Snapshot {
            request_id: id,
            state,
            reason: MeterReason::None,
            configuration_revision: 1,
            structure_revision: 4,
            parameter_sequence: 1,
            source: SourceKind::Asio,
            node_id: Some(node.to_string()),
            model_sha256: Some("AB".repeat(32)),
            sample_rate: Some(48_000.0),
            target_frames: 240_000,
            first_frame: Some(512),
            frames_observed: if state.terminal() { 240_000 } else { 100 },
            taps: vec![TapResult {
                tap: Tap::EngineInput,
                availability: Availability::Available,
                channels: vec![channel(240_000, 0.5, 0.25)],
            }],
        }
    }

    #[test]
    fn a_level_is_in_dbfs_with_the_languages_separator_silence_and_unknown_said_as_such() {
        with_locale("fr", || {
            assert_eq!(level(10, Some(0.3)), "-10,5 dBFS");
            assert_eq!(level(10, Some(0.5)), "-6 dBFS");
            assert_eq!(level(10, Some(1.0)), "0 dBFS");
            assert_eq!(level(10, Some(0.1)), "-20 dBFS");
            assert_eq!(level(10, Some(0.0)), "Silence total");
            assert_eq!(level(0, Some(0.5)), "Non mesuré");
            assert_eq!(level(10, None), "Non mesuré");
            assert_eq!(level(10, Some(f64::NAN)), "Non mesuré");
            assert_eq!(level(10, Some(-1.0)), "Non mesuré");
        });
        with_locale("en", || assert_eq!(level(10, Some(0.3)), "-10.5 dBFS"));
    }

    #[test]
    fn the_source_is_the_asio_driver_or_the_plugins_host() {
        assert_eq!(SourceKind::from_code(3), Some(SourceKind::Asio));
        // The plugin's engine measures what its host gives it.
        assert_eq!(SourceKind::from_code(2), Some(SourceKind::Host));
        assert_eq!(SourceKind::from_code(4), None);
    }

    #[test]
    fn a_completed_report_says_each_tap_and_channel_and_what_is_unknown() {
        let node = NodeId::new();
        let mut report = snapshot(3, node, MeterState::Completed);
        report.taps.push(TapResult {
            tap: Tap::NamInput,
            availability: Availability::ModelNotPrepared,
            channels: vec![],
        });
        report.taps.push(TapResult {
            tap: Tap::BlockOutput,
            availability: Availability::Available,
            channels: vec![channel(240_000, 0.0, 0.0), channel(0, 0.0, 0.0)],
        });
        let text = with_locale("fr", || format(&report, "amp"));
        let lines: Vec<&str> = text.split("\n\n").collect();
        assert_eq!(
            lines,
            [
                "Relevé terminé : amp.",
                "Entrée de Namplivi.",
                "Canal mono. Crête : -6 dBFS. RMS : -12 dBFS.",
                "Entrée du modèle. Aucun modèle chargé.",
                "Sortie du bloc.",
                "Canal gauche. Crête : Silence total. RMS : Silence total.",
                "Canal droit. Crête : Non mesuré. RMS : Non mesuré.",
            ]
        );
        // A tap without channels says so, unless its line already says why.
        report.taps[1].availability = Availability::Available;
        let text = with_locale("fr", || format(&report, "amp"));
        assert!(
            text.contains("Entrée du modèle.\n\nAucun niveau ici.\n\n"),
            "{text}"
        );
    }

    #[test]
    fn a_report_still_collecting_shows_no_value_and_a_partial_one_says_it_is_partial() {
        let node = NodeId::new();
        let text = with_locale("en", || {
            format(&snapshot(1, node, MeterState::Measuring), "amp")
        });
        assert_eq!(text, "Measurement in progress.");
        let mut cancelled = snapshot(1, node, MeterState::Cancelled);
        cancelled.reason = MeterReason::UserCancelled;
        let text = with_locale("en", || format(&cancelled, "amp"));
        assert!(
            text.starts_with(
                "The measurement stopped before the end.\n\nIt was canceled.\n\n\
                 The levels below only cover what was measured before it stopped.\n\n"
            ),
            "{text}"
        );
    }

    #[test]
    fn a_request_reports_its_completion_once_and_keeps_its_result() {
        let node = NodeId::new();
        let mut meter = Meter::new(Notice::Ready);
        meter.begin(7, context(node));
        assert_eq!(meter.measuring(), Some(7));
        assert_eq!(meter.measured_node(), Some(node));
        assert_eq!(
            meter.accept(snapshot(7, node, MeterState::Measuring)),
            Accepted::Updated
        );
        let said = with_locale("fr", || {
            meter.accept(snapshot(7, node, MeterState::Completed))
        });
        assert_eq!(said, Accepted::Completed("Relevé terminé : amp.".into()));
        assert_eq!(meter.measuring(), None);
        assert_eq!(meter.to_poll(), None);
        assert_eq!(
            meter.accept(snapshot(7, node, MeterState::Completed)),
            Accepted::Ignored
        );
        let text = with_locale("en", || meter.text());
        assert_eq!(
            text,
            "Measurement done: amp.\n\nInput of Namplivi.\n\nMono channel. Peak: -6 dBFS. RMS: -12 dBFS."
        );
    }

    #[test]
    fn a_report_of_another_request_or_chain_is_stale_and_cancels_this_one() {
        let node = NodeId::new();
        for mismatch in [
            Snapshot {
                request_id: 8,
                ..snapshot(7, node, MeterState::Measuring)
            },
            Snapshot {
                structure_revision: 5,
                ..snapshot(7, node, MeterState::Measuring)
            },
            Snapshot {
                model_sha256: Some("cd".repeat(32)),
                ..snapshot(7, node, MeterState::Measuring)
            },
            snapshot(7, NodeId::new(), MeterState::Measuring),
        ] {
            let mut meter = Meter::new(Notice::Ready);
            meter.begin(7, context(node));
            assert_eq!(meter.accept(mismatch), Accepted::Stale(Some(7)));
            assert_eq!(meter.measuring(), None);
            let text = with_locale("en", || meter.text());
            assert!(
                text.starts_with(
                    "The chain is not ready yet. Wait a moment, then choose Measure five seconds."
                ),
                "{text}"
            );
        }
    }

    #[test]
    fn a_retired_request_says_why_it_stopped_and_keeps_only_its_final_result() {
        let node = NodeId::new();
        let mut meter = Meter::new(Notice::Ready);
        meter.begin(7, context(node));
        meter.accept(snapshot(7, node, MeterState::Measuring));
        assert_eq!(meter.retire(Change::Selection), Some(7));
        // Cancelled once only.
        assert_eq!(meter.retire(Change::Chain), None);
        assert_eq!(meter.measuring(), None);
        assert_eq!(meter.to_poll(), Some(7));
        let text = with_locale("en", || meter.text());
        assert!(
            text.starts_with(
                "The measurement stopped before the end: the chain or its settings changed."
            ),
            "{text}"
        );
        assert!(!text.contains("Measurement in progress."), "{text}");
        // A late report still collecting is not taken; the final one is, with no announcement.
        assert_eq!(
            meter.accept(snapshot(7, node, MeterState::Measuring)),
            Accepted::Ignored
        );
        assert_eq!(
            meter.accept(snapshot(7, node, MeterState::Completed)),
            Accepted::Updated
        );
        let text = with_locale("en", || meter.text());
        assert!(text.starts_with("Measurement done: amp.\n\n"), "{text}");
        assert_eq!(meter.to_poll(), None);
    }

    #[test]
    fn a_request_the_audio_stop_retires_says_the_audio_changed() {
        let node = NodeId::new();
        let mut meter = Meter::new(Notice::Ready);
        meter.begin(7, context(node));
        meter.accept(snapshot(7, node, MeterState::Measuring));
        assert_eq!(meter.retire(Change::Audio), Some(7));
        let text = with_locale("en", || meter.text());
        assert!(
            text.starts_with("The measurement stopped before the end: the sound stopped."),
            "{text}"
        );
    }

    /// The local tab's answer in each state of the local sound; an instance's comes from its host
    /// alone, no state of the local sound being asked.
    #[test]
    fn a_measurement_needs_the_sound_of_the_engine_it_is_made_to() {
        let says = |sound: Sound| (sound.notice(), sound.retires());
        let cases = [
            (State::Running, Notice::Ready, None),
            (State::Muted, Notice::Ready, None),
            (State::Starting, Notice::Busy, Some(Change::Chain)),
            (State::Stopped, Notice::Stopped, Some(Change::Audio)),
            (State::Stopping, Notice::Stopped, Some(Change::Audio)),
            (State::Waiting, Notice::DeviceAwaited, Some(Change::Audio)),
        ];
        for (state, notice, change) in cases {
            assert_eq!(says(Sound::Local(state)), (notice, change), "{state:?}");
        }
        assert_eq!(says(Sound::Instance(Some(true))), (Notice::Ready, None));
        assert_eq!(
            says(Sound::Instance(Some(false))),
            (Notice::HostStopped, Some(Change::Audio))
        );
        assert_eq!(says(Sound::Instance(None)), (Notice::Stale, None));
    }

    #[test]
    fn cancelling_says_so_and_leaves_the_request_readable() {
        let node = NodeId::new();
        let mut meter = Meter::new(Notice::Ready);
        assert_eq!(meter.cancel(), None);
        meter.begin(7, context(node));
        assert_eq!(meter.cancel(), Some(7));
        assert_eq!(meter.cancel(), None);
        let mut cancelled = snapshot(7, node, MeterState::Cancelled);
        cancelled.reason = MeterReason::UserCancelled;
        assert_eq!(meter.accept(cancelled), Accepted::Updated);
        let text = with_locale("en", || meter.text());
        assert!(
            text.starts_with("The measurement stopped before the end."),
            "{text}"
        );
        assert!(
            !text.contains("The measurement stopped before the end: "),
            "{text}"
        );
    }

    #[test]
    fn a_report_that_cannot_be_read_says_why_and_is_not_read_again() {
        let node = NodeId::new();
        let mut meter = Meter::new(Notice::Ready);
        meter.begin(7, context(node));
        assert_eq!(
            meter.fail("Les réglages sont en train de changer.".into()),
            Some(7)
        );
        assert_eq!(meter.to_poll(), None);
        assert_eq!(meter.measuring(), None);
        let text = with_locale("fr", || meter.text());
        assert!(
            text.starts_with("Le relevé a échoué : Les réglages sont en train de changer."),
            "{text}"
        );
    }

    /// A device at 48 kHz: the chain's own rate, no resampling boundary.
    fn status_at_48_khz() -> AudioStatus {
        AudioStatus {
            device_rate: 48_000.0,
            chain_rate: 48_000.0,
            boundary_active: false,
            boundary_latency: 0,
            // At the chain's rate, the engine's whole delay is its block adapter's: one block.
            total_latency: 64,
            effective_frames: 128,
            input_latency: 64,
            output_latency: 96,
            input_peak: Some(0.5),
            output_over: Some(-2.4),
            cpu_last: 0.123,
            cpu_max: 0.5,
            blocks: Vec::new(),
            overloads: 2,
            faults: 0,
            sounding: true,
        }
    }

    #[test]
    fn the_audio_status_names_the_driver_and_sums_what_is_reported_into_one_latency() {
        let text = with_locale("fr", || {
            local_text(
                Some(&status_at_48_khz()),
                Some(&flexasio()),
                None,
                Platform::Windows,
            )
        });
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines,
            [
                "État : en marche.",
                "Pilote : ASIO, FlexASIO.",
                "Fréquence du périphérique : 48000 Hz.",
                "Fréquence de la chaîne : 48000 Hz.",
                "Conversion de fréquence : inactive.",
                "Période : 128 échantillons.",
                // 64 + 96 + 64 = 224 samples at 48000 Hz.
                "Latence totale : 4,67 ms, soit 224 échantillons : 64 à l’entrée, 96 à la sortie, 64 dans Namplivi.",
                "Crête à l’entrée : -6,0 dBFS.",
                "Crête à la sortie : 2,4 dB sous la saturation.",
                "Charge de l’ordinateur : 12,3 %, au plus haut 50,0 %.",
                "Dépassements de 100 % : 2.",
                "Erreurs : 0.",
                "Le bloc sélectionné n’a pas de modèle.",
            ]
        );
        let text = with_locale("en", || {
            local_text(
                Some(&status_at_48_khz()),
                Some(&flexasio()),
                None,
                Platform::Windows,
            )
        });
        assert_eq!(
            text.lines().nth(6),
            Some("Total latency: 4.67 ms, or 224 samples: input 64, output 96, Namplivi 64.")
        );
    }

    #[test]
    fn the_status_tells_the_output_before_its_ceiling_and_by_how_much_it_goes_over() {
        for (over, expected) in [
            (Some(-2.4), "Crête à la sortie : 2,4 dB sous la saturation."),
            (
                Some(6.8),
                "Crête à la sortie : 6,8 dB au-dessus de la saturation.",
            ),
            (None, "Crête à la sortie : Inconnu."),
        ] {
            let status = AudioStatus {
                output_over: over,
                ..status_at_48_khz()
            };
            with_locale("fr", || {
                for text in [
                    local_text(Some(&status), None, None, Platform::Windows),
                    instance_text(Some(&status), &InstanceNames::default(), None),
                ] {
                    assert!(text.lines().any(|line| line == expected), "{text}");
                }
            });
        }
    }

    #[test]
    fn each_block_s_cost_has_its_line_after_the_load_the_costliest_first() {
        use crate::chain::Processor;
        let chain = Chain::new(vec![
            Node::block_of(Processor::Gain, "Boost"),
            Node::section(
                "Amplis",
                vec![
                    Node::lane("Voie 1", vec![Node::block("Plexi")]),
                    Node::lane("Voie 2", vec![Node::block("Twin")]),
                ],
            ),
        ])
        .unwrap();
        let ids: Vec<String> = chain.nodes().iter().map(|n| n.id.to_string()).collect();
        // Boost, Amplis, Voie 1, Plexi, Voie 2, Twin; then a block the chain no longer has.
        let costs = BlockCost::listed(Some(&serde_json::json!([
            { "id": ids[0], "share": 0.0004 },
            { "id": ids[3], "share": 0.021 },
            { "id": ids[5], "share": 0.184 },
            { "id": "gone", "share": 0.5 },
        ])));
        let status = AudioStatus {
            blocks: named_costs(&costs, &chain),
            ..status_at_48_khz()
        };
        let expected = [
            "Charge de l’ordinateur : 12,3 %, au plus haut 50,0 %.",
            "Dépassements de 100 % : 2.",
            "Charge du bloc Twin : 18,4 %.",
            "Charge du bloc Plexi : 2,1 %.",
            "Charge du bloc Boost : 0,0 %.",
            "Erreurs : 0.",
        ];
        let (local, instance) = with_locale("fr", || {
            (
                local_text(Some(&status), None, None, Platform::Windows),
                instance_text(Some(&status), &InstanceNames::default(), None),
            )
        });
        for text in [local, instance] {
            let lines: Vec<&str> = text.lines().collect();
            let load = lines.iter().position(|l| *l == expected[0]).expect(&text);
            assert_eq!(lines[load..load + expected.len()], expected, "{text}");
        }
    }

    #[test]
    fn two_blocks_of_one_name_are_told_apart_by_their_lane() {
        let chain = Chain::new(vec![Node::section(
            "Amplis",
            vec![
                Node::lane("Voie 1", vec![Node::block("Ampli"), Node::block("Cab")]),
                Node::lane("Voie 2", vec![Node::block("Ampli")]),
            ],
        )])
        .unwrap();
        let costs: Vec<BlockCost> = chain
            .nodes()
            .iter()
            .map(|n| BlockCost {
                node: n.id.to_string(),
                share: 0.1,
            })
            .filter(|cost| {
                let node = chain
                    .nodes()
                    .into_iter()
                    .find(|n| n.id.to_string() == cost.node);
                node.is_some_and(|n| n.kind == NodeKind::Block)
            })
            .collect();
        let named = with_locale("fr", || named_costs(&costs, &chain));
        let names: Vec<&str> = named.iter().map(|cost| cost.name.as_str()).collect();
        assert_eq!(
            names,
            ["Ampli, Voie 1, Amplis", "Cab", "Ampli, Voie 2, Amplis"]
        );
    }

    fn bypassed(mut node: Node) -> Node {
        node.bypassed = true;
        node
    }

    /// A share for each block of `chain`, as the engine would report it.
    fn every_block_costs(chain: &Chain, share: f64) -> Vec<BlockCost> {
        chain
            .nodes()
            .iter()
            .filter(|n| n.kind == NodeKind::Block)
            .map(|n| BlockCost {
                node: n.id.to_string(),
                share,
            })
            .collect()
    }

    /// The block lines of the local tab's text and of an instance tab's.
    fn block_lines(blocks: Vec<NamedCost>) -> [Vec<String>; 2] {
        let status = AudioStatus {
            blocks,
            ..status_at_48_khz()
        };
        let (local, instance) = with_locale("fr", || {
            (
                local_text(Some(&status), None, None, Platform::Windows),
                instance_text(Some(&status), &InstanceNames::default(), None),
            )
        });
        [local, instance].map(|text| {
            text.lines()
                .filter(|l| l.starts_with("Charge du bloc"))
                .map(str::to_string)
                .collect()
        })
    }

    #[test]
    fn a_bypassed_block_or_one_in_a_bypassed_lane_or_section_has_no_line_until_reactivated() {
        let chain = Chain::new(vec![
            bypassed(Node::block("Fuzz")),
            Node::block("Boost"),
            Node::section(
                "Amplis",
                vec![
                    bypassed(Node::lane("Voie 1", vec![Node::block("Plexi")])),
                    Node::lane("Voie 2", vec![Node::block("Twin")]),
                ],
            ),
            bypassed(Node::section(
                "Échos",
                vec![Node::lane("Voie 1", vec![Node::block("Delay")])],
            )),
        ])
        .unwrap();
        let costs = every_block_costs(&chain, 0.1);
        let lines = |chain: &Chain| block_lines(with_locale("fr", || named_costs(&costs, chain)));
        for tab in lines(&chain) {
            assert_eq!(
                tab,
                [
                    "Charge du bloc Boost : 10,0 %.",
                    "Charge du bloc Twin : 10,0 %."
                ]
            );
        }
        let mut roots = chain.roots().to_vec();
        roots[0].bypassed = false;
        let reactivated = Chain::new(roots).unwrap();
        for tab in lines(&reactivated) {
            assert_eq!(
                tab,
                [
                    "Charge du bloc Fuzz : 10,0 %.",
                    "Charge du bloc Boost : 10,0 %.",
                    "Charge du bloc Twin : 10,0 %."
                ]
            );
        }
    }

    #[test]
    fn an_active_block_that_reads_zero_keeps_its_line() {
        let chain = Chain::new(vec![
            Node::block_of(crate::chain::Processor::Gain, "Boost"),
            bypassed(Node::block("Fuzz")),
        ])
        .unwrap();
        let costs = every_block_costs(&chain, 0.0004);
        for tab in block_lines(with_locale("fr", || named_costs(&costs, &chain))) {
            assert_eq!(tab, ["Charge du bloc Boost : 0,0 %."]);
        }
    }

    #[test]
    fn a_name_shared_with_a_bypassed_block_alone_is_not_followed_by_its_lane() {
        let chain = Chain::new(vec![Node::section(
            "Amplis",
            vec![
                Node::lane("Voie 1", vec![Node::block("Ampli")]),
                Node::lane("Voie 2", vec![bypassed(Node::block("Ampli"))]),
                Node::lane("Voie 3", vec![Node::block("Cab")]),
                bypassed(Node::lane("Voie 4", vec![Node::block("Cab")])),
            ],
        )])
        .unwrap();
        let costs = every_block_costs(&chain, 0.1);
        for tab in block_lines(with_locale("fr", || named_costs(&costs, &chain))) {
            assert_eq!(
                tab,
                [
                    "Charge du bloc Ampli : 10,0 %.",
                    "Charge du bloc Cab : 10,0 %."
                ]
            );
        }
    }

    #[test]
    fn a_chain_whose_blocks_are_all_bypassed_has_no_block_line_and_the_rest_unchanged() {
        let chain = Chain::new(vec![
            bypassed(Node::block("Boost")),
            Node::section(
                "Amplis",
                vec![bypassed(Node::lane("Voie 1", vec![Node::block("Plexi")]))],
            ),
        ])
        .unwrap();
        let costs = every_block_costs(&chain, 0.1);
        let silent = AudioStatus {
            blocks: with_locale("fr", || named_costs(&costs, &chain)),
            ..status_at_48_khz()
        };
        let without = AudioStatus {
            blocks: Vec::new(),
            ..status_at_48_khz()
        };
        with_locale("fr", || {
            assert_eq!(
                local_text(Some(&silent), None, None, Platform::Windows),
                local_text(Some(&without), None, None, Platform::Windows)
            );
            let names = InstanceNames::default();
            assert_eq!(
                instance_text(Some(&silent), &names, None),
                instance_text(Some(&without), &names, None)
            );
        });
        assert_eq!(
            block_lines(silent.blocks),
            [Vec::<String>::new(), Vec::new()]
        );
    }

    #[test]
    fn an_engine_that_tells_no_cost_gives_no_line() {
        assert_eq!(BlockCost::listed(None), []);
        assert_eq!(named_costs(&[], &Chain::empty()), []);
    }

    #[test]
    fn the_help_of_the_audio_status_says_the_driver_and_the_total_reported_latency() {
        let help = with_locale("fr", || {
            crate::text::command_help(
                crate::commands::CommandId::AudioStatus,
                crate::platform::Platform::Windows,
            )
        });
        assert_eq!(
            help,
            "Affiche la latence, les niveaux, la charge de l’ordinateur et les erreurs. Utile quand le son craque ou arrive en retard. Les valeurs restent à jour."
        );
        let mac = with_locale("fr", || {
            crate::text::command_help(
                crate::commands::CommandId::AudioStatus,
                crate::platform::Platform::Mac,
            )
        });
        assert_eq!(
            mac,
            "Affiche la latence, les niveaux, la charge de l’ordinateur et les erreurs. Utile quand le son craque ou arrive en retard. Les valeurs restent à jour."
        );
    }

    #[test]
    fn no_driver_configured_names_none_and_a_driver_is_named_before_the_engine_is_loaded() {
        let text = with_locale("fr", || {
            local_text(Some(&status_at_48_khz()), None, None, Platform::Windows)
        });
        assert!(!text.contains("Pilote"), "{text}");
        assert_eq!(
            text.lines().nth(1),
            Some("Fréquence du périphérique : 48000 Hz.")
        );
        // Before any device opened, the driver F5 opens.
        let text = with_locale("fr", || {
            local_text(None, Some(&flexasio()), None, Platform::Windows)
        });
        assert_eq!(
            text,
            "État : coupé ou arrêté.\nPilote : ASIO, FlexASIO.\nLe bloc sélectionné n’a pas de modèle."
        );
        let text = with_locale("fr", || local_text(None, None, None, Platform::Windows));
        assert_eq!(
            text,
            "Audio non configuré.\nLe bloc sélectionné n’a pas de modèle."
        );
    }

    #[test]
    fn at_44_1_khz_the_total_is_the_engines_delay_in_device_samples_never_the_adapters_in_chain_samples()
     {
        // The block adapter's 64 samples are the chain's, at 48 kHz; the engine counts its whole
        // delay, boundary and adapter, in device samples: 88 at 44.1 kHz.
        let status = AudioStatus {
            device_rate: 44_100.0,
            boundary_active: true,
            boundary_latency: 29,
            total_latency: 88,
            ..status_at_48_khz()
        };
        let text = with_locale("fr", || {
            local_text(Some(&status), Some(&flexasio()), None, Platform::Windows)
        });
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines[2..7],
            [
                "Fréquence du périphérique : 44100 Hz.",
                "Fréquence de la chaîne : 48000 Hz.",
                "Conversion de fréquence : active. Retard ajouté : 29 échantillons, 0,66 ms.",
                "Période : 128 échantillons.",
                // 64 + 96 + 88 = 248 samples at 44100 Hz.
                "Latence totale : 5,62 ms, soit 248 échantillons : 64 à l’entrée, 96 à la sortie, 88 dans Namplivi.",
            ]
        );
        let text = with_locale("en", || {
            local_text(Some(&status), Some(&flexasio()), None, Platform::Windows)
        });
        assert_eq!(
            text.lines().nth(4),
            Some("Sample rate conversion: on. Delay added: 29 samples, 0.66 ms.")
        );
    }

    #[test]
    fn an_instance_at_44_1_khz_says_its_host_its_rates_its_boundary_its_delay_and_its_load() {
        let status = AudioStatus {
            device_rate: 44_100.0,
            boundary_active: true,
            boundary_latency: 29,
            total_latency: 189,
            ..status_at_48_khz()
        };
        let names = InstanceNames {
            host: Some("REAPER".into()),
            track: Some("Guitare solo".into()),
        };
        let text = with_locale("fr", || instance_text(Some(&status), &names, None));
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines,
            [
                "Le plugin est relié à Namplivi.",
                "Logiciel de musique : REAPER.",
                "Piste : Guitare solo.",
                "Fréquence du logiciel de musique : 44100 Hz.",
                "Fréquence de la chaîne : 48000 Hz.",
                "Conversion de fréquence : active. Retard ajouté : 29 échantillons, 0,66 ms.",
                "Latence du plugin : 189 échantillons, 4,29 ms.",
                "Crête à l’entrée : -6,0 dBFS.",
                "Crête à la sortie : 2,4 dB sous la saturation.",
                "Charge de l’ordinateur : 12,3 %, au plus haut 50,0 %.",
                "Dépassements de 100 % : 2.",
                "Erreurs : 0.",
                "Le bloc sélectionné n’a pas de modèle.",
            ]
        );
    }

    #[test]
    fn an_instance_whose_host_names_nothing_says_only_what_it_reports() {
        let status = AudioStatus {
            total_latency: 160,
            ..status_at_48_khz()
        };
        let text = with_locale("en", || {
            instance_text(Some(&status), &InstanceNames::default(), None)
        });
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines[1..5],
            [
                "Music software sample rate: 48000 Hz.",
                "Chain sample rate: 48000 Hz.",
                "Sample rate conversion: off.",
                "Plugin latency: 160 samples, 3.33 ms.",
            ]
        );
        let text = with_locale("en", || {
            instance_text(None, &InstanceNames::default(), None)
        });
        assert_eq!(
            text,
            "The plugin has not sent its measurements yet.\nThe selected block has no model."
        );
    }

    #[test]
    fn a_device_awaited_is_the_state_and_an_input_peak_not_told_is_unknown() {
        let status = AudioStatus {
            input_peak: None,
            ..status_at_48_khz()
        };
        let lines = with_locale("en", || {
            audio_status_lines(
                SoundState::DeviceAwaited,
                Some(&status),
                Some(&flexasio()),
                None,
                Platform::Windows,
            )
        });
        assert_eq!(lines[0].id, LineId::State);
        assert_eq!(lines[0].text, "Waiting for the audio driver to come back.");
        let peak = lines.iter().find(|line| line.id == LineId::InputPeak);
        assert_eq!(peak.unwrap().text, "Input peak: Unknown.");
    }

    fn row(id: LineId, text: &str) -> StatusLine {
        status_line(id, text.into())
    }

    fn block(name: &str, load: u32) -> StatusLine {
        row(LineId::Block(name.into()), &format!("{name} {load}"))
    }

    /// A list box driven by the changes, as the window drives its own.
    #[derive(Default)]
    struct Shown(Vec<String>);

    impl Shown {
        fn apply(&mut self, changes: Vec<RowChange>) {
            for change in changes {
                match change {
                    RowChange::Insert(at, text) => self.0.insert(at, text),
                    RowChange::Rewrite(at, text) => self.0[at] = text,
                    RowChange::Remove(at) => {
                        self.0.remove(at);
                    }
                }
            }
        }
    }

    #[test]
    fn the_row_the_user_is_on_keeps_its_text_until_they_leave_it() {
        let lines = |load: &str| {
            vec![
                row(LineId::State, "State"),
                row(LineId::Load, load),
                row(LineId::Errors, "Errors"),
            ]
        };
        let (mut list, mut shown) = (StatusList::default(), Shown::default());
        shown.apply(list.update(lines("Load 1"), None));
        assert_eq!(shown.0, ["State", "Load 1", "Errors"]);
        // On the state, the load follows; on the load, it stays.
        shown.apply(list.update(lines("Load 2"), Some(0)));
        assert_eq!(shown.0[1], "Load 2");
        assert_eq!(list.update(lines("Load 3"), Some(1)), []);
        assert_eq!(list.update(lines("Load 4"), Some(1)), []);
        assert_eq!(list.text(Some(1)), "State\nLoad 2\nErrors");
        // Left, it says what it has to say now, before the next measurement.
        let rewritten = vec![RowChange::Rewrite(1, "Load 4".into())];
        assert_eq!(list.moved(2), (rewritten, None));
        assert_eq!(list.moved(2), (vec![], None));
    }

    #[test]
    fn a_line_that_appears_or_goes_leaves_the_user_on_the_same_information() {
        let lines = |blocks: &[StatusLine]| {
            let mut lines = vec![row(LineId::Load, "Load")];
            lines.extend_from_slice(blocks);
            lines.push(row(LineId::Errors, "Errors"));
            lines.push(row(LineId::Model, "Model"));
            lines
        };
        let (mut list, mut shown) = (StatusList::default(), Shown::default());
        shown.apply(list.update(lines(&[]), None));
        // On the errors, two blocks above them wait; all is copied with them.
        let both = [block("Twin", 9), block("Boost", 1)];
        assert_eq!(list.update(lines(&both), Some(1)), []);
        assert_eq!(list.text(Some(1)), "Load\nTwin 9\nBoost 1\nErrors\nModel");
        let (changes, selected) = list.moved(2);
        shown.apply(changes);
        assert_eq!(shown.0, ["Load", "Twin 9", "Boost 1", "Errors", "Model"]);
        assert_eq!(selected, Some(4), "on the model, where the user went");
        // On the load, above them, a block that goes goes at once.
        shown.apply(list.update(lines(&both[..1]), Some(0)));
        assert_eq!(shown.0, ["Load", "Twin 9", "Errors", "Model"]);
        // Gone while the user is on it, a block's line stays until they leave it.
        shown.apply(list.update(lines(&[]), Some(1)));
        assert_eq!(shown.0[1], "Twin 9");
        let (changes, selected) = list.moved(2);
        shown.apply(changes);
        assert_eq!(shown.0, ["Load", "Errors", "Model"]);
        assert_eq!(selected, Some(1));
    }

    #[test]
    fn a_reading_that_fails_or_no_longer_comes_keeps_the_last_measurements() {
        let twin = NamedCost {
            node: "twin".into(),
            name: "Twin".into(),
            share: 0.1,
        };
        let mut memory = StatusMemory::default();
        assert_eq!(memory.take(None, None, None), None);
        let first = memory.take(
            Some(0.5),
            Some(status_at_48_khz()),
            Some(vec![twin.clone()]),
        );
        let first = first.expect("measured");
        assert!(first.sounding);
        assert_eq!(first.blocks, [twin]);
        // The engine is writing its counters, then its blocks' costs.
        assert_eq!(memory.take(Some(0.1), None, None), Some(first.clone()));
        let read = memory.take(None, Some(status_at_48_khz()), None);
        assert_eq!(read, Some(first));
        let louder = memory.take(Some(0.9), None, None).expect("kept");
        assert_eq!(louder.input_peak, Some(0.9));
    }

    #[test]
    fn the_first_line_of_an_instance_says_whether_its_measurements_still_come() {
        let first = |link, status: Option<&AudioStatus>| {
            let names = InstanceNames::default();
            with_locale("fr", || {
                instance_status_lines(link, status, &names, None)[0].clone()
            })
        };
        let measured = status_at_48_khz();
        for (link, status, text) in [
            (
                InstanceLink::AudioStopped,
                None,
                "L’audio de votre logiciel de musique est arrêté.",
            ),
            (
                InstanceLink::AudioStopped,
                Some(&measured),
                "L’audio de votre logiciel de musique est arrêté. Ces mesures sont les dernières.",
            ),
            (
                InstanceLink::Closed,
                None,
                "Le plugin n’est plus relié à Namplivi.",
            ),
            (
                InstanceLink::Closed,
                Some(&measured),
                "Le plugin n’est plus relié à Namplivi. Ces mesures sont les dernières.",
            ),
        ] {
            assert_eq!(first(link, status), row(LineId::Link, text));
        }
    }

    #[test]
    fn the_blocks_keep_their_places_while_their_costs_cross() {
        let (mut list, mut shown) = (StatusList::default(), Shown::default());
        shown.apply(list.update(vec![block("Twin", 9), block("Boost", 1)], None));
        let crossed = vec![block("Boost", 12), block("Twin", 9)];
        shown.apply(list.update(crossed, None));
        assert_eq!(shown.0, ["Twin 9", "Boost 12"]);
    }

    #[test]
    fn the_list_says_how_to_copy_it_with_the_platform_s_key() {
        with_locale("en", || {
            assert_eq!(
                status_list_label(Platform::Windows),
                "&Status. Ctrl+C copies everything."
            );
            assert_eq!(
                status_list_label(Platform::Mac),
                "&Status. Command-C copies everything."
            );
        });
    }

    #[test]
    fn the_audio_status_before_any_engine_and_with_a_model() {
        let model = ModelAsset {
            path: "C:\\Modèles\\plexi.nam".into(),
            sha256: "ab".repeat(32),
            assumed_sample_rate: Some(44_100),
            submodel: None,
        };
        let text = with_locale("en", || {
            local_text(None, None, Some(&model), Platform::Windows)
        });
        assert_eq!(
            text,
            "Audio not configured.\nSelected model: C:\\Modèles\\plexi.nam\nSample rate unknown, model played at 44100 Hz."
        );
        let declared = ModelAsset {
            assumed_sample_rate: None,
            ..model
        };
        let text = with_locale("en", || {
            local_text(None, None, Some(&declared), Platform::Windows)
        });
        assert!(
            text.ends_with("\nSample rate declared by the file."),
            "{text}"
        );
    }
}
