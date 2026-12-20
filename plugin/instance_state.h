#pragma once
// The state the host saves with its session: the core's package, untouched, in an envelope of the
// plugin's own for what the core does not know.
//
// Layout, little-endian: the magic `NPLVINST`, the format number (u32), the length of the header
// (u32), the length of the package (u64), the header (JSON), then the package, absent when the
// instance has no chain. The header holds the two host parameters in dB, `inputGainDb` and
// `outputVolumeDb`, and `measured`, the loudness and the alignment of the chain's models, as the engine's
// plan holds them with the `sha256` and the `submodel` they belong to. A field of a measurement
// that this build does not know is kept, so that a later build adds one without a new format.
//
// A state saved by 0.1.0 or 0.2.0 is the package alone: it reads as two gains at 0 dB and no
// measurement. The channel to the application carries packages, never this envelope, but for a state
// the plugin could not read: the application, which reads packages alone, then refuses it.
#include "state_package.h"
#include <string_view>

namespace npl {

inline constexpr uint32_t InstanceStateFormat=1;

struct InstanceState {
    float inputGainDb=0,outputVolumeDb=0;
    nlohmann::json measured=nlohmann::json::array();
    std::string_view package; // Within the bytes read or held by the caller; empty: no chain.
};

// Reads the envelope alone: the package is validated by readState. Throws PackageError.
InstanceState readInstanceState(const void* data,size_t size);

void writeInstanceState(const InstanceState& state,juce::MemoryBlock& destination);

}
