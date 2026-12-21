//! The level told of the output, and the general volume lowered by as much as it clips, through the
//! engine, on recorded playing.

use namplivi_core::chain::{Chain, Node, Processor};
use namplivi_core::output_level::{CEILING, OutputLevel, checked_text};
use namplivi_core::parameters;
use namplivi_core::platform::Platform;
use namplivi_core::session::{ParameterAddress, Session};
use namplivi_core::text::with_locale;

use super::contract_suite::{BLOCK, RATE};
use super::supplied_presets::guitar;
use super::{Contract, Engine, LevelReader};

/// The samples between two readings: the most the engine takes at once here.
const PERIOD: usize = 8192;

/// The highest sample of `input` through the engine, on either side, its output read as it plays.
fn play(engine: &Engine, session: &Session, output: &mut OutputLevel, input: &[f32]) -> f64 {
    let mut highest = 0f32;
    for input in input.chunks(PERIOD) {
        let (left, right) = engine.process_stereo(input).unwrap();
        for sample in left.into_iter().chain(right) {
            highest = highest.max(sample.abs());
        }
        let levels = engine.levels(LevelReader::LOG).unwrap();
        output.read(session, &levels, true, false);
    }
    f64::from(highest)
}

#[test]
fn one_correction_ends_the_clipping_of_the_same_playing() {
    let Some(dll) = crate::engine_dll::engine_or_skip() else {
        return;
    };
    let engine = Engine::load(&dll).unwrap();
    engine.offline(RATE, BLOCK).unwrap();
    let guitar = guitar();
    let silence = vec![0f32; 4 * PERIOD];
    for (gain, volume) in [(24.0, 0.0), (18.0, 6.0), (24.0, 12.0)] {
        let mut boost = Node::block_of(Processor::Gain, "Boost");
        let descriptor = parameters::find(&boost, parameters::GAIN).unwrap();
        boost.parameters.set(descriptor, gain);
        let chain = Chain::new(vec![boost]).unwrap().with_volume(volume);
        let mut session = Session::new(chain);
        let mut output = OutputLevel::default();
        engine.publish(session.chain()).unwrap();
        engine.let_in().unwrap();
        play(&engine, &session, &mut output, &silence);
        let highest = play(&engine, &session, &mut output, &guitar);
        // The ceiling itself is what a sample cut comes out at.
        assert!((highest - CEILING).abs() < 1e-6, "{highest} at {gain} dB");

        let next = output.correction(&session).expect("an overshoot");
        session
            .set_parameter(ParameterAddress::VOLUME, next)
            .unwrap();
        output.corrected();
        engine.publish(session.chain()).unwrap();
        play(&engine, &session, &mut output, &silence);
        let highest = play(&engine, &session, &mut output, &guitar);
        let under = 20.0 * (CEILING / highest).log10();
        assert!(
            (0.99..1.11).contains(&under),
            "{under} dB under the ceiling, from {volume} to {next} dB"
        );
        assert_eq!(output.correction(&session), None);
    }
}

/// The number in what a check says, read back from its sentence.
fn told(over: f64, before: &str, after: &str) -> f64 {
    let said = with_locale("en", || checked_text(over, Platform::Windows)).text;
    let number = said
        .strip_prefix(before)
        .and_then(|rest| rest.split_once(after))
        .unwrap_or_else(|| panic!("{said}"));
    number.0.parse().unwrap()
}

#[test]
fn the_margin_told_added_to_the_general_volume_brings_the_same_playing_to_the_ceiling() {
    let Some(dll) = crate::engine_dll::engine_or_skip() else {
        return;
    };
    let engine = Engine::load(&dll).unwrap();
    engine.offline(RATE, BLOCK).unwrap();
    let guitar = guitar();
    let silence = vec![0f32; 4 * PERIOD];
    // A listening of its own on `session`, the sound of before left out as the application does.
    let check = |session: &Session, playing: &[f32]| {
        let mut output = OutputLevel::default().from_here();
        engine.publish(session.chain()).unwrap();
        engine.let_in().unwrap();
        play(&engine, session, &mut output, &silence);
        assert!(output.hears());
        let highest = play(&engine, session, &mut output, playing);
        (output.over(session).expect("a level"), highest)
    };
    for volume in [-20.0, -7.3] {
        let boost = Node::block_of(Processor::Gain, "Boost");
        let chain = Chain::new(vec![boost]).unwrap().with_volume(volume);
        let mut session = Session::new(chain);
        let (over, highest) = check(&session, &guitar);
        let margin = told(over, "Peak ", " dB below clipping.");
        let measured = 20.0 * (CEILING / highest).log10();
        assert!(
            (0.0..0.11).contains(&(measured - margin)),
            "{measured}, told {margin}"
        );
        assert_eq!(session.chain().volume(), volume);

        let volume = volume + margin;
        session
            .set_parameter(ParameterAddress::VOLUME, volume)
            .unwrap();
        let (_, highest) = check(&session, &guitar);
        let under = 20.0 * (CEILING / highest).log10();
        assert!((0.0..0.11).contains(&under), "{under} dB under the ceiling");

        // Past the ceiling, the sound itself no longer tells by how much: the overshoot does.
        session
            .set_parameter(ParameterAddress::VOLUME, volume + 5.0)
            .unwrap();
        let (over, highest) = check(&session, &guitar);
        assert!((highest - CEILING).abs() < 1e-6, "{highest}");
        let clips = told(over, "The output clips by ", " dB.");
        assert!((clips - 5.0).abs() < 0.11, "{clips}");
    }
}
