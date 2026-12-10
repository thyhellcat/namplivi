#pragma once
// The tuner: a YIN pitch estimate on a thread of its own, refined to the frequency of the note's
// first partial, the nearest note locked after a hysteresis, and a reference tone at that note
// whose two upper octaves fade in as the input comes closer to it. Turned on, it is heard over the
// chain or over the dry input, at the device's rate, before the emergency mute.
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
#include <vector>

namespace namplivi::tuner {

// The audio thread takes no lock: every atomic it touches must be lock-free.
static_assert(std::atomic<float>::is_always_lock_free && std::atomic<double>::is_always_lock_free);
static_assert(std::atomic<uint32_t>::is_always_lock_free && std::atomic<bool>::is_always_lock_free);

enum class Wave : uint32_t { Square = 0, Sawtooth = 1, Sine = 2, Triangle = 3 };

struct Settings {
    bool bypassChain=false;
    Wave wave{};
    double referenceHz=0, thresholdCents=0, hysteresisMs=0;
    double toneDb=0, baseDb=0, octaveOneDb=0, octaveTwoDb=0;
};

// Whether `s` can be played: finite numbers, a reference and a threshold above zero. Its bounds
// are the application's.
inline bool playable(const Settings& s) {
    for(double v : {s.referenceHz,s.thresholdCents,s.hysteresisMs,s.toneDb,s.baseDb,s.octaveOneDb,s.octaveTwoDb})
        if(!std::isfinite(v)) return false;
    return s.referenceHz>0 && s.thresholdCents>0 && s.hysteresisMs>=0 && uint32_t(s.wave)<=3;
}

// What the tuner heard: the note locked (a MIDI number), how far the input is from it, and how
// many times a note was locked, so that a reader sees a new lock of the same note.
struct Reading {
    bool locked=false;
    int note=0;
    double cents=0, frequency=0;
    uint64_t locks=0;
};

inline double midiToFrequency(double note,double reference) { return reference*std::pow(2.0,(note-69.0)/12.0); }

// The YIN estimate of `window`'s fundamental, 0 for silence or no clear pitch. `scratch` holds
// at least tauMax+1 values.
inline double yin(const float* window,int windowSize,int tauMin,int tauMax,double rate,float* scratch) {
    constexpr float threshold=.15f;
    constexpr double silence=.001; // -60 dBFS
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
    uint64_t end=0;
    int span=0;
};

// The analysis, driven by the samples alone. YIN finds the note on a short window; the frequency
// is then measured as the strongest spectral peak near it, over the samples heard since that pitch
// began, up to four windows. YIN's period also follows a string's upper partials, which a string's
// stiffness stretches sharp: on recorded guitars it strayed by several cents from the first partial.
class Analysis {
public:
    // The lowest note heard (below low E with a margin) and the highest.
    static constexpr double MinimumHz=60, MaximumHz=1500, MaximumRate=192000;
    static constexpr int MaximumTau=int(MaximumRate/MinimumHz)+1;
    static constexpr int MaximumWindow=8192; // The next power of two above 2*MaximumTau.
    static constexpr int SpanWindows=4, MaximumSpan=MaximumWindow*SpanWindows;
    // The measure runs on the samples averaged down to at most twice this rate.
    static constexpr double MeasureRate=12000;
    // A first partial below this share of its strongest over the last half second is not steady.
    static constexpr double SteadyShare=.4, SteadyMs=500;

    // YIN's window at `rate`: two periods of the lowest note, rounded up to a power of two.
    static int windowFor(double rate) {
        const int tauMax=std::min(MaximumTau,int(std::ceil(rate/MinimumHz)));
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
        hop=size/4;
        reduce=std::max(1,int(rate/MeasureRate));
        reset();
    }

    // Forgets the samples heard: what follows does not continue them.
    void reset() { filled=0;sinceHop=0;lastHz=0;pitchSince=heard;strongest.fill({}); }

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
                if(filled>=size) found(estimate());
            }
        }
    }

