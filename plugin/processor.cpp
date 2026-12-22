#include "processor.h"
#include "editor.h"
#include "processing_node.h"
#include "rate_boundary.h"
#include "text.h"

namespace npl {
namespace {
std::string engineError() {
    uint32_t needed=0;namplivi_error(nullptr,0,&needed);
    std::string text(needed,'\0');
    if(needed==0 || namplivi_error(text.data(),needed,&needed)!=NAMPLIVI_OK)return tr("Engine error.");
    text.resize(needed-1);return text;
}
juce::String utf8(const std::string& text) { return juce::String::fromUTF8(text.c_str()); }
std::mutex languageLock;
float fromText(const juce::String& text) { return text.replaceCharacter(',','.').retainCharacters("+-.0123456789").getFloatValue(); }
// The values of every node of `plan`, the full snapshot namplivi_parameters takes: the plan carries them.
void collectParameters(const nlohmann::json& nodes,nlohmann::json& into) {
    if(!nodes.is_array())return;
    for(const auto& node:nodes) {
        if(!node.is_object() || !node.contains("id"))continue;
        into.push_back({{"id",node["id"]},{"parameters",node.value("parameters",nlohmann::json::object())}});
        if(node.contains("children"))collectParameters(node["children"],into);
    }
}
const nlohmann::json& field(const nlohmann::json& from,const char* key) {
    static const nlohmann::json none;
    const auto at=from.find(key);return at==from.end() ? none : *at;
}
// Whether two objects, each a measurement or a plan's model, are of the same content and size.
bool sameModel(const nlohmann::json& a,const nlohmann::json& b) {
    return field(a,"sha256")==field(b,"sha256") && field(a,"submodel")==field(b,"submodel");
}
template<class Nodes,class F> void eachNamModel(Nodes& nodes,F&& visit) {
    if(!nodes.is_array())return;
    for(auto& node:nodes) {
        if(!node.is_object())continue;
        if(const auto model=node.find("model");model!=node.end() && model->is_object() && node.value("processor",0)==0)visit(*model);
        if(const auto children=node.find("children");children!=node.end())eachNamModel(*children,visit);
    }
}
// Whether the engine takes the loudness, or the alignment, `entry` holds rather than measure it again.
bool currentLoudness(const nlohmann::json& entry) {return field(entry,"reference")==namplivi_loudness_reference();}
bool currentAlignment(const nlohmann::json& entry) {
    const auto& alignment=field(entry,"alignment");
    return alignment.is_object() && field(alignment,"method")==namplivi_alignment_method();
}
// Adds `entries` to `measured`, which keeps one entry for each model. An entry for a model already
// there writes over its fields, the others kept, but for a loudness or an alignment the engine would
// not take in the place of one it takes. What is no measurement is left aside.
void addMeasured(nlohmann::json& measured,const nlohmann::json& entries) {
    if(!entries.is_array())return;
    for(auto entry:entries) {
        if(!entry.is_object() || !field(entry,"sha256").is_string())continue;
        const auto held=std::find_if(measured.begin(),measured.end(),[&](const auto& one) {return sameModel(one,entry);});
        if(held==measured.end())measured.push_back(entry);
        else {
            if(currentLoudness(*held) && !currentLoudness(entry))for(const char* key:{"reference","failure","loudnessDb"})entry.erase(key);
            if(currentAlignment(*held) && !currentAlignment(entry))entry.erase("alignment");
            held->update(entry);
        }
    }
}
// Gives each NAM block's model of `nodes` the measurement `measured` holds for it: the engine
// measures what it is not given.
void carryMeasured(nlohmann::json& nodes,const nlohmann::json& measured) {
    eachNamModel(nodes,[&](nlohmann::json& model) {
        for(const auto& entry:measured)
            if(sameModel(entry,model))
                model["measured"]={{"reference",field(entry,"reference")},{"failure",field(entry,"failure")},{"loudnessDb",field(entry,"loudnessDb")},
                    {"alignment",field(entry,"alignment")}};
    });
}
// The entries of `measured` of the models of `plan`.
nlohmann::json measuredOf(const nlohmann::json& plan,const nlohmann::json& measured) {
    auto result=nlohmann::json::array();
    for(const auto& entry:measured) {
        bool used=false;
        eachNamModel(plan,[&](const nlohmann::json& model) {used|=sameModel(entry,model);});
        if(used)result.push_back(entry);
    }
    return result;
}
// The plan of an instance left without a chain: the engine, which goes from one plan to the next
// and never to none, plays a muted lane, as silent as before its first plan.
nlohmann::json silentPlan() {
    auto node=[](const char* id,int kind,nlohmann::json parameters,nlohmann::json children) {
        return nlohmann::json{{"id",id},{"kind",kind},{"processor",0},{"bypassed",false},{"model",nullptr},{"impulseResponse",nullptr},
            {"parameters",std::move(parameters)},{"children",std::move(children)}};
    };
    return nlohmann::json::array({node("silence",1,nlohmann::json::object(),
        nlohmann::json::array({node("muted",2,{{"lane.mute",1}},nlohmann::json::array())}))});
}
// What `engine` says of the models of the plan it holds: `uncorrected`, the blocks Normalized cannot
// correct, each as namplivi_nam_output_info gives it, its reason in the instance's language; and,
// added to `measured`, what the engine had to measure itself.
void readModels(uint64_t engine,nlohmann::json& measured,nlohmann::json& uncorrected) {
    uncorrected=nlohmann::json::array();
    uint32_t needed=0;namplivi_nam_output_info(engine,nullptr,0,&needed);
    std::string text(needed,' ');
    if(needed==0 || namplivi_nam_output_info(engine,text.data(),needed,&needed)!=NAMPLIVI_OK)return;
    text.resize(needed-1);
    const auto info=nlohmann::json::parse(text);
    for(const auto& node:info.at("nodes")) {
        const auto& normalization=node.at("normalization");
        if(normalization.at("reason").is_string())uncorrected.push_back(node);
        const auto& alignment=node.at("alignment");
        auto made=[](const nlohmann::json& part) {return part.at("measured").is_object() && !part.at("stored").get<bool>();};
        auto entry=nlohmann::json::object();
        if(made(normalization))entry=normalization.at("measured");
        if(made(alignment))entry["alignment"]=alignment.at("measured");
        if(entry.empty())continue;
        entry["sha256"]=node.at("modelSha256");entry["submodel"]=node.at("modelSubmodel");
        addMeasured(measured,nlohmann::json::array({std::move(entry)}));
    }
}
// `nodes`, a plan or its values, with the volume of their chain, as the engine takes both.
std::string withVolume(double volumeDb,const nlohmann::json& nodes) {return nlohmann::json{{"volumeDb",volumeDb},{"nodes",nodes}}.dump();}
int32_t givePlan(uint64_t engine,const nlohmann::json& plan,double volumeDb,const std::vector<StateFile>& files,uint64_t revision) {
    const auto text=withVolume(volumeDb,plan);
    std::vector<NampliviFile> given;
    for(const auto& file:files)given.push_back({file.sha256.c_str(),file.bytes.data(),file.bytes.size()});
    return namplivi_plan_files(engine,text.data(),static_cast<uint32_t>(text.size()),revision,given.data(),static_cast<uint32_t>(given.size()));
}
// Whether the engine takes `plan`, compiled in an engine of its own at the chain's rate, the rate
// every plan runs at whatever the host's: what prepareToPlay would refuse is refused now.
bool playable(const nlohmann::json& plan,double volumeDb,const std::vector<StateFile>& files,uint32_t channels,double raiseDb,const std::string& sound,std::string& failure,nlohmann::json& measured,nlohmann::json& uncorrected,double& tail) {
    uint64_t trial=0;
    if(namplivi_create(&trial)!=NAMPLIVI_OK) {failure=engineError();return false;}
    NampliviHostAudio* side=nullptr;
    const bool hosted=namplivi_host_prepare(trial,namplivi::ChainSampleRate,Processor::ChainBlock)==NAMPLIVI_OK
        && namplivi_host_audio(trial,&side)==NAMPLIVI_OK;
    namplivi_host_raise(side,raiseDb);
    namplivi_sound_settings(trial,sound.data(),static_cast<uint32_t>(sound.size()));
    const bool ok=hosted && namplivi_input_channels(trial,channels)==NAMPLIVI_OK
        && namplivi_cancel(trial,1)==NAMPLIVI_OK && givePlan(trial,plan,volumeDb,files,1)==NAMPLIVI_OK;
    const NampliviTail* compiled=nullptr;
    if(ok) {
        readModels(trial,measured,uncorrected);
        namplivi_tail(trial,&compiled);tail=namplivi_tail_seconds(compiled);
    } else failure=engineError();
    namplivi_destroy(trial);
    return ok;
}
}

// The language is read as each instance is made, before its first text: an instance inserted
// after the user changed the application's language takes the new one.
juce::AudioProcessor::BusesProperties Processor::buses() {
    {
        std::lock_guard lock(languageLock);
        const auto imposed=languageForTests();
        text::setLanguage(imposed.empty() ? text::applicationLanguage(dataFolder(),text::systemLanguage()) : imposed);
    }
    return BusesProperties().withInput(utf8(tr("Input")),juce::AudioChannelSet::stereo(),true)
        .withOutput(utf8(tr("Output")),juce::AudioChannelSet::stereo(),true);
}

juce::AudioProcessorValueTreeState::ParameterLayout Processor::layout() {
    // Each exposed parameter is a promise to the users' sessions: its identifier and its range stay.
    // Snapped to tenths by rounding: JUCE's own snapping, start plus a multiple of the step, puts
    // the default at 8.9e-7 dB, which is not unity gain.
    juce::NormalisableRange<float> range(-60.f,24.f,
        [](float start,float end,float normalised) {return start+normalised*(end-start);},
        [](float start,float end,float value) {return (value-start)/(end-start);},
        [](float start,float end,float value) {return juce::jlimit(start,end,std::round(value*10.f)/10.f);});
    range.interval=0.1f;
    // The separator of the instance's language, whatever language another instance takes later.
    auto decibels=[pattern=decimalPattern()](float value,int) {
        return utf8(decimal(juce::String(value,1).toStdString(),pattern))+" dB";
    };
    auto attributes=juce::AudioParameterFloatAttributes().withStringFromValueFunction(decibels).withValueFromStringFunction(fromText);
    juce::AudioProcessorValueTreeState::ParameterLayout result;
    result.add(std::make_unique<juce::AudioParameterFloat>(juce::ParameterID{InputGainId,1},utf8(tr("Input gain")),range,0.f,attributes));
    result.add(std::make_unique<juce::AudioParameterFloat>(juce::ParameterID{OutputVolumeId,1},utf8(tr("Output volume")),range,0.f,attributes));
    return result;
}

Processor::Processor()
    : juce::AudioProcessor(buses()),
      parameters(*this,nullptr,"Namplivi",layout()), settingsFrom(settingsFolder()) {
    inputGain=parameters.getRawParameterValue(InputGainId);
    outputVolume=parameters.getRawParameterValue(OutputVolumeId);
    if(namplivi_create(&engine)!=NAMPLIVI_OK) {engine=0;current.error=juce::String::fromUTF8(engineError().c_str());}
    else {
        namplivi_tail(engine,&engineTail);
        if(const auto stored=text::applicationSetting(settingsFrom,"sound_settings");!stored.empty())takeSoundSettings(stored);
    }
    instance=juce::Uuid().toDashedString().toStdString();
    announcer=Announcer::shared(&Processor::voice);announced=announcer->add(*this);
}

bool Processor::takeSoundSettings(const std::string& settings) {
    if(!engine || namplivi_sound_settings(engine,settings.data(),static_cast<uint32_t>(settings.size()))!=NAMPLIVI_OK)return false;
    // The engine took both: they are objects, and this one a number or none.
    const auto oversampling=[](const std::string& text) {
        const auto json=nlohmann::json::parse(text);const auto found=json.find("oversampling");
        return found==json.end() || found->is_null() ? 1 : found->get<int>();
    };
    return oversampling(std::exchange(sound,settings))!=oversampling(settings);
}

Processor::~Processor() {
    announcer->remove(announced);
    if(engine)namplivi_destroy(engine);
}

Status Processor::status() const { std::lock_guard lock(statusLock);return current; }

void Processor::setStatus(std::function<void(Status&)> change) {
    {std::lock_guard lock(statusLock);change(current);}
    sendChangeMessage();
}

std::optional<std::string> Processor::sentence() {
    // A chain being loaded holds `control`, and the period after it tells the same.
    std::unique_lock lock(control,std::try_to_lock);
    NampliviLevels l{};
    // Reader 0 is the link's.
    if(!lock || !engine || namplivi_levels(engine,1,&l,sizeof(l))!=NAMPLIVI_OK)return std::nullopt;
    const auto name=track;
    lock.unlock();
    const auto changes=chainChanges.load();
    const float gain=inputGain->load(std::memory_order_relaxed);
    // The host's gain feeds the chain: at another one, the chain gives another sound.
    if(std::exchange(chainRead,changes)!=changes || std::exchange(gainRead,gain)!=gain)overshoot.changed();
    overshoot.read({l.outputPeak,outputVolume->load(std::memory_order_relaxed),l.playedSeconds,emergency.load(std::memory_order_relaxed)});
    const auto decibels=[](double value) {return decimal(juce::String(value,1).toStdString(),decimalPattern())+" dB";};
    const auto over=overshoot.over();
    const auto shown=over ? utf8(fill(tr("The output is over by {0}."),{decibels(*over)})) : juce::String();
    if(shown!=status().overshoot)setStatus([&](Status& s) {s.overshoot=shown;});
    const auto next=overshoot.toAnnounce();
    // With the application's option to announce clipping off, no overshoot counts as announced. It is
    // read each time, so that a change takes effect at once. The application rewrites the file in
    // place: half written, it would pass for the option on, so on is believed the second time only.
    if(over) {
        const bool off=text::applicationSetting(settingsFrom,"announce_clipping")=="off";
        if(std::exchange(silenced,off) || off) {overshoot.notAnnounced();return std::nullopt;}
    }
    // Linked, the application announces it.
    if(!next || link.linked())return std::nullopt;
    if(name.isEmpty())return fill(tr("Namplivi: the output is over by {0}."),{decibels(*next)});
    return fill(tr("Namplivi, {0}: the output is over by {1}."),{name.toStdString(),decibels(*next)});
}

void Processor::editRequested() { link.edit(); }

uint32_t Processor::chainChannels(InputMode mode) const {
    // Two channels through the chain only when there are two: a mono input is taken as it is.
    return mode==InputMode::DualMono && getMainBusNumInputChannels()==2 ? 2 : 1;
}

bool Processor::publish(const nlohmann::json& next,double volumeDb,const std::vector<StateFile>& files,InputMode mode,std::string& failure) {
    const auto wanted=++revision;
    const uint32_t channels=chainChannels(mode);
    if(namplivi_input_channels(engine,channels)!=NAMPLIVI_OK || namplivi_cancel(engine,wanted)!=NAMPLIVI_OK
        || givePlan(engine,next,volumeDb,files,wanted)!=NAMPLIVI_OK) {
        failure=engineError();
        namplivi_cancel(engine,playing); // The plan still playing stays the one the engine wants.
        return false;
    }
    playing=wanted;
    inputMode.store(mode,std::memory_order_release);
    // A parameter sequence of its own, as the application's engine gets after each plan: the
    // application's measurements name the plan by it.
    auto values=nlohmann::json::array();collectParameters(next,values);
    const auto parameterText=withVolume(volumeDb,values);
    if(namplivi_parameters(engine,parameterText.data(),static_cast<uint32_t>(parameterText.size()),wanted)!=NAMPLIVI_OK) {
        failure=engineError();return false;
    }
    readModels(engine,measured,uncorrected);readLatency();
    return true;
}

void Processor::readLatency() {
    NampliviRateInfo info{};
    if(namplivi_rate_info(engine,&info,sizeof(info))==NAMPLIVI_OK)latency=static_cast<int>(info.totalLatency);
}

bool Processor::restore(const void* data,size_t size) {
    InstanceState state;
    try {state=readInstanceState(data,size);}
    catch(const std::exception& e) {
        const auto text=utf8(e.what());
        std::lock_guard lock(control);
        if(!hasPlan)refused=Refused{true,{data,size},{}};
        setStatus([&](Status& s) {s.error=text;});
        return false;
    }
    bool taken=false,keepsItsChain=false;
    {
        std::lock_guard lock(control);
        std::string failure;
        // An undo of the instance's own gains gives its chain back as it is: the tab that has it keeps
        // its history.
        const bool another=refused || tabDiffers || state.package!=std::string_view(static_cast<const char*>(package.getData()),package.getSize());
        taken=state.package.empty() ? dropChain(failure) : restoreChain(state.package,state.measured,
            raiseOf(state.inputGainDb,state.outputVolumeDb),failure);
        if(taken && another) {++hostStates;++chainChanges;}
        keepsItsChain=!taken && hasPlan;
        if(!taken && !hasPlan)refused=Refused{false,{state.package.data(),state.package.size()},state.measured};
    }
    tellLatency();
    // Outside the lock: a host may ask for the state as it hears of a new value.
    if(!keepsItsChain)
        for(const auto& [id,value]:{std::pair{InputGainId,state.inputGainDb},std::pair{OutputVolumeId,state.outputVolumeDb}}) {
            auto* parameter=parameters.getParameter(id);
            parameter->setValueNotifyingHost(parameter->convertTo0to1(value));
        }
    return taken;
}

bool Processor::dropChain(std::string& failure) {
    if(prepared && playing!=0 && !publish(silentPlan(),0,{},InputMode::Average,failure)) {
        const auto text=utf8(failure);
        setStatus([&](Status& s) {s.error=text;});
        return false;
    }
    restingTail=0;package.reset();refused.reset();plan=nlohmann::json();planVolumeDb=0;hasPlan=false;uncorrected=nlohmann::json::array();
    setStatus([](Status& s) {s.project={};s.error={};});
    return true;
}

bool Processor::restoreChain(std::string_view data,const nlohmann::json& measurements,double raiseDb,std::string& failure) {
    State state;
    nlohmann::json next;
    try {
        if(!engine)throw PackageError(tr("Engine unavailable."));
        state=readState(data.data(),data.size());next=state.plan;
    } catch(const std::exception& e) {failure=e.what();}
    // Prepared, the engine compiles the plan as it takes it; otherwise it is compiled apart, so that
    // a package is refused now rather than when the host prepares the plugin.
    const auto before=measured;
    addMeasured(measured,measurements);
    carryMeasured(next,measured);
    const auto mode=state.inputMode;
    if(failure.empty() && prepared) {namplivi_host_raise(audio,raiseDb);publish(next,state.volumeDb,state.files,mode,failure);}
    else if(failure.empty()) {
        double tail=0;
        if(playable(next,state.volumeDb,state.files,chainChannels(mode),raiseDb,sound,failure,measured,uncorrected,tail))restingTail=tail;
    }
    if(!failure.empty()) {
        measured=before;
        const auto text=juce::String::fromUTF8(failure.c_str());
        setStatus([&](Status& s) {s.error=text;});
        return false;
    }
    package.replaceAll(data.data(),data.size());carryMeasured(next,measured);plan=std::move(next);planVolumeDb=state.volumeDb;planMode=mode;hasPlan=true;
    if(!prepared)inputMode.store(mode,std::memory_order_release);
    if(!state.instance.empty())instance=state.instance;
    refused.reset(); // Last: `data` may be its own.
    setStatus([&](Status& s) {s.project=utf8(state.name);s.error={};});
    return true;
}

double Processor::getTailLengthSeconds() const { return resting ? restingTail.load() : namplivi_tail_seconds(engineTail); }

void Processor::rest() {
    if(!resting)restingTail=namplivi_tail_seconds(engineTail);
    resting=true;
}

void Processor::prepareToPlay(double sampleRate,int) {
    prepare(sampleRate);
    tellLatency();
}

void Processor::prepare(double sampleRate) {
    std::lock_guard lock(control);
    rest();audio=nullptr;prepared=false;
    const auto in=inputGain->load(),out=outputVolume->load();
    inputSmoothed.reset(sampleRate,.02);inputSmoothed.setCurrentAndTargetValue(juce::Decibels::decibelsToGain(in,-100.f));
    outputSmoothed.reset(sampleRate,.02);outputSmoothed.setCurrentAndTargetValue(juce::Decibels::decibelsToGain(out,-100.f));
    emergencyStep=static_cast<float>(1/(sampleRate*.005));emergencyGain=emergency ? 0.f : 1.f;
    if(!engine || namplivi_host_prepare(engine,sampleRate,ChainBlock)!=NAMPLIVI_OK || namplivi_host_audio(engine,&audio)!=NAMPLIVI_OK) {
        audio=nullptr;
        const auto text=utf8(engine ? engineError() : tr("Engine unavailable."));
        setStatus([&](Status& s) {s.error=text;});
        latency=0;return;
    }
    readLatency();
    prepared=true;playing=0;
    namplivi_host_raise(audio,raise());
    std::string failure;
    if(!hasPlan) {
        // The cause of the refusal may be gone: what the chain costs depends on the host's channels.
        if(refused && !refused->whole
            && restoreChain({static_cast<const char*>(refused->bytes.getData()),refused->bytes.getSize()},refused->measured,raise(),failure)) {++hostStates;++chainChanges;}
        resting=false;return;
    }
    try {publish(plan,planVolumeDb,readState(package.getData(),package.getSize()).files,planMode,failure);}
    catch(const std::exception& e) {failure=e.what();}
    if(!failure.empty()) {
        const auto text=juce::String::fromUTF8(failure.c_str());
        setStatus([&](Status& s) {s.error=text;});
    }
    resting=false;
}

void Processor::releaseResources() {
    std::lock_guard lock(control);
    rest();
    if(engine)namplivi_stop(engine);
    audio=nullptr;prepared=false;
}

bool Processor::isBusesLayoutSupported(const BusesLayout& layouts) const {
    const auto input=layouts.getMainInputChannelSet();
    return layouts.getMainOutputChannelSet()==juce::AudioChannelSet::stereo()
        && (input==juce::AudioChannelSet::mono() || input==juce::AudioChannelSet::stereo());
}

// No lock, no allocation, no file: the engine's audio side is reached through a raw pointer.
void Processor::processBlock(juce::AudioBuffer<float>& buffer,juce::MidiBuffer&) {
    const int frames=buffer.getNumSamples(),inputs=getTotalNumInputChannels();
    if(!audio || buffer.getNumChannels()<2) {buffer.clear();return;}
    inputSmoothed.setTargetValue(juce::Decibels::decibelsToGain(inputGain->load(std::memory_order_relaxed),-100.f));
    outputSmoothed.setTargetValue(juce::Decibels::decibelsToGain(outputVolume->load(std::memory_order_relaxed),-100.f));
    const float* left=inputs>0 ? buffer.getReadPointer(0) : nullptr;
    const float* right=inputs>1 ? buffer.getReadPointer(1) : nullptr;
    const auto mode=inputMode.load(std::memory_order_acquire);
    // A mono input is taken as it is, whatever the mode.
    if(right && mode==InputMode::Left)right=nullptr;
    else if(right && mode==InputMode::Right) {left=right;right=nullptr;}
    const bool dual=right && mode==InputMode::DualMono;
    // The host's tempo, for a delay synced to it; none while the host gives no tempo.
    double tempo=0;
    if(auto* head=getPlayHead())
        if(auto position=head->getPosition())
            if(auto bpm=position->getBpm())tempo=*bpm;
    namplivi_host_tempo(audio,tempo);namplivi_host_raise(audio,raise());
    double highest=0;uint64_t clipped=0;
    for(int i=0;i<frames;++i) {
        const double size=std::max(left ? std::abs(left[i]) : 0.f,right ? std::abs(right[i]) : 0.f);
        if(!std::isfinite(size))continue;
        highest=std::max(highest,size);clipped+=size>=namplivi::ConverterFullScale;
    }
    hostInput.note(highest,clipped);
    uint64_t over=0;
    for(int offset=0;offset<frames;) {
        const int count=std::min(frames-offset,static_cast<int>(mono.size()));
        for(int i=0;i<count;++i) {
            const float gain=inputSmoothed.getNextValue();
            if(dual) {mono[static_cast<size_t>(i)]=left[offset+i]*gain;second[static_cast<size_t>(i)]=right[offset+i]*gain;continue;}
            const float sample=right ? (left[offset+i]+right[offset+i])*.5f : left ? left[offset+i] : 0.f;
            mono[static_cast<size_t>(i)]=sample*gain;
        }
        float* outLeft=buffer.getWritePointer(0,offset);float* outRight=buffer.getWritePointer(1,offset);
        namplivi_host_render(audio,mono.data(),dual ? second.data() : nullptr,outLeft,outRight,static_cast<uint32_t>(count));
        const bool cut=emergency.load(std::memory_order_relaxed);
        for(int i=0;i<count;++i) {
            emergencyGain=cut ? 0.f : std::min(1.f,emergencyGain+emergencyStep);
            const float gain=outputSmoothed.getNextValue()*emergencyGain;outLeft[i]*=gain;outRight[i]*=gain;
            over+=std::max(std::abs(outLeft[i]),std::abs(outRight[i]))>namplivi::OutputCeiling;
        }
        offset+=count;
    }
    if(over)received.add(over);
    for(int channel=2;channel<buffer.getNumChannels();++channel)buffer.clear(channel,0,frames);
}

void Processor::updateTrackProperties(const TrackProperties& properties) {
    std::lock_guard lock(control);track=properties.name.value_or(juce::String());
}

Message Processor::hello() {
    levels(); // What the sound did before the link is not the application's to tell.
    std::lock_guard lock(control);
    auto host=juce::String(juce::PluginHostType().getHostDescription());
    if(host=="Unknown")host={};
    Message message;
    message.body={{"instance",instance},{"track",track.isEmpty() ? nlohmann::json() : nlohmann::json(track.toStdString())},
        {"host",host.isEmpty() ? nlohmann::json() : nlohmann::json(host.toStdString())},{"features",namplivi_features()},
        {"tuner",true},{"uncorrected",uncorrected}};
    // A chain this build cannot load, another may: the application says whether it can.
    const auto& sent=refused ? refused->bytes : package;
    message.attachment.assign(static_cast<const char*>(sent.getData()),sent.getSize());
    hostStates=hostStatesTold=0;tabDiffers=false;
    return message;
}

std::optional<Message> Processor::hostState() {
    std::lock_guard lock(control);
    if(hostStatesTold==hostStates)return std::nullopt;
    hostStatesTold=hostStates;tabDiffers=false;
    return Message{{{"type","state"},{"hostStates",hostStates},{"uncorrected",uncorrected}},
        {static_cast<const char*>(package.getData()),package.getSize()}};
}

std::optional<nlohmann::json> Processor::answer(const Message& request) {
    using Json=nlohmann::json;
    const auto type=request.body.value("type",std::string());
    if(type!="publish" && type!="parameters" && type!="parameterPoll" && type!="meterStart" && type!="meterCancel" && type!="meterPoll"
        && type!="tuner" && type!="tunerPoll")
        return std::nullopt;
    Json reply{{"type","reply"},{"id",request.body.value("id",Json(0))},{"ok",true}};
    auto refuse=[&](const std::string& error,bool cancelled=false) {reply["ok"]=false;reply["error"]=error;reply["cancelled"]=cancelled;};
    auto call=[&](int32_t status) {
        if(status==NAMPLIVI_CANCELLED)refuse(engineError(),true);
        else if(status!=NAMPLIVI_OK)refuse(engineError());
        return status==NAMPLIVI_OK;
    };
    // Under `control`, with the change itself: whether the edit was made on the chain the host last
    // gave. Refused as cancelled, which is no failure: the application receives the host's chain.
    auto outdated=[&] {
        if(request.body.value("hostStates",uint64_t{0})==hostStates)return false;
        refuse("",true);return true;
    };
    // A chain the application changed is a change of the host's session, which the host then
    // offers to save on closing. A state the host itself restores is not.
    bool changed=false;
    try {
        if(type=="publish") {
            std::lock_guard lock(control);
            std::string failure;
            if(outdated()) {}
            else if(tabDiffers=true;restoreChain(request.attachment,request.body.value("measured",Json()),raise(),failure)) {
                changed=true;tabDiffers=false;++chainChanges;reply["uncorrected"]=uncorrected;
            } else refuse(failure);
        } else if(type=="parameters") {
            // Values for the plan that plays, which the package also carries for the host's session.
            // Without such a plan, nothing changes: the application publishes the chain instead.
            std::lock_guard lock(control);
            reply["applied"]=false;
            if(!outdated() && prepared && playing!=0 && hasPlan) {
                tabDiffers=true; // Until the values are taken.
                const auto state=readState(request.attachment.data(),request.attachment.size());
                auto next=state.plan;
                carryMeasured(next,measured);
                const auto values=request.body.at("parameters").dump();
                const auto status=namplivi_parameters(engine,values.data(),static_cast<uint32_t>(values.size()),playing);
                if(status==NAMPLIVI_OK) {
                    package.replaceAll(request.attachment.data(),request.attachment.size());plan=std::move(next);planVolumeDb=state.volumeDb;
                    reply["applied"]=true;reply["uncorrected"]=uncorrected;changed=true;tabDiffers=false;++chainChanges;
                } else if(status!=NAMPLIVI_CANCELLED) {
                    refuse(engineError());
                }
            }
        } else if(type=="parameterPoll") {
            std::lock_guard lock(control);requireEngine();
            NampliviParameterTelemetry t{};
            if(call(namplivi_parameter_poll(engine,&t,sizeof(t))))
                reply["telemetry"]={{"structureRevision",t.structureRevision},{"publishedSequence",t.publishedSequence},
                    {"appliedSequence",t.appliedSequence},{"modelLoads",t.modelLoads},{"planBuilds",t.planBuilds}};
        } else if(type=="meterStart") {
            std::lock_guard lock(control);requireEngine();
            const auto node=request.body.at("node").get<std::string>();
            uint64_t id=0;
            if(call(namplivi_nam_meter_start(engine,node.data(),static_cast<uint32_t>(node.size()),request.body.at("revision").get<uint64_t>(),
                request.body.at("sequence").get<uint64_t>(),&id)))reply["requestId"]=id;
        } else if(type=="meterCancel") {
            std::lock_guard lock(control);requireEngine();
            call(namplivi_nam_meter_cancel(engine,request.body.at("request").get<uint64_t>()));
        } else if(type=="tuner") {
            std::lock_guard lock(control);requireEngine();
            NampliviTunerSettings next{};
            next.size=sizeof(next);next.enabled=request.body.at("on").get<bool>() ? 1 : 0;
            next.under=request.body.at("under").get<uint32_t>();next.wave=request.body.at("wave").get<uint32_t>();
            next.referenceHz=request.body.at("referenceHz").get<double>();next.thresholdCents=request.body.at("thresholdCents").get<double>();
            next.hysteresisMs=request.body.at("holdMs").get<double>();next.toneDb=request.body.at("toneDb").get<double>();
            next.baseDb=request.body.at("baseDb").get<double>();next.octaveOneDb=request.body.at("octaveOneDb").get<double>();
            next.octaveTwoDb=request.body.at("octaveTwoDb").get<double>();
            // The engine checks the settings before it takes any: a refused one keeps the tuner
            // as it was, and a tuner already on goes on with the note it holds.
            const auto before=std::exchange(tuner,next);
            if(!call(applyTuner()))tuner=before;
        } else if(type=="tunerPoll") {
            std::lock_guard lock(control);requireEngine();
            NampliviTunerReading r{};
            if(call(namplivi_tuner_poll(engine,&r,sizeof(r))))
                reply["reading"]=r.locked ? Json{{"note",r.note},{"cents",r.cents},{"frequency",r.frequency},{"locks",r.locks},
                    {"played",r.played},{"changed",r.changed},{"settledCents",r.settledCents}} : Json();
        } else {
            std::lock_guard lock(control);requireEngine();
            uint32_t needed=0;
            namplivi_nam_meter_poll(engine,nullptr,0,&needed);
            std::string text(needed,' ');
            if(needed>0 && call(namplivi_nam_meter_poll(engine,text.data(),needed,&needed))) {text.resize(needed-1);reply["report"]=Json::parse(text);}
            else if(needed==0)refuse(engineError());
        }
    } catch(const std::exception& e) {refuse(e.what());}
    if(changed)tellLatency();
    if(changed)updateHostDisplay(ChangeDetails{}.withNonParameterStateChanged(true));
    return reply;
}

// The engine's peak and its count are the chain's alone. The application takes the output volume into
// account as Overshoot does; an older one reads neither the count nor the gains.
nlohmann::json Processor::levels() {
    NampliviLevels l{};
    if(!engine || namplivi_levels(engine,0,&l,sizeof(l))!=NAMPLIVI_OK)return nullptr;
    return {{"inputClipped",hostInput.clipped.get()},{"outputClipped",l.outputClipped},{"inputPeak",hostInput.peak.take(0)},
        {"outputPeak",l.outputPeak},{"receivedClipped",received.get()},
        {"inputGainDb",inputGain->load(std::memory_order_relaxed)},{"outputVolumeDb",outputVolume->load(std::memory_order_relaxed)},{"loadPeak",l.loadPeak},{"busySeconds",l.busySeconds},{"playedSeconds",l.playedSeconds}};
}

nlohmann::json Processor::laneLevels(const nlohmann::json& nodes) const {
    auto lanes=nlohmann::json::array();
    if(!engine || !nodes.is_array())return lanes;
    for(const auto& node:nodes) {
        if(node.value("kind",0)==2) {
            const auto id=node.at("id").get<std::string>();
            NampliviLaneLevel l{};
            if(namplivi_lane_level(engine,id.data(),static_cast<uint32_t>(id.size()),&l,sizeof(l))==NAMPLIVI_OK)
                lanes.push_back({{"id",id},{"frames",l.frames},{"energy",l.energy}});
        }
        if(const auto children=node.find("children");children!=node.end())
            for(auto& lane:laneLevels(*children))lanes.push_back(std::move(lane));
    }
    return lanes;
}

nlohmann::json Processor::harmonizerNotes(const nlohmann::json& nodes) const {
    auto notes=nlohmann::json::array();
    if(!engine || !nodes.is_array())return notes;
    for(const auto& node:nodes) {
        if(node.value("kind",0)==0 && node.value("processor",-1)==namplivi::HarmonizerBlock) {
            const auto id=node.at("id").get<std::string>();
            int32_t note=-1;
            if(namplivi_harmonizer_note(engine,id.data(),static_cast<uint32_t>(id.size()),&note)==NAMPLIVI_OK)notes.push_back({{"id",id},{"note",note}});
        }
        if(const auto children=node.find("children");children!=node.end())
            for(auto& found:harmonizerNotes(*children))notes.push_back(std::move(found));
    }
    return notes;
}

nlohmann::json Processor::blockCosts() {
    if(!engine)return nullptr;
    uint32_t needed=0;
    namplivi_block_costs(engine,nullptr,0,&needed);
    // The numbers change between the two calls, and so may the length of their text.
    for(int i=0;i<4 && needed>0;++i) {
        std::string text(needed,' ');
        const auto status=namplivi_block_costs(engine,text.data(),static_cast<uint32_t>(text.size()),&needed);
        if(status==NAMPLIVI_BUFFER)continue;
        if(status!=NAMPLIVI_OK)break;
        text.resize(needed-1);return nlohmann::json::parse(text);
    }
    return nullptr;
}

nlohmann::json Processor::telemetry() {
    using Json=nlohmann::json;
    Json message{{"type","telemetry"},{"telemetry",nullptr},{"rate",nullptr}};
    NampliviTelemetry t{};
    if(engine && namplivi_poll(engine,&t,sizeof(t))==NAMPLIVI_OK)
        message["telemetry"]={{"callbacks",t.callbacks},{"renderedBlocks",t.renderedBlocks},{"appliedRevision",t.appliedRevision},
            {"faults",t.faults},{"overloads",t.overloads},{"rtAllocations",t.rtAllocations},{"sampleRate",t.sampleRate},
            {"cpuLast",t.cpuLast},{"cpuMax",t.cpuMax},{"inputPeak",t.inputPeak},{"outputPeak",t.outputPeak},
            {"effectiveFrames",t.effectiveFrames},{"blockFrames",t.blockFrames},{"inputLatency",t.inputLatency},
            {"outputLatency",t.outputLatency},{"adapterLatency",t.adapterLatency},{"running",t.running},
            {"muted",t.muted!=0 || emergency.load() ? 1u : 0u}};
    message["levels"]=levels();
    message["blockCosts"]=blockCosts();
    std::lock_guard lock(control);
    // The host may rename the track at any time: the application's tab follows it from here.
    message["track"]=track.isEmpty() ? Json() : Json(track.toStdString());
    message["lanes"]=laneLevels(plan);
    message["harmonizerNotes"]=harmonizerNotes(plan);
    // Under the lock: prepareToPlay changes the rates.
    NampliviRateInfo r{};
    if(prepared && namplivi_rate_info(engine,&r,sizeof(r))==NAMPLIVI_OK)
        message["rate"]={{"deviceRate",r.deviceRate},{"chainRate",r.chainRate},{"boundaryActive",r.boundaryActive},
            {"boundaryLatency",r.boundaryLatency},{"totalLatency",r.totalLatency}};
    return message;
}

void Processor::emergencyMute(bool muted) { emergency.store(muted); }

void Processor::soundSettings(const nlohmann::json& settings) {
    {
        std::lock_guard lock(control);
        ++chainChanges;
        // Not prepared, the instance gives its chain to the engine when the host prepares it.
        if(!takeSoundSettings(settings.dump()) || !prepared || !hasPlan)return;
        std::string failure;
        try {publish(plan,planVolumeDb,readState(package.getData(),package.getSize()).files,planMode,failure);}
        catch(const std::exception& e) {failure=e.what();}
        const auto text=juce::String::fromUTF8(failure.c_str());
        setStatus([&](Status& s) {s.error=text;});
    }
    tellLatency();
}

void Processor::requireEngine() const { if(!engine)throw PackageError(tr("Engine unavailable.")); }

int32_t Processor::applyTuner() {
    if(!engine || tuner.size==0)return NAMPLIVI_OK;
    auto effective=tuner;
    if(isNonRealtime())effective.enabled=0;
    return namplivi_tuner(engine,&effective,sizeof(effective));
}

void Processor::setNonRealtime(bool isNonRealtime) noexcept {
    // The VST3 wrapper calls this on the audio thread before every block, and a chain being loaded
    // holds `control` throughout: only a change takes it.
    if(isNonRealtime==juce::AudioProcessor::isNonRealtime())return;
    juce::AudioProcessor::setNonRealtime(isNonRealtime);
    std::lock_guard lock(control);applyTuner();
}

void Processor::linkChanged(const juce::String& text,const juce::String& error) {
    // No link, no tuner: only the application turns it on, and nothing could turn it off.
    if(text.isEmpty()) {std::lock_guard lock(control);tuner.enabled=0;applyTuner();}
    setStatus([&](Status& s) {s.link=text;s.linkError=error;});
}

juce::AudioProcessorEditor* Processor::createEditor() { return new Editor(*this); }

void Processor::getStateInformation(juce::MemoryBlock& destination) {
    std::lock_guard lock(control);
    if(refused && refused->whole) {destination=refused->bytes;return;}
    const auto& held=refused ? refused->bytes : package;
    writeInstanceState({inputGain->load(),outputVolume->load(),refused ? refused->measured : measuredOf(plan,measured),
        {static_cast<const char*>(held.getData()),held.getSize()}},destination);
}

void Processor::setStateInformation(const void* data,int size) {
    if(data && size>0)restore(data,static_cast<size_t>(size));
}

}

juce::AudioProcessor* JUCE_CALLTYPE createPluginFilter() { return new npl::Processor(); }
