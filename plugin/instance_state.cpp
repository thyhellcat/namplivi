#include "instance_state.h"
#include "text.h"
#include <cmath>
#include <cstring>

namespace npl {
namespace {
using Json=nlohmann::json;
constexpr std::string_view Magic="NPLVINST",PackageMagic="NPLVSTAT";
constexpr size_t HeadBytes=8+4+4+8;
}

InstanceState readInstanceState(const void* data,size_t size) {
    const std::string_view bytes(static_cast<const char*>(data),data ? size : 0);
    InstanceState state;
    if(bytes.starts_with(PackageMagic)) {state.package=bytes;return state;}
    if(!bytes.starts_with(Magic) || bytes.size()<HeadBytes)damaged(tr("this is not a Namplivi state"));
    const auto format=juce::ByteOrder::littleEndianInt(bytes.data()+8);
    if(format!=InstanceStateFormat)unknownFormat(format,InstanceStateFormat);
    const size_t headerLength=juce::ByteOrder::littleEndianInt(bytes.data()+12);
    const auto packageLength=juce::ByteOrder::littleEndianInt64(bytes.data()+16);
    const auto rest=bytes.substr(HeadBytes);
    // Bytes after the package are let through: a host may pad what it saves.
    if(headerLength>rest.size() || packageLength>rest.size()-headerLength)damaged(tr("content truncated or altered"));
    const auto header=Json::parse(rest.substr(0,headerLength),nullptr,false);
    auto decibels=[&](const char* key) {
        if(!header.is_object() || !header.contains(key) || !header[key].is_number())damaged(tr("manifest unreadable"));
        return header[key].get<float>();
    };
    state.inputGainDb=decibels("inputGainDb");state.outputVolumeDb=decibels("outputVolumeDb");
    // Measurements that cannot be read are made again.
    if(const auto measured=header.find("measured");measured!=header.end() && measured->is_array())state.measured=*measured;
    state.package=rest.substr(headerLength,static_cast<size_t>(packageLength));
    return state;
}

void writeInstanceState(const InstanceState& state,juce::MemoryBlock& destination) {
    const auto header=Json{{"inputGainDb",state.inputGainDb},{"outputVolumeDb",state.outputVolumeDb},{"measured",state.measured}}.dump();
    destination.reset();
    juce::MemoryOutputStream out(destination,false);
    out.write(Magic.data(),Magic.size());
    out.writeInt(static_cast<int>(InstanceStateFormat));out.writeInt(static_cast<int>(header.size()));
    out.writeInt64(static_cast<juce::int64>(state.package.size()));
    out.write(header.data(),header.size());out.write(state.package.data(),state.package.size());
}

}
