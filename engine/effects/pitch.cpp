// The pitch block: a port of the TONE3000 plugin's PitchShift (PitchShift.cpp, commit
// 39e00606870ef0532c8020a029fde9e1d922106f), without its tonality limit and its power switch.
//
// The sound is written in a ring and read back at another speed, so that the reading drifts through the
// window; at its end it jumps to where the recent sound looks most like what it reads, and the two cross
// over. The attack of a note makes it jump to the freshest sound at once.
//
// Differences from the plugin: a jump costs a little even to a perfect match; without transposition the reading stands at the declared delay, not where
// the drift had left it, and the original sound of the mix comes at that delay too, so that what a
// host or a parallel section compensates is what the block does; and the attack of a note can be held
// until the declared delay instead of coming at once, for a host that takes that delay back; and a
// transposition raised, during a crossing or not, never makes the reading pass the sound written.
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

#include "pitch.h"
#include "../balanced_mix.h"
#include "../gain.h"
#include <algorithm>
#include <array>
#include <cstdint>
#include <numbers>
#include <utility>
#include <vector>

namespace namplivi::effects {
namespace {
constexpr double Pi=std::numbers::pi;
constexpr double LongestWindowMs=60;
// A jump crosses over in FadeMs when the two places look alike, in up to FadeLongestMs when they do not:
// a chord that nothing lines up then drifts across instead of clicking.
constexpr double FadeMs=30,FadeLongestMs=120,FadeShortestMs=6,AlikeEnough=.95,TooDifferent=.6;
constexpr double OnsetFadeMs=2,OnsetSpanMs=4,OnsetRestMs=40;
// The stretch of sound two places are compared over, at most.
constexpr double CompareMs=25;
// The attack of a note is heard in its highs: their energy rises over the last 50 ms' least and most.
constexpr double DetectorHz=600,DetectorSmoothMs=2,OverLeast=7.94,OverMost=3.98;
constexpr int HistoryCells=50,SkippedCells=5;
constexpr double CoarseStepRate=12000;
// The search of a jump is spread over the time before it: at once, it would overload one block.
constexpr double SearchLeadMs=4;
// The share of the window kept for choosing where an upward shift lands: less, and the low notes
// find no whole period in it.
constexpr double LandShare=.5;
// What a jump costs however good the match. Without it a held note, which matches everywhere, would
// hop by its shortest period at the end of the window, far from the delay declared.
constexpr double EveryJump=.002;
// A change of speed under this leaves a search under way valid.
constexpr double KeptSearch=.1;
// Holding an attack until the declared delay. The detector tells it up to DetectorLagMs late, and the
// reading must leave the sound before it within what it covers in HoldMs: it stays that far from the
// sound written. The start of the attack is looked for in the StartMs before it is told, against the
// BeforeMs before them.
constexpr double DetectorLagMs=2,HoldMs=2.5,StartMs=6,BeforeMs=12;
// An attack missed comes early and may be heard twice, one told by mistake only moves the reading: a
// smaller rise than OverLeast and OverMost is enough.
constexpr double HeldOverLeast=4,HeldOverMost=2;
// What of an attack no later jump goes back to, and how far back the sound that waits for it is looked for.
constexpr double AttackMs=4,WaitingMs=25,HoldSearchMs=1;

size_t powerOfTwo(size_t least) noexcept {size_t size=1;while(size<least)size<<=1;return size;}
// A ring read by absolute frame, between two frames by a four-point Hermite curve.
struct Ring {
    std::vector<double> data;
    void allocate(size_t least) {data.assign(powerOfTwo(least),0);}
    void write(int64_t at,double x) noexcept {data[static_cast<size_t>(at)&(data.size()-1)]=x;}
    double at(int64_t frame) const noexcept {return data[static_cast<size_t>(frame)&(data.size()-1)];}
    double read(double position) const noexcept {
        const auto whole=static_cast<int64_t>(std::floor(position));const double t=position-static_cast<double>(whole);
        const double before=at(whole-1),x0=at(whole),x1=at(whole+1),after=at(whole+2);
        const double c=.5*(x1-before),v=x0-x1,w=c+v,a=w+v+.5*(after-x0),b=w+a;
        return ((a*t-b)*t+c)*t+x0;
    }
};
// Each frame written twice, so that any stretch of it lies in one piece.
struct Mirrored {
    std::vector<float> data;size_t size=0;
    void allocate(size_t least) {size=powerOfTwo(least);data.assign(2*size,0);}
    void write(int64_t at,double x) noexcept {const size_t k=static_cast<size_t>(at)&(size-1);data[k]=data[k+size]=static_cast<float>(x);}
    // The `count` frames before `end`, the oldest first.
    const float* before(int64_t end,int count) const noexcept {return data.data()+(static_cast<size_t>(end)&(size-1))+size-static_cast<size_t>(count);}
};
// The search of a jump. A place is judged by what its difference costs over the time the jump buys: a
// long jump to a good match is worth more than a short one to a perfect match.
struct Search {
    bool active=false,ready=false;
    int low=0,high=0,next=0,perFrame=1,best=0;
    double score=-1e9,likeness=0;
    int64_t now=0,from=0,jump=0;
};
// All an instance holds, which the one that replaces it goes on from.
struct Held {
    std::array<Ring,2> rings;
    Mirrored control; // The mean of the channels, which the attacks and the jumps are found on.
    std::vector<float> reference;
    double energy=0;
    int64_t written=0;
    double reading=0,other=0,fade=0,fadeStep=0,fadeLikeness=1;
    bool fading=false,raised=false; // The transposition was raised since the last upward search.
    Search search;
    double highX=0,highY=0,attack=0,least=1e9,most=0;
    std::array<double,HistoryCells> leasts{},mosts{};
    int64_t lastOnset=-(int64_t{1}<<30);
    Ring highs; // Tell where an attack to hold starts.
    bool awaited=false; // An attack is written that the reading must not reach before its time.
    int64_t attackAt=0,playedAttack=-(int64_t{1}<<30);
};
class Pitch final : public ProcessingNode {
    PrepareSpec spec;
    int nearest,window,latency,compared;
    int fade,fadeLongest,fadeShortest,onsetFade,onsetSpan,onsetRest,cell,coarse,lead;
    int fadeLow=0,fadeHigh=0,leadNow=1;
    // With the attacks held until the declared delay, the delays the reading keeps to are all this much longer.
    int further=0;
    bool aligned;
    double highPass,smooth;
    double semitones=0,ratio=1;
    SmoothedGain mix;
    // The original sound of the mix crosses over from the delay of the window before.
    int formerLatency;double dryShare=1;
    Held held;
    int frames(double ms) const noexcept {return static_cast<int>(spec.sampleRate*ms/1000);}
    static PrepareSpec checked(const PrepareSpec& prepared,const NodeParameters& initial) {
        if(!std::isfinite(prepared.sampleRate) || prepared.sampleRate<8000 || prepared.sampleRate>192000 || prepared.maxBlockFrames<32
            || prepared.maxBlockFrames>MaxBlockFrames || prepared.channels<1 || prepared.channels>2 || !validPitchParameters(initial))
            throw std::invalid_argument(npl::tr("The pitch shifter could not be prepared."));
        return prepared;
    }
    static double longestFadeMs(double shift) noexcept {return std::abs(1-shift)*FadeLongestMs;}
    // An upward shift gains on the sound written: each crossing and each search spends the window at the
    // speed of the drift. Where they would leave too little of it to land in, they shrink together.
    void fitFades() noexcept {
        const double drift=std::abs(1-ratio);
        double high=fadeLongest,ahead=lead;int least=fadeShortest;
        if(ratio>1) {
            high=std::max<double>(fadeShortest,std::min(high,double(window-nearest)/(6*drift)));
            const double cost=drift*(2*high+ahead+4)+6,budget=window*(1-LandShare);
            if(cost>budget) {high*=budget/cost;ahead*=budget/cost;least=8;}
        }
        fadeHigh=std::max(least,static_cast<int>(high));fadeLow=std::min(fade,fadeHigh);leadNow=std::max(1,static_cast<int>(ahead));
        further=std::max(0,frames(DetectorLagMs+HoldMs*ratio)-nearest);
    }
    void shift(double wanted) noexcept {
        if(wanted==semitones)return;
        semitones=wanted;const double next=std::pow(2.,semitones/12);
        const auto way=[](double r) {return r>1 ? 1 : r<1 ? -1 : 0;};
        if(way(next)!=way(ratio) || std::abs(next-ratio)>KeptSearch)held.search={};
        held.raised=next>1 && next>ratio;ratio=next;fitFades();
        if(held.fading && held.raised)crossInTime();
    }
    // A crossing under way was given its length for the drift of before: at the new one, a place it reads may
    // reach the sound written. It ends while the place it lands on still has the next search and crossing ahead.
    void crossInTime() noexcept {
        const double drift=ratio-1,after=drift*(fadeHigh+leadNow+4)+4,left=(1-held.fade)/held.fadeStep,now=double(held.written);
        const double room=std::min((now-held.reading-4)/drift,(now-held.other-after)/drift);
        if(room<left)held.fadeStep=(1-held.fade)/std::max(8.,room);
    }
    // The closest to the sound written a reading may come: an upward shift gains on it while it crosses.
    int guard(int closest) const noexcept {return std::max(closest,static_cast<int>(std::max(0.,ratio-1)*fadeHigh)+4);}
    int fadeFor(double likeness,double room) const noexcept {
        const double t=std::clamp((AlikeEnough-likeness)/(AlikeEnough-TooDifferent),0.,1.);
        return std::max(8,static_cast<int>(std::min(fadeLow+t*(fadeHigh-fadeLow),room)));
    }
    double likenessAt(int64_t end) const noexcept {
        const float* x=held.reference.data();const float* y=held.control.before(end,compared);
        // Eight sums side by side, which the compiler turns into vector lanes.
        std::array<float,8> xy{},yy{};int i=0;
        for(;i+8<=compared;i+=8)for(int k=0;k<8;++k) {xy[k]+=x[i+k]*y[i+k];yy[k]+=y[i+k]*y[i+k];}
        for(;i<compared;++i) {xy[0]+=x[i]*y[i];yy[0]+=y[i]*y[i];}
        double products=0,energy=0;for(int k=0;k<8;++k) {products+=xy[k];energy+=yy[k];}
        return products/(std::sqrt(held.energy*energy)+1e-9);
    }
    // Takes what is being read as what the places are compared with.
    void refer() noexcept {
        auto& s=held.search;s={};s.now=held.written-1;s.from=static_cast<int64_t>(std::floor(held.reading));
        const float* x=held.control.before(s.from,compared);std::copy_n(x,compared,held.reference.begin());
        held.energy=0;for(int i=0;i<compared;++i)held.energy+=double(x[i])*x[i];
    }
    // Looks for a delay between `low` and `high`, over `ahead` frames, 0: at once.
    void seek(int low,int high,int ahead) noexcept {
        refer();auto& s=held.search;s.active=true;
        s.low=s.next=s.best=low;s.high=std::max(low,high);
        const int places=(s.high-s.low)/coarse+1;s.perFrame=ahead>0 ? (places+ahead-1)/ahead : places;
    }
    void consider(int delay) noexcept {
        auto& s=held.search;
        const double likeness=likenessAt(s.now-delay),score=-(1-likeness+EveryJump)/std::max(1.,std::abs(double(s.now-s.from)-delay));
        if(score>s.score) {s.score=score;s.best=delay;s.likeness=likeness;}
    }
    void seekOn(int count) noexcept {
        auto& s=held.search;
        for(;count>0 && s.next<=s.high;--count,s.next+=coarse)consider(s.next);
        if(s.next<=s.high)return;
        const int around=s.best;
        for(int d=std::max(s.low,around-coarse+1);d<=std::min(s.high,around+coarse-1);++d)if(d!=around)consider(d);
        s.jump=s.now-s.best-s.from;s.active=false;s.ready=true;
    }
    void cross(double to,int length) noexcept {
        held.search.ready=false;
        const double delay=double(held.written-1)-to;
        if(delay<2 || delay>double(held.rings[0].data.size())-8)return;
        held.other=to;held.fading=true;held.fade=0;held.fadeStep=1./length;held.fadeLikeness=std::clamp(held.search.likeness,0.,1.);
    }
    bool attacks(double x) noexcept {
        const int64_t now=held.written-1;
        const double high=x-held.highX+highPass*held.highY;held.highX=x;held.highY=high;held.highs.write(now,std::abs(high));
        held.attack=smooth*held.attack+(1-smooth)*high*high;
        const int64_t here=now/cell;
        if(now%cell==0 && now>0) {
            const auto past=static_cast<size_t>((here-1)%HistoryCells);held.leasts[past]=held.least;held.mosts[past]=held.most;
            held.least=1e9;held.most=0;
        }
        held.least=std::min(held.least,held.attack);held.most=std::max(held.most,held.attack);
        double least=1e9,most=0;
        for(int back=SkippedCells;back<HistoryCells;++back) {
            const auto at=static_cast<size_t>((here-back+4*HistoryCells)%HistoryCells);least=std::min(least,held.leasts[at]);most=std::max(most,held.mosts[at]);
        }
        return held.attack>1e-7 && held.attack>least*(aligned ? HeldOverLeast : OverLeast) && held.attack>most*(aligned ? HeldOverMost : OverMost);
    }
    // Where the attack just told starts: the first frame whose highs stand out of the sound before it.
    int64_t attackStart(int64_t now) const noexcept {
        const int64_t first=now-frames(StartMs);double peak=0,before=0;
        for(int64_t k=first;k<=now;++k)peak=std::max(peak,held.highs.at(k));
        for(int64_t k=first-frames(BeforeMs);k<first;++k)before=std::max(before,held.highs.at(k));
        const double enough=std::clamp(1.2*before,.2*peak,.8*peak);
        for(int64_t k=first;k<=now;++k)if(held.highs.at(k)>=enough)return k;
        return now;
    }
    // This attack is the next one's reference.
    void refersToThisAttack(int64_t now) noexcept {
        held.lastOnset=now;held.leasts.fill(held.attack);held.mosts.fill(held.attack);held.least=held.most=held.attack;
    }
    // The frames still to play before the attack awaited is due.
    int64_t untilDue(int64_t now) const noexcept {return held.attackAt+latency-now;}
    // An attack was just told: until it is due, only the sound before it is played.
    void await(int64_t now) noexcept {
        held.attackAt=attackStart(now);held.awaited=true;held.search={};refersToThisAttack(now);
        if(!held.fading)return;
        // A crossing under way ends on the place that stays clear of the attack, before the other reaches it.
        const double due=double(untilDue(now)),attack=double(held.attackAt);
        if(held.other>held.reading && attack-held.other<ratio*due) {std::swap(held.reading,held.other);held.fade=1-held.fade;}
        const double room=std::max(8.,std::min((attack-held.reading)/ratio,due-onsetFade));
        held.fadeStep=std::max(held.fadeStep,(1-held.fade)/room);
    }
    // Crosses to the attack awaited, so that it starts when it is due.
    void release(int64_t now) noexcept {
        const auto left=static_cast<double>(untilDue(now));const double from=double(held.attackAt)-ratio*left;
        refer();held.search.likeness=likenessAt(static_cast<int64_t>(std::floor(from)));
        cross(from,std::max(8,static_cast<int>(left)));
        held.awaited=false;held.playedAttack=held.attackAt;
    }
    // Plays the sound before the attack awaited, again where it runs short, until the attack is due.
    void hold(int64_t now) noexcept {
        auto& s=held.search;const auto due=static_cast<double>(untilDue(now));
        if(held.fading)return;
        if(due<=onsetFade) {release(now);return;}
        const double attack=double(held.attackAt),left=(attack-held.reading)/ratio;
        if(s.active)seekOn(s.perFrame);
        if(s.active)return;
        if(s.ready) {cross(held.reading+double(s.jump),fadeFor(s.likeness,std::min(left-4,due-onsetFade)));return;}
        const int ahead=std::min(leadNow,std::max(1,frames(HoldSearchMs)));
        if(left>=due || left>ahead+fadeHigh+4)return;
        if(due<=onsetFade+ahead+8) {release(now);return;}
        // The latest place that lasts until the attack is due, or the earliest after the attack before.
        const double earliest=std::max(attack-window-further,double(held.playedAttack+frames(AttackMs)));
        const double latest=std::max(attack-ratio*due-2,std::min(earliest+onsetSpan,held.reading-8));
        const int low=static_cast<int>(double(now)-latest);
        seek(low,std::max(low,static_cast<int>(double(now)-std::max(earliest,latest-frames(WaitingMs)))),ahead);
    }
    // Decides, for the frame just written, whether the reading jumps.
    void steer(double x) noexcept {
        const int64_t now=held.written-1;const double delay=double(now)-held.reading;
        const bool onset=attacks(x);
        if(ratio==1) {
            // Nothing drifts: the reading goes to the declared delay, and stays.
            held.awaited=false;
            if(!held.fading && delay!=latency) {seek(latency,latency,0);seekOn(held.search.perFrame);cross(double(now-latency),fadeFor(held.search.likeness,fadeHigh));}
            return;
        }
        if(!aligned)held.awaited=false;
        else if(onset && !held.awaited && now-held.lastOnset>onsetRest)await(now);
        if(held.awaited) {hold(now);return;}
        // No attack is told for a while after another: the reading may come closer.
        const int closest=aligned && now-held.lastOnset>onsetRest ? nearest+further : nearest,farthest=aligned ? window+further : window;
        const double drift=std::abs(1-ratio),ahead=drift*(leadNow+4);
        const int aheadFrames=static_cast<int>(std::ceil(ahead)),crossing=static_cast<int>(std::ceil(drift*(ratio>1 ? fadeHigh : fadeShortest))),floor=guard(closest);
        const int landLow=ratio>1 ? std::min(floor+crossing+aheadFrames+2,farthest) : closest;
        int landHigh=ratio<1 ? std::max(closest,farthest-crossing-aheadFrames-2) : farthest;
        // An attack held is heard once: no jump goes back to it.
        if(aligned && ratio>1)landHigh=static_cast<int>(std::clamp<int64_t>(now-held.playedAttack-frames(AttackMs)-aheadFrames,landLow,landHigh));
        auto& s=held.search;
        if(!held.fading) {
            if(!aligned && onset && now-held.lastOnset>onsetRest && delay>landLow+onsetSpan) {
                seek(landLow,std::min(landLow+onsetSpan,window),0);seekOn(s.perFrame);cross(held.reading+double(s.jump),onsetFade);
                refersToThisAttack(now);
            } else if(ratio<1) {
                // The reading falls behind, toward the end of the window.
                if(!s.active && !s.ready && delay>=farthest-ahead) {const int low=std::max(4,landLow-aheadFrames);seek(low,std::max(low,landHigh-aheadFrames),leadNow);}
                if(s.ready && delay>=farthest) {
                    // It may cross over until the place it lands on reaches the end itself.
                    const double landed=delay-double(s.jump);
                    cross(held.reading+double(s.jump),fadeFor(s.likeness,(farthest-landed-ahead-2)/drift));
                }
            } else if(!s.active && !s.ready && held.raised && delay<guard(nearest)+ahead-drift-1) {
                // Closer than this drift brings it: a search spread over time would let the reading pass the
                // sound written.
                held.raised=false;
                seek(landLow,std::min(landLow+onsetSpan,window),0);seekOn(s.perFrame);
                cross(held.reading+double(s.jump),fadeFor(s.likeness,std::min(double(fadeHigh),(delay-4)/drift)));
            } else {
                if(!s.active && !s.ready && delay<=floor+ahead) {held.raised=false;seek(landLow+aheadFrames,landHigh+aheadFrames,leadNow);}
                if(s.ready && delay<=floor)cross(held.reading+double(s.jump),fadeFor(s.likeness,fadeHigh));
            }
        }
        if(s.active)seekOn(s.perFrame);
    }
public:
    Pitch(const PrepareSpec& prepared,const NodeParameters& initial)
        :spec(checked(prepared,initial)),nearest(frames(2)),window(frames(initial[PitchWindowMs])),
         latency(static_cast<int>(pitchLatencyFrames(initial[PitchWindowMs],spec.sampleRate))),compared(std::min(window,frames(CompareMs))),
         fade(std::max(8,frames(FadeMs))),fadeLongest(std::max(fade,frames(FadeLongestMs))),fadeShortest(std::max(8,frames(FadeShortestMs))),
         onsetFade(std::max(8,frames(OnsetFadeMs))),onsetSpan(frames(OnsetSpanMs)),onsetRest(frames(OnsetRestMs)),cell(std::max(1,frames(1))),
         coarse(std::max(1,static_cast<int>(std::lround(spec.sampleRate/CoarseStepRate)))),lead(std::max(1,frames(SearchLeadMs))),
         highPass(std::exp(-2*Pi*DetectorHz/spec.sampleRate)),smooth(std::exp(-1000/(spec.sampleRate*DetectorSmoothMs))),
         aligned(initial[PitchAttackAligned]!=0),mix(initial[PitchMixPercent]/100,spec.sampleRate),formerLatency(latency) {
        // The longest window, what is compared behind it, and what a reading falls further while it crosses,
        // which is more than it does while an attack is held.
        const auto reach=static_cast<size_t>(frames(LongestWindowMs)+frames(CompareMs)+fadeLongest+2*lead+64);
        for(auto& ring:held.rings)ring.allocate(reach);
        held.control.allocate(reach);held.reference.assign(static_cast<size_t>(frames(CompareMs)),0);
        held.highs.allocate(static_cast<size_t>(frames(StartMs)+frames(BeforeMs)+2));held.leasts.fill(1e9);held.reading=held.other=-1.-latency;
        fitFades();shift(initial[PitchSemitones]);held.raised=false;
    }
    uint32_t latencyFrames() const noexcept override {return static_cast<uint32_t>(latency);}
    Memory memory() const noexcept override {return Memory::Delays;}
    // Nothing is read later than the window, and what a downward shift falls behind while it crosses.
    Tail tail(const NodeParameters& v,const TailQuery&) const noexcept override {
        const double shifted=std::pow(2.,v[PitchSemitones]/12),m=v[PitchMixPercent]/100;
        const double fall=shifted<1 ? longestFadeMs(shifted)+SearchLeadMs : 0;
        // The sound that waits for an attack is older by what the attack is held for.
        const double waiting=shifted!=1 && v[PitchAttackAligned]!=0 ? DetectorLagMs+HoldMs*shifted+1000*pitchLatencyFrames(v[PitchWindowMs],spec.sampleRate)/spec.sampleRate : 0;
        // Two places that do not look alike cross at equal power, whatever they turn out to add up to.
        return {(v[PitchWindowMs]+fall+waiting)/1000,tailDecibels(balancedMix(1,m==0 ? 1 : std::numbers::sqrt2,m))};
    }
    // Another window goes on from the same sound: the reading jumps into it as at the end of a drift.
    bool takeOver(ProcessingNode& previous) noexcept override {
        auto& former=static_cast<Pitch&>(previous);
        if(former.held.rings[0].data.size()!=held.rings[0].data.size())return false;
        std::swap(held,former.held);held.search={};
        semitones=former.semitones;ratio=former.ratio;mix=former.mix;fitFades();
        formerLatency=former.latency;dryShare=formerLatency==latency ? 1 : 0;
        return true;
    }
    bool process(const ProcessBlock& block,const NodeParameters& v) noexcept override {
        if(block.channels!=spec.channels || block.frames>spec.maxBlockFrames || !block.input || !block.output || !validPitchParameters(v)
            || frames(v[PitchWindowMs])!=window)return false;
        for(uint32_t c=0;c<spec.channels;++c)if(!block.input[c] || !block.output[c])return false;
        shift(v[PitchSemitones]);aligned=v[PitchAttackAligned]!=0;mix.setTarget(v[PitchMixPercent]/100);
        const double dryStep=1/(.005*spec.sampleRate);
        for(uint32_t i=0;i<block.frames;++i) {
            const int64_t now=held.written++;
            const double left=block.input[0][i],right=spec.channels==2 ? block.input[1][i] : left,mean=.5*(left+right);
            held.rings[0].write(now,left);held.rings[1].write(now,right);held.control.write(now,mean);
            steer(mean);
            // Two places that do not look alike add up in power, not in level.
            double here=1,there=0;
            if(held.fading) {
                there=.5-.5*std::cos(Pi*held.fade);here=1-there;
                const double level=std::sqrt(here*here+there*there+2*here*there*held.fadeLikeness);here/=level;there/=level;
                held.fade+=held.fadeStep;
            }
            const double m=mix.next();dryShare=std::min(1.,dryShare+dryStep);
            for(uint32_t c=0;c<spec.channels;++c) {
                const auto& ring=held.rings[c];
                double wet=ring.read(held.reading);if(held.fading)wet=wet*here+ring.read(held.other)*there;
                double dry=ring.at(now-latency);if(dryShare<1)dry=dry*dryShare+ring.at(now-formerLatency)*(1-dryShare);
                const double out=balancedMix(dry,wet,m);
                if(!std::isfinite(out))return false;
                block.output[c][i]=out;
            }
            if(held.fading && held.fade>=1) {held.reading=held.other;held.fading=false;}
            held.reading+=ratio;held.other+=ratio;
        }
        return true;
    }
};
}
std::unique_ptr<ProcessingNode> createPitch(const PrepareSpec& spec,const NodeParameters& initial) {
    return std::make_unique<Pitch>(spec,initial);
}
}
