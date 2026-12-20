#pragma once
// The tuner: a YIN pitch estimate on a thread of its own, refined to the frequency of the note's
// first partial, or of a bass's second, the nearest note locked after a hysteresis, and a reference tone at that note
// whose two upper octaves fade in as the input comes closer to it. Turned on, its tone is heard
// alone, over the dry input or over the chain, at the device's rate, before the emergency mute.
//
// Its settings come already within the bounds the application describes: the engine neither
// clamps them nor holds defaults of its own.
//
// Real time: the audio thread only writes into a ring of fixed size and reads lock-free atomics;
// every buffer is allocated once, at construction. The analysis thread runs only while the tuner
// is on. The ring is a seqlock of samples: the writer claims the slots it is about to overwrite
// before writing them, and the reader drops a batch whose slots were claimed while it copied.

#include <algorithm>
#include <array>
#include <atomic>
#include <chrono>
#include <cmath>
#include <condition_variable>
#include <cstdint>
#include <memory>
#include <mutex>
#include <thread>
#include <utility>
#include <vector>

namespace namplivi::tuner {

// The audio thread takes no lock: every atomic it touches must be lock-free.
static_assert(std::atomic<float>::is_always_lock_free && std::atomic<double>::is_always_lock_free);
static_assert(std::atomic<uint32_t>::is_always_lock_free && std::atomic<bool>::is_always_lock_free);

enum class Wave : uint32_t { Square = 0, Sawtooth = 1, Sine = 2, Triangle = 3 };
// What plays under the tone.
enum class Under : uint32_t { Chain = 0, DryInput = 1, Nothing = 2 };

struct Settings {
    Under under{};
    Wave wave{};
    double referenceHz=0, thresholdCents=0, hysteresisMs=0;
    double toneDb=0, baseDb=0, octaveOneDb=0, octaveTwoDb=0;
};

// Whether `s` can be played: finite numbers, a reference and a threshold above zero. Its bounds
// are the application's.
inline bool playable(const Settings& s) {
    for(double v : {s.referenceHz,s.thresholdCents,s.hysteresisMs,s.toneDb,s.baseDb,s.octaveOneDb,s.octaveTwoDb})
        if(!std::isfinite(v)) return false;
    return s.referenceHz>0 && s.thresholdCents>0 && s.hysteresisMs>=0 && uint32_t(s.wave)<=3
        && uint32_t(s.under)<=2;
}

// What the tuner heard: the note locked (a MIDI number), how far the input is from it, and how
// many times a note was locked, so that a reader sees a new lock of the same note. Then what is
// worth telling the player: how many notes were played and had their pitch settle, how many times
// the distance changed while a note rang, and the distance at the last of these two.
struct Reading {
    bool locked=false;
    int note=0;
    double cents=0, frequency=0;
    uint64_t locks=0;
    uint64_t played=0, changed=0;
    double settledCents=0;
};

inline double midiToFrequency(double note,double reference) { return reference*std::pow(2.0,(note-69.0)/12.0); }

// The YIN estimate of `window`'s fundamental, 0 for silence or no clear pitch. `scratch` holds
// at least tauMax+1 values. Below `silence`, an RMS level, there is none: -60 dBFS by default.
inline double yin(const float* window,int windowSize,int tauMin,int tauMax,double rate,float* scratch,double silence=.001) {
    constexpr float threshold=.15f;
    double sum=0;
    for(int i=0;i<windowSize;++i) sum+=double(window[i])*window[i];
    if(std::sqrt(sum/windowSize)<silence) return 0;
    scratch[0]=1;
    for(int tau=1;tau<=tauMax;++tau) {
        float s=0;
        for(int j=0;j<tauMax;++j) { const float d=window[j]-window[j+tau];s+=d*d; }
        scratch[tau]=s;
    }
    float running=0;
    for(int tau=1;tau<=tauMax;++tau) {
        running+=scratch[tau];
        scratch[tau]=running<=0 ? 1.f : scratch[tau]*float(tau)/running;
    }
    int estimate=-1;
    for(int tau=tauMin;tau<=tauMax;++tau) {
        if(scratch[tau]<threshold) {
            while(tau+1<=tauMax && scratch[tau+1]<scratch[tau]) ++tau;
            estimate=tau;break;
        }
    }
    if(estimate<=0) return 0;
    double better=estimate;
    if(estimate>tauMin && estimate<tauMax) {
        const float s0=scratch[estimate-1],s1=scratch[estimate],s2=scratch[estimate+1];
        const float denominator=2.f*(2.f*s1-s2-s0);
        if(std::abs(denominator)>1e-9f) better+=double((s2-s0)/denominator);
    }
    return better>0 ? rate/better : 0;
}

// The frequency of the strongest peak of `x`'s spectrum within 60 cents of `hz`, and its
// amplitude. `x` holds `n` samples at `rate`, already weighted by a window whose weights sum to
// `weight`.
struct Peak { double hz=0, amplitude=0; };
inline Peak strongestNear(const float* x,int n,double rate,double weight,double hz) {
    auto power=[&](double f) {
        const double step=2*3.141592653589793*f/rate,dc=std::cos(step),ds=std::sin(step);
        double re=0,im=0,c=1,s=0;
        for(int i=0;i<n;++i) {
            re+=double(x[i])*c;im+=double(x[i])*s;
            const double next=c*dc-s*ds;s=s*dc+c*ds;c=next;
        }
        return re*re+im*im;
    };
    // Every 10 cents, then a golden-section search around the best, to a hundredth of a cent.
    constexpr int Steps=12;
    const double lo=hz*std::pow(2.0,-60/1200.0),ratio=std::pow(2.0,10/1200.0);
    double best=lo,bestPower=-1;
    for(int k=0;k<=Steps;++k) {
        const double candidate=lo*std::pow(ratio,k),p=power(candidate);
        if(p>bestPower) { bestPower=p;best=candidate; }
    }
    double a=best/ratio,b=best*ratio;
    constexpr double Golden=.6180339887498949;
    double x1=b-Golden*(b-a),x2=a+Golden*(b-a),p1=power(x1),p2=power(x2);
    for(int i=0;i<18;++i) {
        if(p1<p2) { a=x1;x1=x2;p1=p2;x2=a+Golden*(b-a);p2=power(x2); }
        else { b=x2;x2=x1;p2=p1;x1=b-Golden*(b-a);p1=power(x1); }
    }
    const double f=(a+b)/2;
    return {f,2*std::sqrt(power(f))/weight};
}

// What one step of the analysis found: the pitch heard (0: none), when, on the clock of the
// samples heard, and the samples it measured, which end at `end` and number `span`.
struct Estimate {
    double hz=0, ms=0;
    // False when the first partial fell away within its note, as it does where a string's two
    // vibrations beat against each other: its frequency then says nothing of the note.
    bool steady=true;
    // The string was struck within the samples since the last estimate.
    bool struck=false;
    uint64_t end=0;
    int span=0;
};

// The analysis, driven by the samples alone. YIN finds the note on a short window; the frequency
// is then measured as the strongest spectral peak near it, over the samples heard since that pitch
// began, up to four windows. YIN's period also follows a string's upper partials, which a string's
// stiffness stretches sharp: on recorded guitars it strayed by several cents from the first partial.
// Where the short window finds no note, a longer one looks for a bass's lowest strings. Their first
// partial is the one that strays: on recorded basses it is far weaker than those above it and, as the
// string's own vibrations beat, wanders by tens of cents while they stay together. Their frequency is
// half the second partial's.
class Analysis {
public:
    // The lowest note heard on the short window (below a guitar's low E with a margin), the lowest
    // on the long one (below a bass's low B), and the highest.
    static constexpr double MinimumHz=60, LowestHz=26, MaximumHz=1500, MaximumRate=192000;
    static constexpr int MaximumTau=int(MaximumRate/MinimumHz)+1;
    static constexpr int MaximumWindow=16384; // The next power of two above two periods of LowestHz.
    static constexpr int SpanWindows=4, MaximumSpan=MaximumWindow*SpanWindows;
    // The measure runs on the samples averaged down to at most twice this rate.
    static constexpr double MeasureRate=12000;
    // A bass's, and the search on the long window, on fewer: its note lies far lower.
    static constexpr double BassRate=3000;
    // -50 dBFS: under it, the mains' hum and the hand on the strings have a low pitch too, which is
    // no note. On the recorded basses a low string that rings stays above.
    static constexpr double BassSilence=.00316;
    // A first partial below this share of its strongest over the last half second is not steady.
    static constexpr double SteadyShare=.4, SteadyMs=500;
    // A string is struck where the sound's edge, the peak of its second difference, rises above
    // this many times its least of the last moments. The level alone does not tell: a string struck
    // again while it rings is hardly louder, but the pick's edge is far sharper than a ringing
    // string's. On the recorded guitars a ringing note never reaches 2.1 times.
    static constexpr double StrikeRise=2.5, StrikeMs=100;
    // Below this peak, about -54 dBFS, nothing is struck.
    static constexpr float StrikeLevel=.002f;

