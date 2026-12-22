#pragma once
#include "../processing_node.h"
#include "text.h"
#include <cmath>
#include <memory>
#include <stdexcept>
#include <utility>
#include <string_view>

// The modulation block: chorus, three-voice chorus, flanger, phaser, vibrato and tremolo, written for this
// project from textbook circuits and published models (references in modulation.cpp).
namespace namplivi {
enum ModulationType : uint32_t { ModulationChorus=0,ModulationThreeVoiceChorus=1,ModulationFlanger=2,ModulationPhaser=3,ModulationVibrato=4,
    ModulationOpticalTremolo=5,ModulationBiasTremolo=6,ModulationHarmonicTremolo=7 };
inline constexpr uint32_t ModulationParameterCount=11;
inline constexpr double ModulationPhaserStages[]{4,6,8,12};
// The longest delay a line holds, whatever the settings ask: a read past it is clamped.
inline constexpr double ModulationMaximumDelayMs=45;
inline constexpr uint64_t ModulationInstanceMemoryBytes=256ULL*1024;
inline constexpr uint64_t ModulationMaximumPlanMemoryBytes=32*ModulationInstanceMemoryBytes;
inline constexpr uint64_t ModulationMaximumLiveMemoryBytes=2*ModulationMaximumPlanMemoryBytes;
inline ModulationParameterSlot modulationParameterSlot(std::string_view id) {
    if(id=="modulation.type")return ModulationTypeIndex;
    if(id=="modulation.rate.hz")return ModulationRateHz;
    if(id=="modulation.depth.percent")return ModulationDepthPercent;
    if(id=="modulation.mix.percent")return ModulationMixPercent;
    if(id=="modulation.feedback.percent")return ModulationFeedbackPercent;
    if(id=="modulation.manual.ms")return ModulationManualMs;
    if(id=="modulation.stages")return ModulationStagesIndex;
    if(id=="modulation.width.percent")return ModulationWidthPercent;
    if(id=="modulation.age.percent")return ModulationAgePercent;
    if(id=="modulation.drive.percent")return ModulationDrivePercent;
    if(id=="modulation.compander.percent")return ModulationCompanderPercent;
    throw std::invalid_argument(npl::tr("Unknown modulation setting."));
}
// The application bounds every setting; the engine refuses only what it cannot play: a value that
// is not finite, a type or a number of stages it does not have.
inline bool validModulationParameters(const NodeParameters& values) noexcept {
    for(uint32_t slot=0;slot<ModulationParameterCount;++slot)if(!std::isfinite(values[slot]))return false;
    const auto choice=[&](uint32_t slot,double last) {return values[slot]>=0 && values[slot]<=last && values[slot]==std::floor(values[slot]);};
    return choice(ModulationTypeIndex,ModulationHarmonicTremolo) && choice(ModulationStagesIndex,std::size(ModulationPhaserStages)-1);
}
// The two choruses render two channels, a stereo image of their voices; the other types
// keep the channels they receive. A change between the two needs a new plan.
inline uint32_t modulationChannels(const NodeParameters& values,uint32_t input) noexcept {
    return values[ModulationTypeIndex]==ModulationChorus || values[ModulationTypeIndex]==ModulationThreeVoiceChorus ? 2 : input;
}
inline bool validModulationPreparation(const PrepareSpec& spec) noexcept {
    return std::isfinite(spec.sampleRate) && spec.sampleRate>=8000 && spec.sampleRate<=192000
        && spec.maxBlockFrames>=32 && spec.maxBlockFrames<=MaxBlockFrames && spec.channels>=1 && spec.channels<=2;
}
// The two delay lines' samples, the bulk of an instance's memory.
inline uint64_t modulationLineFrames(double sampleRate) noexcept {
    return static_cast<uint64_t>(std::ceil(ModulationMaximumDelayMs/1000*sampleRate))+8;
}
inline uint64_t modulationLineBytes(const PrepareSpec& spec) noexcept {
    return 2*modulationLineFrames(spec.sampleRate)*sizeof(double);
}
inline void admitModulationPlanMemory(uint64_t& bytes) {
    if(bytes>ModulationMaximumPlanMemoryBytes-ModulationInstanceMemoryBytes)
        throw std::invalid_argument(npl::tr("This chain has too many modulations. Remove one."));
    bytes+=ModulationInstanceMemoryBytes;
}
struct ModulationMemoryBudget {uint64_t used=0;}; // One Engine; control thread only.
class ModulationMemoryLease {
    std::shared_ptr<ModulationMemoryBudget> budget;
public:
    explicit ModulationMemoryLease(std::shared_ptr<ModulationMemoryBudget> owner):budget(std::move(owner)) {
        if(!budget || budget->used>ModulationMaximumLiveMemoryBytes-ModulationInstanceMemoryBytes)
            throw std::invalid_argument(npl::tr("Too many modulations are loading at once. Try again."));
        budget->used+=ModulationInstanceMemoryBytes;
    }
    ~ModulationMemoryLease() {budget->used-=ModulationInstanceMemoryBytes;}
    ModulationMemoryLease(const ModulationMemoryLease&)=delete;
    ModulationMemoryLease& operator=(const ModulationMemoryLease&)=delete;
};
struct PreparedModulation {
    // Destruction order: processor first, reservation last.
    std::shared_ptr<ModulationMemoryLease> memory;
    std::unique_ptr<ProcessingNode> processor;
};
template<class Factory> PreparedModulation prepareModulation(const PrepareSpec& spec,const NodeParameters& values,
    const std::shared_ptr<ModulationMemoryBudget>& budget,Factory factory) {
    if(!validModulationPreparation(spec) || modulationLineBytes(spec)>ModulationInstanceMemoryBytes || !validModulationParameters(values))
        throw std::invalid_argument(npl::tr("The modulation could not be prepared with these settings."));
    PreparedModulation result;result.memory=std::make_shared<ModulationMemoryLease>(budget);
    result.processor=factory(spec,values);
    if(!result.processor || result.processor->latencyFrames()!=0)
        throw std::invalid_argument(npl::tr("The modulation could not be created, or it adds latency."));
    return result;
}
}

namespace namplivi::effects {
// Implemented in effects/modulation.cpp. 8..192 kHz, 32..256 frames; prepared with the channels it
// renders (modulationChannels), it reads one or two. latencyFrames()==0. No allocation, lock or I/O
// in process: the delay lines are allocated here.
std::unique_ptr<ProcessingNode> createModulation(const PrepareSpec&,const NodeParameters& initial);
}
