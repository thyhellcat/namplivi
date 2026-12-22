#include "api.h"
#include "refusal.h"
#include "allocation.h"
#include "gain.h"
#include "gain_node.h"
#include "boost_node.h"
#include "lane_mixer.h"
#include "effects/noise_gate.h"
#include "effects/modulation.h"
#include "effects/equalizer.h"
#include "effects/stereo_widener.h"
#include "effects/pitch.h"
#include "effects/harmonizer.h"
#include "effects/nam_tone_stack.h"
#include "effects/nam_ir.h"
#include "effects/delay.h"
#include "effects/reverb.h"
#include "effects/compressor.h"
#include "effects/pedal_compressor.h"
#include "dc_blocker.h"
#include "output_volume.h"
#include "ir_stage.h"
#include "loudness.h"
#include "alignment.h"
#include "nam_output.h"
#include "oversampling.h"
#include "sound_settings.h"
#include "parameter_state.h"
#include "model_validation.h"
#include "device_channels.h"
#include "block_size.h"
#include "rate_boundary.h"
#include "transition.h"
#include "asio_device.h"
#include "wasapi_output.h"
#include "rt/seqlock.h"
#include "tuner.h"
#include "test_sound.h"
#include "levels.h"
#include "block_costs.h"
#include "clean_input.h"
#include <juce_audio_devices/juce_audio_devices.h>
#include <juce_cryptography/juce_cryptography.h>
#include <NAM/get_dsp.h>
#include <algorithm>
#include <array>
#include <atomic>
#include <chrono>
#include <fstream>
#include <mutex>
#include <optional>
#include <span>
#include <utility>
#include <thread>
#include <unordered_map>
#include <unordered_set>
#if defined(__x86_64__) || defined(_M_X64)
#include <immintrin.h>
#endif

using Json = nlohmann::json;
using enum namplivi::ProcessorKind;
namespace {
// The audio callback's floating-point mode: denormals flushed to zero, rounding to nearest. The
// previous mode is given back when the callback returns. x64: MXCSR's FTZ and DAZ. ARM64 (Apple
// silicon): FPCR's FZ, and its rounding mode cleared to nearest.
#if defined(__x86_64__) || defined(_M_X64)
using FloatMode = unsigned int;
inline FloatMode enterAudioFloatMode() noexcept { const auto mxcsr=_mm_getcsr(); _mm_setcsr((mxcsr | 0x8040u) & ~0x6000u); return mxcsr; }
inline void leaveAudioFloatMode(FloatMode mode) noexcept { _mm_setcsr(mode); }
#elif defined(__aarch64__)
// The status register too, whose sticky flags MXCSR holds on x64: the caller's are given back.
struct FloatMode { uint64_t control,status; };
inline FloatMode enterAudioFloatMode() noexcept {
    FloatMode mode; asm volatile("mrs %0, fpcr" : "=r"(mode.control)); asm volatile("mrs %0, fpsr" : "=r"(mode.status));
    asm volatile("msr fpcr, %0" :: "r"((mode.control | (1ull<<24)) & ~(3ull<<22)));
    return mode;
}
inline void leaveAudioFloatMode(FloatMode mode) noexcept {
    asm volatile("msr fpcr, %0" :: "r"(mode.control)); asm volatile("msr fpsr, %0" :: "r"(mode.status));
}
#else
#error "Namplivi's engine sets the floating-point mode of x64 and ARM64 processors only."
#endif
thread_local char error[4096]{};
// The last error's sentence, then each value of its variable parts, each ended by a NUL.
thread_local char reason[4096]{};
thread_local size_t reasonParts=0;
// Copies `text` into `out`, NUL included, within `capacity`; returns its length.
size_t copyText(char* out,size_t capacity,const char* text) noexcept {
    // Never allocate while handling an exception. Copy complete UTF-8 scalars;
    // replace malformed exception bytes rather than exposing invalid UTF-8.
    size_t source=0,dest=0;
    while(text[source] && dest<capacity-1) {
        const auto lead=static_cast<unsigned char>(text[source]);
        size_t count=lead<0x80 ? 1 : lead>=0xc2 && lead<=0xdf ? 2 : lead>=0xe0 && lead<=0xef ? 3 : lead>=0xf0 && lead<=0xf4 ? 4 : 0;
        bool valid=count!=0;
        for(size_t i=1;valid && i<count;++i) {
            const auto byte=static_cast<unsigned char>(text[source+i]);
            valid=byte>=0x80 && byte<=0xbf;
            if(i==1) valid=valid && !(lead==0xe0 && byte<0xa0) && !(lead==0xed && byte>=0xa0)
                && !(lead==0xf0 && byte<0x90) && !(lead==0xf4 && byte>=0x90);
        }
        if(!valid) { out[dest++]='?';++source;continue; }
        if(dest+count>=capacity) break;
        for(size_t i=0;i<count;++i) out[dest++]=text[source++];
    }
    out[dest]=0;
    return dest;
}
// An error with no variable part: its whole text is its sentence.
void setError(const char* text) noexcept {
    copyText(error,sizeof(error),text);copyText(reason,sizeof(reason),text);reasonParts=1;
}
void setError(const namplivi::Reason& e) noexcept {
    copyText(error,sizeof(error),e.what());
    size_t at=copyText(reason,sizeof(reason),e.pattern.c_str())+1;reasonParts=1;
    for(const auto& value:e.values) {
        if(at>=sizeof(reason)) break;
        at+=copyText(reason+at,sizeof(reason)-at,value.c_str())+1;++reasonParts;
    }
}
struct Failure : namplivi::Reason {
    int code;
    Failure(const std::string& text,int c=NAMPLIVI_ERROR):Reason(text,{}),code(c){}
    Failure(const std::string& pattern,std::initializer_list<std::string> values):Reason(pattern,values),code(NAMPLIVI_ERROR){}
};
void require(bool ok, const std::string& text) { if (!ok) throw Failure(text); }
void require(bool ok, const std::string& pattern, std::initializer_list<std::string> values) { if (!ok) throw Failure(pattern,values); }
template<class F> int guard(F&& f) noexcept {
    try { error[0]=0;reason[0]=0;reasonParts=0; f(); return NAMPLIVI_OK; }
    catch(const Failure& e) { setError(e); return e.code; }
    catch(const namplivi::Reason& e) { setError(e); return NAMPLIVI_ERROR; }
    catch(const std::exception& e) { setError(e.what()); return NAMPLIVI_ERROR; }
    catch(...) {
        try { setError(npl::tr("Unknown engine error.").c_str()); } catch(...) { setError("Unknown engine error."); }
        return NAMPLIVI_ERROR;
    }
}
Json parse(const char* data, uint32_t length) {
    require(data && length && length <= 1024*1024, npl::tr("The data sent to the engine is empty or too large."));
    std::array<std::unordered_set<std::string>,65> keys;
    return Json::parse(data,data+length,[&](int depth, Json::parse_event_t event, Json& parsed) {
        if (depth > 64) throw Failure(npl::tr("The data sent to the engine is nested too deeply."));
        if(event==Json::parse_event_t::object_start)keys[depth].clear();
        if(event==Json::parse_event_t::key && (depth==0 || !keys[depth-1].insert(parsed.get<std::string>()).second))
            throw Failure(npl::tr("The data sent to the engine says the same thing twice."));
        return true;
    });
}
int textResult(std::string_view value, char* out, uint32_t capacity, uint32_t* needed) {
    if (!needed || (!out && capacity)) return NAMPLIVI_ERROR;
    *needed=static_cast<uint32_t>(value.size()+1);
    if (capacity < *needed) return NAMPLIVI_BUFFER;
    if (!out) return NAMPLIVI_ERROR;
    std::memcpy(out,value.data(),value.size());out[value.size()]=0;return NAMPLIVI_OK;
}
namplivi::NodeParameters parameterValues(const Json& parameters,int processor,int kind=0) {
    require(parameters.is_object() && parameters.size()<=(kind==2 ? 6u : kind==1 ? 1u : processor==BoostBlock ? 2u : processor==DelayBlock ? namplivi::DelayParameterCount : processor==ReverbBlock ? 5u : processor==CompressorBlock ? 6u : processor==NoiseGateBlock ? 4u : processor==PedalCompressorBlock ? 4u : processor==ConvolutionBlock ? 2u : processor==ModulationBlock ? namplivi::ModulationParameterCount : processor==EqualizerBlock ? namplivi::EqualizerParameterCount : processor==StereoWidenerBlock ? namplivi::StereoWidenerParameterCount : processor==PitchBlock ? namplivi::PitchParameterCount : processor==HarmonizerBlock ? namplivi::HarmonizerParameterCount : 10u),npl::tr("A block or a lane has too many settings, or its settings cannot be read."));
    namplivi::NodeParameters result{};
    if(kind==0 && processor==NamBlock) {result[namplivi::ToneBass]=result[namplivi::ToneMiddle]=result[namplivi::ToneTreble]=5;}
    if(kind==0 && processor==ReverbBlock)result=namplivi::reverbDefaults();
    if(kind==0 && processor==CompressorBlock)result=namplivi::compressorDefaults();
    if(kind==0 && processor==NoiseGateBlock)result=namplivi::noiseGateDefaults();
    if(kind==0 && processor==PedalCompressorBlock)result=namplivi::pedalCompressorDefaults();
    if(kind==0 && processor==ConvolutionBlock)result=namplivi::convolutionDefaults();
    if(kind==1)result[namplivi::ParallelCompensate]=1;
    if(kind==0 && processor==NamBlock)result[namplivi::OutputCoefficient]=1;
    // A plan saved in a host's session before the mix existed does not carry it: its model plays alone.
    if(kind==0 && processor==NamBlock)result[namplivi::NamMixPercent]=100;
    // A NAM block's tone stack has no switch: it always runs. Its bands at 5 leave the sound as is,
    // to the last bit of a float sample.
    if(kind==0 && processor==NamBlock)result[namplivi::ToneEnabled]=1;
    for(auto i=parameters.begin();i!=parameters.end();++i) {
        require(i.value().is_number(),npl::tr("A setting is not a number."));
        const double value=i.value().get<double>();require(std::isfinite(value),npl::tr("A setting is a number that cannot be used."));
        if(kind==1 && i.key()=="parallel.compensate") {require(value==0 || value==1,npl::tr("The compensation of a parallel section is neither on nor off."));result[namplivi::ParallelCompensate]=value;}
        else if(kind==2 && i.key()=="lane.pan") {require(value>=-1 && value<=1,npl::tr("The pan of a lane is out of range."));result[namplivi::LanePan]=value;}
        else if(kind==2 && i.key()=="lane.delay.ms") {require(value>=0 && value<=250,npl::tr("The delay of a lane is out of range."));result[namplivi::LaneDelayMs]=value;}
        else if(kind==2 && (i.key()=="lane.invert" || i.key()=="lane.mute" || i.key()=="lane.solo")) {
            require(value==0 || value==1,npl::tr("The mute, the solo or the polarity of a lane is neither on nor off."));
            result[i.key()=="lane.invert" ? namplivi::LaneInvert : i.key()=="lane.mute" ? namplivi::LaneMute : namplivi::LaneSolo]=value;
        }
        else if((kind==2 || (kind==0 && (processor==NamBlock || processor==BoostBlock))) && i.key()=="gain.db") { require(value>=-60 && value<=24,npl::tr("The gain must be between -60 and +24 dB."));result[namplivi::GainDb]=value; }
        else if(kind==0 && processor==BoostBlock && i.key()=="boost.type") {require(namplivi::validBoostType(value),npl::tr("Unknown type of boost."));result[namplivi::BoostTypeIndex]=value;}
        else if(kind==0 && processor==DelayBlock)result[namplivi::delayParameterSlot(i.key())]=value;
        else if(kind==0 && processor==ReverbBlock)result[namplivi::reverbParameterSlot(i.key())]=value;
        else if(kind==0 && processor==CompressorBlock)result[namplivi::compressorParameterSlot(i.key())]=value;
        else if(kind==0 && processor==NoiseGateBlock)result[namplivi::noiseGateParameterSlot(i.key())]=value;
        else if(kind==0 && processor==PedalCompressorBlock)result[namplivi::pedalCompressorParameterSlot(i.key())]=value;
        else if(kind==0 && processor==ModulationBlock)result[namplivi::modulationParameterSlot(i.key())]=value;
        else if(kind==0 && processor==EqualizerBlock)result[namplivi::equalizerParameterSlot(i.key())]=value;
        else if(kind==0 && processor==StereoWidenerBlock)result[namplivi::stereoWidenerParameterSlot(i.key())]=value;
        else if(kind==0 && processor==PitchBlock)result[namplivi::pitchParameterSlot(i.key())]=value;
        else if(kind==0 && processor==HarmonizerBlock)result[namplivi::harmonizerParameterSlot(i.key())]=value;
        else if(kind==0 && processor==ConvolutionBlock && i.key()=="convolution.level.db")result[namplivi::ConvolutionLevelDb]=value;
        else if(kind==0 && processor==ConvolutionBlock && i.key()=="convolution.mix.percent")result[namplivi::ConvolutionMixPercent]=value;
        else if(kind==0 && processor==NamBlock && i.key()=="nam.ir.enabled") {require(value==0 || value==1,npl::tr("The impulse response of a NAM block is neither on nor off."));result[namplivi::IrEnabled]=value;}
        else if(kind==0 && processor==NamBlock && i.key()=="nam.output.mode") {require(value==0 || value==1,npl::tr("Unknown NAM output mode."));result[namplivi::OutputMode]=value;}
        else if(kind==0 && processor==NamBlock && i.key()=="nam.output.gain.db") {require(value>=-40 && value<=40,npl::tr("The output gain of a NAM block must be between -40 and +40 dB."));result[namplivi::OutputGainDb]=value;}
        else if(kind==0 && processor==NamBlock && i.key()=="nam.mix.percent") {require(value>=0 && value<=100,npl::tr("The mix of a NAM block must be between 0 and 100%."));result[namplivi::NamMixPercent]=value;}
        else if(kind==0 && processor==NamBlock && (i.key()=="nam.tone.bass" || i.key()=="nam.tone.middle" || i.key()=="nam.tone.treble")) {
            require(value>=0 && value<=10,npl::tr("The bass, middle and treble of a NAM block must be between 0 and 10."));
            result[i.key()=="nam.tone.bass" ? namplivi::ToneBass : i.key()=="nam.tone.middle" ? namplivi::ToneMiddle : namplivi::ToneTreble]=value;
        }
        else throw Failure(npl::tr("Unknown setting."));
    }
    // The engine holds no delay default: the application sends every setting.
    if(kind==0 && processor==DelayBlock)require(parameters.size()==namplivi::DelayParameterCount && namplivi::validDelayParameters(result),
        npl::tr("A setting of the delay is missing or out of range."));
    if(kind==0 && processor==ReverbBlock)require(namplivi::validReverbParameters(result),npl::tr("A setting of the reverb is out of range."));
    if(kind==0 && processor==CompressorBlock)require(namplivi::validCompressorParameters(result),npl::tr("A setting of the compressor is out of range."));
    if(kind==0 && processor==NoiseGateBlock)require(namplivi::validNoiseGateParameters(result),npl::tr("A setting of the noise gate is out of range."));
    if(kind==0 && processor==PedalCompressorBlock)require(namplivi::validPedalCompressorParameters(result),npl::tr("A setting of the pedal compressor is out of range."));
    if(kind==0 && processor==ConvolutionBlock)require(namplivi::validConvolutionParameters(result),npl::tr("A setting of the convolution is out of range."));
    // The engine holds no modulation default: the application sends every setting.
    if(kind==0 && processor==ModulationBlock)require(parameters.size()==namplivi::ModulationParameterCount && namplivi::validModulationParameters(result),
        npl::tr("A setting of the modulation is missing or out of range."));
    // Nor an equaliser's, a stereo widener's, a pitch block's or a harmonizer's.
    if(kind==0 && processor==EqualizerBlock)require(parameters.size()==namplivi::EqualizerParameterCount && namplivi::validEqualizerParameters(result),
        npl::tr("A setting of the equalizer is missing or out of range."));
    if(kind==0 && processor==StereoWidenerBlock)require(parameters.size()==namplivi::StereoWidenerParameterCount && namplivi::validStereoWidenerParameters(result),
        npl::tr("A setting of the stereo widener is missing or out of range."));
    if(kind==0 && processor==PitchBlock)require(parameters.size()==namplivi::PitchParameterCount && namplivi::validPitchParameters(result),
        npl::tr("A setting of the pitch shifter is missing or out of range."));
    if(kind==0 && processor==HarmonizerBlock)require(parameters.size()==namplivi::HarmonizerParameterCount && namplivi::validHarmonizerParameters(result),
        npl::tr("A setting of the harmonizer is missing or out of range."));
    return result;
}
using namplivi::ParameterFrame;
struct Plan;
struct ModelAlignment {
    namplivi::AlignmentMeasurement measured;
    bool stored=false; // The plan carried the measurement: the engine made none.
};
// A NAM model and an impulse response as read from their files, whole: what an instance is prepared
// from, kept while its block is in the chain, bypassed included. key: the asset they come from.
struct ModelSource {
    std::string key;
    Json json;
    std::string hash;
    uint64_t bytes=0;
    double match=1; // The gain that plays it at the level of what enters it, in a delay's loop.
    namplivi::Tail tail;
    std::optional<namplivi::ModelLevels> levels; // Of a NAM block's model, as its alignment.
    std::optional<ModelAlignment> alignment;
};
struct ResponseSource { std::string key;namplivi::ImpulseResponseData data;uint64_t bytes=0; };
struct ParameterMailbox {
    uint64_t revision=0, published=0,meterPublication=0;
    double volumeDb=0; // As published. Control only.
    std::vector<std::string> ids;
    // Since when each node plays: a number the engine gives once, kept as long as the node goes on
    // playing from chain to chain; 0 while it does not, bypassed by itself, its lane or its section. Of
    // two instances of one block, only those of the same start share a state.
    std::vector<uint64_t> starts;
    // What was read of each block's files, for control to prepare it again without them.
    std::vector<std::shared_ptr<const ModelSource>> models;
    std::vector<std::shared_ptr<const ResponseSource>> responses;
    std::vector<int> processors;
    std::vector<int> kinds;
    std::vector<bool> irReady;
    std::vector<bool> namActive;
    // The path of the sound through the NAM blocks that play, in order: one of them, or the lanes of a
    // section that is not bypassed, a bypassed lane with none.
    struct NamLane { size_t index;std::vector<size_t> blocks; };
    struct NamStep { size_t block=0;std::vector<NamLane> lanes; };
    std::vector<NamStep> namPath;
    std::vector<std::array<uint32_t,2>> namChannels;
    // A delay's input and rendered channels: its mode may change them only with a new plan.
    std::vector<std::array<uint32_t,2>> delayChannels;
    // A pitch block's window, 0 for any other: it sets the block's delay, and so only a new plan changes it.
    std::vector<double> pitchWindows;
    // What the plan's blocks delay the sound by, in chain frames. Control only.
    double latency=0;
    nam::rt::Seqlock<ParameterFrame> latest;
    std::atomic<uint64_t> applied{0};
    // One for each node, a lane's alone written, by the audio thread.
    std::unique_ptr<namplivi::LaneLevel[]> laneLevels;
    // One for each node, a harmonizer's alone written, by the audio thread: the note it recognizes, -1 for none.
    std::unique_ptr<std::atomic<int32_t>[]> notes;
    // The plan of these parameters, for control to read its tail again when one changes; null once
    // the plan is destroyed, which control alone does.
    const Plan* plan=nullptr;
    // What the node's model says of its levels: nothing without a model. Control only.
    const std::optional<namplivi::ModelLevels>& modelLevels(size_t index) const {
        static const std::optional<namplivi::ModelLevels> none;
        return models[index] ? models[index]->levels : none;
    }
    // For each node, the calibration of a NAM block's input, and the level it gives the next one instead
    // of its Raw or Normalized output.
    struct NamLevels { std::array<std::optional<double>,namplivi::MaxPlanNodes> input,transmitted; };
    // From the user's settings in `at` and the machine's `sound`. A block that is not heard, its mix at
    // 0 % or its lane silent, counts for no other one. A block gives its real level only if every
    // one that hears it can be told what it receives: it declares an input level, and all that plays into
    // it is at its real level too. Else they keep their own mode, all of them.
    template<class Values> NamLevels namLevels(const Values& at,const namplivi::SoundSettings& sound) const {
        NamLevels levels;
        std::array<std::vector<size_t>,namplivi::MaxPlanNodes> feeders;
        std::array<bool,namplivi::MaxPlanNodes> heard{};
        // `before`: the blocks heard whose sound arrives here through no other one.
        const auto place=[&](size_t index,std::vector<size_t>& before,bool audible) {
            feeders[index]=before;heard[index]=audible && at[index][namplivi::NamMixPercent]>0;
            if(at[index][namplivi::NamMixPercent]>0)before={index};
        };
        std::vector<size_t> before;
        for(const auto& step:namPath) {
            if(step.lanes.empty()) {place(step.block,before,true);continue;}
            const bool anySolo=std::any_of(step.lanes.begin(),step.lanes.end(),[&](const auto& lane) {return at[lane.index][namplivi::LaneSolo]!=0;});
            std::vector<size_t> after;
            for(const auto& lane:step.lanes) {
                const bool audible=at[lane.index][namplivi::LaneMute]==0 && (!anySolo || at[lane.index][namplivi::LaneSolo]!=0);
                auto inLane=before;
                for(const auto block:lane.blocks)place(block,inLane,audible);
                if(audible)for(const auto last:inLane)if(std::find(after.begin(),after.end(),last)==after.end())after.push_back(last);
            }
            before=std::move(after);
        }
        for(size_t i=0;i<ids.size();++i)if(heard[i])for(const auto feeder:feeders[i])
            levels.transmitted[feeder]=namplivi::transmittedLevel(sound,modelLevels(feeder));
        const auto told=[&](size_t i) {
            return namplivi::inputCalibration(sound,modelLevels(i))
                && std::all_of(feeders[i].begin(),feeders[i].end(),[&](size_t feeder) {return levels.transmitted[feeder].has_value();});
        };
        // A block that gives up its real level may make those beside it give up theirs.
        for(bool changed=true;std::exchange(changed,false);)
            for(size_t i=0;i<ids.size();++i)if(heard[i] && !told(i))
                for(const auto feeder:feeders[i])if(std::exchange(levels.transmitted[feeder],std::nullopt))changed=true;
        for(size_t i=0;i<ids.size();++i)if(namActive[i] && told(i))levels.input[i]=namplivi::inputCalibration(sound,modelLevels(i));
        return levels;
    }
    // The levels around each NAM block's model, from the user's settings in `at`. Control, whenever
    // those settings, the machine's or the plan change.
    template<class Values> void setNamLevels(Values& at,const namplivi::SoundSettings& sound) const {
        const auto levels=namLevels(at,sound);
        for(size_t i=0;i<ids.size();++i)if(kinds[i]==0 && processors[i]==NamBlock) {
            at[i][namplivi::InputCalibrationDb]=levels.input[i].value_or(0);
            namplivi::prepareOutputParameters(at[i],namplivi::normalizationInfo(modelLevels(i)),levels.transmitted[i]);
        }
    }
};
class NamNode final : public namplivi::ProcessingNode {
    namplivi::PrepareSpec spec;
    std::array<namplivi::OversampledModel,2> dsps;
    const int factor;
    std::array<namplivi::OversampledPassage,2> passages;
    std::array<std::array<double,256>,2> passed{};
    namplivi::GainNode gain;
    std::unique_ptr<namplivi::ProcessingNode> toneStack;
    std::array<std::array<double,256>,2> gained{};
    namplivi::Tail model; // The model's own.
public:
    NamNode(namplivi::PrepareSpec prepared,std::array<namplivi::OversampledModel,2> models,const namplivi::NodeParameters& initial,namplivi::Tail modelTail)
        :spec(prepared),dsps(std::move(models)),factor(dsps[0].factor()),passages{namplivi::OversampledPassage(factor),namplivi::OversampledPassage(factor)},gain(prepared,initial[namplivi::GainDb]),model(modelTail) {
        toneStack=namplivi::effects::createNamToneStack(prepared,initial);
        require(bool(toneStack),npl::tr("The tone controls of the NAM block could not be created."));
        require(toneStack->latencyFrames()==0,npl::tr("The tone controls of the NAM block add latency."));
    }
    // Before it plays: its input's gain starts from `values`, with no ramp.
    void startFrom(const namplivi::NodeParameters& values) {gain=namplivi::GainNode(spec,values[namplivi::GainDb],values[namplivi::InputCalibrationDb]);}
    namplivi::Memory memory() const noexcept override {return namplivi::Memory::None;}
    namplivi::Tail tail(const namplivi::NodeParameters& values,const namplivi::TailQuery& query) const noexcept override {
        auto result=toneStack->tail(values,query);
        result.seconds+=model.seconds;result.gainDb+=model.gainDb+gain.tail(values,query).gainDb;
        result.seconds+=passTail(query.fallDb+result.gainDb);
        return result;
    }
    // The tail of what enters the block and its mix plays (pass).
    double passTail(double fallDb) const noexcept {return namplivi::HalfBands::tailSeconds(factor,spec.sampleRate,fallDb);}
    uint32_t latencyFrames() const noexcept override {return static_cast<uint32_t>(std::lround(delay()));}
    // latencyFrames before it is rounded: that of a computation at a higher rate is no whole number.
    double delay() const noexcept {return namplivi::HalfBands::delay(factor);}
    // What enters the block, `dry`, on two channels, for its mix to play it in time with the model:
    // `dry` itself when the model is computed at the chain's rate. Once a block.
    void pass(const std::array<std::array<double,256>,2>& dry,uint32_t channels,uint32_t frames) noexcept {
        if(factor==1)return;
        for(uint32_t c=0;c<channels;++c)passages[c].process(dry[c].data(),passed[c].data(),frames);
        if(channels==1)std::copy_n(passed[0].data(),frames,passed[1].data());
    }
    const std::array<std::array<double,256>,2>& direct(const std::array<std::array<double,256>,2>& dry) const noexcept {return factor==1 ? dry : passed;}
    bool process(const namplivi::ProcessBlock& block,const namplivi::NodeParameters& values) noexcept override {
        return processImpl<false>(block,values,nullptr);
    }
    bool processObserved(const namplivi::ProcessBlock& block,const namplivi::NodeParameters& values,namplivi::MeterBlock& meter) noexcept {
        return processImpl<true>(block,values,&meter);
    }
private:
    template<bool Observe> bool processImpl(const namplivi::ProcessBlock& block,const namplivi::NodeParameters& values,namplivi::MeterBlock* meter) noexcept {
        if(block.channels!=spec.channels || block.frames>spec.maxBlockFrames || !block.input || !block.output)return false;
        double* staged[]{gained[0].data(),gained[1].data()};
        if(!gain.process({block.input,staged,block.channels,block.frames},values))return false;
        if constexpr(Observe) {const double* captured[]{gained[0].data(),gained[1].data()};meter->copy(1,captured,block.channels);}
        try {
            for(uint32_t channel=0;channel<spec.channels;++channel) {
                if(!block.output[channel])return false;
                dsps[channel].process(gained[channel].data(),block.output[channel],block.frames);
            }
            if(toneStack) {const double* input[]{block.output[0],block.channels==2 ? block.output[1] : nullptr};
                return toneStack->process({input,block.output,block.channels,block.frames},values);}
            return true;
        } catch(...) { return false; }
    }
};
// A delay's loop model: each side through its own model, in place, then brought back to the level
// that entered it. The levels in and out are followed over about 40 ms, so that a repeat keeps the
// model's tone and saturation but leaves at the level it came in: a model's compression neither
// buries the echoes nor holds up their fading, which the feedback alone sets. The gain starts at
// the one measured when the model loaded. The delay's trims act around it.
class NamLoop final : public namplivi::ProcessingNode {
    std::array<namplivi::OversampledModel,2> dsps;
    uint32_t channels;
    double seconds; // a frame's length
    std::array<double,2> powerIn{},powerOut{},gain{};
    double modelSeconds;
public:
    NamLoop(std::array<namplivi::OversampledModel,2> models,uint32_t count,double rate,double start,double modelTail)
        :dsps(std::move(models)),channels(count),seconds(1/rate),modelSeconds(modelTail) {gain.fill(start);}
    namplivi::Memory memory() const noexcept override {return namplivi::Memory::None;}
    namplivi::Tail tail(const namplivi::NodeParameters&,const namplivi::TailQuery& query) const noexcept override {
        return {modelSeconds+namplivi::HalfBands::tailSeconds(dsps[0].factor(),1/seconds,query.fallDb),0};
    }
    uint32_t latencyFrames() const noexcept override {return static_cast<uint32_t>(std::lround(namplivi::HalfBands::delay(dsps[0].factor())));}
    bool process(const namplivi::ProcessBlock& block,const namplivi::NodeParameters&) noexcept override {
        if(block.channels!=channels || !block.input || !block.output || block.frames==0)return false;
        try {
            const double follow=1-std::exp(-static_cast<double>(block.frames)*seconds/0.04);
            for(uint32_t c=0;c<channels;++c) {
                double* source=const_cast<double*>(block.input[c]);double* destination=block.output[c];
                double in=0;for(uint32_t i=0;i<block.frames;++i)in+=source[i]*source[i];
                dsps[c].process(source,destination,block.frames);
                double out=0;for(uint32_t i=0;i<block.frames;++i)out+=destination[i]*destination[i];
                powerIn[c]+=follow*(in/block.frames-powerIn[c]);
                powerOut[c]+=follow*(out/block.frames-powerOut[c]);
                // Below -100 dBFS either way, nothing to follow: the gain stays as it was.
                double target=gain[c];
                if(powerIn[c]>1e-10 && powerOut[c]>1e-10 && std::isfinite(powerOut[c]))
                    target=std::clamp(std::sqrt(powerIn[c]/powerOut[c]),0.001,31.6);
                const double step=(target-gain[c])/block.frames;
                for(uint32_t i=0;i<block.frames;++i)destination[i]*=gain[c]+step*(i+1);
                gain[c]=target;
            }
            return true;
        } catch(...) {return false;}
    }
};
struct NodeRuntime {
    const std::string signature;
    std::shared_ptr<const ModelSource> model;
    std::shared_ptr<const ResponseSource> response;
    std::shared_ptr<namplivi::IrMemoryLease> irMemory;
    std::shared_ptr<namplivi::DelayMemoryLease> delayMemory;
    std::shared_ptr<namplivi::ReverbMemoryLease> reverbMemory;
    std::shared_ptr<namplivi::CompressorMemoryLease> compressorMemory;
    std::shared_ptr<namplivi::ModulationMemoryLease> modulationMemory;
    std::unique_ptr<namplivi::ProcessingNode> processor;
    NamNode* nam=nullptr; // non-owning alias into processor, initialized only by control
    NodeRuntime(std::string key,std::unique_ptr<namplivi::ProcessingNode> node):signature(std::move(key)),processor(std::move(node)) {}
};
// The channels a block hands the next one, from the channels it receives and those of its IR (0
// without one). The delay renders what its mode asks; the reverb gives two whatever its width, which
// moves while the sound plays; an IR, of a NAM block or a convolution, widens to its own.
#pragma clang diagnostic push
#pragma clang diagnostic error "-Wswitch"
uint32_t blockOutputChannels(int processor,const namplivi::NodeParameters& values,uint32_t input,uint32_t irChannels) noexcept {
    switch(static_cast<namplivi::ProcessorKind>(processor)) {
        case DelayBlock:return namplivi::delayChannels(values,input);
        case ModulationBlock:return namplivi::modulationChannels(values,input);
        case ReverbBlock:case StereoWidenerBlock:return 2;
        case NamBlock:case ConvolutionBlock:return std::max(input,irChannels);
        case BoostBlock:case CompressorBlock:case NoiseGateBlock:case PedalCompressorBlock:case EqualizerBlock:case PitchBlock:case HarmonizerBlock:break;
    }
    return input;
}
// The channels a block's processor is prepared with, from those it receives and those it gives.
uint32_t preparedChannels(int processor,uint32_t input,uint32_t output) noexcept {
    switch(static_cast<namplivi::ProcessorKind>(processor)) {
        case DelayBlock:case ModulationBlock:return output; // Two when it widens.
        case ReverbBlock:case StereoWidenerBlock:return 2; // One or two enter it, so that its tail goes on when their number changes.
        case NamBlock:case BoostBlock:case CompressorBlock:case NoiseGateBlock:case PedalCompressorBlock:case ConvolutionBlock:case EqualizerBlock:case PitchBlock:case HarmonizerBlock:break;
    }
    return input;
}
#pragma clang diagnostic pop
// widens: the processor itself writes two channels from one; bypassed, its mono input is copied to both.
struct PlanEntry {
    std::shared_ptr<NodeRuntime> node;bool bypassed=false;uint32_t channels=1,outputChannels=1;std::shared_ptr<NodeRuntime> ir,output;bool widens=false;
    // The ramps of a transition, the audio thread's. heard: between the entry's input, 0, and what it
    // makes of it, 1; a lane's: its blocks. present: a lane's share of its section. mono: 1, the right
    // side follows the left. crossed: from the instances of `former` to this entry's own.
    // fed: what enters a processor that holds the sound (Plan::holds), from and to silence as it comes
    // and goes: its lines would otherwise keep the first and last samples as steps, heard once the
    // other ramps are over.
    namplivi::Fade heard{},present{},mono{0,0},crossed{},fed{};
    // While `crossed` moves, the entry this one replaces, in the plan that left, and its values.
    PlanEntry* former=nullptr;
    const namplivi::NodeParameters* formerValues=nullptr;
    // A harmonizer's: the frames the sound takes from the chain's input to the block, at which it hears
    // that input; -1 for any other block.
    int cleanDelay=-1;
    // A lane's, on its two channels, for its level.
    std::array<namplivi::KWeighting,2> weighting{namplivi::KWeighting(namplivi::ChainSampleRate),namplivi::KWeighting(namplivi::ChainSampleRate)};
    bool moving() const noexcept { return heard.moving() || present.moving() || mono.moving() || crossed.moving() || fed.moving(); }
    const std::shared_ptr<NodeRuntime>& stage(int index) const noexcept { return index==0 ? node : index==1 ? ir : output; }
};
// compensation, in frames, and inverted: what the section's box does to the lane, for all of them to
// come out at once and of one sign.
struct LaneRoute { size_t index=0;std::vector<size_t> blocks;double compensation=0;bool inverted=false;uint32_t outputChannels=1; };
// through: while a transition takes the section in or out around blocks that stay, the lane that holds
// them: the section's `heard` then goes between that lane's blocks alone, 0, and the whole section, 1.
struct ParallelRoute { size_t index=0;uint32_t channels=1;std::vector<LaneRoute> lanes;const LaneRoute* through=nullptr; };
struct PlanStep { size_t index=0;bool parallel=false; };
struct Plan {
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
    static inline std::atomic<uint64_t> held{0};
    Plan() { ++held; }
#endif
    uint64_t revision=0;
    // shared_ptr ownership is manipulated only by control, including retirement.
    // Audio renders exactly one plan and never copies/releases a reference.
    std::vector<PlanEntry> nodes;
    std::vector<ParallelRoute> parallels;
    std::vector<PlanStep> steps;
    // 2: the chain takes each input channel through its own path, from its first block.
    uint32_t inputChannels=1;
    // The second input channel's share: 0, it is the first one again.
    namplivi::Fade secondInput{0,0};
    std::shared_ptr<ParameterMailbox> parameters;
    ParameterFrame values{};
    // The gains of the NAM blocks in the frame `gainsOf`, as they play, and the frames left to those
    // that rise before they start to (fallFirst). Audio thread, but for rampFrames.
    static constexpr std::array NamGains{namplivi::InputCalibrationDb,namplivi::OutputCoefficient,namplivi::NamMixPercent};
    std::array<std::array<double,NamGains.size()>,namplivi::MaxPlanNodes> gains{};
    uint64_t gainsOf=0;
    int falling=0,rampFrames=0;
    bool started=false;
    using Buffer=std::array<std::array<double,256>,2>;
    Buffer a{},b{},laneA{},laneB{},formerA{},formerB{},dryBlock{},dryLane{},dryChain{};
    using Weights=std::array<double,256>;
    Weights weights{},heardWeights{},crossWeights{},laneWeights{},sectionWeights{};
    namplivi::CostMeter costs;
    double step=0; // A ramp's, per sample.
    // The host's tempo for this callback, 0 without one: set by the audio thread before it renders.
    double tempo=0;
    // The chain's input as it entered, the engine's: set by the audio thread before it renders.
    namplivi::CleanInput* clean=nullptr;
    Buffer cleanBlock{};
    // Where each node of this plan stands in the plan it replaces, NoNode when it does not stay in
    // place. Written by depart, read by arrive.
    std::array<uint8_t,namplivi::MaxPlanNodes> kept{};
    // The list of retired plans, which control frees.
    Plan* nextRetired=nullptr;

