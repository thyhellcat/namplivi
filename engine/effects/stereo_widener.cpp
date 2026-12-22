// The stereo widener block: a port of the TONE3000 plugin's Spread (Spread.cpp and ImageDeck.h, commit
// 39e00606870ef0532c8020a029fde9e1d922106f), its lagging side always the right one and its wandering,
// its diffusion and its level fixed at the values the plugin starts at. Here a stereo sound keeps its
// two sides, each split on its own.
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

#include "stereo_widener.h"
#include "line.h"
#include <array>
#include <numbers>

namespace namplivi::effects {
namespace {
constexpr double Pi=std::numbers::pi;
constexpr double LongestLagMs=24;
// The lag wanders around its setting: a fixed one would dig the same notches in the sum of the sides.
constexpr double WanderMs=1.2*.25,WanderHz=.3;
// The side that comes late seems fainter: the ear gives its place to the first one.
constexpr double LateGainDb=1.5;
constexpr double GlideSeconds=.1,FadeSeconds=.025;
// Under this lag the late side turns back into the direct sound.
constexpr double BlendMs=1;
constexpr double R2=std::numbers::sqrt2;

// A fourth-order Linkwitz-Riley split: the two bands add up to the sound, its phase alone turned.
struct Split {
    struct Bands { double low,high; };
    std::array<double,4> s{};
    Bands next(double x,double g) noexcept {
        const double h=1/(1+R2*g+g*g);
        const double high=(x-(R2+g)*s[0]-s[1])*h,band=g*high+s[0];s[0]=g*high+band;
        const double low=g*band+s[1];s[1]=g*band+low;
        const double high2=(low-(R2+g)*s[2]-s[3])*h,band2=g*high2+s[2];s[2]=g*high2+band2;
        const double low2=g*band2+s[3];s[3]=g*band2+low2;
        return {low2,low-R2*band+high-low2};
    }
};
// Six first-order all-passes, from 300 Hz to 6 kHz: they spread the phase and leave the level.
struct Diffuser {
    std::array<double,6> a{},z{};
    explicit Diffuser(double rate) noexcept {
        for(size_t i=0;i<a.size();++i) {
            const double t=std::tan(Pi*std::min(300*std::pow(20.,double(i)/double(a.size()-1)),rate*.49)/rate);
            a[i]=(t-1)/(t+1);
        }
    }
    double next(double x) noexcept {
        for(size_t i=0;i<a.size();++i) {const double v=x-a[i]*z[i];x=a[i]*v+z[i];z[i]=v;}
        return x;
    }
};
// Noise through two low-passes, between -1 and 1, three of its standard deviations reaching the ends.
// One low-pass alone would leave enough of the fast noise to be heard as fizz on the delayed sound.
struct Wander {
    Noise noise{0x6c078965u};
    double pole,scale,one=0,two=0;
    explicit Wander(double rate) noexcept:pole(1-std::exp(-2*Pi*WanderHz/rate)) {
        const double k=pole,a=1-k,free=1-a*a;
        scale=1/(3*std::sqrt(k*k*k*k*(1+a*a)/(free*free*free)/3));
    }
    double next() noexcept {one+=pole*(noise.next()-one);two+=pole*(one-two);return std::clamp(two*scale,-1.,1.);}
};
class StereoWidener final : public ProcessingNode {
    PrepareSpec spec;
    double glide,fade,late;
    std::array<Split,2> splits{};
    Line line;
    Diffuser diffuser;
    Wander wander;
    double lagMs=0,split=0;
    // From the sound as it came, 0, to the widened one, 1.
    double wet=0;
    // Closed, the block computes nothing. Opened, it first fills its line: the sound it holds back would
    // otherwise begin as a step.
    bool running=false;
    uint64_t filling=0;
    static double lagOf(const NodeParameters& v) noexcept {return v[StereoWidenerWidthPercent]/100*LongestLagMs;}
    double splitOf(const NodeParameters& v) const noexcept {return std::tan(Pi*v[StereoWidenerSplitHz]/spec.sampleRate);}
    static uint64_t lineFrames(double rate) noexcept {return static_cast<uint64_t>(std::ceil((LongestLagMs+WanderMs)/1000*rate))+8;}
    void start(const NodeParameters& v) noexcept {
        splits={};line.clear();diffuser.z={};wander.one=wander.two=0;lagMs=lagOf(v);split=splitOf(v);running=true;
    }
public:
    StereoWidener(const PrepareSpec& prepared,const NodeParameters& initial):spec(prepared),diffuser(prepared.sampleRate),wander(prepared.sampleRate) {
        if(!std::isfinite(spec.sampleRate) || spec.sampleRate<8000 || spec.sampleRate>192000 || spec.maxBlockFrames<32
            || spec.maxBlockFrames>MaxBlockFrames || spec.channels!=2 || !validStereoWidenerParameters(initial))
            throw std::invalid_argument(npl::tr("The stereo widener could not be prepared."));
        glide=1-std::exp(-1/(GlideSeconds*spec.sampleRate));fade=1/(FadeSeconds*spec.sampleRate);late=std::pow(10.,LateGainDb/20);
        line.allocate(static_cast<size_t>(lineFrames(spec.sampleRate)));
        if(initial[StereoWidenerWidthPercent]>0) {start(initial);wet=1;}
    }
    Memory memory() const noexcept override {return Memory::Delays;}
    // The longest of the two sides: the split, the lag, then the all-passes.
    Tail tail(const NodeParameters& v,const TailQuery& query) const noexcept override {
        if(v[StereoWidenerWidthPercent]==0)return {};
        Tail result{(lagOf(v)+WanderMs)/1000,LateGainDb};
        const double fall=query.fallDb+result.gainDb,g=splitOf(v),scale=1+R2*g+g*g;
        // Two equal filters in a row each ring on from where the other has fallen.
        result.seconds+=2*decaySeconds(slowestPole(2*(g*g-1)/scale,(1-R2*g+g*g)/scale),1/spec.sampleRate,fall);
        for(const double a:diffuser.a)result.seconds+=decaySeconds(std::abs(a),1/spec.sampleRate,fall);
        return result;
    }
    bool process(const ProcessBlock& block,const NodeParameters& v) noexcept override {
        if(!block.input || !block.output || block.frames>spec.maxBlockFrames || block.channels<1 || block.channels>2
            || !block.input[0] || (block.channels==2 && !block.input[1]) || !block.output[0] || !block.output[1] || !validStereoWidenerParameters(v))return false;
        const double* left=block.input[0];const double* right=block.channels==2 ? block.input[1] : left;
        const bool open=v[StereoWidenerWidthPercent]>0;
        if(!open && wet==0) {
            running=false;
            for(uint32_t i=0;i<block.frames;++i) {const double l=left[i],r=right[i];block.output[0][i]=l;block.output[1][i]=r;}
            return true;
        }
        if(!running) {start(v);filling=lineFrames(spec.sampleRate);}
        // Closing, it keeps its lag while it fades out.
        const double lag=open ? lagOf(v) : lagMs,target=splitOf(v),aim=open ? 1 : 0;
        for(uint32_t i=0;i<block.frames;++i) {
            const double l=left[i],r=right[i];
            split+=glide*(target-split);lagMs+=glide*(lag-lagMs);
            const auto one=splits[0].next(l,split),two=splits[1].next(r,split);
            line.write(two.high);
            const double delayed=late*diffuser.next(line.read(std::max(0.,lagMs+WanderMs*wander.next())/1000*spec.sampleRate));
            const double high=two.high+(delayed-two.high)*std::min(lagMs/BlendMs,1.);
            if(filling>0)--filling;
            else wet=wet<aim ? std::min(aim,wet+fade) : std::max(aim,wet-fade);
            const double wideLeft=one.low+one.high,wideRight=two.low+high;
            if(!std::isfinite(wideLeft) || !std::isfinite(wideRight))return false;
            block.output[0][i]=l+(wideLeft-l)*wet;block.output[1][i]=r+(wideRight-r)*wet;
        }
        return true;
    }
};
}
std::unique_ptr<ProcessingNode> createStereoWidener(const PrepareSpec& spec,const NodeParameters& initial) {
    return std::make_unique<StereoWidener>(spec,initial);
}
}
