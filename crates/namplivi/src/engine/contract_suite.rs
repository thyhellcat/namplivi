//! The engine contract's test suite, written once and played against every branch.
//!
//! A branch plays it by implementing [`Bench`] and invoking [`contract_suite!`] with an expression
//! that gives its bench, or `None` when the branch cannot run on this machine (the reason
//! printed): each case then skips.

use std::path::{Path, PathBuf};

use namplivi_core::chain::{Chain, Node, Processor};
use namplivi_core::levels::Levels;
use namplivi_core::meter::{Availability, MeterState, SourceKind, Tap};
use namplivi_core::model::ModelAsset;
use namplivi_core::parameters;
use namplivi_core::sound_settings::SoundSettings;
use namplivi_core::text::{native, with_locale};
use namplivi_core::tuner::{Telling, TunerSettings, descriptor};

use super::contract::Contract;
use super::{Failure, LevelReader};

/// The rate every bench plays at.
pub const RATE: f64 = 48_000.0;
/// The buffer size every bench renders by.
pub const BLOCK: u32 = 128;

/// A branch of the contract, driven by a test: its contract, and what stands in for the audio.
pub trait Bench {
    fn contract(&self) -> &dyn Contract;

    /// Lets the published plan be heard, where the branch holds the sound back after a
    /// publication; nothing to do where it does not.
    fn let_in(&self);

    /// Runs `input` through the plan that plays, at [`RATE`], by buffers of [`BLOCK`] frames.
    fn render(&self, input: &[f32]) -> Vec<f32>;

    /// Gives the branch the machine's sound settings; they act a moment later on one that plays
    /// elsewhere.
    fn set_sound_settings(&self, settings: SoundSettings);

    /// The source the branch's measurements say they read.
    fn meter_source(&self) -> SourceKind;

    /// The version the branch speaks: the engine's ABI, the channel's protocol.
    fn version(&self) -> u32;

    /// Links anew to the same engine, the other side speaking `version`: `Err` is what the
    /// application says of the refusal. The plan that plays goes on playing.
    fn link_speaking(&self, version: u32) -> Result<(), String>;

    /// The language of the branch's own reasons: English where the application translates them,
    /// the instance's language where the plugin's embedded engine words them itself.
    fn language(&self) -> &'static str {
        "en"
    }
}

/// One `#[test]` per case of the suite, each on the bench `$bench` gives.
macro_rules! contract_suite {
    ($bench:expr) => {
        $crate::engine::contract_suite::contract_suite!(@cases $bench;
            a_published_plan_plays_and_its_telemetry_is_read,
            a_parameter_change_reaches_the_playing_plan_in_place,
            parameters_wait_for_a_published_plan,
            a_loading_error_is_reported_in_the_engines_words,
            a_measurement_of_the_playing_block_reads_the_signal,
            a_measurement_of_a_stale_publication_is_refused_as_stale,
            clipping_is_counted_and_its_peak_held_for_each_reader,
            each_lane_tells_what_its_blocks_give_before_its_volume,
            each_block_that_plays_tells_its_cost,
            the_chains_volume_sets_the_output_s_level_and_changes_in_place,
            the_interfaces_maximum_calibrates_the_model_that_plays,
            another_version_is_refused_and_the_sound_goes_on,
            the_tuner_locks_the_note_played_and_plays_its_tone_over_what_is_chosen,
            the_tuner_tells_each_strike_then_the_string_coming_in_tune,
        );
    };
    (@cases $bench:expr; $($case:ident,)*) => {
        $(
            #[test]
            fn $case() {
                if let Some(bench) = $bench {
                    $crate::engine::contract_suite::$case(&bench);
                }
            }
        )*
    };
}
pub(crate) use contract_suite;

pub fn sine(frames: usize) -> Vec<f32> {
    (0..frames)
        .map(|i| 0.2 * (i as f32 * 0.023).sin())
        .collect()
}

pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/models")
        .join(name)
}

