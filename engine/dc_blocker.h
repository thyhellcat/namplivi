#pragma once
#include "rate_boundary.h"
#include "tail.h"
#include <cmath>

namespace namplivi {
// Takes the constant offset out of the chain's output, one channel: a first-order high-pass whose
// corner is at 5 Hz at the chain's rate, under the audible band. Audio thread; it adds no delay.
class DcBlocker {
    // The bilinear transform of the corner, prewarped: tan(pi*5/rate) by its series, so that every
    // compiler and every C library gives the same coefficients.
    static constexpr double Angle=3.14159265358979323846*5/ChainSampleRate;
    static constexpr double Corner=Angle*(1+Angle*Angle/3);
    static constexpr double Level=1/(1+Corner),Pole=(1-Corner)/(1+Corner);
    double input=0,output=0;
public:
    double next(double sample) noexcept {
        output=Level*(sample-input)+Pole*output;input=sample;
        // A sample that is not finite would stay in the filter for good.
        const double result=output;
        if(!std::isfinite(result))clear();
        return result;
    }
    static double tailSeconds(double fallDb) noexcept { return decaySeconds(Pole,1/ChainSampleRate,fallDb); }
    void clear() noexcept { input=output=0; }
};
}
