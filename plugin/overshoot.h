#pragma once
// How far the instance's output goes over the ceiling, and when to say it. The rule is the
// application's (crates/namplivi-core/src/output_level.rs), so that a chain is announced alike in both;
// fixtures/plugin/overshoot.json holds the two to the same readings.
#include "levels.h"
#include <algorithm>
#include <cmath>
#include <optional>

namespace npl {

// The highest overshoot heard, held since the last change to the chain. One thread reads it.
class Overshoot {
public:
    struct Reading {
        double peak=0;          // The chain's, since the reading before, ahead of the volume.
        double volumeDb=0;      // The host's "Output volume".
        double playedSeconds=0; // Only grows.
        bool cut=false;         // The output is muted: nothing of the peak was heard.
    };
    // Another chain, or another level into it: what was held says nothing of it.
    void changed() { held.reset();announced.reset();phase=Phase::Changed; }
    void read(const Reading& reading) {
        // Lowered, the volume lowers what was heard; raised, it does not raise it: automated, it would
        // give a loud passage the volume of a quiet one.
        if(held)*held+=std::min(0.,reading.volumeDb-volume);
        // Lowered to where nothing is over, the overshoot is corrected.
        if(!over())announced.reset();
        // At the lowest volume of the period, for the same reason.
        const double quietest=std::min(volume,reading.volumeDb);
        volume=reading.volumeDb;now=false;
        if(phase==Phase::Settled && !reading.cut && reading.peak>0) {
            const double peak=20*std::log10(reading.peak/namplivi::OutputCeiling)+quietest;
            held=std::max(held.value_or(peak),peak);now=peak>0;
        }
        // The first sound after a change may still be of before it.
        if(phase==Phase::Changed) {phase=Phase::Given;played=reading.playedSeconds;}
        else if(phase==Phase::Given && reading.playedSeconds!=played)phase=Phase::Settled;
    }
    // The overshoot held, in decibels rounded up to the tenth; none under the ceiling.
    std::optional<double> over() const { return held && *held>0 ? std::optional(steps(*held)/StepsPerDecibel) : std::nullopt; }
    // The overshoot to announce after this reading, which then counts as announced: the first one, then
    // only one worse by a decibel than the number last announced, while the output is over.
    std::optional<double> toAnnounce() {
        if(!now)return std::nullopt;
        const double next=steps(*held);
        if(announced && next<*announced+Worse*StepsPerDecibel)return std::nullopt;
        announced=next;return next/StepsPerDecibel;
    }
    // The last one given to announce was not said: the next one is the first.
    void notAnnounced() { announced.reset(); }

private:
    static constexpr double StepsPerDecibel=10,Worse=1;
    // What floating point adds to a whole number of steps is no step more.
    static double steps(double decibels) { return std::ceil(decibels*StepsPerDecibel-1e-6); }
    enum class Phase { Changed, Given, Settled };
    Phase phase=Phase::Changed;
    double played=0,volume=0;
    std::optional<double> held; // Decibels over the ceiling, negative under it.
    std::optional<double> announced; // In steps.
    bool now=false; // The last reading was over.
};

}
