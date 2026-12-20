#pragma once
#include "../processing_node.h"
#include "text.h"
#include <cmath>
#include <cstdint>
#include <memory>
#include <stdexcept>
#include <string_view>

// The equaliser block: a low shelf, four bells and a high shelf.
namespace namplivi {
inline constexpr uint32_t EqualizerBands=6,EqualizerParameterCount=16;
// The bands that have a width: the bells, between the two shelves.
inline constexpr bool equalizerBell(uint32_t band) noexcept {return band>0 && band<EqualizerBands-1;}
// The slots of a band, from 0.
inline constexpr uint32_t equalizerHz(uint32_t band) noexcept {return EqualizerFirstHz+band;}
inline constexpr uint32_t equalizerDb(uint32_t band) noexcept {return EqualizerFirstDb+band;}
inline constexpr uint32_t equalizerQ(uint32_t bell) noexcept {return EqualizerFirstQ+bell-1;}
inline uint32_t equalizerParameterSlot(std::string_view id) {
    constexpr std::string_view prefix="equalizer.band";
    if(id.size()>prefix.size()+1 && id.starts_with(prefix)) {
        const auto band=static_cast<uint32_t>(id[prefix.size()]-'1');const auto setting=id.substr(prefix.size()+1);
        if(band<EqualizerBands) {
            if(setting==".hz")return equalizerHz(band);
            if(setting==".db")return equalizerDb(band);
            if(setting==".q" && equalizerBell(band))return equalizerQ(band);
        }
    }
    throw std::invalid_argument(npl::tr("Unknown equaliser parameter identifier."));
}
inline bool validEqualizerParameters(const NodeParameters& values) noexcept {
    const auto within=[&](uint32_t slot,double low,double high) {return std::isfinite(values[slot]) && values[slot]>=low && values[slot]<=high;};
    for(uint32_t band=0;band<EqualizerBands;++band)
        if(!within(equalizerHz(band),20,20000) || !within(equalizerDb(band),-15,15) || (equalizerBell(band) && !within(equalizerQ(band),.1,10)))return false;
    return true;
}
}

namespace namplivi::effects {
// Implemented in effects/equalizer.cpp. 8..192 kHz, 32..256 frames, one or two channels, latencyFrames()==0.
// A band at 0 dB is out of the path: an equaliser all at 0 dB hands its input on, bit for bit.
// No allocation, lock or I/O in process.
std::unique_ptr<ProcessingNode> createEqualizer(const PrepareSpec&,const NodeParameters& initial);
}