    static void copyChannels(const Buffer& from,uint32_t channels,Buffer& to,int n) noexcept {
        for(uint32_t c=0;c<2;++c)std::copy_n(from[channels==2 ? c : 0].data(),n,to[c].data());
    }
    void ramp(namplivi::Fade& fade,Weights& along,int n) noexcept { fade.render(along.data(),static_cast<uint32_t>(n),step); }
    // `wet` becomes the mix from `dry` to it; both hold two channels.
    static void cross(const Buffer& dry,Buffer& wet,const Weights& along,int n) noexcept {
        for(uint32_t c=0;c<2;++c)for(int i=0;i<n;++i)wet[c][i]=dry[c][i]*(1-along[i])+wet[c][i]*along[i];
    }
    // In the half of the ramp where little of the processor is heard, so that its dry share holds.
    void feed(Buffer& input,namplivi::Fade& fade,int n) noexcept {
        if(!fade.moving() && fade.value==1)return;
        ramp(fade,weights,n);
        for(auto& channel:input)for(int i=0;i<n;++i)channel[i]*=std::min(1.0,2*weights[i]);
    }
    // Adds what a lane's blocks give to its level.
    void measureLane(size_t index,const Buffer& given,int n) noexcept {
        double energy=0;
        for(size_t c=0;c<2;++c) {
            auto& weighting=nodes[index].weighting[c];
            for(int i=0;i<n;++i) {const double y=weighting.next(given[c][i]);energy+=y*y;}
        }
        auto& level=parameters->laneLevels[index];
        level.energy.add(energy);level.frames.add(static_cast<uint64_t>(n));
    }
    // Whether one stage of a block gives back later the sound it receives.
    bool holds(size_t index) const noexcept {
        if(parameters->kinds[index]!=0)return false;
        for(int i=0;i<3;++i)if(const auto& stage=nodes[index].stage(i);stage && stage->processor->memory()!=namplivi::Memory::None)return true;
        return false;
    }
    // One stage of an entry: its processor, its IR or its output. Passes when it has none.
    bool runStage(PlanEntry& entry,int index,const namplivi::NodeParameters& controls,Buffer*& source,Buffer*& destination,int n,namplivi::MeterBlock* observation) noexcept {
        const auto& runtime=entry.stage(index);
        if(runtime) {
            const double* input[]{(*source)[0].data(),(*source)[1].data()};
            double* output[]{(*destination)[0].data(),(*destination)[1].data()};
            namplivi::ProcessBlock block{input,output,index==0 ? entry.channels : entry.outputChannels,static_cast<uint32_t>(n)};
            if(index==0)block.tempoBpm=tempo;
            const double* side[]{cleanBlock[0].data(),cleanBlock[1].data()};
            if(index==0 && entry.cleanDelay>=0 && clean) {
                clean->read(static_cast<size_t>(entry.cleanDelay),n,cleanBlock[0].data());
                std::copy_n(cleanBlock[0].data(),n,cleanBlock[1].data());
                block.sidechain=side;
            }
            bool ok=false;
            if(observation && index==0 && runtime->nam)ok=runtime->nam->processObserved(block,controls,*observation);
            else if(index==2) {
                const auto& passed=entry.node->nam->direct(dryBlock);
                const double* dry[]{passed[0].data(),passed[1].data()};
                ok=static_cast<namplivi::NamOutputStage&>(*runtime->processor).processMixed(block,controls,dry,observation);
            }
            else ok=runtime->processor->process(block,controls);
            if(!ok)return false;
            std::swap(source,destination);
        }
        if(index==0 && entry.channels==1 && entry.outputChannels==2 && !(runtime && entry.widens))std::copy_n((*source)[0].data(),n,(*source)[1].data());
        return true;
    }
    ~Plan() {
        if(parameters)parameters->plan=nullptr;
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
        --held;
#endif
    }
    static void align(const LaneRoute& lane,const namplivi::NodeParameters& section,namplivi::NodeParameters& controls) noexcept {
        const bool aligned=section[namplivi::ParallelCompensate]!=0;
        controls[namplivi::LaneCompensationFrames]=aligned ? lane.compensation : 0;
        controls[namplivi::LaneCompensationInvert]=aligned && lane.inverted ? 1 : 0;
    }
    // A lane's mixer settings as they play: another lane's solo mutes it, and the section aligns it.
    namplivi::NodeParameters laneControls(const ParallelRoute& route,const LaneRoute& lane,const std::array<namplivi::NodeParameters,32>& at,bool anySolo) const noexcept {
        auto controls=at[lane.index];
        if(anySolo && controls[namplivi::LaneSolo]==0)controls[namplivi::LaneMute]=1;
        align(lane,at[route.index],controls);
        return controls;
    }
    static bool soloed(const ParallelRoute& route,const std::array<namplivi::NodeParameters,32>& at) noexcept {
        return std::any_of(route.lanes.begin(),route.lanes.end(),[&](const auto& lane) {return at[lane.index][namplivi::LaneSolo]!=0;});
    }
    // How long the chain goes on sounding, at the values of `frame`, once its input stops: the blocks in
    // series add up, the longest lane stands for its section, a bypassed block has no tail. Walked
    // from the output to the input: a block has to fall by what the blocks after it raise a quiet
    // sound, and by what raises it outside the chain. Nothing is left of a chain that lets nothing
    // through. Any thread that holds the plan.
    double tailSeconds(const ParameterFrame& frame,double bpm,double raiseDb) const noexcept {
        const auto& at=frame.nodes;
        struct Walk {
            double fall,seconds;
            void back(const namplivi::ProcessingNode& node,const namplivi::NodeParameters& values,double bpm) noexcept {
                const auto tail=node.tail(values,{fall,bpm});
                if(fall>0)seconds+=tail.seconds;
                fall+=tail.gainDb;
            }
        };
        const auto block=[&](Walk& walk,size_t index) {
            const auto& entry=nodes[index];
            if(entry.bypassed)return;
            // A NAM block's mix: its input, which sounds no longer than it comes in, beside its model.
            const double share=entry.output ? at[index][namplivi::NamMixPercent]/100 : 1;
            if(share==0) {if(walk.fall>0)walk.seconds+=entry.node->nam->passTail(walk.fall);return;}
            const double dry=walk.fall+namplivi::tailDecibels(2*std::min(1.,2-2*share)); // The two may add up.
            if(share<1)walk.fall+=namplivi::tailDecibels(2*std::min(1.,2*share));
            for(const auto* stage:{&entry.output,&entry.ir,&entry.node})if(*stage)walk.back(*(*stage)->processor,at[index],bpm);
            if(share<1)walk.fall=std::max(walk.fall,dry);
        };
        const double fall=raiseDb+frame.volumeDb-namplivi::TailSilenceDb;
        Walk chain{fall,namplivi::DcBlocker::tailSeconds(fall)};
        for(auto step=steps.rbegin();step!=steps.rend();++step) {
            if(!step->parallel) {block(chain,step->index);continue;}
            const auto& route=parallels[step->index];
            if(nodes[route.index].bypassed)continue;
            const bool anySolo=soloed(route,at);
            const auto heard=[&](const LaneRoute& lane) {return laneControls(route,lane,at,anySolo)[namplivi::LaneMute]==0;};
            // The lanes heard may add up.
            const auto count=std::count_if(route.lanes.begin(),route.lanes.end(),heard);
            const Walk after{chain.fall+namplivi::tailDecibels(static_cast<double>(count)),chain.seconds};
            chain.fall=namplivi::TailMuted;
            for(const auto& lane:route.lanes) {
                if(!heard(lane))continue;
                Walk walk=after;
                walk.back(*nodes[lane.index].node->processor,laneControls(route,lane,at,anySolo),bpm);
                if(!nodes[lane.index].bypassed)for(auto index=lane.blocks.rbegin();index!=lane.blocks.rend();++index)block(walk,*index);
                chain.fall=std::max(chain.fall,walk.fall);chain.seconds=std::max(chain.seconds,walk.seconds);
            }
        }
        return chain.fall==namplivi::TailMuted ? 0 : chain.seconds;
    }
    bool processNode(size_t index,Buffer*& source,Buffer*& destination,int n,namplivi::NamMeter* meter) noexcept {
        auto& entry=nodes[index];const auto& controls=values.nodes[index];
        auto* observation=meter ? meter->forNode(index) : nullptr;
        const bool fading=entry.heard.moving();
        const bool harmonizer=parameters->processors[index]==HarmonizerBlock;
        if(!fading && entry.heard.value==0) {
            if(entry.channels==1 && entry.outputChannels==2)std::copy_n((*source)[0].data(),n,(*source)[1].data());
            if(harmonizer)parameters->notes[index].store(-1,std::memory_order_relaxed);
            return true;
        }
        const auto timed=costs.time(index);
        // What enters the block, before anything ramps it: a NAM block's mix plays it too.
        if(fading || entry.output || (entry.former && entry.former->output))copyChannels(*source,entry.channels,dryBlock,n);
        for(auto* played:{&entry,entry.former && entry.former->node!=entry.node ? entry.former : nullptr})
            if(played && played->output)played->node->nam->pass(dryBlock,entry.channels,static_cast<uint32_t>(n));
        if(fading)ramp(entry.heard,heardWeights,n);
        bool fed=false;
        const auto feedOnce=[&] {if(!std::exchange(fed,true))feed(*source,entry.fed,n);};
        // The stages from the first that changed to the last one run twice, the former instances beside
        // the new ones: a stage in between never keeps its instance, since the signature of each
        // holds those before it.
        int first=3,last=-1;
        if(entry.former)for(int i=0;i<3;++i)if(entry.stage(i)!=entry.former->stage(i)) {first=std::min(first,i);last=i;}
        for(int i=0;i<3;++i) {
            if(i==first) {
                auto& former=*entry.former;
                copyChannels(*source,i==0 ? entry.channels : entry.outputChannels,formerA,n);
                ramp(entry.crossed,crossWeights,n);
                // The former instance may be found again by a plan to come: it ends on silence as well.
                if(holds(index) || former.ir)for(auto& channel:formerA)for(int k=0;k<n;++k)channel[k]*=std::min(1.0,2*(1-crossWeights[k]));
                Buffer* from=&formerA;Buffer* to=&formerB;
                for(int k=first;k<=last;++k)if(!runStage(former,k,*entry.formerValues,from,to,n,nullptr))return false;
                if(former.outputChannels==1)std::copy_n((*from)[0].data(),n,(*from)[1].data());
                feedOnce();
                for(;i<=last;++i)if(!runStage(entry,i,controls,source,destination,n,observation))return false;
                cross(*from,*source,crossWeights,n);
                --i;continue;
            }
            if(last<0)feedOnce();
            if(!runStage(entry,i,controls,source,destination,n,observation))return false;
        }
        if(entry.mono.moving() || entry.mono.value!=0) {
            ramp(entry.mono,weights,n);
            auto& [left,right]=*source;
            for(int i=0;i<n;++i)right[i]=right[i]*(1-weights[i])+left[i]*weights[i];
        }
        if(fading)cross(dryBlock,*source,heardWeights,n);
        if(harmonizer && entry.node)parameters->notes[index].store(entry.node->processor->heardNote(),std::memory_order_relaxed);
        return true;
    }
    // When one change of the settings lowers a gain of the NAM blocks and raises another, as when a
    // block heard again takes over the normalization, the raised ones wait for the lowered ones' ramp:
    // together, halfway, the two would add up to a burst. Once a block, `values` just read.
    void fallFirst(int n) noexcept {
        const auto each=[&](auto&& change) {
            for(size_t i=0;i<nodes.size();++i)if(nodes[i].output)
                for(size_t g=0;g<NamGains.size();++g)change(gains[i][g],values.nodes[i][NamGains[g]]);
        };
        if(std::exchange(gainsOf,values.sequence)!=values.sequence) {
            bool falls=false,rises=false;
            each([&](double former,double value) {falls|=value<former;rises|=value>former;});
            falling=falls && rises && started ? rampFrames : 0;
            started=true;
        }
        if(falling>0) {
            each([](double& former,double& value) {former=value=std::min(former,value);});
            falling-=n;
            return;
        }
        each([](double& former,double value) {former=value;});
    }
    bool process(const float* in,const float* inRight,float* out,float* outRight,int n,namplivi::NamMeter* meter,uint64_t configuration,
        uint64_t firstFrame,const float* raw,const bool* present,std::array<namplivi::DcBlocker,2>& blockers,namplivi::OutputVolume& volume,bool silent,namplivi::Level* level,double ceiling) noexcept {
        for(int i=0;i<n;++i)a[0][i]=a[1][i]=std::isfinite(in[i]) ? in[i] : 0;
        if(secondInput.moving() || secondInput.value!=0) {
            ramp(secondInput,weights,n);
            for(int i=0;i<n;++i)a[1][i]=a[0][i]*(1-weights[i])+(std::isfinite(inRight[i]) ? inRight[i] : 0)*weights[i];
        }
        if(clean)clean->write(a,n);
        auto fail=[&] {std::fill(out,out+n,0);std::fill(outRight,outRight+n,0);return false;};
        try {
            const auto acknowledged=parameters->applied.load(std::memory_order_acquire);
            parameters->latest.load(values,2); // Failed read retains prior coherent values.
            fallFirst(n);
            // Recheck the loaded sequence, not only the acknowledgement sampled before it.
            if(meter)meter->begin(configuration,revision,values.sequence,acknowledged,firstFrame,n,raw,present,parameters->meterPublication);
            Buffer* src=&a;Buffer* dst=&b;uint32_t channels=inputChannels;
            for(const auto& route:steps) {
                if(!route.parallel) {if(!processNode(route.index,src,dst,n,meter))return fail();channels=nodes[route.index].outputChannels;continue;}
                if(!processParallel(parallels[route.index],src,dst,channels,n,meter))return fail();
                channels=2;
            }
            parameters->applied.store(values.sequence,std::memory_order_release);
            volume.set(values.volumeDb,silent);
            double highest=0;uint64_t clipped=0;
            for(int i=0;i<n;++i) {
                const double share=volume.next();
                const double left=blockers[0].next((*src)[0][i])*share,right=blockers[1].next((*src)[channels==1 ? 0 : 1][i])*share;
                if(!std::isfinite(left) || !std::isfinite(right))return fail();
                const double size=std::max(std::abs(left),std::abs(right));
                highest=std::max(highest,size);clipped+=size>namplivi::OutputCeiling;
                out[i]=static_cast<float>(std::clamp(left,-ceiling,ceiling));
                outRight[i]=static_cast<float>(std::clamp(right,-ceiling,ceiling));
            }
            if(level)level->note(highest,clipped);
            return true;
        } catch(...) {return fail();}
    }
    // A section, whose sum is in `src` when it returns, on two channels.
    bool processParallel(const ParallelRoute& route,Buffer*& src,Buffer*& dst,uint32_t channels,int n,namplivi::NamMeter* meter) noexcept {
        auto& section=nodes[route.index].heard;
        const bool fading=section.moving();
        if(!fading && section.value==0) {
            if(route.through)for(const auto index:route.through->blocks)if(!processNode(index,src,dst,n,meter))return false;
            if((route.through ? route.through->outputChannels : channels)==1)std::copy_n((*src)[0].data(),n,(*src)[1].data());
            return true;
        }
        if(fading) {
            if(!route.through)copyChannels(*src,channels,dryChain,n);
            ramp(section,sectionWeights,n);
        }
        for(auto& channel:*dst)std::fill_n(channel.data(),n,0.0);
        const bool anySolo=soloed(route,values.nodes);
        for(const auto& lane:route.lanes) {
            auto& entry=nodes[lane.index];
            copyChannels(*src,channels,laneA,n);
            Buffer* branch=&laneA;Buffer* spare=&laneB;
            const bool turning=entry.heard.moving(),playing=turning || entry.heard.value!=0;
            if(turning) {
                copyChannels(laneA,2,dryLane,n);
                ramp(entry.heard,laneWeights,n);
            }
            if(playing)for(const auto index:lane.blocks)if(!processNode(index,branch,spare,n,meter))return false;
            if((playing ? lane.outputChannels : route.channels)==1)std::copy_n((*branch)[0].data(),n,(*branch)[1].data());
            if(turning)cross(dryLane,*branch,laneWeights,n);
            if(fading && route.through==&lane)copyChannels(*branch,2,dryChain,n);
            measureLane(lane.index,*branch,n);
            feed(*branch,entry.fed,n);
            const auto controls=laneControls(route,lane,values.nodes,anySolo);
            const double* input[]{(*branch)[0].data(),(*branch)[1].data()};
            double* output[]{(*branch)[0].data(),(*branch)[1].data()};
            if(!entry.node->processor->process({input,output,2,static_cast<uint32_t>(n)},controls))return false;
            if(entry.present.moving()) {
                ramp(entry.present,weights,n);
                for(auto& channel:*branch)for(int i=0;i<n;++i)channel[i]*=weights[i];
            }
            // A lane on its way out stays silent once its ramp has ended, until the plans are exchanged.
            else if(entry.present.value==0)continue;
            for(uint32_t channel=0;channel<2;++channel)for(int i=0;i<n;++i)(*dst)[channel][i]+=(*branch)[channel][i];
        }
        std::swap(src,dst);
        if(fading)cross(dryChain,*src,sectionWeights,n);
        return true;
    }
    bool moving() const noexcept {
        if(secondInput.moving())return true;
        for(const auto& entry:nodes)if(entry.moving())return true;
        return false;
    }
    // The nodes of the chain's first level, in order; for a section that comes or goes around blocks
    // that stay, the blocks of that lane.
    size_t firstLevel(std::array<size_t,namplivi::MaxPlanNodes>& list) const noexcept {
        size_t count=0;
        for(const auto& step:steps) {
            if(!step.parallel)list[count++]=step.index;
            else if(const auto& route=parallels[step.index];!route.through)list[count++]=route.index;
            else for(const auto block:route.through->blocks)list[count++]=block;
        }
        return count;
    }
    // Finds, in each section of `plan` without a counterpart in `list`, the first level of the other
    // plan, the lane whose blocks are the most worth keeping there. `worth(o,k)`: a node of the list
    // and one of `plan`.
    template<class Worth> static void openSections(Plan& plan,std::span<const size_t> list,Worth worth) noexcept {
        for(auto& route:plan.parallels) {
            route.through=nullptr;
            const auto sum=[&](size_t node) {uint32_t total=0;for(const auto other:list)total+=worth(other,node);return total;};
            if(plan.nodes[route.index].bypassed || sum(route.index))continue;
            uint32_t most=0;
            for(const auto& path:route.lanes) {
                if(plan.nodes[path.index].bypassed)continue;
                uint32_t total=0;for(const auto block:path.blocks)total+=sum(block);
                if(total>most) {most=total;route.through=&path;}
            }
        }
    }
    // Ramps what enters the lanes of a section that comes or goes around the blocks of one of them,
    // which go on.
    void feedAround(const ParallelRoute& route,double start,double target) noexcept {
        for(const auto& path:route.lanes)if(&path==route.through)feedMixer(path,start,target);else feedLane(path,start,target);
    }
    const ParallelRoute* section(size_t index) const noexcept {
        for(const auto& route:parallels)if(route.index==index)return &route;
        return nullptr;
    }
    const LaneRoute* lane(const ParallelRoute& route,const std::string& id) const noexcept {
        for(const auto& path:route.lanes)if(parameters->ids[path.index]==id)return &path;
        return nullptr;
    }
    bool rings(size_t index) const noexcept {
        if(parameters->kinds[index]==0)for(int i=0;i<3;++i)
            if(const auto& stage=nodes[index].stage(i);stage && stage->processor->memory()==namplivi::Memory::Rings)return true;
        if(const auto* route=section(index))for(const auto& path:route->lanes)for(const auto block:path.blocks)if(rings(block))return true;
        return false;
    }
    // Whether node `k` has not stopped playing since node `o` of `old`, the same one: turned off then on
    // before the sound has taken it, it keeps its place and nothing of what it held.
    bool goesOnFrom(const Plan& old,size_t o,size_t k) const noexcept { return parameters->starts[k]==old.parameters->starts[o]; }
    // How much node `o` of `old` and node `k` of this plan are worth keeping in place, 0 when they are
    // not one node playing in both. What rings is worth more than all the rest: when an order
    // changes, the other blocks move.
    uint32_t worth(const Plan& old,size_t o,size_t k) const noexcept {
        if(old.nodes[o].bypassed || nodes[k].bypassed || old.parameters->kinds[o]!=parameters->kinds[k] || old.parameters->ids[o]!=parameters->ids[k])return 0;
        if(parameters->kinds[k]==1) {
            const auto* before=old.section(o);const auto* after=section(k);
            if(!std::any_of(after->lanes.begin(),after->lanes.end(),[&](const LaneRoute& path) {return old.lane(*before,parameters->ids[path.index])!=nullptr;}))return 0;
        }
        else if(const auto& next=nodes[k].node;next && parameters->processors[k]==old.parameters->processors[o] && old.nodes[o].node!=next && goesOnFrom(old,o,k)
            && next->processor->takesOverElsewhere(old.values.nodes[o],values.nodes[k]))return 0;
        return old.rings(o) ? 2*namplivi::MaxPlanNodes : 1;
    }
    // Pairs two sequences: what of `before` does not stay in place ramps to its dry input.
    // The number that stays.
    size_t pair(Plan& old,std::span<const size_t> before,std::span<const size_t> after) noexcept {
        std::array<uint8_t,namplivi::MaxPlanNodes> place;size_t count=0;
        namplivi::keepInOrder(before.size(),after.size(),[&](size_t i,size_t j) {return worth(old,before[i],after[j]);},place);
        std::array<bool,namplivi::MaxPlanNodes> stays{};
        for(size_t j=0;j<after.size();++j)if(place[j]!=namplivi::NoNode) {
            const auto o=before[place[j]];kept[after[j]]=static_cast<uint8_t>(o);stays[place[j]]=true;++count;
            if(parameters->kinds[after[j]]==0 && old.nodes[o].outputChannels==2 && nodes[after[j]].outputChannels==1)old.nodes[o].mono.target=1;
        }
        for(size_t i=0;i<before.size();++i)if(!stays[i] && !old.nodes[before[i]].bypassed) {old.nodes[before[i]].heard.target=0;old.feedWithin(before[i],1,0);}
        return count;
    }
    // Ramps what enters every processor heard under a node, the node itself if it is one.
    void feedWithin(size_t index,double start,double target) noexcept {
        if(nodes[index].bypassed)return;
        if(holds(index)) {nodes[index].fed.value=start;nodes[index].fed.target=target;}
        if(const auto* route=section(index))for(const auto& path:route->lanes)feedLane(path,start,target);
    }
    void feedWithin(const LaneRoute& path,double start,double target) noexcept {
        if(!nodes[path.index].bypassed)for(const auto block:path.blocks)feedWithin(block,start,target);
    }
    // The same for a lane that comes or goes itself: what enters its mixer too, which plays late what
    // its delay holds.
    void feedLane(const LaneRoute& path,double start,double target) noexcept {
        feedMixer(path,start,target);feedWithin(path,start,target);
    }
    void feedMixer(const LaneRoute& path,double start,double target) noexcept {
        const auto& controls=values.nodes[path.index];
        if(controls[namplivi::LaneDelayMs]>0 || path.compensation>0) {nodes[path.index].fed.value=start;nodes[path.index].fed.target=target;}
    }
    // Before this plan replaces `old`, which still plays: starts the ramps after which the two sound
    // alike, everything that differs dry. False, only what enters the blocks that hold the sound ramped
    // out: the two chains both play and have nothing in common, and the dry sound between them could be
    // far louder than either. Audio thread.
    bool depart(Plan& old) noexcept {
        kept.fill(namplivi::NoNode);
        std::array<size_t,namplivi::MaxPlanNodes> before,after;
        for(auto* plan:{this,&old})for(auto& route:plan->parallels)route.through=nullptr;
        size_t formerCount=old.firstLevel(before),count=firstLevel(after);
        openSections(*this,{before.data(),formerCount},[&](size_t o,size_t k) {return worth(old,o,k);});
        openSections(old,{after.data(),count},[&](size_t k,size_t o) {return worth(old,o,k);});
        formerCount=old.firstLevel(before);count=firstLevel(after);
        const auto plays=[](const Plan& plan,const auto& list,size_t size) {
            return std::any_of(list.begin(),list.begin()+size,[&](size_t i) {return !plan.nodes[i].bypassed;});};
        if(pair(old,{before.data(),formerCount},{after.data(),count})==0 && plays(old,before,formerCount) && plays(*this,after,count)) {
            for(auto& entry:old.nodes)entry.heard.target=entry.heard.value;
            return false;
        }
        for(const auto& route:old.parallels)if(route.through) {old.nodes[route.index].heard.target=0;old.feedAround(route,1,0);}
        for(const auto& route:parallels) {
            if(kept[route.index]==namplivi::NoNode)continue;
            const auto& former=*old.section(kept[route.index]);
            for(const auto& path:former.lanes) {
                const auto* next=lane(route,old.parameters->ids[path.index]);
                auto& leaving=old.nodes[path.index];
                if(!next) {leaving.present.target=0;old.feedLane(path,1,0);continue;}
                kept[next->index]=static_cast<uint8_t>(path.index);
                if(leaving.bypassed)continue;
                if(nodes[next->index].bypassed) {leaving.heard.target=0;old.feedWithin(path,1,0);}
                else pair(old,path.blocks,next->blocks);
            }
        }
        if(old.inputChannels==2 && inputChannels==1)old.secondInput.target=0;
        return true;
    }
    static void from(namplivi::Fade& fade,double start) noexcept { fade.target=fade.value;fade.value=start; }
    // As this plan replaces `old`, whose ramps have ended: the instances prepared anew take over what
    // rings in the former ones, and what was not heard starts to ramp in; `apart` (depart said false),
    // only what enters the blocks that hold the sound. Audio thread.
    void arrive(Plan& old,bool apart) noexcept {
        std::array<bool,namplivi::MaxPlanNodes> goesOn{};
        for(size_t k=0;k<nodes.size();++k) {
            auto& entry=nodes[k];
            if(parameters->kinds[k]!=0 || entry.bypassed || !entry.node)continue;
            for(size_t o=0;o<old.nodes.size();++o) {
                const auto& former=old.nodes[o];
                if(old.parameters->ids[o]!=parameters->ids[k])continue;
                if(old.parameters->processors[o]==parameters->processors[k] && !former.bypassed && former.node && former.node!=entry.node && goesOnFrom(old,o,k))
                    goesOn[k]=entry.node->processor->takeOver(*former.node->processor);
                break;
            }
        }
        const auto enter=[&](std::span<const size_t> sequence) {
            for(const auto k:sequence) {
                auto& entry=nodes[k];
                if(entry.bypassed)continue;
                if(kept[k]==namplivi::NoNode) {if(!apart)from(entry.heard,0);feedWithin(k,0,1);continue;}
                if(parameters->kinds[k]!=0)continue;
                const auto o=kept[k];auto& former=old.nodes[o];
                if(former.outputChannels==1 && entry.outputChannels==2) {entry.mono.value=1;entry.mono.target=0;}
                if(!goesOn[k] && (former.node!=entry.node || former.ir!=entry.ir || former.output!=entry.output)) {
                    entry.former=&former;entry.formerValues=&old.values.nodes[o];from(entry.crossed,0);
                    if(former.ir!=entry.ir || !entry.ir)feedWithin(k,0,1);
                }
            }
        };
        std::array<size_t,namplivi::MaxPlanNodes> level;
        enter({level.data(),firstLevel(level)});
        for(const auto& route:parallels) {
            if(route.through) {from(nodes[route.index].heard,0);feedAround(route,0,1);}
            if(kept[route.index]==namplivi::NoNode)continue;
            for(const auto& path:route.lanes) {
                auto& entry=nodes[path.index];
                if(kept[path.index]==namplivi::NoNode) {from(entry.present,0);feedLane(path,0,1);continue;}
                // Its section turned off then on before the sound has taken it: the lane never stopped.
                if(auto& former=old.nodes[kept[path.index]].node;former!=entry.node)entry.node->processor->takeOver(*former->processor);
                if(entry.bypassed)continue;
                if(old.nodes[kept[path.index]].bypassed) {from(entry.heard,0);feedWithin(path,0,1);}
                else enter(path.blocks);
            }
        }
        if(inputChannels==2 && old.inputChannels==1)from(secondInput,0);
    }
    // Once no ramp runs: the plan that left is no longer read.
    void settle() noexcept { for(auto& entry:nodes) {entry.former=nullptr;entry.formerValues=nullptr;} }
};
// Held by whoever creates, loads, opens or destroys an ASIO device, whatever its handle: JUCE keeps
// its ASIO devices in one table for the process, unguarded, and a driver may keep state for the
// process too. ReaRoute, loaded on two threads at once, closes invalid handles, reads no channel
// and no error, and its own thread then reads a null pointer (measured). Whoever holds it never
// takes a handle's control lock.
std::mutex asioDrivers;
// The words for the device a configuration names, as its system calls it: an ASIO driver on
// Windows, an audio device on macOS.
#if defined(NAMPLIVI_COREAUDIO) && NAMPLIVI_COREAUDIO
std::string deviceMissing() { return npl::tr("Audio device missing."); }
std::string deviceNotLoaded() { return npl::tr("The audio device could not be loaded."); }
std::string deviceWithoutOutput() { return npl::tr("The device has no output."); }
std::string deviceErrorUnsaid() { return npl::tr("The device failed without saying why."); }
std::string deviceNotReopened() { return npl::tr("The device did not reopen."); }
#else
std::string deviceMissing() { return npl::tr("ASIO driver missing."); }
std::string deviceNotLoaded() { return npl::tr("The ASIO driver could not be loaded."); }
std::string deviceWithoutOutput() { return npl::tr("The driver has no output."); }
std::string deviceErrorUnsaid() { return npl::tr("The driver failed without saying why."); }
std::string deviceNotReopened() { return npl::tr("The driver did not reopen."); }
#endif
struct Engine : juce::AudioIODeviceCallback {
    std::mutex control;
    // deviceFaults counts the device's faults, apart from the engine's own in stats.faults: a
    // device fault silences its buffer only, never latches `muted`.
    std::atomic<uint64_t> wanted{0}, deviceFaults{0};
    std::atomic<bool> muted{true}, suspended{true}, running{false}, closing{false};
    // What the device did by itself (namplivi_device_state): restarts the engine followed, those that
    // changed the chain's block and so dropped the plan, and a device lost with its reason.
    std::atomic<uint64_t> deviceRestarts{0}, deviceReplans{0};
    std::atomic<bool> deviceLost{false};
    std::mutex deviceText;
    std::string deviceReason; // Under deviceText.
    // The engine starts the device itself: the start that follows is not a restart.
    std::atomic<bool> starting{false};
    // JUCE reopened the ASIO driver by itself: namplivi_device_settle reopens it with its own settings.
    bool settle=false; // Under control.
    // The driver's preferred buffer size when the engine last opened it, before any reset: what
    // tells a size changed in its panel. Under control.
    int preferredAtOpen=0;
    std::unique_ptr<juce::AudioIODeviceType> type;
    std::unique_ptr<juce::AudioIODevice> device;
    // The device the input comes from: the open device's own name, unless the system opens an
    // input device apart from the output one (Core Audio). Under control.
    juce::String inputName;
    // The open device as the system has it now, against what it was at the open. Under control.
    std::optional<npl::SetupWatch> setupWatch;
    // Control hands a plan over in `pending`, and the audio thread hands those it is done with back
    // in `retired`, a list through Plan::nextRetired. No audio ownership operations: only raw
    // pointer transfers; destruction on control.
    std::atomic<Plan*> pending{nullptr}, retired{nullptr};
    Plan* active=nullptr;
    // The audio thread's, or control's while no callback runs. arriving: the plan taken, while the
    // active one ramps toward it; leaving: the one it replaced, while the active one's ramps run.
    Plan* arriving=nullptr;
    Plan* leaving=nullptr;
    // The two chains have nothing in common: the whole output goes out, then comes in.
    bool apart=false;
    // The output's own, not the plan's: an offset already removed stays out across a change of chain.
    std::array<namplivi::DcBlocker,2> blockers;
    namplivi::OutputVolume volume{namplivi::ChainSampleRate};
    namplivi::CleanInput cleanInput;
    std::shared_ptr<ParameterMailbox> parameterControl;
    // Held with `control` to change parameterControl, and alone to read it without waiting for a
    // plan being prepared. Never held for longer than the pointer takes.
    std::mutex parameterPointer;
    void setParameterControl(std::shared_ptr<ParameterMailbox> next) {
        std::lock_guard lock(parameterPointer);parameterControl.swap(next);
    }
    // Weak cache also finds the still-active original after cancellation of a
    // replacement. Cache does not keep removed/cancelled DSPs alive by itself.
    std::unordered_map<std::string,std::weak_ptr<NodeRuntime>> nodeCache;
    static std::string cacheKey(const std::string& id,uint64_t start,const std::string& signature) {
        return std::to_string(id.size())+":"+id+std::to_string(start)+":"+signature;
    }
    std::shared_ptr<namplivi::IrMemoryBudget> irBudget=std::make_shared<namplivi::IrMemoryBudget>();
    std::shared_ptr<namplivi::DelayMemoryBudget> delayBudget=std::make_shared<namplivi::DelayMemoryBudget>();
    std::shared_ptr<namplivi::ReverbMemoryBudget> reverbBudget=std::make_shared<namplivi::ReverbMemoryBudget>();
    std::shared_ptr<namplivi::CompressorMemoryBudget> compressorBudget=std::make_shared<namplivi::CompressorMemoryBudget>();
    std::shared_ptr<namplivi::ModulationMemoryBudget> modulationBudget=std::make_shared<namplivi::ModulationMemoryBudget>();
    uint64_t modelLoads=0,planBuilds=0;
    uint64_t starts=0; // The last one given (ParameterMailbox::starts).
    namplivi::NamMeter meter;
    struct MeterControl {
        namplivi::MeterCommand command{};
        namplivi::MeterResult last{};
        std::string nodeId,modelHash;
        double rate=0;
        uint32_t source=0;
        bool frozen=false;
    } meterControl;
    uint64_t nextMeterId=0,configurationRevision=0,planFrames=0,meterPlanPublication=0;
    std::atomic<bool> meterFramesExhausted{false};
    std::array<float,256> meterInput{};
    std::array<bool,256> meterPresent{};
    nam::rt::Seqlock<NampliviTelemetry> telemetry;
    // What namplivi_block_costs gives: written by the audio thread, or by control while no callback runs.
    nam::rt::Seqlock<namplivi::BlockCosts> blockCosts;
    // The blocks of the plans not freed yet, by publication: `ids` is in the plan's order, empty for a
    // section or a lane. Apart from `control`, which a plan being loaded holds: the lock is for control,
    // which writes, and for the readers, never the audio thread.
    struct CostedBlocks { uint64_t publication;std::vector<std::string> ids;std::weak_ptr<const ParameterMailbox> mailbox; };
    std::mutex costedMutex;
    std::vector<CostedBlocks> costed;
    // Control, before the audio thread can take the plan.
    void nameCosts(const std::shared_ptr<ParameterMailbox>& mailbox) {
        auto ids=mailbox->ids;
        for(size_t i=0;i<ids.size();++i)if(mailbox->kinds[i]!=0)ids[i].clear();
        std::lock_guard lock(costedMutex);
        std::erase_if(costed,[](const CostedBlocks& blocks) {const auto owner=blocks.mailbox.lock();return !owner || !owner->plan;});
        costed.push_back({mailbox->meterPublication,std::move(ids),mailbox});
    }
    NampliviTelemetry stats{};
    // What namplivi_levels gives, written by the audio thread. inputClipped is the callback's own.
    namplivi::Level inputLevel,outputLevel;
    namplivi::HeldPeak loadPeak;
    namplivi::Total<double> busySeconds,playedSeconds;
    uint64_t inputClipped=0;
    std::array<float,256> input{}, inputRight{}, output{},outputRight{};
    // The machine's settings, kept whatever opens or stops (namplivi_sound_settings). Control only.
    namplivi::SoundSettings sound;
    // The input channels of the plans compiled from now on (namplivi_input_channels). Control only.
    uint32_t inputChannels=1;
    int cursor=0, block=128, effective=128, inChannel=0, outLeft=0, outRight=1;
    // rate is the chain's, always ChainSampleRate; deviceRate is the device's (or the bench's).
    double rate=namplivi::ChainSampleRate, deviceRate=namplivi::ChainSampleRate, fade=0, outputGain=0;
    namplivi::RateBoundary boundary;
    std::array<double,namplivi::BoundaryMaximumFrames> boundaryInput{},boundaryInputRight{},boundaryLeft{},boundaryRight{};
    bool inputPresent=false;
    bool offline=false,offlineScheduled=false;
    // Hosted by the plugin: the host drives time, a failed plan leaves the playing one sounding,
    // and a new plan replaces one the audio thread has not taken yet.
    bool hosted=false;
    // The host's tempo, which a synced delay follows; 0 when it gives none, as a device never does.
    std::atomic<double> hostTempo{0};
    // What the host's side adds to the sound around the chain, in dB (namplivi_host_raise).
    std::atomic<double> hostRaise{0};
    // The playing chain's tail in seconds, 0 without a chain (namplivi_tail_seconds). Control sets it
    // as it publishes a plan or its values, before the audio thread can take them; the audio thread
    // sets it again as it takes them, or when the tempo or the host's raise changes.
    std::atomic<double> tail{0};
    static_assert(std::atomic<double>::is_always_lock_free);
    double tailTempo=0,tailRaise=0;uint64_t tailSequence=0; // Those of the audio thread's last reading.
    // The open device is an ASIO driver's.
    bool asio=false;
    // A separate output: the input device's callback runs the chain and pushes its output into
    // `fifo`; the output endpoint's own thread pulls from it, steering its ratio by the fill. The
    // input device's own outputs stay silent. Set and reset by control while no callback runs.
    struct Separate {
        namplivi::DriftFifo fifo;
        // Null for the tests' simulated endpoint, which a test drives itself.
        std::unique_ptr<namplivi::WasapiOutput> device;
        std::string name,format;
        double rate=namplivi::ChainSampleRate;
        // The frames the endpoint usually asks for at once, and the delay it adds, at its rate.
        uint32_t frames=480,endpointLatency=0;
        // That delay in the input device's frames, set with the input device's rate.
        uint32_t endpointLatencyInInputFrames=0;
    };
    std::unique_ptr<Separate> separate;
    // namplivi_device_state reads `separate` under this lock, which control takes to set or reset it.
    std::mutex separateMutex;
    std::array<float,namplivi::MaximumDeviceFrames> separateLeft{},separateRight{};
    // The tuner, and per device frame the output's gain and the tuner's tone.
    namplivi::tuner::Tuner tuner;
    std::array<float,namplivi::MaximumDeviceFrames> gainTrace{},toneBuffer{};
    namplivi::TestSound testSound;
    // Raised by the emergency mute: the separate output drops what its endpoint queued.
    namplivi::OutputWake outputWake;
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
    void (*tap)(void*,const float*,float*,float*,int)=nullptr;
    void* tapContext=nullptr;
    void (*listing)(void*)=nullptr;
    void* listingContext=nullptr;
#endif
    ~Engine() { stop(); }
    void reclaim() {
        for(auto* plan=retired.exchange(nullptr,std::memory_order_acq_rel);plan;)delete std::exchange(plan,plan->nextRetired);
        std::erase_if(nodeCache,[](const auto& item) { return item.second.expired(); });
    }
    // Every plan freed. Control, while no callback runs.
    void dropPlans() {
        for(auto** plan:{&active,&arriving,&leaving})delete std::exchange(*plan,nullptr);
        delete pending.exchange(nullptr,std::memory_order_acq_rel);apart=false;tail=0;
        blockCosts.store({});
        reclaim();
    }
    // Audio thread. Its only writer: an exchange can fail only against control emptying the list.
    void retire(Plan* plan) noexcept {
        plan->nextRetired=retired.load(std::memory_order_relaxed);
        while(!retired.compare_exchange_weak(plan->nextRetired,plan,std::memory_order_acq_rel,std::memory_order_relaxed)) {}
    }
    uint64_t meterView() {
        auto status=meter.status();
        if(namplivi::NamMeter::active(status)) {
            if(meterControl.command.revision!=wanted.load())meter.cancelCurrent(namplivi::MeterReason::StructureChanged);
            else if(!offline && !running.load())meter.cancelCurrent(namplivi::MeterReason::Stopped);
            status=meter.status();
        }
        if(!meterControl.frozen) {
            namplivi::MeterResult copy{};
            if(meter.read(copy) && copy.id==meterControl.command.id)meterControl.last=copy;
            status=meter.status();
            if(namplivi::NamMeter::state(status)==namplivi::MeterState::Completed && meterControl.last.frames!=meterControl.command.target)
                throw Failure(npl::tr("The measurement is not ready yet."),NAMPLIVI_BUSY);
            if(namplivi::NamMeter::id(status) && !namplivi::NamMeter::active(status))meterControl.frozen=true;
        }
        return status;
    }
    void stop(namplivi::MeterReason reason=namplivi::MeterReason::Stopped) {
        meter.cancelCurrent(reason);
        muted=true; running=false;tail=0;
        if(device) { std::lock_guard drivers(asioDrivers);device->stop(); device->close(); device.reset(); }
        setupWatch.reset();
        dropSeparate();
        meterView(); // Audio joined: retain the same-ID terminal snapshot before retiring plans.
        type.reset(); // No more callbacks: active and both slots belong to control.
        dropPlans();
        setParameterControl(nullptr);nodeCache.clear();
        input.fill(0); inputRight.fill(0); output.fill(0);outputRight.fill(0);cursor=0; fade=0; for(auto& blocker:blockers)blocker.clear(); offline=false;offlineScheduled=false;hosted=false;
        stats.running=0; stats.muted=1; stats.leaving=0; telemetry.store(stats);
        deviceLost=false;settle=false;inputName={};
    }
    void configure(double r, int b, int actual) {
        require(std::isfinite(r) && r>=8000 && r<=192000 && b>=32 && b<=256,npl::tr("The sample rate must be between 8 and 192 kHz, and the sound processed 32 to 256 samples at a time."));
        require(configurationRevision!=UINT64_MAX,npl::tr("The engine has no configuration number left."));
        boundary.prepare(r,static_cast<uint32_t>(b));
        tuner.prepare(r);testSound.prepare(r);
        ++configurationRevision;planFrames=0;meterFramesExhausted=false;
        deviceRate=r; block=b; effective=actual; cursor=0; fade=0; for(auto& blocker:blockers)blocker.clear(); outputGain=0;suspended=true; input.fill(0);inputRight.fill(0);output.fill(0);outputRight.fill(0);cleanInput.clear();
        const auto faults=stats.faults, overloads=stats.overloads, rtAllocations=stats.rtAllocations;
        stats={}; stats.faults=faults;stats.overloads=overloads;stats.rtAllocations=rtAllocations;
        stats.size=sizeof(stats);stats.abi=1;stats.sampleRate=deviceRate;
        stats.effectiveFrames=actual;stats.blockFrames=b;stats.adapterLatency=b;stats.muted=1;
        telemetry.store(stats);
    }
    // Between two blocks: one plan gives way to the next, its ramps first, then those of the next.
    void advancePlans() noexcept {
        if(leaving && !active->moving()) {active->settle();retire(std::exchange(leaving,nullptr));}
        if(!arriving && active && active->moving())return;
        if(!arriving) {
            arriving=pending.exchange(nullptr,std::memory_order_acq_rel);
            if(!arriving)return;
            // Hosted, a plan given is the chain to play until another is given, whatever is being prepared.
            if((!hosted && arriving->revision!=wanted.load()) || closing.load()) {retire(std::exchange(arriving,nullptr));return;}
            apart=active && !arriving->depart(*active);
        }
        if(active && ((apart && fade>0) || active->moving()))return;
        if(active)arriving->arrive(*active,apart);
        else fade=0; // The first plan comes in from silence.
        leaving=std::exchange(active,std::exchange(arriving,nullptr));
        apart=false;stats.appliedRevision=active->revision;tailSequence=0;
        if(leaving && !active->moving()) {active->settle();retire(std::exchange(leaving,nullptr));}
    }
    // Where the output is cut: the application talks to the sound card itself; a host is behind the
    // plugin, where turning the track down must give the sound back intact. The largest `float`, for
    // a host: a sum beyond it would reach it infinite.
    double ceiling() const noexcept { return hosted ? std::numeric_limits<float>::max() : namplivi::OutputCeiling; }
    void renderBlock() noexcept {
        advancePlans();
        bool ok=true;
        if(active) {active->tempo=hostTempo.load(std::memory_order_relaxed);active->clean=&cleanInput;}
        // While its ramps run the chain may pass through its dry input, louder than what plays before
        // and after: no peak nor clipping is the chain's own then.
        const bool unread=active && (active->moving() || (tuner.on() && tuner.heardUnder()!=namplivi::tuner::Under::Chain));
        if(active) ok=active->process(input.data(),inputRight.data(),output.data(),outputRight.data(),block,leaving ? nullptr : &meter,configurationRevision,planFrames,meterInput.data(),meterPresent.data(),blockers,volume,fade==0,
            unread ? nullptr : &outputLevel,ceiling());
        else {output.fill(0);outputRight.fill(0);}
        if(active) {
            active->costs.finish(active->nodes.size(),block/rate);
            blockCosts.store(active->costs.read(active->parameters->meterPublication));
        }
        if(const double raise=hostRaise.load(std::memory_order_relaxed);
            active && (active->values.sequence!=tailSequence || active->tempo!=tailTempo || raise!=tailRaise)) {
            tailSequence=active->values.sequence;tailTempo=active->tempo;tailRaise=raise;
            tail.store(active->tailSeconds(active->values,tailTempo,raise),std::memory_order_relaxed);
        }
        if(planFrames>UINT64_MAX-static_cast<uint64_t>(block)) {meterFramesExhausted=true;meter.cancelCurrent(namplivi::MeterReason::FrameCounterOverflow);}
        else planFrames+=block;
        meter.finish(ok);
        if (!ok) { ++stats.faults; latchMute(); }
        const bool fadeOut=apart && arriving;
        const double step=1/(rate*namplivi::RampSeconds);
        for(int i=0;i<block;++i) {
            fade=std::clamp(fade+(fadeOut ? -step : step),0.0,1.0);
            output[i]*=static_cast<float>(fade);
            outputRight[i]*=static_cast<float>(fade);
        }
        ++stats.renderedBlocks;
    }
    // The block adapter, at the chain's rate: one sample in, the sample `block` frames older out.
    static void chainSide(void* context,const double* in,const double* inRight,double* left,double* right,uint32_t frames) noexcept {
        auto& e=*static_cast<Engine*>(context);
        for(uint32_t i=0;i<frames;++i) {
            const float sample=static_cast<float>(in[i]);
            e.meterInput[e.cursor]=sample;e.meterPresent[e.cursor]=e.inputPresent;
            left[i]=e.output[e.cursor];right[i]=e.outputRight[e.cursor];
            e.input[e.cursor]=sample;e.inputRight[e.cursor]=static_cast<float>(inRight[i]);
            if(++e.cursor==e.block) { e.cursor=0;e.renderBlock(); }
        }
    }
    // Device side of the boundary. The emergency mute and the ramps act here, after the boundary,
    // so that a mute is never delayed by it.
    void processThroughBoundary(const float* in,const float* inRight,float* out,int frames,float* right,bool fold,double& peakIn,double& peakOut) noexcept {
        for(int i=0;i<frames;++i) {
            const float sample=inputSample(in,i,peakIn),second=inRight ? inputSample(inRight,i,peakIn) : sample;
            noteInput(sample,second);
            boundaryInput[i]=sample;boundaryInputRight[i]=second;
        }
        inputPresent=in!=nullptr;
        if(!boundary.process(boundaryInput.data(),boundaryInputRight.data(),boundaryLeft.data(),boundaryRight.data(),static_cast<uint32_t>(frames),chainSide,this)) {
            std::fill_n(boundaryLeft.data(),frames,0.0);std::fill_n(boundaryRight.data(),frames,0.0);++stats.faults;latchMute();
        }
        for(int i=0;i<frames;++i) {
            if(muted.load(std::memory_order_relaxed)) outputGain=0;
            else outputGain=std::clamp(outputGain+(suspended.load(std::memory_order_relaxed) ? -1.0 : 1.0)/(deviceRate*namplivi::RampSeconds),0.0,1.0);
            gainTrace[i]=static_cast<float>(outputGain);
            const float y=static_cast<float>(boundaryLeft[i])*static_cast<float>(outputGain);
            const float r=static_cast<float>(boundaryRight[i])*static_cast<float>(outputGain);
            out[i]=fold ? (y+r)*.5f : y;if(right)right[i]=r;
            peakOut=std::max({peakOut,std::abs(double(y)),std::abs(double(r))});
        }
    }
    // The tuner's tone over the chain's output, or over the dry input or alone in its place, with
    // the output's gain: the emergency mute and the ramps hold it as they hold the chain. The sum is
    // held under the chain's own ceiling, uncounted: the levels are the chain's, and a tone over a
    // chain already at its ceiling would otherwise go past full scale. A host gets it whole, as the
    // chain.
    void applyTuner(const float* in,float* out,float* right,int frames,double& peakOut) noexcept {
        if(frames<=0 || frames>namplivi::MaximumDeviceFrames)return;
        tuner.render(in,toneBuffer.data(),frames);
        const auto under=tuner.heardUnder();
        const bool overChain=under==namplivi::tuner::Under::Chain,overInput=under==namplivi::tuner::Under::DryInput;
        const float highest=static_cast<float>(ceiling());
        for(int i=0;i<frames;++i) {
            const float g=gainTrace[i],tone=toneBuffer[i]*g;
            float dry=in && overInput ? in[i] : 0.f;
            if(!std::isfinite(dry))dry=0;
            const float left=std::clamp(overChain ? out[i]+tone : dry*g+tone,-highest,highest);
            out[i]=left;
            if(right)right[i]=overChain ? std::clamp(right[i]+tone,-highest,highest) : left;
            peakOut=std::max({peakOut,std::abs(double(left)),right ? std::abs(double(right[i])) : 0.0});
        }
    }
    // The test sound over what plays, with the output's gain, as the tuner's tone; alone, in place of
    // what plays, at its own level. `fold`: both sides are one output.
    void applyTestSound(float* out,float* right,int frames,bool fold,double& peakOut) noexcept {
        if(frames<=0 || frames>namplivi::MaximumDeviceFrames)return;
        if(muted.load(std::memory_order_relaxed)) {testSound.drop();return;}
        const bool alone=testSound.lone();
        for(int i=0;i<frames;++i) {
            float left,other;testSound.next(left,other);
            const float gain=alone ? 1.f : gainTrace[i];
            if(alone) {out[i]=0;if(right)right[i]=0;}
            out[i]+=(fold ? left+other : left)*gain;if(right)right[i]+=other*gain;
            peakOut=std::max({peakOut,std::abs(double(out[i])),right ? std::abs(double(right[i])) : 0.0});
        }
    }
    // The engine's own mute, latched by a fault: the output is cut at once, and a separate output
    // drops what its endpoint already queued.
    void latchMute() noexcept { muted=true;outputWake.raise(); }
    // One input sample, a non-finite one silenced and counted as a fault. It latches the mute
    // only for a device: in a host, where nothing could lift it, the sound goes on.
    float inputSample(const float* in,int i,double& peak) noexcept {
        float sample=in ? in[i] : 0;
        if(!std::isfinite(sample)) { sample=0; ++stats.faults; if(!hosted)latchMute(); }
        peak=std::max(peak,std::abs(double(sample)));
        return sample;
    }
    void noteInput(float left,float right) noexcept {
        inputClipped+=std::max(std::abs(left),std::abs(right))>=namplivi::ConverterFullScale;
    }
    // `inRight`, when given, is the second input channel, which only a plan of two input channels
    // hears; without it, the second channel is the first.
    void process(const float* in, float* out, int frames,float* right=nullptr,bool fold=false,const float* inRight=nullptr) noexcept {
        const auto start=std::chrono::steady_clock::now();
        const auto floatMode=enterAudioFloatMode();
        {
            namplivi::AllocationScope allocations;
            double peakIn=0,peakOut=0;inputClipped=0;
            if(boundary.active()) processThroughBoundary(in,inRight,out,frames,right,fold,peakIn,peakOut);
            else for(int i=0;i<frames;++i) { // At the chain's rate the adapter takes device samples as they come.
                meterInput[cursor]=in ? in[i] : 0;meterPresent[cursor]=in!=nullptr;
                const float sample=inputSample(in,i,peakIn),second=inRight ? inputSample(inRight,i,peakIn) : sample;
                noteInput(sample,second);
                if(muted.load(std::memory_order_relaxed)) outputGain=0;
                else outputGain=std::clamp(outputGain+(suspended.load(std::memory_order_relaxed) ? -1.0 : 1.0)/(deviceRate*namplivi::RampSeconds),0.0,1.0);
                if(i<namplivi::MaximumDeviceFrames)gainTrace[i]=static_cast<float>(outputGain);
                const float y=output[cursor]*static_cast<float>(outputGain);
                const float r=outputRight[cursor]*static_cast<float>(outputGain);
                out[i]=fold ? (y+r)*.5f : y;if(right)right[i]=r;
                peakOut=std::max({peakOut,std::abs(double(y)),std::abs(double(r))});
                input[cursor]=sample;inputRight[cursor]=second;
                if(++cursor==block) { cursor=0;renderBlock(); }
            }
            if(tuner.on())applyTuner(in,out,right,frames,peakOut);
            if(testSound.on())applyTestSound(out,right,frames,fold,peakOut);
            stats.inputPeak=peakIn;stats.outputPeak=peakOut;
            inputLevel.note(peakIn,inputClipped);
            if(namplivi::allocations || namplivi::deallocations) { stats.rtAllocations+=namplivi::allocations+namplivi::deallocations; latchMute(); }
        }
        ++stats.callbacks;
        const double busy=std::chrono::duration<double>(std::chrono::steady_clock::now()-start).count(),period=frames/deviceRate;
        stats.cpuLast=busy/period;
        loadPeak.raise(stats.cpuLast);busySeconds.add(busy);playedSeconds.add(period);
        stats.cpuMax=std::max(stats.cpuMax,stats.cpuLast);
        if(stats.cpuLast>1) ++stats.overloads;
        stats.running=running;stats.muted=muted;stats.leaving=leaving!=nullptr; telemetry.store(stats);
        leaveAudioFloatMode(floatMode);
    }
    void audioDeviceIOCallbackWithContext(const float* const* ins,int ni,float* const* outs,int no,int frames,
                                          const juce::AudioIODeviceCallbackContext&) override {
        if(separate) {separateCallback(ins,ni,outs,no,frames);return;}
        // Compact active-channel arrays, not physical indices (device_channels.h).
        if(!running) {
            for(int c=0;c<no;++c) if(outs[c]) std::fill(outs[c],outs[c]+std::max(0,frames),0);
            return;
        }
        if(frames<=0 || frames>namplivi::MaximumDeviceFrames || no<=0 || outLeft>=no || !outs[outLeft]) {
            for(int c=0;c<no;++c) if(outs[c]) std::fill(outs[c],outs[c]+std::max(0,frames),0);
            deviceFault();return;
        }
        for(int c=0;c<no;++c) if(outs[c] && c!=outLeft) std::fill(outs[c],outs[c]+frames,0);
        const float* src=inChannel<ni ? ins[inChannel] : nullptr;
        if(outRight>=no || !outs[outRight]) {std::fill_n(outs[outLeft],frames,0);deviceFault();return;}
        process(src,outs[outLeft],frames,outRight!=outLeft ? outs[outRight] : nullptr,outRight==outLeft);
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
        if(tap)tap(tapContext,src,outs[outLeft],outRight!=outLeft ? outs[outRight] : nullptr,frames);
#endif
    }
    // The input device's callback with a separate output: its own outputs silent, the chain's
    // output into the buffer the output endpoint pulls from.
    void separateCallback(const float* const* ins,int ni,float* const* outs,int no,int frames) noexcept {
        for(int c=0;c<no;++c) if(outs[c]) std::fill(outs[c],outs[c]+std::max(0,frames),0);
        if(!running) {separate->fifo.pause();return;}
        if(frames<=0 || frames>namplivi::MaximumDeviceFrames) {deviceFault();return;}
        const float* src=inChannel<ni ? ins[inChannel] : nullptr;
        // The target grows after an underrun: the latency announced follows it.
        stats.outputLatency=separate->fifo.targetFill()+separate->endpointLatencyInInputFrames;
        process(src,separateLeft.data(),frames,separateRight.data(),false);
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
        if(tap)tap(tapContext,src,separateLeft.data(),separateRight.data(),frames);
#endif
        separate->fifo.push(separateLeft.data(),separateRight.data(),static_cast<uint32_t>(frames));
    }
    // The delay after the chain, in the input device's frames: the device's own output latency,
    // or, with a separate output, the buffer's target and the endpoint's own delay.
    uint32_t outputLatency(juce::AudioIODevice& d,double r,int actual) {
        if(!separate)return static_cast<uint32_t>(std::max(0,d.getOutputLatencyInSamples()));
        const auto target=namplivi::DriftFifo::initialTarget(r,separate->rate,static_cast<uint32_t>(actual),separate->frames);
        separate->endpointLatencyInInputFrames=static_cast<uint32_t>(std::lround(separate->endpointLatency*r/separate->rate));
        return target+separate->endpointLatencyInInputFrames;
    }
    // Control, no callback running on either side once the input device stopped.
    void dropSeparate() {
        std::unique_ptr<Separate> dropped;
        {std::lock_guard lock(separateMutex);dropped=std::move(separate);}
        dropped.reset(); // The endpoint's thread joins before its buffer goes.
    }
    // A buffer the device gave wrong: silent, and the sound comes back by the ordinary ramp.
    void deviceFault() noexcept {
        ++deviceFaults;outputGain=0;meter.cancelCurrent(namplivi::MeterReason::DeviceFault);
    }
    // JUCE calls back with no audio callback running: from stop() on, until start() returns.
    void audioDeviceAboutToStart(juce::AudioIODevice* d) override {
        if(starting.load())return; // The engine's own start, already configured.
        std::lock_guard lock(control);
        // JUCE reopens an ASIO driver that asked for a reset with the buffer size it had before
        // (measured: FlexASIO's new size not taken) and asks it for the old rate again: the engine
        // plays nothing until namplivi_device_settle reopens it with the settings the driver has now.
        if(asio && d->isOpen()) {settle=true;running=false;return;}
        try { follow(*d); }
        catch(const std::exception& failure) { running=false;lose(failure.what()); }
        catch(...) { running=false;lose(npl::tr("Unknown engine error.")); }
    }
    void audioDeviceStopped() override {
        if(separate)separate->fifo.pause();
        if(running.exchange(false))lose(npl::tr("The device stopped."));
    }
    void audioDeviceError(const juce::String& text) override {
        running=false;lose(text.isEmpty() ? deviceErrorUnsaid() : text.toStdString());
    }
    // The device stopped or failed by itself: the engine plays no more until it starts again.
    void lose(std::string reason) {
        {std::lock_guard lock(deviceText);deviceReason=std::move(reason);}
        deviceLost=true;meter.cancelCurrent(namplivi::MeterReason::Stopped);
    }
    // The device started again by itself (JUCE reopening a driver that asked for a reset) or was
    // reopened by the engine: the engine takes its rate and period and goes
    // on. Only a new chain block drops the plan, prepared for the old one; otherwise the sound
    // comes back by the ordinary ramp, the emergency mute and a suspension kept. Control held, no
    // audio callback running.
    void follow(juce::AudioIODevice& d) {
        const double r=d.getCurrentSampleRate();const int actual=d.getCurrentBufferSizeSamples();
        if(!d.isOpen() || !std::isfinite(r) || r<8000 || r>192000 || actual<=0 || actual>namplivi::MaximumDeviceFrames) {
            running=false;
            const auto failure=d.getLastError();
            lose(failure.isNotEmpty() ? failure.toStdString() : deviceNotReopened());
            return;
        }
        const int chainBlock=namplivi::blockFrames(actual);
        const bool replan=chainBlock!=block;
        if(replan) {
            ++wanted;meter.cancelCurrent(namplivi::MeterReason::DeviceChanged);
            dropPlans();
            setParameterControl(nullptr);nodeCache.clear();
        }
        const bool wasSuspended=suspended.load();
        configure(r,chainBlock,actual);
        if(!replan)suspended=wasSuspended;
        if(separate)separate->fifo.sourceChanged(r,static_cast<uint32_t>(actual));
        stats.inputLatency=d.getInputLatencyInSamples();stats.outputLatency=outputLatency(d,r,actual);
        stats.running=1;telemetry.store(stats);
        deviceLost=false;running=true;
        if(replan)++deviceReplans;
        ++deviceRestarts;
    }
};
std::mutex enginesMutex;
std::unordered_map<uint64_t,std::shared_ptr<Engine>> engines;
uint64_t nextHandle=1;
std::shared_ptr<Engine> get(uint64_t h) {
    std::lock_guard lock(enginesMutex);auto it=engines.find(h);
    require(it!=engines.end(),npl::tr("This engine is no longer open."));return it->second;
}
// Scanning reads the system's list only: no ASIO driver is loaded before a device is created.
std::unique_ptr<juce::AudioIODeviceType> makeType() {
    std::unique_ptr<juce::AudioIODeviceType> type(npl::makeAsioType());
    require(bool(type),npl::tr("ASIO unavailable in this engine."));
    type->scanForDevices();return type;
}
Json names(const juce::StringArray& values) {
    Json list=Json::array();for(const auto& value:values)list.push_back(value.toStdString());return list;
}
// JUCE's ASIO device reads its buffer sizes as it loads its driver, and has none when the load failed.
bool loaded(juce::AudioIODevice& device) { return !device.getAvailableBufferSizes().isEmpty(); }
// Empty once the device's driver is loaded with an output, otherwise why not. JUCE keeps no error
// from the load it makes as it creates the device: a second try gives the driver's words. A driver
// may load with no channel and no error, which nothing could play through.
juce::String load(juce::AudioIODevice& device) {
    if(!loaded(device)) {
        auto failure=device.open({},{},0,0);device.close();
        if(failure.isNotEmpty())return failure;
        if(!loaded(device))return deviceNotLoaded();
    }
    if(device.getOutputChannelNames().isEmpty())return deviceWithoutOutput();
    return {};
}
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
std::optional<bool> testResetPending(juce::AudioIODevice& device);
#endif
// A reset the driver asked for, that JUCE has not carried out yet.
bool resetPending(juce::AudioIODevice& device) {
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
    if(const auto pending=testResetPending(device))return *pending;
#endif
    return npl::asioResetPending(device);
}
// The open ASIO driver again, with the rate and size it has now and the same channels: what a
// change in its own panel asks for. JUCE's own reopening, after a reset the driver asks for, asks
// the driver for the old rate again; destroying the device cancels it. Control held.
// The buffer size stays the one that played unless the driver's preferred size changed, the
// change a panel makes, or the driver no longer takes it: an ASIO driver keeps no current size, the
// host chooses it.
void reopen(Engine& e) {
    const auto name=e.device->getName();
    const auto ins=e.device->getActiveInputChannels(),outs=e.device->getActiveOutputChannels();
    const int played=e.effective,preferred=e.preferredAtOpen;
    std::lock_guard drivers(asioDrivers);
    e.running=false;e.device->stop();e.device->close();e.device.reset();e.setupWatch.reset();
    e.device.reset(e.type->createDevice(name,e.inputName.isEmpty() ? name : e.inputName));
    if(!e.device) {e.lose(npl::tr("The audio device could not be opened."));return;}
    if(const auto failure=load(*e.device);failure.isNotEmpty()) {e.lose(failure.toStdString());return;}
    const int now=e.device->getDefaultBufferSize();
    const int frames=now!=preferred || !e.device->getAvailableBufferSizes().contains(played) ? now : played;
    const auto failure=e.device->open(ins,outs,e.device->getCurrentSampleRate(),frames);
    if(failure.isNotEmpty()) {e.lose(failure.toStdString());return;}
    e.setupWatch.emplace(name,e.inputName.isEmpty() ? name : e.inputName);
    e.preferredAtOpen=e.device->getDefaultBufferSize();
    e.follow(*e.device);
    if(!e.running)return;
    e.starting=true;e.device->start(&e);e.starting=false;
}
// The device opened, the engine set for its rate and period, with the driver's latencies published
// before its first buffer, then started. Control held.
void play(Engine& e) {
    const int actual=e.device->getCurrentBufferSizeSamples();require(actual>0 && actual<=namplivi::MaximumDeviceFrames,npl::tr("The audio device uses a buffer that is too large."));
    e.configure(e.device->getCurrentSampleRate(),namplivi::blockFrames(actual),actual);
    e.stats.inputLatency=e.device->getInputLatencyInSamples();
    e.stats.outputLatency=e.outputLatency(*e.device,e.device->getCurrentSampleRate(),actual);
    e.telemetry.store(e.stats);
    e.running=true;e.starting=true;e.device->start(&e);e.starting=false;
    // The output endpoint starts once the input device plays: it waits for the buffer to reach its
    // target, in silence.
    if(e.separate && e.separate->device)e.separate->device->start(e.separate->fifo,e.muted,e.outputWake);
}
// The WASAPI endpoint `name` as the separate output, opened in shared mode, and its buffer
// prepared for the open input device. Control held, the input device not started.
void openSeparate(Engine& e,const std::string& name) {
    const double rate=e.device->getCurrentSampleRate();const int actual=e.device->getCurrentBufferSizeSamples();
    require(actual>0 && actual<=namplivi::MaximumDeviceFrames,npl::tr("The audio device uses a buffer that is too large."));
    auto separate=std::make_unique<Engine::Separate>();
    separate->device=std::make_unique<namplivi::WasapiOutput>(name);
    separate->name=name;separate->format=separate->device->format();
    separate->rate=separate->device->rate();separate->frames=separate->device->frames();
    separate->endpointLatency=separate->device->latency();
    separate->fifo.prepare(rate,separate->rate,static_cast<uint32_t>(actual),separate->frames);
    std::lock_guard lock(e.separateMutex);e.separate=std::move(separate);
}
// What the dialog offers of one ASIO driver, read from a device of it.
Json asioDriver(const juce::String& name,juce::AudioIODevice* device,const juce::String& failure) {
    Json driver{{"name",name.toStdString()},{"inputs",Json::array()},{"outputs",Json::array()},{"sampleRates",Json::array()},
        {"bufferSizes",Json::array()},{"currentRate",0.0},{"preferredFrames",0},{"error",failure.toStdString()}};
    if(device==nullptr || failure.isNotEmpty())return driver;
    driver["inputs"]=names(device->getInputChannelNames());driver["outputs"]=names(device->getOutputChannelNames());
    for(auto rate:device->getAvailableSampleRates())driver["sampleRates"].push_back(rate);
    for(auto size:device->getAvailableBufferSizes())driver["bufferSizes"].push_back(size);
    driver["currentRate"]=device->getCurrentSampleRate();driver["preferredFrames"]=device->getDefaultBufferSize();
    return driver;
}
void checkRevision(Engine& e,uint64_t rev) {
    if(e.closing || e.wanted!=rev) throw Failure(npl::tr("Loading canceled."),NAMPLIVI_CANCELLED);
}
bool containsSlimmable(const Json& value) {
    if(value.is_object()) {
        for(auto it=value.begin();it!=value.end();++it) {
            if(it.key()=="slimmable" && !it.value().is_null()) return true;
            if(it.key()=="architecture" && it.value().is_string() && it.value().get<std::string>().find("Slimmable")!=std::string::npos) return true;
            if(containsSlimmable(it.value())) return true;
        }
    } else if(value.is_array()) for(const auto& child:value) if(containsSlimmable(child)) return true;
    return false;
}
// A slimmable container packs several sizes of one model and swaps them inside
// process. The engine never swaps live: one size is taken, the one the plan
// names or, when it names none, the last of the container, then validated and
// probed like any ordinary model.
Json selectSubmodel(Json document,const Json& asset) {
    const Json requested=asset.value("submodel",Json());
    if(!(document.is_object() && document.value("architecture",std::string())=="SlimmableContainer")) {
        require(requested.is_null(),npl::tr("This NAM model has only one size."));
        return document;
    }
    require(document.contains("config") && document["config"].is_object() && document["config"].contains("submodels"),
        npl::tr("NAM model refused: its sizes are missing."));
    auto& submodels=document["config"]["submodels"];
    require(submodels.is_array() && !submodels.empty() && submodels.size()<=16,npl::tr("NAM model refused: it has no size, or more than 16."));
    size_t index=submodels.size()-1;
    if(!requested.is_null()) {
        require(requested.is_number_integer(),npl::tr("The chosen size of this NAM model cannot be read."));
        const auto value=requested.get<int64_t>();
        require(value>=0 && static_cast<uint64_t>(value)<submodels.size(),npl::tr("This NAM model does not have the chosen size."));
        index=static_cast<size_t>(value);
    }
    auto& entry=submodels[index];
    require(entry.is_object() && entry.contains("model") && entry["model"].is_object(),npl::tr("The chosen size of this NAM model cannot be read."));
    Json child=std::move(entry["model"]);
    require(child.value("architecture",std::string())!="SlimmableContainer",npl::tr("NAM model refused: one of its sizes contains other sizes."));
    if(!child.contains("sample_rate") || child["sample_rate"].is_null()) {
        if(document.contains("sample_rate"))child["sample_rate"]=std::move(document["sample_rate"]);
    }
    // The container declares once what every size shares; the chosen size wins on
    // what it declares itself, starting with its loudness, which differs by size.
    if(document.contains("metadata") && document["metadata"].is_object()) {
        if(child.contains("metadata") && child["metadata"].is_object()) {
            Json metadata=std::move(document["metadata"]);
            for(auto it=child["metadata"].begin();it!=child["metadata"].end();++it)metadata[it.key()]=std::move(it.value());
            child["metadata"]=std::move(metadata);
        } else if(!child.contains("metadata") || child["metadata"].is_null())child["metadata"]=std::move(document["metadata"]);
    }
    return child;
}
// The files a plan came with; a null pointer to them: the plan's assets are read at their paths.
using GivenFiles=std::span<const NampliviFile>;
const NampliviFile* givenFile(GivenFiles files,const std::string& hash) {
    const auto found=std::find_if(files.begin(),files.end(),[&](const auto& file) {
        return file.sha256 && file.bytes && juce::String(file.sha256).equalsIgnoreCase(juce::String(hash));});
    return found==files.end() ? nullptr : &*found;
}
// The NAM file of a plan's asset: read, checked against its hash, its size chosen, its contents
// validated.
struct ModelFile {Json json;std::string hash;uint64_t bytes=0;};
// `admit` is given the file's size before the file is read.
template<class Admit> ModelFile readModel(const Json& asset,const GivenFiles* files,Admit admit) {
    auto admitSize=[&](int64_t size) {
        require(size>0 && size<=128*1024*1024,npl::tr("The NAM file is empty or larger than 128 MB."));admit(static_cast<uint64_t>(size));
    };
    std::string read;std::string_view bytes;
    if(files) {
        const auto hash=asset.at("sha256").get<std::string>();const auto* file=givenFile(*files,hash);
        require(file!=nullptr,npl::tr("NAM model not found: {0}"),{hash});
        admitSize(static_cast<int64_t>(file->size));
        bytes={static_cast<const char*>(file->bytes),static_cast<size_t>(file->size)};
    } else {
        const auto pathText=asset.at("path").get<std::string>();
        const auto path=std::filesystem::path(std::u8string(reinterpret_cast<const char8_t*>(pathText.data()),pathText.size()));
        std::ifstream file(path,std::ios::binary|std::ios::ate);
        require(bool(file),npl::tr("NAM model not found: {0}"),{pathText});
        const auto size=static_cast<int64_t>(file.tellg());admitSize(size);
        read.resize(static_cast<size_t>(size));file.seekg(0);file.read(read.data(),size);
        require(bool(file),npl::tr("The NAM file could not be read to the end."));
        bytes=read;
    }
    ModelFile model;model.bytes=bytes.size();
    model.hash=juce::SHA256(bytes.data(),bytes.size()).toHexString().toStdString();
    require(juce::String(model.hash).equalsIgnoreCase(juce::String(asset.at("sha256").get<std::string>())),npl::tr("The NAM file has changed. Select it again."));
    auto& json=model.json;
    json=Json::parse(bytes,[](int depth,Json::parse_event_t,Json&) { if(depth>64) throw Failure(npl::tr("NAM model refused: its file is nested too deeply."));return true; });
    json=selectSubmodel(std::move(json),asset);
    require(!containsSlimmable(json),npl::tr("NAM model refused: Namplivi cannot play this Slimmable type."));
    namplivi::validateModel(json);
    // Validate metadata before get_dsp (including null versus malformed values).
    // The published calibration is read from the actual musical instance.
    if(json.contains("metadata") && !json["metadata"].is_null()) {
        const auto& metadata=json["metadata"];require(metadata.is_object(),npl::tr("The metadata in this NAM file cannot be read."));
        for(const auto* key:{"loudness","input_level_dbu","output_level_dbu"})if(metadata.contains(key) && !metadata[key].is_null())
            require(metadata[key].is_number() && std::isfinite(metadata[key].get<double>()),npl::tr("NAM model refused: one of the levels in its file is not a number."));
    }
    return model;
}
std::unique_ptr<nam::DSP> buildModel(const Json& json) {
    auto dsp=nam::get_dsp(json,nam::DspLoadOptions{false});
    require(dsp && dsp->NumInputChannels()==1 && dsp->NumOutputChannels()==1,npl::tr("Only mono NAM models are supported."));
    return dsp;
}
// The loudness a plan's asset carries, measured earlier; none when the engine has to measure: no
// value, one of another reference, or one that is not a measurement.
std::optional<namplivi::LoudnessMeasurement> carriedLoudness(const Json& asset) {
    const auto found=asset.find("measured");
    if(found==asset.end() || !found->is_object())return {};
    const auto reference=found->value("reference",Json()),failure=found->value("failure",Json()),loudness=found->value("loudnessDb",Json());
    if(!reference.is_number_unsigned() || reference!=namplivi::ReferenceVersion || !failure.is_number_unsigned())return {};
    if(failure==static_cast<uint32_t>(namplivi::MeasurementFailure::Silent))return namplivi::LoudnessMeasurement{{},namplivi::MeasurementFailure::Silent};
    if(failure==static_cast<uint32_t>(namplivi::MeasurementFailure::NotFinite))return namplivi::LoudnessMeasurement{{},namplivi::MeasurementFailure::NotFinite};
    if(failure!=0 || !loudness.is_number() || !std::isfinite(loudness.get<double>()))return {};
    return namplivi::LoudnessMeasurement{loudness.get<double>(),namplivi::MeasurementFailure::None};
}
// The same for the model's alignment, which the loudness does not need, nor it the loudness.
std::optional<namplivi::AlignmentMeasurement> carriedAlignment(const Json& asset) {
    const auto measured=asset.find("measured");
    if(measured==asset.end() || !measured->is_object())return {};
    const auto found=measured->find("alignment");
    if(found==measured->end() || !found->is_object())return {};
    const auto method=found->value("method",Json()),verdict=found->value("verdict",Json()),delay=found->value("delayFrames",Json()),inverted=found->value("inverted",Json());
    if(!method.is_number_unsigned() || method!=namplivi::AlignmentMethod || !verdict.is_number_unsigned())return {};
    for(const auto unknown:{namplivi::AlignmentVerdict::Unmeasurable,namplivi::AlignmentVerdict::Ambiguous})
        if(verdict==static_cast<uint32_t>(unknown))return namplivi::AlignmentMeasurement{unknown};
    if(verdict!=0 || !delay.is_number() || !(delay>=0 && delay<=namplivi::AlignmentMaximumFrames) || !inverted.is_boolean())return {};
    return namplivi::AlignmentMeasurement{namplivi::AlignmentVerdict::Known,delay.get<double>(),inverted.get<bool>()};
}
// The nodes of a plan, or of a set of values: the list alone, as a host's session kept it before the
// chain had a volume, or the "nodes" of an object, beside its "volumeDb".
const Json& nodesOf(const Json& whole) {
    static const Json none;
    if(!whole.is_object())return whole;
    const auto nodes=whole.find("nodes");return nodes==whole.end() ? none : *nodes;
}
// The volume `whole` gives the chain, `otherwise` when it says nothing of it.
double volumeOf(const Json& whole,double otherwise) {
    if(!whole.is_object() || !whole.contains("volumeDb"))return otherwise;
    const auto& volume=whole.at("volumeDb");
    require(volume.is_number() && namplivi::OutputVolume::valid(volume.get<double>()),npl::tr("The volume of the chain is out of range"));
    return volume.get<double>();
}
std::unique_ptr<Plan> compile(Engine& engine,const Json& whole,uint64_t revision,const GivenFiles* files) {
    const auto& board=nodesOf(whole);
    require(board.is_array() && board.size()<=32,npl::tr("This chain is too long: 32 items at most, counting blocks, lanes and parallel sections. Remove some."));
    auto plan=std::make_unique<Plan>();plan->revision=revision;plan->step=1/(engine.rate*namplivi::RampSeconds);
    plan->parameters=std::make_shared<ParameterMailbox>();plan->parameters->revision=revision;
    plan->rampFrames=static_cast<int>(std::ceil(engine.rate*.005));plan->values.sequence=1;plan->parameters->published=1;plan->values.volumeDb=volumeOf(whole,0);
    uint64_t totalFileBytes=0,totalIrFileBytes=0,totalIrMemoryBytes=0,totalDelayMemoryBytes=0,totalReverbMemoryBytes=0,totalCompressorMemoryBytes=0,totalModulationMemoryBytes=0;
    std::unordered_set<std::string> ids;
    auto addEntry=[&](const Json& entry,int expectedKind,uint32_t channels) {
        checkRevision(engine,revision);
        require(entry.is_object() && entry.at("kind").is_number_integer() && entry.at("kind")==expectedKind,
            npl::tr("A lane cannot contain a parallel section."));
        const auto id=entry.at("id").get<std::string>();
        require(!id.empty() && id.size()<=128 && ids.insert(id).second,npl::tr("Two items of the chain have the same identifier, or one has none."));
        require(plan->nodes.size()<32,npl::tr("This chain is too long: 32 items at most, counting blocks, lanes and parallel sections. Remove some."));
        const auto processorJson=entry.value("processor",Json(0));
        require(processorJson.is_number_integer() && processorJson>=0 && processorJson<=(expectedKind==0 ? namplivi::LastProcessorKind : 0),npl::tr("The engine does not know this type of block."));
        const int processor=processorJson.get<int>();
        if(expectedKind!=0)require(entry.value("model",Json()).is_null(),npl::tr("A lane or a parallel section cannot have a NAM model."));
        if(expectedKind!=0 || (processor!=NamBlock && processor!=ConvolutionBlock))require(entry.value("impulseResponse",Json()).is_null(),npl::tr("Only a NAM block or a convolution can have an impulse response."));
        if(expectedKind==0 && processor==ConvolutionBlock)require(!entry.value("impulseResponse",Json()).is_null(),npl::tr("A convolution is missing its impulse response."));
        if(expectedKind==0 && entry.contains("children"))require(entry["children"].is_array() && entry["children"].empty(),npl::tr("A block cannot contain other blocks."));
        const size_t index=plan->nodes.size();
        auto& added=plan->nodes.emplace_back();
        added.bypassed=entry.at("bypassed").get<bool>();added.channels=added.outputChannels=channels;added.heard.hold(added.bypassed ? 0 : 1);
        plan->parameters->ids.push_back(id);plan->parameters->processors.push_back(processor);plan->parameters->kinds.push_back(expectedKind);
        plan->parameters->starts.push_back(0);plan->parameters->models.emplace_back();plan->parameters->responses.emplace_back();
        plan->parameters->irReady.push_back(false);
        plan->parameters->namActive.push_back(false);
        plan->parameters->namChannels.push_back({channels,channels});plan->parameters->delayChannels.push_back({channels,channels});plan->parameters->pitchWindows.push_back(0);
        plan->values.nodes[index]=parameterValues(entry.value("parameters",Json::object()),processor,expectedKind);
        return index;
    };
    // The chain last given, what this one goes on from, and where a node stands in it.
    const auto* last=engine.parameterControl.get();
    auto before=[&](size_t index)->std::optional<size_t> {
        if(!last)return {};
        const auto found=std::find(last->ids.begin(),last->ids.end(),plan->parameters->ids[index]);
        if(found==last->ids.end())return {};
        return static_cast<size_t>(found-last->ids.begin());
    };
    // A node that plays and did not in the chain last given starts anew, on instances prepared anew:
    // what its former ones held is not heard again.
    auto start=[&](size_t index) {
        const auto former=before(index);const uint64_t since=former ? last->starts[*former] : 0;
        plan->parameters->starts[index]=since ? since : ++engine.starts;
    };
    auto cached=[&](size_t index,const std::string& signature)->std::shared_ptr<NodeRuntime> {
        auto found=engine.nodeCache.find(Engine::cacheKey(plan->parameters->ids[index],plan->parameters->starts[index],signature));
        return found==engine.nodeCache.end() ? nullptr : found->second.lock();
    };
    // The gain of a model on a guitar-like noise of level `rms`, around `offset`, what it plays on silence.
    auto noiseGain=[&](nam::DSP& dsp,double rms,double offset)->double {
        std::array<double,256> in{},out{};double* ip=in.data();double* op=out.data();
        uint32_t seed=0x9e3779b9u;double low=0,sumIn=0,sumOut=0;
        for(int pass=0;pass<112;++pass) {
            checkRevision(engine,revision);
            for(int i=0;i<engine.block;++i) {
                seed=seed*1664525u+1013904223u;
                const double white=(static_cast<double>(seed>>8)/16777216.0)*2-1;
                low+=0.3*(white-low); // a guitar's darker spectrum, its RMS about 0.24
                in[i]=low*rms/0.24;
            }
            dsp.process(&ip,&op,engine.block);
            if(pass<16)continue; // the model settles first
            for(int i=0;i<engine.block;++i) {const double value=out[i]-offset;sumIn+=in[i]*in[i];sumOut+=value*value;}
        }
        return std::sqrt(sumOut/sumIn);
    };
    // A model's tail: it remembers its input for as long as it needs to settle, and raises a quiet
    // sound, 80 dB under full scale, by a gain its saturation hides at a played level.
    auto modelTail=[&](nam::DSP& dsp)->namplivi::Tail {
        dsp.Reset(engine.rate,engine.block);
        std::array<double,256> in{},out{};double* ip=in.data();double* op=out.data();
        dsp.process(&ip,&op,engine.block);
        const double gain=noiseGain(dsp,1e-4,out[engine.block-1]);
        return {std::max(0,dsp.GetPrewarmSamples())/engine.rate,std::isfinite(gain) ? namplivi::tailDecibels(std::clamp(gain,1e-3,1e5)) : 0};
    };
    // The coefficient that plays a model at the level of what enters it, the loop's gain until it
    // follows the echoes themselves: a guitar-like noise at a played level goes through, and its
    // gain is undone.
    auto levelMatch=[&](nam::DSP& dsp)->double {
        dsp.Reset(engine.rate,engine.block);
        const double loudest=noiseGain(dsp,0.125,0); // -18 dBFS, a played note
        // A silent or broken measurement leaves the model as it is; the correction stays within
        // -60 to +24 dB.
        if(!(loudest>1e-6) || !std::isfinite(loudest))return 1;
        return std::clamp(1/loudest,0.001,15.85);
    };
    auto admitModel=[&](uint64_t bytes,uint32_t channels) {
        totalFileBytes+=bytes*channels;require(totalFileBytes<=256ULL*1024*1024,npl::tr("The NAM models of this chain are too large together. Remove one, or choose smaller ones."));
    };
    // A block's model in memory: read, checked against its hash and proven allocation-free at the
    // chain's block before it may play. looped: for a delay's loop.
    auto loadModel=[&](const Json& asset,const std::string& key,uint32_t channels,bool looped)->std::shared_ptr<const ModelSource> {
        auto file=readModel(asset,files,[&](uint64_t size) {admitModel(size,channels);});
        auto source=std::make_shared<ModelSource>();source->key=key;source->json=std::move(file.json);source->hash=std::move(file.hash);source->bytes=file.bytes;
        // The stimulus probe is disposable: its generated tone is not musical input.
        const auto dsp=buildModel(source->json);
        const double expected=dsp->GetExpectedSampleRate();
        if(expected==-1) {
            require(asset.contains("assumedSampleRate") && asset["assumedSampleRate"].is_number()
                && asset["assumedSampleRate"].get<double>()==engine.rate,npl::tr("This NAM model does not say its sample rate. Select it again and agree to play it."));
        } else require(std::isfinite(expected) && expected>0 && expected==engine.rate,npl::tr("This NAM model is not made for 48 kHz, the only sample rate Namplivi plays models at."));
        dsp->SetPrewarmOnReset(true);dsp->Reset(engine.rate,engine.block);
        std::array<double,256> in{},out{};double* ip=in.data();double* op=out.data();
        // NAM's Reset prewarm can be zero (Linear). Explicitly prepare buffers at
        // the actual constant block size before observing prepared processing.
        for(int warm=0;warm<8;++warm) { checkRevision(engine,revision);dsp->process(&ip,&op,engine.block); }
        uint64_t observed=0;
        // 96 blocks: silence, alternating values, sine. Same fixed size as live.
        for(int pass=0;pass<96;++pass) {
            checkRevision(engine,revision);
            for(int i=0;i<engine.block;++i) in[i]=pass<32 ? 0 : pass<64 ? (i%2 ? 0.25 : -0.25) : 0.1*std::sin((pass*engine.block+i)*0.071);
            { namplivi::AllocationScope scope; dsp->process(&ip,&op,engine.block); observed+=namplivi::allocations+namplivi::deallocations; }
            for(int i=0;i<engine.block;++i) if(!std::isfinite(out[i]))throw Failure(npl::tr("NAM model refused: its sound is faulty."));
        }
        require(observed==0,npl::tr("NAM model refused: it could make the sound crackle."));
        if(looped)source->match=levelMatch(*dsp);
        else {
            const auto carried=carriedLoudness(asset);auto& levels=source->levels.emplace();levels.stored=carried.has_value();
            levels.measured=carried ? *carried : namplivi::measureLoudness(*dsp,namplivi::referenceRecording(),[&] {checkRevision(engine,revision);});
            const auto aligned=carriedAlignment(asset);
            source->alignment=ModelAlignment{aligned ? *aligned : namplivi::measureAlignment(*dsp,[&] {checkRevision(engine,revision);}),aligned.has_value()};
            if(const auto size=asset.value("submodel",Json());size.is_number_integer())levels.submodel=size.get<int64_t>();
            if(dsp->HasInputLevel())levels.inputLevel=dsp->GetInputLevel();
            if(dsp->HasOutputLevel())levels.outputLevel=dsp->GetOutputLevel();
            for(const auto& value:{levels.inputLevel,levels.outputLevel})
                require(!value || std::isfinite(*value),npl::tr("NAM model refused: one of its levels cannot be used once it is loaded."));
        }
        source->tail=modelTail(*dsp);++engine.modelLoads;
        return source;
    };
    // The model of a block that plays: the one the chain last given holds, or its file's.
    auto modelOf=[&](size_t index,const Json& asset,const std::string& key,uint32_t channels,bool looped) {
        auto& model=plan->parameters->models[index];
        if(model)admitModel(model->bytes,channels);
        else model=loadModel(asset,key,channels,looped);
        return model;
    };
    // Its instances, for each channel as many as times the chain's rate it is computed at, settled on
    // silence: each observed after all its Reset and warmup allocations, before it is published.
    auto settledModels=[&](const ModelSource& source,uint32_t channels) {
        std::array<namplivi::OversampledModel,2> models;
        const int times=namplivi::splitsInTime(source.json.at("architecture").get<std::string>()) ? engine.sound.oversampling : 1;
        for(uint32_t channel=0;channel<channels;++channel) {
          std::vector<std::unique_ptr<nam::DSP>> copies;
          while(static_cast<int>(copies.size())<times) {
            checkRevision(engine,revision);
            auto dsp=nam::get_dsp(source.json,nam::DspLoadOptions{false});
            require(dsp && dsp->NumInputChannels()==1 && dsp->NumOutputChannels()==1,npl::tr("The NAM model could not be prepared."));
            std::array<double,256> in{},out{};double* ip=in.data();double* op=out.data();
            dsp->SetPrewarmOnReset(true);dsp->Reset(engine.rate,engine.block);
            for(int warm=0;warm<8;++warm) {checkRevision(engine,revision);dsp->process(&ip,&op,engine.block);}
            uint64_t observed=0;
            for(int pass=0;pass<96;++pass) {
                checkRevision(engine,revision);
                {namplivi::AllocationScope scope;dsp->process(&ip,&op,engine.block);observed+=namplivi::allocations+namplivi::deallocations;}
                for(int i=0;i<engine.block;++i)if(!std::isfinite(out[i]))throw Failure(npl::tr("NAM model refused: its sound is faulty even on silence."));
            }
            require(observed==0,npl::tr("NAM model refused: it could make the sound crackle even on silence."));
            copies.push_back(std::move(dsp));
          }
          models[channel]=namplivi::OversampledModel(std::move(copies));
        }
        return models;
    };
    std::vector<size_t> newNams; // The NAM blocks this plan prepares, none of which plays yet.
    auto prepareBlock=[&](const Json& entry,size_t index,bool inheritedBypass) {
        const auto& values=plan->values.nodes[index];
        const auto processor=plan->parameters->processors[index];
        auto& node=plan->nodes[index];
        node.outputChannels=blockOutputChannels(processor,values,node.channels,0);
        node.widens=node.channels==1 && node.outputChannels==2;
        if(processor==DelayBlock || processor==ModulationBlock)plan->parameters->delayChannels[index]={node.channels,node.outputChannels};
        if(processor==PitchBlock)plan->parameters->pitchWindows[index]=values[namplivi::PitchWindowMs];
        const auto channels=preparedChannels(processor,node.channels,node.outputChannels);const bool bypassed=node.bypassed || inheritedBypass;
        if(!bypassed)start(index);
        // What was measured of the model is no part of what the block plays: one that arrives reloads nothing.
        Json assetKey=entry.value("model",Json());
        if(assetKey.is_object())assetKey.erase("measured");
        require(processor==NamBlock || processor==DelayBlock || assetKey.is_null(),npl::tr("Only a NAM block or a delay can have a NAM model."));
        if(processor==DelayBlock)namplivi::admitDelayPlanMemory(totalDelayMemoryBytes);
        if(processor==ReverbBlock)namplivi::admitReverbPlanMemory(totalReverbMemoryBytes);
        if(processor==CompressorBlock || processor==PedalCompressorBlock)namplivi::admitCompressorPlanMemory(totalCompressorMemoryBytes);
        if(processor==ModulationBlock)namplivi::admitModulationPlanMemory(totalModulationMemoryBytes);
        if(processor==ConvolutionBlock)return; // Its IR stage, prepared with the NAM blocks' IRs, is all it plays.
        const bool modelled=!assetKey.is_null();const std::string key=std::to_string(processor)+":"+assetKey.dump();
        if(const auto former=before(index);modelled && former)
            if(const auto& held=last->models[*former];held && held->key==key)plan->parameters->models[index]=held;
        // A block that does not play is not prepared, and its missing model is legal: what was read of
        // its file stays for when it is turned on.
        if(bypassed) {
            if(const auto& held=plan->parameters->models[index])admitModel(held->bytes,channels);
            return;
        }
        const std::string signature=std::to_string(processor)+":"+std::to_string(channels)+":"+assetKey.dump()
            // A chorus keeps a line per channel it receives: a second one would start from what it last held.
            +(processor==ModulationBlock ? ":"+std::to_string(node.channels) : processor==PitchBlock ? ":"+std::to_string(values[namplivi::PitchWindowMs]) : "")
            +(modelled && engine.sound.oversampling>1 ? ":x"+std::to_string(engine.sound.oversampling) : "");
        if(auto retained=cached(index,signature)) {
            if((plan->parameters->models[index]=retained->model))admitModel(retained->model->bytes,channels);
            if(processor==NamBlock)plan->parameters->namActive[index]=true;
            plan->nodes[index].node=std::move(retained);return;
        }
        if(processor==BoostBlock) {
            auto boost=std::make_unique<namplivi::BoostNode>(namplivi::PrepareSpec{engine.rate,static_cast<uint32_t>(engine.block),channels},values);
            plan->nodes[index].node=std::make_shared<NodeRuntime>(signature,std::move(boost));return;
        }
        if(processor==ModulationBlock) {
            auto prepared=namplivi::prepareModulation({engine.rate,static_cast<uint32_t>(engine.block),channels},values,engine.modulationBudget,
                [](const auto& spec,const auto& initial) {return namplivi::effects::createModulation(spec,initial);});
            checkRevision(engine,revision);
            auto runtime=std::make_shared<NodeRuntime>(signature,std::move(prepared.processor));runtime->modulationMemory=std::move(prepared.memory);
            plan->nodes[index].node=std::move(runtime);return;
        }
        if(processor==NoiseGateBlock) {
            auto gate=namplivi::effects::createNoiseGate({engine.rate,static_cast<uint32_t>(engine.block),channels},values);
            require(gate && gate->latencyFrames()==0,npl::tr("The noise gate could not be created, or it adds latency."));
            plan->nodes[index].node=std::make_shared<NodeRuntime>(signature,std::move(gate));return;
        }
        if(processor==EqualizerBlock) {
            plan->nodes[index].node=std::make_shared<NodeRuntime>(signature,namplivi::effects::createEqualizer({engine.rate,static_cast<uint32_t>(engine.block),channels},values));return;
        }
        if(processor==StereoWidenerBlock) {
            plan->nodes[index].node=std::make_shared<NodeRuntime>(signature,namplivi::effects::createStereoWidener({engine.rate,static_cast<uint32_t>(engine.block),channels},values));return;
        }
        if(processor==PitchBlock) {
            plan->nodes[index].node=std::make_shared<NodeRuntime>(signature,namplivi::effects::createPitch({engine.rate,static_cast<uint32_t>(engine.block),channels},values));return;
        }
        if(processor==HarmonizerBlock) {
            plan->nodes[index].node=std::make_shared<NodeRuntime>(signature,namplivi::effects::createHarmonizer({engine.rate,static_cast<uint32_t>(engine.block),channels},values));return;
        }
        if(processor==DelayBlock) {
            std::unique_ptr<namplivi::ProcessingNode> loop;std::shared_ptr<const ModelSource> model;
            if(modelled) {
                model=modelOf(index,assetKey,key,channels,true);
                loop=std::make_unique<NamLoop>(settledModels(*model,channels),channels,engine.rate,model->match,model->tail.seconds);
            }
            auto prepared=namplivi::prepareDelay({engine.rate,static_cast<uint32_t>(engine.block),channels},values,engine.delayBudget,
                [&loop](const auto& spec,const auto& initial) {return namplivi::effects::createDelay(spec,initial,std::move(loop));});
            checkRevision(engine,revision);
            auto runtime=std::make_shared<NodeRuntime>(signature,std::move(prepared.processor));runtime->delayMemory=std::move(prepared.memory);
            runtime->model=std::move(model);
            plan->nodes[index].node=std::move(runtime);return;
        }
        if(processor==CompressorBlock) {
            auto prepared=namplivi::prepareCompressor({engine.rate,static_cast<uint32_t>(engine.block),channels},values,engine.compressorBudget,
                [](const auto& spec,const auto& initial) {return namplivi::effects::createCompressor(spec,initial);});
            checkRevision(engine,revision);
            auto runtime=std::make_shared<NodeRuntime>(signature,std::move(prepared.processor));runtime->compressorMemory=std::move(prepared.memory);
            plan->nodes[index].node=std::move(runtime);return;
        }
        if(processor==PedalCompressorBlock) {
            // The pedal plays one compressor: it takes a compressor's share of the budget.
            auto memory=std::make_shared<namplivi::CompressorMemoryLease>(engine.compressorBudget);
            auto pedal=namplivi::effects::createPedalCompressor({engine.rate,static_cast<uint32_t>(engine.block),channels},values);
            require(pedal && pedal->latencyFrames()==0,npl::tr("The pedal compressor could not be created, or it adds latency."));
            checkRevision(engine,revision);
            auto runtime=std::make_shared<NodeRuntime>(signature,std::move(pedal));runtime->compressorMemory=std::move(memory);
            plan->nodes[index].node=std::move(runtime);return;
        }
        if(processor==ReverbBlock) {
            auto prepared=namplivi::prepareReverb({engine.rate,static_cast<uint32_t>(engine.block),channels},values,engine.reverbBudget,
                [](const auto& spec,const auto& initial) {return namplivi::effects::createReverb(spec,initial);});
            checkRevision(engine,revision);
            auto runtime=std::make_shared<NodeRuntime>(signature,std::move(prepared.processor));runtime->reverbMemory=std::move(prepared.memory);
            plan->nodes[index].node=std::move(runtime);return;
        }
        require(modelled,npl::tr("An active block has no NAM model."));
        auto model=modelOf(index,entry.at("model"),key,channels,false);plan->parameters->namActive[index]=true;
        auto processorNode=std::make_unique<NamNode>(namplivi::PrepareSpec{engine.rate,static_cast<uint32_t>(engine.block),channels},settledModels(*model,channels),values,model->tail);
        auto prepared=std::make_shared<NodeRuntime>(signature,std::move(processorNode));
        prepared->model=std::move(model);
        prepared->nam=static_cast<NamNode*>(prepared->processor.get());newNams.push_back(index);
        plan->nodes[index].node=std::move(prepared);
    };
    auto prepareIr=[&](const Json& entry,size_t index,bool inheritedBypass) {
        auto& node=plan->nodes[index];const auto ir=entry.value("impulseResponse",Json());
        // Other processors use the slot of IrEnabled for their own settings.
        if(ir.is_null()) {require(plan->parameters->processors[index]!=NamBlock || plan->values.nodes[index][namplivi::IrEnabled]==0,npl::tr("Choose an impulse response before turning it on."));return;}
        // The core decides whether the response is a cabinet's, from its samples; the engine levels it by that law.
        require(ir.is_object() && ir.size()==6 && ir.contains("path") && ir.contains("sha256")
            && ir.contains("sampleRate") && ir.contains("channels") && ir.contains("frames")
            && ir.contains("cabinet") && ir.at("cabinet").is_boolean(),npl::tr("The description of the impulse response is incomplete."));
        const auto pathText=ir.at("path").get<std::string>(),hashText=ir.at("sha256").get<std::string>();
        require((files || !pathText.empty()) && pathText.size()<=131040 && pathText.find('\0')==std::string::npos && hashText.size()==64
            && hashText.find_first_not_of("0123456789abcdefABCDEF")==std::string::npos,npl::tr("The path or the fingerprint of the impulse response cannot be used."));
        require(ir.at("sampleRate").is_number_integer() && ir.at("channels").is_number_integer() && ir.at("frames").is_number_integer(),npl::tr("The sample rate, the channels or the length given for the impulse response are not whole numbers."));
        require(ir["sampleRate"]>=8000 && ir["sampleRate"]<=192000 && ir["channels"]>=1 && ir["channels"]<=2
            && ir["frames"]>=1 && ir["frames"]<=int64_t(namplivi::IrMaximumSeconds)*namplivi::IrMaximumRate
            && namplivi::irFramesAdmitted(ir["frames"].get<uint64_t>(),ir["sampleRate"].get<uint64_t>()),npl::tr("The sample rate, the channels or the length given for the impulse response are out of range."));
        const auto processor=plan->parameters->processors[index];
        const uint32_t outputChannels=blockOutputChannels(processor,plan->values.nodes[index],node.channels,ir["channels"].get<uint32_t>());
        const bool convolution=processor==ConvolutionBlock;
        const std::string signature=std::string(convolution ? "convolution:" : "ir:")+std::to_string(engine.rate)+":"+std::to_string(engine.block)+":"+std::to_string(outputChannels)+":"+ir.dump()+":"+(node.node ? node.node->signature : "");
        totalIrMemoryBytes+=namplivi::IrInstanceMemoryBytes;require(totalIrMemoryBytes<=namplivi::IrMaximumPlanMemoryBytes,npl::fill(npl::tr("This chain has too many impulse responses: {0} at most. Remove one."),{std::to_string(namplivi::IrMaximumPlanCount)}));
        node.outputChannels=outputChannels;plan->parameters->irReady[index]=true;
        const std::string key=ir.dump();auto& response=plan->parameters->responses[index];
        const auto former=before(index);
        if(former)if(const auto& held=last->responses[*former];held && held->key==key)response=held;
        // A missing response is legal while its containing route is bypassed, as a missing NAM is: the
        // channels it gives come from its identity, and turning it on needs another plan.
        if(node.bypassed || inheritedBypass)return;
        auto retained=cached(index,signature);
        // Reserve before file buffers and factory scratch; retained runtimes already
        // retain their reservation even while an older plan is still in flight.
        auto lease=retained ? retained->irMemory : std::make_shared<namplivi::IrMemoryLease>(engine.irBudget);
        const auto admitFile=[&](uint64_t size) {
            totalIrFileBytes+=size;require(totalIrFileBytes<=namplivi::IrMaximumPlanFileBytes,npl::tr("The impulse responses of this chain are too large together. Remove one, or choose shorter ones."));
        };
        // A block turned on again needs no file it had loaded. One that goes on playing has its file
        // checked at each plan.
        if(response && last->starts[*former]==0)admitFile(response->bytes);
        else {
            const auto* given=files ? givenFile(*files,hashText) : nullptr;
            require(!files || given,npl::tr("Impulse response not found: {0}"),{hashText});
            std::ifstream file;
            if(!given) {
                file.open(std::filesystem::path(std::u8string(reinterpret_cast<const char8_t*>(pathText.data()),pathText.size())),std::ios::binary|std::ios::ate);
                require(bool(file),npl::tr("Impulse response not found: {0}"),{pathText});
            }
            const auto size=given ? static_cast<int64_t>(given->size) : static_cast<int64_t>(file.tellg());require(size>=44 && size<=static_cast<int64_t>(namplivi::IrMaximumFileBytes),npl::tr("The impulse response file is too small, or larger than 32 MB."));
            admitFile(static_cast<uint64_t>(size));
            std::vector<uint8_t> read;std::span<const uint8_t> bytes;
            if(given)bytes={static_cast<const uint8_t*>(given->bytes),static_cast<size_t>(size)};
            else {
                read.resize(static_cast<size_t>(size));file.seekg(0);
                for(size_t offset=0;offset<read.size();) {
                    checkRevision(engine,revision);const size_t count=std::min<size_t>(65536,read.size()-offset);
                    file.read(reinterpret_cast<char*>(read.data()+offset),static_cast<std::streamsize>(count));require(bool(file),npl::tr("The impulse response file could not be read to the end."));offset+=count;
                }
                require(file.peek()==std::char_traits<char>::eof(),npl::tr("The impulse response file changed while it was being read. Try again."));
                bytes=read;
            }
            const auto hash=juce::SHA256(bytes.data(),bytes.size()).toHexString();
            require(hash.equalsIgnoreCase(juce::String(hashText)),npl::tr("The impulse response file has changed. Select it again."));checkRevision(engine,revision);
            if(retained)response=retained->response;
            else {
                auto source=std::make_shared<ResponseSource>();source->key=key;source->bytes=static_cast<uint64_t>(size);
                auto& decoded=source->data;decoded=namplivi::decodeImpulseResponse(bytes,[&] {checkRevision(engine,revision);});
                require(decoded.sampleRate==ir["sampleRate"] && decoded.channels==ir["channels"] && decoded.frames==ir["frames"],npl::tr("The impulse response file does not match its description."));
                namplivi::levelImpulseResponse(decoded,ir["cabinet"].get<bool>());response=std::move(source);
            }
        }
        if(!retained) {
            const namplivi::PrepareSpec spec{engine.rate,static_cast<uint32_t>(engine.block),outputChannels};
            auto processor=namplivi::effects::createNamIr(spec,response->data,[&] {checkRevision(engine,revision);});checkRevision(engine,revision);
            std::unique_ptr<namplivi::ProcessingNode> stage;
            if(convolution)stage=std::make_unique<namplivi::ConvolutionStage>(spec,std::move(processor),plan->values.nodes[index]);
            else stage=std::make_unique<namplivi::IrStage>(spec,std::move(processor),plan->values.nodes[index][namplivi::IrEnabled]!=0);
            retained=std::make_shared<NodeRuntime>(signature,std::move(stage));retained->irMemory=std::move(lease);
            retained->response=response;
        }
        node.ir=std::move(retained);
    };
    // Once every block is placed: what a NAM block gives depends on what follows it.
    auto prepareOutput=[&](size_t index) {
        auto& node=plan->nodes[index];auto& mailbox=*plan->parameters;
        mailbox.namChannels[index]={node.channels,node.outputChannels};
        const auto& values=plan->values.nodes[index];
        if(!node.node)return;
        const std::string signature="output:"+std::to_string(engine.rate)+":"+std::to_string(engine.block)+":"
            +std::to_string(node.outputChannels)+":"+node.node->signature;
        node.output=cached(index,signature);
        if(!node.output)node.output=std::make_shared<NodeRuntime>(signature,std::make_unique<namplivi::NamOutputStage>(
            namplivi::PrepareSpec{engine.rate,static_cast<uint32_t>(engine.block),node.outputChannels},values[namplivi::OutputCoefficient],values[namplivi::NamMixPercent]));
    };
    // What a block delays the sound by: nothing bypassed. A model's own delay, a matter of its capture,
    // is the section's alone.
    const auto blockLatency=[&](size_t index)->double {
        const auto& node=plan->nodes[index];
        if(node.bypassed || !node.node)return 0;
        return (node.node->nam ? node.node->nam->delay() : node.node->processor->latencyFrames())+(node.ir ? node.ir->processor->latencyFrames() : 0);
    };
    // A harmonizer hears the chain's input `latency` frames late, as the sound reaches it.
    const auto listens=[&](size_t index,double latency) {
        if(plan->parameters->kinds[index]==0 && plan->parameters->processors[index]==HarmonizerBlock)
            plan->nodes[index].cleanDelay=static_cast<int>(std::min<double>(std::lround(latency),namplivi::CleanInput::LongestDelay));
    };
    uint32_t channels=engine.inputChannels;plan->inputChannels=channels;plan->secondInput.hold(channels-1);
    for(const auto& entry:board) {
        if(entry.at("kind")==0) {
            const auto index=addEntry(entry,0,channels);prepareBlock(entry,index,false);prepareIr(entry,index,false);listens(index,plan->parameters->latency);
            plan->parameters->latency+=blockLatency(index);channels=plan->nodes[index].outputChannels;plan->steps.push_back({index,false});
            if(plan->parameters->namActive[index])plan->parameters->namPath.push_back({index,{}});
            continue;
        }
        const auto index=addEntry(entry,1,channels);
        const auto& lanes=entry.at("children");
        require(lanes.is_array() && !lanes.empty() && lanes.size()<=8,npl::tr("A parallel section must have 1 to 8 lanes."));
        ParallelRoute route;route.index=index;route.channels=channels;
        double maximumLatency=0,sectionLatency=0;bool anySolo=false;
        ParameterMailbox::NamStep nams{index,{}};
        for(const auto& lane:lanes) {
            LaneRoute path;path.index=addEntry(lane,2,2);
            anySolo|=plan->values.nodes[path.index][namplivi::LaneSolo]!=0;
            const auto& blocks=lane.at("children");require(blocks.is_array(),npl::tr("The blocks of a lane cannot be read."));
            const bool bypassed=plan->nodes[index].bypassed || plan->nodes[path.index].bypassed;
            uint32_t laneChannels=channels;double laneLatency=0;auto& namLane=nams.lanes.emplace_back();namLane.index=path.index;
            for(const auto& block:blocks) {
                const auto blockIndex=addEntry(block,0,laneChannels);prepareBlock(block,blockIndex,bypassed);prepareIr(block,blockIndex,bypassed);path.blocks.push_back(blockIndex);
                listens(blockIndex,plan->parameters->latency+laneLatency);
                if(plan->parameters->namActive[blockIndex])namLane.blocks.push_back(blockIndex);
                laneChannels=plan->nodes[blockIndex].outputChannels;
                const auto& node=plan->nodes[blockIndex];
                if(!bypassed && !node.bypassed && node.node) {
                    double latency=blockLatency(blockIndex);laneLatency+=blockLatency(blockIndex);
                    // A model whose delay or polarity is unknown counts for nothing: a correction
                    // picked at random could hollow out a section that sounded whole.
                    if(const auto& model=plan->parameters->models[blockIndex];model && model->alignment)
                        if(const auto& known=model->alignment->measured;known.verdict==namplivi::AlignmentVerdict::Known) {
                            latency+=known.delayFrames;path.inverted^=known.inverted;
                        }
                    require(latency<=namplivi::LaneMixer::maximumCompensation(engine.rate)-path.compensation,npl::tr("The blocks of a lane add more than 500 ms of latency. Remove one, or uncheck it."));
                    path.compensation+=latency;
                }
            }
            path.outputChannels=laneChannels;sectionLatency=std::max(sectionLatency,laneLatency);maximumLatency=std::max(maximumLatency,path.compensation);route.lanes.push_back(std::move(path));
        }
        plan->parameters->latency+=sectionLatency;
        if(!plan->nodes[index].bypassed)plan->parameters->namPath.push_back(std::move(nams));
        for(auto& path:route.lanes) {
            path.compensation=maximumLatency-path.compensation;
            auto controls=plan->values.nodes[path.index];
            Plan::align(path,plan->values.nodes[index],controls);
            if(anySolo && controls[namplivi::LaneSolo]==0)controls[namplivi::LaneMute]=1;
            if(plan->nodes[index].bypassed)continue; // Its lanes play nothing, their delays included.
            start(path.index);
            const std::string signature="lane:2";
            auto mixer=cached(path.index,signature);
            if(!mixer)mixer=std::make_shared<NodeRuntime>(signature,std::make_unique<namplivi::LaneMixer>(
                namplivi::PrepareSpec{engine.rate,static_cast<uint32_t>(engine.block),2},controls));
            plan->nodes[path.index].node=std::move(mixer);
        }
        plan->steps.push_back({plan->parallels.size(),true});plan->parallels.push_back(std::move(route));channels=2;
    }
    plan->parameters->setNamLevels(plan->values.nodes,engine.sound);
    for(const auto index:newNams)plan->nodes[index].node->nam->startFrom(plan->values.nodes[index]);
    for(size_t i=0;i<plan->nodes.size();++i)if(plan->parameters->kinds[i]==0 && plan->parameters->processors[i]==NamBlock)prepareOutput(i);
    checkRevision(engine,revision);plan->parameters->latest.store(plan->values);plan->parameters->volumeDb=plan->values.volumeDb;return plan;
}
}
NAMPLIVI_API uint32_t namplivi_abi_version() { return 1; }
NAMPLIVI_API int32_t namplivi_rate_info(uint64_t h,NampliviRateInfo* out,uint32_t size) { return guard([&] {
    require(out && size==sizeof(NampliviRateInfo),npl::tr("Incompatible sample rate report size."));
    auto e=get(h);std::lock_guard lock(e->control);
    NampliviRateInfo value{};value.size=sizeof(value);value.abi=1;value.deviceRate=e->deviceRate;value.chainRate=e->rate;
    value.boundaryActive=e->boundary.active();value.boundaryLatency=e->boundary.latency();value.totalLatency=e->boundary.totalLatency();
    if(const auto& mailbox=e->parameterControl)value.totalLatency+=static_cast<uint32_t>(std::lround(mailbox->latency*e->deviceRate/e->rate));
    *out=value;
}); }
NAMPLIVI_API uint32_t namplivi_features() {
    uint32_t result=NAMPLIVI_FEATURE_PARALLEL|NAMPLIVI_FEATURE_NAM_OUTPUT|NAMPLIVI_FEATURE_NAM_METER;
    result|=NAMPLIVI_FEATURE_COMPRESSOR|NAMPLIVI_FEATURE_PEDAL_COMPRESSOR;
    result|=NAMPLIVI_FEATURE_REVERB;
    result|=NAMPLIVI_FEATURE_DELAY;
    result|=NAMPLIVI_FEATURE_NOISE_GATE;
    result|=NAMPLIVI_FEATURE_MODULATION|NAMPLIVI_FEATURE_EQUALIZER|NAMPLIVI_FEATURE_STEREO_WIDENER|NAMPLIVI_FEATURE_PITCH|NAMPLIVI_FEATURE_HARMONIZER;
    result|=NAMPLIVI_FEATURE_NAM_TONE_STACK;
    result|=NAMPLIVI_FEATURE_NAM_IR|NAMPLIVI_FEATURE_CONVOLUTION;
    result|=NAMPLIVI_FEATURE_TUNER;
#if defined(NAMPLIVI_ASIO) && NAMPLIVI_ASIO
    result|=NAMPLIVI_FEATURE_ASIO;
#elif defined(NAMPLIVI_COREAUDIO) && NAMPLIVI_COREAUDIO
    // The namplivi_asio_* calls list and open these devices too.
    result|=NAMPLIVI_FEATURE_COREAUDIO;
#endif
    return result;
}
NAMPLIVI_API int32_t namplivi_error(char* out,uint32_t cap,uint32_t* needed) { return textResult(error,out,cap,needed); }
NAMPLIVI_API int32_t namplivi_error_reason(char* out,uint32_t cap,uint32_t* needed) {
    try {
        Json values=Json::array();const char* part=reason;
        for(size_t i=1;i<reasonParts;++i) {part+=std::strlen(part)+1;values.push_back(part);}
        return textResult(Json{{"text",reason},{"values",values}}.dump(-1,' ',false,Json::error_handler_t::replace),out,cap,needed);
    } catch(...) {return NAMPLIVI_ERROR;}
}
NAMPLIVI_API int32_t namplivi_create(uint64_t* handle) { return guard([&] { require(handle,npl::tr("Handle pointer missing."));
    // macOS: no message manager. JUCE's delivers its messages on the main thread's run loop, whatever
    // thread created it, and there its Core Audio device type rescans its list on each device change
    // while the engine's thread reads, uses or destroys the same type: both threads then crash in
    // scanForDevices (measured). Without it JUCE drops these messages: the engine reads the list on
    // its own thread when it lists or opens the devices, and follows a change of rate or period, and
    // a loss, itself (SetupWatch).
#if (!defined(NAMPLIVI_EMBEDDED) || !NAMPLIVI_EMBEDDED) && !(defined(NAMPLIVI_COREAUDIO) && NAMPLIVI_COREAUDIO)
    static juce::ScopedJuceInitialiser_GUI runtime; // An embedding JUCE program initialises JUCE itself.
#endif
    auto e=std::make_shared<Engine>(); std::lock_guard lock(enginesMutex);require(nextHandle!=0,npl::tr("Handles exhausted."));
    const auto h=nextHandle++;engines.emplace(h,std::move(e));*handle=h; }); }