/// A block playing the model at `path`, as the browser would set it.
pub fn block(path: &Path, assumed: Option<u32>) -> Node {
    let info = crate::nam_file::inspect(path).unwrap();
    let mut block = Node::block("amp");
    block.model = Some(ModelAsset {
        path: info.path,
        sha256: info.sha256,
        assumed_sample_rate: assumed,
        submodel: None,
    });
    block
}

pub fn rms(samples: &[f32]) -> f64 {
    (samples.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>() / samples.len() as f64).sqrt()
}

/// The level of `amplitude`, in dBFS, from its definition.
pub fn db(amplitude: f64) -> f64 {
    20.0 * amplitude.log10()
}

fn gain(decibels: f64) -> Node {
    let mut node = Node::block_of(Processor::Gain, "gain");
    let descriptor = parameters::find(&node, "gain.db").unwrap();
    node.parameters.set(descriptor, decibels);
    node
}

/// Publishes `chain`, lets it in and renders a sine through it; the second half of the render is
/// past the ramp and the latency.
fn render(bench: &dyn Bench, chain: &Chain) -> Result<Vec<f32>, Failure> {
    bench.contract().publish(chain)?;
    bench.let_in();
    Ok(bench.render(&sine(8192)))
}

pub fn a_published_plan_plays_and_its_telemetry_is_read(bench: &dyn Bench) {
    let plain = render(bench, &Chain::empty()).unwrap();
    let quieter = render(bench, &Chain::new(vec![gain(-6.0)]).unwrap()).unwrap();
    let ratio = rms(&quieter[4096..]) / rms(&plain[4096..]);
    let expected = 10f64.powf(-6.0 / 20.0);
    assert!((ratio - expected).abs() < 0.01 * expected, "ratio {ratio}");
    let telemetry = bench.contract().poll().unwrap();
    assert_eq!(telemetry.sample_rate, RATE);
    assert_ne!(telemetry.rendered_blocks, 0);
    assert_eq!(telemetry.fault_count(), 0);
}

