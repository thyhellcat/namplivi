//! The remote branch of the engine contract: one instance of the plugin, reached through the
//! channel (`namplivi_core::channel`), and the listener the instances reach the
//! application through.
//!
//! Every call of [`Remote`] that asks the plugin blocks until it answers; [`Contract::features`],
//! [`Contract::poll`] and [`Contract::rate`] read what the plugin sent last and never block. The
//! plugin's own engine loads models while it answers a publication: the window publishes through
//! a [`RemoteWorker`], never on the UI thread.

use std::cell::Cell;
use std::collections::HashMap;
use std::io::Write;
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use namplivi_core::chain::{Chain, NodeId};
use namplivi_core::channel::{
    self, Admission, Discovery, Held, HeldChain, Hello, HostState, Message, kind,
};
use namplivi_core::levels::{HostGains, LaneLevel, Levels, gain};
use namplivi_core::loudness::{Uncorrected, played_models};
use namplivi_core::meter::{BlockCost, InstanceNames, Snapshot};
use namplivi_core::plan::{measurements_json, with_volume};
use namplivi_core::project::Project;
use namplivi_core::sound_settings::SoundSettings;
use namplivi_core::state_package::{self, InputMode};
use namplivi_core::tabs::InstanceId;
use namplivi_core::text::t;
use namplivi_core::tuner::{Heard, TunerSettings};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::contract::Contract;
use super::{
    Failure, LevelReader, Loudness, ParameterTelemetry, Pending, RateInfo, Telemetry,
    parameters_json, parse_meter,
};

/// How long a publication may take in the plugin: its engine loads every model of the chain.
const PUBLISH_LIMIT: Duration = Duration::from_secs(120);
/// How long any other request may take.
const REQUEST_LIMIT: Duration = Duration::from_secs(10);
/// How long a connection may take to send its first message.
const HELLO_LIMIT: Duration = Duration::from_secs(10);
/// How often the plugin sends its counters when nothing else makes it (`TelemetryPeriod` in
/// `plugin/link.cpp`): a host that plays has its instance process a buffer in that time.
const TELEMETRY_PERIOD: Duration = Duration::from_millis(250);

/// Whether the host plays the instance, read from the instance's counters: its engine, which has no
/// device, never says it runs.
#[derive(Default)]
struct Playing {
    /// The count of buffers at its last change, and when it came.
    last: Option<(u64, Instant)>,
    /// `None` until two telemetries can be compared.
    playing: Option<bool>,
}

