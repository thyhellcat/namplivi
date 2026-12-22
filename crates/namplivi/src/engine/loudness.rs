//! Measures the models, their loudness on the engine's reference recording and their alignment, on
//! threads of its own, and keeps what it finds (`namplivi_core::loudness`).
//!
//! The files a folder lists or a download brings are measured in the background; a chain about to
//! be published waits for its own models, which go first. The engine's library is opened here apart
//! from the engine itself: measuring takes no handle, and files are listed before any audio
//! command has loaded the engine.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use namplivi_core::log::LogKind;
use namplivi_core::loudness::{
    Alignment, Measurement, Measurements, ModelKey, Outcome, Response, to_measure,
};
use namplivi_core::model::ModelAsset;

use super::{ABI, Api, read_text};
use crate::app_log;

/// How often a chain that waits looks whether it has gone stale.
const STALE_CHECK: Duration = Duration::from_millis(10);

/// `NampliviModelLoudness`, field for field.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct ModelLoudness {
    size: u32,
    reference: u32,
    failure: u32,
    reserved: u32,
    loudness_db: f64,
}

/// `NampliviModelAlignment`, field for field.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct ModelAlignment {
    size: u32,
    method: u32,
    verdict: u32,
    inverted: u32,
    delay_frames: f64,
}

/// The engine's library, opened to measure.
struct Gauge {
    api: Api,
    /// The version of the reference recording and of the method this engine measures loudness by.
    reference: u32,
    /// The version of the method it measures alignment by.
    method: u32,
}

impl Gauge {
    fn open(path: &Path) -> Result<Gauge, String> {
        let api = Api::load_speaking(path, ABI)?;
        // SAFETY: no argument.
        let reference = unsafe { (api.loudness_reference)() };
        // SAFETY: no argument.
        let method = unsafe { (api.alignment_method)() };
        Ok(Gauge {
            api,
            reference,
            method,
        })
    }

    /// Measures what `known` lacks of `model`; the error is the engine's, in English, for the log.
    fn measure(
        &self,
        model: &ModelAsset,
        known: Option<Measurement>,
    ) -> Result<Measurement, String> {
        let mut asset = serde_json::json!({ "path": model.path, "sha256": model.sha256 });
        if let Some(size) = model.submodel {
            asset["submodel"] = size.into();
        }
        let asset = asset.to_string();
        let mut measurement = match known {
            Some(measurement) => measurement,
            None => self.loudness(&asset)?,
        };
        if measurement.alignment.is_none() {
            measurement.alignment = Some(self.alignment(&asset)?);
        }
        Ok(measurement)
    }

    fn loudness(&self, asset: &str) -> Result<Measurement, String> {
        let mut out = ModelLoudness::default();
        // SAFETY: a buffer of that length, and the `NampliviModelLoudness` layout of the size
        // passed; the call takes no handle and runs on any thread.
        let status = unsafe {
            (self.api.measure_model)(
                asset.as_ptr(),
                asset.len() as u32,
                &mut out,
                size_of::<ModelLoudness>() as u32,
            )
        };
        self.accepted(status)?;
        let outcome = Outcome::from_codes(out.failure, out.loudness_db)
            .ok_or_else(|| format!("unknown measurement failure {}", out.failure))?;
        Ok(Measurement {
            reference: out.reference,
            outcome,
            alignment: None,
        })
    }

    fn alignment(&self, asset: &str) -> Result<Alignment, String> {
        let mut out = ModelAlignment::default();
        // SAFETY: as in `loudness`, with the `NampliviModelAlignment` layout.
        let status = unsafe {
            (self.api.measure_alignment)(
                asset.as_ptr(),
                asset.len() as u32,
                &mut out,
                size_of::<ModelAlignment>() as u32,
            )
        };
        self.accepted(status)?;
        let response = Response::from_codes(out.verdict, out.delay_frames, out.inverted != 0)
            .ok_or_else(|| format!("unknown alignment verdict {}", out.verdict))?;
        Ok(Alignment {
            method: out.method,
            response,
        })
    }

    /// The engine's error, unless `status` is a success.
    fn accepted(&self, status: i32) -> Result<(), String> {
        if status == super::NAMPLIVI_OK {
            return Ok(());
        }
        Err(read_text(|text, capacity, needed| {
            // SAFETY: `text` holds `capacity` bytes, or is null with a capacity of 0.
            unsafe { (self.api.error)(text, capacity, needed) }
        })
        .unwrap_or_else(|_| "unknown engine error".into()))
    }
}

