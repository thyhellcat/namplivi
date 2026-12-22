// The harmonizer: the note played is recognised as the tuner does, by YIN, and a pitch block transposes
// the sound to the note its scale puts at the interval asked for. While no note is recognised the voice
// is silent, and the original sound keeps the level the mix gives it; so it is under the lowest note
// harmonized.

#include "harmonizer.h"
#include "formant_correction.h"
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
// The furthest down a voice goes, a major sixth below; while it glides, as far as the pitch block goes.
constexpr double LowestVoice=-9,LowestGliding=-24,HighestGliding=24;
// A glide moves the voice by steps of this many frames, counted from the start: the sound does not
// depend on the size of the blocks.
constexpr uint32_t GlideStep=32;
// A note played after this long without one starts on its own voice, without a glide from the last.
constexpr double RestMs=50;
constexpr double Pi=3.141592653589793;

// The voice's tone: a high shelf, which raises or lowers what is above its corner and leaves the body
// of the note. Its gain moves by steps of GlideStep frames, at most StepDb a step; at 0 dB it passes
// the voice as it is, its state kept as that of a shelf at 0 dB.
class Tone {
    static constexpr double CornerHz=1500,StepDb=.25;
    double rate,now=0,b0=1,b1=0,b2=0,a1=0,a2=0;
    std::array<std::array<double,4>,2> state{}; // x1, x2, y1, y2 of each channel.
    uint32_t sinceStep=0;
    void design() noexcept {
        const double a=std::pow(10.,now/40),w=2*Pi*CornerHz/rate,c=std::cos(w),alpha=std::sin(w)/2*std::sqrt(2.),root=2*std::sqrt(a)*alpha;
        const double a0=(a+1)-(a-1)*c+root;
        b0=a*((a+1)+(a-1)*c+root)/a0;b1=-2*a*((a-1)+(a+1)*c)/a0;b2=a*((a+1)+(a-1)*c-root)/a0;
        a1=2*((a-1)-(a+1)*c)/a0;a2=((a+1)-(a-1)*c-root)/a0;
    }
public:
    Tone(double sampleRate,double db):rate(sampleRate),now(db) {if(now!=0)design();}
    // `frames` frames of the voice, in place, toward `db`.
    void process(const std::array<double*,2>& voice,uint32_t channels,uint32_t frames,double db) noexcept {
        for(uint32_t i=0;i<frames;++i) {
            if(sinceStep==0 && now!=db) {now=std::abs(db-now)<=StepDb ? db : now+(db>now ? StepDb : -StepDb);if(now!=0)design();}
            sinceStep=sinceStep+1==GlideStep ? 0 : sinceStep+1;
            for(uint32_t c=0;c<channels;++c) {
                auto& [x1,x2,y1,y2]=state[c];const double x=voice[c][i];
                const double y=now==0 ? x : b0*x+b1*x1+b2*x2-a1*y1-a2*y2;
                x2=x1;x1=x;y2=y1;y1=y;voice[c][i]=y;
            }
        }
    }
};