impl Playing {
    /// A telemetry received at `now`: its count of buffers, `None` when it has none, and whether
    /// the host has prepared the instance. Two telemetries can come closer together than two
    /// buffers, one being sent before each reply: the count must stand still for a whole period
    /// before the host is said to have stopped.
    fn telemetry(&mut self, callbacks: Option<u64>, prepared: bool, now: Instant) {
        if !prepared {
            *self = Playing {
                last: None,
                playing: Some(false),
            };
            return;
        }
        let Some(callbacks) = callbacks else { return };
        match self.last {
            Some((last, _)) if last != callbacks => {
                self.last = Some((callbacks, now));
                self.playing = Some(true);
            }
            Some((_, since)) => {
                if now.saturating_duration_since(since) >= TELEMETRY_PERIOD {
                    self.playing = Some(false);
                }
            }
            None => self.last = Some((callbacks, now)),
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What an instance sends unasked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteEvent {
    /// "Edit in Namplivi" again, the instance already linked: its tab comes to the front.
    Edit(InstanceId),
    /// The connection closed: the instance is gone, or its host closed it.
    Closed(InstanceId),
    /// The host renamed the instance's track: its tab takes the new name.
    Renamed {
        instance: InstanceId,
        track: Option<String>,
        host: Option<String>,
    },
    /// The host gave the instance another chain. `link`: the [`Remote::link`] it came through, as an
    /// instance may link again before this is read.
    HostState {
        instance: InstanceId,
        link: u64,
        state: Box<HostState>,
    },
}

/// What an instance is told without a reply: of each, the last alone counts.
enum Told {
    Muted(bool),
    Sound(SoundSettings),
}

/// One linked instance of the plugin.
pub struct Remote {
    instance: InstanceId,
    link: u64,
    /// The count of the host's chain the tab shows ([`HostState::count`]), which each edit carries.
    host_states: AtomicU64,
    features: u32,
    /// The host's names, as the instance's first message gave them, the track's following the
    /// host's renames.
    names: Mutex<InstanceNames>,
    writer: Arc<Mutex<TcpStream>>,
    /// What the instance is told without a reply, written by a thread of its own: the UI thread,
    /// where the emergency mute runs, never waits for a publication's write.
    told: Sender<Told>,
    pending: Mutex<HashMap<u64, Sender<Value>>>,
    next: AtomicU64,
    telemetry: Mutex<Option<Telemetry>>,
    /// The instance's levels, the peaks held for each reader; `None`: it does not tell them.
    levels: Mutex<Option<[Levels; LevelReader::COUNT]>>,
    /// The level of each lane of the instance's chain, by its identifier, as it last told them.
    lanes: Mutex<HashMap<String, LaneLevel>>,
    /// The note each harmonizer of the instance's chain recognizes, by its identifier, as it last
    /// told them; -1 for none.
    harmonizer_notes: Mutex<HashMap<String, i32>>,
    /// What the instance's blocks cost; empty when it does not tell.
    block_costs: Mutex<Option<Vec<BlockCost>>>,
    rate: Mutex<Option<RateInfo>>,
    playing: Mutex<Playing>,
    /// The name the package gives the project, which the plugin's window shows.
    name: Mutex<String>,
    /// How the instance takes a stereo input: its packages carry it.
    input_mode: Mutex<InputMode>,
    /// The files of the packages the instance sent, by fingerprint: a chain made on another machine
    /// names paths this one may lack.
    files: Mutex<HashMap<String, Vec<u8>>>,
    /// The other files the instance was sent, by fingerprint: it has them, whatever becomes of them
    /// on the disk. Only those of the last package made and of the tab's own chain, as trying models
    /// one after the other would otherwise keep them all.
    sent: Mutex<HashMap<String, Vec<u8>>>,
    /// Where the models' measurements are, which the instance's engine is given; `None`: it
    /// measures them itself.
    loudness: Option<Loudness>,
    /// The blocks Normalized cannot correct, as the instance said them last.
    uncorrected: Mutex<Vec<Uncorrected>>,
    open: AtomicBool,
}

impl Remote {
    /// Takes over the connection of an admitted instance: a thread reads what it sends from now
    /// on, and `events` receives what it sends unasked.
    pub fn start(
        stream: TcpStream,
        hello: &Hello,
        name: &str,
        input_mode: InputMode,
        files: Vec<(String, Vec<u8>)>,
        loudness: Option<Loudness>,
        events: Sender<RemoteEvent>,
    ) -> std::io::Result<Arc<Remote>> {
        stream.set_read_timeout(None)?;
        let reader = stream.try_clone()?;
        let writer = Arc::new(Mutex::new(stream));
        let (told, telling) = mpsc::channel::<Told>();
        let teller = writer.clone();
        std::thread::Builder::new()
            .name("remote told".into())
            .spawn(move || {
                while let Ok(first) = telling.recv() {
                    let (mut muted, mut sound) = (None, None);
                    for one in std::iter::once(first).chain(telling.try_iter()) {
                        match one {
                            Told::Muted(now) => muted = Some(now),
                            Told::Sound(now) => sound = Some(now),
                        }
                    }
                    // No request waits for a reply: id 0 is never one of `ask`'s.
                    let messages = [
                        muted.map(|on| json!({ "type": kind::MUTE, "id": 0, "muted": on })),
                        sound.map(|settings| channel::sound_settings(&settings)),
                    ];
                    let sent = messages.into_iter().flatten().try_for_each(|body| {
                        channel::write(&mut *lock(&teller), &Message::new(body))
                    });
                    if sent.is_err() {
                        break;
                    }
                }
            })?;
        static LINKS: AtomicU64 = AtomicU64::new(0);
        let remote = Arc::new(Remote {
            instance: hello.instance.clone(),
            link: LINKS.fetch_add(1, Ordering::Relaxed),
            host_states: AtomicU64::new(0),
            features: hello.features,
            names: Mutex::new(InstanceNames {
                host: hello.host.clone(),
                track: hello.track.clone(),
            }),
            writer,
            told,
            pending: Mutex::new(HashMap::new()),
            next: AtomicU64::new(0),
            telemetry: Mutex::new(None),
            levels: Mutex::new(None),
            lanes: Mutex::default(),
            harmonizer_notes: Mutex::default(),
            block_costs: Mutex::new(None),
            rate: Mutex::new(None),
            playing: Mutex::new(Playing::default()),
            name: Mutex::new(name.to_string()),
            input_mode: Mutex::new(input_mode),
            files: Mutex::new(files.into_iter().collect()),
            sent: Mutex::new(HashMap::new()),
            loudness,
            uncorrected: Mutex::new(hello.uncorrected.clone()),
            open: AtomicBool::new(true),
        });
        let reading = remote.clone();
        std::thread::Builder::new()
            .name("remote".into())
            .spawn(move || reading.read(reader, &events))?;
        Ok(remote)
    }

    /// The host's name and the track's, when the host gives them.
    pub fn names(&self) -> InstanceNames {
        lock(&self.names).clone()
    }

    /// This connection's own number, which no other has.
    pub fn link(&self) -> u64 {
        self.link
    }

    /// The tab shows the chain of `count` ([`HostState::count`]): the edits made from now on are
    /// edits of that one, under `name`. `held` and `uncorrected` are that chain's, as the instance
    /// sent it. Called on the thread that makes the edits.
    pub fn follow_host(
        &self,
        count: u64,
        held: &HeldChain,
        name: &str,
        uncorrected: &[Uncorrected],
    ) {
        self.accept_edits_after(count);
        name.clone_into(&mut lock(&self.name));
        self.set_input_mode(held.input_mode);
        // Beside the former files: a block copied from the former chain may be pasted.
        lock(&self.files).extend(held.files.iter().cloned());
        *lock(&self.uncorrected) = uncorrected.to_vec();
    }

    /// The next edits replace the host's chain of `count`, whatever it is.
    pub fn accept_edits_after(&self, count: u64) {
        self.host_states.store(count, Ordering::Release);
    }

    fn host_states(&self) -> u64 {
        self.host_states.load(Ordering::Acquire)
    }

    /// An edit made now, on the host's chain the tab follows.
    fn job(&self, chain: Chain, own: &Chain, listened: bool, whole: bool) -> Job {
        Job {
            chain,
            own: own.clone(),
            listened,
            whole,
            host_states: self.host_states(),
        }
    }

    /// Whether the connection is still open.
    pub fn is_open(&self) -> bool {
        self.open.load(Ordering::Acquire)
    }

    /// Whether the host plays the instance; `None` while the link is too recent to tell.
    pub fn playing(&self) -> Option<bool> {
        lock(&self.playing).playing
    }

    /// The input mode the next packages carry.
    pub fn input_mode(&self) -> InputMode {
        *lock(&self.input_mode)
    }

    /// Changes the input mode the next packages carry; the plugin hears it at the next
    /// publication.
    pub fn set_input_mode(&self, mode: InputMode) {
        *lock(&self.input_mode) = mode;
    }

    /// Sets the emergency mute of the instance, without waiting: its output falls to zero at
    /// once, with no fade, or comes back.
    pub fn set_muted(&self, muted: bool) {
        let _ = self.told.send(Told::Muted(muted));
    }

    /// Gives the instance the machine's sound settings, without waiting.
    pub fn set_sound_settings(&self, settings: SoundSettings) {
        let _ = self.told.send(Told::Sound(settings));
    }

    /// Closes the connection: the plugin goes on playing what it has.
    pub fn close(&self) {
        let _ = lock(&self.writer).shutdown(Shutdown::Both);
    }

    fn read(&self, mut stream: TcpStream, events: &Sender<RemoteEvent>) {
        while let Ok(message) = channel::read(&mut stream) {
            match message.kind() {
                kind::REPLY => {
                    let id = message.body.get("id").and_then(Value::as_u64);
                    let waiting = id.and_then(|id| lock(&self.pending).remove(&id));
                    if let Some(waiting) = waiting {
                        let _ = waiting.send(message.body);
                    }
                }
                kind::TELEMETRY => {
                    let counters = message.body.get("telemetry").and_then(telemetry);
                    let rates = message.body.get("rate").and_then(rate);
                    lock(&self.playing).telemetry(
                        counters.map(|t| t.callbacks),
                        rates.is_some(),
                        Instant::now(),
                    );
                    *lock(&self.telemetry) = counters;
                    self.hold(message.body.get("levels").and_then(levels));
                    *lock(&self.lanes) = message.body.get("lanes").map(lanes).unwrap_or_default();
                    *lock(&self.harmonizer_notes) = message
                        .body
                        .get("harmonizerNotes")
                        .map(harmonizer_notes)
                        .unwrap_or_default();
                    // Null while the plugin's engine could not be read.
                    let costs = message.body.get("blockCosts").filter(|c| !c.is_null());
                    *lock(&self.block_costs) = costs.map(|costs| BlockCost::listed(Some(costs)));
                    *lock(&self.rate) = rates;
                    // A telemetry without the field says nothing of the track.
                    if let Some(track) = message.body.get("track") {
                        let track = track
                            .as_str()
                            .filter(|name| !name.trim().is_empty())
                            .map(str::to_string);
                        let renamed = {
                            let mut names = lock(&self.names);
                            let renamed = names.track != track;
                            names.track = track.clone();
                            renamed.then(|| names.host.clone())
                        };
                        if let Some(host) = renamed {
                            let _ = events.send(RemoteEvent::Renamed {
                                instance: self.instance.clone(),
                                track,
                                host,
                            });
                        }
                    }
                }
                kind::STATE => {
                    if let Some(state) = HostState::read(&message) {
                        let _ = events.send(RemoteEvent::HostState {
                            instance: self.instance.clone(),
                            link: self.link,
                            state: Box::new(state),
                        });
                    }
                }
                kind::EDIT => {
                    let _ = events.send(RemoteEvent::Edit(self.instance.clone()));
                }
                _ => {}
            }
        }
        self.open.store(false, Ordering::Release);
        // Whoever waits for a reply learns that none will come.
        lock(&self.pending).clear();
        let _ = events.send(RemoteEvent::Closed(self.instance.clone()));
    }

    /// The levels of one telemetry: its peaks are held until each reader has read them.
    fn hold(&self, newer: Option<Levels>) {
        let mut held = lock(&self.levels);
        *held = newer.map(|newer| match &*held {
            Some(held) => held.map(|levels| levels.then_from_the_host(&newer)),
            None => [newer; LevelReader::COUNT],
        });
    }

    /// Sends a request and waits at most `limit` for its reply.
    fn ask(&self, mut body: Value, attachment: Vec<u8>, limit: Duration) -> Result<Value, Failure> {
        if !self.is_open() {
            return Err(Failure::Error(closed()));
        }
        let id = self.next.fetch_add(1, Ordering::AcqRel) + 1;
        body["id"] = json!(id);
        let (sender, receiver) = mpsc::channel();
        lock(&self.pending).insert(id, sender);
        let sent = channel::write(&mut *lock(&self.writer), &Message { body, attachment });
        if let Err(error) = sent {
            lock(&self.pending).remove(&id);
            return Err(Failure::Error(error.to_string()));
        }
        let reply = receiver.recv_timeout(limit).map_err(|error| {
            lock(&self.pending).remove(&id);
            match error {
                mpsc::RecvTimeoutError::Timeout => {
                    Failure::Error(t("The plugin did not answer in time."))
                }
                mpsc::RecvTimeoutError::Disconnected => Failure::Error(closed()),
            }
        })?;
        if reply.get("ok").and_then(Value::as_bool) == Some(true) {
            return Ok(reply);
        }
        if reply.get("cancelled").and_then(Value::as_bool) == Some(true) {
            return Err(Failure::Cancelled);
        }
        let error = reply.get("error").and_then(Value::as_str).unwrap_or("");
        Err(Failure::Error(error.to_string()))
    }

    /// The content of fingerprint `sha256`, if the instance has it: a chain made on another machine
    /// names paths this one may lack.
    pub fn content(&self, sha256: &str) -> Option<Vec<u8>> {
        let key = sha256.to_ascii_lowercase();
        let brought = lock(&self.files).get(&key).cloned();
        brought.or_else(|| lock(&self.sent).get(&key).cloned())
    }

    /// The state package of `chain` for this instance. A file the instance has is sent again as
    /// it has it; the others are read from their paths. `own` is the tab's own chain, which `chain`
    /// is not while a browser tries a file: the files it names stay at hand for when it comes back.
    /// `listened`: `chain` is tried in place of `own`, which stays the document the host saves.
    fn package(&self, chain: &Chain, own: &Chain, listened: bool) -> Result<Vec<u8>, String> {
        let files = lock(&self.files);
        let mut sent = lock(&self.sent);
        let mut sending = HashMap::new();
        let mut read = |path: &str, sha256: &str| {
            let key = sha256.to_ascii_lowercase();
            if let Some(bytes) = files.get(&key) {
                return Ok(bytes.clone());
            }
            if let Some(bytes) = sent.get(&key) {
                sending.insert(key, bytes.clone());
                return Ok(bytes.clone());
            }
            let bytes = std::fs::read(path)?;
            // Another content is the instance's to refuse; kept, it would be sent again even
            // once the right file is back.
            if fingerprint(&bytes) == key {
                sending.insert(key, bytes.clone());
            }
            Ok(bytes)
        };
        let project = Project {
            chain: if listened { own } else { chain }.clone(),
        };
        let (folder, name, mode) = (Path::new(""), lock(&self.name).clone(), self.input_mode());
        let instance = &self.instance;
        let package = if listened {
            state_package::build_listened(&project, chain, folder, &name, instance, mode, &mut read)
        } else {
            state_package::build(&project, folder, &name, instance, mode, &mut read)
        }
        .map_err(|error| format!("{error:?}"))?;
        for node in own.nodes() {
            for (_, sha256) in state_package::assets(node) {
                let key = sha256.to_ascii_lowercase();
                if let Some(bytes) = sent.remove(&key) {
                    sending.entry(key).or_insert(bytes);
                }
            }
        }
        *sent = sending;
        Ok(package)
    }

    /// [`Contract::publish`] of a chain made under the host's chain of count `host_states`: cancelled
    /// when the host gave another since.
    fn publish_under(&self, job: &Job) -> Result<(), Failure> {
        let chain = &job.chain;
        let package = self.package(chain, &job.own, job.listened)?;
        let mut request = json!({ "type": kind::PUBLISH, "hostStates": job.host_states });
        if let Some(loudness) = &self.loudness {
            request["measured"] = measurements_json(chain, &|model| loudness.known(model));
        }
        let reply = self.ask(request, package, PUBLISH_LIMIT)?;
        *lock(&self.uncorrected) = Uncorrected::listed(reply.get("uncorrected"));
        Ok(())
    }

    /// [`Contract::update_parameters`], as [`Remote::publish_under`].
    fn update_parameters_under(&self, job: &Job) -> Result<bool, String> {
        let chain = &job.chain;
        let package = self.package(chain, &job.own, job.listened)?;
        let parameters: Value = serde_json::from_str(&with_volume(chain, &parameters_json(chain)))
            .expect("parameters are JSON");
        match self.ask(
            json!({ "type": kind::PARAMETERS, "hostStates": job.host_states, "parameters": parameters }),
            package,
            REQUEST_LIMIT,
        ) {
            Ok(reply) => {
                if let Some(nodes) = reply.get("uncorrected") {
                    *lock(&self.uncorrected) = Uncorrected::listed(Some(nodes));
                }
                Ok(reply.get("applied").and_then(Value::as_bool) == Some(true))
            }
            Err(Failure::Cancelled) => Ok(false),
            Err(Failure::Error(error)) => Err(error),
        }
    }
}

fn fingerprint(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn closed() -> String {
    t("The plugin is no longer linked to Namplivi.")
}

fn telemetry(value: &Value) -> Option<Telemetry> {
    let n = |key: &str| value.get(key).and_then(Value::as_u64);
    let small = |key: &str| n(key).and_then(|v| u32::try_from(v).ok());
    let real = |key: &str| value.get(key).and_then(Value::as_f64);
    Some(Telemetry {
        size: size_of::<Telemetry>() as u32,
        abi: 1,
        callbacks: n("callbacks")?,
        rendered_blocks: n("renderedBlocks")?,
        applied_revision: n("appliedRevision")?,
        faults: n("faults")?,
        overloads: n("overloads")?,
        rt_allocations: n("rtAllocations")?,
        sample_rate: real("sampleRate")?,
        cpu_last: real("cpuLast")?,
        cpu_max: real("cpuMax")?,
        input_peak: real("inputPeak")?,
        output_peak: real("outputPeak")?,
        effective_frames: small("effectiveFrames")?,
        block_frames: small("blockFrames")?,
        input_latency: small("inputLatency")?,
        output_latency: small("outputLatency")?,
        adapter_latency: small("adapterLatency")?,
        running: small("running")?,
        muted: small("muted")?,
        leaving: 0,
    })
}

fn lanes(value: &Value) -> HashMap<String, LaneLevel> {
    let lane = |lane: &Value| {
        let level = LaneLevel {
            energy: lane.get("energy")?.as_f64()?,
            frames: lane.get("frames")?.as_u64()?,
        };
        Some((lane.get("id")?.as_str()?.to_string(), level))
    };
    let lanes = value.as_array().into_iter().flatten();
    lanes.filter_map(lane).collect()
}

fn harmonizer_notes(value: &Value) -> HashMap<String, i32> {
    let note = |found: &Value| {
        let note = i32::try_from(found.get("note")?.as_i64()?).ok()?;
        Some((found.get("id")?.as_str()?.to_string(), note))
    };
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(note)
        .collect()
}

/// An instance's levels, its output's being what its host receives: the plugin's `outputPeak` is the
/// chain's own, ahead of the host's output volume.
fn levels(value: &Value) -> Option<Levels> {
    let count = |key: &str| value.get(key).and_then(Value::as_u64);
    let real = |key: &str| value.get(key).and_then(Value::as_f64);
    let host = HostGains {
        input: real("inputGainDb")?,
        output: real("outputVolumeDb")?,
    };
    Some(Levels {
        input_clipped: count("inputClipped")?,
        output_clipped: count("receivedClipped")?,
        input_peak: real("inputPeak")?,
        output_peak: real("outputPeak")? * gain(host.output),
        load_peak: real("loadPeak")?,
        busy_seconds: real("busySeconds")?,
        played_seconds: real("playedSeconds")?,
        host: Some(host),
    })
}

fn rate(value: &Value) -> Option<RateInfo> {
    let small = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
    };
    let real = |key: &str| value.get(key).and_then(Value::as_f64);
    Some(RateInfo {
        size: size_of::<RateInfo>() as u32,
        abi: 1,
        device_rate: real("deviceRate")?,
        chain_rate: real("chainRate")?,
        boundary_active: small("boundaryActive")?,
        boundary_latency: small("boundaryLatency")?,
        total_latency: small("totalLatency")?,
        reserved: 0,
    })
}

/// The remote branch of the contract.
impl Contract for Remote {
    /// The features of the plugin's engine, as its first message gave them.
    fn features(&self) -> u32 {
        self.features
    }

    /// Sends the package of `chain`; returns once the plugin has its plan compiled and given to
    /// its audio thread, which goes from the former one to it block by block, the sound never cut.
    fn publish(&self, chain: &Chain) -> Result<(), Failure> {
        self.publish_under(&self.job(chain.clone(), chain, false, true))
    }

    fn uncorrected(&self) -> Vec<Uncorrected> {
        lock(&self.uncorrected).clone()
    }

    /// Sends the values, and the package that holds them for the host's session.
    fn update_parameters(&self, chain: &Chain) -> Result<bool, String> {
        self.update_parameters_under(&self.job(chain.clone(), chain, false, false))
    }

    fn poll(&self) -> Option<Telemetry> {
        *lock(&self.telemetry)
    }

    fn levels(&self, reader: LevelReader) -> Option<Levels> {
        lock(&self.levels)
            .as_mut()
            .map(|held| held[reader.0].take())
    }

    fn lane_level(&self, lane: NodeId) -> Option<LaneLevel> {
        lock(&self.lanes).get(&lane.to_string()).copied()
    }

    fn harmonizer_note(&self, block: NodeId) -> Option<i32> {
        lock(&self.harmonizer_notes)
            .get(&block.to_string())
            .copied()
            .filter(|note| *note >= 0)
    }

    fn block_costs(&self) -> Option<Vec<BlockCost>> {
        lock(&self.block_costs).clone()
    }

    fn rate(&self) -> Option<RateInfo> {
        *lock(&self.rate)
    }

    fn parameter_poll(&self) -> Option<ParameterTelemetry> {
        let reply = self
            .ask(
                json!({ "type": kind::PARAMETER_POLL }),
                Vec::new(),
                REQUEST_LIMIT,
            )
            .ok()?;
        let t = reply.get("telemetry")?;
        let n = |key: &str| t.get(key).and_then(Value::as_u64);
        Some(ParameterTelemetry {
            size: size_of::<ParameterTelemetry>() as u32,
            abi: 1,
            structure_revision: n("structureRevision")?,
            published_sequence: n("publishedSequence")?,
            applied_sequence: n("appliedSequence")?,
            model_loads: n("modelLoads")?,
            plan_builds: n("planBuilds")?,
        })
    }

    fn meter_start(&self, node: &str, revision: u64, sequence: u64) -> Result<u64, Failure> {
        let reply = self.ask(
            json!({ "type": kind::METER_START, "node": node, "revision": revision, "sequence": sequence }),
            Vec::new(),
            REQUEST_LIMIT,
        )?;
        reply
            .get("requestId")
            .and_then(Value::as_u64)
            .ok_or_else(|| Failure::Error("meter: no request id".into()))
    }

    fn meter_cancel(&self, id: u64) -> Result<(), Failure> {
        self.ask(
            json!({ "type": kind::METER_CANCEL, "request": id }),
            Vec::new(),
            REQUEST_LIMIT,
        )
        .map(drop)
    }

    fn meter_poll(&self) -> Result<Snapshot, String> {
        let reply = self
            .ask(
                json!({ "type": kind::METER_POLL }),
                Vec::new(),
                REQUEST_LIMIT,
            )
            .map_err(|failure| match failure {
                Failure::Cancelled => "meter: cancelled".to_string(),
                Failure::Error(error) => error,
            })?;
        let report = reply.get("report").ok_or("meter: no report")?;
        parse_meter(&report.to_string())
    }

    fn set_tuner(&self, on: bool, settings: &TunerSettings) -> Result<(), String> {
        self.ask(
            channel::tuner_request(on, settings),
            Vec::new(),
            REQUEST_LIMIT,
        )
        .map(drop)
        .map_err(failure_text)
    }

    fn tuner_reading(&self) -> Result<Option<Heard>, String> {
        let reply = self
            .ask(
                json!({ "type": kind::TUNER_POLL }),
                Vec::new(),
                REQUEST_LIMIT,
            )
            .map_err(failure_text)?;
        channel::tuner_reading(&reply)
    }
}

/// A failure of a request that nothing cancels, in words.
fn failure_text(failure: Failure) -> String {
    match failure {
        Failure::Cancelled => "cancelled".to_string(),
        Failure::Error(error) => error,
    }
}

/// What reaches the application through its listener.
pub enum Incoming {
    /// An instance admitted, and its first message's package, empty when it has no state yet.
    /// `held`: what its welcome said.
    Instance {
        stream: TcpStream,
        hello: Hello,
        package: Vec<u8>,
        held: Held,
    },
    /// An instance of another protocol version, refused: the version it speaks.
    Refused { theirs: u32 },
    /// A second copy of the application asks this one to come to the front.
    Show,
    /// `namplivi.exe --quit` asks this copy to close: the connection waits for the answer.
    Quit(TcpStream),
}

/// The application's end of the channel: a port on the loopback address, written with a token in
/// the discovery file, which it removes when it goes.
pub struct Listener {
    path: PathBuf,
    discovery: Discovery,
    incoming: Receiver<Incoming>,
    /// Set when the listener goes: its thread then answers no one, though the port stays bound
    /// until the process ends.
    closed: Arc<AtomicBool>,
}

impl Listener {
    /// Listens, and writes the discovery file at `path`. `held` is called for each welcome, on a
    /// thread of the channel.
    pub fn start(
        path: &Path,
        held: impl Fn() -> Held + Send + Sync + 'static,
    ) -> std::io::Result<Listener> {
        let held = Arc::new(held);
        let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
        let discovery = Discovery {
            port: listener.local_addr()?.port(),
            token: token(),
            process: std::process::id(),
        };
        write_discovery(path, &discovery)?;
        let (sender, incoming) = mpsc::channel();
        let token = discovery.token.clone();
        let closed = Arc::new(AtomicBool::new(false));
        let gone = closed.clone();
        std::thread::Builder::new()
            .name("channel".into())
            .spawn(move || {
                for stream in listener.incoming() {
                    let Ok(stream) = stream else { continue };
                    if gone.load(Ordering::Acquire) {
                        continue;
                    }
                    let sender = sender.clone();
                    let token = token.clone();
                    let gone = gone.clone();
                    let held = held.clone();
                    // Its own thread: a connection slow to speak holds no other.
                    let _ = std::thread::Builder::new()
                        .name("channel connection".into())
                        .spawn(move || admit(stream, &token, &sender, &gone, &*held));
                }
            })?;
        Ok(Listener {
            path: path.to_path_buf(),
            discovery,
            incoming,
            closed,
        })
    }

    pub fn try_next(&self) -> Option<Incoming> {
        self.incoming.try_recv().ok()
    }

    pub fn port(&self) -> u16 {
        self.discovery.port
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::Release);
        // Only if it is still this run's: another copy may have taken the file over.
        let ours = std::fs::read(&self.path)
            .ok()
            .and_then(|bytes| Discovery::parse(&bytes))
            .is_some_and(|found| found == self.discovery);
        if ours {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

fn admit(
    mut stream: TcpStream,
    token: &str,
    sender: &Sender<Incoming>,
    closed: &AtomicBool,
    held: &dyn Fn() -> Held,
) {
    let _ = stream.set_nodelay(true);
    if stream.set_read_timeout(Some(HELLO_LIMIT)).is_err() {
        return;
    }
    let Ok(first) = channel::read(&mut stream) else {
        return;
    };
    if closed.load(Ordering::Acquire) {
        return;
    }
    let incoming = match channel::admit(&first, token) {
        Admission::Intruder => return,
        Admission::Show => {
            let _ = channel::write(&mut stream, &channel::welcome(&Held::default()));
            Incoming::Show
        }
        Admission::Quit => Incoming::Quit(stream),
        Admission::Refused { theirs } => {
            let _ = channel::write(&mut stream, &channel::refused());
            let _ = stream.shutdown(Shutdown::Both);
            Incoming::Refused { theirs }
        }
        Admission::Welcome(hello) => {
            let held = held();
            if channel::write(&mut stream, &channel::welcome(&held)).is_err() {
                return;
            }
            Incoming::Instance {
                stream,
                hello,
                package: first.attachment,
                held,
            }
        }
    };
    let _ = sender.send(incoming);
}

/// A token no other process can guess without reading the discovery file: 128 bits from the
/// randomly keyed hasher the standard library seeds from the system.
fn token() -> String {
    use std::hash::{BuildHasher, Hasher};
    (0..2)
        .map(|i: u64| {
            let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
            hasher.write_u64(i);
            format!("{:016x}", hasher.finish())
        })
        .collect()
}

/// Writes the discovery file through a temporary one, so that a plugin never reads half of it.
fn write_discovery(path: &Path, discovery: &Discovery) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let temporary = path.with_extension("tmp");
    std::fs::File::create(&temporary)?.write_all(&discovery.to_json())?;
    std::fs::rename(&temporary, path)
}

/// Asks the copy of the application the discovery file at `path` names to come to the front.
/// Whether one answered: this copy then has nothing to do.
pub fn ask_running_to_show(path: &Path) -> bool {
    let Some(found) = std::fs::read(path)
        .ok()
        .and_then(|bytes| Discovery::parse(&bytes))
    else {
        return false;
    };
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, found.port));
    let Ok(mut stream) = TcpStream::connect_timeout(&address, Duration::from_secs(1)) else {
        return false;
    };
    crate::platform::allow_foreground(found.process);
    let show = Message::new(json!({ "type": kind::SHOW, "token": found.token }));
    if stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .is_err()
        || channel::write(&mut stream, &show).is_err()
    {
        return false;
    }
    matches!(channel::read(&mut stream), Ok(answer) if answer.kind() == kind::WELCOME)
}

/// How long `--quit` waits for the running copy's process to end once its window has closed:
/// far above the moment its audio and its links take to stop.
const PROCESS_END_LIMIT: Duration = Duration::from_secs(30);

/// Asks the copy of the application the discovery file at `path` names to close as its own Quit
/// does, and gives the `QUIT_` code (`namplivi_core::launch`). The answer is awaited without a
/// limit: over unsaved changes, the copy asks its user first.
pub fn ask_running_to_quit(path: &Path) -> i32 {
    use namplivi_core::launch::{QUIT_A_DIALOG_IS_OPEN, QUIT_DONE, QUIT_FAILED, QUIT_KEPT};
    let Some(found) = std::fs::read(path)
        .ok()
        .and_then(|bytes| Discovery::parse(&bytes))
    else {
        return QUIT_DONE;
    };
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, found.port));
    // A discovery file nobody listens behind is a copy that ended without removing it.
    let Ok(mut stream) = TcpStream::connect_timeout(&address, Duration::from_secs(1)) else {
        return QUIT_DONE;
    };
    // The copy's question about unsaved changes comes in front of whoever asked.
    crate::platform::allow_foreground(found.process);
    let quit = Message::new(json!({ "type": kind::QUIT, "token": found.token }));
    if channel::write(&mut stream, &quit).is_err() {
        return QUIT_FAILED;
    }
    let ended = || {
        if crate::platform::wait_for_process_end(found.process, PROCESS_END_LIMIT) {
            QUIT_DONE
        } else {
            QUIT_FAILED
        }
    };
    match channel::read(&mut stream) {
        Ok(answer) if answer.kind() == kind::CLOSING => ended(),
        Ok(answer) if answer.kind() == kind::KEPT => QUIT_KEPT,
        Ok(answer) if answer.kind() == kind::DIALOG_OPEN => QUIT_A_DIALOG_IS_OPEN,
        Ok(_) => QUIT_FAILED,
        // The copy went without an answer: whether its process is gone says the rest.
        Err(_) => ended(),
    }
}