    // A window at `rate`: two periods of `lowest`, rounded up to a power of two.
    static int windowFor(double rate,double lowest=MinimumHz) {
        const int tauMax=int(std::ceil(rate/lowest));
        int size=2;while(size<tauMax*2) size*=2;
        return std::min(size,MaximumWindow);
    }

    Analysis() : history(MaximumSpan*2), scratch(MaximumTau+2), weighted(MaximumSpan) {}

    // Starts again at `rate`, which is within (0, MaximumRate].
    void prepare(double r) {
        rate=r;
        tauMax=std::min(MaximumTau,int(std::ceil(rate/MinimumHz)));
        tauMin=std::max(2,int(std::floor(rate/MaximumHz)));
        size=windowFor(rate);
        bassSize=windowFor(rate,LowestHz);
        hop=size/4;
        reduce=std::max(1,int(rate/MeasureRate));
        bassReduce=std::max(1,int(rate/BassRate));
        reset();
    }

    // Forgets the samples heard: what follows does not continue them.
    void reset() { filled=0;sinceHop=0;lastHz=0;bassRings=false;pitchSince=heard;strongest.fill({});edgesHeard=0; }

    // The samples between two estimates, and the samples of one window.
    int every() const { return hop; }
    int window() const { return size; }

    // Hears `n` samples; `found` receives an Estimate at every hop once a window is full.
    template<class Found> void hear(const float* x,int n,Found&& found) {
        while(n>0) {
            if(filled==int(history.size())) {
                std::copy(history.end()-MaximumSpan,history.end(),history.begin());
                filled=MaximumSpan;
            }
            const int take=std::min({n,hop-sinceHop,int(history.size())-filled});
            std::copy(x,x+take,history.begin()+filled);
            filled+=take;sinceHop+=take;heard+=uint64_t(take);clock+=1000.0*take/rate;
            x+=take;n-=take;
            if(sinceHop==hop) {
                sinceHop=0;
                const bool hit=strike();
                // What rang before says nothing of the note struck now.
                if(hit) { pitchSince=heard;strongest.fill({});struckSince=true; }
                if(filled>=size) {
                    auto e=estimate();
                    e.struck=std::exchange(struckSince,false);
                    found(e);
                }
            }
        }
    }

private:
    // Whether the string was struck within the last hop. Samples are averaged down to at most twice
    // 44.1 kHz, so that the noise above the guitar's band hides no edge at a higher rate.
    bool strike() {
        const int group=std::max(1,int(rate/44100));
        float edge=0,level=0;
        for(int i=filled-hop;i+group<=filled;i+=group) {
            float x=0;
            for(int j=0;j<group;++j) x+=history[size_t(i+j)];
            x/=float(group);
            edge=std::max(edge,std::abs(x-2*before+twoBefore));level=std::max(level,std::abs(x));
            twoBefore=before;before=x;
        }
        // A hop can be shorter than the period of a guitar's lowest note: two together hold one.
        const float now=std::max(edge,lastEdge);
        lastEdge=edge;
        const int kept=std::min(int(edges.size()),std::max(1,int(std::lround(StrikeMs*rate/1000/hop))-1));
        bool hit=false;
        if(edgesHeard>=2 && level>=StrikeLevel) {
            float least=now;
            auto heardBefore=[&](int k) { return edges[size_t((edgeAt-k+2*int(edges.size()))%int(edges.size()))]; };
            // A ringing bass's period can outlast two hops: as many more as hold one are taken together.
            const int more=bassRings ? std::max(0,int(std::ceil(rate/lastHz/hop))-2) : 0;
            // The newest one overlaps this hop's.
            for(int k=2;k+more<=std::min(edgesHeard,kept+1);++k) {
                float most=0;
                for(int j=0;j<=more;++j) most=std::max(most,heardBefore(k+j));
                least=std::min(least,most);
            }
            hit=now>StrikeRise*least;
        }
        if(hit) edgesHeard=0;
        edges[size_t(edgeAt)]=now;edgeAt=(edgeAt+1)%int(edges.size());
        ++edgesHeard;
        return hit;
    }

