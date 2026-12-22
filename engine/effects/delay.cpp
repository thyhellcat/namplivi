#include "delay.h"
#include "../balanced_mix.h"
#include "text.h"
#include <algorithm>
#include <array>
#include <cmath>
#include <stdexcept>

namespace namplivi::effects {
namespace {
struct Ramp {
    double current=0,target=0,step=0;
    uint32_t remaining=0;
    explicit Ramp(double initial):current(initial),target(initial) {}
    void retarget(double value,uint32_t duration) noexcept {
        if(value==target)return;
        target=value;step=(target-current)/duration;remaining=duration;
    }
    void advance() noexcept {
        if(!remaining)return;
        current+=step;
        if(--remaining==0)current=target;
    }
};
// RBJ's biquads, transposed direct form II: one stage of the repeats' EQ, a state per side.
struct Biquad {
    double b0=1,b1=0,b2=0,a1=0,a2=0;
    std::array<double,2> z1{},z2{};
    bool active=false;
    double run(uint32_t c,double x) noexcept {
        const double y=b0*x+z1[c];
        z1[c]=b1*x-a1*y+z2[c];z2[c]=b2*x-a2*y;
        return y;
    }
    void set(double c0,double c1,double c2,double d0,double d1,double d2) noexcept {
        b0=c0/d0;b1=c1/d0;b2=c2/d0;a1=d1/d0;a2=d2/d0;
    }
    void widen() noexcept {z1[1]=z1[0];z2[1]=z2[0];}
    // The gain at `w` radians a frame.
    double magnitude(double w) const noexcept {
        const auto square=[&](double c0,double c1,double c2) {
            const double re=c0+c1*std::cos(w)+c2*std::cos(2*w),im=c1*std::sin(w)+c2*std::sin(2*w);return re*re+im*im;
        };
        return std::sqrt(square(b0,b1,b2)/square(1,a1,a2));
    }
    // A stage that comes back starts from rest, not from what it held when it stopped.
    void enable(bool on) noexcept {if(on && !active)z1.fill(0),z2.fill(0);active=on;}
};
// The repeats' EQ: low cut, low shelf, mid peak, high shelf, high cut. Its values glide once per
// block toward their targets; a cut at its end or a band at 0 dB is out of the path.
class RepeatsEq {
    double rate;
    std::array<double,9> now{},target{};
    std::array<Biquad,5> stages{};
    bool started=false;
    static constexpr std::array<uint32_t,9> slots{DelayLowCutHz,DelayHighCutHz,DelayLowShelfHz,DelayLowShelfDb,
        DelayMidHz,DelayMidDb,DelayMidQ,DelayHighShelfHz,DelayHighShelfDb};
    static void design(const std::array<double,9>& now,double rate,std::array<Biquad,5>& stages) noexcept {
        const double nyquist=rate*.45,pi=3.14159265358979323846;
        const auto w=[&](double hz) {return 2*pi*std::min(hz,nyquist)/rate;};
        const auto pass=[&](Biquad& stage,double hz,bool high) {
            const double o=w(hz),c=std::cos(o),a=std::sin(o)/(2*std::sqrt(.5));
            if(high)stage.set((1+c)/2,-(1+c),(1+c)/2,1+a,-2*c,1-a);
            else stage.set((1-c)/2,1-c,(1-c)/2,1+a,-2*c,1-a);
        };
        const auto shelf=[&](Biquad& stage,double hz,double db,bool high) {
            const double A=std::pow(10.,db/40),o=w(hz),c=std::cos(o),a=std::sin(o)/2*std::sqrt(2.),r=2*std::sqrt(A)*a;
            if(high)stage.set(A*((A+1)+(A-1)*c+r),-2*A*((A-1)+(A+1)*c),A*((A+1)+(A-1)*c-r),(A+1)-(A-1)*c+r,2*((A-1)-(A+1)*c),(A+1)-(A-1)*c-r);
            else stage.set(A*((A+1)-(A-1)*c+r),2*A*((A-1)-(A+1)*c),A*((A+1)-(A-1)*c-r),(A+1)+(A-1)*c+r,-2*((A-1)+(A+1)*c),(A+1)+(A-1)*c-r);
        };
        stages[0].enable(now[0]>DelayLowCutOff);if(stages[0].active)pass(stages[0],now[0],true);
        stages[1].enable(now[3]!=0);if(stages[1].active)shelf(stages[1],now[2],now[3],false);
        stages[2].enable(now[5]!=0);
        if(stages[2].active) {
            const double A=std::pow(10.,now[5]/40),o=w(now[4]),c=std::cos(o),a=std::sin(o)/(2*now[6]);
            stages[2].set(1+a*A,-2*c,1-a*A,1+a/A,-2*c,1-a/A);
        }
        stages[3].enable(now[8]!=0);if(stages[3].active)shelf(stages[3],now[7],now[8],true);
        stages[4].enable(now[1]<DelayHighCutOff);if(stages[4].active)pass(stages[4],now[1],false);
    }
public:
    explicit RepeatsEq(double sampleRate):rate(sampleRate) {}
    // Once per block: the values glide a fifth of the way per 20 ms and land when close.
    void follow(const NodeParameters& values,uint32_t frames) noexcept {
        for(size_t i=0;i<slots.size();++i)target[i]=values[slots[i]];
        if(!started) {now=target;started=true;design(now,rate,stages);return;}
        if(now==target)return;
        const double k=1-std::exp(-double(frames)/(.02*rate));
        for(size_t i=0;i<now.size();++i) {
            const double next=now[i]+(target[i]-now[i])*k;
            // Frequencies land within a hundredth of a percent, levels within a thousandth of a dB.
            const double close=(i==3 || i==5 || i==8) ? 1e-3 : std::abs(target[i])*1e-4;
            now[i]=std::abs(target[i]-next)<=close ? target[i] : next;
        }
        design(now,rate,stages);
    }
    // What the EQ does to a repeat at these values: the gain of the frequency it favours most, and
    // how long its slowest filter holds a sound back.
    struct Pass {double gain=1,seconds=0;};
    static Pass pass(const NodeParameters& values,double rate) noexcept {
        std::array<double,9> settled{};
        for(size_t i=0;i<slots.size();++i)settled[i]=values[slots[i]];
        std::array<Biquad,5> filters{};design(settled,rate,filters);
        Pass result;
        bool shaped=false;
        for(const auto& stage:filters)if(stage.active) {
            shaped=true;
            // A time constant: the fall of a factor e.
            result.seconds=std::max(result.seconds,-1/(rate*std::log(slowestPole(stage.a1,stage.a2))));
        }
        if(!shaped)return result;
        const auto at=[&](double hz) noexcept {
            const double w=2*3.14159265358979323846*std::min(hz,.45*rate)/rate;double gain=1;
            for(const auto& stage:filters)if(stage.active)gain*=stage.magnitude(w);
            return gain;
        };
        result.gain=std::max({at(values[DelayLowShelfHz]),at(values[DelayMidHz]),at(values[DelayHighShelfHz])});
        // A sixth of an octave from one frequency to the next, over the audible band.
        for(int i=0;i<=60;++i)result.gain=std::max(result.gain,at(20*std::pow(2.,i/6.)));
        return result;
    }
    // The second channel goes on from the first one's state.
    void widen() noexcept {for(auto& stage:stages)stage.widen();}
    bool any() const noexcept {for(const auto& stage:stages)if(stage.active)return true;return false;}
    double run(uint32_t c,double x) noexcept {
        for(auto& stage:stages)if(stage.active)x=stage.run(c,x);
        return x;
    }
};
// What enters the line when the EQ or a loop model shapes it: as it is up to full scale, then bent
// toward twice full scale, so boosts and feedback saturate like a tape instead of running away.
inline double saturate(double x) noexcept {
    const double size=std::abs(x);
    return size<=1 ? x : std::copysign(2-std::exp(1-size),x);
}
inline double decibels(double db) noexcept {return std::pow(10.,db/20);}
class Delay final : public ProcessingNode {
    PrepareSpec spec;
    uint32_t capacity,position=0,rampFrames;
    Ramp time,feedback,mix,width,spread;
    std::unique_ptr<double[]> line;
    std::array<std::array<double,MaxBlockFrames>,2> staged{};
    // The loop model, which every repeat passes through, and what it is given and gives back.
    std::unique_ptr<ProcessingNode> loop;
    std::array<std::array<double,MaxBlockFrames>,2> stores{};
    RepeatsEq eq;
    Ramp modelIn,modelOut;
    // Linear read `frames` behind the write position; convex, which avoids the overflowing (b-a) form.
    double read(uint32_t channel,double frames) const noexcept {
        const double* history=line.get()+size_t(channel)*capacity;
        const uint32_t whole=static_cast<uint32_t>(std::floor(frames));
        const double fraction=frames-whole;
        const uint32_t newer=position>=whole?position-whole:position+capacity-whole;
        const uint32_t older=newer?newer-1:capacity-1;
        return fraction==0?history[newer]:(1-fraction)*history[newer]+fraction*history[older];
    }
    // One channel fills both lines, so that a second channel finds the echoes of the first. The second
    // line joins the first by a ramp, from what parted them, and leaves it by another, from 0, its own
    // share: a step in it would be heard with each repeat.
    Ramp parting{0},own{1};
    void keep(uint32_t channel,uint32_t at,double value) noexcept {
        if(channel==1 && (own.remaining || parting.remaining)) {
            own.advance();parting.advance();value=own.current*value+(1-own.current)*line[at]+parting.current;
        }
        line[size_t(channel)*capacity+at]=value;
        if(spec.channels==1) {parting.advance();line[size_t(capacity)+at]=value+parting.current;}
    }
    double blend(double input,double delayed) const noexcept {
        return balancedMix(input,delayed,mix.current);
    }
public:
    Delay(const PrepareSpec& prepared,const NodeParameters& initial,uint32_t frames,std::unique_ptr<ProcessingNode> model)
        :spec(prepared),capacity(frames),rampFrames(static_cast<uint32_t>(std::ceil(.005*spec.sampleRate))),
         time(0),
         feedback(initial[DelayFeedbackPercent]/100.),mix(initial[DelayMixPercent]/100.),
         width(initial[DelayWidthPercent]/100.),spread(spec.sampleRate*delaySpreadMs(initial)/1000.),
         line(std::make_unique<double[]>(size_t(capacity)*2)),loop(std::move(model)),eq(spec.sampleRate),
         modelIn(decibels(initial[DelayModelInputDb])),modelOut(decibels(initial[DelayModelOutputDb])) {
        // Once the loop is in place: with one, the time is at least a block.
        time=Ramp(spec.sampleRate*playedMs(initial,0)/1000.);
    }

