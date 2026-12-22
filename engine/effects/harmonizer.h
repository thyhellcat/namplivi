#pragma once
#include "../processing_node.h"
#include "text.h"
#include <array>
#include <cmath>
#include <memory>
#include <stdexcept>
#include <string_view>

namespace namplivi {
inline constexpr uint32_t HarmonizerParameterCount=12;
// The lowest note the block finds, G sharp 1, and the highest the lowest note harmonized may be, the E of a
// guitar's 24th fret: MIDI numbers.
inline constexpr int HarmonizerLowestFound=32,HarmonizerHighestLowest=88;
enum class HarmonizerScale { Major=0,NaturalMinor=1,Dorian=2,HarmonicMinor=3 };
inline uint32_t harmonizerParameterSlot(std::string_view id) {
    if(id=="harmonizer.tonic")return HarmonizerTonic;
    if(id=="harmonizer.scale")return HarmonizerScaleIndex;
    if(id=="harmonizer.interval")return HarmonizerInterval;
    if(id=="harmonizer.direction")return HarmonizerBelow;
    if(id=="harmonizer.mix.percent")return HarmonizerMixPercent;
    if(id=="harmonizer.lowest.note")return HarmonizerLowestNote;
    if(id=="harmonizer.just")return HarmonizerJust;
    if(id=="harmonizer.reference.hz")return HarmonizerReferenceHz;
    if(id=="harmonizer.glide.ms")return HarmonizerGlideMs;
    if(id=="harmonizer.tone.db")return HarmonizerToneDb;
    if(id=="harmonizer.formants")return HarmonizerFormants;
    if(id=="harmonizer.detect.clean")return HarmonizerDetectClean;
    throw std::invalid_argument(npl::tr("Unknown harmonizer parameter identifier."));
}
// The tonic is a note from C, 0, to B, 11; the interval its musical number, a third being 3; the
// direction 0 above the note played, 1 below; the lowest note harmonized a MIDI number; just intervals 1, the
// equal temperament 0; the reference pitch the frequency of A 4, in hertz; the glide, the time the voice
// takes from one note to the next, up to HarmonizerLongestGlideMs, 0 for a jump; the tone, what the voice's
// highs are raised by, lowered below 0, up to HarmonizerToneMostDb either way; the formants corrected, 1, or
// not, 0; the notes recognized on the chain's input, the block's sidechain, 1, or on the sound it receives, 0.
inline constexpr double HarmonizerLongestGlideMs=1000,HarmonizerToneMostDb=12;
inline bool validHarmonizerParameters(const NodeParameters& v) noexcept {
    const auto whole=[&](uint32_t slot,int least,int most) {return v[slot]>=least && v[slot]<=most && v[slot]==static_cast<int>(v[slot]);};
    return whole(HarmonizerTonic,0,11) && whole(HarmonizerScaleIndex,0,3) && whole(HarmonizerInterval,3,6) && whole(HarmonizerBelow,0,1)
        && whole(HarmonizerLowestNote,HarmonizerLowestFound,HarmonizerHighestLowest) && whole(HarmonizerJust,0,1)
        && v[HarmonizerReferenceHz]>=392 && v[HarmonizerReferenceHz]<=494
        && v[HarmonizerMixPercent]>=0 && v[HarmonizerMixPercent]<=100 && v[HarmonizerGlideMs]>=0 && v[HarmonizerGlideMs]<=HarmonizerLongestGlideMs
        && std::abs(v[HarmonizerToneDb])<=HarmonizerToneMostDb && whole(HarmonizerFormants,0,1) && whole(HarmonizerDetectClean,0,1);
}
// How far, in semitones, the voice is from `note`, a MIDI number: the interval counted along the scale.
// A note outside the scale takes the interval of the note of the scale just under it.
inline int harmonizerSemitones(int note,int tonic,HarmonizerScale scale,int interval,bool below) noexcept {
    constexpr std::array<std::array<int,7>,4> Scales{{{0,2,4,5,7,9,11},{0,2,3,5,7,8,10},{0,2,3,5,7,9,10},{0,2,3,5,7,8,11}}};
    const auto& notes=Scales[static_cast<size_t>(scale)];
    const int above=((note-tonic)%12+12)%12;
    int degree=6;while(notes[static_cast<size_t>(degree)]>above)--degree;
    const int other=degree+(below ? 1-interval : interval-1),octave=other<0 ? -1 : other/7;
    return notes[static_cast<size_t>(other-7*octave)]+12*octave-notes[static_cast<size_t>(degree)];
}
// The pure ratio of the interval `interval` that the scale makes `semitones` wide, in semitones, below
// when negative: 5/4 for a major third. A width no scale gives the interval stays as it is.
inline double harmonizerJustSemitones(int interval,int semitones) noexcept {
    struct Ratio {int interval,semitones;double ratio;};
    constexpr std::array<Ratio,10> Ratios{{{3,3,6./5},{3,4,5./4},{4,4,32./25},{4,5,4./3},{4,6,45./32},{5,6,64./45},{5,7,3./2},{5,8,25./16},{6,8,8./5},{6,9,5./3}}};
    const int width=semitones<0 ? -semitones : semitones;
    for(const auto& r:Ratios)if(r.interval==interval && r.semitones==width)return (semitones<0 ? -12 : 12)*std::log2(r.ratio);
    return semitones;
}
}

namespace namplivi::effects {
// Implemented in effects/harmonizer.cpp. 8..192 kHz, 32..256 frames, one or two channels, which share
// one voice. No allocation, lock or I/O in process.
std::unique_ptr<ProcessingNode> createHarmonizer(const PrepareSpec&,const NodeParameters& initial);
}
