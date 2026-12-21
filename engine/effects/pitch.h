#pragma once
#include "../processing_node.h"
#include "text.h"
#include <cmath>
#include <memory>
#include <stdexcept>
#include <string_view>

namespace namplivi {
inline constexpr uint32_t PitchParameterCount=4;
inline uint32_t pitchParameterSlot(std::string_view id) {
    if(id=="pitch.semitones")return PitchSemitones;
    if(id=="pitch.window.ms")return PitchWindowMs;
    if(id=="pitch.mix.percent")return PitchMixPercent;
    if(id=="pitch.attack.aligned")return PitchAttackAligned;
    throw std::invalid_argument(npl::tr("Unknown pitch parameter identifier."));
}
inline bool validPitchParameters(const NodeParameters& values) noexcept {
    const double window=values[PitchWindowMs];
    return values[PitchSemitones]>=-24 && values[PitchSemitones]<=24 && values[PitchMixPercent]>=0 && values[PitchMixPercent]<=100
        && (window==20 || window==30 || window==40 || window==60)
        && (values[PitchAttackAligned]==0 || values[PitchAttackAligned]==1);
}
// The delay the block declares, in frames: halfway between the freshest sound it plays, 2 ms old, and
// the window. The transposition does not change it, the window does.
inline uint32_t pitchLatencyFrames(double windowMs,double rate) noexcept {
    return (static_cast<uint32_t>(rate*.002)+static_cast<uint32_t>(rate*windowMs/1000))/2;
}
}

namespace namplivi::effects {
// Implemented in effects/pitch.cpp. 8..192 kHz, 32..256 frames, one or two channels, which share one
// reading position. latencyFrames()==pitchLatencyFrames of the window given at preparation: another
// window takes another instance. PitchAttackAligned at 0 plays an attack at once, at 1 at the declared
// delay. No allocation, lock or I/O in process.
std::unique_ptr<ProcessingNode> createPitch(const PrepareSpec&,const NodeParameters& initial);
}