/// Whether nothing is left to measure of a model of which `known` is known.
fn complete(known: Option<Measurement>) -> bool {
    known.is_some_and(|measurement| measurement.alignment.is_some())
}

/// One model to measure.
struct Job {
    key: ModelKey,
    model: ModelAsset,
    /// How many chains wait for it: it goes before those none waits for.
    awaited: AtomicUsize,
    /// Measured, or found impossible to measure.
    done: AtomicBool,
}

impl Job {
    fn is_awaited(&self) -> bool {
        self.awaited.load(Ordering::Acquire) > 0
    }
}

#[derive(Default)]
struct Queue {
    waiting: VecDeque<Arc<Job>>,
    /// The jobs being measured, each with whether it was taken as one a chain waits for.
    running: Vec<(Arc<Job>, bool)>,
    threads: usize,
    closed: bool,
}

impl Queue {
    /// The job of `model`, the one already queued or under way if there is one.
    fn job(&mut self, model: &ModelAsset) -> Arc<Job> {
        let key = ModelKey::of(model);
        let running = self.running.iter().map(|(job, _)| job);
        if let Some(job) = running.chain(&self.waiting).find(|job| job.key == key) {
            return job.clone();
        }
        let job = Arc::new(Job {
            key,
            model: model.clone(),
            awaited: AtomicUsize::new(0),
            done: AtomicBool::new(false),
        });
        self.waiting.push_back(job.clone());
        job
    }

    /// The index of the job to take next: one a chain waits for, otherwise the first while the
    /// background has room in its `share`.
    fn next(&self, share: usize) -> Option<usize> {
        self.waiting
            .iter()
            .position(|job| job.is_awaited())
            .or_else(|| {
                let background = self.running.iter().filter(|(_, awaited)| !awaited).count();
                (background < share && !self.waiting.is_empty()).then_some(0)
            })
    }
}

/// How many models are measured at once on a machine of `cores`, and how many of them in the
/// background: one core stays free, and one thread for the chain that waits when there are enough.
fn shares(cores: usize) -> (usize, usize) {
    let all = cores.saturating_sub(1).max(1);
    (all, all.saturating_sub(1).max(1))
}

struct Shared {
    path: Result<PathBuf, String>,
    gauge: OnceLock<Option<Gauge>>,
    /// Apart from the queue, which the UI thread locks: an addition writes the file.
    measurements: Mutex<Measurements>,
    queue: Mutex<Queue>,
    changed: Condvar,
    threads: usize,
    background: usize,
}

/// The measurements, and the threads that make them; cloned freely.
#[derive(Clone)]
pub struct Loudness(Arc<Shared>);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Loudness {
    /// Measures with the engine's library at `path`, opened at the first need; `measurements` are
    /// those known so far.
    pub fn new(path: Result<PathBuf, String>, measurements: Measurements) -> Loudness {
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let (threads, background) = shares(cores);
        Loudness(Arc::new(Shared {
            path,
            gauge: OnceLock::new(),
            measurements: Mutex::new(measurements),
            queue: Mutex::new(Queue::default()),
            changed: Condvar::new(),
            threads,
            background,
        }))
    }

    /// Measures `models` in the background, those not known yet. Never blocks: the UI thread
    /// calls it.
    pub fn measure(&self, models: &[ModelAsset]) {
        let mut queue = lock(&self.0.queue);
        if queue.closed {
            return;
        }
        for model in models {
            queue.job(model);
        }
        self.staff(&mut queue);
    }

    /// Measures the file at `path`, every size of it, in the background. Reads the file: not for
    /// the UI thread. One that cannot be read is left to whoever shows it.
    pub fn measure_file(&self, path: &Path) {
        if let Ok(info) = crate::nam_file::inspect(path) {
            self.measure(&to_measure(&info));
        }
    }

    /// Waits until each of `models` is measured, or found impossible to measure: the engine then
    /// says why as it loads it. `false` when `stale` says meanwhile that no one wants them any
    /// more, or the application closes; a measurement under way goes on all the same.
    pub fn wait(&self, models: &[&ModelAsset], stale: impl Fn() -> bool) -> bool {
        let unknown: Vec<_> = models
            .iter()
            .filter(|model| !complete(self.known(model)))
            .collect();
        let mut queue = lock(&self.0.queue);
        if queue.closed {
            return false;
        }
        let jobs: Vec<Arc<Job>> = unknown.iter().map(|model| queue.job(model)).collect();
        for job in &jobs {
            job.awaited.fetch_add(1, Ordering::AcqRel);
        }
        self.staff(&mut queue);
        let ready = loop {
            if stale() || queue.closed {
                break false;
            }
            if jobs.iter().all(|job| job.done.load(Ordering::Acquire)) {
                break true;
            }
            queue = self
                .0
                .changed
                .wait_timeout(queue, STALE_CHECK)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        };
        for job in &jobs {
            job.awaited.fetch_sub(1, Ordering::AcqRel);
        }
        ready
    }

