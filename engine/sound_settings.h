#pragma once
#include "refusal.h"
#include "text.h"
#include <json.hpp>
#include <cmath>
#include <optional>
namespace namplivi {
// The sound settings of the machine, the same for the application and for every instance of the
// plugin, as namplivi_sound_settings takes them.
struct SoundSettings {
    // The level at the interface's input, in dBu, that reaches the converter's maximum.
    std::optional<double> inputMaximumDbu;
    // How many times the chain's rate the NAM models are computed at: 1, 2, 4 or 8.
    int oversampling=1;
};
// Throws std::invalid_argument on a value out of its bounds. A key this engine does not know is a
// later version's: it is left aside.
inline SoundSettings soundSettings(const nlohmann::json& json) {
    const auto refuse=[] {throw std::invalid_argument(npl::tr("A sound setting is out of range."));};
    if(!json.is_object())refuse();
    SoundSettings result;
    if(const auto found=json.find("inputMaximumDbu");found!=json.end() && !found->is_null()) {
        if(!found->is_number())refuse();
        const double value=found->get<double>();
        if(!std::isfinite(value) || value< -60 || value>60)refuse();
        result.inputMaximumDbu=value;
    }
    if(const auto found=json.find("oversampling");found!=json.end() && !found->is_null()) {
        if(!found->is_number_integer() || (*found!=1 && *found!=2 && *found!=4 && *found!=8))refuse();
        result.oversampling=found->get<int>();
    }
    return result;
}
}