    // `m` samples into `weighted`, each the mean of `group` of those from `x` on.
    void average(const float* x,int m,int group) {
        for(int i=0;i<m;++i) {
            float sum=0;
            for(int j=0;j<group;++j) sum+=x[i*group+j];
            weighted[i]=sum/group;
        }
    }

    // The pitch of the samples that end at `last`, when it is below what the short window holds; 0
    // otherwise. The search covers the higher notes too: started at the lowest ones, it would take
    // a multiple of a guitar string's period for a bass's.
    double bassPitch(const float* last) {
        if(filled<bassSize) return 0;
        const double r=rate/bassReduce;
        const int longest=int(std::ceil(r/LowestHz));
        average(last-2*longest*bassReduce,2*longest,bassReduce);
        const double hz=yin(weighted.data(),2*longest,std::max(2,int(std::floor(r/MaximumHz))),longest,r,scratch.data(),BassSilence);
        return hz>r/longest && hz<=MinimumHz*1.02 ? hz : 0;
    }

    Estimate estimate() {
        Estimate e;e.ms=clock;e.end=heard;
        const float* last=history.data()+filled;
        // While a bass's string rings, the long window is asked first: the short one holds little more
        // than one of its periods, a part of which can pass for a higher note.
        double coarse=bassRings ? bassPitch(last) : 0;
        bool bass=coarse>0;
        if(!bass) {
            const bool asked=bassRings;
            coarse=yin(last-size,size,tauMin,tauMax,rate,scratch.data());
            // A period at the search's end is cut short there: the note is lower.
            bass=coarse<=rate/tauMax;
            if(bass) coarse=asked ? 0 : bassPitch(last);
        }
        bassRings=bass && coarse>0;
        if(coarse<=0) { lastHz=0;return e; }
        if(lastHz<=0 || std::abs(1200*std::log2(coarse/lastHz))>50) { pitchSince=heard;strongest.fill({}); }
        lastHz=coarse;
        // The samples since this pitch began, whole groups of `group`, at least one window.
        const int least=bass ? bassSize : size,group=bass ? bassReduce : reduce;
        int span=std::clamp(int(std::min<uint64_t>(heard-pitchSince,uint64_t(MaximumSpan))),least,
                            std::min(filled,least*SpanWindows));
        const int m=span/group;span=m*group;
        average(last-span,m,group);
        double weight=0;
        for(int i=0;i<m;++i) {
            const double w=.5-.5*std::cos(2*3.141592653589793*(i+.5)/m);
            weighted[i]=float(w*weighted[i]);weight+=w;
        }
        const int partial=bass ? 2 : 1;
        const Peak p=strongestNear(weighted.data(),m,rate/group,weight,partial*coarse);
        // The strongest first partial of this pitch in the last half second.
        double recent=p.amplitude;
        for(const auto& s : strongest) if(clock-s.ms<SteadyMs) recent=std::max(recent,s.amplitude);
        strongest[next]={clock,p.amplitude};next=(next+1)%strongest.size();
        e.hz=p.hz/partial;e.steady=p.amplitude>=SteadyShare*recent;e.span=span;
        return e;
    }

