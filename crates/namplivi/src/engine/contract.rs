//! The engine contract: everything the application asks of an engine, whichever branch plays it.
//!
//! The local branch is [`super::Engine`], the DLL in this process. The local audio driver (listing
//! devices, opening, letting the sound in, cutting, stopping) is not part of the contract: only the
//! local engine has a driver of its own to hold.
//!
//! Every call may block, except [`Contract::features`], [`Contract::poll`], [`Contract::levels`],
//! [`Contract::lane_level`], [`Contract::harmonizer_note`], [`Contract::block_costs`], [`Contract::rate`] and [`Contract::uncorrected`];
//! a branch says which of its calls the UI thread may make.

use namplivi_core::chain::{Chain, NodeId};
use namplivi_core::levels::{LaneLevel, Levels};
use namplivi_core::loudness::Uncorrected;
use namplivi_core::meter::{BlockCost, Snapshot};
use namplivi_core::tuner::{Heard, TunerSettings};

use super::{Failure, LevelReader, ParameterTelemetry, RateInfo, Telemetry};

pub trait Contract: Send + Sync {
    /// The `NAMPLIVI_FEATURE_*` bits: what this engine can play.
    fn features(&self) -> u32;

    /// Publishes `chain`, loading its models, and returns once the audio plays it. A failure to
    /// load is [`Failure::Error`], in the engine's words; [`Failure::Cancelled`] when a newer
    /// request made it stale.
    fn publish(&self, chain: &Chain) -> Result<(), Failure>;

    /// The blocks whose model Normalized cannot correct, in the plan last published. Never blocks.
    fn uncorrected(&self) -> Vec<Uncorrected>;

    /// Sends the parameter values of `chain` to the plan that plays, without loading or
    /// rebuilding anything. `Ok(false)` when there is no such plan, or a newer one is being
    /// published: that one carries the values.
    fn update_parameters(&self, chain: &Chain) -> Result<bool, String>;

    /// The engine's counters; `None` while they cannot be read.
    fn poll(&self) -> Option<Telemetry>;

    /// What the sound did since `reader` last asked; `None` when the engine does not tell.
    fn levels(&self, reader: LevelReader) -> Option<Levels>;

    /// What the blocks of `lane` gave since the plan last published plays; `None` when that plan has
    /// no such lane, or the engine does not tell.
    fn lane_level(&self, lane: NodeId) -> Option<LaneLevel>;

    /// The note, a MIDI number, that the harmonizer `block` of the plan last published recognizes
    /// now; `None` while it recognizes none, when that plan has no such harmonizer, or the engine
    /// does not tell.
    fn harmonizer_note(&self, block: NodeId) -> Option<i32>;

    /// What each block of the chain that plays costs, empty when none plays; `None` while it cannot be
    /// read.
    fn block_costs(&self) -> Option<Vec<BlockCost>>;

    /// The device's rate, the chain's and the resampling boundary between them, as they stand
    /// since the device opened; `None` before it opened.
    fn rate(&self) -> Option<RateInfo>;

    /// The parameter telemetry of the plan last published; `None` on an error.
    fn parameter_poll(&self) -> Option<ParameterTelemetry>;

    /// Asks for five seconds of measurement of the block `node`, for the plan published at
    /// `revision` with the parameters of `sequence`; the request's id. [`Failure::Cancelled`]: the
    /// engine plays another publication by now.
    fn meter_start(&self, node: &str, revision: u64, sequence: u64) -> Result<u64, Failure>;

    /// Cancels the measurement `id`: no effect once its result is final.
    fn meter_cancel(&self, id: u64) -> Result<(), Failure>;

    /// The latest measurement's report.
    fn meter_poll(&self) -> Result<Snapshot, String>;

    /// Turns the tuner on, forgetting the last note, or off, with `settings`. It hears the input
    /// before the chain and plays its reference tone at the output.
    fn set_tuner(&self, on: bool, settings: &TunerSettings) -> Result<(), String>;

    /// What the tuner heard last, and what is worth telling of it: `None` before a first note.
    fn tuner_reading(&self) -> Result<Option<Heard>, String>;
}