/// A remote tab's publications and parameter values, sent one at a time off the UI thread. A
/// change that comes while one is on its way waits, and only the latest is sent.
pub struct RemoteWorker {
    remote: Arc<Remote>,
    latest: Arc<Mutex<Option<Job>>>,
    wake: Sender<()>,
    /// The changes given that the instance has not answered yet.
    pending: Pending,
    refusals: Receiver<Refusal>,
    /// The instance linked or took a chain since [`RemoteWorker::take_published`] was last asked.
    published: Arc<AtomicBool>,
    /// The change still waiting is the last: the link closes once it is sent.
    finishing: Arc<AtomicBool>,
    /// The last change given is a chain listened to: the host keeps that one until it gets the tab's.
    listened: Cell<bool>,
}

/// A chain the plugin did not take.
#[derive(Clone, Debug, PartialEq)]
pub struct Refusal {
    /// In the plugin's words, or those of what kept the chain from reaching it.
    pub error: String,
    pub chain: Chain,
    /// A browser tried it: the tab's own chain was another.
    pub tried: bool,
}

#[derive(Debug)]
struct Job {
    chain: Chain,
    /// The tab's own chain: another than `chain` while a browser tries a file.
    own: Chain,
    /// `chain` is tried whole, in place of `own`, which the package keeps as its document.
    listened: bool,
    /// The whole chain goes; otherwise its parameter values alone.
    whole: bool,
    /// The count of the host's chain the edit was made under, read as it is made: the host may give
    /// another chain before the edit is sent.
    host_states: u64,
}

