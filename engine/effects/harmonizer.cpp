// The harmonizer: the note played is recognised as the tuner does, by YIN, and a pitch block transposes
// the sound to the note its scale puts at the interval asked for. While no note is recognised the voice
// is silent, and the original sound keeps the level the mix gives it.

#include "harmonizer.h"
#include "note_finder.h"
#include "pitch.h"
#include "../balanced_mix.h"
#include "../gain.h"
#include <algorithm>
#include <array>
#include <cmath>
#include <memory>
#include <stdexcept>
#include <utility>
#include <vector>

namespace namplivi::effects {
namespace {
// The voice's window: its delay is the block's.
constexpr double VoiceWindowMs=30;
// The furthest down a voice goes, a major sixth below.
constexpr double LowestVoice=-9;

NodeParameters voice(double semitones) noexcept {
    NodeParameters v{};v[PitchSemitones]=semitones;v[PitchWindowMs]=VoiceWindowMs;v[PitchMixPercent]=100;return v;
}
double interval(int note,const NodeParameters& v) noexcept {
    return harmonizerSemitones(note,static_cast<int>(v[HarmonizerTonic]),static_cast<HarmonizerScale>(static_cast<int>(v[HarmonizerScaleIndex])),
        static_cast<int>(v[HarmonizerInterval]),v[HarmonizerBelow]!=0);
}
PrepareSpec checked(const PrepareSpec& prepared,const NodeParameters& initial) {
    if(!validHarmonizerParameters(initial))throw std::invalid_argument(npl::tr("Invalid harmonizer preparation."));
    return prepared;
}

class Harmonizer final : public ProcessingNode {
    PrepareSpec spec;
    std::unique_ptr<ProcessingNode> pitch;
    size_t latency;
    // The original sound, delayed as the voice is.
    std::array<std::vector<double>,2> original;
    size_t at=0;
    NoteFinder finder;
    // The last note played, whose interval the silent voice keeps. Back at the original pitch, the pitch
    // block would cross over for longer than the interval of the next note leaves it: it would read ahead
    // of what it has received.
    int played;
    SmoothedGain mix,presence;
public:
    Harmonizer(const PrepareSpec& prepared,const NodeParameters& initial)
        :spec(checked(prepared,initial)),pitch(createPitch(spec,voice(interval(static_cast<int>(initial[HarmonizerTonic]),initial)))),latency(pitch->latencyFrames()),finder(spec.sampleRate),
         played(static_cast<int>(initial[HarmonizerTonic])),mix(initial[HarmonizerMixPercent]/100,spec.sampleRate),presence(0,spec.sampleRate) {
        for(auto& line:original)line.assign(latency,0);
    }
    uint32_t latencyFrames() const noexcept override {return pitch->latencyFrames();}
    Memory memory() const noexcept override {return Memory::Delays;}
    Tail tail(const NodeParameters& v,const TailQuery& query) const noexcept override {
        auto lowest=voice(LowestVoice);lowest[PitchMixPercent]=v[HarmonizerMixPercent];
        return pitch->tail(lowest,query);
    }
    bool takeOver(ProcessingNode& previous) noexcept override {
        auto& former=static_cast<Harmonizer&>(previous);
        if(former.latency!=latency || !pitch->takeOver(*former.pitch))return false;
        std::swap(original,former.original);std::swap(finder,former.finder);
        at=former.at;played=former.played;mix=former.mix;presence=former.presence;
        return true;
    }
    bool process(const ProcessBlock& block,const NodeParameters& v) noexcept override {
        if(block.channels!=spec.channels || block.frames>spec.maxBlockFrames || !block.input || !block.output || !validHarmonizerParameters(v))return false;
        for(uint32_t c=0;c<spec.channels;++c)if(!block.input[c] || !block.output[c])return false;
        mix.setTarget(v[HarmonizerMixPercent]/100);
        // Cut where the note may change, so that the sound does not depend on the size of the blocks.
        for(uint32_t from=0;from<block.frames;) {
            const uint32_t frames=std::min(block.frames-from,finder.untilEstimate());
            const bool heard=finder.note()!=NoteFinder::None;
            if(heard)played=finder.note();
            presence.setTarget(heard ? 1 : 0);
            std::array<const double*,2> input{};std::array<double*,2> output{};
            for(uint32_t c=0;c<spec.channels;++c) {input[c]=block.input[c]+from;output[c]=block.output[c]+from;}
            // The output may be the input: the original is kept before the voice is written over it.
            std::array<std::array<double,MaxBlockFrames>,2> dry;
            for(uint32_t i=0;i<frames;++i) {
                const double left=input[0][i],right=spec.channels==2 ? input[1][i] : left;
                finder.hear(.5*(left+right));
                dry[0][i]=std::exchange(original[0][at],left);dry[1][i]=std::exchange(original[1][at],right);
                at=at+1==latency ? 0 : at+1;
            }
            if(!pitch->process({input.data(),output.data(),spec.channels,frames},voice(interval(played,v))))return false;
            for(uint32_t i=0;i<frames;++i) {
                const double m=mix.next(),present=presence.next();
                for(uint32_t c=0;c<spec.channels;++c)output[c][i]=balancedMix(dry[c][i],present*output[c][i],m);
            }
            from+=frames;
        }
        return true;
    }
};
}
std::unique_ptr<ProcessingNode> createHarmonizer(const PrepareSpec& spec,const NodeParameters& initial) {
    return std::make_unique<Harmonizer>(spec,initial);
}
}