    // With a loop model, a whole block is read before the model plays it and it is written: the
    // time is then at least a block, so that no read lands on what this block writes.
    // What the model delays the sound by is taken off it.
    double playedMs(const NodeParameters& values,double tempo) const noexcept {
        const double ms=delayTimeMs(values,tempo);
        return loop ? std::max(ms-1000.*loop->latencyFrames()/spec.sampleRate,1000.*spec.maxBlockFrames/spec.sampleRate) : ms;
    }

    // A delay of another channel count, or another loop model, keeps the echoes.
    // Another mode plays the same lines at other places.
    bool takesOverElsewhere(const NodeParameters& previous,const NodeParameters& next) const noexcept override {
        return previous[DelayModeIndex]!=next[DelayModeIndex];
    }
    bool takeOver(ProcessingNode& previous) noexcept override {
        auto& other=static_cast<Delay&>(previous);
        if(capacity!=other.capacity || spec.sampleRate!=other.spec.sampleRate)return false;
        std::swap(line,other.line);position=other.position;
        time=other.time;feedback=other.feedback;mix=other.mix;width=other.width;spread=other.spread;
        modelIn=other.modelIn;modelOut=other.modelOut;eq=other.eq;
        // Both sides start from the one there was, and the offset between them glides in.
        if(spec.channels==2 && other.spec.channels==1) {eq.widen();spread=Ramp(0);}
        parting=other.parting;own=other.own;
        if(spec.channels!=other.spec.channels) {
            // From what is in the lines, not from what `other` was: it may not have played since it
            // took them over itself.
            const size_t last=position ? position-1 : capacity-1;
            parting=Ramp(line[capacity+last]-line[last]);parting.retarget(0,rampFrames);
            own=Ramp(spec.channels==2 ? 0 : 1);own.retarget(1,rampFrames);
        }
        return true;
    }