impl RemoteWorker {
    pub fn start(remote: Arc<Remote>) -> RemoteWorker {
        let latest: Arc<Mutex<Option<Job>>> = Arc::new(Mutex::new(None));
        let (wake, woken) = mpsc::channel::<()>();
        let (report, refusals) = mpsc::channel();
        let jobs = latest.clone();
        let working = remote.clone();
        let published = Arc::new(AtomicBool::new(true));
        let taken = published.clone();
        let finishing = Arc::new(AtomicBool::new(false));
        let last = finishing.clone();
        let pending = Pending::default();
        let answered = pending.clone();
        let _ = std::thread::Builder::new()
            .name("remote worker".into())
            .spawn(move || {
                for () in woken {
                    let _under_way = answered.take();
                    let Some(job) = lock(&jobs).take() else {
                        continue;
                    };
                    let refusal = |error| Refusal {
                        error,
                        chain: job.chain.clone(),
                        tried: job.chain != job.own,
                    };
                    let whole = job.whole
                        || match working.update_parameters_under(&job) {
                            Ok(true) => false,
                            // No plan takes them: the whole chain goes.
                            Ok(false) => true,
                            Err(error) => {
                                if report.send(refusal(error)).is_err() {
                                    break;
                                }
                                false
                            }
                        };
                    let result = if !whole {
                        Ok(())
                    } else if measured(&working, &job.chain, &jobs, &last) {
                        working
                            .publish_under(&job)
                            .inspect(|()| taken.store(true, Ordering::Release))
                    } else {
                        // The instance never got this chain: values meant for it go with the
                        // whole of theirs.
                        if let Some(newer) = lock(&jobs).as_mut() {
                            newer.whole = true;
                        }
                        Ok(())
                    };
                    if let Err(Failure::Error(error)) = result
                        && report.send(refusal(error)).is_err()
                    {
                        break;
                    }
                    if !working.is_open() {
                        break;
                    }
                }
                if last.load(Ordering::Acquire) {
                    working.close();
                }
            });
        RemoteWorker {
            remote,
            latest,
            wake,
            pending,
            refusals,
            published,
            finishing,
            listened: Cell::new(false),
        }
    }