NAMPLIVI_API int32_t namplivi_destroy(uint64_t handle) { return guard([&] {
    std::shared_ptr<Engine> e;
    { std::lock_guard lock(enginesMutex);auto it=engines.find(handle);require(it!=engines.end(),npl::tr("Stale handle."));e=it->second;engines.erase(it); }
    e->closing=true;e->muted=true;++e->wanted;
    std::lock_guard lock(e->control);e->stop();
}); }
NAMPLIVI_API int32_t namplivi_asio_drivers(uint64_t h,char* out,uint32_t cap,uint32_t* needed) {
    int result=NAMPLIVI_ERROR;int status=guard([&] {
        // The control lock is held only to read the driver that plays: loading the others' DLLs
        // takes as long as each driver wants, and the UI thread takes that lock. Only this thread
        // opens and closes the device, so the one open stays open meanwhile.
        auto e=get(h);auto type=makeType();Json j;
        j["drivers"]=Json::array();
        // The devices that play, then those that only record: Core Audio lists them apart, ASIO
        // gives each driver in both lists.
        const auto outputs=type->getDeviceNames(false),inputs=type->getDeviceNames(true);
        auto all=outputs;
        for(const auto& name:inputs)all.addIfNotAlreadyThere(name);
        for(const auto& name:all) {
            // Core Audio may list a device without a name while one comes or goes: no one could
            // choose it, and it is not a device yet. An ASIO driver always has its name.
            if(name.isEmpty())continue;
            // The driver this handle plays through is read as it is open: a second instance of it
            // would disturb the first.
            // Core Audio: the device is created for its outputs alone, and its inputs are read
            // without it, since a device created with an input asks the user for the microphone.
            const bool separate=type->hasSeparateInputsAndOutputs();
            const bool plays=outputs.contains(name),records=inputs.contains(name);
            const auto withInputs=[&](Json entry) {
                if(separate)entry["inputs"]=names(records ? npl::recordingChannels(name) : juce::StringArray());
                j["drivers"].push_back(std::move(entry));
            };
            {
                std::lock_guard lock(e->control);
                if(e->device && e->asio && e->device->getName()==name) { withInputs(asioDriver(name,e->device.get(),{}));continue; }
            }
            if(!plays) { withInputs(asioDriver(name,nullptr,{}));continue; }
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
            if(e->listing)e->listing(e->listingContext);
#endif
            std::lock_guard drivers(asioDrivers);
            std::unique_ptr<juce::AudioIODevice> device(type->createDevice(name,separate ? juce::String() : name));
            withInputs(asioDriver(name,device.get(),!device ? npl::tr("The audio device could not be opened.") : load(*device)));
        }
        result=textResult(j.dump(),out,cap,needed);
    });return status==NAMPLIVI_OK ? result : status;
}
NAMPLIVI_API int32_t namplivi_device_state(uint64_t h,char* out,uint32_t cap,uint32_t* needed) {
    int result=NAMPLIVI_ERROR;int status=guard([&] {
        auto e=get(h);std::string reason;
        {std::lock_guard lock(e->deviceText);reason=e->deviceReason;}
        Json state{{"faults",e->deviceFaults.load()},{"restarts",e->deviceRestarts.load()},{"replans",e->deviceReplans.load()},
            {"lost",e->deviceLost.load()},{"reason",reason},{"output",nullptr}};
        std::lock_guard lock(e->separateMutex);
        if(const auto* s=e->separate.get()) {
            const auto& f=s->fifo;
            const bool lost=s->device && s->device->lost();
            const double inputRate=e->deviceRate;
            state["output"]={{"simulated",s->device==nullptr},{"name",s->name},{"format",s->format},
                {"rate",s->rate},{"frames",s->frames},{"bufferFrames",s->device ? s->device->bufferFrames() : 0u},
                {"streamLatency",s->device ? s->device->streamLatency() : 0u},{"endpointLatency",s->endpointLatency},
                {"targetFill",f.targetFill()},{"fill",f.fill()},{"meanDelay",f.meanDelay()},{"ratio",f.currentRatio()},
                {"nominalRatio",inputRate/s->rate},{"correctionPpm",f.correction()*1e6},
                {"underruns",f.underruns()},{"overruns",f.overruns()},{"pulls",f.pulls()},
                {"timeouts",s->device ? s->device->timeouts() : 0u},{"allocations",s->device ? s->device->allocations() : 0u},
                {"flushes",s->device ? s->device->flushes() : 0u},{"lost",lost},{"lostCode",s->device ? s->device->lostCode() : 0L}};
            if(lost) {state["lost"]=true;state["reason"]=s->device->reason();}
        }
        result=textResult(state.dump(-1,' ',false,Json::error_handler_t::replace),out,cap,needed);
    });return status==NAMPLIVI_OK ? result : status;
}
NAMPLIVI_API int32_t namplivi_wasapi_outputs(char* out,uint32_t cap,uint32_t* needed) {
    int result=NAMPLIVI_ERROR;int status=guard([&] {
        Json list{{"outputs",Json::array()}};
        for(const auto& name:namplivi::wasapiOutputs())list["outputs"].push_back(name);
        result=textResult(list.dump(-1,' ',false,Json::error_handler_t::replace),out,cap,needed);
    });return status==NAMPLIVI_OK ? result : status;
}
NAMPLIVI_API int32_t namplivi_device_settle(uint64_t h) { return guard([&] {
    auto e=get(h);std::lock_guard lock(e->control);
    const bool reopened=std::exchange(e->settle,false);
    if(!e->device || !e->asio)return;
    // Reopened by the engine first, the device is closed, which stops JUCE's timer: the driver
    // keeps the settings it took.
    if(e->setupWatch && e->running) {
        const auto setup=e->setupWatch->check();
        // JUCE stops its processing on a loss and tells nothing: the loss is the engine's to report.
        if(setup==npl::SetupWatch::Setup::gone) {e->running=false;e->lose(npl::tr("The device stopped."));return;}
        if(setup==npl::SetupWatch::Setup::changed) {reopen(*e);return;}
    }
    if(reopened || resetPending(*e->device))reopen(*e);
}); }
NAMPLIVI_API int32_t namplivi_driver_panel(uint64_t h,const char* name,uint32_t length,uint32_t* reopened) { return guard([&] {
    require(name && length && length<=1024 && reopened,npl::tr("The name of the ASIO driver is empty or too long."));*reopened=0;
    const auto driver=juce::String::fromUTF8(name,static_cast<int>(length));
    auto e=get(h);
    juce::AudioIODevice* open=nullptr;
    {
        std::lock_guard lock(e->control);
        if(e->device && e->asio && e->running && e->device->getName()==driver)open=e->device.get();
    }
    if(open) {
        // Without the control lock: the panel may keep the user for minutes, and the UI thread
        // takes that lock. Only this thread opens and closes the device, so it stays.
        if(!open->showControlPanel())return;
        std::lock_guard lock(e->control);
        if(e->device.get()==open && e->running) {reopen(*e);*reopened=1;}
        return;
    }
    auto type=makeType();
    require(type->getDeviceNames(false).contains(driver),npl::tr("ASIO driver missing."));
    std::unique_ptr<juce::AudioIODevice> device;
    const auto destroy=[&] { std::lock_guard drivers(asioDrivers);device.reset(); };
    {
        std::lock_guard drivers(asioDrivers);
        device.reset(type->createDevice(driver,driver));
        require(bool(device),npl::tr("The audio device could not be opened."));
        if(const auto failure=load(*device);failure.isNotEmpty()) {device.reset();throw Failure(failure.toStdString());}
    }
    // The panel may keep the user for minutes: the lock is not held meanwhile.
    try {device->showControlPanel();} catch(...) {destroy();throw;}
    destroy();
}); }
NAMPLIVI_API int32_t namplivi_cancel(uint64_t h,uint64_t revision) { return guard([&] { auto e=get(h);
    if(e->wanted.exchange(revision)!=revision)e->meter.cancelCurrent(namplivi::MeterReason::StructureChanged); }); }
