// The plugin without a host: its processor driven directly, its state restored from the package the
// core makes (fixtures/plugin/state.npst), its render compared with NampliviEngine.dll's.
#include "processor.h"
#include "editor.h"
#include "overshoot.h"
#include "text.h"
#include "tail.h"
#include "allocation.h"
#include <juce_audio_devices/juce_audio_devices.h>
#include <juce_cryptography/juce_cryptography.h>
#include <algorithm>
#include <atomic>
#include <chrono>
#include <climits>
#include <cmath>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <functional>
#include <future>
#include <iostream>
#include <limits>
#include <map>
#include <regex>
#include <thread>
#include <vector>
#ifdef _WIN32
#include <windows.h>
#include <fcntl.h>
#include <io.h>
#else
#include <dlfcn.h>
#include <pwd.h>
#include <spawn.h>
#include <sys/wait.h>
#include <unistd.h>
// The process id, as Windows names its call.
static unsigned long GetCurrentProcessId() { return static_cast<unsigned long>(getpid()); }
#endif
#include <cstdio>

using Json=nlohmann::json;
namespace {
constexpr double Pi=3.14159265358979323846;
void check(bool ok,const std::string& message) { if(!ok)throw std::runtime_error(message); }

std::string readFile(const std::filesystem::path& path) {
    std::ifstream file(path,std::ios::binary);check(bool(file),"missing "+path.string());
    return {std::istreambuf_iterator<char>(file),{}};
}
std::filesystem::path repository() { return std::filesystem::path(std::u8string(reinterpret_cast<const char8_t*>(NAMPLIVI_REPOSITORY))); }
std::filesystem::path fixturesDir() { return repository()/"fixtures"; }
std::string fixturePackage() { return readFile(fixturesDir()/"plugin"/"state.npst"); }
std::string sha256(const std::string& bytes) { return juce::SHA256(bytes.data(),bytes.size()).toHexString().toStdString(); }

// A package in the core's layout, for the cases the core cannot make: the empty chain, a damaged
// model, a file that lies about its fingerprint.
std::string makePackage(const Json& plan,const std::vector<std::string>& files,uint32_t format=1,const std::string& inputMode="average",
    const Json& project=Json::object(),const Json& volumeDb=Json()) {
    Json list=Json::array();
    for(const auto& file:files)list.push_back({{"sha256",sha256(file)},{"size",file.size()}});
    auto contents=Json{{"instance","test"},{"name","essai"},{"inputMode",inputMode},
        {"project",project},{"plan",plan},{"files",list}};
    if(!volumeDb.is_null())contents["volumeDb"]=volumeDb;
    const auto manifest=contents.dump();
    std::string body(4,'\0');
    const auto length=static_cast<uint32_t>(manifest.size());std::memcpy(body.data(),&length,4);
    body+=manifest;for(const auto& file:files)body+=file;
    juce::MemoryOutputStream compressed;
    {juce::GZIPCompressorOutputStream zlib(compressed);zlib.write(body.data(),body.size());}
    std::string package("NPLVSTAT",8);
    package.append(reinterpret_cast<const char*>(&format),4);
    const uint64_t size=body.size();package.append(reinterpret_cast<const char*>(&size),8);
    package.append(static_cast<const char*>(compressed.getData()),compressed.getDataSize());
    return package;
}
Json namBlock(const std::string& id,const std::string& file) {
    return {{"id",id},{"kind",0},{"processor",0},{"bypassed",false},{"model",{{"path",""},{"sha256",sha256(file)}}},
        {"impulseResponse",nullptr},{"parameters",Json::object()},{"children",Json::array()}};
}

juce::File scratch(const char* name) {
    auto folder=juce::File::getSpecialLocation(juce::File::tempDirectory).getChildFile("namplivi-plugin-tests").getChildFile(name);
    folder.deleteRecursively();folder.createDirectory();return folder;
}

struct Stereo { std::vector<float> left,right; };
bool same(const Stereo& a,const Stereo& b) {
    if(a.left.size()!=b.left.size())return false;
    for(size_t i=0;i<a.left.size();++i)
        if(std::memcmp(&a.left[i],&b.left[i],4)!=0 || std::memcmp(&a.right[i],&b.right[i],4)!=0) {
            std::cout<<"DIFFER at frame "<<i<<": "<<a.left[i]<<" "<<a.right[i]<<" against "<<b.left[i]<<" "<<b.right[i]<<"\n";
            return false;
        }
    return true;
}
float peak(const std::vector<float>& v) {
    float highest=0;for(const float sample:v)highest=std::max(highest,std::abs(sample));
    return highest;
}
double rms(const std::vector<float>& v,size_t from=0) {
    double sum=0;for(size_t i=from;i<v.size();++i)sum+=double(v[i])*v[i];return std::sqrt(sum/double(v.size()-from));
}

std::vector<float> guitar(double rate,double seconds) {
    std::vector<float> signal(static_cast<size_t>(rate*seconds));uint32_t noise=12345;
    for(size_t i=0;i<signal.size();++i) {
        noise=noise*1664525u+1013904223u;
        const double t=double(i)/rate;
        signal[i]=static_cast<float>(.2*std::sin(2*Pi*110*t)+.05*std::sin(2*Pi*1234*t)+.02*(double(noise>>8)/16777216.0-.5));
    }
    return signal;
}

// A processor as a host sets it up: mono input bus, stereo output.
struct Plugin {
    npl::Processor processor;
    int maximum=0;
    explicit Plugin(juce::AudioChannelSet input=juce::AudioChannelSet::mono()) {
        juce::AudioProcessor::BusesLayout layout;layout.inputBuses.add(input);layout.outputBuses.add(juce::AudioChannelSet::stereo());
        check(processor.setBusesLayout(layout),"layout accepted");
    }
    void prepare(double rate,int block=16384) {processor.setRateAndBufferSizeDetails(rate,block);processor.prepareToPlay(rate,block);maximum=block;}
    bool restore(const std::string& package) {processor.setStateInformation(package.data(),static_cast<int>(package.size()));return processor.status().error.isEmpty();}
    // Renders `input` through processBlock in blocks of the given sizes, in turn.
    Stereo render(const std::vector<float>& input,const std::vector<int>& blocks={512},const std::vector<float>* right=nullptr) {
        Stereo out{std::vector<float>(input.size()),std::vector<float>(input.size())};
        juce::AudioBuffer<float> buffer(2,maximum);juce::MidiBuffer midi;
        size_t offset=0,index=0;
        while(offset<input.size()) {
            const int frames=static_cast<int>(std::min<size_t>(input.size()-offset,static_cast<size_t>(blocks[index++%blocks.size()])));
            buffer.setSize(2,frames,false,false,true);
            std::copy_n(input.data()+offset,frames,buffer.getWritePointer(0));
            if(right)std::copy_n(right->data()+offset,frames,buffer.getWritePointer(1));
            else std::fill_n(buffer.getWritePointer(1),frames,1e9f); // Not an input: must be ignored.
            processor.processBlock(buffer,midi);
            std::copy_n(buffer.getReadPointer(0),frames,out.left.data()+offset);
            std::copy_n(buffer.getReadPointer(1),frames,out.right.data()+offset);
            offset+=static_cast<size_t>(frames);
        }
        return out;
    }
};

// NampliviEngine.dll, the application's engine, for reference renders.
struct EngineDll {
#ifdef _WIN32
    HMODULE module=nullptr;
#else
    void* module=nullptr;
#endif
    int32_t (*create)(uint64_t*)=nullptr;int32_t (*destroy)(uint64_t)=nullptr;
    int32_t (*offline)(uint64_t,double,uint32_t)=nullptr;int32_t (*cancel)(uint64_t,uint64_t)=nullptr;
    int32_t (*plan)(uint64_t,const char*,uint32_t,uint64_t)=nullptr;int32_t (*mute)(uint64_t,uint32_t)=nullptr;
    int32_t (*stereo)(uint64_t,const float*,float*,float*,uint32_t)=nullptr;
    int32_t (*error)(char*,uint32_t,uint32_t*)=nullptr;
    EngineDll() {
#ifdef _WIN32
        wchar_t path[MAX_PATH];GetModuleFileNameW(nullptr,path,MAX_PATH);
        const auto dll=std::filesystem::path(path).parent_path()/"NampliviEngine.dll";
        module=LoadLibraryW(dll.c_str());check(module!=nullptr,"NampliviEngine.dll beside the tests");
        auto get=[&](auto& f,const char* name) {f=reinterpret_cast<std::remove_reference_t<decltype(f)>>(GetProcAddress(module,name));check(f!=nullptr,name);};
#else
        // macOS: libNampliviEngine.dylib, beside the tests as the DLL is on Windows.
        const auto folder=juce::File::getSpecialLocation(juce::File::currentExecutableFile).getParentDirectory();
        const auto dylib=folder.getChildFile("libNampliviEngine.dylib").getFullPathName();
        module=dlopen(dylib.toRawUTF8(),RTLD_NOW|RTLD_LOCAL);check(module!=nullptr,"libNampliviEngine.dylib beside the tests");
        auto get=[&](auto& f,const char* name) {f=reinterpret_cast<std::remove_reference_t<decltype(f)>>(dlsym(module,name));check(f!=nullptr,name);};
#endif
        get(create,"namplivi_create");get(destroy,"namplivi_destroy");get(offline,"namplivi_offline");get(cancel,"namplivi_cancel");
        get(plan,"namplivi_plan");get(mute,"namplivi_mute");get(stereo,"namplivi_process_stereo");get(error,"namplivi_error");
    }
    void ok(int32_t status) {
        if(status==NAMPLIVI_OK)return;
        uint32_t n=0;error(nullptr,0,&n);std::string text(n,'\0');error(text.data(),n,&n);throw std::runtime_error("engine: "+text);
    }
    // The engine's offline render of `plan` at `rate`, with the plugin's chain block.
    Stereo render(double rate,const Json& planJson,const std::vector<float>& input,const std::vector<size_t>& chunks={8192}) {
        uint64_t h=0;ok(create(&h));
        Stereo out{std::vector<float>(input.size()),std::vector<float>(input.size())};
        try {
            ok(offline(h,rate,npl::Processor::ChainBlock));ok(cancel(h,1));
            const auto text=planJson.dump();ok(plan(h,text.data(),static_cast<uint32_t>(text.size()),1));ok(mute(h,0));
            for(size_t offset=0,index=0;offset<input.size();) {
                const auto frames=static_cast<uint32_t>(std::min<size_t>(chunks[index++%chunks.size()],input.size()-offset));
                ok(stereo(h,input.data()+offset,out.left.data()+offset,out.right.data()+offset,frames));
                offset+=frames;
            }
        } catch(...) {destroy(h);throw;}
        destroy(h);return out;
    }
};
EngineDll& engineDll() { static EngineDll dll;return dll; }

// The fixture's plan, pointing at copies of its files in `folder`, as the application gives the engine
// its own.
Json fixturePlan(const juce::File& folder) {
    const auto package=fixturePackage();
    const auto state=npl::readState(package.data(),package.size());
    for(const auto& file:state.files)
        check(folder.getChildFile(file.sha256).replaceWithData(file.bytes.data(),file.bytes.size()),"a file of the fixture written");
    auto plan=state.plan;
    const std::function<void(Json&)> point=[&](Json& nodes) {
        for(auto& node:nodes) {
            for(const char* key:{"model","impulseResponse"})
                if(node.contains(key) && node[key].is_object())
                    node[key]["path"]=folder.getChildFile(node[key]["sha256"].get<std::string>()).getFullPathName().toStdString();
            if(node.contains("children"))point(node["children"]);
        }
    };
    point(plan);
    return plan;
}

void restoredPackagePlaysLikeTheEngine() {
    std::cout<<"TEST a package made by the core, restored in the plugin, renders bit for bit as the engine renders its plan\n";
    for(double rate:{48000.0,44100.0,96000.0}) {
        const auto input=guitar(rate,2);
        Plugin plugin;plugin.prepare(rate);
        const bool restored=plugin.restore(fixturePackage());
        check(restored,"fixture restored: "+plugin.processor.status().error.toStdString());
        const auto played=plugin.render(input,{512});
        const auto reference=engineDll().render(rate,fixturePlan(scratch("bit-reference")),input,{512});
        std::cout<<"BIT rate="<<rate<<" frames="<<input.size()<<" rms="<<rms(played.left,input.size()/2)<<" right="<<rms(played.right,input.size()/2)<<"\n";
        // The fixture's IR sends a sixth of the left channel's level to the right, 18 dB down.
        check(rms(played.left,input.size()/2)>1e-4 && rms(played.right,input.size()/2)>1e-4,"the chain sounds");
        // Over the ceiling the application's engine cuts and the plugin does not.
        const float highest=std::max(peak(reference.left),peak(reference.right));
        std::cout<<"BIT peak="<<highest<<" ceiling="<<namplivi::OutputCeiling<<"\n";
        check(highest<namplivi::OutputCeiling,"the chain stays under the ceiling");
        check(same(played,reference),"bit-identical to the engine at "+std::to_string(rate));
    }
}

// The state the plugin gives its host, and the chain's package within it.
std::string savedState(Plugin& plugin) {
    juce::MemoryBlock saved;plugin.processor.getStateInformation(saved);
    return {static_cast<const char*>(saved.getData()),saved.getSize()};
}
std::string heldPackage(Plugin& plugin) {
    const auto saved=savedState(plugin);
    return std::string(npl::readInstanceState(saved.data(),saved.size()).package);
}
// The state an instance saves with these values.
std::string instanceState(const std::string& package,float inputGainDb=0,float outputVolumeDb=0,const Json& measured=Json::array()) {
    juce::MemoryBlock state;npl::writeInstanceState({inputGainDb,outputVolumeDb,measured,package},state);
    return {static_cast<const char*>(state.getData()),state.getSize()};
}
void setGains(Plugin& plugin,float input,float output) {
    for(const auto& [id,value]:{std::pair{npl::Processor::InputGainId,input},std::pair{npl::Processor::OutputVolumeId,output}}) {
        auto* parameter=plugin.processor.parameters.getParameter(id);parameter->setValueNotifyingHost(parameter->convertTo0to1(value));
    }
}
// The two host parameters as the host shows them.
using Gains=std::pair<std::string,std::string>;
Gains gains(Plugin& plugin) {
    auto text=[&](const char* id) {auto* parameter=plugin.processor.parameters.getParameter(id);return parameter->getText(parameter->getValue(),64).toStdString();};
    return {text(npl::Processor::InputGainId),text(npl::Processor::OutputVolumeId)};
}

void savedStateRestoresTheSameSound() {
    std::cout<<"TEST the state saved by the host and restored in a new instance gives the same sound\n";
    const auto input=guitar(48000,1.5);
    Plugin first;first.prepare(48000);check(first.restore(fixturePackage()),"restored");
    juce::MemoryBlock saved;first.processor.getStateInformation(saved);
    check(heldPackage(first)==fixturePackage(),"the chain saved as received");
    Plugin second;
    second.processor.setStateInformation(saved.getData(),static_cast<int>(saved.getSize())); // before prepare, as hosts often do
    second.prepare(48000);
    check(same(first.render(input),second.render(input)),"same sound after the round trip");
}

void theEffectsComeBackWithTheSession() {
    std::cout<<"TEST an equaliser, a stereo widener, a pitch block and a harmonizer saved by the host are heard again in a new instance\n";
    const auto block=[](const char* id,int processor,Json settings) {
        return Json{{"id",id},{"kind",0},{"processor",processor},{"bypassed",false},{"model",nullptr},
            {"impulseResponse",nullptr},{"parameters",std::move(settings)},{"children",Json::array()}};
    };
    Json bands;
    for(int band=1;band<=6;++band) {
        const auto id="equalizer.band"+std::to_string(band);
        bands[id+".hz"]=100*std::pow(2.,band);bands[id+".db"]=band==3 ? 12 : 0;if(band>1 && band<6)bands[id+".q"]=1;
    }
    const auto input=guitar(48000,1);
    Plugin plain;plain.prepare(48000);check(plain.restore(makePackage(Json::array({block("gain",1,{{"gain.db",0}})}),{})),"a plain chain");
    const auto dry=plain.render(input);
    for(const auto& effect:{block("eq",9,bands),block("wide",10,{{"widener.width.percent",60},{"widener.split.hz",130}}),
        block("pitch",11,{{"pitch.semitones",-5},{"pitch.window.ms",30},{"pitch.mix.percent",100}}),
        block("harmony",12,{{"harmonizer.tonic",4},{"harmonizer.scale",1},{"harmonizer.interval",3},{"harmonizer.direction",0},{"harmonizer.mix.percent",50}})}) {
        Plugin first;first.prepare(48000);check(first.restore(makePackage(Json::array({effect}),{})),"the plugin takes the block");
        juce::MemoryBlock saved;first.processor.getStateInformation(saved);
        Plugin second;second.processor.setStateInformation(saved.getData(),static_cast<int>(saved.getSize()));second.prepare(48000);
        const auto heard=first.render(input);
        check(same(heard,second.render(input)),"the same sound once restored");check(!same(heard,dry),"and the block is heard");
    }
}

void aPitchBlockHoldsItsAttacksUnlessTheUserSaidOtherwise() {
    std::cout<<"TEST a pitch block whose attacks the user never chose to hold or not holds them; one saved with them not held does not\n";
    const auto chain=[](const Json& chosen) {
        Json settings={{"pitch.semitones",-5},{"pitch.window.ms",60},{"pitch.mix.percent",100}};settings.update(chosen);
        return Json::array({Json{{"id","pitch"},{"kind",0},{"processor",11},{"bypassed",false},{"model",nullptr},
            {"impulseResponse",nullptr},{"parameters",std::move(settings)},{"children",Json::array()}}});
    };
    const Json held={{"pitch.attack.aligned",1}},atOnce={{"pitch.attack.aligned",0}};
    const auto input=guitar(48000,2);
    const auto wanted=engineDll().render(48000,chain(held),input,{512}),other=engineDll().render(48000,chain(atOnce),input,{512});
    check(!same(wanted,other),"the two are told apart");
    for(const auto& [state,expected]:{std::pair{chain(Json::object()),&wanted},std::pair{chain(held),&wanted},std::pair{chain(atOnce),&other}}) {
        const auto package=makePackage(state,{});
        Plugin first;first.prepare(48000);check(first.restore(package),"restored: "+first.processor.status().error.toStdString());
        check(same(first.render(input,{512}),*expected),"the attacks as the state says");
        juce::MemoryBlock saved;first.processor.getStateInformation(saved);
        Plugin second;second.processor.setStateInformation(saved.getData(),static_cast<int>(saved.getSize()));second.prepare(48000);
        check(same(second.render(input,{512}),*expected),"and again once the session is reopened");
        check(heldPackage(second)==package,"the chain goes back to the host as it came");
    }
}

void aDelayOf010PlaysAsItWasSaved() {
    std::cout<<"TEST a state whose delay has only the 8 settings of 0.1.0 loads, plays them and goes back to the host\n";
    auto delay=[](Json settings) {
        return Json{{"id","echo"},{"kind",0},{"processor",2},{"bypassed",false},{"model",nullptr},
            {"impulseResponse",nullptr},{"parameters",std::move(settings)},{"children",Json::array()}};
    };
    auto laned=[](const Json& block) {
        auto node=[](const char* id,int kind,Json children) {
            return Json{{"id",id},{"kind",kind},{"processor",0},{"bypassed",false},{"model",nullptr},
                {"impulseResponse",nullptr},{"parameters",Json::object()},{"children",std::move(children)}};
        };
        return node("section",1,Json::array({node("a",2,Json::array({block})),node("b",2,Json::array())}));
    };
    const Json saved={{"delay.time.ms",250},{"delay.feedback.percent",60},{"delay.mix.percent",40},{"delay.mode",1},
        {"delay.width.percent",70},{"delay.right.first",1},{"delay.spread.ms",35},{"delay.right.ahead",1}};
    auto whole=saved;
    whole.update(Json{{"delay.sync",0},{"delay.division",5},{"delay.tempo.bpm",120},{"delay.lowcut.hz",20},{"delay.highcut.hz",20000},
        {"delay.low.hz",200},{"delay.low.db",0},{"delay.mid.hz",1000},{"delay.mid.db",0},{"delay.mid.q",.7},
        {"delay.high.hz",4000},{"delay.high.db",0},{"delay.model.input.db",0},{"delay.model.output.db",0}});
    const auto input=guitar(48000,1);
    for(const bool inLane:{false,true}) {
        const auto old=inLane ? laned(delay(saved)) : delay(saved),expected=inLane ? laned(delay(whole)) : delay(whole);
        const auto package=makePackage(Json::array({old}),{});
        const auto reference=engineDll().render(48000,Json::array({expected}),input,{512});
        for(bool preparedFirst:{false,true}) {
            Plugin plugin;
            if(preparedFirst)plugin.prepare(48000);
            check(plugin.restore(package),"restored: "+plugin.processor.status().error.toStdString());
            if(!preparedFirst)plugin.prepare(48000);
            check(plugin.processor.status().error.isEmpty(),"no error: "+plugin.processor.status().error.toStdString());
            check(same(plugin.render(input,{512}),reference),"the sound of the eight settings, the others neutral");
            check(heldPackage(plugin)==package,"the chain goes back to the host as it came");
        }
    }
}

void theHostParametersComeBackWithTheSession() {
    std::cout<<"TEST the input gain and the output volume come back with the host's session, with a chain and without one\n";
    const auto input=guitar(48000,1);
    for(const bool chain:{true,false}) for(const bool preparedFirst:{true,false}) {
        Plugin first;first.prepare(48000);
        if(chain)check(first.restore(fixturePackage()),"restored");
        setGains(first,-10,-20);
        const auto saved=savedState(first);
        Plugin second;
        if(preparedFirst)second.prepare(48000);
        check(second.restore(saved),"the state is taken");
        if(!preparedFirst)second.prepare(48000);
        check(gains(second)==Gains{"-10,0 dB","-20,0 dB"},"the values saved");
        check(savedState(second)==saved,"saved again, the same state");
        first.prepare(48000);second.prepare(48000); // Both from rest, no value left to reach.
        const auto again=second.render(input);
        check(same(first.render(input),again),"the same level");
        check(chain==(rms(again.left,24000)>1e-5),"the chain sounds, its absence does not");
    }
}

void aStateOfTheFormerFormatIsRead() {
    std::cout<<"TEST a state saved before it held the two host parameters loads, both at 0 dB\n";
    const auto input=guitar(48000,1);
    const auto plan=fixturePlan(scratch("former-reference"));
    const auto expected=engineDll().render(48000,plan,input,{512});
    // These states know nothing of a NAM block's mix: their models play alone, as at 100 %.
    const auto mixes=[](const std::string& package) {
        const auto state=npl::readState(package.data(),package.size()).plan;
        std::vector<Json> found;
        const std::function<void(const Json&)> look=[&](const Json& nodes) {
            for(const auto& node:nodes) {
                if(node.at("kind")==0 && node.at("processor")==0)found.push_back(node.at("parameters").value("nam.mix.percent",Json()));
                if(node.contains("children"))look(node.at("children"));
            }
        };
        look(state);return found;
    };
    check(mixes(fixturePackage())==std::vector<Json>(3,100),"the fixture's models play alone");
    // What 0.1.0, 0.2.0 and the last build before the envelope made of the fixture's chain.
    for(const char* name:{"state-0.1.0.npst","state-0.2.0.npst","state-package-alone.npst"}) {
        const auto old=readFile(fixturesDir()/"plugin"/name);
        check(mixes(old)==std::vector<Json>(3),std::string(name)+" holds no mix");
        Plugin plugin;plugin.prepare(48000);setGains(plugin,-10,-20);
        check(plugin.restore(old),std::string(name)+" restored");
        check(gains(plugin)==Gains{"0,0 dB","0,0 dB"},"both at 0 dB");
        check(heldPackage(plugin)==old,"its chain saved as it came");
        plugin.prepare(48000);
        check(same(plugin.render(input),expected),std::string(name)+": its sound");
    }
}

void aStateWithoutAChainEmptiesTheInstance() {
    std::cout<<"TEST a state saved without a chain empties the instance, silent again as when it was inserted\n";
    Plugin fresh;fresh.prepare(48000);setGains(fresh,3,0);
    const auto empty=savedState(fresh);
    check(heldPackage(fresh).empty(),"no chain in the state of a new instance");
    const auto input=guitar(48000,1);
    for(const bool prepared:{true,false}) {
        Plugin plugin;
        if(prepared)plugin.prepare(48000);
        check(plugin.restore(fixturePackage()),"a chain");
        if(prepared)check(rms(plugin.render(input).left,24000)>1e-3,"the chain sounds");
        plugin.restore(empty);
        check(plugin.processor.status().error.isEmpty(),"emptied: "+plugin.processor.status().error.toStdString());
        if(!prepared)plugin.prepare(48000);
        // The fade from the former chain, then what the filter of the output's offset still holds,
        // which halves every 22 ms.
        plugin.render(input);
        const auto out=plugin.render(input);
        auto silent=[](const std::vector<float>& side) {return std::all_of(side.begin(),side.end(),[](float v) {return std::abs(v)<1e-9f;});};
        check(silent(out.left) && silent(out.right),"silent, below -180 dBFS");
        check(plugin.processor.status().project.isEmpty(),"no project named");
        check(savedState(plugin)==empty,"saved again, the same state");
        check(plugin.restore(fixturePackage()) && rms(plugin.render(input).left,24000)>1e-3,"a chain again sounds");
    }
}

void aRefusedStateGivesItsParametersOnlyToAnInstanceWithoutAChain() {
    std::cout<<"TEST the state of a refused chain changes nothing of an instance that plays one, and gives its gains to one without\n";
    const auto refused=instanceState(makePackage(Json::array({namBlock("a","x")}),{}),-10,-20);
    Plugin playing;playing.prepare(48000);check(playing.restore(fixturePackage()),"restored");
    setGains(playing,-3,-4);
    check(!playing.restore(refused),"refused");
    check(gains(playing)==Gains{"-3,0 dB","-4,0 dB"} && heldPackage(playing)==fixturePackage(),"the instance as it was");
    Plugin fresh;fresh.prepare(48000);
    check(!fresh.restore(refused),"refused");
    check(gains(fresh)==Gains{"-10,0 dB","-20,0 dB"},"the session's gains kept for its next save");
    // An envelope that cannot be read gives nothing.
    const auto whole=instanceState(fixturePackage(),-10,-20);
    auto later=whole;later[8]=2;
    auto header=whole;header[24]='x';
    for(const std::string& bad:{later,header,whole.substr(0,whole.size()-1),whole.substr(0,20),std::string("other data")}) {
        Plugin plugin;plugin.prepare(48000);setGains(plugin,-3,-4);
        check(!plugin.restore(bad),"refused");
        std::cout<<"REFUSED "<<npl::Editor::errorText(plugin.processor.status())<<"\n";
        check(gains(plugin)==Gains{"-3,0 dB","-4,0 dB"},"the gains stay");
    }
    Plugin padded;
    check(padded.restore(whole+std::string(64,'x')) && heldPackage(padded)==fixturePackage(),"what a host adds after the state is left aside");
}

Json gainAlone() {
    return Json::array({Json{{"id","gain"},{"kind",0},{"processor",1},{"bypassed",false},{"model",nullptr},{"impulseResponse",nullptr},
        {"parameters",{{"gain.db",0}}},{"children",Json::array()}}});
}
std::string packageAt(const Json& volumeDb) {return makePackage(gainAlone(),{},1,"average",Json::object(),volumeDb);}

void theHostGetsWholeWhatTheApplicationCuts() {
    std::cout<<"TEST a chain over the ceiling comes out of the plugin whole, and out of the application's engine cut\n";
    auto plan=gainAlone();plan[0]["parameters"]["gain.db"]=24;
    const auto ceiling=static_cast<float>(namplivi::OutputCeiling);
    const auto input=guitar(48000,1);
    const auto cut=engineDll().render(48000,plan,input,{512});
    Plugin plugin;plugin.prepare(48000);
    check(plugin.restore(makePackage(plan,{})),"restored: "+plugin.processor.status().error.toStdString());
    const auto whole=plugin.render(input,{512});
    std::cout<<"OVER plugin="<<peak(whole.left)<<" application="<<peak(cut.left)<<" ceiling="<<ceiling<<"\n";
    check(peak(whole.left)>4*ceiling && peak(whole.right)>4*ceiling,"the plugin's sound goes over the ceiling");
    check(peak(cut.left)==ceiling && peak(cut.right)==ceiling,"the application's engine cuts at the ceiling");
    // Past the 5 ms fade of the first plan, which the engine applies to what it has cut.
    bool alike=true;
    for(size_t i=4800;i<input.size();++i)
        alike=alike && std::clamp(whole.left[i],-ceiling,ceiling)==cut.left[i] && std::clamp(whole.right[i],-ceiling,ceiling)==cut.right[i];
    check(alike,"bit for bit the same sound, but for what is cut");
}

// The application's own tests play these readings on its rule (crates/namplivi-core/src/output_level.rs).
void anOvershootIsAnnouncedAsInTheApplication() {
    std::cout<<"TEST the plugin announces an overshoot on the readings the application announces it on\n";
    const auto cases=Json::parse(readFile(fixturesDir()/"plugin"/"overshoot.json"));
    check(cases.size()>=7,"the cases");
    for(const auto& one:cases) {
        npl::Overshoot overshoot;npl::Overshoot::Reading reading;
        // A quarter of a second whose sound is `over` decibels over the ceiling as it is heard.
        auto read=[&](double over,bool cut=false) {
            reading.playedSeconds+=.25;reading.cut=cut;
            reading.peak=namplivi::OutputCeiling*std::pow(10.,(over-reading.volumeDb)/20);
            overshoot.read(reading);
        };
        // The readings that may still tell of before a change, of silence.
        auto settle=[&] {for(int i=0;i<3;++i)read(-200);};
        settle();
        size_t at=0;
        for(const auto& step:one["steps"]) {
            const auto where=one["case"].get<std::string>()+", step "+std::to_string(at++);
            if(step.contains("plays")) {
                read(step["plays"].get<double>(),step.value("muted",false));
                const auto said=overshoot.toAnnounce();
                const auto expected=step["says"].is_null() ? std::nullopt : std::optional(step["says"].get<double>());
                check(said==expected,where+": "+(said ? std::to_string(*said) : "nothing"));
            } else if(step.contains("volume")) {reading.volumeDb=step["volume"].get<double>();settle();}
            else if(step.contains("chain")) {overshoot.changed();settle();}
            else {check(step.value("unsaid",false),where);overshoot.notAnnounced();}
        }
    }
    // An automated volume: a loud passage turned down, then a quiet one turned up, never over.
    npl::Overshoot automated;double seconds=0;
    for(int i=0;i<12;++i) {
        const bool loud=i%4<2;
        automated.read({namplivi::OutputCeiling*(loud ? 1.9 : .4),loud ? -6. : 0.,seconds+=.25,false});
        check(!automated.over(),"nothing went over");
    }
}

// The chain's volume is the package's own: the host's "Output volume" comes after it.
void theChainsVolumeComesWithItsPackage() {
    std::cout<<"TEST the chain plays at its package's volume, 0 dB without one, under the host's own output volume\n";
    const auto input=guitar(48000,1);
    const auto level=[&](const Json& volume,bool preparedFirst,float output=0) {
        Plugin plugin;
        if(preparedFirst)plugin.prepare(48000);
        check(plugin.restore(packageAt(volume)),"restored");
        if(!preparedFirst)plugin.prepare(48000);
        setGains(plugin,0,output);
        return rms(plugin.render(input).left,24000);
    };
    const double without=level(Json(),true);
    check(std::abs(level(0,true)/without-1)<1e-6,"0 dB is the sound of a package without a volume");
    for(bool first:{true,false}) {
        const double quieter=level(-20,first);
        std::cout<<"VOLUME without="<<without<<" at -20 dB="<<quieter<<"\n";
        check(std::abs(quieter/without-.1)<1e-4,"-20 dB");
    }
    check(std::abs(level(-20,true,-20)/without-.01)<1e-4,"the host's output volume comes on top");
    for(const Json& bad:{Json(24.5),Json("0")}) {
        Plugin plugin;plugin.prepare(48000);
        check(!plugin.restore(packageAt(bad)),"a volume out of its bounds is refused");
    }
    // The state the host saves gives the package back, and with it the volume.
    Plugin first;first.prepare(48000);first.restore(packageAt(-20));
    Plugin second;second.prepare(48000);check(second.restore(savedState(first)),"restored from the host's state");
    check(std::abs(rms(second.render(input).left,24000)/without-.1)<1e-4,"the volume comes back with the session");
}

void aSectionInvertedByHandKeepsItsSound() {
    std::cout<<"TEST a state saved before project version 8 aligns its sections, but for one with a lane inverted by hand\n";
    const auto late=readFile(fixturesDir()/"models"/"delayed-inverted.nam");
    const auto input=guitar(48000,1);
    const auto play=[&](int version,int invert,int box) {
        auto container=[](const char* id,int kind,Json settings,Json children) {
            return Json{{"id",id},{"kind",kind},{"processor",0},{"bypassed",false},{"model",nullptr},{"impulseResponse",nullptr},
                {"parameters",std::move(settings)},{"children",std::move(children)}};
        };
        const auto plan=Json::array({container("section",1,{{"parallel.compensate",box}},Json::array({
            container("amp",2,{{"lane.invert",invert}},Json::array({namBlock("model",late)})),container("direct",2,{{"lane.invert",0}},Json::array())}))});
        Plugin plugin;plugin.prepare(48000);
        check(plugin.restore(makePackage(plan,{late},1,"average",{{"version",version}})),"restored");
        return plugin.render(input);
    };
    const auto unaligned=play(8,1,0);
    for(const int version:{5,6,7}) {
        check(same(play(version,1,1),unaligned),"a lane inverted by hand: the section plays as it was saved");
        check(same(play(version,0,1),play(8,0,1)),"no lane inverted: the section is aligned");
    }
    check(!same(play(8,1,1),unaligned),"saved since, the box says what it does");
}

void aChainThatCannotBeLoadedGoesBackToTheHostAsItCame() {
    std::cout<<"TEST an instance without a chain gives back to the host the one it could not load, byte for byte, until another replaces it\n";
    const auto allocating=readFile(fixturesDir()/"models"/"allocating-convnet.nam");
    const auto good=fixturePackage();
    auto damaged=good;damaged[damaged.size()/2]^=0x10;
    const auto laterChain=makePackage(Json::array(),{},2);
    const auto unplayable=makePackage(Json::array({namBlock("a",allocating)}),{allocating});
    const Json measured=Json::array({{{"sha256",sha256(allocating)},{"submodel",nullptr},{"reference",1},{"failure",0},{"loudnessDb",-20.5},{"later","kept"}}});
    const auto empty=[&] {Plugin fresh;return savedState(fresh);}();
    for(const bool prepared:{true,false}) for(const std::string& package:{laterChain,damaged,unplayable}) {
        Plugin plugin;if(prepared)plugin.prepare(48000);
        const auto state=instanceState(package,-10,-20,measured);
        check(!plugin.restore(state),"refused");
        const auto shown=npl::Editor::errorText(plugin.processor.status());
        std::cout<<"REFUSED "<<shown<<"\n";
        check(savedState(plugin)==state,"the state given back is the one received");
        plugin.prepare(48000);
        check(npl::Editor::errorText(plugin.processor.status())==shown,"tried again, the window still says why");
        check(savedState(plugin)==state,"and the state is still the one received");
        setGains(plugin,3,4);
        check(savedState(plugin)==instanceState(package,3,4,measured),"the gains moved since, around the same chain");
        // Alone, as 0.1.0 and 0.2.0 saved it.
        check(!plugin.restore(package) && heldPackage(plugin)==package,"the last chain received is the one kept");
        check(plugin.restore(instanceState(good,1,2)) && heldPackage(plugin)==good,"a chain that loads replaces it");
        check(!plugin.restore(state) && heldPackage(plugin)==good,"an instance that has a chain keeps its own");
    }
    const auto whole=instanceState(good,-10,-20);
    auto later=whole;later[8]=2;
    auto header=whole;header[24]='x';
    for(const std::string& state:{later,header,whole.substr(0,whole.size()-1)}) {
        Plugin plugin;plugin.prepare(48000);
        check(!plugin.restore(state) && savedState(plugin)==state,"a state that cannot be read goes back whole");
        setGains(plugin,3,4);plugin.prepare(48000);
        check(savedState(plugin)==state,"the gains moved since stay out of it");
        check(plugin.restore(empty) && heldPackage(plugin).empty(),"a state without a chain replaces it");
        Plugin playing;playing.prepare(48000);check(playing.restore(whole),"restored");
        const auto before=savedState(playing);
        check(!playing.restore(state) && savedState(playing)==before,"an instance that has a chain keeps its own state");
    }
}

// The state of a chain refused on a stereo track, and taken on a mono one.
std::string stateTooLargeInStereo() {
    // Two channels through the chain load each file twice: these blocks pass the engine's budget
    // for a chain's files with two channels, and stay under it with one.
    auto file=readFile(fixturesDir()/"models"/"half-scale.nam");file+=std::string(9*1024*1024,' ');
    Json plan=Json::array();
    for(int i=0;i<16;++i) {plan.push_back(namBlock("b"+std::to_string(i),file));plan.back()["parameters"]={{"nam.output.gain.db",6}};}
    return instanceState(makePackage(plan,{file},1,"dualMono"),-1,0,
        Json::array({{{"sha256",sha256(file)},{"submodel",nullptr},{"reference",namplivi_loudness_reference()},{"failure",0},{"loudnessDb",-20.5},
            {"alignment",{{"method",namplivi_alignment_method()},{"verdict",0},{"delayFrames",0.0},{"inverted",false}}}}}));
}
// The track of `plugin` made mono, and the plugin prepared again by its host.
void makeMono(Plugin& plugin) {
    plugin.processor.releaseResources();
    juce::AudioProcessor::BusesLayout mono;mono.inputBuses.add(juce::AudioChannelSet::mono());mono.outputBuses.add(juce::AudioChannelSet::stereo());
    check(plugin.processor.setBusesLayout(mono),"the track made mono");
    plugin.prepare(48000);
}

void aKeptChainIsTriedAgainWhenTheHostPreparesThePlugin() {
    std::cout<<"TEST a chain refused on a stereo track plays once the track is mono and the host prepares the plugin again\n";
    const auto state=stateTooLargeInStereo();
    Plugin plugin(juce::AudioChannelSet::stereo());plugin.prepare(48000);
    check(!plugin.restore(state),"refused with two channels");
    std::cout<<"REFUSED "<<npl::Editor::errorText(plugin.processor.status())<<"\n";
    const auto kept=savedState(plugin);
    check(kept==state && plugin.processor.getTailLengthSeconds()==0,"kept, and no tail told for it");
    makeMono(plugin);
    check(plugin.processor.status().error.isEmpty() && plugin.processor.status().project=="essai","loaded, the reason gone from the window");
    const auto input=guitar(48000,1);
    const auto played=plugin.render(input);
    check(rms(played.left,24000)>1e-3,"the chain sounds");
    check(savedState(plugin)==state,"and is saved as it came");
    check(plugin.processor.getTailLengthSeconds()>0,"its tail told");
    Plugin other;check(other.restore(kept),"restored");other.prepare(48000);
    check(same(other.render(input),played),"the state given back plays in a plugin that can load it");
}

void damagedPackageIsRefusedAndTheSoundGoesOn() {
    std::cout<<"TEST a damaged package is refused, what was playing goes on, and the window says why\n";
    const auto input=guitar(48000,3);
    const std::vector<float> head(input.begin(),input.begin()+48000),tail(input.begin()+48000,input.end());
    const auto good=fixturePackage();
    auto flipped=good;flipped[flipped.size()/2]^=0x10;
    auto missing=makePackage(Json::array({namBlock("a","x")}),{});
    const auto refused=readFile(fixturesDir()/"models"/"allocating-convnet.nam");
    const auto unplayable=makePackage(Json::array({namBlock("a",refused)}),{refused});
    Plugin untouched;untouched.prepare(48000);untouched.restore(good);
    untouched.render(head);const auto expected=untouched.render(tail);
    for(const std::string* bad:std::initializer_list<const std::string*>{&flipped,&missing,&unplayable}) {
        Plugin plugin;plugin.prepare(48000);plugin.restore(good);plugin.render(head);
        check(!plugin.restore(*bad),"refused");
        const auto status=plugin.processor.status();
        check(status.project==juce::String::fromUTF8("chaîne d'essai"),"the loaded project stays named");
        const auto shown=npl::Editor::errorText(status);
        std::cout<<"REFUSED "<<shown<<"\n";
        check(shown.isNotEmpty(),"the window says why");
        check(same(plugin.render(tail),expected),"the sound goes on, unchanged");
        check(heldPackage(plugin)==good,"the saved state is still the one playing");
    }
    check(npl::Editor::errorText(Plugin().processor.status()).isEmpty(),"no error at first");
}

void aRefusalWhileTheHostIsStoppedLeavesTheChainLastTaken() {
    std::cout<<"TEST a chain taken while the host is stopped is the one heard, though another is refused before the host plays\n";
    const auto input=guitar(48000,2);const auto good=fixturePackage();
    Plugin plugin;plugin.prepare(48000);plugin.restore(makePackage(Json::array(),{}));plugin.render(input);
    check(plugin.restore(good),"taken, no block rendered since");
    // By the engine, which compiles the plan.
    const auto unplayable=readFile(fixturesDir()/"models"/"allocating-convnet.nam");
    check(!plugin.restore(makePackage(Json::array({namBlock("a",unplayable)}),{unplayable})),"refused");
    Plugin expected;expected.prepare(48000);expected.restore(good);
    const auto played=plugin.render(input),reference=expected.render(input);
    double apart=0;for(size_t i=48000;i<input.size();++i)apart=std::max(apart,std::abs(double(played.left[i])-reference.left[i]));
    std::cout<<"LAST TAKEN largest difference="<<apart<<" level="<<rms(reference.left,48000)<<"\n";
    check(rms(reference.left,48000)>1e-3 && apart<1e-5,"the chain last taken sounds");
}

void aPackageRestoredBeforePreparationIsCheckedInFull() {
    std::cout<<"TEST a package the engine would refuse is refused before the host prepares the plugin, the previous one kept\n";
    const auto input=guitar(48000,1);
    const auto good=fixturePackage();
    const auto allocating=readFile(fixturesDir()/"models"/"allocating-convnet.nam");
    const auto otherRate=readFile(fixturesDir()/"models"/"44100.nam");
    Plugin reference;reference.prepare(48000);reference.restore(good);
    const auto expected=reference.render(input);
    for(const std::string* model:std::initializer_list<const std::string*>{&allocating,&otherRate}) {
        const auto bad=makePackage(Json::array({namBlock("a",*model)}),{*model});
        Plugin plugin;
        check(plugin.restore(good),"the good package restored before preparation");
        check(!plugin.restore(bad),"refused before preparation");
        std::cout<<"REFUSED before preparation: "<<npl::Editor::errorText(plugin.processor.status())<<"\n";
        if(model==&otherRate)check(plugin.processor.status().error==juce::String::fromUTF8("Ce modèle NAM n’est pas fait pour 48 kHz, la seule fréquence à laquelle Namplivi joue les modèles."),
            "the engine's reason in the plugin's language");
        check(heldPackage(plugin)==good,"the saved state is still the good one");
        plugin.prepare(48000);
        check(same(plugin.render(input),expected),"once prepared, the good package plays");
    }
}

void variableBlocksGiveTheSameSound() {
    std::cout<<"TEST blocks of any size up to the host's maximum give the same sound\n";
    // The plugin hands the engine at most 8192 frames at a time: these are the engine's blocks.
    const std::vector<int> host{1,7,97,16384,13,441,8193,2048,64};
    const std::vector<size_t> engine{1,7,97,8192,8192,13,441,8192,1,2048,64};
    for(double rate:{48000.0,96000.0,44100.0}) {
        const auto input=guitar(rate,2);
        Plugin a;a.prepare(rate);a.restore(fixturePackage());
        Plugin b;b.prepare(rate);b.restore(fixturePackage());
        const auto steady=a.render(input,{512}),varied=b.render(input,host);
        check(same(varied,engineDll().render(rate,fixturePlan(scratch("var-reference")),input,engine)),"the engine's sound for the same blocks");
        double worst=0;
        for(size_t i=0;i<input.size();++i)worst=std::max({worst,double(std::abs(steady.left[i]-varied.left[i])),double(std::abs(steady.right[i]-varied.right[i]))});
        std::cout<<"BLOCKS rate="<<rate<<" largest difference between steady and varied blocks "<<worst<<"\n";
        // At 44.1 kHz the engine's resampler, between two non-multiple rates, rounds differently
        // with the block partition (measured: 7.3e-12 between blocks of 512 and of 8192). Between
        // whole-ratio rates and at 48 kHz, the sound is bit for bit the same.
        if(std::fmod(std::max(rate,48000.0),std::min(rate,48000.0))==0)check(same(steady,varied),"bit for bit the same sound");
        else check(worst<1e-9,"the same sound to rounding (below -180 dBFS)");
    }
}

// Processes `input` by blocks of 512 on another thread, each with the calls JUCE's VST3 wrapper
// makes on the audio thread, while this one holds the plugin's locks and the engine's: a lock
// taken would hold the processing back past the ceiling. Whether it finished in time, and the
// allocations it made.
std::pair<bool,unsigned long long> processedHoldingLocks(Plugin& plugin,const std::vector<float>& input) {
    juce::AudioBuffer<float> buffer(2,512);juce::MidiBuffer midi;
    struct Held { std::function<void()> run; } held;
    std::promise<unsigned long long> processed;auto counted=processed.get_future();
    std::thread processing;bool finished=false;
    held.run=[&] {
        processing=std::thread([&] {
            unsigned long long allocations=0;
            for(size_t offset=0;offset+512<=input.size();offset+=512) {
                std::copy_n(input.data()+offset,512,buffer.getWritePointer(0));
                namplivi::AllocationScope scope;
                plugin.processor.setNonRealtime(false);plugin.processor.processBlock(buffer,midi);
                allocations+=namplivi::allocations+namplivi::deallocations;
            }
            processed.set_value(allocations);
        });
        finished=counted.wait_for(std::chrono::seconds(10))==std::future_status::ready;
    };
    plugin.processor.holdingLocksForTests([&] {
        check(namplivi_hold_control(plugin.processor.engineHandle(),[](void* context) {static_cast<Held*>(context)->run();},&held)==NAMPLIVI_OK,"locks held");
    });
    // The locks released, the processing ends in any case.
    processing.join();
    return {finished,counted.get()};
}

void processingTakesNoLockAndAllocatesNothing() {
    std::cout<<"TEST processing takes no lock and allocates nothing, a new package arriving meanwhile\n";
    Plugin plugin;plugin.prepare(48000,512);plugin.restore(fixturePackage());
    const auto input=guitar(48000,.5);
    const auto [finished,held]=processedHoldingLocks(plugin,input);
    check(finished,"processing went on while the plugin's and the engine's locks were held");
    check(held==0,"no allocation in the wrapper's calls");
    juce::AudioBuffer<float> buffer(2,512);juce::MidiBuffer midi;
    // A new package published while the audio runs: the swap happens on the audio thread.
    std::atomic<bool> done{false};
    std::thread publisher([&] {for(int i=0;i<4;++i)plugin.restore(fixturePackage());done=true;});
    unsigned long long allocations=0;size_t offset=0;
    while(!done) {
        std::copy_n(input.data()+(offset%(input.size()-512)),512,buffer.getWritePointer(0));offset+=512;
        namplivi::AllocationScope scope;plugin.processor.processBlock(buffer,midi);allocations+=namplivi::allocations+namplivi::deallocations;
    }
    publisher.join();
    check(allocations==0,"no allocation in processBlock while plans change");
    NampliviTelemetry telemetry{};check(namplivi_poll(plugin.processor.engineHandle(),&telemetry,sizeof(telemetry))==NAMPLIVI_OK,"poll");
    check(telemetry.rtAllocations==0 && telemetry.faults==0,"the engine saw no allocation and no fault");
}

void announcedLatencyIsTheMeasuredOne() {
    std::cout<<"TEST the latency announced to the host is the one measured, at 44.1, 48 and 96 kHz\n";
    const auto empty=makePackage(Json::array(),{});
    for(double rate:{44100.0,48000.0,96000.0}) {
        Plugin plugin;plugin.prepare(rate);check(plugin.restore(empty),"empty chain");
        const long announced=plugin.processor.getLatencySamples();
        // Band-limited impulses at many phases: the boundary passes nothing above 24 kHz.
        constexpr size_t Phases=32,Spacing=4096;constexpr long Half=64;
        std::vector<float> pulse(2*Half+1);
        for(long j=-Half;j<=Half;++j) {
            const double cutoff=2*20000/rate,x=cutoff*j,window=.42+.5*std::cos(Pi*j/Half)+.08*std::cos(2*Pi*j/Half);
            pulse[static_cast<size_t>(j+Half)]=static_cast<float>(.5*cutoff*(j==0 ? 1 : std::sin(Pi*x)/(Pi*x))*window);
        }
        const size_t warm=static_cast<size_t>(rate);
        std::vector<float> input(warm+Phases*Spacing+Spacing,0.f);
        for(size_t k=0;k<Phases;++k)std::copy(pulse.begin(),pulse.end(),input.begin()+static_cast<long>(warm+k*Spacing+k)-Half);
        const auto output=plugin.render(input,{441,97,8192}).left;
        long sum=0,low=LONG_MAX,high=LONG_MIN;
        for(size_t k=0;k<Phases;++k) {
            const size_t at=warm+k*Spacing+k;size_t peak=at;
            for(size_t i=at;i<at+Spacing-Phases;++i)if(std::abs(output[i])>std::abs(output[peak]))peak=i;
            const long deviation=static_cast<long>(peak-at)-announced;
            sum+=deviation;low=std::min(low,deviation);high=std::max(high,deviation);
        }
        std::cout<<"LATENCY rate="<<rate<<" announced="<<announced<<" deviation "<<low<<".."<<high<<"\n";
        check(announced>0,"a latency is announced");
        check(low>=-1 && high<=1 && std::lround(double(sum)/Phases)==0,"announced latency is the impulses' mean delay");
        if(rate==48000)check(low==0 && high==0 && announced==long(npl::Processor::ChainBlock),"at 48 kHz exactly the chain block");
        plugin.restore(fixturePackage());
        check(plugin.processor.getLatencySamples()==announced,"loading a chain does not change it");
    }
}

void offlineRenderRightAfterRestoreDoesNotStartWithSilence() {
    std::cout<<"TEST an offline render started right after the restore does not start with silence\n";
    const auto input=guitar(48000,.5);
    const auto reference=engineDll().render(48000,fixturePlan(scratch("offline-reference")),input);
    for(bool restoreFirst:{false,true}) {
        Plugin plugin;plugin.processor.setNonRealtime(true);
        if(restoreFirst)plugin.restore(fixturePackage());
        plugin.prepare(48000);
        if(!restoreFirst)plugin.restore(fixturePackage());
        const auto rendered=plugin.render(input,{4096});
        check(same(rendered,reference),"the render is the engine's from its first sample");
        const auto latency=static_cast<size_t>(plugin.processor.getLatencySamples());
        double early=0;for(size_t i=latency;i<latency+480;++i)early=std::max(early,double(std::abs(rendered.left[i])));
        check(early>1e-3,"sound within 10 ms of the latency");
    }
}

void hostParametersActInDecibels() {
    std::cout<<"TEST the input gain and the output volume act, in dB, and read in dB\n";
    Plugin plugin;plugin.prepare(48000);plugin.restore(makePackage(Json::array(),{}));
    check(plugin.processor.getParameters().size()==2,"two host parameters");
    auto* input=plugin.processor.parameters.getParameter(npl::Processor::InputGainId);
    auto* output=plugin.processor.parameters.getParameter(npl::Processor::OutputVolumeId);
    check(input->getName(64)==juce::String::fromUTF8("Gain d’entrée") && output->getName(64)=="Volume de sortie","names");
    check(input->getText(input->getDefaultValue(),64)=="0,0 dB","default 0 dB, read with its unit and the French separator");
    check(plugin.processor.parameters.getRawParameterValue(npl::Processor::InputGainId)->load()==0.f,"the default is exactly 0 dB");
    check(input->getText(input->convertTo0to1(-60.f),64)=="-60,0 dB" && input->getText(input->convertTo0to1(24.f),64)=="24,0 dB","bounds");
    check(std::abs(input->convertFrom0to1(input->getValueForText("-6,5 dB"))+6.5f)<1e-4f,"typed value, either separator");
    // The engine's output removes a constant level: the level is an alternation of sign at every sample.
    std::vector<float> tone(48000);for(size_t i=0;i<tone.size();++i)tone[i]=i%2 ? -.25f : .25f;
    auto ratio=[&] {const auto out=plugin.render(tone).left;return std::abs(double(out.back())-out[out.size()-2])/.5;};
    check(std::abs(ratio()-1)<1e-6,"unity at 0 dB");
    input->setValueNotifyingHost(input->convertTo0to1(-6.f));
    check(std::abs(20*std::log10(ratio())+6)<1e-3,"input gain -6 dB");
    output->setValueNotifyingHost(output->convertTo0to1(-12.f));
    check(std::abs(20*std::log10(ratio())+18)<1e-3,"output volume -12 dB on top");
}

void stereoInputIsTakenAsItsMean() {
    std::cout<<"TEST a stereo input is taken as the mean of its two channels\n";
    const auto left=guitar(48000,1);std::vector<float> right(left.size()),mean(left.size());
    for(size_t i=0;i<left.size();++i) {right[i]=left[(i*7)%left.size()]*.5f;mean[i]=(left[i]+right[i])*.5f;}
    Plugin stereo(juce::AudioChannelSet::stereo());stereo.prepare(48000);stereo.restore(fixturePackage());
    Plugin mono;mono.prepare(48000);mono.restore(fixturePackage());
    check(same(stereo.render(left,{512},&right),mono.render(mean)),"stereo plays as its mean");
    Plugin layouts;
    juce::AudioProcessor::BusesLayout bad;bad.inputBuses.add(juce::AudioChannelSet::mono());bad.outputBuses.add(juce::AudioChannelSet::mono());
    check(!layouts.processor.checkBusesLayoutSupported(bad),"the output is always stereo");
}

// The fixture's chain, a stereo impulse response and a parallel section among its blocks, in a
// package that takes its input as `mode` says.
std::string fixtureWithInputMode(const std::string& mode) {
    const auto fixture=fixturePackage();
    const auto state=npl::readState(fixture.data(),fixture.size());
    std::vector<std::string> files;for(const auto& file:state.files)files.emplace_back(file.bytes);
    return makePackage(state.plan,files,1,mode);
}

void inputModesTakeTheStereoInputAsChosen() {
    std::cout<<"TEST each input mode takes a stereo input as chosen, a mono input as it is, and is no host parameter\n";
    const auto left=guitar(48000,1);std::vector<float> right(left.size()),mean(left.size());
    for(size_t i=0;i<left.size();++i) {right[i]=left[(i*7)%left.size()]*.5f;mean[i]=(left[i]+right[i])*.5f;}
    auto mono=[&](const std::vector<float>& input) {
        Plugin plugin;plugin.prepare(48000);check(plugin.restore(fixturePackage()),"mono reference");
        return plugin.render(input);
    };
    auto stereo=[&](const std::string& mode,const std::vector<float>& l,const std::vector<float>& r) {
        Plugin plugin(juce::AudioChannelSet::stereo());plugin.prepare(48000);
        check(plugin.restore(fixtureWithInputMode(mode)),mode+" restored: "+plugin.processor.status().error.toStdString());
        return plugin.render(l,{512},&r);
    };
    const auto ofLeft=mono(left),ofRight=mono(right);
    check(same(stereo("average",left,right),mono(mean)),"average plays the mean");
    const auto both=stereo("average",left,left);
    check(same(both,ofLeft) && rms(both.left)>1e-3,"average keeps the level of a signal on both channels");
    check(same(stereo("left",left,right),ofLeft),"left only ignores the right channel");
    check(same(stereo("right",left,right),ofRight),"right only ignores the left channel");
    const auto dual=stereo("dualMono",left,right);
    check(same({dual.left,dual.left},{ofLeft.left,ofLeft.left}),"dual mono: the left output is the chain's left of the left channel");
    check(same({dual.right,dual.right},{ofRight.right,ofRight.right}),"dual mono: the right output is the chain's right of the right channel");
    for(const std::string mode:{"left","right","dualMono"}) {
        Plugin plugin;plugin.prepare(48000);check(plugin.restore(fixtureWithInputMode(mode)),"mono bus restore");
        check(same(plugin.render(left),ofLeft),"a mono input ignores the mode "+mode);
    }
    Plugin refused;refused.prepare(48000);
    check(!refused.restore(fixtureWithInputMode("surround")),"an unknown mode is refused");
    Plugin plugin(juce::AudioChannelSet::stereo());
    plugin.restore(fixtureWithInputMode("dualMono"));
    check(plugin.processor.getParameters().size()==2,"the mode is no host parameter");
    for(auto* parameter:plugin.processor.getParameters())
        check(!parameter->getName(64).containsIgnoreCase("mode"),"no host parameter named after the mode");
}

void anInvalidInputValueNeverSilencesTheInstance() {
    std::cout<<"TEST a NaN or an infinity in the input, on either channel, plays as a silent sample: nothing invalid comes out and the sound goes on\n";
    constexpr float Infinite=std::numeric_limits<float>::infinity();
    constexpr size_t At=24100; // Inside a block, the sound established.
    for(double rate:{48000.0,44100.0})for(const std::string mode:{"average","dualMono"})for(int channel:{0,1}) {
        const auto input=guitar(rate,1.5);
        auto played=[&](const std::vector<float>& left,const std::vector<float>& right,uint64_t faults) {
            Plugin plugin(juce::AudioChannelSet::stereo());plugin.prepare(rate);
            check(plugin.restore(fixtureWithInputMode(mode)),"restored");
            auto out=plugin.render(left,{512},&right);
            NampliviTelemetry t{};check(namplivi_poll(plugin.processor.engineHandle(),&t,sizeof(t))==NAMPLIVI_OK,"poll");
            check(t.faults==faults && !t.muted,"each invalid value counted, the engine not muted");
            return out;
        };
        const std::vector<float> values{std::numeric_limits<float>::quiet_NaN(),Infinite,-Infinite};
        std::vector<float> invalid[]{input,input},silenced[]{input,input};
        for(size_t i=0;i<values.size();++i) {
            const size_t at=At+i*1000;
            invalid[channel][at]=values[i];silenced[channel][at]=0;
            // The mean of the two channels is invalid as a whole.
            if(mode=="average")silenced[1-channel][at]=0;
        }
        const auto out=played(invalid[0],invalid[1],values.size());
        for(const auto* side:{&out.left,&out.right}) {
            check(std::all_of(side->begin(),side->end(),[](float v) {return std::isfinite(v);}),"no invalid value comes out");
            check(rms(*side,At+4000)>1e-4,"the sound goes on");
        }
        check(same(out,played(silenced[0],silenced[1],0)),"as if the invalid samples were silent");
    }
}

void theWindowIsReadWithTheKeyboard() {
    std::cout<<"TEST the window's controls are named, reached with Tab, and say the state; the errors field exists only with an error\n";
    Plugin plugin;plugin.prepare(48000);
    std::unique_ptr<juce::AudioProcessorEditor> created(plugin.processor.createEditor());
    auto& editor=dynamic_cast<npl::Editor&>(*created);
    auto pump=[&] {plugin.processor.dispatchPendingMessages();};
    auto tabOrder=[&] {return editor.createKeyboardFocusTraverser()->getAllComponents(&editor);};
    auto named=[&](const std::vector<juce::Component*>& controls) {
        for(auto* control:controls) {
            check(control->getTitle().isNotEmpty() && control->getWantsKeyboardFocus() && control->isVisible(),"named and focusable");
            check(control->isAccessible(),"exposed to the screen reader");
        }
    };
    const std::vector<juce::Component*> calm{&editor.edit,&editor.state},troubled{&editor.edit,&editor.state,&editor.errors};
    std::cout<<"WINDOW button="<<editor.edit.getTitle()<<" | "<<editor.state.getTitle()<<": "<<editor.state.getText()
        <<" | errors field: "<<(editor.errors.isVisible() ? "shown" : "hidden")<<"\n";
    check(tabOrder()==calm,"just after the insertion, Tab goes button, state, and nothing else");
    named(calm);
    // A hidden component is left out of the window's accessibility tree as well as of Tab.
    check(!editor.errors.isVisible(),"no errors field");
    check(editor.state.getText()==juce::String::fromUTF8("Aucune chaîne chargée."),"nothing loaded yet, and nothing about the link");
    plugin.restore(fixturePackage());pump();
    check(editor.state.getText()==juce::String::fromUTF8("Chaîne : chaîne d'essai."),"the project");
    check(tabOrder()==calm,"a loaded project is no error");
    // No application answers, and none is launched: the window says so.
    plugin.processor.setDiscoveryFile(scratch("window-channel").getChildFile("channel.json"));
    plugin.processor.setApplication({});
    editor.edit.onClick();
    for(int i=0;i<200 && npl::Editor::errorText(plugin.processor.status()).isEmpty();++i)
        std::this_thread::sleep_for(std::chrono::milliseconds(10));
    pump();
    std::cout<<"WINDOW after the button, no application: "<<editor.state.getText()<<" | "<<editor.errors.getTitle()<<": "<<editor.errors.getText()<<"\n";
    check(editor.state.getText()==juce::String::fromUTF8("Chaîne : chaîne d'essai."),"a failed link leaves the state as it was");
    check(tabOrder()==troubled,"an error: Tab goes button, state, errors");
    named(troubled);
    check(editor.errors.getText()==juce::String::fromUTF8("L’application Namplivi ne répond pas. Ouvrez-la, puis recommencez."),"why, in plain words");
    auto bad=fixturePackage();bad[bad.size()/2]^=0x10;plugin.restore(bad);pump();
    std::cout<<"WINDOW after a damaged package: "<<editor.errors.getText()<<"\n";
    check(editor.errors.getText().startsWith(juce::String::fromUTF8("Cette chaîne est illisible")),"the error in plain words");
    check(tabOrder()==troubled,"the errors field still there");
}

void theFieldsGiveTheirTextAsAReadOnlyValue() {
    std::cout<<"TEST the State and Errors fields give the screen reader their name, and their text as a read-only value that follows it\n";
    Plugin plugin;plugin.prepare(48000);
    std::unique_ptr<juce::AudioProcessorEditor> created(plugin.processor.createEditor());
    auto& editor=dynamic_cast<npl::Editor&>(*created);
    // A component has an accessibility handler only in a window: a hidden one, never shown.
    editor.addToDesktop(0);
    auto pump=[&] {plugin.processor.dispatchPendingMessages();};
    auto exposed=[&](juce::TextEditor& field,const char* name,const juce::String& text,const std::string& when) {
        auto* handler=field.getAccessibilityHandler();
        check(handler!=nullptr,when+": "+name+" exposed");
        auto* value=handler->getValueInterface();
        check(value!=nullptr,when+": "+name+" has a value");
        std::cout<<"VALUE "<<when<<": "<<handler->getTitle()<<" = "<<value->getCurrentValueAsString()<<"\n";
        check(handler->getTitle()==juce::String::fromUTF8(name),when+": "+name+" keeps its name");
        check(value->isReadOnly(),when+": "+name+" read-only");
        check(value->getCurrentValueAsString()==text && field.getText()==text,when+": "+name+" gives the text it shows");
        check(handler->getTextInterface()!=nullptr && handler->getTextInterface()->getText({0,text.length()})==text,
            when+": "+name+" still read word by word");
    };
    exposed(editor.state,"État",juce::String::fromUTF8("Aucune chaîne chargée."),"inserted");
    plugin.restore(fixturePackage());pump();
    exposed(editor.state,"État",juce::String::fromUTF8("Chaîne : chaîne d'essai."),"loaded");
    plugin.processor.setDiscoveryFile(scratch("window-value-channel").getChildFile("channel.json"));
    plugin.processor.setApplication({});
    editor.edit.onClick();
    for(int i=0;i<200 && npl::Editor::errorText(plugin.processor.status()).isEmpty();++i)
        std::this_thread::sleep_for(std::chrono::milliseconds(10));
    pump();
    exposed(editor.errors,"Erreurs",juce::String::fromUTF8("L’application Namplivi ne répond pas. Ouvrez-la, puis recommencez."),"no application");
    editor.removeFromDesktop();
}

void theWindowKeepsF6() {
    std::cout<<"TEST the window keeps F6 and Shift+F6, and leaves the host its other keys\n";
    Plugin plugin;plugin.prepare(48000);
    std::unique_ptr<juce::AudioProcessorEditor> created(plugin.processor.createEditor());
    auto& editor=dynamic_cast<npl::Editor&>(*created);
    using juce::KeyPress;using juce::ModifierKeys;
    // Outside a host, the window has no list of plugins to give the focus to: the key is kept all
    // the same.
    check(editor.keyPressed(KeyPress(KeyPress::F6Key)),"F6 is kept");
    check(editor.keyPressed(KeyPress(KeyPress::F6Key,ModifierKeys::shiftModifier,0)),"Shift+F6 is kept");
    check(!editor.keyPressed(KeyPress(KeyPress::F6Key,ModifierKeys::ctrlModifier,0)),"Ctrl+F6 is the host's");
    check(!editor.keyPressed(KeyPress(KeyPress::F5Key)),"F5 is the host's");
    check(!editor.keyPressed(KeyPress(KeyPress::spaceKey)),"Space is the host's");
}

// An application as the plugin meets it: a listener on the loopback address, its port and token in
// a discovery file, answering the plugin's first message with `answer`.
struct FakeApplication {
    juce::StreamingSocket listener;
    juce::File discovery;
    std::unique_ptr<juce::StreamingSocket> connection;
    npl::Message hello;
    explicit FakeApplication(const juce::File& folder) : discovery(folder.getChildFile("channel.json")) {
        check(listener.createListener(0,"127.0.0.1"),"listening");
        discovery.replaceWithText(Json{{"port",listener.getBoundPort()},{"token","jeton"},{"process",1}}.dump());
    }
    // Waits for the plugin, reads its first message and answers it.
    void admit(const Json& answer) {
        check(listener.waitUntilReady(true,10000)==1,"the plugin connects");
        connection.reset(listener.waitForNextConnection());check(connection!=nullptr,"connection");
        check(npl::readFrame(*connection,hello,10000),"the plugin's first message");
        npl::writeFrame(*connection,{answer,{}});
    }
};

// Waits until the window's texts satisfy `done`, pumping the window's messages.
template<class F> void waitWindow(Plugin& plugin,F&& done) {
    for(int i=0;i<500 && !done(plugin.processor.status());++i)std::this_thread::sleep_for(std::chrono::milliseconds(10));
    plugin.processor.dispatchPendingMessages();
    check(done(plugin.processor.status()),"the window's texts changed in time");
}

void theWindowSaysWhenTheApplicationIsLinked() {
    std::cout<<"TEST the window says when the application is linked, and the plugin says who it is\n";
    Plugin plugin;plugin.prepare(48000);check(plugin.restore(fixturePackage()),"restored");
    FakeApplication application(scratch("linked-channel"));
    plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
    plugin.processor.editRequested();
    waitWindow(plugin,[](const npl::Status& s) {return s.link==juce::String::fromUTF8("Connexion à Namplivi…");});
    check(npl::Editor::stateText(plugin.processor.status())==juce::String::fromUTF8("Chaîne : chaîne d'essai. Connexion à Namplivi…"),
        "the state line while linking");
    application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    waitWindow(plugin,[](const npl::Status& s) {return s.link==juce::String::fromUTF8("Relié à Namplivi.");});
    const auto& hello=application.hello;
    std::cout<<"HELLO "<<hello.body.dump()<<" package "<<hello.attachment.size()<<" bytes\n";
    check(hello.body["type"]=="hello" && hello.body["protocol"]==npl::Protocol && hello.body["token"]=="jeton","the first message, with the token");
    check(hello.body["instance"]=="fixture-instance","the instance's identifier, from its package");
    check(hello.attachment==fixturePackage(),"its package");
    // In a DAW the host holds the device: the plugin compiles no ASIO nor Core Audio device of its
    // own and does not say it has one.
    check((hello.body["features"].get<uint32_t>() & (NAMPLIVI_FEATURE_ASIO|NAMPLIVI_FEATURE_COREAUDIO))==0,"the plugin says it has no device of its own");
    check(std::unique_ptr<juce::AudioIODeviceType>(juce::AudioIODeviceType::createAudioIODeviceType_ASIO())==nullptr,"the plugin compiles no ASIO");
    check(npl::Editor::stateText(plugin.processor.status())==juce::String::fromUTF8("Chaîne : chaîne d'essai. Relié à Namplivi."),"the state line");
    application.connection.reset();
    waitWindow(plugin,[](const npl::Status& s) {return s.link.isEmpty();});
    check(npl::Editor::stateText(plugin.processor.status())==juce::String::fromUTF8("Chaîne : chaîne d'essai."),
        "the application closed, the state says nothing more of the link");
    check(npl::Editor::errorText(plugin.processor.status()).isEmpty(),"a closed application is no error");
}

#if JUCE_MAC
// An application bundle whose executable, a shell script, runs `script`.
juce::File scriptBundle(const juce::File& folder,const juce::String& script) {
    const auto bundle=folder.getChildFile("Namplivi.app");
    const auto executable=bundle.getChildFile("Contents/MacOS/namplivi");
    check(executable.getParentDirectory().createDirectory().wasOk(),"the bundle's folders");
    bundle.getChildFile("Contents/Info.plist").replaceWithText(R"(<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.namplivi.plugin-tests.application</string>
<key>CFBundleExecutable</key><string>namplivi</string>
<key>CFBundlePackageType</key><string>APPL</string>
</dict></plist>
)");
    // Unix line endings: with JUCE's default CRLF, launchd finds no "/bin/sh\r" to run.
    executable.replaceWithText("#!/bin/sh\n"+script+"\n",false,false,"\n");
    check(executable.setExecutePermission(true),"the script made executable");
    return bundle;
}

void theApplicationIsFoundByItsRecordedPathOtherwiseByItsIdentifier() {
    std::cout<<"TEST on the Mac the plugin finds the application at the path recorded for it, otherwise by its bundle identifier\n";
    const auto folder=scratch("find");
    const auto recorded=scriptBundle(folder,"exit 0");
    const auto finder=juce::File("/System/Library/CoreServices/Finder.app");
    check(npl::findApplication(recorded.getFullPathName(),"com.apple.finder")==recorded,"the recorded application first");
    check(npl::findApplication(folder.getChildFile("Gone.app").getFullPathName(),"com.apple.finder")==finder,
        "a recorded application that is gone: the one of that identifier");
    check(npl::findApplication({},"com.apple.finder")==finder,"nothing recorded: the one of that identifier");
    check(npl::findApplication({},"com.namplivi.plugin-tests.nothing")==juce::File(),"none of either: no application");
}

void aFoundApplicationBundleIsLaunchedAndLinked() {
    std::cout<<"TEST on the Mac the plugin launches the application bundle when none answers, and links to it\n";
    const auto folder=scratch("launch");
    Plugin plugin;plugin.prepare(48000);check(plugin.restore(fixturePackage()),"restored");
    FakeApplication application(folder);
    // The discovery file appears only once the bundle has run.
    const auto written=folder.getChildFile("written.json");
    check(application.discovery.moveFileTo(written),"the discovery file put aside");
    const auto bundle=scriptBundle(folder,"cp '"+written.getFullPathName()+"' '"+application.discovery.getFullPathName()+"'");
    plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication(bundle);
    plugin.processor.editRequested();
    application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    waitWindow(plugin,[](const npl::Status& s) {return s.link==juce::String::fromUTF8("Relié à Namplivi.");});
    check(application.hello.body["token"]=="jeton","the launched application's discovery file read");
}

void aGoneApplicationIsSaidNotFound() {
    std::cout<<"TEST on the Mac a recorded application that is gone is said not found\n";
    const auto folder=scratch("gone");
    Plugin plugin;plugin.prepare(48000);
    plugin.processor.setDiscoveryFile(folder.getChildFile("channel.json"));
    plugin.processor.setApplication(folder.getChildFile("Gone.app"));
    plugin.processor.editRequested();
    waitWindow(plugin,[](const npl::Status& s) {return s.linkError.isNotEmpty();});
    check(npl::Editor::errorText(plugin.processor.status())==juce::String::fromUTF8("Application Namplivi introuvable : réinstallez Namplivi."),
        "the application said not found");
}

// The account's home, as the system's user database gives it, whatever the environment says.
juce::File accountHome() {
    const auto* entry=getpwuid(getuid());
    check(entry!=nullptr && entry->pw_dir!=nullptr,"the system names the account's home");
    return juce::File(juce::String::fromUTF8(entry->pw_dir));
}

void inTheAudioUnitsSandboxTheDataFolderStaysTheApplications() {
    std::cout<<"TEST on the Mac, in the environment the Audio Unit's sandbox gives it, the plugin reads the application's data folder\n";
    // The App Sandbox points HOME and CFFIXED_USER_HOME, which NSHomeDirectory reads first, at the
    // extension's container. A child process of plugin_tests, started with both set to a folder
    // of the test, stands in for it: the sandbox's own refusals were measured on the Mac apart.
    const auto container=scratch("container");
    const auto self=juce::File::getSpecialLocation(juce::File::currentExecutableFile).getFullPathName().toStdString();
    const auto home="HOME="+container.getFullPathName().toStdString();
    const auto fixed="CFFIXED_USER_HOME="+container.getFullPathName().toStdString();
    const auto printed=container.getChildFile("printed.txt").getFullPathName().toStdString();
    std::vector<char*> arguments{const_cast<char*>(self.c_str()),const_cast<char*>("--data-folder"),const_cast<char*>(printed.c_str()),nullptr};
    std::vector<char*> environment{const_cast<char*>(home.c_str()),const_cast<char*>(fixed.c_str()),nullptr};
    pid_t child=0;
    check(posix_spawn(&child,self.c_str(),nullptr,nullptr,arguments.data(),environment.data())==0,"the child started");
    int status=0;
    check(waitpid(child,&status,0)==child && WIFEXITED(status) && WEXITSTATUS(status)==0,"the child ended well");
    juce::StringArray lines;lines.addLines(container.getChildFile("printed.txt").loadFileAsString());
    check(lines.size()>=2,"the child printed its folders");
    std::cout<<"CHILD home "<<lines[0]<<" | data "<<lines[1]<<"\n";
    check(juce::File(lines[0])==container,"the stand-in moved the child's home to the container");
    const auto data=accountHome().getChildFile("Library/Application Support/Namplivi");
    check(juce::File(lines[1])==data,"the data folder is the account's, not the container's");
}

void theAudioUnitFindsTheApplicationThatCarriesIt() {
    std::cout<<"TEST on the Mac the Audio Unit's code finds the application that carries it, without looking on disk\n";
    const juce::File framework("/Applications/Namplivi.app/Contents/Frameworks/NampliviAudioUnit.framework/Versions/A/NampliviAudioUnit");
    check(npl::enclosingApplication(framework)==juce::File("/Applications/Namplivi.app"),"the framework's application");
    const juce::File extension("/Volumes/Disk/Namplivi.app/Contents/PlugIns/Namplivi.appex/Contents/MacOS/Namplivi");
    check(npl::enclosingApplication(extension)==juce::File("/Volumes/Disk/Namplivi.app"),"the extension's application");
    check(npl::enclosingApplication(juce::File("/Library/Audio/Plug-Ins/VST3/Namplivi.vst3/Contents/MacOS/Namplivi"))==juce::File(),
        "an installed VST3 lies in no application");
    check(npl::carryingApplication()==juce::File(),"plugin_tests lies in no application");
}

#endif

void theTrackNameFollowsTheHost() {
    std::cout<<"TEST the track's name goes in the first message, and a new name in the telemetry that follows\n";
    Plugin plugin;plugin.prepare(48000);check(plugin.restore(fixturePackage()),"restored");
    juce::AudioProcessor::TrackProperties properties;properties.name=juce::String("Rythmique");
    plugin.processor.updateTrackProperties(properties);
    FakeApplication application(scratch("track-channel"));
    plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
    plugin.processor.editRequested();
    application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    check(application.hello.body["track"]=="Rythmique","the track's name in the first message");
    properties.name=juce::String("Solo");plugin.processor.updateTrackProperties(properties);
    // Telemetry goes out every 250 ms: within two seconds, one carries the new name.
    npl::Message message;bool renamed=false;
    const auto until=std::chrono::steady_clock::now()+std::chrono::seconds(2);
    while(!renamed && std::chrono::steady_clock::now()<until && npl::readFrame(*application.connection,message,2000))
        renamed=message.body.value("type",std::string())=="telemetry" && message.body["track"]=="Solo";
    check(renamed,"the new name in the telemetry");
}

void aChainThatCannotBeLoadedGoesToTheApplication() {
    std::cout<<"TEST an instance that could not load its chain sends it to the application, whose next chain replaces it\n";
    const auto otherRate=readFile(fixturesDir()/"models"/"44100.nam");
    const auto package=makePackage(Json::array({namBlock("a",otherRate)}),{otherRate});
    auto unreadable=instanceState(package);unreadable[8]=2;
    for(const auto& [state,sent]:{std::pair{instanceState(package,-10,-20),package},std::pair{unreadable,unreadable}}) {
        Plugin plugin;plugin.prepare(48000);check(!plugin.restore(state),"refused");
        FakeApplication application(scratch("kept-channel"));
        plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
        plugin.processor.editRequested();
        application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
        check(application.hello.attachment==sent,"the application receives what was kept");
        int next=0;
        auto publish=[&](const std::string& chain) {
            npl::writeFrame(*application.connection,{{{"type","publish"},{"id",++next}},chain});
            for(npl::Message reply;npl::readFrame(*application.connection,reply,10000);)
                if(reply.body.value("type",std::string())=="reply")return reply.body.value("ok",false);
            throw std::runtime_error("no reply");
        };
        check(!publish(package) && savedState(plugin)==state,"a chain of the application refused in its turn replaces nothing");
        check(publish(fixturePackage()) && heldPackage(plugin)==fixturePackage(),"a chain that loads replaces it");
        check(plugin.processor.status().error.isEmpty(),"the reason gone from the window");
    }
}

// What stands in for the screen reader's voice: the tests never speak to the user's. What the plugin
// gives it is what it gives Prism.
struct Heard {
    std::mutex lock;
    std::vector<std::string> sentences;
    bool deaf=false; // No screen reader runs.
    Heard() {
        npl::Processor::setVoiceForTests([this](const std::string& text) {
            std::lock_guard guard(lock);
            if(!deaf)sentences.push_back(text);
            return !deaf;
        });
    }
    ~Heard() {npl::Processor::setVoiceForTests({});}
    void setDeaf(bool value) {std::lock_guard guard(lock);deaf=value;}
    std::vector<std::string> all() {std::lock_guard guard(lock);return sentences;}
};
// A second of an alternating signal at `level`, played as a host plays it, in real time, so that the
// announcer, which reads the level four times a second, reads it as it plays.
void playSecond(Plugin& plugin,float level) {
    std::vector<float> block(4800);for(size_t i=0;i<block.size();++i)block[i]=i%2 ? -level : level;
    for(int i=0;i<10;++i) {plugin.render(block);std::this_thread::sleep_for(std::chrono::milliseconds(100));}
}
void nameTheTrack(Plugin& plugin,const char* name) {
    juce::AudioProcessor::TrackProperties track;track.name=juce::String::fromUTF8(name);plugin.processor.updateTrackProperties(track);
}
constexpr float AtTheCeiling=static_cast<float>(namplivi::OutputCeiling);
float over(double decibels) {return AtTheCeiling*static_cast<float>(std::pow(10.,decibels/20));}

void thePluginAloneAnnouncesItsOvershoot() {
    std::cout<<"TEST alone in a host, the plugin says by how much its output is over, the output volume included, and its window keeps it\n";
    Heard heard;
    const auto errors=[](Plugin& plugin) {return npl::Editor::errorText(plugin.processor.status());};
    const auto expect=[&](const std::vector<std::string>& sentences,const char* what) {
        const auto all=heard.all();
        for(const auto& one:all)std::cout<<"SAID "<<one<<"\n";
        check(all==sentences,what);
    };
    Plugin plugin;plugin.prepare(48000);nameTheTrack(plugin,"Guitare");
    check(plugin.restore(makePackage(gainAlone(),{})),"restored");
    playSecond(plugin,over(-6.05));playSecond(plugin,over(-6.05));
    expect({},"nothing under the ceiling");check(errors(plugin).isEmpty(),"and no error");
    // Levels are a twentieth of a decibel under a tenth: rounded up, whatever the filters add.
    // The chain is 6 dB under the ceiling: the output volume alone takes it over.
    setGains(plugin,0,12.8f);playSecond(plugin,over(-6.05));playSecond(plugin,over(-6.05));
    expect({"Namplivi, Guitare : la sortie sature de 6,8 dB."},"said once, with the instance's name");
    check(errors(plugin)==juce::String::fromUTF8("La sortie sature de 6,8 dB."),"the window keeps it: "+errors(plugin).toStdString());
    playSecond(plugin,over(-5.55));
    expect({"Namplivi, Guitare : la sortie sature de 6,8 dB."},"half a decibel worse says nothing");
    playSecond(plugin,over(-4.05));
    expect({"Namplivi, Guitare : la sortie sature de 6,8 dB.","Namplivi, Guitare : la sortie sature de 8,8 dB."},"two decibels worse is said");
    setGains(plugin,0,0);playSecond(plugin,over(-4.05));
    check(errors(plugin).isEmpty(),"turned down, the window says nothing more");
    // A track without a name.
    Plugin unnamed;unnamed.prepare(48000);check(unnamed.restore(makePackage(gainAlone(),{})),"restored");
    heard.setDeaf(true);playSecond(unnamed,over(1.95));playSecond(unnamed,over(1.95));
    check(heard.all().size()==2,"no screen reader: nothing said");
    heard.setDeaf(false);playSecond(unnamed,over(1.95));
    check(heard.all().size()==3 && heard.all().back()=="Namplivi : la sortie sature de 2,0 dB.","said once a reader is there, without a name: "+heard.all().back());
}

void theApplicationsOptionSilencesThePluginAlone() {
    std::cout<<"TEST the application's option to announce clipping silences the plugin alone, in an instance already there; its window still says the overshoot\n";
    Heard heard;
    const auto folder=scratch("announce-clipping");
    const auto settings=[&](const char* text) {check(folder.getChildFile("settings.txt").replaceWithText(text),"settings written");};
    const auto errors=[](Plugin& plugin) {return npl::Editor::errorText(plugin.processor.status());};
    const std::string said="Namplivi, Guitare : la sortie sature de 3,0 dB.";
    settings("language=fr\nannounce_clipping=off\n");
    npl::Processor::setSettingsFolderForTests(folder);
    Plugin plugin;npl::Processor::setSettingsFolderForTests({});
    plugin.prepare(48000);nameTheTrack(plugin,"Guitare");
    check(plugin.restore(makePackage(gainAlone(),{})),"restored");
    playSecond(plugin,over(2.95));playSecond(plugin,over(2.95));
    check(heard.all().empty(),"off, nothing said");
    check(errors(plugin)==juce::String::fromUTF8("La sortie sature de 3,0 dB."),"off, the window says it: "+errors(plugin).toStdString());
    settings("language=fr\nannounce_clipping=on\n");playSecond(plugin,over(2.95));playSecond(plugin,over(2.95));
    check(heard.all()==std::vector<std::string>{said},"back on, the overshoot that lasts is said, once");
    settings("language=fr\nannounce_clipping=off\n");playSecond(plugin,over(2.95));playSecond(plugin,over(4.95));
    check(heard.all().size()==1,"off again, not even a worse one is said");
    // Without the file, the option is on, as in the application.
    check(folder.getChildFile("settings.txt").deleteFile(),"settings deleted");playSecond(plugin,over(4.95));
    check(heard.all()==std::vector<std::string>{said,"Namplivi, Guitare : la sortie sature de 5,0 dB."},"without settings, said");
}

void linkedThePluginLeavesTheAnnouncementToTheApplication() {
    std::cout<<"TEST linked, the plugin announces nothing, which the application does; its window still says it\n";
    Heard heard;
    Plugin plugin;plugin.prepare(48000);nameTheTrack(plugin,"Guitare");check(plugin.restore(makePackage(gainAlone(),{})),"restored");
    FakeApplication application(scratch("announcing-channel"));
    plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
    plugin.processor.editRequested();
    application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    waitWindow(plugin,[](const npl::Status& s) {return s.link==juce::String::fromUTF8("Relié à Namplivi.");});
    playSecond(plugin,over(2.95));playSecond(plugin,over(2.95));
    check(heard.all().empty(),"linked, nothing said");
    check(npl::Editor::errorText(plugin.processor.status())==juce::String::fromUTF8("La sortie sature de 3,0 dB."),"the window says it");
    application.connection.reset();
    waitWindow(plugin,[](const npl::Status& s) {return s.link.isEmpty();});
    playSecond(plugin,over(2.95));
    check(heard.all().empty(),"the application closed, what it announced is not announced again");
    playSecond(plugin,over(4.95));
    check(heard.all()==std::vector<std::string>{"Namplivi, Guitare : la sortie sature de 5,0 dB."},"a worse one is the plugin's to say");
}

void anApplicationOfAnotherProtocolIsRefusedAndTheSoundGoesOn() {
    std::cout<<"TEST an application of another protocol version is refused, the window says so, the sound goes on\n";
    const auto input=guitar(48000,2);
    const std::vector<float> head(input.begin(),input.begin()+48000),tail(input.begin()+48000,input.end());
    Plugin untouched;untouched.prepare(48000);untouched.restore(fixturePackage());
    untouched.render(head);const auto expected=untouched.render(tail);
    Plugin plugin;plugin.prepare(48000);plugin.restore(fixturePackage());plugin.render(head);
    FakeApplication application(scratch("refused-channel"));
    plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
    plugin.processor.editRequested();
    application.admit({{"type","refused"},{"protocol",npl::Protocol-1}});
    waitWindow(plugin,[](const npl::Status& s) {return s.linkError.isNotEmpty();});
    auto status=plugin.processor.status();
    std::cout<<"REFUSED "<<npl::Editor::stateText(status)<<" | "<<npl::Editor::errorText(status)<<"\n";
    check(npl::Editor::errorText(status)==juce::String::fromUTF8(
        "Cette application Namplivi est plus ancienne que le plugin. Mettez Namplivi à jour."),
        "an older application: what to do");
    check(npl::Editor::stateText(status)==juce::String::fromUTF8("Chaîne : chaîne d'essai."),"the state says nothing of the refused link");
    check(same(plugin.render(tail),expected),"the sound goes on, unchanged");
    plugin.processor.editRequested();
    application.admit({{"type","refused"},{"protocol",npl::Protocol+1}});
    const auto older=juce::String::fromUTF8(
        "Votre logiciel de musique utilise une ancienne version du plugin Namplivi. Fermez-le pour que le plugin soit mis à jour, puis rouvrez-le. Si ce message revient, gardez votre logiciel de musique fermé et réinstallez Namplivi.");
    waitWindow(plugin,[&](const npl::Status& s) {return npl::Editor::errorText(s)==older;});
    status=plugin.processor.status();
    check(npl::Editor::errorText(status)==older,"an older plugin: what to do");
}

// What the plugin tells its host, as the VST3 wrapper hears it: a change of the state the host saves, a
// change of the delay. `restart`: stops and prepares the plugin as it hears of a delay, as a host may.
struct HostListener final : juce::AudioProcessorListener {
    std::atomic<int> sessionChanges{0},delayChanges{0};
    std::function<void()> restart;
    void audioProcessorParameterChanged(juce::AudioProcessor*,int,float) override {}
    void audioProcessorChanged(juce::AudioProcessor*,const ChangeDetails& details) override {
        if(details.nonParameterStateChanged)++sessionChanges;
        if(details.latencyChanged) {++delayChanges;if(restart)restart();}
    }
};

void parameterValues(const Json& nodes,Json& into) {
    for(const auto& node:nodes) {
        into.push_back({{"id",node["id"]},{"parameters",node.value("parameters",Json::object())}});
        if(node.contains("children"))parameterValues(node["children"],into);
    }
}

Json pitchBlock(double semitones,double window) {
    return Json{{"id","pitch"},{"kind",0},{"processor",11},{"bypassed",false},{"model",nullptr},{"impulseResponse",nullptr},
        {"parameters",{{"pitch.semitones",semitones},{"pitch.window.ms",window},{"pitch.mix.percent",100}}},{"children",Json::array()}};
}

void theDelayOfTheChainIsToldToTheHost() {
    std::cout<<"TEST the host is told the delay a pitch block adds, the one measured, each time it changes, and may prepare the plugin again at once\n";
    const auto with=[](const Json& nodes) {return makePackage(nodes,{});};
    for(const double rate:{44100.,48000.,96000.}) {
        Plugin plugin;plugin.prepare(rate);check(plugin.restore(with(Json::array())),"an empty chain");
        const int empty=plugin.processor.getLatencySamples();const auto input=guitar(rate,1);const auto plain=plugin.render(input);
        HostListener host;plugin.processor.addListener(&host);host.restart=[&] {plugin.processor.releaseResources();plugin.prepare(rate);};
        check(plugin.restore(with(Json::array({pitchBlock(0,30)}))),"a pitch block");
        const int more=plugin.processor.getLatencySamples()-empty;const auto delayed=plugin.render(input);
        // The delay that brings the two closest.
        int heard=0;double least=1e9;
        for(int shift=more-40;shift<=more+40;++shift) {
            double apart=0;for(size_t i=input.size()/2;i<input.size();++i)apart+=std::pow(double(delayed.left[i])-plain.left[i-static_cast<size_t>(shift)],2);
            if(apart<least) {least=apart;heard=shift;}
        }
        std::cout<<"DELAY at "<<rate<<" Hz: told "<<more<<" frames more, heard "<<heard<<"\n";
        check(host.delayChanges==1,"told once");check(std::abs(more-heard)<=1 && std::lround(.016*rate)==more,"the delay told is the one heard");
        check(plugin.restore(with(Json::array({pitchBlock(-5,30)}))) && host.delayChanges==1,"a transposition changes no delay");
        check(plugin.restore(with(Json::array({pitchBlock(-5,60)}))) && host.delayChanges==2 && plugin.processor.getLatencySamples()-empty==std::lround(.031*rate),"another window does");
        auto off=pitchBlock(-5,60);off["bypassed"]=true;
        check(plugin.restore(with(Json::array({off}))) && host.delayChanges==3 && plugin.processor.getLatencySamples()==empty,"and so does a bypass");
        Plugin second;juce::MemoryBlock saved;check(plugin.restore(with(Json::array({pitchBlock(0,30)}))),"again");plugin.processor.getStateInformation(saved);
        second.processor.setStateInformation(saved.getData(),static_cast<int>(saved.getSize()));second.prepare(rate);
        check(second.processor.getLatencySamples()==empty+more,"a session reopened tells it once prepared");
        plugin.processor.removeListener(&host);
    }
}

void everyChangeReceivedIsSignalledToTheHost() {
    std::cout<<"TEST every package the application sends is signalled to the host as a change of its session\n";
    Plugin plugin;plugin.prepare(48000);
    HostListener host;plugin.processor.addListener(&host);
    check(plugin.restore(fixturePackage()),"restored");
    check(host.sessionChanges==0,"a state the host restores is no change of its session");
    FakeApplication application(scratch("session-channel"));
    plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
    plugin.processor.editRequested();
    application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    waitWindow(plugin,[](const npl::Status& s) {return s.link==juce::String::fromUTF8("Relié à Namplivi.");});
    int next=0;
    auto ask=[&](Json body,const std::string& attachment) {
        body["id"]=++next;
        npl::writeFrame(*application.connection,{body,attachment});
        npl::Message reply;
        for(int i=0;i<100;++i) {
            check(npl::readFrame(*application.connection,reply,10000),"the plugin answers");
            if(reply.body.value("type",std::string())=="reply" && reply.body.value("id",0)==next)return reply.body;
        }
        throw std::runtime_error("no reply to request "+std::to_string(next));
    };
    const auto published=ask({{"type","publish"}},fixturePackage());
    check(published.value("ok",false),"the publication is taken");
    check(host.sessionChanges==1,"a publication is a change of the session");
    Json values=Json::array();parameterValues(fixturePlan(scratch("session")),values);
    const auto updated=ask({{"type","parameters"},{"parameters",values}},fixturePackage());
    check(updated.value("ok",false) && updated.value("applied",false),"the values are applied");
    check(host.sessionChanges==2,"new values are a change of the session");
    auto damaged=fixturePackage();damaged[damaged.size()/2]^=0x10;
    check(!ask({{"type","publish"}},damaged).value("ok",true),"a damaged package is refused");
    check(host.sessionChanges==2,"a refused package changes nothing in the session");
    // An application of another build may send anything here: the engine measures instead.
    for(const nlohmann::json& measured:{nlohmann::json("loud"),nlohmann::json{1,nullptr,nlohmann::json::object()},nlohmann::json{{{"sha256",3},{"submodel","x"}}}})
        check(ask({{"type","publish"},{"measured",measured}},fixturePackage()).value("ok",false),"a publication with measurements it cannot read is taken");
    check(host.delayChanges==0,"none of them changes the delay");
    check(ask({{"type","publish"}},makePackage(Json::array({pitchBlock(-5,30)}),{})).value("ok",false) && host.delayChanges==1,"a pitch block the application adds does");
    std::cout<<"SESSION CHANGES "<<host.sessionChanges<<"\n";
    plugin.processor.removeListener(&host);
}

void aMeasurementNamesThePluginsHostAsItsSource() {
    std::cout<<"TEST a measurement in the plugin names the plugin's host as its source\n";
    Plugin plugin;plugin.prepare(48000,512);check(plugin.restore(fixturePackage()),"restored");
    plugin.render(guitar(48000,.5));
    const auto handle=plugin.processor.engineHandle();
    NampliviParameterTelemetry parameters{};check(namplivi_parameter_poll(handle,&parameters,sizeof(parameters))==NAMPLIVI_OK,"parameters polled");
    const std::string block="11111111-1111-4111-8111-111111111111"; // The fixture's NAM block.
    uint64_t request=0;
    check(namplivi_nam_meter_start(handle,block.data(),static_cast<uint32_t>(block.size()),parameters.structureRevision,
        parameters.publishedSequence,&request)==NAMPLIVI_OK,"measurement started");
    plugin.render(guitar(48000,.1));
    uint32_t needed=0;check(namplivi_nam_meter_poll(handle,nullptr,0,&needed)==NAMPLIVI_BUFFER,"report size");
    std::string text(needed,'\0');check(namplivi_nam_meter_poll(handle,text.data(),needed,&needed)==NAMPLIVI_OK,"report");
    text.resize(needed-1);const auto report=Json::parse(text);
    std::cout<<"METER "<<report.dump()<<"\n";
    check(report.at("requestId")==request && report.at("sourceKind")==2,"the source is the plugin's host");
}

void theTelemetryFollowsTheHostRate() {
    std::cout<<"TEST the telemetry sent through the channel gives the host's rate, the boundary, the delay and the load, at 44.1 then 48 kHz\n";
    Plugin plugin;plugin.prepare(44100);check(plugin.restore(fixturePackage()),"restored");
    FakeApplication application(scratch("telemetry-channel"));
    plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
    plugin.processor.editRequested();
    application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    // The next telemetry whose rate the test accepts; the link sends one every period.
    auto next=[&](double rate) {
        for(int i=0;i<40;++i) {
            npl::Message message;check(npl::readFrame(*application.connection,message,10000),"a telemetry frame");
            if(message.body.value("type",std::string())=="telemetry" && message.body["rate"].is_object()
                && message.body["rate"]["deviceRate"]==rate)return message.body;
        }
        throw std::runtime_error("no telemetry at the host's rate");
    };
    plugin.render(guitar(44100,.5));
    for(double rate:{44100.0,48000.0}) {
        if(rate!=44100) {plugin.processor.releaseResources();plugin.prepare(rate);plugin.render(guitar(rate,.5));}
        const auto body=next(rate);
        std::cout<<"TELEMETRY "<<body.dump()<<"\n";
        const auto& r=body["rate"];const auto& t=body["telemetry"];
        check(r["chainRate"]==48000.0,"the chain at 48 kHz");
        check(r["boundaryActive"]==(rate==48000 ? 0 : 1),"the boundary active only away from 48 kHz");
        check(r["totalLatency"]==plugin.processor.getLatencySamples(),"the delay announced to the host");
        check(rate!=48000 || r["totalLatency"]==npl::Processor::ChainBlock,"at 48 kHz the chain block alone");
        check(t.is_object() && t["cpuLast"].is_number() && t["cpuMax"].is_number() && t["cpuMax"].get<double>()>0,"the load, measured");
        const auto& costs=body["blockCosts"];
        check(costs.is_array() && !costs.empty(),"a cost for each block");
        for(const auto& cost:costs)check(cost["id"].is_string() && cost["share"].get<double>()>0,"a block's cost, measured");
    }
}

void theTelemetryHoldsThePeaksAndCountsTheClipping() {
    std::cout<<"TEST the telemetry holds the peaks between two messages and counts the clipped frames, the input's before the instance's gain\n";
    Plugin plugin;plugin.prepare(48000);check(plugin.restore(makePackage(Json::array(),{})),"restored");
    // `frames` at `level`, the sign changing at each frame, 50 of them at `burst`: no constant part.
    auto signal=[](size_t frames,float level,float burst) {
        std::vector<float> out(frames);
        for(size_t i=0;i<frames;++i)out[i]=(i%2 ? -1.f : 1.f)*(i>=1000 && i<1050 ? burst : level);
        return out;
    };
    // Before the link: not the application's to tell. A whole number of the chain's blocks, so that
    // none of it waits in the block adapter.
    plugin.render(signal(40*npl::Processor::ChainBlock,1.f,1.f));
    FakeApplication application(scratch("levels-channel"));
    plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
    plugin.processor.editRequested();
    application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    // Messages are read until `seen` holds over the peaks gathered from them all.
    double input=0,output=0;Json last;
    auto until=[&](const char* what,auto seen) {
        for(int i=0;i<40;++i) {
            npl::Message message;check(npl::readFrame(*application.connection,message,10000),"a telemetry frame");
            if(message.body.value("type",std::string())!="telemetry")continue;
            last=message.body["levels"];check(last.is_object(),"the levels");
            input=std::max(input,last["inputPeak"].get<double>());output=std::max(output,last["outputPeak"].get<double>());
            if(seen())return;
        }
        throw std::runtime_error(what);
    };
    until("a first telemetry",[&]{return true;});
    const auto inputs=last["inputClipped"].get<uint64_t>(),outputs=last["outputClipped"].get<uint64_t>();
    check(input==0 && output==0,"the peaks before the link are not told");
    // The instance's gain halves the host's signal: at its maximum, it is still clipped at the input.
    auto* gain=plugin.processor.parameters.getParameter(npl::Processor::InputGainId);
    gain->setValueNotifyingHost(gain->convertTo0to1(-6.f));
    plugin.render(signal(9600,.1f,.1f));plugin.render(signal(9600,.1f,1.f));
    until("the input's clipping told",[&]{return last["inputClipped"]==inputs+50 && input==1;});
    check(last["outputClipped"]==outputs && output<.6,"under the ceiling at the output");
    // Four times the signal: over the output's ceiling, and far from the input's maximum.
    gain->setValueNotifyingHost(gain->convertTo0to1(12.f));
    plugin.render(signal(9600,.1f,.1f));
    plugin.render(signal(9600,.1f,.4f));
    until("the output's clipping told",[&]{return last["outputClipped"]==outputs+50 && output>1.5;});
    check(last["inputClipped"]==inputs+50,"nothing more at the input");
    check(last["loadPeak"].is_number() && last["busySeconds"].get<double>()>0 && last["playedSeconds"].get<double>()>.5,"the load");
}

void theTelemetryTellsWhatTheHostReceives() {
    std::cout<<"TEST the telemetry tells the instance's own gains and counts the frames over the ceiling in what the host receives\n";
    Plugin plugin;plugin.prepare(48000);check(plugin.restore(makePackage(Json::array(),{})),"restored");
    FakeApplication application(scratch("received-channel"));
    plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
    plugin.processor.editRequested();
    application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    // The levels once a second of a signal `chain` decibels over the ceiling has played under `output`:
    // the counts are of that second alone.
    double played=0;uint64_t alone=0,received=0;
    const auto levels=[&](double chain,float output) {
        // The volume moves over silence, and more of it gives the end of the signal, which the block adapter holds.
        const std::vector<float> silence(4800);
        plugin.render(silence);setGains(plugin,0,output);plugin.render(silence);
        std::vector<float> signal(48000);for(size_t i=0;i<signal.size();++i)signal[i]=i%2 ? -over(chain) : over(chain);
        plugin.render(signal);plugin.render(silence);played+=1.3;
        for(int i=0;i<40;++i) {
            npl::Message message;check(npl::readFrame(*application.connection,message,10000),"a telemetry frame");
            if(message.body.value("type",std::string())!="telemetry")continue;
            auto last=message.body["levels"];
            if(last["playedSeconds"].get<double>()<played-.01)continue;
            const auto before=std::pair(std::exchange(alone,last["outputClipped"].get<uint64_t>()),std::exchange(received,last["receivedClipped"].get<uint64_t>()));
            last["outputClipped"]=alone-before.first;last["receivedClipped"]=received-before.second;
            std::cout<<"LEVELS "<<last.dump()<<"\n";return last;
        }
        throw std::runtime_error("no telemetry after the signal");
    };
    const auto raised=levels(-3,10);
    check(raised["outputClipped"]==0 && raised["receivedClipped"].get<uint64_t>()>47000,"3 dB under the ceiling, 10 dB added: over it");
    check(std::abs(raised["outputVolumeDb"].get<double>()-10)<.01 && raised["inputGainDb"]==0,"the gains told");
    const auto lowered=levels(5,-10);
    check(lowered["outputClipped"].get<uint64_t>()>47000 && lowered["receivedClipped"]==0,"5 dB over the ceiling, 10 dB taken off: under it");
    check(std::abs(lowered["outputVolumeDb"].get<double>()+10)<.01,"the volume told");
}

// A chain other than the fixture's, as the application publishes it after a paste: fir.nam alone.
std::string pastedPackage() {
    const auto fir=readFile(fixturesDir()/"models"/"fir.nam");
    return makePackage(Json::array({namBlock("pasted",fir)}),{fir});
}

// The plugin restored with the fixture, linked to `application`, then given `package` by it as a
// publication, which it takes.
void linkAndPublish(Plugin& plugin,FakeApplication& application,const std::string& package) {
    plugin.prepare(48000);check(plugin.restore(fixturePackage()),"restored");
    plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
    plugin.processor.editRequested();
    application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    waitWindow(plugin,[](const npl::Status& s) {return s.link==juce::String::fromUTF8("Relié à Namplivi.");});
    npl::writeFrame(*application.connection,{{{"type","publish"},{"id",1}},package});
    npl::Message reply;
    for(int i=0;i<100;++i) {
        check(npl::readFrame(*application.connection,reply,10000),"the plugin answers");
        if(reply.body.value("type",std::string())=="reply" && reply.body.value("id",0)==1)break;
    }
    check(reply.body.value("ok",false),"the publication is taken");
}

Json modelsOf(Plugin& plugin) {
    const auto handle=plugin.processor.engineHandle();
    uint32_t needed=0;check(namplivi_nam_output_info(handle,nullptr,0,&needed)==NAMPLIVI_BUFFER,"models' size");
    std::string text(needed,' ');check(namplivi_nam_output_info(handle,text.data(),needed,&needed)==NAMPLIVI_OK,"models");
    text.resize(needed-1);return Json::parse(text).at("nodes");
}

// The application moves the volume alone: the plan that plays takes it, and the host's session.
void theChainsVolumeMovesWithoutANewPlan() {
    std::cout<<"TEST a volume the application changes reaches the plan that plays and the package, not the host's parameters\n";
    const auto input=guitar(48000,1);
    FakeApplication application(scratch("volume-channel"));
    Plugin plugin;linkAndPublish(plugin,application,packageAt(0));
    const double before=rms(plugin.render(input).left,24000);
    const auto ask=[&](const Json& body,const std::string& attachment) {
        npl::writeFrame(*application.connection,{body,attachment});
        npl::Message reply;
        for(int i=0;i<100;++i) {
            check(npl::readFrame(*application.connection,reply,10000),"the plugin answers");
            if(reply.body.value("type",std::string())=="reply" && reply.body.value("id",0)==body["id"])return reply.body;
        }
        throw std::runtime_error("no reply");
    };
    const auto builds=[&](int id) {return ask({{"type","parameterPoll"},{"id",id}},{})["telemetry"]["planBuilds"];};
    const auto built=builds(2);
    Json values=Json::array();parameterValues(gainAlone(),values);
    const Json change{{"volumeDb",-20},{"nodes",values}};
    const auto reply=ask({{"type","parameters"},{"id",3},{"hostStates",0},{"parameters",change}},packageAt(-20));
    check(reply.value("applied",false),"taken by the plan that plays: "+reply.dump());
    check(builds(4)==built,"no plan is built again");
    plugin.render(input);
    check(std::abs(rms(plugin.render(input).left,24000)/before-.1)<1e-4,"20 dB down");
    check(heldPackage(plugin)==packageAt(-20),"the host saves it");
    check(gains(plugin)==Gains{"0,0 dB","0,0 dB"},"the host's own parameters stay");
    // Prepared again, as a host does when its rate changes, the chain keeps its volume.
    plugin.prepare(44100);
    check(std::abs(rms(plugin.render(guitar(44100,1)).left,22050)/before-.1)<2e-3,"after a new preparation");
}

void aModelMeasuredBeforePreparationIsNotMeasuredAgain() {
    std::cout<<"TEST a chain the host restores before preparing the plugin has its models measured once\n";
    Plugin plugin;
    check(plugin.restore(pastedPackage()),"restored before the preparation");
    for(double rate:{48000.0,44100.0}) {
        plugin.prepare(rate);
        const auto models=modelsOf(plugin);
        check(models.size()==1 && models[0]["normalization"]["loudnessDb"].is_number(),"the model is loaded and has its loudness");
        check(models[0]["normalization"]["stored"]==true && models[0]["alignment"]["stored"]==true,"the preparation measures nothing");
    }
}

// Whether the engine measured nothing of the chain's models, each with its loudness and its alignment.
bool noneMeasured(Plugin& plugin) {
    const auto models=modelsOf(plugin);
    check(!models.empty(),"models loaded");
    bool none=true;
    for(const auto& model:models) {
        check(model["normalization"]["loudnessDb"].is_number(),"the model has its loudness");
        check(model["alignment"]["measured"].is_object(),"and its alignment");
        none&=model["normalization"]["stored"].get<bool>() && model["alignment"]["stored"].get<bool>();
    }
    return none;
}
Json savedMeasurements(Plugin& plugin) {
    const auto saved=savedState(plugin);return npl::readInstanceState(saved.data(),saved.size()).measured;
}

void aSessionReopenedMeasuresNoModelAgain() {
    std::cout<<"TEST a saved state restored in a new instance measures no model; without measurements, or of another reference, once\n";
    const auto input=guitar(48000,1);
    for(const bool preparedFirst:{true,false}) {
        Plugin first;first.prepare(48000);
        check(first.restore(fixturePackage()) && !noneMeasured(first),"a state without measurements is measured");
        first.prepare(48000);check(noneMeasured(first),"once");
        const auto saved=savedState(first);
        const auto measured=savedMeasurements(first);
        check(measured.size()==2,"one measurement for each of the two models of the three amps");
        auto reopened=[&](const std::string& state,bool measures) {
            auto plugin=std::make_unique<Plugin>();
            if(preparedFirst)plugin->prepare(48000);
            check(plugin->restore(state),"restored");
            if(preparedFirst)check(noneMeasured(*plugin)!=measures,measures ? "measured again" : "no model measured");
            plugin->prepare(48000);
            check(noneMeasured(*plugin),"nothing left to measure");
            return plugin;
        };
        auto second=reopened(saved,false);
        check(savedState(*second)==saved,"saved again, the same state");
        check(same(first.render(input),second->render(input)),"the same sound");
        // Another reference recording: measured again, in the place of the former, whose unknown field stays.
        auto former=measured;
        for(auto& entry:former) {entry["reference"]=9999;entry["loudnessDb"]=-1;entry["later"]="kept";}
        auto third=reopened(instanceState(fixturePackage(),0,0,former),true);
        auto expected=measured;for(auto& entry:expected)entry["later"]="kept";
        check(savedMeasurements(*third)==expected,"each measured again, once, its unknown field kept");
        // A state without alignments, or with those of another method: they alone are measured, the
        // loudness, which no measurement gives here, kept.
        for(const bool without:{true,false}) {
            auto earlier=measured,completed=measured;
            for(auto* entries:{&earlier,&completed})for(auto& entry:*entries)entry["loudnessDb"]=-20.5;
            for(auto& entry:earlier)if(without)entry.erase("alignment");else entry["alignment"]={{"method",9999},{"verdict",0},{"delayFrames",3.0},{"inverted",true}};
            auto fourth=reopened(instanceState(fixturePackage(),0,0,earlier),true);
            check(savedMeasurements(*fourth)==completed,"the alignments measured once, the loudness untouched");
        }
        // Entries that are no measurement.
        auto strange=Json::array({1,nullptr,Json{{"sha256",3}}});
        strange.push_back({{"sha256",measured[0]["sha256"]},{"submodel",nullptr},{"reference","x"}});
        reopened(instanceState(fixturePackage(),0,0,strange),true);
    }
}

void aHostsUndoMeasuresNoModelAgain() {
    std::cout<<"TEST a host that goes back to a state without measurements has its models measured no second time\n";
    Plugin plugin;plugin.prepare(48000);
    check(plugin.restore(fixturePackage()) && !noneMeasured(plugin),"measured");
    check(plugin.restore(pastedPackage()),"another chain");
    check(savedMeasurements(plugin).size()==1,"the state holds the measurements of its own chain alone");
    check(plugin.restore(fixturePackage()) && noneMeasured(plugin),"back, nothing measured");
}

void aChainTheHostRestoredSaysWhatCannotBeNormalizedAsItLinks() {
    std::cout<<"TEST the first message and the reply to new values name the block whose model cannot be normalized\n";
    const auto silent=readFile(fixturesDir()/"levels"/"nam-output"/"silent.nam");
    const auto plan=Json::array({namBlock("muet",silent)});
    const auto package=makePackage(plan,{silent});
    Plugin plugin;plugin.prepare(48000);check(plugin.restore(package),"restored");
    FakeApplication application(scratch("uncorrected-channel"));
    plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
    plugin.processor.editRequested();
    application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    auto names=[&](const Json& said) {
        check(said.is_array() && said.size()==1,"one block");
        check(said[0]["nodeId"]=="muet" && said[0]["modelSha256"]==sha256(silent) && said[0]["modelSubmodel"].is_null(),"the block, its model and its size");
        check(said[0]["normalization"]["reason"].is_string(),"the reason");
    };
    names(application.hello.body["uncorrected"]);
    Json values=Json::array();parameterValues(plan,values);
    npl::writeFrame(*application.connection,{{{"type","parameters"},{"id",1},{"parameters",values}},package});
    npl::Message reply;
    for(int i=0;i<100;++i) {
        check(npl::readFrame(*application.connection,reply,10000),"the plugin answers");
        if(reply.body.value("type",std::string())=="reply")break;
    }
    check(reply.body.value("applied",false),"the values are applied");
    names(reply.body["uncorrected"]);
}

void theChainKeepsPlayingWhenTheApplicationLetsGo() {
    std::cout<<"TEST the chain the application sent plays on, sample for sample, once the application closes its link\n";
    const auto input=guitar(48000,2);
    const std::vector<float> head(input.begin(),input.begin()+48000),tail(input.begin()+48000,input.end());
    Plugin reference;reference.prepare(48000);check(reference.restore(pastedPackage()),"the pasted chain restored");
    reference.render(head);const auto expected=reference.render(tail);
    check(rms(expected.left)>1e-3,"the pasted chain sounds");
    Plugin plugin;
    FakeApplication application(scratch("let-go-channel"));
    linkAndPublish(plugin,application,pastedPackage());
    plugin.render(head);
    // Ctrl+F4 on the instance's tab: the application closes its end of the link.
    application.connection.reset();
    waitWindow(plugin,[](const npl::Status& s) {return s.link.isEmpty();});
    check(same(plugin.render(tail),expected),"after the closing, the pasted chain's sound, unchanged");
}

void theApplicationNeverChangesTheHostParameters() {
    std::cout<<"TEST a chain or values the application sends leave the input gain and the output volume; the host's undo brings them back\n";
    Plugin plugin;
    FakeApplication application(scratch("gains-linked-channel"));
    linkAndPublish(plugin,application,pastedPackage());
    setGains(plugin,-5,-6);
    const auto fir=readFile(fixturesDir()/"models"/"fir.nam");
    Json values=Json::array();parameterValues(Json::array({namBlock("pasted",fir)}),values);
    int id=1;
    for(const char* type:{"publish","parameters"}) {
        npl::writeFrame(*application.connection,{{{"type",type},{"id",++id},{"parameters",values}},pastedPackage()});
        npl::Message reply;
        for(int i=0;i<100;++i) {
            check(npl::readFrame(*application.connection,reply,10000),"the plugin answers");
            if(reply.body.value("type",std::string())=="reply" && reply.body.value("id",0)==id)break;
        }
        check(reply.body.value("ok",false) && reply.body.value("applied",true),std::string(type)+" taken");
        check(gains(plugin)==Gains{"-5,0 dB","-6,0 dB"},std::string(type)+" leaves the gains");
    }
    const auto edited=savedState(plugin);
    check(plugin.restore(instanceState(fixturePackage(),-10,-20)) && gains(plugin)==Gains{"-10,0 dB","-20,0 dB"},"the host's undo: the gains of that moment");
    check(plugin.restore(edited) && gains(plugin)==Gains{"-5,0 dB","-6,0 dB"},"its redo");
}

void aLinkAgainSendsTheChainLastReceived() {
    std::cout<<"TEST linking again after the application closed its link sends the package last received, the pasted chain\n";
    Plugin plugin;
    FakeApplication application(scratch("again-channel"));
    linkAndPublish(plugin,application,pastedPackage());
    application.connection.reset();
    waitWindow(plugin,[](const npl::Status& s) {return s.link.isEmpty();});
    plugin.processor.editRequested();
    application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    check(application.hello.body["type"]=="hello","the plugin's first message again");
    check(application.hello.attachment==pastedPackage(),"its package is the pasted chain's, not the one restored");
}

// A linked instance as the application hears it: the answers to its requests, and the chains the
// host gave the instance meanwhile.
class Conversation {
public:
    npl::Message state; // The last "state" message.
    Conversation(Plugin& plugin,FakeApplication& with) : application(with) {
        plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
        plugin.processor.editRequested();
        application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
    }
    Json ask(Json body,const std::string& attachment={}) {
        body["id"]=++next;
        npl::writeFrame(*application.connection,{body,attachment});
        for(;;) {
            const auto message=read();
            if(message.body.value("type",std::string())=="reply" && message.body.value("id",0)==next)return message.body;
        }
    }
    // Reads up to the next chain of the host.
    void waitState() { for(const int before=states;states==before;)read(); }
    // How many chains of the host were told. The link looks for one before each request: the
    // second answer comes after whatever the host did before the call.
    int statesTold() { ask({{"type","parameterPoll"}});ask({{"type","parameterPoll"}});return states; }
private:
    npl::Message read() {
        npl::Message message;check(npl::readFrame(*application.connection,message,10000),"the plugin speaks");
        if(message.body.value("type",std::string())=="state") {state=message;++states;}
        return message;
    }
    FakeApplication& application;
    int states=0,next=0;
};

void aChainTheHostGivesReachesTheApplicationWhoseOlderEditsAreCancelled() {
    std::cout<<"TEST a chain the host gives a linked instance reaches the application, whose edits of the chain before are cancelled\n";
    Plugin plugin;plugin.prepare(48000);
    check(plugin.restore(pastedPackage()) && plugin.restore(fixturePackage()),"the host's chains before the link");
    FakeApplication application(scratch("host-state"));
    Conversation linked(plugin,application);
    check(application.hello.attachment==fixturePackage() && linked.statesTold()==0,"the first message has them already");

    const auto published=linked.ask({{"type","publish"},{"hostStates",0}},pastedPackage());
    check(published.value("ok",false) && linked.statesTold()==0,"a chain of the application does not come back to it");

    check(plugin.restore(instanceState(fixturePackage(),-3,0)),"undone in the host");
    linked.waitState();
    check(linked.state.body["hostStates"]==1 && linked.state.attachment==fixturePackage(),"the host's chain, counted");
    check(linked.state.body["uncorrected"].is_array(),"with what cannot be normalized in it");

    Json values=Json::array();parameterValues(fixturePlan(scratch("host-state-plan")),values);
    const std::vector<Json> edits{Json{{"type","publish"},{"hostStates",0}},Json{{"type","parameters"},{"hostStates",0},{"parameters",values}}};
    for(const auto& edit:edits) {
        const auto late=linked.ask(edit,pastedPackage());
        check(!late.value("ok",true) && late.value("cancelled",false),"an edit of the chain before is cancelled: "+late.dump());
        check(heldPackage(plugin)==fixturePackage(),"and brings nothing of it back");
    }
    check(linked.ask({{"type","parameters"},{"hostStates",1},{"parameters",values}},fixturePackage()).value("applied",false),"new values on the host's chain");

    check(plugin.restore(instanceState(fixturePackage(),-6,0)) && linked.statesTold()==1,"its gains alone undone, the chain is the same");
    check(!plugin.restore(instanceState(makePackage(Json::array(),{},2))) && linked.statesTold()==1,"a refused state changes nothing");
    check(linked.ask({{"type","publish"},{"hostStates",1}},pastedPackage()).value("ok",false),"nor the edits that follow");

    check(plugin.restore(instanceState({})),"a state without a chain");
    linked.waitState();
    check(linked.state.body["hostStates"]==2 && linked.state.attachment.empty(),"an instance emptied by its host");

    application.connection.reset();
    waitWindow(plugin,[](const npl::Status& s) {return s.link.isEmpty();});
    Conversation again(plugin,application);
    check(again.ask({{"type","publish"},{"hostStates",0}},pastedPackage()).value("ok",false),"another link counts anew");
}

// The plugin refuses the application's last edit: the tab shows a chain the plugin does not have, until
// the host gives a state or an edit is taken.
void anUndoOfTheGainsReachesATabWhoseLastEditWasRefused() {
    std::cout<<"TEST an undo of the gains alone gives the chain back to a tab whose last edit was refused, and only to it\n";
    Plugin plugin;plugin.prepare(48000);check(plugin.restore(fixturePackage()),"restored");
    FakeApplication application(scratch("host-refused"));
    Conversation linked(plugin,application);
    const auto unplayable=readFile(fixturesDir()/"models"/"allocating-convnet.nam");
    const auto refused=makePackage(Json::array({namBlock("a",unplayable)}),{unplayable});
    const auto values=Json::array({Json{{"id","unknown"},{"parameters",Json::object()}}});
    uint64_t count=0;
    // A chain the engine refuses, values it refuses, a package that cannot be read.
    const std::vector<std::pair<Json,std::string>> edits{{{{"type","publish"}},refused},
        {{{"type","parameters"},{"parameters",values}},pastedPackage()},{{{"type","parameters"},{"parameters",values}},"damaged"}};
    for(auto [request,attachment]:edits) {
        request["hostStates"]=count;
        check(!linked.ask(request,attachment).value("ok",true),"refused");
        check(heldPackage(plugin)==fixturePackage(),"the plugin keeps its chain");
        check(plugin.restore(instanceState(fixturePackage(),-3,0)),"the gains undone in the host");
        ++count;
        check(linked.statesTold()==static_cast<int>(count) && linked.state.body["hostStates"]==count && linked.state.attachment==fixturePackage(),"the tab gets the chain");
        check(plugin.restore(instanceState(fixturePackage(),-6,0)) && linked.statesTold()==static_cast<int>(count),"which it has from then on");
    }
    check(!linked.ask({{"type","publish"},{"hostStates",count}},refused).value("ok",true),"refused again");
    check(linked.ask({{"type","publish"},{"hostStates",count}},fixturePackage()).value("ok",false),"then an edit taken");
    check(plugin.restore(instanceState(fixturePackage(),-3,0)) && linked.statesTold()==static_cast<int>(count),"the tab has it: nothing to give");
    check(!linked.ask({{"type","publish"},{"hostStates",count}},refused).value("ok",true),"refused once more");
    application.connection.reset();
    waitWindow(plugin,[](const npl::Status& s) {return s.link.isEmpty();});
    Conversation again(plugin,application);
    check(plugin.restore(instanceState(fixturePackage(),-6,0)) && again.statesTold()==0,"another link starts on the plugin's chain");
}

void aKeptChainThatLoadsReachesTheApplication() {
    std::cout<<"TEST a chain kept aside under a linked instance reaches the application once it loads\n";
    Plugin plugin(juce::AudioChannelSet::stereo());plugin.prepare(48000);
    FakeApplication application(scratch("host-state-kept"));
    Conversation linked(plugin,application);
    check(!plugin.restore(stateTooLargeInStereo()) && linked.statesTold()==0,"refused: the application hears nothing");
    makeMono(plugin);
    linked.waitState();
    check(linked.state.attachment==heldPackage(plugin) && !linked.state.attachment.empty(),"loaded: its chain");
}

// The engine's load per block for each of two packages, its median over `seconds` of a stereo input,
// rendered one chain block at a time as the telemetry measures each call. The two take turns at each
// block: the same block costs up to twice as much from one moment to the next, as the system moves
// the thread between processors or shares one, and that has to weigh on both alike.
std::array<double,2> medianLoads(const std::array<std::string,2>& packages,double seconds) {
    std::array<std::unique_ptr<Plugin>,2> plugins;std::array<std::vector<double>,2> loads;
    for(size_t i=0;i<2;++i) {
        plugins[i]=std::make_unique<Plugin>(juce::AudioChannelSet::stereo());plugins[i]->prepare(48000,npl::Processor::ChainBlock);
        check(plugins[i]->restore(packages[i]),"package "+std::to_string(i)+" restored");
    }
    const auto left=guitar(48000,seconds);std::vector<float> right(left.rbegin(),left.rend());
    juce::AudioBuffer<float> buffer(2,npl::Processor::ChainBlock);juce::MidiBuffer midi;
    for(size_t offset=0;offset+npl::Processor::ChainBlock<=left.size();offset+=npl::Processor::ChainBlock)
        for(size_t i=0;i<2;++i) {
            std::copy_n(left.data()+offset,npl::Processor::ChainBlock,buffer.getWritePointer(0));
            std::copy_n(right.data()+offset,npl::Processor::ChainBlock,buffer.getWritePointer(1));
            plugins[i]->processor.processBlock(buffer,midi);
            NampliviTelemetry telemetry{};check(namplivi_poll(plugins[i]->processor.engineHandle(),&telemetry,sizeof(telemetry))==NAMPLIVI_OK,"poll");
            loads[i].push_back(telemetry.cpuLast);
        }
    std::array<double,2> medians{};
    for(size_t i=0;i<2;++i) {
        const auto middle=loads[i].begin()+loads[i].size()/2;
        std::nth_element(loads[i].begin(),middle,loads[i].end());medians[i]=*middle;
    }
    return medians;
}

void dualMonoDoublesTheLoad() {
    std::cout<<"TEST in dual mono the load the telemetry carries is near double the load of the average\n";
    // NAM Core's standard WaveNet, whose cost outweighs the rest of the processing, as a real
    // model's does: the fixtures' small Linear models measured a ratio of 1.04. It names no rate.
    std::ifstream listed(fixturesDir()/"models"/"manifest.json");
    const auto upstream=Json::parse(listed)["my_model"]["path"].get<std::string>();
    const auto model=readFile(repository()/std::filesystem::path(std::u8string(upstream.begin(),upstream.end())));
    auto block=namBlock("standard",model);block["model"]["assumedSampleRate"]=48000;
    const auto [average,dual]=medianLoads({makePackage(Json::array({block}),{model},1,"average"),makePackage(Json::array({block}),{model},1,"dualMono")},4);
    std::cout<<"LOAD average "<<average<<", dual mono "<<dual<<", ratio "<<dual/average<<"\n";
    // Measured 2.18 to 2.24 over five runs, and 1.97 to 2.04 with two real amp models: halfway to
    // the chain run once (1) and run three times (3).
    check(dual/average>1.5 && dual/average<3,"dual mono runs the chain twice");
}

// A chain that all but silences the guitar: a gain block at -60 dB, under which the tuner's tone
// stands alone.
std::string quietPackage() {
    const Json quiet={{"id","quiet"},{"kind",0},{"processor",1},{"bypassed",false},{"model",nullptr},
        {"impulseResponse",nullptr},{"parameters",{{"gain.db",-60}}},{"children",Json::array()}};
    return makePackage(Json::array({quiet}),{});
}

// A2 eight cents sharp, with its second harmonic, from frame `from` on.
std::vector<float> sharpA2(size_t from,size_t frames) {
    std::vector<float> signal(frames);
    const double hz=110*std::pow(2.0,8.0/1200);
    for(size_t i=0;i<frames;++i) {
        const double w=2*Pi*hz*double(from+i)/48000;
        signal[i]=static_cast<float>(.2*(std::sin(w)+.5*std::sin(2*w)));
    }
    return signal;
}

// The plugin, playing the quiet chain at 48 kHz, linked to a fake application.
struct Linked {
    Plugin plugin;
    FakeApplication application;
    int next=0;
    explicit Linked(const std::string& name)
        : application(scratch((name+"-channel").c_str())) {
        plugin.prepare(48000);check(plugin.restore(quietPackage()),"the quiet chain restored");
        plugin.processor.setDiscoveryFile(application.discovery);plugin.processor.setApplication({});
        plugin.processor.editRequested();
        application.admit({{"type","welcome"},{"protocol",npl::Protocol}});
        waitWindow(plugin,[](const npl::Status& s) {return s.link==juce::String::fromUTF8("Relié à Namplivi.");});
    }
    // A request of the application and the plugin's reply, the telemetry in between skipped.
    Json ask(Json body) {
        body["id"]=++next;
        npl::writeFrame(*application.connection,{body,{}});
        npl::Message reply;
        for(int i=0;i<100;++i) {
            check(npl::readFrame(*application.connection,reply,10000),"the plugin answers");
            if(reply.body.value("type",std::string())=="reply" && reply.body.value("id",0)==next)return reply.body;
        }
        throw std::runtime_error("no reply to request "+std::to_string(next));
    }
    // The tuner on or off; `under` as the application sends it: 0 the chain, 1 the dry guitar,
    // 2 nothing. `changed` replaces any of the settings.
    Json tuner(bool on,uint32_t under=0,const Json& changed=Json::object()) {
        Json request{{"type","tuner"},{"on",on},{"under",under},{"wave",1},{"referenceHz",440.0},{"thresholdCents",1.0},
            {"holdMs",100.0},{"toneDb",-6.0},{"baseDb",-12.0},{"octaveOneDb",-8.0},{"octaveTwoDb",-6.0}};
        request.update(changed);
        return ask(std::move(request));
    }
    Json reading() { return ask({{"type","tunerPoll"}}).at("reading"); }
    // Plays the guitar at a device's pace for `seconds`, or until the tuner locks a note when
    // `untilLocked`; the reading then, null if none.
    Json play(double seconds,bool untilLocked) {
        const auto until=std::chrono::steady_clock::now()+std::chrono::milliseconds(static_cast<int>(seconds*1000));
        for(size_t fed=0;std::chrono::steady_clock::now()<until;fed+=1024) {
            if(untilLocked) {const auto r=reading();if(r.is_object())return r;}
            plugin.render(sharpA2(fed,1024));
            std::this_thread::sleep_for(std::chrono::microseconds(21333));
        }
        return reading();
    }
    // The level of the second half of half a second of the guitar, past the ramps, left and right.
    std::pair<double,double> level() {
        const auto out=plugin.render(sharpA2(0,24000));
        return {rms(out.left,12000),rms(out.right,12000)};
    }
};

// A chain of one model that declares 12.3 dBu at its maximum and multiplies by .5.
std::string calibratedPackage() {
    const auto model=readFile(fixturesDir()/"levels"/"nam-output"/"half.nam");
    return makePackage(Json::array({namBlock("a",model)}),{model});
}
double calibratedLevel(Plugin& plugin) { return rms(plugin.render(guitar(48000,1)).left,24000); }

void anInstanceReadsTheMachinesSoundSettingsAsItIsMade() {
    std::cout<<"TEST an instance without the application calibrates its input by the application's settings file\n";
    const auto folder=scratch("sound-settings");
    const auto level=[&](const char* settings) {
        folder.getChildFile("settings.txt").replaceWithText(settings);
        npl::Processor::setSettingsFolderForTests(folder);
        Plugin plugin;npl::Processor::setSettingsFolderForTests({});
        plugin.prepare(48000);check(plugin.restore(calibratedPackage()),"the chain restored");
        return calibratedLevel(plugin);
    };
    const double plain=level("language=fr\n");
    check(plain>1e-3,"the chain sounds");
    const double calibrated=level("language=fr\nsound_settings={\"inputMaximumDbu\":18.3}\n");
    check(std::abs(calibrated/plain-std::pow(10.,6/20.))<1e-3,"18.3 dBu less 12.3 is 6 dB");
    check(level("sound_settings={\"inputMaximumDbu\":\n")==plain,"a damaged line sets nothing");
}

void aLinkedInstanceTakesTheMachinesSoundSettings() {
    std::cout<<"TEST the application's sound settings reach a linked instance, which keeps them once the link closes\n";
    Linked linked("sound-settings");
    check(linked.plugin.restore(calibratedPackage()),"the chain restored");
    const double plain=calibratedLevel(linked.plugin);
    const auto give=[&](const Json& settings) {
        npl::writeFrame(*linked.application.connection,{{{"type","soundSettings"},{"id",0},{"settings",settings}},{}});
        linked.ask({{"type","parameterPoll"}}); // Answered after it.
        return calibratedLevel(linked.plugin);
    };
    check(std::abs(give({{"inputMaximumDbu",18.3}})/plain-std::pow(10.,6/20.))<1e-3,"applied at once to the chain that plays");
    check(std::abs(give({{"inputMaximumDbu",900}})/plain-std::pow(10.,6/20.))<1e-3,"a refused value changes nothing");
    linked.application.connection.reset();
    linked.plugin.prepare(44100);linked.plugin.prepare(48000);
    check(std::abs(calibratedLevel(linked.plugin)/plain-std::pow(10.,6/20.))<1e-3,"kept without the link, prepared again");
}

void aLinkedInstanceComputesItsModelsAtTheMachinesFactor() {
    std::cout<<"TEST another oversampling prepares the linked instance's models again by itself, and the host is told their delay\n";
    const auto model=readFile(fixturesDir()/"models"/"saturating.nam");
    Linked linked("oversampling");
    // Lowered: the output's ceiling would saturate it again, at the chain's rate.
    auto amp=namBlock("a",model);amp["parameters"]["nam.output.gain.db"]=-20;
    check(linked.plugin.restore(makePackage(Json::array({amp}),{model})),"the chain restored");
    // What folds back at 13 kHz of a saturated 7 kHz.
    const auto folded=[&] {
        std::vector<float> in(48000);for(size_t i=0;i<in.size();++i)in[i]=.5f*static_cast<float>(std::sin(2*juce::MathConstants<double>::pi*7000*double(i)/48000));
        const auto out=linked.plugin.render(in);double re=0,im=0;
        for(size_t i=24000;i<48000;++i) {const double a=2*juce::MathConstants<double>::pi*13000*double(i)/48000;re+=out.left[i]*std::cos(a);im+=out.left[i]*std::sin(a);}
        return std::hypot(re,im)/12000;
    };
    const auto give=[&](const Json& settings) {
        npl::writeFrame(*linked.application.connection,{{{"type","soundSettings"},{"id",0},{"settings",settings}},{}});
        const auto telemetry=linked.ask({{"type","parameterPoll"}});
        return telemetry["telemetry"]["planBuilds"].get<uint64_t>();
    };
    const double plain=folded();const int latency=linked.plugin.processor.getLatencySamples();
    const auto before=give(Json::object());
    const auto after=give({{"oversampling",4}});const double higher=folded();
    std::cout<<"FOLDED "<<plain<<", at 4 times the rate "<<higher<<", delay "<<latency<<" then "<<linked.plugin.processor.getLatencySamples()<<"\n";
    check(after==before+1 && higher<.1*plain,"the models computed at the new factor");
    check(linked.plugin.processor.getLatencySamples()==latency+5,"the host told the delay of the filters");
    check(give({{"oversampling",4},{"inputMaximumDbu",18.3}})==after,"another setting gives the chain no second time");
    give(Json::object());check(folded()>.9*plain && linked.plugin.processor.getLatencySamples()==latency,"and back");
}

void theInstancesTunerHearsItsTrackAndPlaysItsToneThere() {
    std::cout<<"TEST the application turns the instance's tuner on: it locks the track's note, its reading goes through the channel, its tone comes out of the track; off, the chain alone\n";
    Linked linked("tuner");
    check(linked.application.hello.body.value("tuner",false),"the first message says the instance answers the tuner");
    check(linked.level().first<1e-3,"the quiet chain alone");
    check(linked.reading().is_null(),"nothing heard before the tuner is on");
    check(linked.tuner(true).value("ok",false),"the tuner turned on");
    const auto reading=linked.play(5,true);
    std::cout<<"READING "<<reading.dump()<<"\n";
    check(reading.is_object() && reading["note"]==45 && std::abs(reading["cents"].get<double>()-8)<1,"A2 eight cents sharp");
    check(reading.contains("played") && reading.contains("changed") && reading.contains("settledCents"),"what is worth telling");
    check(reading["locks"].get<uint64_t>()>=1 && reading["frequency"].get<double>()>109,"the locks and the frequency");
    // The tone's base note, -6 dB and -12 dB down, a sawtooth: 0.125 at its peak, 0.072 RMS.
    const auto [left,right]=linked.level();
    std::cout<<"TONE "<<left<<" "<<right<<"\n";
    check(left>.05 && right>.05,"the reference tone comes out of the track, both sides");
    check(linked.tuner(false).value("ok",false),"the tuner turned off");
    check(linked.level().first<1e-3,"off, the quiet chain alone again");
}

void theInstanceKeepsTheGuitarOutOfItsTrackAsChosen() {
    std::cout<<"TEST the instance's track plays the tone alone, over the dry guitar or over the chain, as the application asks\n";
    Linked linked("tuner-under");
    check(linked.tuner(true,2).value("ok",false),"the tuner turned on, its tone alone");
    check(linked.play(5,true).is_object(),"a note locked, the guitar out of the track");
    // The guitar's level eight cents sharp would hide in the tone's: the tone's volume at its
    // lowest leaves the guitar.
    auto level=[&](uint32_t under,double toneDb) {
        check(linked.tuner(true,under,{{"toneDb",toneDb},{"octaveOneDb",-60.0},{"octaveTwoDb",-60.0}}).value("ok",false),"the choice taken");
        linked.level();return linked.level();
    };
    const auto about=[](std::pair<double,double> both,double expected) {
        return std::abs(both.first-expected)<.003 && std::abs(both.second-expected)<.003;
    };
    const double dry=rms(sharpA2(0,24000),12000);
    check(about(level(2,-60),0),"nothing under the tone: no guitar in the track, left and right");
    check(about(level(1,-60),dry),"the dry guitar, left and right");
    check(about(level(0,-60),0),"the quiet chain");
    // A sawtooth 18 dB down: 0.072 RMS.
    const auto alone=level(2,-6);
    std::cout<<"TONE ALONE "<<alone.first<<" "<<alone.second<<"\n";
    check(about(alone,.0727),"the tone itself, alone");
    check(!linked.tuner(true,3).value("ok",true),"an unknown choice is refused");
    check(linked.tuner(false).value("ok",false),"the tuner turned off");
    check(linked.level().first<1e-3,"off, the quiet chain alone again");
}

void theInstancesTunerStopsWhenTheLinkCloses() {
    std::cout<<"TEST the link closed, the instance's tuner stops: no tone is left in the track\n";
    Linked linked("tuner-closed");
    check(linked.tuner(true).value("ok",false),"the tuner turned on");
    check(linked.play(5,true).is_object(),"a note locked");
    check(linked.level().first>.05,"the tone plays");
    linked.application.connection.reset();
    waitWindow(linked.plugin,[](const npl::Status& s) {return s.link.isEmpty();});
    check(linked.level().first<1e-3,"the link closed, the quiet chain alone");
}

void noReferenceToneInAnOfflineRender() {
    std::cout<<"TEST in an offline render the instance's tuner stays off, and comes back with the real-time render if still wanted\n";
    Linked linked("tuner-offline");
    linked.plugin.processor.setNonRealtime(true);
    check(linked.tuner(true).value("ok",false),"the tuner's request is taken");
    check(linked.play(1,false).is_null(),"offline, the tuner hears nothing");
    check(linked.level().first<1e-3,"offline, no tone");
    linked.plugin.processor.setNonRealtime(false);
    check(linked.play(5,true).is_object(),"real time again, the tuner wanted hears the note");
    check(linked.level().first>.05,"and plays its tone");
    linked.plugin.processor.setNonRealtime(true);
    check(linked.level().first<1e-3,"an offline render starting cuts the tone");
}

void theEmergencyMuteCutsTheTone() {
    std::cout<<"TEST the application's emergency mute cuts the instance's reference tone at once\n";
    Linked linked("tuner-mute");
    check(linked.tuner(true).value("ok",false),"the tuner turned on");
    check(linked.play(5,true).is_object(),"a note locked");
    npl::writeFrame(*linked.application.connection,{{{"type","mute"},{"id",0},{"muted",true}},{}});
    for(int i=0;i<100;++i) {
        npl::Message message;check(npl::readFrame(*linked.application.connection,message,10000),"a telemetry frame");
        if(message.body.value("type",std::string())=="telemetry" && message.body["telemetry"].is_object()
            && message.body["telemetry"]["muted"]==1)break;
    }
    const auto out=linked.plugin.render(sharpA2(0,24000));
    check(std::all_of(out.left.begin(),out.left.end(),[](float v) {return v==0;})
        && std::all_of(out.right.begin(),out.right.end(),[](float v) {return v==0;}),"under the mute, exactly silent");
}

void theTunerStaysOutOfTheHostsState() {
    std::cout<<"TEST the tuner never enters the state the instance gives its host: a session reopened has no tuner\n";
    Linked linked("tuner-state");
    juce::MemoryBlock before;linked.plugin.processor.getStateInformation(before);
    check(linked.tuner(true).value("ok",false),"the tuner turned on");
    check(linked.play(5,true).is_object(),"a note locked");
    juce::MemoryBlock during;linked.plugin.processor.getStateInformation(during);
    check(during==before,"the state the host saves is the same, tuner on");
    Plugin reopened;reopened.prepare(48000);
    reopened.processor.setStateInformation(during.getData(),static_cast<int>(during.getSize()));
    check(reopened.processor.status().error.isEmpty(),"the state restored");
    reopened.render(sharpA2(0,48000));
    check(rms(reopened.render(sharpA2(0,24000)).left,12000)<1e-3,"the reopened session plays no tone");
}

void theTunerAddsNoLockAndNoAllocationToTheRender() {
    std::cout<<"TEST the instance's tuner on, processing takes no lock and allocates nothing\n";
    Linked linked("tuner-rt");
    check(linked.tuner(true).value("ok",false),"the tuner turned on");
    check(linked.play(5,true).is_object(),"a note locked");
    const auto [finished,allocations]=processedHoldingLocks(linked.plugin,sharpA2(0,24000));
    check(finished,"processing went on while the plugin's and the engine's locks were held");
    check(allocations==0,"no allocation in the wrapper's calls");
    check(linked.level().first>.05,"the tone played meanwhile");
}

// The plugin driven by another process through its standard input and output, as a host drives
// it: the Rust tests play the engine contract's suite against it, through the channel. Commands,
// one line each: "edit"; "render <frames>" then the frames as raw floats, answered by the left
// channel; "protocol <n>", the version the plugin says it speaks from its next link on; "status",
// answered by the state line and the errors, one line each; "restore <bytes>" then the state as a
// host gives it back, answered "ok" or "refused"; "save", answered by the state's size, then the
// state; "quit".
int hostForTests(const char* discovery) {
#ifdef _WIN32
    _setmode(_fileno(stdin),_O_BINARY);_setmode(_fileno(stdout),_O_BINARY);
#endif
    Plugin plugin;
    plugin.processor.setDiscoveryFile(juce::File(juce::String::fromUTF8(discovery)));
    plugin.processor.setApplication({});
    plugin.prepare(48000,npl::Processor::ChainBlock);
    std::string line;
    for(int c;(c=std::fgetc(stdin))!=EOF;) {
        if(c!='\n') {line.push_back(static_cast<char>(c));continue;}
        const auto command=line;line.clear();
        if(command=="quit")break;
        if(command=="edit") {plugin.processor.editRequested();std::fputs("ok\n",stdout);}
        else if(command.rfind("protocol ",0)==0) {
            plugin.processor.setProtocolForTests(static_cast<uint32_t>(std::stoul(command.substr(9))));std::fputs("ok\n",stdout);
        }
        else if(command=="status") {
            const auto status=plugin.processor.status();
            const auto text=(npl::Editor::stateText(status)+"\n"+npl::Editor::errorText(status)+"\n").toStdString();
            std::fwrite(text.data(),1,text.size(),stdout);
        } else if(command.rfind("restore ",0)==0) {
            std::string state(static_cast<size_t>(std::stoul(command.substr(8))),' ');
            if(std::fread(state.data(),1,state.size(),stdin)!=state.size())return 1;
            std::fputs(plugin.restore(state) ? "ok\n" : "refused\n",stdout);
        } else if(command=="save") {
            const auto state=savedState(plugin);
            std::fputs((std::to_string(state.size())+"\n").c_str(),stdout);
            std::fwrite(state.data(),1,state.size(),stdout);
        } else if(command.rfind("render ",0)==0) {
            const auto frames=static_cast<size_t>(std::stoul(command.substr(7)));
            std::vector<float> input(frames);
            if(std::fread(input.data(),sizeof(float),frames,stdin)!=frames)return 1;
            const auto output=plugin.render(input,{static_cast<int>(npl::Processor::ChainBlock)}).left;
            std::fwrite(output.data(),sizeof(float),frames,stdout);
        } else {
            std::fputs("unknown\n",stdout);
        }
        std::fflush(stdout);
    }
    return 0;
}

// The files under the application's data folder, with their sizes and the moments they last changed.
// Those of its first level are the application's own, which may be running, its log among them.
std::map<std::string,std::pair<juce::int64,juce::int64>> dataFiles() {
    std::map<std::string,std::pair<juce::int64,juce::int64>> found;
    for(const auto& entry:juce::RangedDirectoryIterator(npl::dataFolder(),true)) {
        const auto file=entry.getFile();
        if(file.getParentDirectory()!=npl::dataFolder())
            found[file.getFullPathName().toStdString()]={file.getSize(),file.getLastModificationTime().toMilliseconds()};
    }
    return found;
}

void aRestoredSessionWritesNothingInTheDataFolder() {
    std::cout<<"TEST a session restored, prepared, then prepared again writes no file in the application's data folder\n";
    // A model this machine has never held: a copy of it kept by an earlier run would hide a write.
    auto model=Json::parse(readFile(fixturesDir()/"models"/"half-scale.nam"));
    model["metadata"]["name"]=juce::Uuid().toString().toStdString();
    const auto file=model.dump();
    const auto package=makePackage(Json::array({namBlock("a",file)}),{file});
    const auto before=dataFiles();
    const auto input=guitar(48000,1);
    for(const bool preparedFirst:{false,true}) {
        Plugin plugin;
        if(preparedFirst)plugin.prepare(48000);
        check(plugin.restore(package),"restored: "+plugin.processor.status().error.toStdString());
        plugin.prepare(48000);plugin.prepare(44100);plugin.prepare(48000);
        check(plugin.processor.status().error.isEmpty() && rms(plugin.render(input).left,24000)>1e-3,"the chain sounds");
    }
    check(dataFiles()==before,"the data folder's files as they were");
    check(npl::dataFolder().findChildFiles(juce::File::findFiles,true,juce::String(sha256(file))+"*").isEmpty(),"no copy of the model");
}

void theLanguageIsTheApplications() {
    std::cout<<"TEST the plugin takes the application's language from the settings of its data folder, otherwise the system's\n";
    using npl::text::applicationLanguage;
    // The data folder the plugin reads is the application's own default one.
#ifdef _WIN32
    wchar_t local[MAX_PATH]{};
    check(GetEnvironmentVariableW(L"LOCALAPPDATA",local,MAX_PATH)>0,"Windows names the local application data");
    check(npl::dataFolder()==juce::File(juce::String(local)).getChildFile("Namplivi"),"the data folder is Namplivi in the local application data");
#else
    const auto home=juce::File::getSpecialLocation(juce::File::userHomeDirectory);
    check(npl::dataFolder()==home.getChildFile("Library/Application Support/Namplivi"),
        "the data folder is Namplivi in the user's Application Support");
#endif
    const auto folder=scratch("language");
    auto settings=[&](const char* text) {folder.getChildFile("settings.txt").replaceWithText(text);};
    check(npl::text::languages()==std::vector<std::string>{"en","de","es","fr","it","ja","pt_BR"},"English and each catalogue of the application");
    settings("jaws_reading=off\nlanguage=en\n");
    check(applicationLanguage(folder,"fr-FR")=="en","the application's setting, English, over a French system");
    settings("language=fr\r\n");
    check(applicationLanguage(folder,"en-US")=="fr","the application's setting, French, over an English system");
    settings("language=pt_BR\n");
    check(applicationLanguage(folder,"fr-FR")=="pt_BR","a regional catalogue by its code");
    settings("jaws_reading=off\n");
    check(applicationLanguage(folder,"fr-FR")=="fr" && applicationLanguage(folder,"en-GB")=="en","no setting: the system's");
    folder.getChildFile("settings.txt").deleteFile();
    check(applicationLanguage(folder,"fr-CA")=="fr","no settings file in the data folder: the system's");
    check(applicationLanguage({},"fr-FR")=="fr" && applicationLanguage({},"de-DE")=="de","no data folder: the system's");
    check(applicationLanguage(folder.getChildFile("absent"),"fr-FR")=="fr","a data folder that does not exist: the system's");
    check(applicationLanguage({},"sv-SE")=="en" && applicationLanguage({},"")=="en","a language without catalogue, or none: English");
    // The application reads the session's display language from Windows itself
    // (platform::system_language): the plugin, through JUCE, must land on the same catalogue.
#ifdef _WIN32
    wchar_t name[LOCALE_NAME_MAX_LENGTH]{};
    check(LCIDToLocaleName(GetUserDefaultUILanguage(),name,LOCALE_NAME_MAX_LENGTH,0)>0,"Windows names the display language");
    const auto windows=juce::String(name).toStdString(),system=npl::text::systemLanguage();
    std::cout<<"LANGUAGE system "<<system<<", Windows "<<windows<<"\n";
    check(npl::text::choose({system})==npl::text::choose({windows}),"the system's language as the application finds it");
#else
    std::cout<<"LANGUAGE system "<<npl::text::systemLanguage()<<"\n";
#endif
}

void theTextsFollowTheLanguage() {
    std::cout<<"TEST the host parameters, the buses, the values and the window are in the instance's language, the identifiers the same\n";
    struct Expected { const char *language,*inputGain,*outputVolume,*input,*output,*value,*button,*state,*fresh,*damaged; };
    const Expected languages[]{
        {"en","Input gain","Output volume","Input","Output","-6.0 dB","Edit in Namplivi","State","No chain loaded.","This chain cannot be read: "},
        {"fr","Gain d’entrée","Volume de sortie","Entrée","Sortie","-6,0 dB","Éditer dans Namplivi","État","Aucune chaîne chargée.","Cette chaîne est illisible : "}};
    std::vector<juce::String> identifiers;
    juce::MemoryBlock saved;
    for(const auto& expected:languages) {
        npl::Processor::setLanguageForTests(expected.language);
        Plugin plugin;
        auto& processor=plugin.processor;
        auto* input=processor.parameters.getParameter(npl::Processor::InputGainId);
        auto* output=processor.parameters.getParameter(npl::Processor::OutputVolumeId);
        std::cout<<"TEXTS "<<expected.language<<": "<<input->getName(64)<<" | "<<output->getName(64)<<" | "<<processor.getBus(true,0)->getName()
            <<" | "<<processor.getBus(false,0)->getName()<<" | "<<input->getText(input->convertTo0to1(-6.f),64)<<"\n";
        check(input->getName(64)==juce::String::fromUTF8(expected.inputGain) && output->getName(64)==juce::String::fromUTF8(expected.outputVolume),
            std::string(expected.language)+": parameter names");
        check(processor.getBus(true,0)->getName()==juce::String::fromUTF8(expected.input) && processor.getBus(false,0)->getName()==juce::String::fromUTF8(expected.output),
            std::string(expected.language)+": bus names");
        check(input->getText(input->convertTo0to1(-6.f),64)==expected.value && output->getText(output->convertTo0to1(-6.f),64)==expected.value,
            std::string(expected.language)+": the value with the language's separator and its unit");
        for(const char* typed:{"-6,5","-6.5","-6,5 dB","-6.5 dB"})
            check(std::abs(input->convertFrom0to1(input->getValueForText(typed))+6.5f)<1e-4f,std::string(expected.language)+": typed "+typed);
        juce::String ids;
        for(auto* parameter:processor.getParameters())ids+=dynamic_cast<juce::AudioProcessorParameterWithID&>(*parameter).getParameterID()+" ";
        identifiers.push_back(ids);
        std::unique_ptr<juce::AudioProcessorEditor> created(processor.createEditor());
        auto& editor=dynamic_cast<npl::Editor&>(*created);
        check(editor.edit.getTitle()==juce::String::fromUTF8(expected.button) && editor.state.getTitle()==juce::String::fromUTF8(expected.state)
            && editor.state.getText()==juce::String::fromUTF8(expected.fresh) && !editor.errors.isVisible(),
            std::string(expected.language)+": the window");
        auto bad=fixturePackage();bad[bad.size()/2]^=0x10;plugin.restore(bad);
        check(processor.status().error.startsWith(juce::String::fromUTF8(expected.damaged)),std::string(expected.language)+": a refusal");
        // The session saved in the first language opens in the second: the host gives back the
        // state and each parameter's value by its identifier.
        if(saved.isEmpty()) {
            check(plugin.restore(fixturePackage()),"the fixture restored");
            input->setValueNotifyingHost(input->convertTo0to1(-6.f));
            processor.getStateInformation(saved);
        } else {
            processor.setStateInformation(saved.getData(),static_cast<int>(saved.getSize()));
            check(processor.status().project==juce::String::fromUTF8("chaîne d'essai") && processor.status().error.isEmpty(),"the session's chain, in another language");
        }
    }
    check(identifiers.size()==2 && identifiers[0]==identifiers[1] && identifiers[0]=="inputGain outputVolume ","the identifiers stay whatever the language");
    npl::Processor::setLanguageForTests("fr");
}

std::filesystem::path pluginBinary() { return std::filesystem::path(std::u8string(reinterpret_cast<const char8_t*>(NAMPLIVI_PLUGIN_BINARY))); }
// TARGET_FILE is the binary inside the bundle: <bundle>/Contents/x86_64-win/Namplivi.vst3, or
// <bundle>/Contents/MacOS/Namplivi on macOS.
std::filesystem::path vst3Bundle() { return pluginBinary().parent_path().parent_path().parent_path(); }

// The version of [workspace.package], read from Cargo.toml itself: a version the build wrote
// anywhere else would differ from it at the next bump.
std::string cargoVersion() {
    const auto manifest=readFile(repository()/"Cargo.toml");
    const auto start=manifest.find("[workspace.package]");
    check(start!=std::string::npos,"Cargo.toml has a [workspace.package] table");
    const auto end=manifest.find("\n[",start);
    const auto table=manifest.substr(start,end==std::string::npos ? std::string::npos : end-start);
    std::smatch match;
    check(std::regex_search(table,match,std::regex(R"re(\nversion[ \t]*=[ \t]*"([^"]+)")re")),"[workspace.package] has a version");
    return match[1];
}

// What the first group of `pattern` captures, at each of its matches in `text`.
std::vector<std::string> captures(const std::string& text,const std::string& pattern) {
    std::vector<std::string> values;
    const std::regex expression(pattern);
    for(auto it=std::sregex_iterator(text.begin(),text.end(),expression);it!=std::sregex_iterator();++it)values.push_back((*it)[1]);
    return values;
}

void checkEach(const std::vector<std::string>& values,const std::string& expected,const std::string& where) {
    check(!values.empty(),where+": no version found");
    for(const auto& value:values)check(value==expected,where+" says "+value+", Cargo.toml "+expected);
    std::cout<<"VERSION "<<where<<": "<<values.front()<<" ("<<values.size()<<")\n";
}

void thePluginsCarryTheApplicationsVersion() {
    std::cout<<"TEST the built plugins carry the version of Cargo.toml\n";
    const auto version=cargoVersion();
    checkEach({JucePlugin_VersionString},version,"the plugin's code");
    // The manifest hosts read before loading the VST3: JUCE's manifest tool writes it from the plugin's
    // compile definitions, not from the built binary, so the binary's own version is checked apart.
    checkEach(captures(readFile(vst3Bundle()/"Contents"/"Resources"/"moduleinfo.json"),R"re("Version": "([^"]*)")re"),version,"moduleinfo.json");
#ifdef _WIN32
    const auto binary=pluginBinary();
    DWORD ignored=0;
    const auto size=GetFileVersionInfoSizeW(binary.c_str(),&ignored);
    check(size>0,"the VST3 binary has a version resource");
    std::vector<char> info(size);
    check(GetFileVersionInfoW(binary.c_str(),0,size,info.data()),"the VST3's version resource is read");
    VS_FIXEDFILEINFO* fixed=nullptr;UINT length=0;
    check(VerQueryValueW(info.data(),LR"(\)",reinterpret_cast<void**>(&fixed),&length) && fixed,"the VST3 has a fixed version");
    auto numbers=[](DWORD high,DWORD low) {
        return std::to_string(HIWORD(high))+"."+std::to_string(LOWORD(high))+"."+std::to_string(HIWORD(low))+"."+std::to_string(LOWORD(low));
    };
    checkEach({numbers(fixed->dwFileVersionMS,fixed->dwFileVersionLS),numbers(fixed->dwProductVersionMS,fixed->dwProductVersionLS)},
        version+".0","the VST3's file and product version numbers");
    std::vector<std::string> texts;
    for(const auto* name:{LR"(\StringFileInfo\040904E4\FileVersion)",LR"(\StringFileInfo\040904E4\ProductVersion)"}) {
        wchar_t* text=nullptr;
        check(VerQueryValueW(info.data(),name,reinterpret_cast<void**>(&text),&length) && text,"the VST3 has its version texts");
        texts.push_back(juce::String(text).toStdString());
    }
    checkEach(texts,version,"the VST3's file and product version texts");
#else
    // JUCE writes the bundles' Info.plist as XML. The Audio Unit's version code, 0xMMmmpp, is what
    // auval reports as its Component Version.
    std::smatch parts;
    check(std::regex_match(version,parts,std::regex(R"(([0-9]+)\.([0-9]+)\.([0-9]+))")),"Cargo.toml's version "+version+" is <major>.<minor>.<patch>");
    const auto code=(std::stoi(parts[1].str())<<16)+(std::stoi(parts[2].str())<<8)+std::stoi(parts[3].str());
    const auto auPlist=readFile(std::filesystem::path(std::u8string(reinterpret_cast<const char8_t*>(NAMPLIVI_AU_BUNDLE)))/"Contents"/"Info.plist");
    const std::string bundleVersions=R"re(<key>CFBundle(?:ShortVersionString|Version)</key>\s*<string>([^<]*)</string>)re";
    checkEach(captures(readFile(vst3Bundle()/"Contents"/"Info.plist"),bundleVersions),version,"the VST3's Info.plist");
    checkEach(captures(auPlist,bundleVersions),version,"the Audio Unit's Info.plist");
    checkEach(captures(auPlist,R"re(<key>version</key>\s*<integer>([0-9]+)</integer>)re"),std::to_string(code),"the Audio Unit's version code");
#endif
}

#if JUCE_MAC
void theAudioUnitIsTheApplicationsExtension() {
    std::cout<<"TEST the Audio Unit is an app extension the application carries, under the application's identifier, with its codes\n";
    const std::filesystem::path appex(std::u8string(reinterpret_cast<const char8_t*>(NAMPLIVI_AU_BUNDLE)));
    check(appex.extension()==".appex","the Audio Unit is an app extension");
    const auto plist=readFile(appex/"Contents"/"Info.plist");
    auto value=[&](const std::string& key) {
        const auto found=captures(plist,"<key>"+key+R"re(</key>\s*<string>([^<]*)</string>)re");
        return found.size()==1 ? found[0] : std::string("(absent or repeated)");
    };
    // macOS takes an extension only under its application's identifier, as a prefix.
    check(value("CFBundleIdentifier")=="com.namplivi.app.audiounit","the extension's identifier: "+value("CFBundleIdentifier"));
    check(value("NSExtensionPointIdentifier")=="com.apple.AudioUnit-UI","an Audio Unit extension");
    // The codes name the plugin in every host session that holds it.
    check(value("type")=="aufx" && value("subtype")=="Nplv" && value("manufacturer")=="Nmlv","the codes aufx Nplv Nmlv");
    // No framework offered for loading into the host's process, where the host's sandbox would
    // refuse the plugin its files: every host loads the extension in its own sandbox.
    check(plist.find("AudioComponentBundle")==std::string::npos,"the extension offers no in-process loading");
    check(std::filesystem::is_directory(std::filesystem::path(std::u8string(reinterpret_cast<const char8_t*>(NAMPLIVI_AU_FRAMEWORK)))),
        "the framework that holds the extension's code is built");
}
#endif

void pluginvalPasses() {
    std::cout<<"TEST pluginval passes at strictness 10\n";
    std::filesystem::path pluginval;
    if(const char* configured=std::getenv("PLUGINVAL"))pluginval=configured;
    else {
#ifdef _WIN32
        wchar_t found[MAX_PATH];
        if(SearchPathW(nullptr,L"pluginval.exe",nullptr,MAX_PATH,found,nullptr))pluginval=found;
        else if(std::filesystem::exists("C:/Program Files/pluginval/pluginval.exe"))pluginval="C:/Program Files/pluginval/pluginval.exe";
#else
        if(std::filesystem::exists("/Applications/pluginval.app/Contents/MacOS/pluginval"))pluginval="/Applications/pluginval.app/Contents/MacOS/pluginval";
#endif
    }
    if(pluginval.empty() || !std::filesystem::exists(pluginval)) {
        std::cout<<"SKIP pluginval: not found on PATH, at C:/Program Files/pluginval/pluginval.exe, or in PLUGINVAL\n";return;
    }
    const auto bundle=vst3Bundle();
    juce::ChildProcess process;
    juce::StringArray arguments{juce::String(pluginval.wstring().c_str()),"--strictness-level","10","--validate",juce::String(bundle.wstring().c_str())};
    check(process.start(arguments),"pluginval started");
    const auto output=process.readAllProcessOutput();
    process.waitForProcessToFinish(600000);
    std::cout<<output<<"\n";
    const auto code=process.getExitCode();
    check(code==0,"pluginval exit code "+std::to_string(code)+", expected 0");
}
}

// A host's play head that gives a tempo, or none.
struct TempoHead final : juce::AudioPlayHead {
    double bpm=0;
    juce::Optional<PositionInfo> getPosition() const override {
        PositionInfo position;if(bpm>0)position.setBpm(bpm);return position;
    }
};
void aSyncedDelayFollowsTheHostsTempo() {
    std::cout<<"TEST a delay synced to the tempo follows the host's, and its own when the host gives none\n";
    // An eighth note: 250 ms at the delay's own 120 BPM, 500 ms at a host's 60.
    Json settings={{"delay.mode",0},{"delay.time.ms",400},{"delay.feedback.percent",0},{"delay.mix.percent",100},
        {"delay.width.percent",100},{"delay.right.first",0},{"delay.spread.ms",20},{"delay.right.ahead",0},
        {"delay.sync",1},{"delay.division",8},{"delay.tempo.bpm",120},{"delay.lowcut.hz",20},{"delay.highcut.hz",20000},
        {"delay.low.hz",200},{"delay.low.db",0},{"delay.mid.hz",1000},{"delay.mid.db",0},{"delay.mid.q",.7},
        {"delay.high.hz",4000},{"delay.high.db",0},{"delay.model.input.db",0},{"delay.model.output.db",0}};
    const Json plan=Json::array({Json{{"id","echo"},{"kind",0},{"processor",2},{"bypassed",false},{"model",nullptr},
        {"impulseResponse",nullptr},{"parameters",settings},{"children",Json::array()}}});
    // Where the echo of a click lands, the host giving `bpm` (0: none).
    auto echo=[&](double bpm) {
        Plugin plugin;plugin.prepare(48000,512);
        check(plugin.restore(makePackage(plan,{})),"delay restored: "+plugin.processor.status().error.toStdString());
        TempoHead head;head.bpm=bpm;plugin.processor.setPlayHead(&head);
        std::vector<float> input(48000,0);input[0]=.5f;
        const auto out=plugin.render(input,{512});
        plugin.processor.setPlayHead(nullptr);
        size_t at=0;float peak=0;
        for(size_t i=4000;i<out.left.size();++i)if(std::abs(out.left[i])>peak) {peak=std::abs(out.left[i]);at=i;}
        check(peak>.2f,"the echo is heard");
        return at;
    };
    const auto own=echo(0),host=echo(60);
    std::cout<<"TEMPO own "<<own<<", host 60 BPM "<<host<<"\n";
    check(host>own && host-own>=11990 && host-own<=12010,"the host's 60 BPM doubles the eighth: 12000 frames later");
}

void theHostIsToldTheChainsTail() {
    std::cout<<"TEST the host is told how long the chain goes on sounding, before and after it prepares the plugin, whatever changes it\n";
    auto chain=[](double feedback,double boostDb=0) {
        const Json settings={{"delay.mode",0},{"delay.time.ms",400},{"delay.feedback.percent",feedback},{"delay.mix.percent",50},
            {"delay.width.percent",100},{"delay.right.first",0},{"delay.spread.ms",20},{"delay.right.ahead",0},
            {"delay.sync",0},{"delay.division",8},{"delay.tempo.bpm",120},{"delay.lowcut.hz",20},{"delay.highcut.hz",20000},
            {"delay.low.hz",200},{"delay.low.db",0},{"delay.mid.hz",1000},{"delay.mid.db",boostDb},{"delay.mid.q",.7},
            {"delay.high.hz",4000},{"delay.high.db",0},{"delay.model.input.db",0},{"delay.model.output.db",0}};
        return Json::array({Json{{"id","echo"},{"kind",0},{"processor",2},{"bypassed",false},{"model",nullptr},
            {"impulseResponse",nullptr},{"parameters",settings},{"children",Json::array()}}});
    };
    auto tail=[](const Plugin& plugin) {return plugin.processor.getTailLengthSeconds();};
    const double silence=std::pow(10.0,namplivi::TailSilenceDb/20);
    Plugin plugin;
    check(tail(plugin)==0,"a new instance has none");
    const auto empty=savedState(plugin);
    check(plugin.restore(makePackage(chain(60),{})),"a chain restored before the preparation");
    const double announced=tail(plugin);
    for(const double rate:{48000.0,44100.0,96000.0}) {
        plugin.prepare(rate);
        check(tail(plugin)==announced,"the same once prepared, at any rate");
        // Half a second at full scale, then silence past the end announced.
        std::vector<float> input(static_cast<size_t>((.5+announced+2)*rate),0.f);
        for(size_t i=0;i<static_cast<size_t>(.5*rate);++i)input[i]=static_cast<float>(std::sin(2*Pi*110*double(i)/rate));
        const auto out=plugin.render(input);
        size_t end=0;for(size_t i=0;i<out.left.size();++i)if(std::max(std::abs(out.left[i]),std::abs(out.right[i]))>silence)end=i+1;
        const double heard=double(end)/rate-.5-plugin.processor.getLatencySamples()/rate;
        std::cout<<"TAIL rate="<<rate<<" announced "<<announced<<" s, heard "<<heard<<" s\n";
        check(heard<=announced && heard>announced/2,"the sound ends within the announced tail");
    }
    // The instance's own gains raise what is left of the sound: as the host plays, then in a session
    // opened again, before the host prepares the plugin and after.
    setGains(plugin,24,24);plugin.render(std::vector<float>(960));
    const double raised=tail(plugin);check(raised>announced,"longer with the gains up");
    for(const bool again:{false,true}) {
        Plugin reopened;auto& played=again ? reopened : plugin;
        if(again) {
            check(reopened.restore(savedState(plugin)) && tail(reopened)==raised,"told before the preparation");
            reopened.prepare(96000);check(tail(reopened)==raised,"and once prepared");
        }
        std::vector<float> input(static_cast<size_t>((.5+raised+2)*96000),0.f);
        for(size_t i=0;i<48000;++i)input[i]=static_cast<float>(std::sin(2*Pi*110*double(i)/96000));
        const auto out=played.render(input);
        size_t end=0;for(size_t i=0;i<out.left.size();++i)if(std::max(std::abs(out.left[i]),std::abs(out.right[i]))>silence)end=i+1;
        const double heard=double(end)/96000-.5-played.processor.getLatencySamples()/96000.;
        std::cout<<"TAIL both gains at +24 dB: announced "<<raised<<" s, heard "<<heard<<" s\n";
        check(heard<=raised && heard>announced,"the sound ends within that tail, and after the former one");
    }
    setGains(plugin,-30,-30);plugin.render(std::vector<float>(960));
    check(tail(plugin)==announced,"gains that turn down shorten nothing: the host may turn them up as the sound dies away");
    setGains(plugin,0,0);
    plugin.processor.releaseResources();check(tail(plugin)==announced,"the same once released");
    plugin.prepare(48000);
    check(plugin.restore(makePackage(chain(90),{})),"longer echoes");
    const double longer=tail(plugin);check(longer>announced*2,"a new chain's tail at once");
    double held=0;
    plugin.processor.holdingLocksForTests([&] {held=std::async(std::launch::async,[&] {return tail(plugin);}).get();});
    check(held==longer,"read while the processor's locks are held");
    check(!plugin.restore("not a state") && tail(plugin)==longer,"a refused state changes nothing");
    check(plugin.restore(makePackage(chain(95,12),{})),"echoes that never die away");
    check(std::isinf(tail(plugin)),"told as infinite");
    plugin.restore(empty);check(tail(plugin)==0,"none once the instance is emptied");
    check(plugin.restore(makePackage(chain(60),{})),"again a chain");plugin.processor.releaseResources();
    plugin.restore(empty);check(tail(plugin)==0,"none once emptied without being prepared");
    plugin.prepare(48000);check(tail(plugin)==0,"nor once prepared without a chain");
    check(plugin.restore(makePackage(chain(60),{})) && tail(plugin)==announced,"a chain given then is told");
}

int main(int argc,char** argv) {
    juce::ScopedJuceInitialiser_GUI juce;
    // The tests' texts are French, whatever language the machine's application speaks.
    npl::Processor::setLanguageForTests("fr");
    if(argc==3 && std::string(argv[1])=="--host")return hostForTests(argv[2]);
    // The application the plugin would launch, for the tests of the development install script.
    if(argc==2 && std::string(argv[1])=="--registered-application") {
        std::cout<<npl::registeredApplication().getFullPathName()<<"\n";return 0;
    }
    // The home and the data folder this process finds, for the sandbox's stand-in.
    if(argc==3 && std::string(argv[1])=="--data-folder") {
        juce::StringArray lines{juce::File::getSpecialLocation(juce::File::userHomeDirectory).getFullPathName(),
            npl::dataFolder().getFullPathName()};
        return juce::File(juce::String::fromUTF8(argv[2])).replaceWithText(lines.joinIntoString("\n")) ? 0 : 1;
    }
    try {
        const std::string suite=argc==3 && std::string(argv[1])=="--suite" ? argv[2] : "";
        auto run=[&](const char* name,void(*test)()) {if(suite.empty() || suite==name)test();};
        run("bit",restoredPackagePlaysLikeTheEngine);
        run("bit",theHostGetsWholeWhatTheApplicationCuts);
        run("overshoot",anOvershootIsAnnouncedAsInTheApplication);
        run("state",aSectionInvertedByHandKeepsItsSound);
        run("state",savedStateRestoresTheSameSound);
        run("state",theChainsVolumeComesWithItsPackage);
        run("session",theChainsVolumeMovesWithoutANewPlan);
        run("state",theEffectsComeBackWithTheSession);
        run("state",aDelayOf010PlaysAsItWasSaved);
        run("state",aPitchBlockHoldsItsAttacksUnlessTheUserSaidOtherwise);
        run("state",theHostParametersComeBackWithTheSession);
        run("state",aStateOfTheFormerFormatIsRead);
        run("state",aStateWithoutAChainEmptiesTheInstance);
        run("state",aRefusedStateGivesItsParametersOnlyToAnInstanceWithoutAChain);
        run("state",aRestoredSessionWritesNothingInTheDataFolder);
        run("kept",aChainThatCannotBeLoadedGoesBackToTheHostAsItCame);
        run("kept",aKeptChainIsTriedAgainWhenTheHostPreparesThePlugin);
        run("kept",aChainThatCannotBeLoadedGoesToTheApplication);
        run("damaged",damagedPackageIsRefusedAndTheSoundGoesOn);
        run("damaged",aRefusalWhileTheHostIsStoppedLeavesTheChainLastTaken);
        run("damaged",aPackageRestoredBeforePreparationIsCheckedInFull);
        run("blocks",variableBlocksGiveTheSameSound);
        run("realtime",processingTakesNoLockAndAllocatesNothing);
        run("latency",announcedLatencyIsTheMeasuredOne);
        run("latency",theDelayOfTheChainIsToldToTheHost);
        run("tail",theHostIsToldTheChainsTail);
        run("offline",offlineRenderRightAfterRestoreDoesNotStartWithSilence);
        run("parameters",hostParametersActInDecibels);
        run("stereo",stereoInputIsTakenAsItsMean);
        run("modes",inputModesTakeTheStereoInputAsChosen);
        run("invalid",anInvalidInputValueNeverSilencesTheInstance);
        run("window",theWindowIsReadWithTheKeyboard);
        run("window",theWindowKeepsF6);
        run("window",theFieldsGiveTheirTextAsAReadOnlyValue);
        run("linked",theWindowSaysWhenTheApplicationIsLinked);
        run("announcement",thePluginAloneAnnouncesItsOvershoot);
        run("announcement",theApplicationsOptionSilencesThePluginAlone);
        run("announcement",linkedThePluginLeavesTheAnnouncementToTheApplication);
        run("refused",anApplicationOfAnotherProtocolIsRefusedAndTheSoundGoesOn);
#if JUCE_MAC
        run("find",theApplicationIsFoundByItsRecordedPathOtherwiseByItsIdentifier);
        run("find",aFoundApplicationBundleIsLaunchedAndLinked);
        run("find",aGoneApplicationIsSaidNotFound);
        run("find",inTheAudioUnitsSandboxTheDataFolderStaysTheApplications);
        run("find",theAudioUnitFindsTheApplicationThatCarriesIt);
        run("extension",theAudioUnitIsTheApplicationsExtension);
#endif
        run("track",theTrackNameFollowsTheHost);
        run("session",everyChangeReceivedIsSignalledToTheHost);
        run("telemetry",theTelemetryFollowsTheHostRate);
        run("levels",theTelemetryHoldsThePeaksAndCountsTheClipping);
        run("levels",theTelemetryTellsWhatTheHostReceives);
        run("telemetry",dualMonoDoublesTheLoad);
        run("closed",theChainKeepsPlayingWhenTheApplicationLetsGo);
        run("session",theApplicationNeverChangesTheHostParameters);
        run("closed",aLinkAgainSendsTheChainLastReceived);
        run("host",aChainTheHostGivesReachesTheApplicationWhoseOlderEditsAreCancelled);
        run("host",anUndoOfTheGainsReachesATabWhoseLastEditWasRefused);
        run("host",aKeptChainThatLoadsReachesTheApplication);
        run("loudness",aModelMeasuredBeforePreparationIsNotMeasuredAgain);
        run("loudness",aSessionReopenedMeasuresNoModelAgain);
        run("loudness",aHostsUndoMeasuresNoModelAgain);
        run("loudness",aChainTheHostRestoredSaysWhatCannotBeNormalizedAsItLinks);
        run("meter",aMeasurementNamesThePluginsHostAsItsSource);
        run("tempo",aSyncedDelayFollowsTheHostsTempo);
        run("sound-settings",anInstanceReadsTheMachinesSoundSettingsAsItIsMade);
        run("sound-settings",aLinkedInstanceTakesTheMachinesSoundSettings);
        run("sound-settings",aLinkedInstanceComputesItsModelsAtTheMachinesFactor);
        run("tuner",theInstancesTunerHearsItsTrackAndPlaysItsToneThere);
        run("tuner",theInstanceKeepsTheGuitarOutOfItsTrackAsChosen);
        run("tuner",theInstancesTunerStopsWhenTheLinkCloses);
        run("tuner",noReferenceToneInAnOfflineRender);
        run("tuner",theEmergencyMuteCutsTheTone);
        run("tuner",theTunerStaysOutOfTheHostsState);
        run("tuner",theTunerAddsNoLockAndNoAllocationToTheRender);
        run("language",theLanguageIsTheApplications);
        run("language",theTextsFollowTheLanguage);
        run("version",thePluginsCarryTheApplicationsVersion);
        run("pluginval",pluginvalPasses);
        std::cout<<"PASS "<<(suite.empty() ? "all" : suite)<<"\n";
        return 0;
    } catch(const std::exception& e) {
        std::cout<<"FAIL "<<e.what()<<"\n";return 1;
    }
}
