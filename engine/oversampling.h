// A NAM model computed at 2, 4 or 8 times the chain's rate, so that the harmonics its saturation makes
// above half the chain's rate are filtered out instead of folding back among the notes. The model
// never runs at another rate than its own: a convolution whose dilations were stretched by N is N
// copies of it as it is, each given one sample in N.
//
// From the TONE3000 plugin: the copies on interleaved samples (plugin/src/NamEngine.cpp) and the
// half-band filters (plugin/include/ChainOversampler.h), whose coefficients come from
// DLC86/NAM-Oversampler's fork of AudioDSPTools.
//
// MIT License
// Copyright (c) 2026 TONE3000.
// Copyright (c) 2023 Steven Atkinson.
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
#include "processing_node.h"
#include <NAM/dsp.h>
#include <array>
#include <memory>
#include <string>
#include <utility>
#include <vector>

namespace namplivi {
inline constexpr int MaximumOversampling=8;
// Whether N copies of a model of this architecture, each given one sample in N, make that model at N
// times the rate: each must be made of convolutions and of functions of one sample. An LSTM goes from
// each sample to the next.
inline bool splitsInTime(const std::string& architecture) noexcept {
    return architecture=="WaveNet" || architecture=="ConvNet" || architecture=="Linear";
}

// Up to three half-band stages in a row, each two cascades of first-order all-pass filters. They change
// no level below their cut-off, reject more than 90 dB above, and delay less than a filter of linear
// phase would.
class HalfBands {
    static constexpr int Sections=6,MaximumStages=3;
    // The two cascades of a stage, side by side.
    static constexpr double Coefficients[Sections][2]{
        {0.036681502163648017,0.13654762463195771},{0.2746317593794541,0.42313861743656667},
        {0.56109896978791948,0.6775400499741616},{0.769741833862266,0.839889624849638},
        {0.8922608180038789,0.9315419599631839},{0.962094548378084,0.9878163707328971}};
    struct Stage {
        double in[Sections][2]{},out[Sections][2]{};
        void next(double (&value)[2]) noexcept {
            for(int s=0;s<Sections;++s)for(int c=0;c<2;++c) {
                const double y=Coefficients[s][c]*(value[c]-out[s][c])+in[s][c];
                in[s][c]=value[c];out[s][c]=y;value[c]=y;
            }
        }
    };
    using Buffer=std::array<double,size_t(MaxBlockFrames)*MaximumOversampling>;
    int stages=0;
    std::array<Stage,MaximumStages> up{},down{};
    Buffer spare{};
public:
    explicit HalfBands(int factor=1) noexcept { for(;factor>1;factor/=2)++stages; }
    // `frames` samples of `in` become as many times the factor in `out`, which is not `in`.
    void raise(const double* in,double* out,uint32_t frames) noexcept {
        // The last stage writes `out`, each one before it the buffer the next does not write.
        for(int s=0;s<stages;++s,frames*=2) {
            double* to=(stages-s)%2 ? out : spare.data();
            for(uint32_t i=0;i<frames;++i) {
                double pair[]{in[i],in[i]};up[size_t(s)].next(pair);
                to[2*i]=pair[0];to[2*i+1]=pair[1];
            }
            in=to;
        }
    }
    // The way back: `frames` counts what `out` receives. `samples` is written over.
    void lower(double* samples,double* out,uint32_t frames) noexcept {
        for(int s=stages-1;s>=0;--s) {
            double* to=s==0 ? out : samples;const uint32_t count=frames<<s;
            for(uint32_t i=0;i<count;++i) {
                double pair[]{samples[2*i+1],samples[2*i]};down[size_t(s)].next(pair);
                to[i]=.5*(pair[0]+pair[1]);
            }
        }
    }
    // What raising then lowering delays the low and middle notes by, in frames of the chain; the
    // highest ones come a little later still.
    static constexpr double delay(int factor) noexcept {
        double stage=0,sum=0;
        for(const auto& pair:Coefficients)for(const double a:pair)stage+=(1-a)/(1+a);
        for(;factor>1;factor/=2,stage/=2)sum+=stage;
        return sum;
    }
    // How long the filters ring before and after a model, until a sound has fallen by `fallDb`.
    static double tailSeconds(int factor,double rate,double fallDb) noexcept {
        return factor==1 ? 0 : 2*decaySeconds(Coefficients[Sections-1][1],1/rate,fallDb);
    }
};

// One channel's model, its copies prepared and settled by control, and the filters around them.
class OversampledModel {
    std::vector<std::unique_ptr<nam::DSP>> copies;
    HalfBands bands;
    std::array<double,size_t(MaxBlockFrames)*MaximumOversampling> samples{};
    std::array<double,MaxBlockFrames> given{},taken{};
public:
    OversampledModel()=default;
    explicit OversampledModel(std::vector<std::unique_ptr<nam::DSP>> models):copies(std::move(models)),bands(static_cast<int>(copies.size())) {}
    int factor() const noexcept { return static_cast<int>(copies.size()); }
    // May throw what the model throws. `in` and `out` may be the same.
    void process(double* in,double* out,uint32_t frames) {
        const size_t times=copies.size();
        if(times==1) {copies[0]->process(&in,&out,static_cast<int>(frames));return;}
        bands.raise(in,samples.data(),frames);
        double* source=given.data();double* destination=taken.data();
        for(size_t copy=0;copy<times;++copy) {
            for(uint32_t i=0;i<frames;++i)given[i]=samples[i*times+copy];
            copies[copy]->process(&source,&destination,static_cast<int>(frames));
            for(uint32_t i=0;i<frames;++i)samples[i*times+copy]=taken[i];
        }
        bands.lower(samples.data(),out,frames);
    }
};

// What enters a block, through the filters its model goes through: mixed with the model's sound, the
// two stay in time at every frequency.
class OversampledPassage {
    HalfBands bands;
    std::array<double,size_t(MaxBlockFrames)*MaximumOversampling> samples{};
public:
    explicit OversampledPassage(int factor=1) noexcept:bands(factor) {}
    void process(const double* in,double* out,uint32_t frames) noexcept {bands.raise(in,samples.data(),frames);bands.lower(samples.data(),out,frames);}
};
}
