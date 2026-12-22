#pragma once
#include "tail.h"
#include <array>
#include <cstdint>

namespace namplivi {
inline constexpr uint32_t MaxBlockFrames=256, MaxNodeParameters=32;
// The kinds of block, as a plan numbers them. A new one is added here, to the switches over them, which
// do not compile without it, and to what engine.cpp reads and prepares.
enum ProcessorKind : int { NamBlock=0,BoostBlock=1,DelayBlock=2,ReverbBlock=3,CompressorBlock=4,NoiseGateBlock=5,
    PedalCompressorBlock=6,ConvolutionBlock=7,ModulationBlock=8,EqualizerBlock=9,StereoWidenerBlock=10,PitchBlock=11,HarmonizerBlock=12 };
inline constexpr int LastProcessorKind=HarmonizerBlock;
// What a processor still has of the sound it received, which a change of chain has to know.
enum class Memory {
    // Nothing that lasts beyond the 5 ms ramps: what it gives follows what it receives.
    None,
    // It gives back later what it received: a step in what enters it would be heard after the ramps,
    // so that what enters it ramps as well.
    Delays,
    // The same, and it goes on sounding by itself: when blocks change order, the others move.
    Rings,
};
struct PrepareSpec { double sampleRate=48000;uint32_t maxBlockFrames=128,channels=1; };
using NodeParameters=std::array<double,MaxNodeParameters>;
// Stable built-in slots, in physical units. Other processor types may define
// their own slots; externally only string IDs are persisted, never these slots.
enum NamParameterSlot : uint32_t { GainDb=0,
    ToneEnabled=3,ToneBass=4,ToneMiddle=5,ToneTreble=6,IrEnabled=7,OutputMode=8,OutputGainDb=9,
    OutputCoefficient=10, // Derived by control from verified model metadata; never public/persisted.
    NamMixPercent=11,
    InputCalibrationDb=12 }; // Derived by control as OutputCoefficient, with the machine's sound settings.
enum LaneParameterSlot : uint32_t { LaneGainDb=0,LanePan=1,LaneInvert=2,LaneMute=3,LaneSolo=4,LaneDelayMs=5,
    // Supplied by the plan, never persisted: what the section aligns the lane by.
    LaneCompensationFrames=6,LaneCompensationInvert=7 };
enum ParallelParameterSlot : uint32_t { ParallelCompensate=0 };
enum DelayParameterSlot : uint32_t { DelayTimeMs=0,DelayFeedbackPercent=1,DelayMixPercent=2,DelayModeIndex=3,DelayWidthPercent=4,
    DelayRightFirst=5,DelaySpreadMs=6,DelayRightAhead=7,
    // Tempo sync: the time is a note value at the host's tempo, or at the block's own without one.
    DelaySync=8,DelayDivision=9,DelayTempoBpm=10,
    // The repeats' EQ, in the write path: each repeat passes it once more.
    DelayLowCutHz=11,DelayHighCutHz=12,DelayLowShelfHz=13,DelayLowShelfDb=14,DelayMidHz=15,DelayMidDb=16,DelayMidQ=17,
    DelayHighShelfHz=18,DelayHighShelfDb=19,
    // The loop model's drive and level, when the delay has one.
    DelayModelInputDb=20,DelayModelOutputDb=21 };
enum ReverbParameterSlot : uint32_t { ReverbDecayPercent=0,ReverbDampingPercent=1,ReverbMixPercent=2,ReverbTypeIndex=3,ReverbWidthPercent=4 };
enum NoiseGateParameterSlot : uint32_t { NoiseGateThresholdDb=0,NoiseGateReleaseMs=1,NoiseGateHoldMs=2,NoiseGateRangeDb=3 };
enum ConvolutionParameterSlot : uint32_t { ConvolutionLevelDb=0,ConvolutionMixPercent=1 };
enum ModulationParameterSlot : uint32_t { ModulationTypeIndex=0,ModulationRateHz=1,ModulationDepthPercent=2,ModulationMixPercent=3,
    ModulationFeedbackPercent=4,ModulationManualMs=5,ModulationStagesIndex=6,ModulationWidthPercent=7,ModulationAgePercent=8,
    ModulationDrivePercent=9,ModulationCompanderPercent=10 };
// Six bands, then the widths of the four between the shelves.
enum EqualizerParameterSlot : uint32_t { EqualizerFirstHz=0,EqualizerFirstDb=6,EqualizerFirstQ=12 };
enum StereoWidenerParameterSlot : uint32_t { StereoWidenerWidthPercent=0,StereoWidenerSplitHz=1 };
enum PitchParameterSlot : uint32_t { PitchSemitones=0,PitchWindowMs=1,PitchMixPercent=2,PitchAttackAligned=3 };
enum HarmonizerParameterSlot : uint32_t { HarmonizerTonic=0,HarmonizerScaleIndex=1,HarmonizerInterval=2,HarmonizerBelow=3,HarmonizerMixPercent=4,HarmonizerLowestNote=5,HarmonizerJust=6,HarmonizerReferenceHz=7,
    HarmonizerGlideMs=8,HarmonizerToneDb=9,HarmonizerFormants=10,HarmonizerDetectClean=11 };
enum CompressorParameterSlot : uint32_t { CompressorThresholdDb=0,CompressorRatio=1,CompressorAttackMs=2,CompressorReleaseMs=3,CompressorOutputGainDb=4,CompressorMixPercent=5 };
struct ProcessBlock {
    const double* const* input=nullptr;
    double* const* output=nullptr;
    uint32_t channels=1,frames=0;
    // Optional detector input with the same channels/frames. The engine gives a harmonizer the chain's
    // input, as late as the sound that reaches it; the other effects ignore it, as their own test
    // harnesses show.
    const double* const* sidechain=nullptr;
    // The host's tempo in beats per minute, 0 when it gives none: a synced delay follows it.
    double tempoBpm=0;
};
// Construction/preparation/destruction belong to the control thread. No reset,
// buffer growth, allocation, lock, I/O or host callback is allowed in process.
// A processor must contain any third-party exceptions and return false on fault.
// Inputs and outputs may alias. Each surviving instance is rendered once only.
class ProcessingNode {
public:
    virtual ~ProcessingNode()=default;
    virtual bool process(const ProcessBlock&,const NodeParameters&) noexcept=0;
    virtual uint32_t latencyFrames() const noexcept { return 0; }
    // Audio thread, between two blocks: goes on from the state of `previous`, the instance that
    // played the same block, of the same type, until now and plays no more. It allocates and frees
    // nothing: what is large is exchanged. False, nothing touched: the state stays apart, and the
    // engine crosses over from one instance to the other.
    virtual bool takeOver(ProcessingNode& previous) noexcept { (void)previous;return false; }
    // Audio thread, after process: the note it recognizes now, a MIDI number, -1 for none. A harmonizer's
    // alone; the engine tells it (namplivi_harmonizer_note).
    virtual int32_t heardNote() const noexcept { return -1; }
    // Whether an instance that takes over, at the values `next`, from one at the values `previous` reads
    // its state elsewhere, so that it jumps: the block then passes through its dry input.
    virtual bool takesOverElsewhere(const NodeParameters& previous,const NodeParameters& next) const noexcept { (void)previous;(void)next;return false; }
    // Pure, so that a new block states its own: left out, it would click or lose its echoes.
    virtual Memory memory() const noexcept=0;
    // The block's tail at these values, which the plugin's host is told. Pure, so that a new block
    // states its own. Called by control while the audio thread processes: it reads only what never
    // changes after preparation. No allocation either: the audio thread calls it too.
    virtual Tail tail(const NodeParameters&,const TailQuery&) const noexcept=0;
};
}
