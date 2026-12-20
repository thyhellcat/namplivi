#pragma once
#include "../processing_node.h"
#include "text.h"
#include <cmath>
#include <memory>
#include <stdexcept>
#include <string_view>

namespace namplivi {
inline constexpr uint32_t StereoWidenerParameterCount=2;
inline uint32_t stereoWidenerParameterSlot(std::string_view id) {
    if(id=="widener.width.percent")return StereoWidenerWidthPercent;
    if(id=="widener.split.hz")return StereoWidenerSplitHz;
    throw std::invalid_argument(npl::tr("Unknown stereo widener parameter identifier."));
}
inline bool validStereoWidenerParameters(const NodeParameters& values) noexcept {
    return values[StereoWidenerWidthPercent]>=0 && values[StereoWidenerWidthPercent]<=100
        && values[StereoWidenerSplitHz]>=32.5 && values[StereoWidenerSplitHz]<=520;
}
}

namespace namplivi::effects {
// Implemented in effects/stereo_widener.cpp. 8..192 kHz, 32..256 frames, latencyFrames()==0. A mono or
// stereo input, always two output channels: block.channels counts the input's, block.output holds two.
// The right side comes later than the left one, above the split alone. At a width of 0 % the input is
// handed on, bit for bit. No allocation, lock or I/O in process.
std::unique_ptr<ProcessingNode> createStereoWidener(const PrepareSpec&,const NodeParameters& initial);
}