private:
    Estimate estimate() {
        Estimate e;e.ms=clock;e.end=heard;
        const float* last=history.data()+filled;
        const double coarse=yin(last-size,size,tauMin,tauMax,rate,scratch.data());
        if(coarse<=0) { lastHz=0;return e; }
        if(lastHz<=0 || std::abs(1200*std::log2(coarse/lastHz))>50) { pitchSince=heard;strongest.fill({}); }
        lastHz=coarse;
        // The samples since this pitch began, whole groups of `reduce`, at least one window.
        int span=std::clamp(int(std::min<uint64_t>(heard-pitchSince,uint64_t(MaximumSpan))),size,
                            std::min(filled,size*SpanWindows));
        const int m=span/reduce;span=m*reduce;
        const float* from=last-span;
        double weight=0;
        for(int i=0;i<m;++i) {
            float sum=0;
            for(int j=0;j<reduce;++j) sum+=from[i*reduce+j];
            const double w=.5-.5*std::cos(2*3.141592653589793*(i+.5)/m);
            weighted[i]=float(w*sum/reduce);weight+=w;
        }
        const Peak p=strongestNear(weighted.data(),m,rate/reduce,weight,coarse);
        // The strongest first partial of this pitch in the last half second.
        double recent=p.amplitude;
        for(const auto& s : strongest) if(clock-s.ms<SteadyMs) recent=std::max(recent,s.amplitude);
        strongest[next]={clock,p.amplitude};next=(next+1)%strongest.size();
        e.hz=p.hz;e.steady=p.amplitude>=SteadyShare*recent;e.span=span;
        return e;
    }

    struct Strength { double ms=-1e300, amplitude=0; };

    double rate=48000, clock=0;
    int tauMin=2, tauMax=2, size=4, hop=1, reduce=1, filled=0, sinceHop=0;
    uint64_t heard=0, pitchSince=0;
    double lastHz=0;
    std::vector<float> history, scratch, weighted;
    // Every estimate of the last half second: a hop is never shorter than 1/120 s.
    std::array<Strength,64> strongest{};
    size_t next=0;
};

class Tuner {
public:
    static constexpr uint32_t RingSize=1u<<15;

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
        bypass.store(s.bypassChain);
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
    bool bypassing() const noexcept { return bypass.load(std::memory_order_relaxed); }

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
    void hear(double hz,double nowMs,bool steady=true) {
        const double ref=reference.load();
        if(hz<=0 || ref<=0) { candidate=-1000;return; }
        const double exact=69+12*std::log2(hz/ref);
        const int nearest=int(std::lround(exact));
        if(nearest!=candidate) { candidate=nearest;candidateSince=nowMs; }
        bool locking=false;
        if(nearest!=lockedNote && nowMs-candidateSince>=hysteresis.load()) {
            lockedNote=nearest;++locks;locking=true;
            targetHz.store(midiToFrequency(nearest,ref));
            noteValid.store(true);
        }
        if(lockedNote==-1000 || (!steady && !locking)) return;
        const double cents=1200*std::log2(hz/midiToFrequency(lockedNote,ref));
        const double limit=threshold.load(),wide=limit*8,distance=std::abs(cents);
        octaveOneAmount.store(float(std::clamp(1-distance/wide,0.0,1.0)));
        octaveTwoAmount.store(float(std::clamp(1-distance/limit,0.0,1.0)));
        reading.store({true,lockedNote,cents,hz,locks});
    }

private:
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
        auto heard=[this](const Estimate& e) { hear(e.hz,e.ms,e.steady); };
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

    std::atomic<bool> bypass{false};
    std::atomic<Wave> wave{};
    static_assert(std::atomic<Wave>::is_always_lock_free);
    // Silent and deaf until configured.
    std::atomic<double> reference{0}, threshold{1}, hysteresis{0};
    std::atomic<float> toneGain{0}, baseGain{0}, octaveOneGain{0}, octaveTwoGain{0};

    // Analysis thread (and the tests' `hear`).
    int lockedNote=-1000, candidate=-1000;
    double candidateSince=0;
    uint64_t locks=0;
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
