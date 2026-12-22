#pragma once
#include "processing_node.h"
#include "text.h"
#include <algorithm>
#include <array>
#include <cmath>
#include <memory>
#include <stdexcept>
#include <string_view>
#include <utility>

namespace namplivi {
// A line holds the longest time plus the longest spread, on each side.
inline constexpr uint64_t DelayInstanceMemoryBytes=12ULL*1024*1024;
inline constexpr uint64_t DelayMaximumPlanMemoryBytes=32*DelayInstanceMemoryBytes;
inline constexpr uint64_t DelayMaximumLiveMemoryBytes=64*DelayInstanceMemoryBytes;
inline constexpr double DelayMaximumTimeMs=2000,DelayMaximumSpreadMs=1000;
enum DelayMode : uint32_t { DelayNormal=0,DelayPingPong=1,DelayOffset=2 };
inline constexpr uint32_t DelayModeCount=3;
// Tempo sync's note values, in quarter notes: whole, dotted half, half, half triplet, and so on to
// the thirty-second.
inline constexpr std::array<double,14> DelayDivisionBeats{4,3,2,4./3,1.5,1,2./3,.75,.5,1./3,.375,.25,1./6,.125};
// A low cut at or under 20 Hz, or a high cut at or over 20 kHz, is out of the path.
inline constexpr double DelayLowCutOff=20,DelayHighCutOff=20000;
// The engine holds no default and no bound of a delay setting: a plan or an update carries all of
// them, bounded by the application.
inline constexpr uint32_t DelayParameterCount=22;
// The time the delay plays: its own, or the note value at the host's tempo, else at its own,
// within the line: from 1 ms to its end.
inline double delayTimeMs(const NodeParameters& values,double hostTempo) noexcept {
    if(values[DelaySync]==0)return std::clamp(values[DelayTimeMs],1.,DelayMaximumTimeMs);
    const double tempo=std::isfinite(hostTempo) && hostTempo>0 ? hostTempo : values[DelayTempoBpm];
    const double ms=DelayDivisionBeats[static_cast<size_t>(values[DelayDivision])]*60000/tempo;
    return std::clamp(ms,1.,DelayMaximumTimeMs);
}
// Offset's spread, within what the line holds past the longest time.
inline double delaySpreadMs(const NodeParameters& values) noexcept {
    return std::clamp(values[DelaySpreadMs],0.,DelayMaximumSpreadMs);
}
inline DelayParameterSlot delayParameterSlot(std::string_view id) {
    if(id=="delay.time.ms")return DelayTimeMs;
    if(id=="delay.feedback.percent")return DelayFeedbackPercent;
    if(id=="delay.mix.percent")return DelayMixPercent;
    if(id=="delay.mode")return DelayModeIndex;
    if(id=="delay.width.percent")return DelayWidthPercent;
    if(id=="delay.right.first")return DelayRightFirst;
    if(id=="delay.spread.ms")return DelaySpreadMs;
    if(id=="delay.right.ahead")return DelayRightAhead;
    if(id=="delay.sync")return DelaySync;
    if(id=="delay.division")return DelayDivision;
    if(id=="delay.tempo.bpm")return DelayTempoBpm;
    if(id=="delay.lowcut.hz")return DelayLowCutHz;
    if(id=="delay.highcut.hz")return DelayHighCutHz;
    if(id=="delay.low.hz")return DelayLowShelfHz;
    if(id=="delay.low.db")return DelayLowShelfDb;
    if(id=="delay.mid.hz")return DelayMidHz;
    if(id=="delay.mid.db")return DelayMidDb;
    if(id=="delay.mid.q")return DelayMidQ;
    if(id=="delay.high.hz")return DelayHighShelfHz;
    if(id=="delay.high.db")return DelayHighShelfDb;
    if(id=="delay.model.input.db")return DelayModelInputDb;
    if(id=="delay.model.output.db")return DelayModelOutputDb;
    throw std::invalid_argument(npl::tr("Unknown delay setting."));
}
// The engine refuses only what it cannot play: a value that is not finite, a mode, a note value or
// a switch it does not have, a tempo or a filter that cannot be computed, and a feedback of 100 %
// or more, which never dies away.
inline bool validDelayParameters(const NodeParameters& values) noexcept {
    for(uint32_t slot=0;slot<DelayParameterCount;++slot)if(!std::isfinite(values[slot]))return false;
    const auto flag=[&](uint32_t slot) {return values[slot]==0 || values[slot]==1;};
    const auto choice=[&](uint32_t slot,double count) {return values[slot]>=0 && values[slot]<count && std::floor(values[slot])==values[slot];};
    return choice(DelayModeIndex,DelayModeCount) && choice(DelayDivision,DelayDivisionBeats.size())
        && flag(DelayRightFirst) && flag(DelayRightAhead) && flag(DelaySync)
        && values[DelayTempoBpm]>0 && std::abs(values[DelayFeedbackPercent])<100
        && values[DelayLowCutHz]>0 && values[DelayHighCutHz]>0 && values[DelayLowShelfHz]>0 && values[DelayMidHz]>0
        && values[DelayMidQ]>0 && values[DelayHighShelfHz]>0;
}
// The channels a delay renders: Ping-pong and Offset make stereo out of mono; Normal keeps the input's.
inline uint32_t delayChannels(const NodeParameters& values,uint32_t input) noexcept {
    return values[DelayModeIndex]==DelayNormal ? input : 2;
}
inline uint64_t delayLineBytes(const PrepareSpec& spec) {
    if(!std::isfinite(spec.sampleRate) || spec.sampleRate<8000 || spec.sampleRate>192000
        || spec.maxBlockFrames<32 || spec.maxBlockFrames>MaxBlockFrames || spec.channels<1 || spec.channels>2)
        throw std::invalid_argument(npl::tr("The delay could not be prepared."));
    return (static_cast<uint64_t>(std::ceil((DelayMaximumTimeMs+DelayMaximumSpreadMs)/1000*spec.sampleRate))+2)*spec.channels*sizeof(double);
}
inline void admitDelayPlanMemory(uint64_t& bytes) {
    if(bytes>DelayMaximumPlanMemoryBytes-DelayInstanceMemoryBytes)throw std::invalid_argument(npl::tr("This chain has too many delays. Remove one."));
    bytes+=DelayInstanceMemoryBytes;
}
struct DelayMemoryBudget {uint64_t used=0;}; // One Engine; control thread only.
class DelayMemoryLease {
    std::shared_ptr<DelayMemoryBudget> budget;
public:
    explicit DelayMemoryLease(std::shared_ptr<DelayMemoryBudget> owner):budget(std::move(owner)) {
        if(!budget || budget->used>DelayMaximumLiveMemoryBytes-DelayInstanceMemoryBytes)
            throw std::invalid_argument(npl::tr("Too many delays are loading at once. Try again."));
        budget->used+=DelayInstanceMemoryBytes;
    }
    ~DelayMemoryLease() {budget->used-=DelayInstanceMemoryBytes;}
    DelayMemoryLease(const DelayMemoryLease&)=delete;
    DelayMemoryLease& operator=(const DelayMemoryLease&)=delete;
};
struct PreparedDelay {
    // Destruction order: processor first, reservation last. No audio ownership.
    std::shared_ptr<DelayMemoryLease> memory;
    std::unique_ptr<ProcessingNode> processor;
};
// Specific delay admission seam. Production passes createDelay; contract tests
// may pass explicitly named test doubles without exporting a Delay capability.
template<class Factory> PreparedDelay prepareDelay(const PrepareSpec& spec,const NodeParameters& values,
    const std::shared_ptr<DelayMemoryBudget>& budget,Factory factory) {
    if(delayLineBytes(spec)>DelayInstanceMemoryBytes || !validDelayParameters(values))
        throw std::invalid_argument(npl::tr("The delay could not be prepared: a setting is out of range, or it needs too much memory."));
    PreparedDelay result;result.memory=std::make_shared<DelayMemoryLease>(budget);
    result.processor=factory(spec,values);
    if(!result.processor || result.processor->latencyFrames()!=0)
        throw std::invalid_argument(npl::tr("The delay could not be created, or it adds latency."));
    return result;
}
}