NAMPLIVI_API int32_t namplivi_mute(uint64_t h,uint32_t value) { return guard([&] { require(value<=1,npl::tr("Invalid mute state."));auto e=get(h);e->suspended=value!=0;e->muted=value!=0;
    if(value)e->outputWake.raise(); }); }
NAMPLIVI_API int32_t namplivi_tuner(uint64_t h,const NampliviTunerSettings* in,uint32_t size) { return guard([&] {
    require(in && size==sizeof(NampliviTunerSettings) && in->size==size,npl::tr("Incompatible tuner settings size."));
    namplivi::tuner::Settings s;
    s.under=static_cast<namplivi::tuner::Under>(in->under);s.wave=static_cast<namplivi::tuner::Wave>(in->wave);
    s.referenceHz=in->referenceHz;s.thresholdCents=in->thresholdCents;s.hysteresisMs=in->hysteresisMs;
    s.toneDb=in->toneDb;s.baseDb=in->baseDb;s.octaveOneDb=in->octaveOneDb;s.octaveTwoDb=in->octaveTwoDb;
    require(in->enabled<=1 && namplivi::tuner::playable(s),npl::tr("A setting of the tuner is out of range."));
    auto e=get(h);
    e->tuner.configure(s);e->tuner.enable(in->enabled!=0); }); }