    /// What is known of `model`, measured as this engine does.
    pub fn known(&self, model: &ModelAsset) -> Option<Measurement> {
        let gauge = self.gauge()?;
        lock(&self.0.measurements).get(&ModelKey::of(model), gauge.reference, gauge.method)
    }

    /// Drops what waits, and waits at most `limit` for the measurements under way: past it, the
    /// process may exit with their threads still running.
    pub fn close(&self, limit: Duration) {
        let mut queue = lock(&self.0.queue);
        queue.closed = true;
        queue.waiting.clear();
        self.0.changed.notify_all();
        let _ = self
            .0
            .changed
            .wait_timeout_while(queue, limit, |queue| queue.threads > 0);
    }

    fn gauge(&self) -> Option<&Gauge> {
        self.0
            .gauge
            .get_or_init(|| {
                let opened = self.0.path.clone().and_then(|path| Gauge::open(&path));
                opened
                    .inspect_err(|error| {
                        app_log::write(LogKind::Error, &format!("loudness: {error}"));
                    })
                    .ok()
            })
            .as_ref()
    }

    /// Starts the threads the queue has work for, within the machine's share. A thread ends when
    /// it finds nothing to take.
    fn staff(&self, queue: &mut Queue) {
        let awaited = queue.waiting.iter().filter(|job| job.is_awaited()).count();
        let background = queue.running.iter().filter(|(_, awaited)| !awaited).count();
        let others =
            (queue.waiting.len() - awaited).min(self.0.background.saturating_sub(background));
        let wanted = (queue.running.len() + awaited + others).min(self.0.threads);
        while queue.threads < wanted {
            let this = self.clone();
            let started = std::thread::Builder::new()
                .name("loudness".into())
                .spawn(move || this.work());
            if let Err(error) = started {
                app_log::write(LogKind::Error, &format!("loudness: {error}"));
                // No thread at all would leave a chain waiting for ever: the engine measures.
                if queue.threads == 0 {
                    for job in queue.waiting.drain(..) {
                        job.done.store(true, Ordering::Release);
                    }
                }
                break;
            }
            queue.threads += 1;
        }
    }

    fn work(&self) {
        let mut queue = lock(&self.0.queue);
        while let Some(index) = queue.next(self.0.background) {
            let job = queue.waiting.remove(index).expect("an index of the queue");
            let awaited = job.is_awaited();
            queue.running.push((job.clone(), awaited));
            drop(queue);
            self.measure_one(&job.model);
            queue = lock(&self.0.queue);
            queue.running.retain(|(other, _)| !Arc::ptr_eq(other, &job));
            job.done.store(true, Ordering::Release);
            self.0.changed.notify_all();
        }
        queue.threads -= 1;
        self.0.changed.notify_all();
    }