pub fn clipping_is_counted_and_its_peak_held_for_each_reader(bench: &dyn Bench) {
    // A branch that plays elsewhere tells its levels a moment later.
    let until = |reader: usize, what: &str, seen: &dyn Fn(&Levels) -> bool| {
        let start = std::time::Instant::now();
        let mut held = Levels::default();
        loop {
            if let Some(levels) = bench.contract().levels(LevelReader(reader)) {
                held = held.then(&levels);
                if seen(&held) {
                    return held;
                }
            }
            assert!(start.elapsed().as_secs() < 10, "{what}: {held:?}");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    };
    render(bench, &Chain::empty()).unwrap();
    let before = until(0, "the levels", &|l| l.input_peak > 0.19);
    until(1, "the second reader's", &|l| l.input_peak > 0.19);
    assert_eq!((before.input_clipped, before.output_clipped), (0, 0));
    render(bench, &Chain::new(vec![gain(24.0)]).unwrap()).unwrap();
    // 24 dB over the sine's 0.2.
    let expected = 0.2 * 10f64.powf(24.0 / 20.0);
    for reader in [0, 1] {
        let loud = until(reader, "the output's clipping", &|l| {
            l.output_clipped > 0 && l.output_peak > 0.95 * expected
        });
        assert!(loud.output_peak < 1.05 * expected, "{loud:?}");
        assert!(loud.load_peak > 0.0 && loud.played_seconds > 0.0);
        assert_eq!(loud.input_clipped, 0, "{loud:?}");
    }
}

pub fn the_interfaces_maximum_calibrates_the_model_that_plays(bench: &dyn Bench) {
    // It declares 12.3 dBu and multiplies by 0.5.
    let path = fixture("../levels/nam-output/half.nam");
    render(bench, &Chain::new(vec![block(&path, None)]).unwrap()).unwrap();
    let level = || rms(&bench.render(&sine(8192))[4096..]);
    let plain = level();
    let until = |input_maximum: Option<f64>, gain: f64| {
        bench.set_sound_settings(SoundSettings {
            input_maximum,
            ..SoundSettings::default()
        });
        let start = std::time::Instant::now();
        loop {
            let ratio = level() / plain;
            if (ratio - 10f64.powf(gain / 20.0)).abs() < 1e-3 {
                return;
            }
            assert!(
                start.elapsed().as_secs() < 10,
                "{input_maximum:?}: {ratio}, {gain} dB expected"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    };
    until(Some(18.3), 6.0);
    until(Some(9.3), -3.0);
    until(None, 0.0);
}

pub fn each_lane_tells_what_its_blocks_give_before_its_volume(bench: &dyn Bench) {
    let plain = Node::lane("plain", vec![]);
    let mut quiet = Node::lane("quiet", vec![gain(-12.0)]);
    let volume = parameters::find(&quiet, parameters::GAIN).unwrap();
    quiet.parameters.set(volume, 20.0);
    let ids = [plain.id, quiet.id];
    let section = Node::section("par", vec![plain, quiet]);
    let other = Node::lane("other", vec![]).id;
    render(bench, &Chain::new(vec![section]).unwrap()).unwrap();
    // A branch that plays elsewhere tells its levels a moment later.
    let start = std::time::Instant::now();
    let heard = loop {
        let levels = ids.map(|id| bench.contract().lane_level(id));
        if let [Some(plain), Some(quiet)] = levels
            && plain.frames >= 8192 - u64::from(BLOCK)
            && quiet.frames == plain.frames
        {
            break [plain, quiet];
        }
        assert!(start.elapsed().as_secs() < 10, "{levels:?}");
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let apart = heard[0].loudness().unwrap() - heard[1].loudness().unwrap();
    assert!((apart - 12.0).abs() < 0.2, "{apart} dB apart");
    assert_eq!(bench.contract().lane_level(other), None);
}

pub fn each_block_that_plays_tells_its_cost(bench: &dyn Bench) {
    let room = Node::block_of(Processor::Reverb, "room");
    let boost = gain(6.0);
    let ids = [boost.id.to_string(), room.id.to_string()];
    render(bench, &Chain::new(vec![boost, room]).unwrap()).unwrap();
    // A branch that plays elsewhere tells its costs a moment later.
    let start = std::time::Instant::now();
    let costs = loop {
        let costs = bench.contract().block_costs();
        if costs.len() == 2 && costs.iter().all(|cost| cost.share > 0.0) {
            break costs;
        }
        assert!(start.elapsed().as_secs() < 10, "the costs: {costs:?}");
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    assert_eq!([&costs[0].node, &costs[1].node], [&ids[0], &ids[1]]);
    assert!(costs[1].share > costs[0].share, "{costs:?}");
}

pub fn a_parameter_change_reaches_the_playing_plan_in_place(bench: &dyn Bench) {
    let contract = bench.contract();
    let mut amp = block(&fixture("fir.nam"), None);
    let before = render(bench, &Chain::new(vec![amp.clone()]).unwrap()).unwrap();
    let counters = contract.parameter_poll().unwrap();
    let gain = parameters::find(&amp, parameters::OUTPUT_GAIN).unwrap();
    amp.parameters.set(gain, 6.0);
    let louder = Chain::new(vec![amp]).unwrap();
    assert_eq!(contract.update_parameters(&louder), Ok(true));
    let input = sine(8192);
    // The engine smooths the change: the second buffer is past it.
    bench.render(&input);
    let after = bench.render(&input);
    let ratio = rms(&after[4096..]) / rms(&before[4096..]);
    let expected = 10f64.powf(6.0 / 20.0);
    assert!((ratio - expected).abs() < 0.01 * expected, "ratio {ratio}");
    let now = contract.parameter_poll().unwrap();
    assert_eq!(
        (now.model_loads, now.plan_builds),
        (counters.model_loads, counters.plan_builds),
        "nothing was rebuilt"
    );
    assert_eq!(now.published_sequence, counters.published_sequence + 1);
}

pub fn the_chains_volume_sets_the_output_s_level_and_changes_in_place(bench: &dyn Bench) {
    let contract = bench.contract();
    let chain = Chain::new(vec![gain(0.0)]).unwrap();
    let at = |volume| chain.clone().with_volume(volume);
    let plain = rms(&render(bench, &at(0.0)).unwrap()[4096..]);
    let quieter = rms(&render(bench, &at(-12.0)).unwrap()[4096..]);
    let near = |ratio: f64, decibels: f64| {
        let expected = 10f64.powf(decibels / 20.0);
        assert!((ratio - expected).abs() < 0.01 * expected, "ratio {ratio}");
    };
    near(quieter / plain, -12.0);
    let counters = contract.parameter_poll().unwrap();
    assert_eq!(contract.update_parameters(&at(6.0)), Ok(true));
    let input = sine(8192);
    // The engine smooths the change: the second buffer is past it.
    bench.render(&input);
    near(rms(&bench.render(&input)[4096..]) / plain, 6.0);
    let now = contract.parameter_poll().unwrap();
    assert_eq!(now.plan_builds, counters.plan_builds, "no plan was rebuilt");
}

pub fn parameters_wait_for_a_published_plan(bench: &dyn Bench) {
    let chain = Chain::new(vec![Node::block("dummy")]).unwrap();
    assert_eq!(bench.contract().update_parameters(&chain), Ok(false));
}

pub fn a_loading_error_is_reported_in_the_engines_words(bench: &dyn Bench) {
    // A model the engine refuses to play live: it allocates while it processes.
    let amp = block(&fixture("allocating-convnet.nam"), None);
    let Err(Failure::Error(error)) = bench.contract().publish(&Chain::new(vec![amp]).unwrap())
    else {
        panic!("a model refused for live play")
    };
    let reason = with_locale(bench.language(), || {
        native(
            "Allocations or releases observed in process: model refused for live use.",
            &[],
        )
    });
    assert!(error.contains(&reason), "{error}");
}

pub fn a_measurement_of_the_playing_block_reads_the_signal(bench: &dyn Bench) {
    let contract = bench.contract();
    let amp = block(&fixture("half-scale.nam"), None);
    render(bench, &Chain::new(vec![amp.clone()]).unwrap()).unwrap();
    let published = contract.parameter_poll().unwrap();
    assert_ne!(published.published_sequence, 0);
    assert_eq!(published.applied_sequence, published.published_sequence);
    let id = contract
        .meter_start(
            &amp.id.to_string(),
            published.structure_revision,
            published.published_sequence,
        )
        .unwrap();
    let waiting = contract.meter_poll().unwrap();
    assert_eq!(waiting.request_id, id);
    assert!(!waiting.state.terminal(), "{waiting:?}");
    // Two seconds and a little more, so that the window closes.
    let signal = sine(13 * 8192);
    for part in signal.chunks(8192) {
        bench.render(part);
    }
    let report = contract.meter_poll().unwrap();
    assert_eq!(report.state, MeterState::Completed, "{report:?}");
    assert_eq!(report.source, bench.meter_source());
    assert_eq!(report.node_id, Some(amp.id.to_string()));
    assert_eq!(
        report.model_sha256,
        amp.model.as_ref().map(|m| m.sha256.clone())
    );
    assert_eq!(report.sample_rate, Some(RATE));
    assert_eq!(report.target_frames, 96_000);
    assert_eq!(report.frames_observed, 96_000);
    let tap = |which: Tap| {
        let found = report.taps.iter().find(|t| t.tap == which).unwrap();
        assert_eq!(found.availability, Availability::Available, "{found:?}");
        assert_eq!(found.channels.len(), 1, "{found:?}");
        found.channels[0].clone()
    };
    let input = tap(Tap::EngineInput);
    assert_eq!(input.count, 96_000);
    assert_eq!(input.non_finite_count, 0);
    assert_eq!(input.full_scale_count, 0);
    let peak = input.peak.unwrap();
    let rms = input.rms.unwrap();
    assert!((db(peak) - db(0.2)).abs() < 0.01, "peak {peak}");
    assert!((db(rms) - db(0.2 / 2f64.sqrt())).abs() < 0.05, "rms {rms}");
    // The model's one weight is 0.5: its output is the input, 6.02 dB lower.
    let output = tap(Tap::BlockOutput);
    assert_eq!(output.count, 96_000);
    assert!(
        (db(output.peak.unwrap()) - db(peak * 0.5)).abs() < 0.05,
        "{output:?}"
    );
    assert!(
        (db(output.rms.unwrap()) - db(rms * 0.5)).abs() < 0.05,
        "{output:?}"
    );
    // The result is final: a cancel coming late leaves it as it is.
    let _ = contract.meter_cancel(id);
    assert_eq!(contract.meter_poll().unwrap(), report);
}

pub fn a_measurement_of_a_stale_publication_is_refused_as_stale(bench: &dyn Bench) {
    let contract = bench.contract();
    let amp = block(&fixture("half-scale.nam"), None);
    contract
        .publish(&Chain::new(vec![amp.clone()]).unwrap())
        .unwrap();
    let published = contract.parameter_poll().unwrap();
    assert!(matches!(
        contract.meter_start(
            &amp.id.to_string(),
            published.structure_revision + 1,
            published.published_sequence,
        ),
        Err(Failure::Cancelled)
    ));
}

pub fn another_version_is_refused_and_the_sound_goes_on(bench: &dyn Bench) {
    let before = render(bench, &Chain::new(vec![gain(-6.0)]).unwrap()).unwrap();
    let other = bench.version() + 1;
    assert!(bench.link_speaking(other).is_err());
    let after = bench.render(&sine(8192));
    let ratio = rms(&after[4096..]) / rms(&before[4096..]);
    assert!((ratio - 1.0).abs() < 0.01, "ratio {ratio}");
}

/// What the tuner says by itself, through the contract and [`Telling`]: an A2 struck 12 cents
/// sharp, struck again 1.6 s later, then turned from 3.2 s to 3.7 s until it is in tune. The
/// string stands in for a guitar's: twelve exact harmonics that start at once and fade. It is fed
/// at a device's pace.
pub fn the_tuner_tells_each_strike_then_the_string_coming_in_tune(bench: &dyn Bench) {
    let contract = bench.contract();
    contract
        .publish(&Chain::new(vec![gain(-60.0)]).unwrap())
        .unwrap();
    bench.let_in();
    let settings = TunerSettings::default();
    contract.set_tuner(true, &settings).unwrap();
    let mut telling = Telling::default();
    let mut said = Vec::new();
    let period = std::time::Duration::from_secs_f64(1024.0 / RATE);
    let mut due = std::time::Instant::now();
    let mut phase = 0.0;
    let frames = (4.8 * RATE) as usize / 1024;
    for block in 0..frames {
        let input: Vec<f32> = (block * 1024..(block + 1) * 1024)
            .map(|i| {
                let t = i as f64 / RATE;
                let struck = if t < 1.6 { t } else { t - 1.6 };
                let cents = 12.0 * (1.0 - (t - 3.2) / 0.5).clamp(0.0, 1.0);
                let sum: f64 = (1..=12)
                    .map(|k| (f64::from(k) * phase).sin() / f64::from(k))
                    .sum();
                phase += 2.0 * std::f64::consts::PI * 110.0 * 2f64.powf(cents / 1200.0) / RATE;
                (0.15 * (-0.7 * struck).exp() * sum) as f32
            })
            .collect();
        bench.render(&input);
        // A device never gives late sound all at once: after a pause of this thread, a burst longer
        // than the analysis keeps would start it again in the middle of the string, and be heard a
        // cent off or miss the strike.
        due = due.max(std::time::Instant::now()) + period;
        std::thread::sleep(due.saturating_duration_since(std::time::Instant::now()));
        let heard = contract.tuner_reading().unwrap();
        // The time of the sound fed, which such a pause does not count in.
        let now = (period * (block as u32 + 1)).as_millis() as u64;
        said.extend(with_locale("en", || telling.hear(heard, &settings, now)));
    }
    assert_eq!(
        said,
        ["A 2, 12 cents sharp", "A 2, 12 cents sharp", "in tune"]
    );
    contract.set_tuner(false, &settings).unwrap();
}

/// The tuner through the contract: on, it locks the note the guitar plays, which its reading
/// gives, and its reference tone plays alone, over the dry guitar or over the chain, as chosen; off,
/// the chain alone again. The guitar is fed at a device's pace until a note is locked: the tuner listens on
/// a thread of its own.
pub fn the_tuner_locks_the_note_played_and_plays_its_tone_over_what_is_chosen(bench: &dyn Bench) {
    let contract = bench.contract();
    // A chain that all but silences the guitar, under which the tone stands alone.
    contract
        .publish(&Chain::new(vec![gain(-60.0)]).unwrap())
        .unwrap();
    bench.let_in();
    // A2 eight cents sharp, with its second harmonic.
    let a2 = |from: usize, frames: usize| -> Vec<f32> {
        let hz = 110.0 * 2f64.powf(8.0 / 1200.0);
        (from..from + frames)
            .map(|i| {
                let w = 2.0 * std::f64::consts::PI * hz * i as f64 / RATE;
                (0.2 * (w.sin() + 0.5 * (2.0 * w).sin())) as f32
            })
            .collect()
    };
    // The level of the second half of a render, past the ramps; at most 8192 frames a call.
    let level = |input: Vec<f32>| {
        let output: Vec<f32> = input.chunks(8192).flat_map(|c| bench.render(c)).collect();
        rms(&output[output.len() / 2..])
    };
    assert!(level(a2(0, 9600)) < 1e-3, "the quiet chain alone");
    assert_eq!(contract.tuner_reading(), Ok(None), "nothing heard yet");
    let mut settings = TunerSettings::default();
    settings.set(descriptor(parameters::TUNER_TONE), -6.0);
    contract.set_tuner(true, &settings).unwrap();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut fed = 0;
    let reading = loop {
        if let Some(heard) = contract.tuner_reading().unwrap() {
            break heard.reading;
        }
        assert!(std::time::Instant::now() < until, "no note locked in 5 s");
        bench.render(&a2(fed, 1024));
        fed += 1024;
        std::thread::sleep(std::time::Duration::from_micros(21_333));
    };
    assert_eq!(reading.note, 45, "{reading:?}");
    assert!((reading.cents - 8.0).abs() < 1.0, "{reading:?}");
    // The base note of a sawtooth, the tone at -6 dB and the note -12 dB down: 0.125 at its peak,
    // 0.072 RMS.
    let tone = level(a2(fed, 24_000));
    assert!(tone > 0.05, "the tone alone: {tone}");
    // The tone at its lowest: what is left is what plays under it.
    settings.set(descriptor(parameters::TUNER_TONE), -60.0);
    let dry = rms(&a2(0, 24_000)[12_000..]);
    for (under, expected) in [
        (parameters::UNDER_NOTHING, 0.0),
        (parameters::UNDER_GUITAR, dry),
        (parameters::UNDER_CHAIN, 0.0),
    ] {
        settings.set(descriptor(parameters::TUNER_UNDER), under);
        contract.set_tuner(true, &settings).unwrap();
        level(a2(0, 24_000));
        let heard = level(a2(0, 24_000));
        assert!((heard - expected).abs() < 0.005, "under {under}: {heard}");
    }
    contract.set_tuner(false, &settings).unwrap();
    assert!(
        level(a2(0, 9600)) < 1e-3,
        "off: the quiet chain alone again"
    );
}
