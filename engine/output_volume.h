#pragma once
#include "gain.h"
#include <cmath>

namespace namplivi {
// The volume of the whole chain, between the filter against a constant offset and the final ceiling:
// lowered, it ends the clipping. It belongs to the output, not to a plan, so that the sound goes from
// one plan's volume to the next one's. Audio thread.
class OutputVolume {
    double db=0;
    SmoothedGain gain;
    double rate;
public:
    static constexpr double MinimumDb=-60,MaximumDb=24;
    static bool valid(double value) noexcept { return std::isfinite(value) && value>=MinimumDb && value<=MaximumDb; }
    explicit OutputVolume(double sampleRate):gain(1,sampleRate),rate(sampleRate) {}
    // `silent`: nothing is heard, the volume is there at once.
    void set(double value,bool silent) noexcept {
        if(value==db && !silent)return;
        db=value;const double coefficient=std::pow(10.0,db/20);
        if(silent)gain=SmoothedGain(coefficient,rate);else gain.setTarget(coefficient);
    }
    double next() noexcept { return gain.next(); }
};
}
