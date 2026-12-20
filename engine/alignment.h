// The delay and the polarity of a NAM model, measured by a short sweep compared with what the model
// makes of it. From the TONE3000 plugin's plugin/docs/model-latency/nam_latency.h: its sweep, its
// time-domain correlation and the thresholds it was tuned to; the delay between two frames is read
// on the interpolated correlation.
//
// MIT License
// Copyright (c) 2026 TONE3000.
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
#pragma once
#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <numbers>
#include <vector>

namespace namplivi {
// Changes whenever the way a model is measured, or what makes it unknown, changes: an alignment
// stored with another version is measured again.
inline constexpr uint32_t AlignmentMethod=1;
// The longest delay looked for, 10 ms at the chain's rate.
inline constexpr int AlignmentMaximumFrames=480;
enum class AlignmentVerdict : uint32_t {
    Known=0,
    // Nothing in the output answers the sweep clearly: a silent model, or one whose output hardly
    // follows its input.
    Unmeasurable=1,
    // Two arrivals under a millisecond apart weigh the same, often with opposite signs: which is the
    // larger changes with the level of the sweep.
    Ambiguous=2,
};
// The delay, in frames at the chain's rate, is a multiple of 1/64: a model without any has exactly 0.
struct AlignmentMeasurement {
    AlignmentVerdict verdict=AlignmentVerdict::Unmeasurable;
    double delayFrames=0;
    bool inverted=false;
};

// Plays the sweep through `model` (a nam::DSP) from rest at the chain's rate. `checkpoint` is called
// before each block, so that a cancelled load stops measuring.
template<class Model,class Checkpoint> AlignmentMeasurement measureAlignment(Model& model,Checkpoint checkpoint) {
    constexpr double rate=48000,amplitude=.1,lowHz=40,highHz=20000,pi=std::numbers::pi;
    // Margin: what the interpolation reads beyond the delays looked for.
    constexpr int sweep=4800,edge=240,block=256,margin=32,steps=64,sum=sweep+AlignmentMaximumFrames+margin;
    // Nearer than `beside`, a competitor is another arrival of the same response; further, an answer of its own.
    constexpr int beside=48;
    constexpr double answerRatio=2,arrivalRatio=1.1;
    std::vector<double> x(sum),y(sum);
    // A linear sweep, whose spectrum is flat: its correlation with the output is the model's response.
    for(int i=0;i<sweep;++i) {
        const double t=i/rate,seconds=sweep/rate;
        const int fromEnd=std::min(i,sweep-1-i);
        x[i]=amplitude*std::sin(2*pi*(lowHz*t+.5*(highHz-lowHz)/seconds*t*t))*(fromEnd<edge ? .5-.5*std::cos(pi*fromEnd/edge) : 1);
    }
    model.SetPrewarmOnReset(true);model.Reset(rate,block);
    std::array<double,block> in{},out{};double* ip=in.data();double* op=out.data();
    double mean=0;
    for(int offset=0;offset<sum;offset+=block) {
        checkpoint();
        const int frames=std::min(block,sum-offset);
        std::copy_n(x.data()+offset,frames,in.data());
        model.process(&ip,&op,frames);
        for(int i=0;i<frames;++i) {
            if(!std::isfinite(out[i]))return {};
            y[offset+i]=out[i];mean+=out[i]/sum;
        }
    }
    // A model at rest may sit on an offset, which would pull the peak towards 0.
    for(double& value:y)value-=mean;
    std::array<double,AlignmentMaximumFrames+1+2*margin> response{};
    const auto at=[&](int delay)->double& {return response[static_cast<size_t>(delay+margin)];};
    for(int delay=-margin;delay<=AlignmentMaximumFrames+margin;++delay)
        for(int i=std::max(0,-delay);i<sweep && i+delay<sum;++i)at(delay)+=x[i]*y[i+delay];
    int best=0;
    for(int delay=1;delay<=AlignmentMaximumFrames;++delay)if(std::abs(at(delay))>std::abs(at(best)))best=delay;
    const double peak=std::abs(at(best));double answer=0,arrival=0;
    for(int delay=0;delay<=AlignmentMaximumFrames;++delay) {
        const int distance=std::abs(delay-best);
        if(distance>beside)answer=std::max(answer,std::abs(at(delay)));
        else if(distance>=2)arrival=std::max(arrival,std::abs(at(delay)));
    }
    if(!(peak>0) || peak<answerRatio*answer)return {};
    if(peak<arrivalRatio*arrival)return {AlignmentVerdict::Ambiguous};
    // The response between its frames, by a sine cardinal under a Hann window.
    const auto between=[&](double delay) {
        const int whole=static_cast<int>(std::floor(delay));double value=0;
        for(int k=whole-margin+1;k<=whole+margin;++k) {
            if(k<-margin || k>AlignmentMaximumFrames+margin)continue;
            const double d=delay-k;
            value+=at(k)*(d==0 ? 1 : std::sin(pi*d)/(pi*d))*(.5+.5*std::cos(pi*d/margin));
        }
        return std::abs(value);
    };
    double delay=best,highest=between(best);
    for(int step=-steps+1;step<steps;++step) {
        const double candidate=best+static_cast<double>(step)/steps;
        if(candidate<0 || candidate>AlignmentMaximumFrames)continue;
        if(const double value=between(candidate);value>highest) {highest=value;delay=candidate;}
    }
    return {AlignmentVerdict::Known,delay,at(best)<0};
}
}
