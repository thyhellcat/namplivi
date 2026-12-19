#pragma once
#include <algorithm>
#include <cmath>
#include <limits>

// How long a chain goes on sounding once its input stops, which the plugin tells its host.
namespace namplivi {
// Under this level at the chain's output, in dBFS, the sound counts as finished.
inline constexpr double TailSilenceDb=-100;
// What a block answers about its tail. An endless one has TailForever seconds; a block that lets
// nothing through has TailMuted as its gain.
struct Tail {
    // How long the block goes on sounding once its input stops.
    double seconds=0;
    // How much louder than it came in a quiet sound may leave the block, in dB: what the blocks
    // before this one have to fall by, on top of the rest.
    double gainDb=0;
};
inline constexpr double TailForever=std::numeric_limits<double>::infinity(),TailMuted=-std::numeric_limits<double>::infinity();
struct TailQuery {
    // How far the block's sound has to fall, from full scale at its input, to leave the chain
    // under TailSilenceDb; above zero.
    double fallDb=-TailSilenceDb;
    // The host's tempo, 0 without one, as in ProcessBlock.
    double tempoBpm=0;
};
inline double tailDecibels(double gain) noexcept {return 20*std::log10(gain);}
// A sound multiplied by `gain` every `pass` seconds.
inline double decaySeconds(double gain,double pass,double fallDb) noexcept {
    if(fallDb<=0 || gain<=0)return 0;
    if(gain>=1)return TailForever;
    return pass*std::ceil(fallDb/-tailDecibels(gain));
}
// A loop of gain `gain` and length `pass`: a held note builds it up to 1/(1-gain) of its level,
// from which it then falls.
inline double loopSeconds(double gain,double pass,double fallDb) noexcept {
    return gain>=1 ? decaySeconds(gain,pass,fallDb) : decaySeconds(gain,pass,fallDb-tailDecibels(1-gain));
}
// The modulus of the slowest pole of a second-order filter, 1 + a1 z^-1 + a2 z^-2.
inline double slowestPole(double a1,double a2) noexcept {
    const double square=a1*a1-4*a2;
    return square<0 ? std::sqrt(a2) : (std::abs(a1)+std::sqrt(square))/2;
}
}