    /// Ends the link once the change still waiting is sent, without waiting here.
    pub fn finish(self) {
        self.finishing.store(true, Ordering::Release);
    }

    /// Whether the instance linked, with the chain it has, or took one, since this was last asked.
    pub fn take_published(&self) -> bool {
        self.published.swap(false, Ordering::AcqRel)
    }

    pub fn remote(&self) -> &Arc<Remote> {
        &self.remote
    }

    /// The chain changed in what the plugin must load again. `own`: the tab's own chain, another
    /// than `chain` while a browser tries a file.
    pub fn publish(&self, chain: Chain, own: &Chain) {
        self.send(self.remote.job(chain, own, false, true));
    }

    /// `chain` is listened to in place of `own`, until the next change given: what the host saves
    /// meanwhile keeps `own`. `whole`: as [`RemoteWorker::publish`], otherwise as
    /// [`RemoteWorker::update_parameters`].
    pub fn listen(&self, chain: Chain, own: &Chain, whole: bool) {
        self.send(self.remote.job(chain, own, true, whole));
    }

    /// Whether the last change given is a chain listened to.
    pub fn listened(&self) -> bool {
        self.listened.get()
    }

    fn send(&self, mut job: Job) {
        self.listened.set(job.listened);
        let mut latest = lock(&self.latest);
        job.whole |= latest.as_ref().is_some_and(|waiting| waiting.whole);
        *latest = Some(job);
        drop(latest);
        self.pending.add();
        let _ = self.wake.send(());
    }

    /// Whether the instance has answered every change given so far.
    pub fn is_idle(&self) -> bool {
        self.pending.is_none()
    }

    /// Only parameter values changed. A publication still waiting carries them instead.
    pub fn update_parameters(&self, chain: Chain, own: &Chain) {
        self.send(self.remote.job(chain, own, false, false));
    }

    /// Drops the change still waiting, made on a chain the host replaced, and the failures not yet
    /// read of those before it, which it gives.
    pub fn forget_waiting(&self) -> Vec<Refusal> {
        *lock(&self.latest) = None;
        self.listened.set(false);
        self.refusals.try_iter().collect()
    }

    /// The next chain the plugin refused.
    pub fn try_refusal(&self) -> Option<Refusal> {
        self.refusals.try_recv().ok()
    }
}

/// Waits until the models `chain` plays are measured, the instance playing on meanwhile. `false` when a
/// newer job takes over. A link that is finishing does not wait for a measure.
fn measured(
    remote: &Remote,
    chain: &Chain,
    jobs: &Mutex<Option<Job>>,
    finishing: &AtomicBool,
) -> bool {
    let Some(loudness) = &remote.loudness else {
        return true;
    };
    let newer = || lock(jobs).is_some();
    // Given up without a newer job, the application closes or the instance is gone: the chain goes
    // as it is, and an instance still there measures it.
    let given_up = || newer() || !remote.is_open() || finishing.load(Ordering::Acquire);
    loudness.wait(&played_models(chain), given_up) || !newer()
}