    struct Strength { double ms=-1e300, amplitude=0; };

    double rate=48000, clock=0;
    int tauMin=2, tauMax=2, size=4, bassSize=4, hop=1, reduce=1, bassReduce=1, filled=0, sinceHop=0;
    uint64_t heard=0, pitchSince=0;
    double lastHz=0;
    bool bassRings=false;
    std::vector<float> history, scratch, weighted;
    // Every estimate of the last half second: a hop is never shorter than 1/120 s.
    std::array<Strength,64> strongest{};
    size_t next=0;
    // The edges of the last hops, each with the hop before it.
    std::array<float,16> edges{};
    int edgeAt=0, edgesHeard=0;
    float before=0, twoBefore=0, lastEdge=0;
    bool struckSince=false;
};

class Tuner {
public:
    static constexpr uint32_t RingSize=1u<<15;
    // A pitch has settled when the measures of SettleMs lie within SettledCents, a tolerance that
    // grows with each PatienceMs a note played waits for it: two strings' vibrations that beat
    // never hold still. A distance has changed from ChangedCents on,
    // beyond most of the drift of a string left to ring. A string told out of tune while it rang is
    // told in tune again only EdgeCents away from there: at the threshold it would be told for ever.
    static constexpr double SettleMs=200, SettledCents=1, PatienceMs=400, ChangedCents=4,
        EdgeCents=1;

