// The tuner (tuner.h): the YIN estimate on known pitches, the note locked after its hysteresis,
// the tone's pitch, layers and silence, the analysis thread end to end, and, in the workshop, the
// measure on real guitar and bass notes.
#include "tuner.h"
#include <algorithm>
#include <chrono>
#include <cmath>
#include <complex>
#include <cstdio>
#include <filesystem>
#include <fstream>
#include <string>
#include <stdexcept>
#include <thread>
#include <vector>

namespace {
uint64_t checks=0;
void check(bool good,const char* label) { ++checks;if(!good)throw std::runtime_error(label); }
void near(double actual,double expected,double tolerance,const char* label) {
    ++checks;
    if(!std::isfinite(actual) || std::abs(actual-expected)>tolerance) {
        std::fprintf(stderr,"%s: actual %.9g expected %.9g tolerance %.9g\n",label,actual,expected,tolerance);
        throw std::runtime_error(label);
    }
}
constexpr double Pi=3.141592653589793;

// Stands in for a guitar string with a steady sum of the fundamental and two exact harmonics: it
// has no attack, no decay and no inharmonicity, and no measure of a real string backs it. It checks
// the estimate, the lock and the tone on a known frequency; the accuracy on real strings is the
// recordings' check below.
std::vector<float> note(double hz,double rate,int frames,double amplitude=.3) {
    std::vector<float> out(frames);
    for(int i=0;i<frames;++i) {
        const double t=i/rate;
        out[i]=float(amplitude*(std::sin(2*Pi*hz*t)+.5*std::sin(4*Pi*hz*t)+.25*std::sin(6*Pi*hz*t))/1.75);
    }
    return out;
}

double estimate(double hz,double rate) {
    const int tauMax=int(std::ceil(rate/namplivi::tuner::Analysis::MinimumHz));
    const int tauMin=std::max(2,int(std::floor(rate/namplivi::tuner::Analysis::MaximumHz)));
    int size=2;while(size<tauMax*2)size*=2;
    auto signal=note(hz,rate,size);
    std::vector<float> scratch(tauMax+2);
    return namplivi::tuner::yin(signal.data(),size,tauMin,tauMax,rate,scratch.data());
}

double cents(double a,double b) { return 1200*std::log2(a/b); }

// The application's defaults (namplivi-core's tuner descriptors): the engine holds none.
namplivi::tuner::Settings defaults() {
    namplivi::tuner::Settings s;
    s.wave=namplivi::tuner::Wave::Sawtooth;
    s.referenceHz=440;s.thresholdCents=1;s.hysteresisMs=100;
    s.toneDb=-18;s.baseDb=-12;s.octaveOneDb=-8;s.octaveTwoDb=-6;
    return s;
}

// The fundamental of `x`, by counting upward zero crossings.
double crossings(const std::vector<float>& x,double rate) {
    int first=-1,last=-1,count=0;
    for(size_t i=1;i<x.size();++i) if(x[i-1]<0 && x[i]>=0) { if(first<0)first=int(i);last=int(i);++count; }
    return count>1 ? (count-1)*rate/(last-first) : 0;
}

void yinFindsTheGuitarsNotes() {
    // Low E, A, D, G, B, high E, and the twelfth fret of high E, at the common rates.
    for(double rate : {44100.0,48000.0,96000.0})
        for(double hz : {82.41,110.0,146.83,196.0,246.94,329.63,659.26})
            near(cents(estimate(hz,rate),hz),0,3,"YIN within 3 cents of the note played");
    std::vector<float> silence(4096,0.f),scratch(1000);
    check(namplivi::tuner::yin(silence.data(),2048,32,800,48000,scratch.data())==0,"silence has no pitch");
}

void aNoteLocksOnlyAfterItsHysteresis() {
    namplivi::tuner::Tuner t;
    auto s=defaults();s.hysteresisMs=100;t.configure(s);
    t.hear(110,0);
    check(!t.read().locked,"nothing locked at the first estimate");
    t.hear(110,60);
    check(!t.read().locked,"nothing locked before the hysteresis");
    t.hear(110,100);
    auto r=t.read();
    check(r.locked && r.note==45 && r.locks==1,"A2 locked once the hysteresis passed");
    near(r.cents,0,1e-9,"A2 heard in tune");
    // Five cents sharp: the same note, its distance said.
    t.hear(110*std::pow(2.0,5/1200.0),120);
    r=t.read();
    check(r.note==45 && r.locks==1,"a sharp A2 is still A2");
    near(r.cents,5,1e-6,"five cents sharp");
    // A brief slip to B2 changes nothing; a held one locks it.
    t.hear(123.47,130);t.hear(110,150);
    check(t.read().note==45,"a slip shorter than the hysteresis is ignored");
    t.hear(123.47,200);t.hear(123.47,300);
    r=t.read();
    check(r.note==47 && r.locks==2,"B2 locked once held");
    // Silence keeps the last note.
    t.hear(0,400);
    check(t.read().note==47,"silence keeps the note locked");
}

void theReferencePitchMovesTheNotes() {
    namplivi::tuner::Tuner t;
    auto s=defaults();s.referenceHz=432;s.hysteresisMs=50;t.configure(s);
    t.hear(432,0);t.hear(432,50);
    auto r=t.read();
    check(r.note==69,"432 Hz is A4 with A4 at 432 Hz");
    near(r.cents,0,1e-9,"and in tune");
}

std::vector<float> renderTone(namplivi::tuner::Tuner& t,const std::vector<float>& input,double rate) {
    std::vector<float> tone(input.size());
    for(size_t at=0;at<input.size();at+=256) {
        const int n=int(std::min<size_t>(256,input.size()-at));
        t.render(input.data()+at,tone.data()+at,n);
    }
    (void)rate;
    return tone;
}

void theToneSoundsTheLockedNoteWhileTheInputPlays() {
    const double rate=48000;
    namplivi::tuner::Tuner t;t.prepare(rate);
    auto s=defaults();s.wave=namplivi::tuner::Wave::Sine;s.toneDb=0;s.baseDb=-12;s.octaveOneDb=-60;s.octaveTwoDb=-60;
    t.configure(s);
    // Before a lock, silence.
    auto input=note(110,rate,4800);
    auto tone=renderTone(t,input,rate);
    float peak=0;for(float x : tone)peak=std::max(peak,std::abs(x));
    check(peak==0,"no tone before a note is locked");
    // Locked on A2, out of tune by 40 cents: the base tone at the note itself, at its level.
    t.hear(110*std::pow(2.0,40/1200.0),0);t.hear(110*std::pow(2.0,40/1200.0),100);
    tone=renderTone(t,note(110,rate,48000),rate);
    std::vector<float> settled(tone.begin()+24000,tone.end());
    near(cents(crossings(settled,rate),110),0,2,"the tone is at A2, not at the input's pitch");
    peak=0;for(float x : settled)peak=std::max(peak,std::abs(x));
    near(peak,std::pow(10.0,-12/20.0),.01,"the base layer at -12 dB");
    // Silence in: the tone fades out.
    tone=renderTone(t,std::vector<float>(48000,0.f),rate);
    peak=0;for(size_t i=24000;i<tone.size();++i)peak=std::max(peak,std::abs(tone[i]));
    check(peak<1e-4,"no tone without input");
}

void theOctavesComeInAsTheNoteComesInTune() {
    const double rate=48000;
    namplivi::tuner::Tuner t;t.prepare(rate);
    auto s=defaults();s.wave=namplivi::tuner::Wave::Sine;s.toneDb=0;s.baseDb=-60;s.octaveOneDb=-6;s.octaveTwoDb=-60;s.thresholdCents=6;
    t.configure(s);
    auto level=[&](double off) {
        t.hear(110*std::pow(2.0,off/1200.0),0);t.hear(110*std::pow(2.0,off/1200.0),1000);
        auto tone=renderTone(t,note(110,rate,48000),rate);
        float peak=0;for(size_t i=36000;i<tone.size();++i)peak=std::max(peak,std::abs(tone[i]));
        return double(peak);
    };
    const double far=level(49),closer=level(24),tuned=level(0);
    check(far<.01,"49 cents away: no first octave (beyond eight thresholds)");
    check(closer>far && closer<tuned,"the first octave grows as the note comes closer");
    near(tuned,std::pow(10.0,-6/20.0),.01,"in tune: the first octave at its level");
}

void anUnconfiguredTunerIsSilentAndDeaf() {
    namplivi::tuner::Tuner t;t.prepare(48000);
    t.hear(110,0);t.hear(110,1000);
    check(!t.read().locked,"no note locked before the settings arrive");
    auto tone=renderTone(t,note(110,48000,4800),48000);
    for(float x : tone) check(x==0,"no tone before the settings arrive");
}

void unplayableSettingsAreRefused() {
    check(namplivi::tuner::playable(defaults()),"the application's defaults play");
    auto s=defaults();s.referenceHz=std::nan("");
    check(!namplivi::tuner::playable(s),"a reference that is not a number");
    s=defaults();s.toneDb=INFINITY;
    check(!namplivi::tuner::playable(s),"an infinite level");
    s=defaults();s.referenceHz=0;
    check(!namplivi::tuner::playable(s),"a reference of zero");
    s=defaults();s.thresholdCents=0;
    check(!namplivi::tuner::playable(s),"a threshold of zero");
}

// The audio thread writes far faster than the analysis reads, coming round the ring while a
// batch is copied: the reader drops that batch and still locks the note; under
// ThreadSanitizer, no race is reported.
void theRingStaysSafeWhenTheWriterComesRound() {
    const double rate=48000;
    namplivi::tuner::Tuner t;t.prepare(rate);
    auto s=defaults();s.hysteresisMs=50;t.configure(s);
    t.enable(true);
    auto input=note(110,rate,int(rate));
    std::vector<float> tone(256);
    const auto until=std::chrono::steady_clock::now()+std::chrono::seconds(3);
    while(!t.read().locked && std::chrono::steady_clock::now()<until)
        for(size_t at=0;at+256<=input.size();at+=256) t.render(input.data()+at,tone.data(),256);
    t.enable(false);
    const auto r=t.read();
    check(r.locked && r.note==45,"A2 locked while the writer laps the reader");
    near(r.cents,0,3,"A2 in tune");
}

void theAnalysisThreadHearsTheInput() {
    const double rate=48000;
    namplivi::tuner::Tuner t;t.prepare(rate);
    auto s=defaults();s.hysteresisMs=50;t.configure(s);
    t.enable(true);
    auto input=note(196,rate,int(rate)); // G3 for a second, at the device's pace.
    std::vector<float> tone(256);
    for(size_t at=0;at+256<=input.size();at+=256) {
        t.render(input.data()+at,tone.data(),256);
        std::this_thread::sleep_for(std::chrono::microseconds(5333));
    }
    t.enable(false);
    const auto r=t.read();
    check(r.locked && r.note==55,"G3 heard and locked by the analysis thread");
    near(r.cents,0,3,"G3 in tune");
    // Off and on again: nothing heard yet.
    t.enable(true);
    check(!t.read().locked,"a new start forgets the last note");
    t.enable(false);
}

// The reference pitch of a recorded note: the frequency of its first partial over given samples,
// measured apart from the tuner. The signal is shifted down by the note's nominal frequency, so
// that the first partial sits near 0 Hz, then averaged three times over one nominal period, which
// removes the other partials; the slope of the unwrapped phase over the samples, fitted by least
// squares, is the first partial's distance from the nominal frequency.
class FirstPartial {
public:
    FirstPartial(const std::vector<float>& x,double nominal,double rate) : nominal(nominal),rate(rate),z(x.size()) {
        for(size_t i=0;i<x.size();++i) z[i]=double(x[i])*std::polar(1.0,-2*Pi*nominal*double(i)/rate);
        const size_t period=size_t(std::lround(rate/nominal));
        std::vector<std::complex<double>> trailing(z.size());
        for(int pass=0;pass<3;++pass) {
            std::complex<double> sum=0;
            for(size_t i=0;i<z.size();++i) {
                sum+=z[i];
                if(i>=period) sum-=z[i-period];
                trailing[i]=sum/double(period);
            }
            // The mean ending half a period later is the one centred on i.
            for(size_t i=0;i<z.size();++i) z[i]=trailing[std::min(z.size()-1,i+period/2)];
        }
    }
    // Over the samples [from, to).
    double hz(size_t from,size_t to) const {
        double previous=0,unwrap=0,n=0,sx=0,sy=0,sxx=0,sxy=0;
        for(size_t i=from;i<to;++i) {
            const double phase=std::arg(z[i]);
            if(i>from) { if(phase-previous>Pi)unwrap-=2*Pi;else if(phase-previous<-Pi)unwrap+=2*Pi; }
            previous=phase;
            const double x=double(i-from),y=phase+unwrap;
            n+=1;sx+=x;sy+=y;sxx+=x*x;sxy+=x*y;
        }
        return nominal+(n*sxy-sx*sy)/(n*sxx-sx*sx)*rate/(2*Pi);
    }
private:
    double nominal,rate;
    std::vector<std::complex<double>> z;
};

// The reference on a known stretched note: the low E's first partial 7 cents above its nominal
// frequency, its upper partials sharper still as a wound string's are, and its level decaying.
void theReferenceFindsTheFirstPartial() {
    const double rate=44100,nominal=82.41,first=nominal*std::pow(2.0,7/1200.0);
    std::vector<float> x(static_cast<size_t>(rate));
    for(size_t i=0;i<x.size();++i) {
        const double t=double(i)/rate;
        double v=0;
        for(int k=1;k<=12;++k) v+=std::sin(2*Pi*first*k*std::sqrt((1+.0002*k*k)/1.0002)*t)/k;
        x[i]=float(.3*std::exp(-t)*v);
    }
    const FirstPartial reference(x,nominal,rate);
    near(cents(reference.hz(11025,11025+8192),first),0,.02,"the reference finds the first partial");
}

// What the tuner tells of `samples`, in order: a note played, at its settled distance, or a distance
// that changed while a note rang.
struct Told {
    bool played=false;
    double ms=0, cents=0;
    int note=0;
};
std::vector<Told> told(const std::vector<float>& samples,double rate,double threshold) {
    namplivi::tuner::Tuner t;
    auto s=defaults();s.thresholdCents=threshold;t.configure(s);
    namplivi::tuner::Analysis a;a.prepare(rate);
    std::vector<Told> out;
    uint64_t played=0,changed=0;
    a.hear(samples.data(),int(samples.size()),[&](const namplivi::tuner::Estimate& e) {
        t.hear(e.hz,e.ms,e.steady,e.struck);
        const auto r=t.read();
        check(r.played-played+r.changed-changed<=1,"one thing told at a time");
        if(r.played!=played || r.changed!=changed) out.push_back({r.played!=played,e.ms,r.settledCents,r.note});
        played=r.played;changed=r.changed;
    });
    return out;
}

// Stands in for a string struck, then turned while it rings: twelve exact harmonics that start at
// once and fade, their frequency `cents` away from 110 Hz at each moment. It has neither the pick's
// noise nor a string's inharmonicity, and is heard where a recording cannot be: no recording of the
// repository has a string's pitch turned under the hand.
template<class Cents> std::vector<float> struckString(double seconds,double rate,Cents&& off) {
    std::vector<float> out(static_cast<size_t>(seconds*rate));
    double phase=0;
    for(size_t i=0;i<out.size();++i) {
        const double t=double(i)/rate;
        double v=0;
        for(int k=1;k<=12;++k) v+=std::sin(k*phase)/k;
        out[i]=float(.15*std::exp(-.7*t)*v);
        phase+=2*Pi*110*std::pow(2.0,off(t)/1200.0)/rate;
    }
    return out;
}

void theNotesPlayedAndTheChangesOfPitchAreToldOnceEach() {
    const double rate=48000;
    for(double device : {44100.0,rate,192000.0}) {
        const auto held=told(struckString(3,device,[](double) { return -12.0; }),device,3);
        check(held.size()==1 && held[0].played && held[0].note==45,"a string held is told once");
        near(held[0].cents,-12,1,"at its own distance");
    }
    // Turned from 20 cents flat to in tune within a second, then left alone; then turned away.
    auto turned=[](double t) {
        return t<1 ? -20.0 : t<2 ? -20+20*(t-1) : t<3 ? 0.0 : t<3.5 ? 20*(t-3) : 10.0;
    };
    const auto turns=told(struckString(4.5,rate,turned),rate,3);
    for(const auto& e : turns) std::printf("tuner_tests: turned, %s at %.0f ms, %.2f cents\n",e.played ? "played" : "changed",e.ms,e.cents);
    check(turns.size()==3,"a string turned: the note, in tune, then away");
    check(turns[0].played && !turns[1].played && !turns[2].played,"the note is told once");
    near(turns[0].cents,-20,1,"the note at its distance before the turn");
    check(std::abs(turns[1].cents)<3 && turns[1].ms<2200,"in tune as soon as it is, without waiting for the turn's end to settle");
    near(turns[2].cents,10,1,"the new distance once it has settled");
    // Told in tune as it crosses the threshold, then settling out of it by less than a change.
    auto slipping=[](double t) { return t<1 ? -20.0 : t<1.9 ? -20+20*(t-1) : t<2.1 ? -2.0 : -4.0; };
    const auto slipped=told(struckString(4,rate,slipping),rate,3);
    for(const auto& e : slipped) std::printf("tuner_tests: slipped, %s at %.0f ms, %.2f cents\n",e.played ? "played" : "changed",e.ms,e.cents);
    check(slipped.size()==3 && std::abs(slipped[1].cents)<3,"a string that slips back: the note, in tune, then out of tune");
    near(slipped[2].cents,-4,.5,"out of tune, at the distance it settled at");
    // Drifting to and fro across the threshold, as little as a ringing string does.
    for(double wobble : {.2,.4}) {
        const auto edge=told(struckString(6,rate,[&](double t) { return 3+wobble*std::sin(2*Pi*.5*t); }),rate,3);
        std::printf("tuner_tests: %.1f cents around the threshold, %d told\n",wobble,int(edge.size()));
        check(edge.size()<=3,"no chatter at the threshold's edge");
    }
    // Struck twice: told twice, though nothing else changed.
    auto twice=struckString(1.5,rate,[](double) { return 7.0; });
    const auto again=twice;twice.insert(twice.end(),again.begin(),again.end());
    const auto both=told(twice,rate,3);
    check(both.size()==2 && both[0].played && both[1].played,"the same note struck twice is told twice");
    // Silent in between, and wherever the strike falls among the estimates.
    for(size_t shift=0;shift<512;shift+=64) {
        auto apart=again;
        apart.resize(apart.size()+14400+shift,0.f);
        apart.insert(apart.end(),again.begin(),again.end());
        check(told(apart,rate,3).size()==2,"the same note struck again after a silence is told again");
    }
    // Damped by the hand: a knock with no pitch after it, then silence.
    auto damped=struckString(1.5,rate,[](double) { return 7.0; });
    for(int i=0;i<2400;++i) damped.push_back(float((i*7919%2001-1000)/1000.0*.3*std::exp(-i/300.0)));
    damped.resize(damped.size()+size_t(rate),0.f);
    check(told(damped,rate,3).size()==1,"a string damped is not a note played");
}

#ifdef NAMPLIVI_TUNER_RECORDINGS
// A recorded note, mono PCM, with its MIDI pitch and its onset.
struct Recording {
    std::string name;
    double rate=0,onset=0;
    int pitch=0;
    std::vector<float> samples;
};

double annotation(const std::string& xml,const std::string& tag) {
    const auto at=xml.find("<"+tag+">");
    check(at!=std::string::npos,"annotation tag missing");
    return std::stod(xml.substr(at+tag.size()+2));
}

// The samples of `wav`, 16 or 24 bits.
Recording loadSamples(const std::filesystem::path& wav) {
    Recording r;r.name=wav.parent_path().filename().string()+"/"+wav.filename().string();
    std::ifstream file(wav,std::ios::binary);
    const std::vector<unsigned char> bytes((std::istreambuf_iterator<char>(file)),{});
    auto u16=[&](size_t i) { return uint32_t(bytes[i])|uint32_t(bytes[i+1])<<8; };
    auto u32=[&](size_t i) { return u16(i)|u16(i+2)<<16; };
    check(bytes.size()>12 && std::string(bytes.begin(),bytes.begin()+4)=="RIFF","a WAV file");
    size_t width=2;
    for(size_t at=12;at+8<=bytes.size();) {
        const std::string id(bytes.begin()+long(at),bytes.begin()+long(at)+4);
        const uint32_t size=u32(at+4);
        if(id=="fmt ") {
            check(u16(at+8)==1 && u16(at+10)==1 && (u16(at+22)==16 || u16(at+22)==24),"mono 16-bit or 24-bit PCM");
            r.rate=u32(at+12);width=u16(at+22)/8;
        } else if(id=="data") {
            for(size_t i=at+8;i+width<=at+8+size;i+=width) {
                const uint32_t high=width==2 ? u16(i)<<16 : (u16(i)|uint32_t(bytes[i+2])<<16)<<8;
                r.samples.push_back(float(double(int32_t(high))/2147483648.0));
            }
        }
        at+=8+size+(size&1);
    }
    check(r.rate>0 && !r.samples.empty(),"a recording with samples");
    return r;
}

// A note of IDMT-SMT-Guitar, its pitch and its onset read from its annotation.
Recording load(const std::filesystem::path& wav) {
    Recording r=loadSamples(wav);
    auto xmlPath=wav;xmlPath.replace_extension(".xml");
    std::ifstream xmlFile(xmlPath);
    const std::string xml((std::istreambuf_iterator<char>(xmlFile)),{});
    r.pitch=int(annotation(xml,"pitch"));r.onset=annotation(xml,"onsetSec");
    return r;
}

const std::vector<Recording>& recordings() {
    static const std::vector<Recording> all=[] {
        std::vector<std::filesystem::path> paths;
        for(const auto& entry : std::filesystem::recursive_directory_iterator(NAMPLIVI_TUNER_RECORDINGS))
            if(entry.path().extension()==".wav") paths.push_back(entry.path());
        std::sort(paths.begin(),paths.end());
        std::vector<Recording> out;
        for(const auto& p : paths) out.push_back(load(p));
        return out;
    }();
    // Four pickup settings on two guitars, each with six open strings and six twelfth frets.
    check(all.size()==48,"the 48 recorded notes");
    return all;
}

// What the tuner reads, measure after measure, from `samples` heard in device-sized blocks.
struct Measure {
    namplivi::tuner::Estimate estimate;
    namplivi::tuner::Reading reading;
};
std::vector<Measure> measures(const std::vector<float>& samples,double rate) {
    namplivi::tuner::Tuner t;t.configure(defaults());
    namplivi::tuner::Analysis a;a.prepare(rate);
    std::vector<Measure> out;
    for(size_t at=0;at<samples.size();at+=256) {
        const int n=int(std::min<size_t>(256,samples.size()-at));
        a.hear(samples.data()+at,n,[&](const namplivi::tuner::Estimate& e) {
            t.hear(e.hz,e.ms,e.steady,e.struck);
            out.push_back({e,t.read()});
        });
    }
    return out;
}

// Every measure taken once the note is locked is within 1 cent of the first partial over the
// samples it measured; a held reading moves less than 1 cent from one measure to the next. Where
// the first partial falls away the reading is kept, and the measure after it, compared with the
// first partial like any other, is not a step: the string's pitch moved meanwhile.
void theTunerIsRightToOneCentOnRealGuitars() {
    double worst=0,worstStep=0;
    std::string worstName,worstStepName;
    int kept=0,total=0;
    for(const auto& r : recordings()) {
        const double nominal=440*std::pow(2.0,(r.pitch-69)/12.0);
        const FirstPartial reference(r.samples,nominal,r.rate);
        double previous=0;
        bool follows=false;
        int compared=0;
        for(const auto& m : measures(r.samples,r.rate)) {
            if(!m.reading.locked || m.estimate.hz<=0) { follows=false;continue; }
            check(m.reading.note==r.pitch,"the recorded note is the one locked");
            ++total;
            if(!m.estimate.steady) { ++kept;follows=false;continue; }
            const double heard=cents(m.reading.frequency,reference.hz(m.estimate.end-uint64_t(m.estimate.span),m.estimate.end));
            if(std::abs(heard)>worst) { worst=std::abs(heard);worstName=r.name; }
            const double now=cents(m.reading.frequency,nominal);
            if(follows && std::abs(now-previous)>worstStep) { worstStep=std::abs(now-previous);worstStepName=r.name; }
            previous=now;follows=true;++compared;
        }
        check(compared>0,"the recorded note is measured");
    }
    std::printf("tuner_tests: worst distance from the first partial %.3f cents (%s), worst step %.3f cents (%s),"
        " %d of %d measures kept the reading\n",worst,worstName.c_str(),worstStep,worstStepName.c_str(),kept,total);
    near(worst,0,1,"every measure within 1 cent of the first partial");
    near(worstStep,0,1,"a held reading moves less than 1 cent from one measure to the next");
}

// Every recorded note is told once as played, whole, and once more when it is struck again: the
// same recording, full or half as loud, over the first stopped by the pick. The distance told is
// the string's over the half second that follows, but for what the string drifts by itself.
void theRecordedNotesAreToldAtEachStrike() {
    std::vector<double> errors,delays;
    int cameIn=0,wentOut=0,struckAgain=0,toldAgain=0;
    for(const auto& r : recordings()) {
        const double nominal=440*std::pow(2.0,(r.pitch-69)/12.0);
        const FirstPartial reference(r.samples,nominal,r.rate);
        int played=0;
        for(const auto& e : told(r.samples,r.rate,3)) {
            if(!e.played) { ++(std::abs(e.cents)<3 ? cameIn : wentOut);continue; }
            ++played;
            check(e.note==r.pitch,"the recorded note is the one told");
            delays.push_back(e.ms-r.onset*1000);
            const size_t from=size_t(e.ms*r.rate/1000),to=std::min(r.samples.size(),from+size_t(r.rate/2));
            errors.push_back(std::abs(e.cents-cents(reference.hz(from,to),nominal)));
        }
        check(played==1,"a recorded note that rings and fades is told once");
        for(float gain : {1.f,.5f}) {
            std::vector<float> both(r.samples.begin(),r.samples.begin()+long((r.onset+1.2)*r.rate));
            const size_t join=both.size(),fade=size_t(.005*r.rate);
            for(size_t i=0;i<fade;++i) both[join-1-i]*=float(i)/float(fade);
            for(size_t i=size_t(std::max(0.0,r.onset-.005)*r.rate);i<r.samples.size();++i) both.push_back(gain*r.samples[i]);
            int after=0;
            for(const auto& e : told(both,r.rate,3)) after+=e.played && e.ms>1000.0*double(join)/r.rate;
            check(after<=1,"a note struck again is never told twice");
            ++struckAgain;toldAgain+=after;
        }
    }
    auto at=[](std::vector<double> v,double share) { std::sort(v.begin(),v.end());return v[size_t(share*double(v.size()-1))]; };
    std::printf("tuner_tests: told %.0f ms after the strike (median), %.0f ms at most; distance told against the string's next half"
        " second %.2f cents (median), %.2f at most; %d times in tune and %d times out of it told in %d notes; struck again, %d of %d told\n",at(delays,.5),at(delays,1),
        at(errors,.5),at(errors,1),cameIn,wentOut,int(recordings().size()),toldAgain,struckAgain);
    near(at(errors,1),0,3,"the distance told is the settled note's");
    check(toldAgain==struckAgain,"a note struck again is told again");
}

// An open string, then its twelfth fret: the new note is locked once it has held for the hold
// set, counted from the moment one analysis window has heard it, to the next estimate.
void aNewNoteLocksWithinTheHold() {
    auto find=[](const std::string& name) -> const Recording& {
        for(const auto& r : recordings()) if(r.name.find(name)!=std::string::npos) return r;
        throw std::runtime_error("recording missing: "+name);
    };
    for(const auto& [open,fret] : {std::pair{"G53-45200-1111-00014","G53-57212-1111-00026"},
                                   std::pair{"G53-40100-1111-235","G53-52112-1111-247"}}) {
        const auto& a=find(open);const auto& b=find(fret);
        std::vector<float> both(a.samples.begin(),a.samples.begin()+long(a.rate*1.2));
        const size_t start=both.size();
        both.insert(both.end(),b.samples.begin(),b.samples.end());
        const double onsetMs=(double(start)/a.rate+b.onset)*1000;
        namplivi::tuner::Analysis analysis;analysis.prepare(a.rate);
        const double windowMs=1000.0*analysis.window()/a.rate,hopMs=1000.0*analysis.every()/a.rate;
        double lockedMs=-1;
        for(const auto& m : measures(both,a.rate))
            if(lockedMs<0 && m.reading.locked && m.reading.note==b.pitch) lockedMs=m.estimate.ms;
        check(lockedMs>onsetMs,"the twelfth fret is locked after it is played");
        check(lockedMs-onsetMs<=defaults().hysteresisMs+windowMs+hopMs,"locked within the hold once a window heard it");
    }
}

// The low E and A strings, open, of the three basses of IDMT-SMT-Bass, plucked and picked: the E
// with its three pickup settings, the A with both pickups. The file's name gives the string; the
// note starts where the sound first reaches a tenth of its peak.
const std::vector<Recording>& bassRecordings() {
    static const std::vector<Recording> all=[] {
        std::vector<Recording> out;
        for(const auto& entry : std::filesystem::directory_iterator(NAMPLIVI_TUNER_BASS_RECORDINGS)) {
            if(entry.path().extension()!=".wav") continue;
            auto r=loadSamples(entry.path());
            r.pitch=r.name.ends_with("_1_0.wav") ? 28 : 33;
            float peak=0;for(float x : r.samples) peak=std::max(peak,std::abs(x));
            size_t at=0;while(std::abs(r.samples[at])<peak/10) ++at;
            r.onset=double(at)/r.rate;
            out.push_back(std::move(r));
        }
        std::sort(out.begin(),out.end(),[](const auto& a,const auto& b) { return a.name<b.name; });
        return out;
    }();
    check(all.size()==24,"the 24 recorded bass notes");
    return all;
}

// `r` played `semitones` lower, as a tape slowed down: windowed-sinc interpolation.
Recording slowed(const Recording& r,int semitones) {
    const double step=std::pow(2.0,-semitones/12.0);
    Recording out=r;
    out.pitch-=semitones;out.onset/=step;out.samples.assign(size_t(double(r.samples.size())/step),0.f);
    constexpr int Half=24;
    for(size_t i=0;i<out.samples.size();++i) {
        const double at=double(i)*step;
        const auto middle=int64_t(at);
        double v=0;
        for(int64_t k=std::max<int64_t>(0,middle-Half);k<=std::min<int64_t>(int64_t(r.samples.size())-1,middle+Half+1);++k) {
            const double d=at-double(k),sinc=std::abs(d)<1e-9 ? 1 : std::sin(Pi*d)/(Pi*d);
            v+=double(r.samples[size_t(k)])*sinc*(.5+.5*std::cos(Pi*d/(Half+1.5)));
        }
        out.samples[i]=float(v);
    }
    return out;
}

// Each note is told once as played, at its own name, and once more when it is struck again over the
// first stopped by the hand. The distance told is the string's over the half second that follows,
// and every measure of the second after it is right. The string's pitch is read here on its second
// partial: the first, far weaker on a bass, strays by tens of cents as its own vibrations beat,
// while the partials above it agree.
void theBassNotesAreTold(const std::vector<Recording>& notes,const char* what) {
    std::vector<double> errors,delays;
    double worst=0;
    for(const auto& r : notes) {
        const double nominal=440*std::pow(2.0,(r.pitch-69)/12.0);
        const FirstPartial second(r.samples,2*nominal,r.rate);
        double toldMs=-1;
        int played=0;
        for(const auto& e : told(r.samples,r.rate,3)) {
            if(!e.played) continue;
            ++played;toldMs=e.ms;
            check(e.note==r.pitch,"the recorded bass note is the one told");
            delays.push_back(e.ms-r.onset*1000);
            const size_t from=size_t(e.ms*r.rate/1000),to=std::min(r.samples.size(),from+size_t(r.rate/2));
            errors.push_back(std::abs(e.cents-cents(second.hz(from,to),2*nominal)));
        }
        check(played==1,"a bass note that rings and fades is told once");
        for(const auto& m : measures(r.samples,r.rate)) {
            if(m.estimate.ms<toldMs || m.estimate.ms>toldMs+1000) continue;
            check(m.reading.locked && m.reading.note==r.pitch && m.estimate.hz>0,"the bass note holds while it rings");
            const auto end=m.estimate.end;
            worst=std::max(worst,std::abs(cents(2*m.estimate.hz,second.hz(end-uint64_t(m.estimate.span),end))));
        }
        for(float gain : {1.f,.5f}) {
            std::vector<float> both(r.samples.begin(),r.samples.begin()+long((r.onset+1.2)*r.rate));
            const size_t join=both.size(),fade=size_t(.005*r.rate);
            for(size_t i=0;i<fade;++i) both[join-1-i]*=float(i)/float(fade);
            for(size_t i=size_t(std::max(0.0,r.onset-.005)*r.rate);i<r.samples.size();++i) both.push_back(gain*r.samples[i]);
            int after=0;
            for(const auto& e : told(both,r.rate,3)) after+=e.played && e.ms>1000.0*double(join)/r.rate;
            if(after!=1) std::printf("tuner_tests: %s, struck again at %.1f, told %d times\n",r.name.c_str(),double(gain),after);
            check(after==1,"a bass note struck again is told again, once");
        }
    }
    std::sort(errors.begin(),errors.end());std::sort(delays.begin(),delays.end());
    std::printf("tuner_tests: %s, %d notes, told %.0f ms after the strike (median), %.0f ms at most; distance told against the"
        " string's next half second %.2f cents (median), %.2f at most; worst measure of the second after it %.2f cents\n",
        what,int(notes.size()),delays[delays.size()/2],delays.back(),errors[errors.size()/2],errors.back(),worst);
    near(errors.back(),0,4,"the distance told is the bass note's");
    near(worst,0,1,"every measure of a ringing bass note is its second partial's");
}

void aBasssLowStringsAreTold() { theBassNotesAreTold(bassRecordings(),"bass E1 and A1"); }

// Stands in for the low B of a five-string bass, which the recordings do not hold: the recorded low
// E strings, slowed down by a fourth. Its partials, their beats and its decay are a real string's,
// but longer by a third; a real low B is stiffer, and its first partial may be weaker still.
void aLowBIsTold() {
    std::vector<Recording> notes;
    for(const auto& r : bassRecordings()) if(r.pitch==28) notes.push_back(slowed(r,5));
    theBassNotesAreTold(notes,"a low E slowed down to B0");
}
#endif
}

int main() {
    try {
        yinFindsTheGuitarsNotes();
        aNoteLocksOnlyAfterItsHysteresis();
        theReferencePitchMovesTheNotes();
        theToneSoundsTheLockedNoteWhileTheInputPlays();
        theOctavesComeInAsTheNoteComesInTune();
        anUnconfiguredTunerIsSilentAndDeaf();
        unplayableSettingsAreRefused();
        theRingStaysSafeWhenTheWriterComesRound();
        theAnalysisThreadHearsTheInput();
        theReferenceFindsTheFirstPartial();
        theNotesPlayedAndTheChangesOfPitchAreToldOnceEach();
#ifdef NAMPLIVI_TUNER_RECORDINGS
        theTunerIsRightToOneCentOnRealGuitars();
        aNewNoteLocksWithinTheHold();
        theRecordedNotesAreToldAtEachStrike();
        aBasssLowStringsAreTold();
        aLowBIsTold();
#endif
    } catch(const std::exception& e) {
        std::fprintf(stderr,"FAIL: %s\n",e.what());
        return 1;
    }
    std::printf("tuner_tests: %llu checks passed\n",static_cast<unsigned long long>(checks));
    return 0;
}