impl Drop for RemoteWorker {
    fn drop(&mut self) {
        // Finishing, its thread closes the link.
        if !self.finishing.load(Ordering::Acquire) {
            self.remote.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Read};
    use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
    use std::sync::atomic::AtomicU32;

    use namplivi_core::chain::{Node, Processor};
    use namplivi_core::loudness::{FILE_NAME, Measurements, ModelKey};
    use namplivi_core::meter::SourceKind;
    use namplivi_core::parameters;
    use namplivi_core::preview::{Preview, Trial};
    use namplivi_core::session::Session;
    use namplivi_core::text::with_locale;

    use super::super::contract_suite::{Bench, block, contract_suite, fixture, rms, sine};
    use super::*;

    /// `plugin_tests --host`: the plugin's processor, driven by this process through its
    /// standard input and output as a host would drive it, linked to this process's listener.
    struct Host {
        child: Child,
        input: ChildStdin,
        output: BufReader<ChildStdout>,
    }

    impl Host {
        fn start(discovery: &Path) -> Option<Host> {
            let engine = crate::engine_dll::engine_or_skip()?;
            // Beside the engine it was built with; another checkout's may predate `--host`.
            let tests = crate::engine_dll::beside_engine_or_skip(
                &engine,
                &format!("plugin_tests{}", std::env::consts::EXE_SUFFIX),
            )?;
            let mut child = Command::new(&tests)
                .arg("--host")
                .arg(discovery)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap_or_else(|e| panic!("{}: {e}", tests.display()));
            let input = child.stdin.take().unwrap();
            let output = BufReader::new(child.stdout.take().unwrap());
            Some(Host {
                child,
                input,
                output,
            })
        }

        fn line(&mut self) -> String {
            let mut line = String::new();
            self.output.read_line(&mut line).unwrap();
            line.trim_end().to_string()
        }

        fn command(&mut self, command: &str) -> String {
            writeln!(self.input, "{command}").unwrap();
            self.line()
        }

        /// The plugin's window: its state line and its errors.
        fn window(&mut self) -> (String, String) {
            writeln!(self.input, "status").unwrap();
            (self.line(), self.line())
        }

        /// Gives the plugin back a state of its host's session: whether it takes it.
        fn restore(&mut self, state: &[u8]) -> bool {
            writeln!(self.input, "restore {}", state.len()).unwrap();
            self.input.write_all(state).unwrap();
            self.input.flush().unwrap();
            self.line() == "ok"
        }

        /// The state the plugin gives its host to save.
        fn save(&mut self) -> Vec<u8> {
            let mut state = vec![0u8; self.command("save").parse().unwrap()];
            self.output.read_exact(&mut state).unwrap();
            state
        }

        fn render(&mut self, input: &[f32]) -> Vec<f32> {
            writeln!(self.input, "render {}", input.len()).unwrap();
            let bytes: Vec<u8> = input.iter().flat_map(|s| s.to_le_bytes()).collect();
            self.input.write_all(&bytes).unwrap();
            self.input.flush().unwrap();
            let mut output = vec![0u8; bytes.len()];
            self.output.read_exact(&mut output).unwrap();
            output
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect()
        }
    }

    impl Drop for Host {
        fn drop(&mut self) {
            let _ = writeln!(self.input, "quit");
            let deadline = Instant::now() + Duration::from_secs(10);
            while Instant::now() < deadline {
                if let Ok(Some(_)) = self.child.try_wait() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let _ = self.child.kill();
        }
    }

    fn wait<T>(what: &str, mut ready: impl FnMut() -> Option<T>) -> T {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(value) = ready() {
                return value;
            }
            assert!(Instant::now() < deadline, "{what}: not within 20 s");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The remote branch: the plugin in its own process, linked to this process's listener as
    /// to the application's, the audio driven through the host's pipes.
    struct RemoteBench {
        host: Mutex<Host>,
        listener: Listener,
        remote: Arc<Remote>,
        events: Receiver<RemoteEvent>,
    }

    static BENCHES: AtomicU32 = AtomicU32::new(0);

    fn link(host: &mut Host, listener: &Listener) -> Incoming {
        assert_eq!(host.command("edit"), "ok");
        wait("the plugin's first message", || listener.try_next())
    }

    fn remote_bench() -> Option<RemoteBench> {
        remote_bench_muted(false)
    }

    /// A bench whose instance linked while the emergency mute held, or not.
    fn remote_bench_muted(muted: bool) -> Option<RemoteBench> {
        remote_bench_with(muted, None)
    }

    /// The same, its models measured by `loudness` when there is one.
    fn remote_bench_with(muted: bool, loudness: Option<Loudness>) -> Option<RemoteBench> {
        let folder = std::env::temp_dir().join(format!(
            "namplivi-remote-{}-{}",
            std::process::id(),
            BENCHES.fetch_add(1, Ordering::Relaxed)
        ));
        let discovery = folder.join("channel.json");
        let listener = Listener::start(&discovery, move || Held {
            muted,
            ..Held::default()
        })
        .unwrap();
        let mut host = Host::start(&discovery)?;
        let Incoming::Instance {
            stream,
            hello,
            package,
            held: welcomed,
        } = link(&mut host, &listener)
        else {
            panic!("the plugin was not admitted")
        };
        assert!(package.is_empty(), "a new instance has no state");
        assert_eq!(welcomed.muted, muted, "what the welcome said of the mute");
        let (events, received) = mpsc::channel();
        let remote = Remote::start(
            stream,
            &hello,
            "essai",
            InputMode::Average,
            Vec::new(),
            loudness,
            events,
        )
        .unwrap();
        wait("the window says the link", || {
            (host.window().0 == "Aucune chaîne chargée. Relié à Namplivi.").then_some(())
        });
        Some(RemoteBench {
            host: Mutex::new(host),
            listener,
            remote,
            events: received,
        })
    }

    impl Bench for RemoteBench {
        /// plugin_tests makes its instances in French.
        fn language(&self) -> &'static str {
            "fr"
        }

        fn contract(&self) -> &dyn Contract {
            &*self.remote
        }

        fn let_in(&self) {}

        fn render(&self, input: &[f32]) -> Vec<f32> {
            lock(&self.host).render(input)
        }

        fn set_sound_settings(&self, settings: SoundSettings) {
            self.remote.set_sound_settings(settings);
        }

        fn meter_source(&self) -> SourceKind {
            SourceKind::Host
        }

        fn version(&self) -> u32 {
            channel::PROTOCOL
        }

        fn link_speaking(&self, version: u32) -> Result<(), String> {
            let mut host = lock(&self.host);
            self.remote.close();
            // Closed, the link leaves the state line: it ends with the project alone.
            wait("the window says the link closed", || {
                let state = host.window().0;
                (!state.ends_with("Relié à Namplivi.") && !state.ends_with("Connexion à Namplivi…"))
                    .then_some(())
            });
            assert_eq!(host.command(&format!("protocol {version}")), "ok");
            let Incoming::Refused { theirs } = link(&mut host, &self.listener) else {
                panic!("a plugin of protocol {version} was admitted")
            };
            assert_eq!(theirs, version);
            let said = with_locale("en", || channel::refusal_text(theirs));
            // With no error the Errors field is hidden, its text empty.
            let (state, errors) = wait("the window says the refusal", || {
                let window = host.window();
                (!window.1.is_empty()).then_some(window)
            });
            assert!(
                !state.contains("reliée") && !state.contains("Connexion"),
                "a refused link leaves the state line: {state}"
            );
            assert_eq!(
                errors,
                "Cette application Namplivi est plus ancienne que le plugin. Mettez Namplivi à jour.",
                "the plugin's window"
            );
            Err(said)
        }
    }

    /// The instance's telemetry, once it says the emergency mute is `on` or not.
    fn wait_muted(bench: &RemoteBench, on: bool) {
        wait("the instance's telemetry says the mute", || {
            bench
                .remote
                .poll()
                .filter(|t| (t.muted != 0) == on)
                .map(drop)
        });
    }

    /// An instance linked under the emergency mute starts cut, before any request: the chain
    /// it is then given plays exactly silent. Lifted, its signal comes back; set again, the output
    /// falls to zero at once.
    #[test]
    fn a_linked_instance_follows_the_emergency_mute_from_its_link_on() {
        let Some(bench) = remote_bench_muted(true) else {
            return;
        };
        let input = sine(8192);
        bench.remote.publish(&Chain::empty()).unwrap();
        wait_muted(&bench, true);
        let cut = bench.render(&input);
        assert!(
            cut.iter().all(|&s| s == 0.0),
            "linked under the mute: silent"
        );

        bench.remote.set_muted(false);
        wait_muted(&bench, false);
        let back = bench.render(&input);
        let level = rms(&back[4096..]);
        // The empty chain passes the sine as it is.
        let expected = rms(&input[4096..]);
        assert!(
            (level - expected).abs() < 0.01 * expected,
            "back: {level} for {expected}"
        );

        bench.remote.set_muted(true);
        wait_muted(&bench, true);
        let cut = bench.render(&input);
        assert!(cut.iter().all(|&s| s == 0.0), "cut again: silent");
    }

    #[test]
    fn an_instance_whose_link_ended_says_so_in_the_sessions_language() {
        let Some(bench) = remote_bench() else {
            return;
        };
        bench.remote.close();
        with_locale("fr", || {
            let Err(Failure::Error(error)) = bench.remote.publish(&Chain::empty()) else {
                panic!("the link has ended")
            };
            assert_eq!(error, "Le plugin n’est plus relié à Namplivi.");
        });
    }

    /// The plugin's own counters tell whether its host plays it, in a process that has no audio:
    /// each buffer rendered counts, and a host that renders nothing more is told within a few
    /// telemetries.
    #[test]
    fn an_instance_plays_while_its_host_renders_and_no_longer_once_it_stops() {
        let Some(bench) = remote_bench() else {
            return;
        };
        bench.remote.publish(&Chain::empty()).unwrap();
        wait("the host that renders nothing", || {
            (bench.remote.playing() == Some(false)).then_some(())
        });
        let input = sine(512);
        wait("the host that renders", || {
            bench.render(&input);
            (bench.remote.playing() == Some(true)).then_some(())
        });
        assert_eq!(
            bench.remote.poll().map(|t| t.running),
            Some(0),
            "the engine itself never says it runs"
        );
        wait("the host stopped", || {
            (bench.remote.playing() == Some(false)).then_some(())
        });
    }

    /// Replies bring telemetries closer together than the host's buffers: a count unchanged for
    /// less than a period is no stop.
    #[test]
    fn a_count_of_buffers_stands_still_a_whole_period_before_the_host_is_said_stopped() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut playing = Playing::default();
        playing.telemetry(Some(10), true, at(0));
        assert_eq!(playing.playing, None, "one telemetry tells nothing");
        playing.telemetry(Some(11), true, at(1));
        assert_eq!(playing.playing, Some(true));
        playing.telemetry(Some(11), true, at(2));
        playing.telemetry(None, true, at(400));
        playing.telemetry(Some(11), true, at(250));
        assert_eq!(playing.playing, Some(true));
        playing.telemetry(Some(11), true, at(251));
        assert_eq!(playing.playing, Some(false));
        playing.telemetry(Some(12), true, at(300));
        assert_eq!(playing.playing, Some(true));
        playing.telemetry(Some(13), false, at(301));
        assert_eq!(playing.playing, Some(false), "not prepared by its host");
    }

    /// A data folder whose measurements are `lines`.
    fn loudness(name: &str, lines: &str) -> Option<Loudness> {
        let engine = crate::engine_dll::engine_or_skip()?;
        let folder = std::env::temp_dir().join(format!(
            "namplivi-remote-loudness-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join(FILE_NAME);
        std::fs::write(&path, format!("namplivi-loudness 1\n{lines}")).unwrap();
        let (known, unread) = Measurements::open(Some(path));
        assert_eq!(unread, None);
        Some(Loudness::new(Ok(engine), known))
    }

    fn normalized(mut amp: Node) -> Node {
        let mode = parameters::find(&amp, parameters::OUTPUT_MODE).unwrap();
        amp.parameters.set(mode, parameters::NORMALIZED);
        amp
    }

    fn a1() -> Node {
        block(
            &fixture("fir.nam").with_file_name("../amps/jcm800-clean.nam"),
            None,
        )
    }

    /// The instance corrects by the loudness the application stored, which no measurement gives
    /// here, and says why it cannot correct a model; its package holds nothing of either.
    #[test]
    fn an_instance_corrects_by_the_stored_loudness_and_gives_the_reason_when_it_cannot() {
        with_locale("fr", || {
            let amp = normalized(block(&fixture("fir.nam"), None));
            let model = amp.model.clone().unwrap();
            let id = amp.id.to_string();
            let Some(fresh) = loudness("reference", "") else {
                return;
            };
            assert!(fresh.wait(&[&model], || false));
            let reference = fresh.known(&model).unwrap().reference;
            let chain = Chain::new(vec![amp]).unwrap();
            let input = sine(8192);
            let play = |outcome: &str| {
                let stored = loudness(
                    "stored",
                    &format!("{} - {reference} {outcome}\n", model.sha256),
                )?;
                let bench = remote_bench_with(false, Some(stored))?;
                let remote = &bench.remote;
                remote.publish(&chain).unwrap();
                bench.render(&input);
                let level = rms(&bench.render(&input)[4096..]);
                let package = remote.package(&chain, &chain, false).unwrap();
                let plan = state_package::read(&package).unwrap().plan.to_string();
                assert!(!plan.contains("measured"), "{plan}");
                Some((level, remote.uncorrected()))
            };
            let Some((at_target, none)) = play("-18") else {
                return;
            };
            assert!(none.is_empty(), "{none:?}");
            let (raised, _) = play("-24").unwrap();
            let six = 10f64.powf(6.0 / 20.0);
            let ratio = raised / at_target;
            assert!((ratio - six).abs() < 0.01 * six, "6 dB more: {ratio}");
            let (raw, found) = play("silent").unwrap();
            assert!((raw / at_target - 1.0).abs() < 1e-4, "plays Raw");
            let [uncorrected] = &found[..] else {
                panic!("{found:?}")
            };
            assert_eq!(uncorrected.node, id);
            assert_eq!(uncorrected.model, ModelKey::of(&model));
            assert_eq!(
                uncorrected.reason,
                native_silent(),
                "in the instance's language"
            );
        });
    }

    /// The instance aligns a section by the inversion the application stored for the model, which no
    /// measurement gives here.
    #[test]
    fn an_instance_aligns_a_section_by_the_stored_alignment() {
        let amp = block(&fixture("half-scale.nam"), None);
        let model = amp.model.clone().unwrap();
        let Some(fresh) = loudness("alignment-method", "") else {
            return;
        };
        assert!(fresh.wait(&[&model], || false));
        let known = fresh.known(&model).unwrap();
        let method = known.alignment.unwrap().method;
        let lanes = vec![Node::lane("amp", vec![amp]), Node::lane("direct", vec![])];
        let chain = Chain::new(vec![Node::section("section", lanes)]).unwrap();
        let input = sine(8192);
        let level = |response: &str| {
            let lines = format!(
                "{0} - {1} -18\n{0} - alignment {method} {response}\n",
                model.sha256, known.reference
            );
            let bench = remote_bench_with(false, Some(loudness("aligned", &lines)?))?;
            bench.remote.publish(&chain).unwrap();
            bench.render(&input);
            Some(rms(&bench.render(&input)[4096..]))
        };
        let (Some(upright), Some(inverted)) = (level("0 upright"), level("0 inverted")) else {
            return;
        };
        assert!(
            (upright / inverted - 3.0).abs() < 1e-3,
            "{upright} {inverted}"
        );
    }

    fn native_silent() -> String {
        namplivi_core::text::native("This model stayed silent when Namplivi tested it.", &[])
    }

    #[test]
    fn an_instance_plays_a_chain_only_once_its_model_is_measured_and_goes_on_until_then() {
        let Some(loudness) = loudness("waits", "") else {
            return;
        };
        let Some(bench) = remote_bench_with(false, Some(loudness.clone())) else {
            return;
        };
        let worker = RemoteWorker::start(bench.remote.clone());
        assert!(worker.take_published(), "linked");
        worker.publish(Chain::empty(), &Chain::empty());
        wait("the first chain", || worker.take_published().then_some(()));
        let input = sine(1024);
        bench.render(&input);
        let before = rms(&bench.render(&input));
        let amp = a1();
        let model = amp.model.clone().unwrap();
        let chain = Chain::new(vec![amp]).unwrap();
        worker.publish(chain.clone(), &chain);
        let mut heard = 0;
        loop {
            let output = bench.render(&input);
            // Looked at after the render: what was rendered is from before the measurement.
            if loudness.known(&model).is_some() {
                break;
            }
            assert!(!worker.take_published(), "published without a measurement");
            assert!((rms(&output) - before).abs() < 0.01 * before);
            heard += 1;
        }
        assert!(heard > 0, "the chain before was heard meanwhile");
        wait("the chain measured", || {
            worker.take_published().then_some(())
        });
        assert_eq!(worker.try_refusal(), None);
    }

    /// Values that arrive while a chain waits for its measurement are not sent to the chain
    /// before it, which does not have their blocks.
    #[test]
    fn values_changed_while_an_instances_chain_waits_go_with_that_chain() {
        let Some(loudness) = loudness("values", "") else {
            return;
        };
        let Some(bench) = remote_bench_with(false, Some(loudness.clone())) else {
            return;
        };
        let worker = RemoteWorker::start(bench.remote.clone());
        assert!(worker.take_published(), "linked");
        worker.publish(Chain::empty(), &Chain::empty());
        wait("the first chain", || worker.take_published().then_some(()));
        let (amp, mut gain) = (a1(), Node::block_of(Processor::Gain, "gain"));
        let model = amp.model.clone().unwrap();
        let chain = Chain::new(vec![amp.clone(), gain.clone()]).unwrap();
        worker.publish(chain.clone(), &chain);
        wait("the chain taken by the worker", || {
            lock(&worker.latest).is_none().then_some(())
        });
        let descriptor = parameters::find(&gain, parameters::GAIN).unwrap();
        gain.parameters.set(descriptor, -60.0);
        let chain = Chain::new(vec![amp, gain]).unwrap();
        worker.update_parameters(chain.clone(), &chain);
        assert_eq!(loudness.known(&model), None, "changed during the wait");
        wait("the chain with its values", || {
            worker.take_published().then_some(())
        });
        let input = sine(8192);
        bench.render(&input);
        let level = rms(&bench.render(&input)[4096..]);
        assert!(level < 0.01, "the gain block's -60 dB: {level}");
        assert_eq!(worker.try_refusal(), None);
    }

    /// An instance plays a chosen model, whose file then `changes` on the disk: setting another
    /// block, then removing it, are accepted, and the model heard stays the one chosen.
    fn a_chosen_model_outlives_its_file(name: &str, changes: impl Fn(&Path)) {
        let Some(bench) = remote_bench() else {
            return;
        };
        let folder =
            std::env::temp_dir().join(format!("namplivi-remote-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("chosen.nam");
        std::fs::copy(fixture("half-scale.nam"), &file).unwrap();
        let (amp, mut gain) = (block(&file, None), Node::block_of(Processor::Gain, "gain"));
        let descriptor = parameters::find(&gain, parameters::GAIN).unwrap();
        gain.parameters.set(descriptor, 0.0);
        let input = sine(8192);
        let level = || {
            // The second render is past the fade and the smoothing.
            bench.render(&input);
            rms(&bench.render(&input)[4096..])
        };
        let remote = &bench.remote;
        remote
            .publish(&Chain::new(vec![amp.clone(), gain.clone()]).unwrap())
            .unwrap();
        let chosen = level();
        changes(&file);

        gain.parameters.set(descriptor, -6.0);
        let set = Chain::new(vec![amp.clone(), gain]).unwrap();
        assert_eq!(remote.update_parameters(&set), Ok(true));
        let ratio = level() / chosen;
        let expected = 10f64.powf(-6.0 / 20.0);
        assert!((ratio - expected).abs() < 0.01 * expected, "set: {ratio}");

        remote.publish(&Chain::new(vec![amp]).unwrap()).unwrap();
        let ratio = level() / chosen;
        assert!((ratio - 1.0).abs() < 0.01, "removed: {ratio}");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_model_deleted_from_the_disk_stays_usable_by_its_instance() {
        a_chosen_model_outlives_its_file("deleted", |file| std::fs::remove_file(file).unwrap());
    }

    #[test]
    fn a_model_replaced_on_the_disk_stays_the_one_its_instance_plays() {
        a_chosen_model_outlives_its_file("replaced", |file| {
            std::fs::copy(fixture("fir.nam"), file).unwrap();
        });
    }

    /// A model tried in a browser leaves the files of the tab's own chain usable, gone from the disk
    /// as they are: another block tried alone, whose chain holds only that block, or another model
    /// on the block itself. The browser cancelled, the tab's chain is heard again.
    #[test]
    fn a_model_gone_from_the_disk_outlives_a_trial_alone_or_in_its_place() {
        let Some(bench) = remote_bench() else {
            return;
        };
        let folder =
            std::env::temp_dir().join(format!("namplivi-remote-trial-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("chosen.nam");
        std::fs::copy(fixture("half-scale.nam"), &file).unwrap();
        let (amp, mut other) = (block(&file, None), block(&fixture("fir.nam"), None));
        other.name = "other".into();
        let tried = a1().model.unwrap();
        let input = sine(8192);
        let level = || {
            // The second render is past the ramps.
            bench.render(&input);
            rms(&bench.render(&input)[4096..])
        };
        let mut session = Session::new(Chain::new(vec![amp.clone(), other.clone()]).unwrap());
        let worker = RemoteWorker::start(bench.remote.clone());
        assert!(worker.take_published(), "linked");
        let publish = |session: &Session, what: &str| {
            worker.publish(session.heard().into_owned(), session.chain());
            wait(what, || {
                assert_eq!(worker.try_refusal(), None, "{what}");
                worker.take_published().then_some(())
            });
        };
        publish(&session, "the tab's chain");
        let chosen = level();
        std::fs::remove_file(&file).unwrap();
        for (target, alone) in [(&other, true), (&amp, false)] {
            let trial = Trial::Model {
                asset: tried.clone(),
                gear_type: None,
            };
            session.set_preview(Some(Preview::new(target.id, alone, trial)));
            publish(&session, "the trial");
            assert!((level() / chosen - 1.0).abs() > 0.05, "the trial is heard");
            session.set_preview(None);
            publish(&session, "the tab's chain again");
            let ratio = level() / chosen;
            assert!((ratio - 1.0).abs() < 0.01, "as before the trial: {ratio}");
        }
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// A whole chain listened to is the one the real engine plays, at its own volume; of several given
    /// one right after the other, the last; and once the listening ends the sound is the tab's chain's,
    /// to the sample.
    #[test]
    fn a_chain_listened_to_plays_in_place_of_the_tabs_which_then_sounds_as_before() {
        let Some(bench) = remote_bench() else {
            return;
        };
        let (amp, mut other) = (
            block(&fixture("fir.nam"), None),
            block(&fixture("half-scale.nam"), None),
        );
        other.name = "other".into();
        let mut session = Session::new(Chain::new(vec![amp, other]).unwrap());
        let worker = RemoteWorker::start(bench.remote.clone());
        assert!(worker.take_published(), "linked");
        let give = |session: &Session| {
            let heard = session.heard().into_owned();
            match session.preview() {
                Some(_) => worker.listen(heard, session.chain(), true),
                None => worker.publish(heard, session.chain()),
            }
        };
        let wait_taken = |what: &str| {
            wait(what, || {
                assert_eq!(worker.try_refusal(), None, "{what}");
                worker.take_published().then_some(())
            });
        };
        let input = sine(8192);
        // The sound once the engine's ramps have settled: the same from one render to the next.
        let sound = || {
            let mut last = bench.render(&input);
            wait("a settled sound", || {
                let now = bench.render(&input);
                let settled = now == last;
                last = now;
                settled.then(|| last.clone())
            })
        };
        give(&session);
        wait_taken("the tab's chain");
        let before = sound();
        // An empty chain lets the guitar through at its volume.
        let empty = |volume: f64| Trial::Chain {
            path: String::new(),
            chain: Chain::empty().with_volume(volume),
        };
        for volume in [-20.0, -15.0, -10.0, -6.0] {
            session.set_preview(Some(Preview::whole(empty(volume))));
            give(&session);
        }
        wait_taken("a chain listened to");
        let expected = rms(&input[4096..]) * 10f64.powf(-6.0 / 20.0);
        wait("the last chain heard", || {
            let heard = rms(&sound()[4096..]);
            ((heard / expected - 1.0).abs() < 0.01).then_some(())
        });
        // The host's session saved now, opened without the application: the instance plays the chain
        // listened to, and gives the application the tab's own with its files.
        let saved = lock(&bench.host).save();
        let folder = std::env::temp_dir().join(format!("namplivi-listened-{}", std::process::id()));
        let discovery = folder.join("channel.json");
        let listener = Listener::start(&discovery, Held::default).unwrap();
        let mut alone = Host::start(&discovery).unwrap();
        assert!(alone.restore(&saved), "taken back");
        wait("the chain listened to, unlinked", || {
            let heard = rms(&alone.render(&input)[4096..]);
            ((heard / expected - 1.0).abs() < 0.01).then_some(())
        });
        let opening = opened(&mut alone, &listener).2.unwrap();
        assert!(opening.listened);
        let names = |chain: &Chain| -> Vec<String> {
            chain.roots().iter().map(|n| n.name.clone()).collect()
        };
        assert_eq!(names(&opening.project.chain), names(session.chain()));
        assert_eq!(opening.files.len(), 2, "the two models of the tab's chain");
        drop(alone);
        session.set_preview(None);
        give(&session);
        wait_taken("the tab's chain again");
        assert!(sound() == before, "the tab's chain sounds as before");
        assert_eq!(session.heard().as_ref(), session.chain());
    }

    /// The plugin refuses a model at another rate than the chain's, the application reads the chain
    /// that holds it: "Edit in Namplivi" opens the tab on that chain, and the next edit replaces it
    /// in the host's session.
    #[test]
    fn an_instance_that_could_not_load_its_chain_opens_its_tab_on_it() {
        let mut gain = Node::block_of(Processor::Gain, "kept");
        let chain = vec![block(&fixture("44100.nam"), None), gain.clone()];
        let kept = package_of(Chain::new(chain).unwrap());
        let Some((mut host, listener)) = refusing_host("kept", &kept) else {
            return;
        };
        assert_eq!(package_within(&host.save()), kept, "kept for the host");
        let (stream, hello, opening) = opened(&mut host, &listener);
        let opening = opening.unwrap();
        let names = |chain: &Chain| -> Vec<String> {
            chain.roots().iter().map(|n| n.name.clone()).collect()
        };
        assert_eq!(names(&opening.project.chain).len(), 2);
        assert_eq!(names(&opening.project.chain)[1], "kept");
        assert_eq!(package_within(&host.save()), kept, "still, once linked");

        let (events, _received) = mpsc::channel();
        let remote = Remote::start(
            stream,
            &hello,
            &opening.package_name,
            opening.input_mode,
            opening.files,
            None,
            events,
        )
        .unwrap();
        gain.name = "edited".into();
        remote.publish(&Chain::new(vec![gain]).unwrap()).unwrap();
        let saved = state_package::read(&package_within(&host.save())).unwrap();
        assert!(saved.project.to_string().contains("edited"), "replaced");
        assert_eq!(host.window().1, "", "no error left in the window");
    }

    /// A state of a later format, which neither side reads, opens no tab and stays in the session.
    #[test]
    fn an_instance_whose_state_nobody_reads_opens_no_tab_and_keeps_it() {
        let mut later = package_of(Chain::empty());
        later[8] = 2;
        // Alone, and in an envelope that is of a later format itself.
        let mut envelope = b"NPLVINST".to_vec();
        envelope.extend([2, 0, 0, 0]);
        envelope.extend(&later);
        for (name, state) in [("later", &later), ("later-envelope", &envelope)] {
            let Some((mut host, listener)) = refusing_host(name, state) else {
                return;
            };
            let before = host.save();
            assert!(before.ends_with(state), "kept for the host");
            assert!(opened(&mut host, &listener).2.is_err(), "no tab");
            assert_eq!(host.save(), before);
        }
    }

    /// The next chain the host gave the instance, as the window takes it.
    fn take_host_state(bench: &RemoteBench, worker: &RemoteWorker) -> HostState {
        let event = wait("the host's chain", || bench.events.try_recv().ok());
        let RemoteEvent::HostState { link, state, .. } = event else {
            panic!("{event:?}")
        };
        assert_eq!(link, bench.remote.link(), "attributed by its connection");
        worker.forget_waiting();
        let held = state.chain.as_ref().unwrap();
        bench
            .remote
            .follow_host(state.count, held, &held.name, &state.uncorrected);
        *state
    }

    /// An undo in the host, the real plugin linked: its chain reaches the application, the edit on
    /// its way then is cancelled without an error, and the next edit brings nothing of the former
    /// chain back. The application's own chains do not come back to it.
    #[test]
    fn a_chain_the_host_restores_reaches_the_application_and_cancels_the_edit_on_its_way() {
        let Some(bench) = remote_bench() else {
            return;
        };
        let remote = &bench.remote;
        let worker = RemoteWorker::start(remote.clone());
        assert!(worker.take_published(), "linked");
        let held = || state_package::read(&package_within(&lock(&bench.host).save())).unwrap();
        let names = || -> Vec<String> {
            let roots = held().project["board"]["roots"].as_array().unwrap().clone();
            roots
                .iter()
                .map(|n| n["name"].as_str().unwrap().into())
                .collect()
        };
        let named = |name: &str| Node::block_of(Processor::Gain, name);
        let chain = |nodes: &[&Node]| Chain::new(nodes.iter().copied().cloned().collect()).unwrap();
        let publish = |chain: Chain| {
            worker.publish(chain.clone(), &chain);
            wait("the instance takes the chain", || {
                worker.take_published().then_some(())
            });
        };
        let (first, second, third) = (
            block(&fixture("fir.nam"), None),
            named("second"),
            named("third"),
        );
        remote.set_input_mode(InputMode::Left);
        publish(chain(&[&first, &second]));
        let before = lock(&bench.host).save();
        remote.set_input_mode(InputMode::Average);
        publish(chain(&[&first, &second, &third]));
        assert!(
            bench.events.try_recv().is_err(),
            "its own chains do not come back"
        );

        assert!(lock(&bench.host).restore(&before), "undone in the host");
        // Made before the window takes the host's chain.
        let late = chain(&[&first, &second, &third]);
        assert_eq!(remote.publish(&late), Err(Failure::Cancelled));
        assert_eq!(remote.update_parameters(&late), Ok(false));
        worker.publish(late.clone(), &late);
        assert_eq!(lock(&bench.host).save(), before, "nothing of it arrived");

        let state = take_host_state(&bench, &worker);
        assert_eq!(state.count, 1);
        let given = state.chain.unwrap();
        assert_eq!(given.project.chain.roots()[0].id, first.id);
        assert_eq!(given.project.chain.roots().len(), 2);
        assert_eq!(given.input_mode, InputMode::Left);
        assert_eq!(remote.input_mode(), InputMode::Left);
        let edited = named("edited");
        let mut roots = given.project.chain.roots().to_vec();
        roots.push(edited);
        publish(Chain::new(roots).unwrap());
        assert_eq!(names(), [first.name.as_str(), "second", "edited"]);
        assert_eq!(worker.try_refusal(), None, "cancelled, which is no failure");
        assert_eq!(held().input_mode, InputMode::Left);

        // A state the plugin refuses changes nothing.
        let mut later = package_of(Chain::empty());
        later[8] = 2;
        assert!(!lock(&bench.host).restore(&later));
        publish(chain(&[&third]));
        assert_eq!(names(), ["third"]);
        assert!(bench.events.try_recv().is_err(), "nothing heard of it");
    }

    fn package_of(chain: Chain) -> Vec<u8> {
        state_package::build(
            &Project { chain },
            Path::new(""),
            "Riff",
            &InstanceId("e5a1".into()),
            InputMode::Average,
            &mut |path, _| std::fs::read(path),
        )
        .unwrap()
    }

    /// The core's package in a state the plugin gives its host, whose envelope precedes it.
    fn package_within(state: &[u8]) -> Vec<u8> {
        let at = state.windows(8).position(|w| w == b"NPLVSTAT").unwrap();
        state[at..].to_vec()
    }

    /// The plugin in its own process, which its host just gave `state` and which refused it, with
    /// the listener it links to.
    fn refusing_host(name: &str, state: &[u8]) -> Option<(Host, Listener)> {
        let folder =
            std::env::temp_dir().join(format!("namplivi-remote-{name}-{}", std::process::id()));
        let discovery = folder.join("channel.json");
        let listener = Listener::start(&discovery, Held::default).unwrap();
        let mut host = Host::start(&discovery)?;
        assert!(!host.restore(state), "refused");
        Some((host, listener))
    }

    /// The link the plugin's button makes, and the tab the application makes of it.
    fn opened(
        host: &mut Host,
        listener: &Listener,
    ) -> (
        TcpStream,
        channel::Hello,
        Result<channel::Opening, channel::OpeningError>,
    ) {
        let Incoming::Instance {
            stream,
            hello,
            package,
            ..
        } = link(host, listener)
        else {
            panic!("the plugin was not admitted")
        };
        let opening = channel::opening(&hello, &package, "Instance 1".into());
        (stream, hello, opening)
    }

    mod remote_contract {
        use super::*;

        contract_suite!(remote_bench());
    }
}
