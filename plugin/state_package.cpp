#include "state_package.h"
#include "output_volume.h"
#include "processing_node.h"
#include "text.h"
#include <juce_cryptography/juce_cryptography.h>
#include <cstring>

namespace npl {
namespace {
using Json=nlohmann::json;
uint32_t u32(const unsigned char* p) { return uint32_t(p[0])|uint32_t(p[1])<<8|uint32_t(p[2])<<16|uint32_t(p[3])<<24; }
uint64_t u64(const unsigned char* p) { return uint64_t(u32(p))|uint64_t(u32(p+4))<<32; }
bool fingerprint(const std::string& text) {
    return text.size()==64 && text.find_first_not_of("0123456789abcdefABCDEF")==std::string::npos;
}
std::string lower(std::string text) { for(auto& c:text)c=static_cast<char>(std::tolower(static_cast<unsigned char>(c)));return text; }
std::string sha256(std::string_view bytes) {
    return juce::SHA256(bytes.data(),bytes.size()).toHexString().toStdString();
}
template<class F> void eachAsset(Json& plan,F&& visit) {
    if(!plan.is_array())return;
    for(auto& node:plan) {
        if(!node.is_object())continue;
        for(const char* key:{"model","impulseResponse"})
            if(node.contains(key) && node[key].is_object())visit(node[key]);
        if(node.contains("children"))eachAsset(node["children"],visit);
    }
}
// The settings a delay saved by 0.1.0 lacks, at the core's defaults, under which it sounds as it
// did. The engine wants every setting and has no default. A test of the core holds the two equal.
constexpr struct { const char* id; double value; } DelayDefaults[]{
    {"delay.sync",0},{"delay.division",5},{"delay.tempo.bpm",120},{"delay.lowcut.hz",20},{"delay.highcut.hz",20000},
    {"delay.low.hz",200},{"delay.low.db",0},{"delay.mid.hz",1000},{"delay.mid.db",0},{"delay.mid.q",0.7},
    {"delay.high.hz",4000},{"delay.high.db",0},{"delay.model.input.db",0},{"delay.model.output.db",0},
};
// A pitch block whose user never said whether its attacks are held until the delay it declares holds
// them here, where the host takes that delay back. The core starts it alike (crates/namplivi-core/src/parameters.rs).
constexpr struct { const char* id; double value; } PitchDefaults[]{{"pitch.attack.aligned",1}};
// The settings a harmonizer saved with its first five lacks, at the core's defaults, under which it
// sounds as it did. A test of the core holds the two equal.
constexpr struct { const char* id; double value; } HarmonizerDefaults[]{{"harmonizer.lowest.note",32},{"harmonizer.just",0},{"harmonizer.reference.hz",440},
    {"harmonizer.glide.ms",0},{"harmonizer.tone.db",0},{"harmonizer.formants",0},{"harmonizer.detect.clean",0}};
void completeSettings(Json& nodes) {
    if(!nodes.is_array())return;
    for(auto& node:nodes) {
        if(!node.is_object())continue;
        const auto processor=node.find("processor"),parameters=node.find("parameters");
        if(processor!=node.end() && parameters!=node.end() && parameters->is_object()) {
            if(*processor==namplivi::DelayBlock)for(const auto& setting:DelayDefaults)parameters->emplace(setting.id,setting.value);
            if(*processor==namplivi::PitchBlock)for(const auto& setting:PitchDefaults)parameters->emplace(setting.id,setting.value);
            if(*processor==namplivi::HarmonizerBlock)for(const auto& setting:HarmonizerDefaults)parameters->emplace(setting.id,setting.value);
        }
        if(node.contains("children"))completeSettings(node["children"]);
    }
}
// Before version 8 of the project, a section aligned none of what its models do to the sound: one
// with a lane inverted by hand keeps the sound it had. The core does the same to the project
// (crates/namplivi-core/src/project.rs), which the application then shows.
constexpr int FirstAlignedProject=8,SectionKind=1;
void keepInversions(Json& plan) {
    for(auto& node:plan) {
        if(!node.is_object() || !node.contains("kind") || node["kind"]!=SectionKind || !node.contains("children") || !node["children"].is_array())continue;
        for(const auto& lane:node["children"]) {
            if(!lane.is_object() || !lane.contains("parameters") || !lane["parameters"].is_object())continue;
            const auto invert=lane["parameters"].find("lane.invert");
            if(invert!=lane["parameters"].end() && *invert!=0)node["parameters"]["parallel.compensate"]=0;
        }
    }
}
}

void damaged(const std::string& reason) { throw PackageError(fill(tr("Damaged state package: {0}."),{reason})); }

void unknownFormat(uint32_t format,uint32_t read) {
    throw PackageError(fill(tr("Namplivi state in format {0}: this plugin reads format {1}."),{std::to_string(format),std::to_string(read)}));
}

State readState(const void* data,size_t size) {
    const auto* bytes=static_cast<const unsigned char*>(data);
    if(!bytes || size<20 || std::memcmp(bytes,"NPLVSTAT",8)!=0)damaged(tr("this is not a Namplivi state"));
    const auto format=u32(bytes+8);
    if(format!=StateFormat)unknownFormat(format,StateFormat);
    const auto length=u64(bytes+12);
    if(length>MaximumBodyBytes)damaged(tr("announced size out of bounds"));
    juce::MemoryInputStream source(bytes+20,size-20,false);
    juce::GZIPDecompressorInputStream decompressor(&source,false,juce::GZIPDecompressorInputStream::zlibFormat,static_cast<juce::int64>(length));
    const auto held=std::make_shared<std::string>(static_cast<size_t>(length),'\0');auto& body=*held;
    size_t read=0;
    while(read<body.size()) {
        const auto count=decompressor.read(body.data()+read,static_cast<int>(std::min<size_t>(body.size()-read,1<<20)));
        if(count<=0)break;
        read+=static_cast<size_t>(count);
    }
    char extra=0;
    if(read!=body.size() || decompressor.read(&extra,1)!=0)damaged(tr("content truncated or altered"));
    if(body.size()<4)damaged(tr("manifest missing"));
    const auto manifestLength=u32(reinterpret_cast<const unsigned char*>(body.data()));
    if(manifestLength>MaximumManifestBytes || manifestLength>body.size()-4)damaged(tr("manifest size"));
    Json manifest;
    try {manifest=Json::parse(body.begin()+4,body.begin()+4+manifestLength);}
    catch(const std::exception&) {damaged(tr("manifest unreadable"));}
    if(!manifest.is_object())damaged(tr("manifest unreadable"));
    State state;state.body=held;
    auto text=[&](const char* key) {
        if(!manifest.contains(key) || !manifest[key].is_string())damaged(fill(tr("manifest without {0}"),{key}));
        return manifest[key].get<std::string>();
    };
    state.instance=text("instance");state.name=text("name");
    const auto mode=text("inputMode");
    if(mode=="average")state.inputMode=InputMode::Average;
    else if(mode=="left")state.inputMode=InputMode::Left;
    else if(mode=="right")state.inputMode=InputMode::Right;
    else if(mode=="dualMono")state.inputMode=InputMode::DualMono;
    else damaged(tr("unknown input mode"));
    if(!manifest.contains("plan") || !manifest["plan"].is_array())damaged(tr("manifest without a plan"));
    state.plan=manifest["plan"];completeSettings(state.plan);
    // A session saved before the chain had a volume says nothing of it.
    if(const auto volume=manifest.find("volumeDb");volume!=manifest.end()) {
        if(!volume->is_number() || !namplivi::OutputVolume::valid(volume->get<double>()))damaged(tr("Invalid chain volume."));
        state.volumeDb=volume->get<double>();
    }
    if(const auto project=manifest.find("project");project!=manifest.end() && project->is_object())
        if(const auto version=project->find("version");version!=project->end() && version->is_number_integer() && *version<FirstAlignedProject)keepInversions(state.plan);
    if(!manifest.contains("files") || !manifest["files"].is_array())damaged(tr("manifest without files"));
    size_t offset=4+manifestLength;
    for(const auto& file:manifest["files"]) {
        if(!file.is_object() || !file.contains("sha256") || !file["sha256"].is_string() || !fingerprint(file["sha256"].get<std::string>()))
            damaged(tr("invalid file fingerprint"));
        if(!file.contains("size") || !file["size"].is_number_unsigned())damaged(tr("invalid file size"));
        const auto declared=lower(file["sha256"].get<std::string>());
        const auto fileSize=file["size"].get<uint64_t>();
        if(fileSize>body.size()-offset)damaged(tr("files truncated"));
        for(const auto& known:state.files)if(known.sha256==declared)damaged(tr("duplicate file"));
        StateFile entry{declared,std::string_view(body).substr(offset,static_cast<size_t>(fileSize))};
        offset+=static_cast<size_t>(fileSize);
        if(lower(sha256(entry.bytes))!=declared)damaged(tr("a file does not match its fingerprint"));
        state.files.push_back(std::move(entry));
    }
    if(offset!=body.size())damaged(tr("length of the files"));
    eachAsset(state.plan,[&](Json& asset) {
        if(!asset.contains("sha256") || !asset["sha256"].is_string())damaged(tr("file of the plan without a fingerprint"));
        const auto wanted=lower(asset["sha256"].get<std::string>());
        bool found=false;for(const auto& file:state.files)found|=file.sha256==wanted;
        if(!found)damaged(tr("a file of the plan is missing"));
        asset["path"]=""; // A path may come from another machine: the fingerprint names the file.
    });
    return state;
}

}