    Tuner() : ring(new std::atomic<float>[RingSize]), batch(RingSize/2) {
        for(uint32_t i=0;i<RingSize;++i) ring[i].store(0,std::memory_order_relaxed);
    }
    ~Tuner() { enable(false); }
    Tuner(const Tuner&)=delete;
    Tuner& operator=(const Tuner&)=delete;

    // Control: the device's rate, before its callbacks start.
    void prepare(double rate) {
        if(!(rate>=8000 && rate<=Analysis::MaximumRate)) return;
        deviceRate.store(rate);
        resetTone=true;
    }

    // Control: `s`, which `playable` accepts.
    void configure(const Settings& s) {
        under.store(s.under);
        wave.store(s.wave);
        reference.store(s.referenceHz);
        threshold.store(s.thresholdCents);
        hysteresis.store(s.hysteresisMs);
        toneGain.store(gain(s.toneDb));
        baseGain.store(gain(s.baseDb));
        octaveOneGain.store(gain(s.octaveOneDb));
        octaveTwoGain.store(gain(s.octaveTwoDb));
    }

    // Control: on starts the analysis thread with nothing heard yet; off stops it.
    void enable(bool on) {
        std::lock_guard lock(lifecycle);
        if(on==enabled.load()) return;
        if(on) {
            reading.store({});
            lockedNote=-1000;candidate=-1000;locks=0;
            telling={};recentCount=0;
            noteValid.store(false);
            resetTone=true;
            quit=false;
            enabled.store(true);
            analysis=std::thread([this] { run(); });
        } else {
            enabled.store(false);
            { std::lock_guard l(wake);quit=true; }
            woken.notify_all();
            if(analysis.joinable()) analysis.join();
        }
    }

    bool on() const noexcept { return enabled.load(std::memory_order_relaxed); }
    Under heardUnder() const noexcept { return under.load(std::memory_order_relaxed); }

    Reading read() const noexcept { return reading.load(); }

    // Audio: hears `dry` (null: silence) and gives the tone of `frames` samples into `tone`.
    void render(const float* dry,float* tone,int frames) noexcept {
        const double rate=deviceRate.load(std::memory_order_relaxed);
        if(resetTone.exchange(false)) {
            phase=octavePhase=secondPhase=0;presence=octave=secondOctave=0;
            frequency=targetHz.load();
        }
        double level=0;
        const uint32_t w=writeAt.load(std::memory_order_relaxed);
        // Claimed before the slots are overwritten: a reader copying them sees the claim after.
        claimedTo.store(w+uint32_t(frames),std::memory_order_relaxed);
        std::atomic_thread_fence(std::memory_order_release);
        for(int i=0;i<frames;++i) {
            float x=dry ? dry[i] : 0.f;
            if(!std::isfinite(x)) x=0;
            level+=double(x)*x;
            ring[(w+uint32_t(i))&(RingSize-1)].store(x,std::memory_order_relaxed);
        }
        writeAt.store(w+uint32_t(frames),std::memory_order_release);
        const bool present=frames>0 && std::sqrt(level/frames)>.001;
        const float targetPresence=noteValid.load(std::memory_order_relaxed) && present ? 1.f : 0.f;
        const double target=targetHz.load(std::memory_order_relaxed);
        const float oneTarget=octaveOneAmount.load(std::memory_order_relaxed);
        const float twoTarget=octaveTwoAmount.load(std::memory_order_relaxed);
        const float master=toneGain.load(std::memory_order_relaxed),base=baseGain.load(std::memory_order_relaxed);
        const float o1=octaveOneGain.load(std::memory_order_relaxed),o2=octaveTwoGain.load(std::memory_order_relaxed);
        const Wave kind=wave.load(std::memory_order_relaxed);
        // One-pole glides: 30 ms for the pitch and the presence, 80 ms for the octaves.
        const float fast=float(1-std::exp(-1/(.03*rate))),slow=float(1-std::exp(-1/(.08*rate)));
        for(int i=0;i<frames;++i) {
            frequency+=(target-frequency)*fast;
            presence+=(targetPresence-presence)*fast;
            octave+=(oneTarget-octave)*slow;
            secondOctave+=(twoTarget-secondOctave)*slow;
            const float value=master*presence*(sample(kind,phase)*base+sample(kind,octavePhase)*octave*o1
                                               +sample(kind,secondPhase)*secondOctave*o2);
            tone[i]=std::clamp(value,-1.f,1.f);
            phase=advance(phase,frequency/rate);
            octavePhase=advance(octavePhase,2*frequency/rate);
            secondPhase=advance(secondPhase,4*frequency/rate);
        }
    }

