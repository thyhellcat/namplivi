// The harmonizer against its first version (reference.cpp), sample for sample: each setting added
// since, at its start, leaves the sound as it was, whatever the blocks, the channels and the input.
#include "effects/formant_correction.h"
#include "effects/harmonizer.h"
#include "effects/pitch.h"
#include "reference.h"
#include <algorithm>
#include <array>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <stdexcept>
#include <utility>
#include <vector>

namespace {
uint64_t checks=0;
void check(bool good,const char* label) {++checks;if(!good)throw std::runtime_error(label);}
constexpr double Rate=48000,Pi=3.141592653589793;
using Signal=std::array<std::vector<double>,2>;

// The values a new block gets, its key and its voice apart: every setting added since at its start.
namplivi::NodeParameters newBlock(int tonic,int scale,int interval,int below,double mix) {
    using namespace namplivi;
    NodeParameters v{};v[HarmonizerTonic]=tonic;v[HarmonizerScaleIndex]=scale;v[HarmonizerInterval]=interval;v[HarmonizerBelow]=below;v[HarmonizerMixPercent]=mix;
    v[HarmonizerLowestNote]=HarmonizerLowestFound;v[HarmonizerReferenceHz]=440;
    return v;
}
// Notes of a string's first partials, with rests, bends and a little noise, on one channel or two.
Signal phrase(double seconds,uint32_t channels) {
    const auto n=static_cast<size_t>(seconds*Rate);Signal s{std::vector<double>(n),std::vector<double>(n)};
    const std::array<double,7> notes{40,52,55,57,59,64,0};double phase=0;uint32_t seed=7;
    for(size_t i=0;i<n;++i) {
        const double t=double(i)/Rate,at=std::fmod(t,.37*7);const auto k=static_cast<size_t>(at/.37);
        const double note=notes[k]+(k==3 ? .4*std::sin(2*Pi*5*t) : 0);
        seed=seed*1664525u+1013904223u;const double noise=(double(seed>>8)/8388608.0-1)*.002;
        double x=noise;
        if(notes[k]>0) {
            phase+=2*Pi*440*std::pow(2.,(note-69)/12)/Rate;const double decay=std::exp(-3*(at-.37*double(k)));
            for(int p=1;p<=6;++p)x+=.15*decay*std::sin(p*phase)/p;
        }
        s[0][i]=x;s[1][i]=channels==2 ? .7*x+noise : x;
    }
    return s;
}
// The blocks follow each other in these sizes, round and round; `side`, when given, comes as the sidechain.
Signal render(namplivi::ProcessingNode& node,const Signal& in,uint32_t channels,const namplivi::NodeParameters& v,const std::vector<uint32_t>& sizes,
    const Signal* side=nullptr) {
    Signal out{std::vector<double>(in[0].size()),std::vector<double>(in[0].size())};
    size_t at=0,k=0;
    while(at<in[0].size()) {
        const auto frames=static_cast<uint32_t>(std::min<size_t>(sizes[k++%sizes.size()],in[0].size()-at));
        const double* input[]{in[0].data()+at,in[1].data()+at};double* output[]{out[0].data()+at,out[1].data()+at};
        const double* sidechain[]{side ? (*side)[0].data()+at : nullptr,side ? (*side)[1].data()+at : nullptr};
        namplivi::ProcessBlock block{input,output,channels,frames};if(side)block.sidechain=sidechain;
        check(node.process(block,v),"a block played");
        at+=frames;
    }
    return out;
}

void atTheirStartTheSettingsAddedChangeNothing() {
    std::puts("TEST every setting added since the first harmonizer, at its start, gives its sound sample for sample");
    const Signal in2=phrase(6,2),in1=phrase(6,1);
    // Another phrase as the sidechain, which the harmonizer ignores while it hears the sound it receives.
    Signal side=phrase(6,2);std::reverse(side[0].begin(),side[0].end());std::reverse(side[1].begin(),side[1].end());
    struct Case {int tonic,scale,interval,below;double mix;};
    for(const auto& c:std::vector<Case>{{4,1,3,0,50},{0,0,6,1,100},{9,0,4,0,73.5},{2,1,5,1,0}})
        for(const uint32_t channels:{1u,2u})for(const auto& sizes:std::vector<std::vector<uint32_t>>{{128},{256},{37,200,5,256,64}}) {
            const auto v=newBlock(c.tonic,c.scale,c.interval,c.below,c.mix);const namplivi::PrepareSpec spec{Rate,256,channels};
            const auto now=namplivi::effects::createHarmonizer(spec,v);const auto first=reference::firstHarmonizer(spec,v);
            const auto& in=channels==2 ? in2 : in1;
            const auto heard=render(*now,in,channels,v,sizes,&side),expected=render(*first,in,channels,v,sizes);
            double worst=0;for(uint32_t ch=0;ch<channels;++ch)for(size_t i=0;i<in[0].size();++i)worst=std::max(worst,std::abs(heard[ch][i]-expected[ch][i]));
            std::printf("HARMONIZER at the start, tonic %d, interval %d, mix %g, %u channel(s), blocks of %u first: largest difference %g\n",
                c.tonic,c.interval,c.mix,channels,sizes[0],worst);
            check(worst==0,"the first harmonizer's sound");
        }
}
// What correcting the formants costs: the time to play the phrase, stereo in blocks of 128, with the
// box checked and unchecked, the best of several runs; and the delay the box adds to the voice: the lag at which the corrected voice of a held note lines up with the plain one.
void theFormantCorrectionsCostAndDelay() {
    std::puts("TEST what correcting the formants costs, and the delay it adds");
    using namespace namplivi;
    const Signal in=phrase(6,2);const PrepareSpec spec{Rate,256,2};
    double seconds[2]{};
    for(const int on:{0,1}) {
        auto v=newBlock(4,1,3,0,100);v[HarmonizerFormants]=on;double best=1e9;
        for(int run=0;run<5;++run) {
            const auto node=effects::createHarmonizer(spec,v);
            const auto start=std::chrono::steady_clock::now();render(*node,in,2,v,{128});
            best=std::min(best,std::chrono::duration<double>(std::chrono::steady_clock::now()-start).count());
        }
        seconds[on]=best;
    }
    std::printf("HARMONIZER 6 s of stereo phrase in blocks of 128: %.2f ms unchecked, %.2f ms checked, %.2f%% of real time added\n",
        1000*seconds[0],1000*seconds[1],100*(seconds[1]-seconds[0])/6);
    Signal voices[2];
    for(const int on:{0,1}) {
        auto v=newBlock(4,1,3,0,100);v[HarmonizerFormants]=on;
        const auto node=effects::createHarmonizer(spec,v);
        Signal held{std::vector<double>(static_cast<size_t>(Rate)),std::vector<double>(static_cast<size_t>(Rate))};
        for(size_t i=0;i<held[0].size();++i) {
            double x=0;for(int p=1;p<=6;++p)x+=.1/p*std::sin(2*Pi*p*164.81*double(i)/Rate);
            held[0][i]=held[1][i]=x;
        }
        voices[on]=render(*node,held,2,v,{128});
    }
    // The lag at which the corrected voice best matches the plain one, over the held note's second half.
    int lag=0;double best=-1;
    for(int at=-200;at<=200;++at) {
        double sum=0,one=0,other=0;
        for(size_t i=static_cast<size_t>(Rate/2);i+200<voices[0][0].size();++i) {
            const double a=voices[0][0][i],b=voices[1][0][static_cast<size_t>(static_cast<long>(i)+at)];sum+=a*b;one+=a*a;other+=b*b;
        }
        const double match=sum/std::sqrt(one*other+1e-30);
        if(match>best) {best=match;lag=at;}
    }
    std::printf("HARMONIZER the corrected voice of a held note matches the plain one best %d frames later, correlation %.3f\n",lag,best);
    // The block reports the same latency either way, so the filters' own delay must stay below a
    // millisecond.
    check(std::abs(lag)<48,"under a millisecond added");
}
// A note's frequency, A 4 at 440 Hz.
double hertz(int note) {return 440*std::pow(2.,(note-69)/12.);}
// A guitar's body, reduced to two resonances over a floor: the envelope the formants follow.
double body(double hz) {return .15+1/(1+std::pow((hz-700)/150,2))+.7/(1+std::pow((hz-2600)/400,2));}
// A note of `note` with every partial up to 7 kHz, each at the level the body gives it.
std::vector<double> resonant(int note,double seconds) {
    std::vector<double> v(static_cast<size_t>(seconds*Rate));const double f=hertz(note);const int partials=static_cast<int>(7000/f);
    for(size_t i=0;i<v.size();++i) {double x=0;for(int k=1;k<=partials;++k)x+=body(k*f)*std::sin(2*Pi*k*f*double(i)/Rate);v[i]=.02*x;}
    return v;
}
// The level of `hz` in the second half of `v`, through a Hann window.
double tone(const std::vector<double>& v,double hz) {
    double re=0,im=0;const size_t from=v.size()/2,n=v.size()-from;
    for(size_t i=0;i<n;++i) {const double w=.5-.5*std::cos(2*Pi*double(i)/double(n)),a=2*Pi*hz*double(i)/Rate;re+=w*v[from+i]*std::cos(a);im+=w*v[from+i]*std::sin(a);}
    return 4*std::sqrt(re*re+im*im)/double(n);
}
// How far, in dB, the partials of the voice `note` in `v` lie from the body's envelope at their
// frequencies, from 300 Hz to `highest`, once their mean levels are matched: the root of the mean square.
// Each partial's level is the energy within half a partial of it: the pitch block's crossings spread
// the high partials over their neighbourhood.
double offEnvelope(const std::vector<double>& v,int note,double highest) {
    std::vector<double> off;const double f=hertz(note);
    const auto level=[&](double hz) {double energy=0;for(double at=hz-f/2;at<hz+f/2;at+=2)energy+=tone(v,at)*tone(v,at);return 10*std::log10(energy);};
    for(int k=1;k*f<=highest;++k)if(k*f>=300)off.push_back(level(k*f)-20*std::log10(body(k*f)));
    double mean=0;for(const double d:off)mean+=d/double(off.size());
    double square=0;for(const double d:off)square+=(d-mean)*(d-mean)/double(off.size());
    return std::sqrt(square);
}
// The harmonizer's voice path alone, at any shift: its pitch block, with the voice's window of 30 ms, then
// its formant correction against the original delayed as the voice is. No scale gives an octave, so the
// harmonizer cannot be set to one; this path is checked against the harmonizer at a fifth.
std::vector<double> voicePath(const std::vector<double>& in,double semitones,bool corrected) {
    using namespace namplivi;
    const PrepareSpec spec{Rate,256,1};NodeParameters p{};p[PitchSemitones]=semitones;p[PitchWindowMs]=30;p[PitchMixPercent]=100;
    const auto pitch=effects::createPitch(spec,p);effects::FormantCorrection formants(Rate);
    std::vector<double> line(pitch->latencyFrames()),out(in.size());size_t at=0;
    for(size_t from=0;from<in.size();) {
        const auto frames=static_cast<uint32_t>(std::min<size_t>(128,in.size()-from));
        std::array<std::array<double,MaxBlockFrames>,2> dry{};
        for(uint32_t i=0;i<frames;++i) {dry[0][i]=std::exchange(line[at],in[from+i]);at=at+1==line.size() ? 0 : at+1;}
        const double* input[]{in.data()+from,nullptr};double* output[]{out.data()+from,nullptr};
        check(pitch->process({input,output,1,frames},p),"the voice shifted");
        formants.process(std::array<double*,2>{out.data()+from,nullptr},dry,1,frames,std::pow(2.,semitones/12),corrected);
        from+=frames;
    }
    return out;
}
// The formant correction an octave away, which no setting reaches, beside a fifth: A2, whose body has two
// resonances, shifted, the voice's partials measured against the guitar's envelope without and with it.
void theFormantsCorrectedAnOctaveAway() {
    std::puts("TEST with its formants corrected the voice keeps the envelope of the guitar an octave away, as a fifth away");
    using namespace namplivi;
    const auto in=resonant(45,2);
    // The path is the harmonizer's: at a fifth above, in A minor, wholly wet, it gives the harmonizer's voice
    // once the voice has faded in.
    {
        auto v=newBlock(9,1,5,0,100);v[HarmonizerFormants]=1;
        const auto node=effects::createHarmonizer({Rate,256,1},v);const Signal stereo{in,in};
        const auto heard=render(*node,stereo,1,v,{128})[0],path=voicePath(in,7,true);
        double worst=0;for(size_t i=static_cast<size_t>(Rate/2);i<in.size();++i)worst=std::max(worst,std::abs(heard[i]-path[i]));
        std::printf("HARMONIZER the voice path against the harmonizer a fifth above, after 0.5 s: largest difference %g\n",worst);
        check(worst==0,"the harmonizer's voice path");
    }
    struct Case {const char* what;int semitones,voice;};
    for(const auto& c:{Case{"a fifth above",7,52},Case{"an octave above",12,57},Case{"an octave below",-12,33}}) {
        // Up to 6 kHz, and below the highest partial a voice lower than the note still has.
        const double highest=std::min(6000.,6500*hertz(c.voice)/hertz(45));
        const double plain=offEnvelope(voicePath(in,c.semitones,false),c.voice,highest),corrected=offEnvelope(voicePath(in,c.semitones,true),c.voice,highest);
        std::printf("HARMONIZER %s: the voice off the guitar's envelope by %.2f dB, corrected by %.2f dB\n",c.what,plain,corrected);
        check(corrected<3 && corrected<.5*plain,"the guitar's envelope kept");
    }
}
}

int main() {
    try {
        atTheirStartTheSettingsAddedChangeNothing();
        theFormantCorrectionsCostAndDelay();
        theFormantsCorrectedAnOctaveAway();
        std::printf("PASS harmonizer bench: %llu checks\n",static_cast<unsigned long long>(checks));
        return 0;
    } catch(const std::exception& failure) {
        std::fprintf(stderr,"FAIL %s\n",failure.what());return 1;
    }
}