    // The repeats, each quieter than the last by the feedback, the EQ and the trims of the loop
    // model, which is itself held at the level it is given. Boosts that make up for the feedback
    // give repeats that never die away.
    Memory memory() const noexcept override {return Memory::Rings;}
    Tail tail(const NodeParameters& values,const TailQuery& query) const noexcept override {
        const double share=values[DelayMixPercent]/100,wet=balancedMix(0,1,share);
        Tail result{0,tailDecibels(balancedMix(1,1,share))};
        if(wet==0)return result;
        const auto eqPass=RepeatsEq::pass(values,spec.sampleRate);
        const double trims=loop ? decibels(values[DelayModelInputDb]+values[DelayModelOutputDb]) : 1;
        const double gain=std::abs(values[DelayFeedbackPercent])/100*eqPass.gain*trims;
        const double fall=query.fallDb+tailDecibels(wet*eqPass.gain*trims);
        double pass=playedMs(values,query.tempoBpm)/1000+eqPass.seconds+(loop ? loop->latencyFrames()/spec.sampleRate : 0);
        if(spec.channels==2 && values[DelayModeIndex]==DelayOffset)pass+=delaySpreadMs(values)/1000;
        // The first echo comes whole, even without feedback.
        result.seconds=std::max(pass,loopSeconds(gain,pass,fall))+(loop ? loop->tail(values,query).seconds : 0);
        return result;
    }
    bool process(const ProcessBlock& block,const NodeParameters& values) noexcept override {
        // Two lines may widen a mono block: both sides then read its one channel.
        const bool widening=block.channels==1 && spec.channels==2;
        if((block.channels!=spec.channels && !widening) || block.frames>spec.maxBlockFrames
            || !block.input || !block.output || !validDelayParameters(values))return false;
        // Validate the entire caller block before changing any delay/ramp state.
        for(uint32_t c=0;c<spec.channels;++c)if(!block.output[c])return false;
        for(uint32_t c=0;c<block.channels;++c) {
            if(!block.input[c])return false;
            for(uint32_t i=0;i<block.frames;++i)if(!std::isfinite(block.input[c][i]))return false;
        }
        const double* const source[]{block.input[0],block.input[widening?0:spec.channels-1]};
        if(block.frames==0)return true; // Do not even adopt a new target.
        time.retarget(spec.sampleRate*playedMs(values,block.tempoBpm)/1000.,rampFrames);
        modelIn.retarget(decibels(values[DelayModelInputDb]),rampFrames);modelOut.retarget(decibels(values[DelayModelOutputDb]),rampFrames);
        eq.follow(values,block.frames);
        // Shaped: the EQ or the model is in the path, and what enters the line saturates.
        const bool shaped=eq.any() || loop;
        // Stored at once, or once the whole block is read when a model plays it.
        const auto store=[&](uint32_t c,uint32_t i,double value) noexcept {
            if(loop) {stores[c][i]=value;return;}
            keep(c,position,shaped ? saturate(eq.run(c,value)) : value);
        };
        const uint32_t start=position;
        feedback.retarget(values[DelayFeedbackPercent]/100.,rampFrames);
        mix.retarget(values[DelayMixPercent]/100.,rampFrames);
        width.retarget(values[DelayWidthPercent]/100.,rampFrames);
        spread.retarget(spec.sampleRate*delaySpreadMs(values)/1000.,rampFrames);
        // A mono preparation has one line: it can only play Normal.
        const auto mode=spec.channels==2?static_cast<uint32_t>(values[DelayModeIndex]):DelayNormal;
        const bool rightFirst=values[DelayRightFirst]!=0,rightAhead=values[DelayRightAhead]!=0;
        for(uint32_t i=0;i<block.frames;++i) {
            // First step is used by the first rendered sample, as in NAM tone.
            time.advance();feedback.advance();mix.advance();width.advance();spread.advance();
            if(mode==DelayNormal) {
                for(uint32_t c=0;c<spec.channels;++c) {
                    const double delayed=read(c,time.current);
                    const double input=source[c][i];
                    const double stored=input+feedback.current*delayed;
                    const double output=blend(input,delayed);
                    if(!std::isfinite(delayed) || !std::isfinite(stored) || !std::isfinite(output))return false;
                    // Read first, then write. Mix=0 and feedback=0 never clear history.
                    store(c,i,stored);staged[c][i]=output;
                }
            } else {
                const bool offset=mode==DelayOffset;
                const double left=read(0,time.current+(offset && rightAhead?spread.current:0));
                const double right=read(1,time.current+(offset && !rightAhead?spread.current:0));
                const double inLeft=source[0][i],inRight=source[1][i];
                double storeLeft,storeRight;
                if(offset) {storeLeft=inLeft+feedback.current*left;storeRight=inRight+feedback.current*right;}
                else {
                    // Ping-pong: the centred input enters one side, and each side feeds the other.
                    const double centre=(inLeft+inRight)/2;
                    storeLeft=(rightFirst?0:centre)+feedback.current*right;
                    storeRight=(rightFirst?centre:0)+feedback.current*left;
                }
                const double middle=(left+right)/2,side=width.current*(left-right)/2;
                const double outLeft=blend(inLeft,middle+side),outRight=blend(inRight,middle-side);
                if(!std::isfinite(left) || !std::isfinite(right) || !std::isfinite(storeLeft) || !std::isfinite(storeRight) || !std::isfinite(outLeft) || !std::isfinite(outRight))return false;
                store(0,i,storeLeft);store(1,i,storeRight);
                staged[0][i]=outLeft;staged[1][i]=outRight;
            }
            if(++position==capacity)position=0;
        }
        if(loop && !writeThroughModel(start,block.frames))return false;
        // Contain numerical faults without partial caller output; in-place and
        // cross-channel input/output aliases also remain safe until this copy.
        for(uint32_t c=0;c<spec.channels;++c)std::copy_n(staged[c].data(),block.frames,block.output[c]);
        return true;
    }
private:
    // The block's stores, driven into the model, brought back to their level, shaped by the EQ and
    // saturated, then written where they belong in the line.
    bool writeThroughModel(uint32_t start,uint32_t frames) noexcept {
        for(uint32_t i=0;i<frames;++i) {
            modelIn.advance();
            for(uint32_t c=0;c<spec.channels;++c)stores[c][i]*=modelIn.current;
        }
        const double* in[]{stores[0].data(),stores[1].data()};double* out[]{stores[0].data(),stores[1].data()};
        if(!loop->process({in,out,spec.channels,frames},NodeParameters{}))return false;
        uint32_t at=start;
        for(uint32_t i=0;i<frames;++i) {
            modelOut.advance();
            for(uint32_t c=0;c<spec.channels;++c) {
                const double value=saturate(eq.run(c,stores[c][i]*modelOut.current));
                if(!std::isfinite(value))return false;
                keep(c,at,value);
            }
            if(++at==capacity)at=0;
        }
        return true;
    }
};
}
std::unique_ptr<ProcessingNode> createDelay(const PrepareSpec& spec,const NodeParameters& initial,std::unique_ptr<ProcessingNode> loop) {
    const uint64_t bytes=delayLineBytes(spec); // Validate spec before any DSP allocation.
    if(!validDelayParameters(initial) || bytes/spec.channels*2+sizeof(Delay)>DelayInstanceMemoryBytes-65536)
        throw std::invalid_argument(npl::tr("The delay could not be prepared: a setting is out of range, or it needs too much memory."));
    const auto frames=static_cast<uint32_t>(bytes/(spec.channels*sizeof(double)));
    return std::make_unique<Delay>(spec,initial,frames,std::move(loop));
}
}
