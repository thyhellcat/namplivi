#pragma once
// The state package the application's core makes (crates/namplivi-core/src/state_package.rs, which
// describes the layout). Both sides change together, under a new format number, and both keep reading
// every earlier one.
#include <juce_core/juce_core.h>
#include <json.hpp>
#include <cstdint>
#include <memory>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

namespace npl {

inline constexpr uint32_t StateFormat=1;
inline constexpr uint64_t MaximumBodyBytes=512ull*1024*1024;
inline constexpr uint32_t MaximumManifestBytes=16u*1024*1024;

// The reason a package is refused, in words the plugin's window shows.
struct PackageError : std::runtime_error { using std::runtime_error::runtime_error; };
// Both throw PackageError: a damaged state, for `reason`, and one in a format this build does not read.
[[noreturn]] void damaged(const std::string& reason);
[[noreturn]] void unknownFormat(uint32_t format,uint32_t read);

struct StateFile { std::string sha256; std::string_view bytes; };

// How the instance takes a stereo input; a mono input is taken as it is. The manifest names them
// "average", "left", "right" and "dualMono".
enum class InputMode { Average, Left, Right, DualMono };

struct State {
    std::string instance,name;
    InputMode inputMode=InputMode::Average;
    nlohmann::json plan;
    double volumeDb=0; // The whole chain's.
    std::vector<StateFile> files; // Within `body`.
    std::shared_ptr<const std::string> body;
};

// Reads and validates the whole package: header, body, manifest, each file against its
// fingerprint, each file of the plan present. The plan is completed with the settings an earlier
// build did not know, its paths empty. Throws PackageError.
State readState(const void* data,size_t size);

}
