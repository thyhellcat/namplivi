#pragma once
#include "processing_node.h"
#include "text.h"
#include "gain.h"
#include "balanced_mix.h"
#include "loudness.h"
#include "nam_meter.h"
#include "sound_settings.h"
#include <optional>
#include <stdexcept>

namespace namplivi {
enum class NormalizationAvailability : uint32_t { Available=0,ModelNotPrepared=1,MeasurementFailed=2,CorrectionOutOfRange=3 };
// What the engine knows of a prepared model's levels: its loudness on the reference recording, or
// why it could not be measured; its calibration, as its file declares it.
struct ModelLevels {
    LoudnessMeasurement measured;
    std::optional<double> inputLevel,outputLevel;
    // The size of a container, as the plan names it; none for an ordinary model or the default size.
    std::optional<int64_t> submodel;
    // The plan carried the measurement: the engine made none.
    bool stored=false;
};
struct NormalizationInfo {
    NormalizationAvailability availability=NormalizationAvailability::ModelNotPrepared;
    std::optional<double> loudness,correction;
    MeasurementFailure failure=MeasurementFailure::None;
};
inline NormalizationInfo normalizationInfo(const std::optional<ModelLevels>& model) {
    if(!model)return {};
    const auto& measured=model->measured;
    if(!measured.loudness)return {NormalizationAvailability::MeasurementFailed,{},{},measured.failure};
    const double value=*measured.loudness,correction=NormalizedTarget-value;
    if(correction< -60 || correction>60 || !std::isfinite(correction))
        return {NormalizationAvailability::CorrectionOutOfRange,value,{}};
    return {NormalizationAvailability::Available,value,correction};
}
// The gain, in dB, before a model that the interface's signal enters: the interface's maximum less the
// level the model declares for the same maximum. None without either, nor past 60 dB, where one of the
// two is no level of an instrument's input.
inline std::optional<double> inputCalibration(const SoundSettings& sound,const std::optional<ModelLevels>& model) {
    if(!sound.inputMaximumDbu || !model || !model->inputLevel)return {};
    const double gain=*sound.inputMaximumDbu-*model->inputLevel;
    if(!std::isfinite(gain) || std::abs(gain)>60)return {};
    return gain;
}
// The gain, in dB, after a model that plays into another one: the level it declares for its own maximum
// less the interface's, so that what leaves it is to the interface's maximum what the guitar is, and
// the next model's input calibration brings it to that model. The same bound as before a model.
inline std::optional<double> transmittedLevel(const SoundSettings& sound,const std::optional<ModelLevels>& model) {
    if(!sound.inputMaximumDbu || !model || !model->outputLevel)return {};
    const double gain=*model->outputLevel-*sound.inputMaximumDbu;
    if(!std::isfinite(gain) || std::abs(gain)>60)return {};
    return gain;
}
// Why Normalized cannot correct a prepared model; empty when it can.
inline std::string normalizationReason(const NormalizationInfo& info) {
    if(info.availability==NormalizationAvailability::CorrectionOutOfRange)
        return npl::tr("This model is much too loud or much too quiet to be corrected.");
    if(info.failure==MeasurementFailure::Silent)
        return npl::tr("This model stayed silent when Namplivi tested it.");
    if(info.failure==MeasurementFailure::NotFinite)
        return npl::tr("This model gave a faulty sound when Namplivi tested it.");
    return {};
}
// The gain, in dB, a NAM block's model gets on top of the user's output gain. `transmitted`, the level
// the block gives the next model (transmittedLevel), takes the place of its mode, Raw as Normalized:
// the next model's input calibration expects that level. Otherwise a block that asks for Normalized
// without an available correction plays Raw: one unusual model never takes the whole chain down, and
// namplivi_nam_output_info gives the reason.
inline double outputCorrection(const NodeParameters& values,const NormalizationInfo& info,std::optional<double> transmitted) {
    if(transmitted)return *transmitted;
    return values[OutputMode]==1 ? info.correction.value_or(0) : 0;
}
// Control-only derivation. The public JSON schema never accepts OutputCoefficient.
inline void prepareOutputParameters(NodeParameters& values,const NormalizationInfo& info,std::optional<double> transmitted={}) {
    const double total=values[OutputGainDb]+outputCorrection(values,info,transmitted);
    if(!std::isfinite(total) || total< -100 || total>100)throw std::invalid_argument(npl::tr("The total output gain of a NAM block is out of range."));
    values[OutputCoefficient]=std::pow(10.0,total/20);
    if(!std::isfinite(values[OutputCoefficient]))throw std::invalid_argument(npl::tr("The total output gain of a NAM block is not a usable number."));
}
// A NAM block's last stage: its output gain, then its mix with the block's own input, by the law of
// the other blocks' mixes. Without that input it plays its own sound alone.
class NamOutputStage final : public ProcessingNode {
    static PrepareSpec checked(PrepareSpec spec) {
        if(!std::isfinite(spec.sampleRate) || spec.sampleRate<8000 || spec.sampleRate>192000 || spec.channels<1 || spec.channels>2
            || spec.maxBlockFrames<32 || spec.maxBlockFrames>MaxBlockFrames)throw std::invalid_argument(npl::tr("The output of the NAM block could not be prepared."));
        return spec;
    }
    static double checkedCoefficient(double value) {
        if(!std::isfinite(value) || value<1e-5 || value>1e5)throw std::invalid_argument(npl::tr("The output gain of the NAM block could not be prepared."));return value;
    }
    PrepareSpec spec;
    SmoothedGain gain,mix;
public:
    NamOutputStage(PrepareSpec prepared,double coefficient,double mixPercent=100)
        :spec(checked(prepared)),gain(checkedCoefficient(coefficient),spec.sampleRate),mix(mixPercent/100,spec.sampleRate) {}
    Memory memory() const noexcept override {return Memory::None;}
    Tail tail(const NodeParameters& values,const TailQuery&) const noexcept override {return {0,tailDecibels(values[OutputCoefficient])};}
    bool process(const ProcessBlock& block,const NodeParameters& values) noexcept override {
        return processImpl<false>(block,values,nullptr,nullptr);
    }
    bool processObserved(const ProcessBlock& block,const NodeParameters& values,MeterBlock& meter) noexcept {
        return processImpl<true>(block,values,nullptr,&meter);
    }
    // dry: what entered the block, on the block's channels; meter: null, nothing measured.
    bool processMixed(const ProcessBlock& block,const NodeParameters& values,const double* const* dry,MeterBlock* meter) noexcept {
        return meter ? processImpl<true>(block,values,dry,meter) : processImpl<false>(block,values,dry,nullptr);
    }
private:
    template<bool Observe> bool processImpl(const ProcessBlock& block,const NodeParameters& values,const double* const* dry,MeterBlock* meter) noexcept {
        const double target=values[OutputCoefficient];
        if(block.channels!=spec.channels || block.frames>spec.maxBlockFrames || !block.input || !block.output
            || !std::isfinite(target) || target<1e-5 || target>1e5)return false;
        for(uint32_t c=0;c<block.channels;++c)if(!block.input[c] || !block.output[c])return false;
        if(dry && !(values[NamMixPercent]>=0 && values[NamMixPercent]<=100))return false;
        gain.setTarget(target);if(dry)mix.setTarget(values[NamMixPercent]/100);
        for(uint32_t frame=0;frame<block.frames;++frame) {
            const double coefficient=gain.next(),share=dry ? mix.next() : 1;
            for(uint32_t c=0;c<block.channels;++c) {
                const double wet=block.input[c][frame]*coefficient,value=dry ? balancedMix(dry[c][frame],wet,share) : wet;
                if constexpr(Observe)meter->sample(2,c,frame,value);
                if(!std::isfinite(wet) || !std::isfinite(value))return false;
                block.output[c][frame]=value;
            }
        }
        return true;
    }
};
}