    // The note-locking step alone, for the analysis thread and the tests: `hz` heard (0: none) at
    // `nowMs`. A reading that is not `steady` locks a note but leaves the distance as it was.
    void hear(double hz,double nowMs,bool steady=true,bool struck=false) {
        const double ref=reference.load();
        if(struck) await(nowMs);
        if(hz<=0 || ref<=0) {
            candidate=-1000;recentCount=0;
            // A string damped or a knock has no pitch after it: no note was played.
            if(nowMs-std::max(pitchedAt,telling.since)>=SettleMs) telling.awaited=false;
            return;
        }
        pitchedAt=nowMs;
        const double exact=69+12*std::log2(hz/ref);
        const int nearest=int(std::lround(exact));
        if(nearest!=candidate) { candidate=nearest;candidateSince=nowMs; }
        bool locking=false;
        if(nearest!=lockedNote && nowMs-candidateSince>=hysteresis.load()) {
            lockedNote=nearest;++locks;locking=true;
            await(nowMs);
            targetHz.store(midiToFrequency(nearest,ref));
            noteValid.store(true);
        }
        if(lockedNote==-1000 || (!steady && !locking)) return;
        const double cents=1200*std::log2(hz/midiToFrequency(lockedNote,ref));
        const double limit=threshold.load(),wide=limit*8,distance=std::abs(cents);
        octaveOneAmount.store(float(std::clamp(1-distance/wide,0.0,1.0)));
        octaveTwoAmount.store(float(std::clamp(1-distance/limit,0.0,1.0)));
        if(nearest==lockedNote && steady) tell(cents,nowMs,limit);
        reading.store({true,lockedNote,cents,hz,locks,telling.played,telling.changed,telling.cents});
    }

private:
    void await(double nowMs) { telling.awaited=true;telling.since=nowMs;recentCount=0; }
    // Decides whether `cents`, heard at `nowMs`, is worth telling: the pitch of a note played once
    // it settles, then a distance that changed and settled again, or that has just come in tune, or
    // that settled out of tune after it was told in tune, however little it changed.
    void tell(double cents,double nowMs,double limit) {
        if(recentCount==int(recent.size())) { std::copy(recent.begin()+1,recent.end(),recent.begin());--recentCount; }
        recent[size_t(recentCount++)]={nowMs,cents};
        // The measures of the last SettleMs, with the one before them.
        int from=0;
        while(from+1<recentCount && nowMs-recent[size_t(from+1)].ms>=SettleMs) ++from;
        double low=cents,high=cents,nearest=std::abs(cents);
        for(int i=from;i<recentCount;++i) {
            low=std::min(low,recent[size_t(i)].cents);high=std::max(high,recent[size_t(i)].cents);
            nearest=std::min(nearest,std::abs(recent[size_t(i)].cents));
        }
        const double patience=telling.awaited ? std::max(1.0,(nowMs-telling.since)/PatienceMs) : 1;
        const bool settled=nowMs-recent[size_t(from)].ms>=SettleMs && high-low<=SettledCents*patience;
        const bool inTune=std::abs(cents)<limit,wasInTune=std::abs(telling.cents)<limit;
        const double moved=std::abs(cents-telling.cents);
        if(telling.awaited) {
            if(!settled) return;
            telling.awaited=telling.left=false;++telling.played;
        } else if(inTune ? !wasInTune && (!telling.left || moved>=EdgeCents)
                         : settled && (wasInTune ? nearest>=limit : moved>=ChangedCents)) {
            if(wasInTune) telling.left=true;
            ++telling.changed;
        } else return;
        telling.cents=cents;
    }