    fn measure_one(&self, model: &ModelAsset) {
        let known = self.known(model);
        if complete(known) {
            return;
        }
        let Some(gauge) = self.gauge() else { return };
        let started = Instant::now();
        let name = || {
            let size = model
                .submodel
                .map_or(String::new(), |size| format!(", size {}", size + 1));
            format!("loudness and alignment of {}{size}", model.path)
        };
        match gauge.measure(model, known) {
            Ok(measurement) => {
                app_log::write(
                    LogKind::Event,
                    &format!(
                        "{}: {:?}, {:?} in {} ms",
                        name(),
                        measurement.outcome,
                        measurement.alignment.map(|alignment| alignment.response),
                        started.elapsed().as_millis()
                    ),
                );
                let kept = lock(&self.0.measurements).insert(ModelKey::of(model), measurement);
                if let Err(error) = kept {
                    app_log::write(LogKind::Error, &format!("loudness not kept: {error}"));
                }
            }
            Err(error) => app_log::write(LogKind::Error, &format!("{}: {error}", name())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::contract_suite::{BLOCK, RATE, block, fixture, rms, sine};
    use super::super::{Contract, Engine, Failure};
    use super::*;
    use namplivi_core::chain::{Chain, Node};
    use namplivi_core::loudness::FILE_NAME;
    use namplivi_core::parameters;

    /// The engine's library, or a return from the test, skipped with its reason.
    macro_rules! dll {
        () => {
            match crate::engine_dll::engine_or_skip() {
                Some(path) => path,
                None => return,
            }
        };
    }

    fn amp(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/amps")
            .join(name)
    }

    fn model(path: &Path) -> ModelAsset {
        block(path, None).model.unwrap()
    }

    /// A folder of its own for the test `name`, empty at first.
    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("namplivi-measured-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// The measurements kept in `folder`, as a run of the application opens them.
    fn run(dll: &Path, folder: &Path) -> Loudness {
        let (known, reason) = Measurements::open(Some(folder.join(FILE_NAME)));
        assert_eq!(reason, None);
        Loudness::new(Ok(dll.to_path_buf()), known)
    }

    fn until(what: &str, done: impl Fn() -> bool) {
        let limit = Instant::now() + Duration::from_secs(60);
        while !done() {
            assert!(Instant::now() < limit, "{what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn decibels(measurement: Measurement) -> f64 {
        match measurement.outcome {
            Outcome::Loudness(decibels) => decibels,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn one_core_stays_free_and_one_thread_for_the_chain_that_waits_when_there_are_enough() {
        assert_eq!(shares(16), (15, 14));
        assert_eq!(shares(4), (3, 2));
        assert_eq!(shares(2), (1, 1));
        assert_eq!(shares(1), (1, 1));
    }

    #[test]
    fn a_model_renamed_is_known_in_the_next_run_without_being_measured_again() {
        let dll = dll!();
        let folder = folder("renamed");
        let first = run(&dll, &folder);
        let original = model(&fixture("fir.nam"));
        assert_eq!(first.known(&original), None);
        assert!(first.wait(&[&original], || false));
        let measured = first.known(&original).unwrap();

        let path = folder.join("renommé.nam");
        std::fs::copy(fixture("fir.nam"), &path).unwrap();
        let renamed = model(&path);
        // Gone since: a measurement would need the file.
        std::fs::remove_file(&path).unwrap();
        let next = run(&dll, &folder);
        assert_eq!(next.known(&renamed), Some(measured));
        assert!(next.wait(&[&renamed], || false));
    }

    #[test]
    fn a_measurement_of_another_reference_is_made_again() {
        let dll = dll!();
        let folder = folder("reference");
        let fir = model(&fixture("fir.nam"));
        let current = Gauge::open(&dll).unwrap().reference;
        let kept = |reference, outcome| format!("{} - {reference} {outcome}\n", fir.sha256);
        let write = |line: String| {
            let text = format!("namplivi-loudness 1\n{line}");
            std::fs::write(folder.join(FILE_NAME), text).unwrap();
        };
        // This engine's reference: taken as it is, though no measurement gives it.
        write(kept(current, "-1.5"));
        let same = run(&dll, &folder);
        assert!(same.wait(&[&fir], || false));
        assert_eq!(decibels(same.known(&fir).unwrap()), -1.5);

        write(kept(current + 1, "-1.5"));
        let other = run(&dll, &folder);
        assert_eq!(other.known(&fir), None);
        assert!(other.wait(&[&fir], || false));
        let measured = other.known(&fir).unwrap();
        assert_eq!(measured.reference, current);
        assert_ne!(decibels(measured), -1.5);
        assert_eq!(run(&dll, &folder).known(&fir), Some(measured), "kept");
    }

    /// A loudness kept by a build that did not measure the alignment stays; the alignment is measured
    /// once, then known in the next run without the file.
    #[test]
    fn a_loudness_kept_without_an_alignment_has_the_alignment_alone_measured() {
        let dll = dll!();
        let folder = folder("alignment");
        let path = folder.join("delayed.nam");
        std::fs::copy(fixture("delayed-inverted.nam"), &path).unwrap();
        let delayed = model(&path);
        let gauge = Gauge::open(&dll).unwrap();
        let kept = format!(
            "namplivi-loudness 1\n{} - {} -1.5\n",
            delayed.sha256, gauge.reference
        );
        std::fs::write(folder.join(FILE_NAME), kept).unwrap();
        let wanted = Measurement {
            reference: gauge.reference,
            outcome: Outcome::Loudness(-1.5),
            alignment: Some(Alignment {
                method: gauge.method,
                response: Response::Told {
                    delay_frames: 17.0,
                    inverted: true,
                },
            }),
        };
        let first = run(&dll, &folder);
        assert_eq!(first.known(&delayed).unwrap().alignment, None);
        assert!(first.wait(&[&delayed], || false));
        assert_eq!(first.known(&delayed), Some(wanted));
        std::fs::remove_file(&path).unwrap();
        let next = run(&dll, &folder);
        assert!(next.wait(&[&delayed], || false));
        assert_eq!(next.known(&delayed), Some(wanted));
    }

    #[test]
    fn a_folder_listed_has_its_models_measured_each_size_apart() {
        let dll = dll!();
        let listed = folder("listed");
        std::fs::create_dir(listed.join("below")).unwrap();
        std::fs::copy(fixture("fir.nam"), listed.join("fir.nam")).unwrap();
        std::fs::copy(
            fixture("container.nam"),
            listed.join("below").join("container.nam"),
        )
        .unwrap();
        std::fs::write(listed.join("broken.nam"), "{").unwrap();
        let loudness = run(&dll, &folder("listed-data"));
        let cancelled = AtomicBool::new(false);
        // The broken file's reason is a translated text.
        let scan = namplivi_core::text::with_locale("en", || {
            crate::file_browser::read_folder(
                crate::file_browser::FileKind::Model.description(),
                &listed,
                &loudness,
                &cancelled,
            )
        })
        .unwrap()
        .unwrap();
        assert_eq!(scan.entries.len(), 3);
        let container = crate::nam_file::inspect(&fixture("container.nam")).unwrap();
        let mut wanted = vec![model(&fixture("fir.nam"))];
        for size in 0..container.sizes.len() {
            wanted.push(ModelAsset {
                submodel: Some(size as u8),
                ..model(&fixture("container.nam"))
            });
        }
        assert!(wanted.len() > 2);
        until("every model listed is measured", || {
            wanted.iter().all(|model| loudness.known(model).is_some())
        });
        let sizes: Vec<f64> = wanted[1..]
            .iter()
            .map(|size| decibels(loudness.known(size).unwrap()))
            .collect();
        assert!(sizes.windows(2).any(|pair| pair[0] != pair[1]), "{sizes:?}");
    }

    #[test]
    fn a_file_downloaded_has_its_sizes_measured_in_the_background() {
        let dll = dll!();
        let loudness = run(&dll, &folder("downloaded"));
        loudness.measure_file(&fixture("container.nam"));
        let smallest = ModelAsset {
            submodel: Some(0),
            ..model(&fixture("container.nam"))
        };
        until("the smallest size is measured", || {
            loudness.known(&smallest).is_some()
        });
    }

    /// The engine on its offline bench, which waits for `loudness`.
    fn bench(dll: &Path, loudness: &Loudness) -> Arc<Engine> {
        let engine = Engine::load_measuring(dll, loudness.clone()).unwrap();
        engine.offline(RATE, BLOCK).unwrap();
        engine
    }

    #[test]
    fn a_chain_plays_only_once_its_model_is_measured_and_the_one_before_plays_until_then() {
        let dll = dll!();
        let loudness = run(&dll, &folder("before"));
        let engine = bench(&dll, &loudness);
        engine.publish(&Chain::empty()).unwrap();
        engine.let_in().unwrap();
        let input = sine(1024);
        engine.process(&input).unwrap();
        let level = rms(&engine.process(&input).unwrap());
        assert!(level > 0.05, "the chain before is heard: {level}");

        let amp = block(&amp("jcm800-clean.nam"), None);
        let asset = amp.model.clone().unwrap();
        let chain = Chain::new(vec![amp]).unwrap();
        let publishing = {
            let engine = engine.clone();
            std::thread::spawn(move || engine.publish(&chain))
        };
        let mut heard = 0;
        loop {
            let output = engine.process(&input).unwrap();
            // Looked at after the render: what was rendered is from before the measurement.
            if loudness.known(&asset).is_some() {
                break;
            }
            assert!(!publishing.is_finished(), "published without a measurement");
            assert!(
                (rms(&output) - level).abs() < 0.01 * level,
                "the sound went on"
            );
            heard += 1;
        }
        assert!(
            heard > 0,
            "the chain before was heard while the model was measured"
        );
        publishing.join().unwrap().unwrap();
        engine.let_in().unwrap();
        engine.process(&input).unwrap();
        assert!(rms(&engine.process(&input).unwrap()) > 0.0);
    }

    #[test]
    fn a_chain_that_waits_for_its_model_gives_way_at_once_to_a_newer_one() {
        let dll = dll!();
        let loudness = run(&dll, &folder("stale"));
        let engine = bench(&dll, &loudness);
        let amp = block(&amp("jcm800-clean.nam"), None);
        let asset = amp.model.clone().unwrap();
        let chain = Chain::new(vec![amp]).unwrap();
        let waiting = {
            let engine = engine.clone();
            std::thread::spawn(move || engine.publish(&chain))
        };
        until("the measurement started", || {
            !lock(&loudness.0.queue).running.is_empty()
        });
        engine.cancel();
        assert_eq!(waiting.join().unwrap(), Err(Failure::Cancelled));
        assert_eq!(loudness.known(&asset), None, "given up before the end");
        until("the measurement goes on and is kept", || {
            loudness.known(&asset).is_some()
        });
    }

    /// The inversion stored for the model, which no measurement gives, is the one the section
    /// corrects: the lane at half the level of the direct one takes from the sum instead of adding.
    #[test]
    fn the_engine_aligns_a_section_by_the_stored_alignment() {
        let dll = dll!();
        let folder = folder("aligned");
        let amp = block(&fixture("half-scale.nam"), None);
        let asset = amp.model.clone().unwrap();
        let lanes = vec![Node::lane("amp", vec![amp]), Node::lane("direct", vec![])];
        let chain = Chain::new(vec![Node::section("section", lanes)]).unwrap();
        let gauge = Gauge::open(&dll).unwrap();
        let level = |response: &str| {
            let text = format!(
                "namplivi-loudness 1\n{0} - {1} -18\n{0} - alignment {2} {response}\n",
                asset.sha256, gauge.reference, gauge.method
            );
            std::fs::write(folder.join(FILE_NAME), text).unwrap();
            let engine = bench(&dll, &run(&dll, &folder));
            engine.publish(&chain).unwrap();
            engine.let_in().unwrap();
            rms(&engine.process(&sine(8192)).unwrap()[4096..])
        };
        let (upright, inverted) = (level("0 upright"), level("0 inverted"));
        assert!(
            (upright / inverted - 3.0).abs() < 1e-3,
            "{upright} {inverted}"
        );
        assert_eq!(level("ambiguous"), upright, "left as it is");
    }

    #[test]
    fn the_engine_plays_the_stored_loudness_and_one_it_cannot_correct_gives_its_reason() {
        let dll = dll!();
        let folder = folder("stored");
        let mut amp = block(&fixture("fir.nam"), None);
        let mode = parameters::find(&amp, parameters::OUTPUT_MODE).unwrap();
        amp.parameters.set(mode, parameters::NORMALIZED);
        let asset = amp.model.clone().unwrap();
        let id = amp.id.to_string();
        let chain = Chain::new(vec![amp]).unwrap();
        let reference = Gauge::open(&dll).unwrap().reference;
        let play = |outcome: &str| {
            let text = format!(
                "namplivi-loudness 1\n{} - {reference} {outcome}\n",
                asset.sha256
            );
            std::fs::write(folder.join(FILE_NAME), text).unwrap();
            let engine = bench(&dll, &run(&dll, &folder));
            engine.publish(&chain).unwrap();
            engine.let_in().unwrap();
            let input = sine(8192);
            let level = rms(&engine.process(&input).unwrap()[4096..]);
            (level, engine.uncorrected())
        };
        let (at_target, none) = play("-18");
        assert!(none.is_empty(), "{none:?}");
        let (raised, _) = play("-24");
        let ratio = raised / at_target;
        let six = 10f64.powf(6.0 / 20.0);
        assert!((ratio - six).abs() < 0.01 * six, "6 dB more: {ratio}");
        for (outcome, words) in [
            ("silent", "stayed silent"),
            ("not-finite", "gave a faulty sound"),
            ("-90", "much too loud or much too quiet"),
        ] {
            let (raw, found) = play(outcome);
            assert!((raw / at_target - 1.0).abs() < 1e-6, "{outcome}: plays Raw");
            let [uncorrected] = &found[..] else {
                panic!("{outcome}: {found:?}")
            };
            assert_eq!(uncorrected.node, id);
            assert_eq!(uncorrected.model, ModelKey::of(&asset));
            assert!(uncorrected.reason.contains(words), "{}", uncorrected.reason);
        }
    }
}
