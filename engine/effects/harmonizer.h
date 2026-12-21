#pragma once
#include "../processing_node.h"
#include "text.h"
#include <array>
#include <memory>
#include <stdexcept>
#include <string_view>

namespace namplivi {
inline constexpr uint32_t HarmonizerParameterCount=5;
enum class HarmonizerScale { Major=0,NaturalMinor=1 };
inline uint32_t harmonizerParameterSlot(std::string_view id) {
    if(id=="harmonizer.tonic")return HarmonizerTonic;
    if(id=="harmonizer.scale")return HarmonizerScaleIndex;
    if(id=="harmonizer.interval")return HarmonizerInterval;
    if(id=="harmonizer.direction")return HarmonizerBelow;
    if(id=="harmonizer.mix.percent")return HarmonizerMixPercent;
    throw std::invalid_argument(npl::tr("Unknown harmonizer parameter identifier."));
}
// The tonic is a note from C, 0, to B, 11; the interval its musical number, a third being 3; the
// direction 0 above the note played, 1 below.
inline bool validHarmonizerParameters(const NodeParameters& v) noexcept {
    const auto whole=[&](uint32_t slot,int least,int most) {return v[slot]>=least && v[slot]<=most && v[slot]==static_cast<int>(v[slot]);};
    return whole(HarmonizerTonic,0,11) && whole(HarmonizerScaleIndex,0,1) && whole(HarmonizerInterval,3,6) && whole(HarmonizerBelow,0,1)
        && v[HarmonizerMixPercent]>=0 && v[HarmonizerMixPercent]<=100;
}
// How far, in semitones, the voice is from `note`, a MIDI number: the interval counted along the scale.
// A note outside the scale takes the interval of the note of the scale just under it.
inline int harmonizerSemitones(int note,int tonic,HarmonizerScale scale,int interval,bool below) noexcept {
    constexpr std::array<std::array<int,7>,2> Scales{{{0,2,4,5,7,9,11},{0,2,3,5,7,8,10}}};
    const auto& notes=Scales[static_cast<size_t>(scale)];
    const int above=((note-tonic)%12+12)%12;
    int degree=6;while(notes[static_cast<size_t>(degree)]>above)--degree;
    const int other=degree+(below ? 1-interval : interval-1),octave=other<0 ? -1 : other/7;
    return notes[static_cast<size_t>(other-7*octave)]+12*octave-notes[static_cast<size_t>(degree)];
}
}

namespace namplivi::effects {
// Implemented in effects/harmonizer.cpp. 8..192 kHz, 32..256 frames, one or two channels, which share
// one voice. No allocation, lock or I/O in process.
std::unique_ptr<ProcessingNode> createHarmonizer(const PrepareSpec&,const NodeParameters& initial);
}