    static float sample(Wave kind,double p) noexcept {
        switch(kind) {
            case Wave::Sawtooth: return float(2*p-1);
            case Wave::Sine: return float(std::sin(p*6.283185307179586));
            case Wave::Triangle: return float(p<=.5 ? 4*p-1 : 3-4*p);
            case Wave::Square: default: return p<.5 ? 1.f : -1.f;
        }
    }
    static double advance(double p,double step) noexcept { p+=step;return p>=1 ? p-std::floor(p) : p; }
    static float gain(double db) { return float(std::pow(10.0,db/20)); }

    void run() {
        double rate=0;
        uint32_t readAt=writeAt.load(std::memory_order_acquire);
        auto heard=[this](const Estimate& e) { hear(e.hz,e.ms,e.steady,e.struck); };
        for(;;) {
            {
                std::unique_lock l(wake);
                woken.wait_for(l,std::chrono::milliseconds(5),[this] { return quit; });
                if(quit) return;
            }
            const double r=deviceRate.load();
            if(r!=rate) { rate=r;analyser.prepare(rate);readAt=writeAt.load(std::memory_order_acquire); }
            const uint32_t w=writeAt.load(std::memory_order_acquire);
            uint32_t ready=w-readAt;
            if(ready>uint32_t(batch.size())) {
                // Fell behind: it starts again from the newest window.
                analyser.reset();
                ready=uint32_t(analyser.window());readAt=w-ready;
            }
            if(ready<uint32_t(analyser.every())) continue;
            for(uint32_t i=0;i<ready;++i) batch[i]=ring[(readAt+i)&(RingSize-1)].load(std::memory_order_relaxed);
            std::atomic_thread_fence(std::memory_order_acquire);
            if(claimedTo.load(std::memory_order_relaxed)-readAt>RingSize) {
                // The writer came round while this batch was copied: it starts again.
                readAt=writeAt.load(std::memory_order_acquire);analyser.reset();continue;
            }
            readAt+=ready;
            analyser.hear(batch.data(),int(ready),heard);
        }
    }

    std::unique_ptr<std::atomic<float>[]> ring;
    // Analysis thread only.
    std::vector<float> batch;
    Analysis analyser;
    std::atomic<uint32_t> writeAt{0}, claimedTo{0};
    std::atomic<double> deviceRate{48000};

    std::mutex lifecycle, wake;
    std::condition_variable woken;
    bool quit=false;
    std::thread analysis;
    std::atomic<bool> enabled{false};

    std::atomic<Under> under{};
    static_assert(std::atomic<Under>::is_always_lock_free);
    std::atomic<Wave> wave{};
    static_assert(std::atomic<Wave>::is_always_lock_free);
    // Silent and deaf until configured.
    std::atomic<double> reference{0}, threshold{1}, hysteresis{0};
    std::atomic<float> toneGain{0}, baseGain{0}, octaveOneGain{0}, octaveTwoGain{0};

    // Analysis thread (and the tests' `hear`).
    int lockedNote=-1000, candidate=-1000;
    double candidateSince=0;
    uint64_t locks=0;
    struct Telling {
        // A note was played and its pitch has not settled yet.
        bool awaited=false;
        // It was told out of tune after it was told in tune, since it was played.
        bool left=false;
        double since=0;
        uint64_t played=0, changed=0;
        double cents=0;
    } telling;
    struct Heard { double ms=0, cents=0; };
    std::array<Heard,64> recent{};
    int recentCount=0;
    double pitchedAt=0;
    std::atomic<Reading> reading{};

    // Analysis to audio.
    std::atomic<double> targetHz{220};
    std::atomic<float> octaveOneAmount{0}, octaveTwoAmount{0};
    std::atomic<bool> noteValid{false};

    // Audio only.
    std::atomic<bool> resetTone{true};
    double phase=0, octavePhase=0, secondPhase=0, frequency=220;
    float presence=0, octave=0, secondOctave=0;
};

}