NAMPLIVI_API int32_t namplivi_tuner_poll(uint64_t h,NampliviTunerReading* out,uint32_t size) { return guard([&] {
    require(out && (size==sizeof(NampliviTunerReading) || size==offsetof(NampliviTunerReading,played)),npl::tr("Incompatible tuner reading size."));
    auto e=get(h);const auto r=e->tuner.read();
    NampliviTunerReading value{};value.size=size;value.locked=r.locked;value.note=r.note;value.locks=r.locks;
    value.cents=r.cents;value.frequency=r.frequency;
    value.played=r.played;value.changed=r.changed;value.settledCents=r.settledCents;std::memcpy(out,&value,size); }); }
NAMPLIVI_API int32_t namplivi_sound_test(uint64_t h) { return guard([&] {
    auto e=get(h);require(e->running,npl::tr("Audio not configured."));e->testSound.ask(); }); }
NAMPLIVI_API int32_t namplivi_sound_test_alone(uint64_t h) { return guard([&] {
    auto e=get(h);require(e->running,npl::tr("Audio not configured."));
    // The output let out first: asked for under the mute, the sound would be dropped by a callback that
    // came in between. The chain stays silent, the suspension being there before the mute goes.
    e->suspended=true;e->muted=false;e->testSound.ask(true); }); }
