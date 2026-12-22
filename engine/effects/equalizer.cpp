// The equaliser block. Its six bands, their first frequencies and widths and their ranges come from the
// block equaliser of the TONE3000 plugin (BlockEq.cpp, commit 39e00606870ef0532c8020a029fde9e1d922106f).
// Its filters are state-variable ones (A. Simper, "Solving the continuous SVF equations using
// trapezoidal integration and equivalent currents", 2013), of the same response: what one holds goes on
// in one of another frequency without gaining level.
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

#include "equalizer.h"
#include <algorithm>
#include <array>
#include <numbers>

namespace namplivi::effects {
namespace {
constexpr double ShelfQ=.71;
// A band's filter: its frequency and damping, then how much of the sound, of the filter's band-pass and
// of its low-pass make the output. At 0 dB that is the sound alone, whatever the filter holds.
struct Shape {
    double g=0,k=0,sound=1,band=0,low=0;
};
Shape design(uint32_t band,double hz,double db,double q,double rate) noexcept {
    const double a=std::pow(10.0,db/40),g=std::tan(std::numbers::pi*std::min(hz,rate*.49)/rate);
    if(equalizerBell(band))return {g,1/(q*a),1,(a*a-1)/(q*a),0};
    if(band==0)return {g/std::sqrt(a),1/q,1,(a-1)/q,a*a-1};
    return {g*std::sqrt(a),1/q,a*a,(1-a)*a/q,1-a*a};
}
struct Filter {
    double one=0,two=0;
    double next(const Shape& s,double x) noexcept {
        const double a=1/(1+s.g*(s.g+s.k)),rest=x-two,band=a*(one+s.g*rest),low=two+s.g*band;
        one=2*band-one;two=2*low-two;
        return s.sound*x+s.band*band+s.low*low;
    }
};
using Filters=std::array<Filter,2>;
struct Band {
    double hz=0,db=0,q=0;
    Shape shape{};
    Filters filters{};
    // While a change fades in, the band as it was.
    Shape former{};
    Filters formerFilters{};
    uint32_t remaining=0;
    // A band at 0 dB whose fade is over is out of the path: it computes nothing.
    bool running=false;
};
class Equalizer final : public ProcessingNode {
    PrepareSpec spec;
    uint32_t ramp;
    std::array<Band,EqualizerBands> bands{};
    static double width(uint32_t band,const NodeParameters& values) noexcept {return equalizerBell(band) ? values[equalizerQ(band)] : ShelfQ;}
    void read(Band& band,uint32_t index,const NodeParameters& values) noexcept {
        band.hz=values[equalizerHz(index)];band.db=values[equalizerDb(index)];band.q=width(index,values);
        band.shape=design(index,band.hz,band.db,band.q,spec.sampleRate);
    }
    // A change fades in over the one that plays, from the state it has, and slowly at first: a filter moved
    // far up lets go of that state in a few samples. One that comes during a fade waits
    // for its end.
    void follow(uint32_t index,const NodeParameters& values) noexcept {
        auto& band=bands[index];
        if(band.remaining>0 || (band.hz==values[equalizerHz(index)] && band.db==values[equalizerDb(index)] && band.q==width(index,values)))return;
        band.former=band.running ? band.shape : Shape{};
        read(band,index,values);
        if(!band.running) {
            if(band.db==0)return;
            band.filters={};band.running=true;
        }
        band.formerFilters=band.filters;band.remaining=ramp;
    }
public:
    Equalizer(const PrepareSpec& prepared,const NodeParameters& initial):spec(prepared) {
        if(!std::isfinite(spec.sampleRate) || spec.sampleRate<8000 || spec.sampleRate>192000 || spec.maxBlockFrames<32
            || spec.maxBlockFrames>MaxBlockFrames || spec.channels<1 || spec.channels>2 || !validEqualizerParameters(initial))
            throw std::invalid_argument(npl::tr("The equalizer could not be prepared."));
        ramp=static_cast<uint32_t>(std::ceil(.005*spec.sampleRate));
        for(uint32_t i=0;i<EqualizerBands;++i) {read(bands[i],i,initial);bands[i].running=bands[i].db!=0;}
    }
    Memory memory() const noexcept override {return Memory::None;}
    // The bands follow one another: each rings on from where the one before has fallen.
    Tail tail(const NodeParameters& values,const TailQuery& query) const noexcept override {
        Tail result;
        for(uint32_t i=0;i<EqualizerBands;++i)result.gainDb+=std::max(0.,values[equalizerDb(i)]);
        for(uint32_t i=0;i<EqualizerBands;++i) {
            if(values[equalizerDb(i)]==0)continue;
            const auto c=design(i,values[equalizerHz(i)],values[equalizerDb(i)],width(i,values),spec.sampleRate);
            const double square=c.g*c.g,turn=c.g*c.k,scale=1+turn+square;
            result.seconds+=decaySeconds(slowestPole(2*(square-1)/scale,(1-turn+square)/scale),1/spec.sampleRate,query.fallDb+result.gainDb);
        }
        return result;
    }
    bool process(const ProcessBlock& block,const NodeParameters& values) noexcept override {
        const uint32_t n=block.frames;
        if(block.channels!=spec.channels || n>spec.maxBlockFrames || !block.input || !block.output || !validEqualizerParameters(values))return false;
        for(uint32_t c=0;c<spec.channels;++c) {
            if(!block.input[c] || !block.output[c])return false;
            if(block.output[c]!=block.input[c])std::copy_n(block.input[c],n,block.output[c]);
        }
        if(n==0)return true;
        for(uint32_t index=0;index<EqualizerBands;++index) {
            follow(index,values);
            auto& band=bands[index];
            if(!band.running)continue;
            const uint32_t moving=std::min(band.remaining,n);
            for(uint32_t c=0;c<spec.channels;++c) {
                auto& filter=band.filters[c];double* x=block.output[c];
                for(uint32_t i=0;i<moving;++i) {
                    const double before=band.formerFilters[c].next(band.former,x[i]),after=filter.next(band.shape,x[i]);
                    const double share=double(band.remaining-i-1)/ramp;
                    x[i]=after+(before-after)*share*share*(3-2*share);
                }
                for(uint32_t i=moving;i<n;++i)x[i]=filter.next(band.shape,x[i]);
                if(!std::isfinite(filter.one) || !std::isfinite(filter.two))return false;
            }
            band.remaining-=moving;
            if(band.remaining==0 && band.db==0)band.running=false;
        }
        return true;
    }
};
}
std::unique_ptr<ProcessingNode> createEqualizer(const PrepareSpec& spec,const NodeParameters& initial) {
    return std::make_unique<Equalizer>(spec,initial);
}
}
