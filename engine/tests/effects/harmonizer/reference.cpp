// A copy of the harmonizer, its note finder and its scales as they first played, kept apart from the
// engine's so that what changes there is measured against it.
#include "reference.h"
#include "effects/pitch.h"
#include "balanced_mix.h"
#include "gain.h"
#include "tuner.h"
#include <algorithm>
#include <array>
#include <cmath>
#include <utility>
#include <vector>

namespace reference {
namespace {
enum Slot : uint32_t { Tonic=0,ScaleIndex=1,Interval=2,Below=3,MixPercent=4 };
constexpr double VoiceWindowMs=30;

int semitones(int note,int tonic,int scale,int interval,bool below) noexcept {
    constexpr std::array<std::array<int,7>,2> Scales{{{0,2,4,5,7,9,11},{0,2,3,5,7,8,10}}};
    const auto& notes=Scales[static_cast<size_t>(scale)];
    const int above=((note-tonic)%12+12)%12;
    int degree=6;while(notes[static_cast<size_t>(degree)]>above)--degree;
    const int other=degree+(below ? 1-interval : interval-1),octave=other<0 ? -1 : other/7;
    return notes[static_cast<size_t>(other-7*octave)]+12*octave-notes[static_cast<size_t>(degree)];
}

class NoteFinder {
public:
    static constexpr int None=-1;
    static constexpr double ShortLowestHz=78,LowestHz=50,HighestHz=1500,Rate=12000,Kept=.65;
    static constexpr int Hop=16;
    explicit NoteFinder(double soundRate)
        :group(std::max(1,static_cast<int>(soundRate/Rate))),rate(soundRate/group),usual(static_cast<int>(std::ceil(rate/ShortLowestHz))),
         longest(static_cast<int>(std::ceil(rate/LowestHz))),shortest(std::max(2,static_cast<int>(rate/HighestHz))),size(2*longest) {
        heard.assign(static_cast<size_t>(2*size),0);scratch.assign(static_cast<size_t>(longest+2),0);
    }
    uint32_t untilEstimate() const noexcept {return static_cast<uint32_t>((Hop-since)*group-gathered);}
    void hear(double x) noexcept {
        sum+=x;
        if(++gathered<group)return;
        heard[static_cast<size_t>(at)]=heard[static_cast<size_t>(at+size)]=static_cast<float>(sum/group);
        at=(at+1)%size;sum=0;gathered=0;
        if(++since==Hop) {since=0;estimate();}
    }
    int note() const noexcept {return current;}
private:
    int group;double rate;int usual,longest,shortest,size;
    std::vector<float> heard,scratch;
    int at=0,gathered=0,since=0,current=None;
    double sum=0;bool low=false;
    double pitch(int period) noexcept {
        const double hz=namplivi::tuner::yin(heard.data()+at+size-2*period,2*period,shortest,period,rate,scratch.data());
        return hz>rate/period ? hz : 0;
    }
    void estimate() noexcept {
        double hz=low ? pitch(longest) : 0;
        if(hz==0) {
            hz=pitch(usual);low=false;
            if(hz==0 && longest>usual) {hz=pitch(longest);low=hz>0;}
        }
        if(hz==0) {current=None;return;}
        const double heardNote=69+12*std::log2(hz/440);
        if(current==None || std::abs(heardNote-current)>Kept)current=static_cast<int>(std::lround(heardNote));
    }
};

namplivi::NodeParameters voice(double shift) noexcept {
    namplivi::NodeParameters v{};v[namplivi::PitchSemitones]=shift;v[namplivi::PitchWindowMs]=VoiceWindowMs;v[namplivi::PitchMixPercent]=100;return v;
}
double interval(int note,const namplivi::NodeParameters& v) noexcept {
    return semitones(note,static_cast<int>(v[Tonic]),static_cast<int>(v[ScaleIndex]),static_cast<int>(v[Interval]),v[Below]!=0);
}

class Harmonizer final : public namplivi::ProcessingNode {
    namplivi::PrepareSpec spec;
    std::unique_ptr<namplivi::ProcessingNode> pitch;
    size_t latency;
    std::array<std::vector<double>,2> original;
    size_t at=0;
    NoteFinder finder;
    int played;
    namplivi::SmoothedGain mix,presence;
public:
    Harmonizer(const namplivi::PrepareSpec& prepared,const namplivi::NodeParameters& initial)
        :spec(prepared),pitch(namplivi::effects::createPitch(spec,voice(interval(static_cast<int>(initial[Tonic]),initial)))),latency(pitch->latencyFrames()),finder(spec.sampleRate),
         played(static_cast<int>(initial[Tonic])),mix(initial[MixPercent]/100,spec.sampleRate),presence(0,spec.sampleRate) {
        for(auto& line:original)line.assign(latency,0);
    }
    uint32_t latencyFrames() const noexcept override {return pitch->latencyFrames();}
    namplivi::Memory memory() const noexcept override {return namplivi::Memory::Delays;}
    namplivi::Tail tail(const namplivi::NodeParameters&,const namplivi::TailQuery&) const noexcept override {return {};}
    bool process(const namplivi::ProcessBlock& block,const namplivi::NodeParameters& v) noexcept override {
        mix.setTarget(v[MixPercent]/100);
        for(uint32_t from=0;from<block.frames;) {
            const uint32_t frames=std::min(block.frames-from,finder.untilEstimate());
            const bool heard=finder.note()!=NoteFinder::None;
            if(heard)played=finder.note();
            presence.setTarget(heard ? 1 : 0);
            std::array<const double*,2> input{};std::array<double*,2> output{};
            for(uint32_t c=0;c<spec.channels;++c) {input[c]=block.input[c]+from;output[c]=block.output[c]+from;}
            std::array<std::array<double,namplivi::MaxBlockFrames>,2> dry;
            for(uint32_t i=0;i<frames;++i) {
                const double left=input[0][i],right=spec.channels==2 ? input[1][i] : left;
                finder.hear(.5*(left+right));
                dry[0][i]=std::exchange(original[0][at],left);dry[1][i]=std::exchange(original[1][at],right);
                at=at+1==latency ? 0 : at+1;
            }
            if(!pitch->process({input.data(),output.data(),spec.channels,frames},voice(interval(played,v))))return false;
            for(uint32_t i=0;i<frames;++i) {
                const double m=mix.next(),present=presence.next();
                for(uint32_t c=0;c<spec.channels;++c)output[c][i]=namplivi::balancedMix(dry[c][i],present*output[c][i],m);
            }
            from+=frames;
        }
        return true;
    }
};
}
std::unique_ptr<namplivi::ProcessingNode> firstHarmonizer(const namplivi::PrepareSpec& spec,const namplivi::NodeParameters& initial) {
    return std::make_unique<Harmonizer>(spec,initial);
}
}