NAMPLIVI_API int32_t namplivi_sound_test_playing(uint64_t h,uint32_t* playing) { return guard([&] {
    require(playing!=nullptr,npl::tr("Audio pointer missing."));*playing=get(h)->testSound.playing() ? 1 : 0; }); }
NAMPLIVI_API int32_t namplivi_suspend(uint64_t h,uint32_t value) { return guard([&] { require(value<=1,npl::tr("Invalid suspension state."));auto e=get(h);e->suspended=value!=0; }); }
NAMPLIVI_API int32_t namplivi_stop(uint64_t h) { return guard([&] { auto e=get(h);
    e->meter.cancelCurrent(namplivi::MeterReason::Stopped); // Before control can wait for an in-flight loader.
    e->muted=true;++e->wanted;std::lock_guard lock(e->control);e->stop(); }); }
NAMPLIVI_API int32_t namplivi_collect(uint64_t h) { return guard([&] { auto e=get(h);std::lock_guard lock(e->control);e->reclaim(); }); }
NAMPLIVI_API int32_t namplivi_offline(uint64_t h,double rate,uint32_t block) { return guard([&] {
    auto e=get(h);std::lock_guard lock(e->control);e->stop(namplivi::MeterReason::ConfigurationChanged);e->configure(rate,static_cast<int>(block),static_cast<int>(block));e->offline=true;
}); }
NAMPLIVI_API int32_t namplivi_offline_schedule(uint64_t h,uint32_t enabled) { return guard([&] {
    require(enabled<=1,npl::tr("Invalid bench mode."));auto e=get(h);std::lock_guard lock(e->control);
    require(e->offline && !e->running && !e->pending.load() && !e->arriving && !e->leaving && !e->retired.load(),npl::tr("Offline bench required with no exchange pending."));
    e->offlineScheduled=enabled!=0;
}); }
NAMPLIVI_API int32_t namplivi_open(uint64_t h,const char* data,uint32_t length) { return guard([&] {
    auto json=parse(data,length);auto e=get(h);std::lock_guard lock(e->control);e->stop(namplivi::MeterReason::ConfigurationChanged);
    try {
        std::lock_guard drivers(asioDrivers);
        e->type=makeType();e->asio=true;
        const auto driver=juce::String::fromUTF8(json.at("driver").get<std::string>().c_str());
        require(e->type->getDeviceNames(false).contains(driver),deviceMissing());
        // The input device, when it is not the output one.
        auto inputDevice=driver;
        if(const auto named=json.find("inputDevice");named!=json.end() && !named->is_null()) {
            inputDevice=juce::String::fromUTF8(named->get<std::string>().c_str());
#if !(defined(NAMPLIVI_COREAUDIO) && NAMPLIVI_COREAUDIO)
            // JUCE's ASIO device takes one driver's inputs and outputs together.
            require(inputDevice==driver,npl::tr("With an ASIO driver, the input cannot come from another device."));
#endif
            require(e->type->getDeviceNames(true).contains(inputDevice),deviceMissing());
        }
        e->inputName=inputDevice;
        e->device.reset(e->type->createDevice(driver,inputDevice));require(bool(e->device),npl::tr("The audio device could not be opened."));
        const auto failure=load(*e->device);require(failure.isEmpty(),failure.toStdString());
        // A driver without inputs plays with silence in.
        const bool input=!e->device->getInputChannelNames().isEmpty();
        e->inChannel=json.at("inputChannel");e->outLeft=json.at("outputLeft");e->outRight=json.at("outputRight");
        require(e->inChannel>=0 && e->inChannel<64 && e->outLeft>=0 && e->outLeft<64 && e->outRight>=0 && e->outRight<64,npl::tr("Namplivi can use only the first 64 channels of a device."));
        double requestedRate=json.at("sampleRate");int requestedFrames=json.at("requestedFrames");
        // An ASIO driver whose own settings are asked for keeps them.
        if(requestedRate==0)requestedRate=e->device->getCurrentSampleRate();
        const bool preferred=requestedFrames==0;
        require(std::isfinite(requestedRate) && requestedRate>=8000 && requestedRate<=192000 && (preferred || (requestedFrames>=32 && requestedFrames<=2048)),npl::tr("The sample rate must be between 8 and 192 kHz, and the period between 32 and 2048 samples."));
        require(!input || e->inChannel<e->device->getInputChannelNames().size(),npl::tr("The device does not have the chosen input channel."));
        require(e->outLeft<e->device->getOutputChannelNames().size() && e->outRight<e->device->getOutputChannelNames().size(),npl::tr("The device does not have the chosen output channels."));
        juce::BigInteger ins,outs;if(input) ins.setBit(e->inChannel);outs.setBit(e->outLeft);outs.setBit(e->outRight);
        auto opening=e->device->open(ins,outs,requestedRate,requestedFrames);require(opening.isEmpty(),opening.toStdString());
        // JUCE's ASIO device takes a preferred size that changed since it last read it for one the
        // driver's panel changed, and plays at it: a rate set by the open changes it too (measured:
        // FlexASIO at 44100 Hz played 882 frames for 256 asked). Opened again at that rate, the
        // size asked holds.
        if(!preferred && e->device->getCurrentBufferSizeSamples()!=requestedFrames
            && e->device->getAvailableBufferSizes().contains(requestedFrames)) {
            opening=e->device->open(ins,outs,requestedRate,requestedFrames);require(opening.isEmpty(),opening.toStdString());
        }
        e->preferredAtOpen=e->device->getDefaultBufferSize(); // Read again by the open, at its rate.
        const int physicalLeft=e->outLeft, physicalRight=e->outRight;
        e->inChannel=0;
        e->outLeft=namplivi::outputSlot(physicalLeft,physicalRight);
        e->outRight=namplivi::outputSlot(physicalRight,physicalLeft);
        if(const auto output=json.find("output");output!=json.end() && !output->is_null())openSeparate(*e,output->get<std::string>());
        e->setupWatch.emplace(driver,inputDevice);
        play(*e);
        require(e->device->isPlaying(),npl::tr("The device did not start."));
    } catch(...) { e->starting=false;e->stop();throw; }
}); }
static int32_t publishPlan(uint64_t h,const char* data,uint32_t length,uint64_t revision,const GivenFiles* files) { return guard([&] {
    auto e=get(h);std::lock_guard lock(e->control);
    // A chain refused silences the output, by the ordinary ramp; one given up for a newer one does not.
    struct Refusal { Engine& engine;uint64_t revision;bool committed=false;
        ~Refusal() { if(!committed && !engine.hosted && engine.wanted==revision)engine.suspended=true; } } transaction{*e,revision};
    auto board=parse(data,length);
    require(e->offline || e->running,npl::tr("Audio is stopped: the chain cannot be loaded."));checkRevision(*e,revision);e->reclaim();
    // A plan left unplayed by a cancellation makes room; only control reads the slot's plan, since the
    // audio thread takes it whole. Hosted, it waits for the new one to be ready: if that one is
    // refused, the plan waiting is still the chain to play.
    if(!e->hosted)if(auto* stale=e->pending.exchange(nullptr,std::memory_order_acq_rel)) {
        if(stale->revision!=revision)delete stale;
        else e->pending.store(stale,std::memory_order_release);
    }
    if(!e->hosted && e->pending.load(std::memory_order_acquire))throw Failure(npl::tr("The previous chain has not started playing yet."),NAMPLIVI_BUSY);
    require(e->meterPlanPublication!=UINT64_MAX,npl::tr("The engine has no chain number left."));
    auto next=compile(*e,board,revision,files);checkRevision(*e,revision);
    auto mailbox=next->parameters;
    mailbox->laneLevels=std::make_unique<namplivi::LaneLevel[]>(mailbox->ids.size());
    mailbox->notes=std::make_unique<std::atomic<int32_t>[]>(mailbox->ids.size());
    for(size_t i=0;i<mailbox->ids.size();++i)mailbox->notes[i].store(-1,std::memory_order_relaxed);
    mailbox->meterPublication=e->meterPlanPublication+1;mailbox->plan=next.get();
    // Allocate weak-cache entries before publishing. Failure cannot leave a half-committed plan.
    for(size_t i=0;i<next->nodes.size();++i)for(const auto& node:{next->nodes[i].node,next->nodes[i].ir,next->nodes[i].output})if(node) {
        e->nodeCache.insert_or_assign(Engine::cacheKey(mailbox->ids[i],mailbox->starts[i],node->signature),node);
    }
    e->nameCosts(mailbox);
    checkRevision(*e,revision);
    // Even an accepted same-revision publication replaces the prepared identity,
    // parameter mailbox and (offline) adapter. End observation before it is visible.
    // All fallible preparation/admission is complete. Control is the only pending
    // writer, and audio only removes it: the empty slot checked above stays empty.
    e->meter.cancelCurrent(namplivi::MeterReason::StructureChanged);
    e->meterPlanPublication=mailbox->meterPublication;
    const double tail=next->tailSeconds(next->values,e->hostTempo,e->hostRaise);
    if(e->offline && !e->offlineScheduled) { e->dropPlans();e->active=next.release();e->tail=tail;e->stats.appliedRevision=revision;e->fade=0;e->input.fill(0);e->inputRight.fill(0);e->output.fill(0);e->outputRight.fill(0);e->cursor=0;e->boundary.clear();e->telemetry.store(e->stats); }
    else {
        // Hosted, a plan the audio thread has not taken is replaced: only control writes the slot,
        // and whichever of the two exchanges gets the old plan owns it.
        if(e->hosted)delete e->pending.exchange(nullptr,std::memory_order_acq_rel);
        e->tail=tail;
        e->pending.store(next.release(),std::memory_order_release);
    }
    e->setParameterControl(std::move(mailbox));++e->planBuilds;
    transaction.committed=true;
}); }
NAMPLIVI_API int32_t namplivi_plan(uint64_t h,const char* data,uint32_t length,uint64_t revision) {
    return publishPlan(h,data,length,revision,nullptr);
}
NAMPLIVI_API int32_t namplivi_plan_files(uint64_t h,const char* data,uint32_t length,uint64_t revision,const NampliviFile* files,uint32_t count) {
    const GivenFiles given(files,files ? count : 0);
    return publishPlan(h,data,length,revision,&given);
}
NAMPLIVI_API int32_t namplivi_parameters(uint64_t h,const char* data,uint32_t length,uint64_t revision) { return guard([&] {
    const auto whole=parse(data,length);const auto& updates=nodesOf(whole);auto e=get(h);std::lock_guard lock(e->control);
    require(e->offline || e->running,npl::tr("Audio not configured."));checkRevision(*e,revision);
    auto& mailbox=e->parameterControl;
    require(mailbox && mailbox->revision==revision,npl::tr("These settings are for another chain than the one loaded."));
    require(updates.is_array() && updates.size()==mailbox->ids.size(),npl::tr("The settings of some items of the chain are missing."));
    ParameterFrame frame{};frame.sequence=mailbox->published+1;frame.volumeDb=volumeOf(whole,mailbox->volumeDb);
    require(frame.sequence!=0,npl::tr("The engine has no settings number left."));
    std::array<bool,32> seen{};
    for(const auto& item:updates) {
        require(item.is_object() && item.size()==2 && item.contains("id") && item.contains("parameters"),npl::tr("The settings of an item of the chain cannot be read."));
        const auto id=item.at("id").get<std::string>();
        const auto found=std::find(mailbox->ids.begin(),mailbox->ids.end(),id);
        require(found!=mailbox->ids.end(),npl::tr("This block or lane is not in the chain that is loaded."));
        const auto index=static_cast<size_t>(found-mailbox->ids.begin());
        require(!seen[index],npl::tr("The settings of the same item are given twice."));seen[index]=true;
        frame.nodes[index]=parameterValues(item.at("parameters"),mailbox->processors[index],mailbox->kinds[index]);
        if(mailbox->kinds[index]==0 && mailbox->processors[index]==DelayBlock) {
            const auto [input,rendered]=mailbox->delayChannels[index];
            require(namplivi::delayChannels(frame.nodes[index],input)==rendered,npl::tr("The chain must be loaded again to change the mode of this delay."));
        }
        if(mailbox->kinds[index]==0 && mailbox->processors[index]==ModulationBlock) {
            const auto [input,rendered]=mailbox->delayChannels[index];
            require(namplivi::modulationChannels(frame.nodes[index],input)==rendered,npl::tr("The chain must be loaded again to change the type of this modulation."));
        }
        if(mailbox->kinds[index]==0 && mailbox->processors[index]==PitchBlock)
            require(frame.nodes[index][namplivi::PitchWindowMs]==mailbox->pitchWindows[index],npl::tr("The chain must be loaded again to change the analysis of this pitch shifter."));
        if(mailbox->kinds[index]==0 && mailbox->processors[index]==NamBlock)
            require(frame.nodes[index][namplivi::IrEnabled]==0 || mailbox->irReady[index],npl::tr("No impulse response is ready for this block."));
    }
    mailbox->setNamLevels(frame.nodes,e->sound);
    checkRevision(*e,revision);e->meter.cancelCurrent(namplivi::MeterReason::ParametersChanged);
    if(mailbox->plan)e->tail=mailbox->plan->tailSeconds(frame,e->hostTempo,e->hostRaise);
    mailbox->latest.store(frame);mailbox->published=frame.sequence;mailbox->volumeDb=frame.volumeDb;
}); }
NAMPLIVI_API int32_t namplivi_sound_settings(uint64_t h,const char* data,uint32_t length) { return guard([&] {
    const auto sound=namplivi::soundSettings(parse(data,length));auto e=get(h);std::lock_guard lock(e->control);
    e->sound=sound;
    const auto& mailbox=e->parameterControl;
    if(!mailbox)return;
    // Control is the only writer, so that its read never meets a write.
    ParameterFrame frame{};require(mailbox->latest.load(frame),npl::tr("The settings are being changed."));
    const auto before=frame.nodes;mailbox->setNamLevels(frame.nodes,sound);
    if(frame.nodes==before)return;
    frame.sequence=mailbox->published+1;require(frame.sequence!=0,npl::tr("The engine has no settings number left."));
    e->meter.cancelCurrent(namplivi::MeterReason::ParametersChanged);
    if(mailbox->plan)e->tail=mailbox->plan->tailSeconds(frame,e->hostTempo,e->hostRaise);
    mailbox->latest.store(frame);mailbox->published=frame.sequence;
}); }
NAMPLIVI_API int32_t namplivi_parameter_poll(uint64_t h,NampliviParameterTelemetry* out,uint32_t size) { return guard([&] {
    require(out && size==sizeof(NampliviParameterTelemetry),npl::tr("Incompatible parameter telemetry size."));
    auto e=get(h);std::lock_guard lock(e->control);
    NampliviParameterTelemetry value{};value.size=sizeof(value);value.abi=1;value.modelLoads=e->modelLoads;value.planBuilds=e->planBuilds;
    if(auto& mailbox=e->parameterControl) {
        value.structureRevision=mailbox->revision;value.publishedSequence=mailbox->published;value.appliedSequence=mailbox->applied.load(std::memory_order_acquire);
    }
    *out=value;
}); }
NAMPLIVI_API int32_t namplivi_nam_meter_start(uint64_t h,const char* id,uint32_t length,uint64_t revision,uint64_t sequence,uint64_t* requestId) {
    return guard([&] {
        require(id && requestId && length>0 && length<=128,npl::tr("Invalid measurement identity or pointer."));
        const std::string nodeId(id,length);require(nodeId.find('\0')==std::string::npos,npl::tr("Measurement identity contains NUL."));
        (void)Json(nodeId).dump(); // strict UTF-8 validation, outside audio
        auto e=get(h);std::lock_guard lock(e->control);
        require(e->offline || e->running,npl::tr("Audio is stopped: nothing can be measured."));
        const auto& mailbox=e->parameterControl;require(bool(mailbox),npl::tr("No chain is loaded: nothing can be measured."));
        if(mailbox->revision!=revision || mailbox->published!=sequence || e->wanted.load()!=revision)
            throw Failure(npl::tr("The chain changed before the measurement."),NAMPLIVI_CANCELLED);
        const auto found=std::find(mailbox->ids.begin(),mailbox->ids.end(),nodeId);
        require(found!=mailbox->ids.end(),npl::tr("The block to measure is not in the chain."));
        const auto index=static_cast<size_t>(found-mailbox->ids.begin());
        require(mailbox->kinds[index]==0 && mailbox->processors[index]==NamBlock,npl::tr("Only a NAM block can be measured."));
        require(e->nextMeterId<namplivi::NamMeter::MaximumId && !e->meterFramesExhausted.load(),npl::tr("The engine has no measurement number left."));
        Engine::MeterControl next;auto& command=next.command;
        command.id=e->nextMeterId+1;command.configuration=e->configurationRevision;command.revision=revision;command.sequence=sequence;
        command.publication=mailbox->meterPublication;
        command.nodeIndex=static_cast<uint32_t>(index);command.target=static_cast<uint32_t>(std::ceil(namplivi::MeterSeconds*e->rate));
        command.channels={1,mailbox->namChannels[index][0],mailbox->namChannels[index][1]};
        command.availability={namplivi::MeterAvailability::Available,
            mailbox->namActive[index] ? namplivi::MeterAvailability::Available : namplivi::MeterAvailability::Bypassed,
            mailbox->namActive[index] ? namplivi::MeterAvailability::Available : namplivi::MeterAvailability::Bypassed};
        next.nodeId=nodeId;if(const auto& model=mailbox->models[index])next.modelHash=model->hash;next.rate=e->rate;next.source=e->hosted ? 2u : e->offline ? 1u : 3u;
        next.last.id=command.id;next.last.channels=command.channels;next.last.availability=command.availability;
        checkRevision(*e,revision);
        e->meterControl=std::move(next);e->nextMeterId=e->meterControl.command.id;
        e->meter.request(e->meterControl.command);*requestId=e->nextMeterId;
    });
}
NAMPLIVI_API int32_t namplivi_nam_meter_cancel(uint64_t h,uint64_t requestId) {return guard([&] {
    auto e=get(h);const auto current=namplivi::NamMeter::id(e->meter.status());
    require(requestId && requestId<=current,npl::tr("Invalid measurement identifier."));
    if(!e->meter.cancel(requestId,namplivi::MeterReason::UserCancelled))throw Failure(npl::tr("Another measurement replaced this one."),NAMPLIVI_CANCELLED);
});}
NAMPLIVI_API int32_t namplivi_nam_meter_poll(uint64_t h,char* out,uint32_t capacity,uint32_t* needed) {
    int result=NAMPLIVI_ERROR;const int status=guard([&] {
        auto e=get(h);std::lock_guard lock(e->control);const auto state=e->meterView();
        const auto& description=e->meterControl;const auto& command=description.command;const auto& values=description.last;
        Json snapshot={{"requestId",command.id},{"state",static_cast<uint32_t>(namplivi::NamMeter::state(state))},
            {"reason",static_cast<uint32_t>(namplivi::NamMeter::reason(state))},{"configurationRevision",command.configuration},
            {"structureRevision",command.revision},{"parameterSequence",command.sequence},{"sourceKind",description.source},
            {"nodeId",command.id ? Json(description.nodeId) : Json()},{"modelSha256",description.modelHash.empty() ? Json() : Json(description.modelHash)},
            {"sampleRate",command.id ? Json(description.rate) : Json()},{"targetFrames",command.target},
            {"firstFrame",values.firstFrame==UINT64_MAX ? Json() : Json(values.firstFrame)},{"framesObserved",values.frames},{"taps",Json::array()}};
        for(uint32_t t=0;t<3;++t) {
            Json channels=Json::array();
            for(uint32_t c=0;c<values.channels[t];++c) {
                const auto& v=values.data[t][c];
                channels.push_back({{"count",v.count},{"peak",v.count ? Json(v.peak) : Json()},{"rms",v.count ? Json(v.rms()) : Json()},
                    {"fullScaleCount",v.fullScaleCount},{"nonFiniteCount",v.nonFiniteCount},{"unpairedNonFiniteCount",v.unpairedNonFiniteCount}});
            }
            snapshot["taps"].push_back({{"tapId",t},{"availability",static_cast<uint32_t>(values.availability[t])},{"channels",channels}});
        }
        const auto text=snapshot.dump();require(text.size()<16384,npl::tr("Measurement too large."));result=textResult(text,out,capacity,needed);
    });return status==NAMPLIVI_OK ? result : status;
}
// The model of a plan's asset, to be measured apart from any chain.
static std::unique_ptr<nam::DSP> modelToMeasure(const char* json,uint32_t length) {
    const auto asset=parse(json,length);
    const auto file=readModel(asset,nullptr,[](uint64_t) {});
    auto dsp=buildModel(file.json);
    const double expected=dsp->GetExpectedSampleRate();
    require(expected==-1 || expected==namplivi::ReferenceRate,npl::tr("This NAM model is not made for 48 kHz, the only sample rate Namplivi plays models at."));
    return dsp;
}
NAMPLIVI_API int32_t namplivi_measure_model(const char* json,uint32_t length,NampliviModelLoudness* out,uint32_t size) { return guard([&] {
    require(out && size==sizeof(NampliviModelLoudness),npl::tr("Incompatible model loudness size."));
    const auto dsp=modelToMeasure(json,length);
    const auto measured=namplivi::measureLoudness(*dsp,namplivi::referenceRecording(),[] {});
    *out={sizeof(NampliviModelLoudness),namplivi::ReferenceVersion,static_cast<uint32_t>(measured.failure),0,measured.loudness.value_or(0)};
}); }
NAMPLIVI_API uint32_t namplivi_loudness_reference() {return namplivi::ReferenceVersion;}
NAMPLIVI_API int32_t namplivi_measure_alignment(const char* json,uint32_t length,NampliviModelAlignment* out,uint32_t size) { return guard([&] {
    require(out && size==sizeof(NampliviModelAlignment),npl::tr("Incompatible model alignment size."));
    const auto measured=namplivi::measureAlignment(*modelToMeasure(json,length),[] {});
    *out={sizeof(NampliviModelAlignment),namplivi::AlignmentMethod,static_cast<uint32_t>(measured.verdict),measured.inverted,measured.delayFrames};
}); }
NAMPLIVI_API uint32_t namplivi_alignment_method() {return namplivi::AlignmentMethod;}
NAMPLIVI_API int32_t namplivi_nam_output_info(uint64_t h,char* out,uint32_t capacity,uint32_t* needed) {
    int result=NAMPLIVI_ERROR;const int status=guard([&] {
        auto e=get(h);std::lock_guard lock(e->control);
        Json snapshot={{"structureRevision",0},{"publishedSequence",0},{"appliedSequence",0},{"nodes",Json::array()}};
        if(const auto& mailbox=e->parameterControl) {
            ParameterFrame frame{};
            if(!mailbox->latest.load(frame))throw Failure(npl::tr("The settings are being changed."),NAMPLIVI_BUSY);
            snapshot["structureRevision"]=mailbox->revision;snapshot["publishedSequence"]=mailbox->published;
            snapshot["appliedSequence"]=mailbox->applied.load(std::memory_order_acquire);
            auto number=[](const std::optional<double>& value) {return value ? Json(*value) : Json();};
            const auto namLevels=mailbox->namLevels(frame.nodes,e->sound);
            for(size_t i=0;i<mailbox->ids.size();++i)if(mailbox->kinds[i]==0 && mailbox->processors[i]==NamBlock) {
                const auto& levels=mailbox->modelLevels(i);const auto info=namplivi::normalizationInfo(levels);
                const auto& values=frame.nodes[i];
                const auto transmitted=namLevels.transmitted[i];
                const double target=values[namplivi::OutputGainDb]+namplivi::outputCorrection(values,info,transmitted);
                const auto reason=namplivi::normalizationReason(info);
                const Json measured=levels ? Json{{"reference",namplivi::ReferenceVersion},{"failure",static_cast<uint32_t>(levels->measured.failure)},
                    {"loudnessDb",levels->measured.loudness.value_or(0)}} : Json();
                const auto* alignment=mailbox->models[i] && mailbox->models[i]->alignment ? &*mailbox->models[i]->alignment : nullptr;
                const Json aligned=alignment ? Json{{"method",namplivi::AlignmentMethod},{"verdict",static_cast<uint32_t>(alignment->measured.verdict)},
                    {"delayFrames",alignment->measured.delayFrames},{"inverted",alignment->measured.inverted}} : Json();
                snapshot["nodes"].push_back({{"nodeId",mailbox->ids[i]},{"modelSha256",levels ? Json(mailbox->models[i]->hash) : Json()},
                    {"modelSubmodel",levels && levels->submodel ? Json(*levels->submodel) : Json()},
                    {"active",mailbox->namActive[i]},
                    {"normalization",{{"availability",static_cast<uint32_t>(info.availability)},{"loudnessDb",number(info.loudness)},{"correctionDb",number(info.correction)},
                        {"reason",reason.empty() ? Json() : Json(reason)},{"measured",measured},{"stored",levels && levels->stored}}},
                    {"alignment",{{"measured",aligned},{"stored",alignment && alignment->stored}}},
                    {"inputLevelDbu",levels ? number(levels->inputLevel) : Json()}, {"outputLevelDbu",levels ? number(levels->outputLevel) : Json()},
                    {"inputCalibrationDb",number(namLevels.input[i])},{"transmittedDb",number(transmitted)},
                    {"requestedMode",static_cast<uint32_t>(values[namplivi::OutputMode])},{"outputGainDb",values[namplivi::OutputGainDb]},{"targetGainDb",target}});
            }
        }
        const auto bytes=snapshot.dump();require(bytes.size()<65536,npl::tr("NAM output state too large."));
        result=textResult(bytes,out,capacity,needed);
    });return status==NAMPLIVI_OK ? result : status;
}
NAMPLIVI_API int32_t namplivi_poll(uint64_t h,NampliviTelemetry* out,uint32_t size) { return guard([&] {
    require(out && size==sizeof(NampliviTelemetry),npl::tr("Incompatible telemetry size."));auto e=get(h);
    NampliviTelemetry copy{};if(!e->telemetry.load(copy)) throw Failure(npl::tr("The engine is updating its readings."),NAMPLIVI_BUSY);
    copy.running=e->running;copy.muted=e->muted || e->suspended;*out=copy;
}); }
NAMPLIVI_API int32_t namplivi_levels(uint64_t h,uint32_t reader,NampliviLevels* out,uint32_t size) { return guard([&] {
    require(out && size==sizeof(NampliviLevels) && reader<namplivi::HeldPeak::Readers,npl::tr("Incompatible telemetry size."));auto e=get(h);
    *out={sizeof(NampliviLevels),1,e->inputLevel.clipped.get(),e->outputLevel.clipped.get(),e->inputLevel.peak.take(reader),
        e->outputLevel.peak.take(reader),e->loadPeak.take(reader),e->busySeconds.get(),e->playedSeconds.get()};
}); }
NAMPLIVI_API int32_t namplivi_lane_level(uint64_t h,const char* id,uint32_t length,NampliviLaneLevel* out,uint32_t size) { return guard([&] {
    require(out && size==sizeof(NampliviLaneLevel) && id && length>0,npl::tr("Incompatible telemetry size."));
    auto e=get(h);std::shared_ptr<ParameterMailbox> mailbox;
    {std::lock_guard lock(e->parameterPointer);mailbox=e->parameterControl;}
    const std::string_view lane(id,length);size_t index=0;
    while(mailbox && index<mailbox->ids.size() && mailbox->ids[index]!=lane)++index;
    require(mailbox && index<mailbox->ids.size() && mailbox->kinds[index]==2,npl::tr("This block or lane is not in the chain that is loaded."));
    const auto& level=mailbox->laneLevels[index];
    *out={sizeof(NampliviLaneLevel),1,level.frames.get(),level.energy.get()};
}); }
NAMPLIVI_API int32_t namplivi_harmonizer_note(uint64_t h,const char* id,uint32_t length,int32_t* note) { return guard([&] {
    require(note && id && length>0,npl::tr("Invalid harmonizer note request."));
    auto e=get(h);std::shared_ptr<ParameterMailbox> mailbox;
    {std::lock_guard lock(e->parameterPointer);mailbox=e->parameterControl;}
    const std::string_view block(id,length);size_t index=0;
    while(mailbox && index<mailbox->ids.size() && mailbox->ids[index]!=block)++index;
    require(mailbox && index<mailbox->ids.size() && mailbox->kinds[index]==0 && mailbox->processors[index]==HarmonizerBlock,npl::tr("This harmonizer is not in the chain that is loaded."));
    *note=mailbox->notes[index].load(std::memory_order_relaxed);
}); }
NAMPLIVI_API int32_t namplivi_block_costs(uint64_t h,char* out,uint32_t capacity,uint32_t* needed) {
    int result=NAMPLIVI_ERROR;const int status=guard([&] {
        auto e=get(h);namplivi::BlockCosts costs{};
        if(!e->blockCosts.load(costs))throw Failure(npl::tr("The engine is updating its readings."),NAMPLIVI_BUSY);
        Json blocks=Json::array();
        {
            std::lock_guard lock(e->costedMutex);
            const auto plan=std::find_if(e->costed.begin(),e->costed.end(),[&](const auto& named) {return named.publication==costs.publication;});
            if(plan!=e->costed.end())for(size_t i=0;i<plan->ids.size();++i)
                if(!plan->ids[i].empty())blocks.push_back({{"id",plan->ids[i]},{"share",costs.shares[i]}});
        }
        result=textResult(blocks.dump(),out,capacity,needed);
    });return status==NAMPLIVI_OK ? result : status;
}
NAMPLIVI_API int32_t namplivi_process(uint64_t h,const float* in,float* out,uint32_t frames) { return guard([&] {
    require(in && out && frames>0 && frames<=namplivi::MaximumDeviceFrames,npl::tr("Invalid buffers or size."));auto e=get(h);std::lock_guard lock(e->control);
    require(e->offline && !e->running,npl::tr("Injection available only without a device."));e->process(in,out,static_cast<int>(frames));
}); }
NAMPLIVI_API int32_t namplivi_process_stereo(uint64_t h,const float* in,float* left,float* right,uint32_t frames) { return guard([&] {
    require(in && left && right && frames>0 && frames<=namplivi::MaximumDeviceFrames,npl::tr("Invalid stereo buffers or size."));
    const auto l=reinterpret_cast<uintptr_t>(left),r=reinterpret_cast<uintptr_t>(right);
    require(l<r ? r-l>=frames*sizeof(float) : l-r>=frames*sizeof(float),npl::tr("The stereo outputs must be distinct."));
    auto e=get(h);std::lock_guard lock(e->control);
    require(e->offline && !e->running,npl::tr("Injection available only without a device."));e->process(in,left,static_cast<int>(frames),right);
}); }
NAMPLIVI_API int32_t namplivi_host_prepare(uint64_t h,double rate,uint32_t block) { return guard([&] {
    auto e=get(h);std::lock_guard lock(e->control);e->stop(namplivi::MeterReason::ConfigurationChanged);
    e->configure(rate,static_cast<int>(block),static_cast<int>(block));
    e->offline=true;e->offlineScheduled=true;e->hosted=true;e->suspended=false;e->muted=false;
}); }
NAMPLIVI_API int32_t namplivi_host_audio(uint64_t h,NampliviHostAudio** out) { return guard([&] {
    require(out!=nullptr,npl::tr("Audio pointer missing."));auto e=get(h);std::lock_guard lock(e->control);
    require(e->hosted,npl::tr("Engine not prepared for a host."));*out=reinterpret_cast<NampliviHostAudio*>(e.get());
}); }
NAMPLIVI_API void namplivi_host_render(NampliviHostAudio* audio,const float* in,const float* inRight,float* left,float* right,uint32_t frames) {
    if(!left || !right || frames==0)return;
    if(!audio || frames>namplivi::BoundaryMaximumFrames) {std::fill_n(left,frames,0.f);std::fill_n(right,frames,0.f);return;}
    reinterpret_cast<Engine*>(audio)->process(in,left,static_cast<int>(frames),right,false,in ? inRight : nullptr);
}
NAMPLIVI_API void namplivi_host_tempo(NampliviHostAudio* audio,double bpm) {
    if(!audio)return;
    reinterpret_cast<Engine*>(audio)->hostTempo.store(std::isfinite(bpm) && bpm>0 ? bpm : 0,std::memory_order_relaxed);
}
NAMPLIVI_API void namplivi_host_raise(NampliviHostAudio* audio,double decibels) {
    if(!audio)return;
    reinterpret_cast<Engine*>(audio)->hostRaise.store(std::isfinite(decibels) && decibels>0 ? decibels : 0,std::memory_order_relaxed);
}
NAMPLIVI_API int32_t namplivi_tail(uint64_t h,const NampliviTail** out) { return guard([&] {
    require(out!=nullptr,npl::tr("Audio pointer missing."));*out=reinterpret_cast<const NampliviTail*>(&get(h)->tail);
}); }
NAMPLIVI_API double namplivi_tail_seconds(const NampliviTail* tail) {
    return tail ? reinterpret_cast<const std::atomic<double>*>(tail)->load(std::memory_order_relaxed) : 0;
}
NAMPLIVI_API int32_t namplivi_input_channels(uint64_t h,uint32_t channels) { return guard([&] {
    require(channels==1 || channels==2,npl::tr("Invalid number of input channels."));
    auto e=get(h);std::lock_guard lock(e->control);e->inputChannels=channels;
}); }
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
namespace {
// A driver's own settings, which outlive the devices made of it, as an ASIO driver's do.
// resetRequested stands for the timer on which JUCE's ASIO device carries out a reset the driver
// asked for: closing the device stops it.
struct TestDriver {
    double rate;int frames;bool resetRequested=false;
};
// A device that does what a test tells it, as JUCE's devices do by themselves: stop, start again
// with other settings, or fail to. Like JUCE's ASIO device, it keeps the rate it was opened at
// when its driver changes by itself.
struct TestDevice final : juce::AudioIODevice {
    std::shared_ptr<TestDriver> driver;
    double rate;int frames;bool opened=true;juce::String failure;juce::AudioIODeviceCallback* callback=nullptr;
    explicit TestDevice(std::shared_ptr<TestDriver> d):AudioIODevice("Test","Test"),driver(std::move(d)),rate(driver->rate),frames(driver->frames) {}
    juce::StringArray getOutputChannelNames() override { return {"1","2"}; }
    juce::StringArray getInputChannelNames() override { return {"1"}; }
    juce::Array<double> getAvailableSampleRates() override { return {rate}; }
    juce::Array<int> getAvailableBufferSizes() override { return {frames}; }
    int getDefaultBufferSize() override { return frames; }
    juce::String open(const juce::BigInteger&,const juce::BigInteger&,double r,int f) override {
        if(r>0)driver->rate=r;
        rate=driver->rate;frames=f>0 ? f : driver->frames;opened=true;return {};
    }
    void close() override { opened=false;driver->resetRequested=false; }
    bool isOpen() override { return opened; }
    // As JUCE's ASIO device: the callback hears of the start before its first buffer.
    void start(juce::AudioIODeviceCallback* c) override { if(c) {c->audioDeviceAboutToStart(this);callback=c;} }
    void stop() override { auto* last=callback;callback=nullptr;if(last)last->audioDeviceStopped(); }
    bool isPlaying() override { return callback!=nullptr; }
    juce::String getLastError() override { return failure; }
    int getCurrentBufferSizeSamples() override { return frames; }
    double getCurrentSampleRate() override { return rate; }
    int getCurrentBitDepth() override { return 32; }
    juce::BigInteger getActiveOutputChannels() const override { juce::BigInteger b;b.setRange(0,2,true);return b; }
    juce::BigInteger getActiveInputChannels() const override { juce::BigInteger b;b.setBit(0);return b; }
    int getOutputLatencyInSamples() override { return 96; }
    int getInputLatencyInSamples() override { return 64; }
};
// The simulated driver's one device name, made into devices that share its settings.
struct TestDeviceType final : juce::AudioIODeviceType {
    std::shared_ptr<TestDriver> driver;
    explicit TestDeviceType(std::shared_ptr<TestDriver> d):AudioIODeviceType("Test"),driver(std::move(d)) {}
    void scanForDevices() override {}
    juce::StringArray getDeviceNames(bool) const override { return {"Test"}; }
    int getDefaultDeviceIndex(bool) const override { return 0; }
    int getIndexOfDevice(juce::AudioIODevice*,bool) const override { return 0; }
    bool hasSeparateInputsAndOutputs() const override { return false; }
    juce::AudioIODevice* createDevice(const juce::String&,const juce::String&) override { return new TestDevice(driver); }
};
// Empty when `device` is not the test's.
std::optional<bool> testResetPending(juce::AudioIODevice& device) {
    if(auto* test=dynamic_cast<TestDevice*>(&device))return test->driver->resetRequested;
    return std::nullopt;
}
TestDevice* testDevice(Engine& e) {
    std::lock_guard lock(e.control);
    auto* device=dynamic_cast<TestDevice*>(e.device.get());require(device!=nullptr,"No test device open.");
    return device;
}
}
NAMPLIVI_API int32_t namplivi_test_device_open(uint64_t h,double rate,uint32_t frames) { return guard([&] {
    auto e=get(h);std::lock_guard lock(e->control);e->stop(namplivi::MeterReason::ConfigurationChanged);
    require(frames>0 && frames<=namplivi::MaximumDeviceFrames,"Test period out of range.");
    e->device=std::make_unique<TestDevice>(std::make_shared<TestDriver>(TestDriver{rate,static_cast<int>(frames)}));e->asio=false;
    e->inChannel=0;e->outLeft=0;e->outRight=1;
    play(*e);
}); }
NAMPLIVI_API int32_t namplivi_test_separate_open(uint64_t h,double rate,uint32_t frames,double outputRate,uint32_t outputFrames) { return guard([&] {
    auto e=get(h);std::lock_guard lock(e->control);e->stop(namplivi::MeterReason::ConfigurationChanged);
    require(frames>0 && frames<=namplivi::MaximumDeviceFrames && outputFrames>0 && outputFrames<=namplivi::DriftFifo::MaximumPull && outputRate>=8000,"Test period out of range.");
    e->device=std::make_unique<TestDevice>(std::make_shared<TestDriver>(TestDriver{rate,static_cast<int>(frames)}));e->asio=false;
    e->inChannel=0;e->outLeft=0;e->outRight=1;
    auto separate=std::make_unique<Engine::Separate>();
    separate->name="Test";separate->format="float32 2 ch";separate->rate=outputRate;separate->frames=outputFrames;separate->endpointLatency=outputFrames;
    separate->fifo.prepare(rate,outputRate,frames,outputFrames);
    {std::lock_guard text(e->separateMutex);e->separate=std::move(separate);}
    play(*e);
}); }
NAMPLIVI_API int32_t namplivi_test_separate_wasapi(uint64_t h,double rate,uint32_t frames,const char* name,uint32_t length) { return guard([&] {
    auto e=get(h);std::lock_guard lock(e->control);e->stop(namplivi::MeterReason::ConfigurationChanged);
    require(frames>0 && frames<=namplivi::MaximumDeviceFrames && name && length,"Test period out of range.");
    e->device=std::make_unique<TestDevice>(std::make_shared<TestDriver>(TestDriver{rate,static_cast<int>(frames)}));e->asio=false;
    e->inChannel=0;e->outLeft=0;e->outRight=1;
    try {
        openSeparate(*e,std::string(name,length));
        play(*e);
    } catch(...) { e->starting=false;e->stop();throw; }
}); }
NAMPLIVI_API int32_t namplivi_test_output_render(uint64_t h,float* left,float* right,uint32_t frames) { return guard([&] {
    require(left && right && frames>0 && frames<=namplivi::DriftFifo::MaximumPull,"Invalid test buffers.");
    auto e=get(h);std::lock_guard lock(e->control);require(e->separate!=nullptr,"No separate output open.");
    e->separate->fifo.pull(left,right,frames,e->muted.load());
}); }
NAMPLIVI_API int32_t namplivi_test_wasapi_shared(const char* name,uint32_t length,char* out,uint32_t cap,uint32_t* needed) {
    int result=NAMPLIVI_ERROR;int status=guard([&] {
        require(name && length,"Name missing.");
        namplivi::WasapiOutput output(std::string(name,length));
        const Json format{{"rate",output.rate()},{"frames",output.frames()},{"bufferFrames",output.bufferFrames()},
            {"streamLatency",output.streamLatency()},{"latency",output.latency()},{"format",output.format()}};
        result=textResult(format.dump(),out,cap,needed);
    });return status==NAMPLIVI_OK ? result : status;
}
NAMPLIVI_API int32_t namplivi_test_driver_open(uint64_t h,double rate,uint32_t frames) { return guard([&] {
    auto e=get(h);std::lock_guard lock(e->control);e->stop(namplivi::MeterReason::ConfigurationChanged);
    require(frames>0 && frames<=namplivi::MaximumDeviceFrames,"Test period out of range.");
    e->type=std::make_unique<TestDeviceType>(std::make_shared<TestDriver>(TestDriver{rate,static_cast<int>(frames)}));e->asio=true;
    e->device.reset(e->type->createDevice("Test","Test"));
    e->device->open(e->device->getActiveInputChannels(),e->device->getActiveOutputChannels(),rate,static_cast<int>(frames));
    e->preferredAtOpen=e->device->getDefaultBufferSize();
    e->inChannel=0;e->outLeft=0;e->outRight=1;
    play(*e);
}); }
NAMPLIVI_API int32_t namplivi_test_device_render(uint64_t h,const float* input,float* left,float* right,uint32_t frames,uint32_t outputs) { return guard([&] {
    require(input && left && frames>0 && frames<=namplivi::MaximumDeviceFrames && outputs>=1 && outputs<=2 && (outputs==1 || right),"Invalid test buffers.");
    auto e=get(h);auto* device=testDevice(*e);
    float* outs[]{left,right};const float* ins[]{input};
    if(device->callback)device->callback->audioDeviceIOCallbackWithContext(ins,1,outs,static_cast<int>(outputs),static_cast<int>(frames),{});
    else {std::fill_n(left,frames,0.f);if(outputs==2)std::fill_n(right,frames,0.f);}
}); }
NAMPLIVI_API int32_t namplivi_test_device_event(uint64_t h,uint32_t event,double rate,uint32_t frames,const char* text,uint32_t length) { return guard([&] {
    require(event<=4 && (length==0 || text),"Invalid test event.");
    const auto words=juce::String::fromUTF8(text ? text : "",static_cast<int>(length));
    auto e=get(h);auto* device=testDevice(*e);
    switch(event) {
    case 0: // JUCE's reset: stop, open again with the driver's settings, start the same callback.
        device->stop();device->rate=rate;device->frames=static_cast<int>(frames);device->opened=true;device->failure={};
        device->start(e.get());break;
    case 1: // A reset whose reopening fails: JUCE still starts the callback, the device closed.
        device->stop();device->opened=false;device->failure=words;device->start(e.get());break;
    case 2: e->audioDeviceError(words);break;
    case 3: device->stop();device->opened=false;break; // A device gone: JUCE stops it.
    case 4: device->driver->rate=rate;device->driver->frames=static_cast<int>(frames);device->driver->resetRequested=true;break;
    }
}); }
NAMPLIVI_API int32_t namplivi_hold_control(uint64_t h,void (*held)(void*),void* context) { return guard([&] {
    require(held!=nullptr,"Function missing.");
    auto e=get(h);std::lock_guard control(e->control);std::lock_guard table(enginesMutex);
    held(context);
}); }
NAMPLIVI_API int32_t namplivi_test_listing(uint64_t h,void (*listing)(void*),void* context) { return guard([&] {
    auto e=get(h);std::lock_guard control(e->control);e->listing=listing;e->listingContext=context;
}); }
NAMPLIVI_API uint64_t namplivi_test_plans() { return Plan::held; }
NAMPLIVI_API int32_t namplivi_test_message_manager(void) { return juce::MessageManager::getInstanceWithoutCreating()!=nullptr ? 1 : 0; }
NAMPLIVI_API int32_t namplivi_test_device_tap(uint64_t h,void (*tap)(void*,const float*,float*,float*,int),void* context) { return guard([&] {
    auto e=get(h);std::lock_guard control(e->control);
    require(!e->running && !e->device,"A device is open.");
    e->tap=tap;e->tapContext=context;
}); }
#endif