NodeParameters voice(double semitones) noexcept {
    NodeParameters v{};v[PitchSemitones]=semitones;v[PitchWindowMs]=VoiceWindowMs;v[PitchMixPercent]=100;return v;
}
double interval(int note,const NodeParameters& v) noexcept {
    const int number=static_cast<int>(v[HarmonizerInterval]);
    const int semitones=harmonizerSemitones(note,static_cast<int>(v[HarmonizerTonic]),static_cast<HarmonizerScale>(static_cast<int>(v[HarmonizerScaleIndex])),
        number,v[HarmonizerBelow]!=0);
    return v[HarmonizerJust]!=0 ? harmonizerJustSemitones(number,semitones) : semitones;
}
PrepareSpec checked(const PrepareSpec& prepared,const NodeParameters& initial) {
    if(!validHarmonizerParameters(initial))throw std::invalid_argument(npl::tr("The harmonizer could not be prepared."));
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
    // The voice's shift as it plays; while it glides, from `glideFrom` to `glideTo` in `glideSteps`
    // steps, `step` of them taken.
    double shift,glideFrom=0,glideTo,glideMs=0;
    int64_t glideSteps=0,step=0;
    uint64_t elapsed=0,quiet=0;
    // A note was recognised since the block opened: the first one starts on its own voice.
    bool sounded=false;
    Tone tone;
    FormantCorrection formants;
public:
    Harmonizer(const PrepareSpec& prepared,const NodeParameters& initial)
        :spec(checked(prepared,initial)),pitch(createPitch(spec,voice(interval(static_cast<int>(initial[HarmonizerTonic]),initial)))),latency(pitch->latencyFrames()),finder(spec.sampleRate),
         played(static_cast<int>(initial[HarmonizerTonic])),mix(initial[HarmonizerMixPercent]/100,spec.sampleRate),presence(0,spec.sampleRate),
         shift(interval(played,initial)),glideTo(shift),tone(spec.sampleRate,initial[HarmonizerToneDb]),formants(spec.sampleRate) {
        for(auto& line:original)line.assign(latency,0);
    }
    uint32_t latencyFrames() const noexcept override {return pitch->latencyFrames();}
    Memory memory() const noexcept override {return Memory::Delays;}
    int32_t heardNote() const noexcept override {return finder.note();}
    Tail tail(const NodeParameters& v,const TailQuery& query) const noexcept override {
        auto lowest=voice(v[HarmonizerGlideMs]>0 ? LowestGliding : LowestVoice);lowest[PitchMixPercent]=v[HarmonizerMixPercent];
        // Raised highs ring louder by as much.
        auto t=pitch->tail(lowest,query);t.gainDb+=std::max(0.,v[HarmonizerToneDb]);
        return t;
    }
    bool takeOver(ProcessingNode& previous) noexcept override {
        auto& former=static_cast<Harmonizer&>(previous);
        if(former.latency!=latency || !pitch->takeOver(*former.pitch))return false;
        std::swap(original,former.original);std::swap(finder,former.finder);std::swap(formants,former.formants);
        at=former.at;played=former.played;mix=former.mix;presence=former.presence;
        shift=former.shift;glideFrom=former.glideFrom;glideTo=former.glideTo;glideMs=former.glideMs;glideSteps=former.glideSteps;step=former.step;
        elapsed=former.elapsed;quiet=former.quiet;sounded=former.sounded;tone=former.tone;
        return true;
    }
    bool process(const ProcessBlock& block,const NodeParameters& v) noexcept override {
        if(block.channels!=spec.channels || block.frames>spec.maxBlockFrames || !block.input || !block.output || !validHarmonizerParameters(v))return false;
        for(uint32_t c=0;c<spec.channels;++c)if(!block.input[c] || !block.output[c])return false;
        mix.setTarget(v[HarmonizerMixPercent]/100);finder.tune(v[HarmonizerReferenceHz]);
        // Cut where the note may change, so that the sound does not depend on the size of the blocks.
        for(uint32_t from=0;from<block.frames;) {
            const int note=finder.note();
            // A note found just under G sharp 1 counts as it: at the lowest setting, every note found gets a voice.
            const bool heard=note!=NoteFinder::None && std::max(note,HarmonizerLowestFound)>=static_cast<int>(v[HarmonizerLowestNote]);bool moved=false,rested=false;
            if(heard) {
                // The voice goes on from the note it plays: the new note's shift starts where the old one
                // put the voice. The first note, and one after a rest, start on their own voice.
                rested=!sounded || double(quiet)>=RestMs*spec.sampleRate/1000;
                if(note!=played && v[HarmonizerGlideMs]>0 && !rested)
                    {shift=std::clamp(shift+played-note,LowestGliding,HighestGliding);moved=true;}
                played=note;quiet=0;sounded=true;
            }
            presence.setTarget(heard ? 1 : 0);
            glide(interval(played,v),v[HarmonizerGlideMs],moved,rested);
            uint32_t frames=std::min(block.frames-from,finder.untilEstimate());
            if(shift!=glideTo)frames=std::min(frames,static_cast<uint32_t>(GlideStep-elapsed%GlideStep));
            std::array<const double*,2> input{};std::array<double*,2> output{};const double* clean[2]{};
            for(uint32_t c=0;c<spec.channels;++c) {input[c]=block.input[c]+from;output[c]=block.output[c]+from;}
            if(v[HarmonizerDetectClean]!=0 && block.sidechain)for(uint32_t c=0;c<spec.channels;++c)clean[c]=block.sidechain[c] ? block.sidechain[c]+from : nullptr;
            const bool onClean=clean[0] && (spec.channels==1 || clean[1]);
            // The output may be the input: the original is kept before the voice is written over it.
            std::array<std::array<double,MaxBlockFrames>,2> dry;
            for(uint32_t i=0;i<frames;++i) {
                const double left=input[0][i],right=spec.channels==2 ? input[1][i] : left;
                finder.hear(onClean ? .5*(clean[0][i]+clean[spec.channels-1][i]) : .5*(left+right));
                dry[0][i]=std::exchange(original[0][at],left);dry[1][i]=std::exchange(original[1][at],right);
                at=at+1==latency ? 0 : at+1;
            }
            if(!pitch->process({input.data(),output.data(),spec.channels,frames},voice(shift)))return false;
            formants.process(output,dry,spec.channels,frames,std::pow(2.,shift/12),v[HarmonizerFormants]!=0);
            tone.process(output,spec.channels,frames,v[HarmonizerToneDb]);
            for(uint32_t i=0;i<frames;++i) {
                const double m=mix.next(),present=presence.next();
                for(uint32_t c=0;c<spec.channels;++c)output[c][i]=balancedMix(dry[c][i],present*output[c][i],m);
            }
            from+=frames;elapsed+=frames;
            if(!heard)quiet+=frames;
            if(shift!=glideTo && elapsed%GlideStep==0) {
                ++step;shift=step>=glideSteps ? glideTo : glideFrom+(glideTo-glideFrom)*double(step)/double(glideSteps);
            }
        }
        return true;
    }
private:
    // Toward the shift `wanted`, in `ms`: a change of either, or of the note played, starts the glide again
    // from where the voice is; a note after a rest, `rested`, jumps to it.
    void glide(double wanted,double ms,bool moved,bool rested) noexcept {
        if(ms==0 || rested) {shift=glideTo=wanted;glideMs=ms;return;}
        if(!moved && wanted==glideTo && ms==glideMs)return;
        glideFrom=shift;glideTo=wanted;glideMs=ms;step=0;
        glideSteps=std::max<int64_t>(1,std::llround(ms*spec.sampleRate/1000/GlideStep));
    }
};
}
std::unique_ptr<ProcessingNode> createHarmonizer(const PrepareSpec& spec,const NodeParameters& initial) {
    return std::make_unique<Harmonizer>(spec,initial);
}
}
