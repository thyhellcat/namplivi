// The tail the engine announces for a chain, which the plugin tells its host, against the end of
// the sound it renders once its input stops. Both take the sound as finished under the same level,
// namplivi::TailSilenceDb.
#include "tail.h"
namespace tailtest {
constexpr uint32_t Rate=48000,Block=128;
const double Silence=std::pow(10.0,namplivi::TailSilenceDb/20);
// The engine as the plugin hosts it, playing `plan`.
struct Host {
    Handle e;NampliviHostAudio* audio=nullptr;const NampliviTail* tail=nullptr;
    Host() {
        ok(namplivi_host_prepare(e.h,Rate,Block));ok(namplivi_host_audio(e.h,&audio));ok(namplivi_tail(e.h,&tail));
    }
    explicit Host(const Json& plan):Host() {load(e.h,plan,1);}
    double announced() const {return namplivi_tail_seconds(tail);}
    // Plays `input`; the frame after the last one whose sound is above the silence level.
    size_t play(const std::vector<float>& input) {
        std::vector<float> left(Block),right(Block);size_t end=0;
        for(size_t at=0;at<input.size();at+=Block) {
            const auto frames=static_cast<uint32_t>(std::min<size_t>(Block,input.size()-at));
            namplivi_host_render(audio,input.data()+at,nullptr,left.data(),right.data(),frames);
            for(uint32_t i=0;i<frames;++i)if(std::max(std::abs(left[i]),std::abs(right[i]))>Silence)end=at+i+1;
        }
        check(poll(e.h).faults==0 && poll(e.h).rtAllocations==0,"no fault, no allocation");
        return end;
    }
};
Json parameterised(const char* id,int processor,Json parameters) {
    return {{"id",id},{"kind",0},{"processor",processor},{"bypassed",false},{"parameters",std::move(parameters)}};
}
Json delay(const Json& settings,const char* id="echo") {return parameterised(id,2,delaycontracttest::delaySettings(settings));}
Json reverb(int type,double decay,double damping=50,double mix=100) {
    return parameterised("reverb",3,{{"reverb.type",type},{"reverb.decay.percent",decay},{"reverb.damping.percent",damping},{"reverb.mix.percent",mix}});
}
Json bypassed(Json block) {block["bypassed"]=true;return block;}
Json lane(const char* id,Json blocks,Json parameters=Json::object()) {
    return {{"id",id},{"kind",2},{"bypassed",false},{"parameters",std::move(parameters)},{"children",std::move(blocks)}};
}
Json section(Json lanes) {return {{"id","section"},{"kind",1},{"bypassed",false},{"parameters",Json::object()},{"children",std::move(lanes)}};}
// Two seconds at full scale: noise, which excites every frequency, or a held low E, which builds
// the echoes up. Then silence for `after` seconds.
std::vector<float> stopped(bool noise,double after) {
    std::vector<float> input(static_cast<size_t>((2+after)*Rate),0.f);uint32_t seed=7;
    for(size_t i=0;i<2*Rate;++i) {
        seed=seed*1664525u+1013904223u;
        input[i]=static_cast<float>(noise ? double(seed>>8)/8388608.0-1 : std::sin(2*3.14159265358979323846*82.41*double(i)/Rate));
    }
    return input;
}
// Seconds the chain goes on sounding after the input, the engine's one block of delay taken off.
double measured(const Json& plan,bool noise,double after) {
    Host host(plan);
    // The plan is faded in on silence.
    host.play(std::vector<float>(4096,0.f));
    const size_t end=host.play(stopped(noise,after)),stop=2*Rate+Block;
    return end>stop ? double(end-stop)/Rate : 0;
}
void announcedCoversTheSound() {
    std::cout<<"TEST the announced tail covers the end of the sound, and is of its order\n";
    const auto folder=std::filesystem::temp_directory_path()/"namplivi-tail";std::filesystem::create_directories(folder);
    std::vector<float> taps(5*Rate);
    uint32_t seed=3;for(size_t i=0;i<taps.size();++i) {seed=seed*1664525u+1013904223u;taps[i]=static_cast<float>((double(seed>>8)/8388608.0-1)*.5*std::exp(-5.0*double(i)/double(taps.size())));}
    const auto ir=convolutiontest::response(folder,"long.wav",{taps},false);
    const auto room=convolutiontest::convolution(ir,roomleveltest::fullMix());
    const auto amp=[](const char* file) {return roomleveltest::amplifier(file);};
    auto cabinet=amp("wavenet.nam");cabinet["impulseResponse"]=ir;cabinet["parameters"]={{"nam.ir.enabled",1}};
    auto mixed=cabinet;mixed["parameters"]["nam.mix.percent"]=50;
    auto tone=amp("wavenet.nam");tone["parameters"]={{"gain.db",12},{"nam.tone.bass",10},{"nam.tone.middle",2},{"nam.tone.treble",8}};
    auto loop=delay({{"delay.feedback.percent",60},{"delay.mix.percent",50}});loop["model"]=amp("wavenet.nam").at("model");
    auto boost=[](int type) {return parameterised("boost",1,{{"boost.type",type},{"gain.db",24}});};
    auto mod=[](Json settings) {return parameterised("mod",8,modulationtest::settingsWith(settings));};
    std::vector<std::pair<std::string,Json>> chains{
        {"empty",Json::array()},
        {"delay default",Json::array({delay({})})},
        {"delay no feedback",Json::array({delay({{"delay.feedback.percent",0},{"delay.time.ms",2000}})})},
        {"delay high feedback",Json::array({delay({{"delay.feedback.percent",95},{"delay.mix.percent",100}})})},
        {"delay ping-pong",Json::array({delay({{"delay.mode",1},{"delay.feedback.percent",80},{"delay.mix.percent",50}})})},
        {"delay offset",Json::array({delay({{"delay.mode",2},{"delay.spread.ms",500},{"delay.feedback.percent",70},{"delay.mix.percent",50}})})},
        {"delay low cut",Json::array({delay({{"delay.lowcut.hz",300},{"delay.highcut.hz",3000},{"delay.feedback.percent",80},{"delay.time.ms",50}})})},
        {"delay mid boost",Json::array({delay({{"delay.mid.db",4},{"delay.mid.q",6},{"delay.feedback.percent",60},{"delay.time.ms",60},{"delay.mix.percent",100}})})},
        {"delay through a model",Json::array({loop})},
        {"long IR",Json::array({room})},
        {"amplifier",Json::array({amp("wavenet.nam")})},
        {"amplifier A2",Json::array({amp("A2.nam")})},
        {"amplifier LSTM",Json::array({amp("lstm.nam")})},
        {"amplifier, tone",Json::array({tone})},
        {"amplifier, IR",Json::array({cabinet})},
        {"amplifier and its input, IR",Json::array({mixed})},
        {"delay into an amplifier",Json::array({delay({{"delay.feedback.percent",50},{"delay.mix.percent",50}}),tone})},
        {"delay into a boost",Json::array({delay({{"delay.feedback.percent",50}}),boost(0)})},
        {"treble boost",Json::array({boost(1)})},{"mid boost",Json::array({boost(2)})},
        {"compressors",Json::array({delay({{"delay.feedback.percent",50}}),parameterised("comp",4,{{"compressor.output.gain.db",20}}),parameterised("pedal",6,{{"pedal.compressor.sustain",10},{"pedal.compressor.level.db",10}})})},
        {"gate",Json::array({parameterised("gate",5,{{"gate.release.ms",500}})})},
        {"delay then reverb",Json::array({delay({{"delay.feedback.percent",60},{"delay.mix.percent",50}}),reverb(0,50)})},
        {"two reverbs",Json::array({reverb(1,60),[] {auto second=reverb(1,60);second["id"]="second";return second;}()})},
        {"lanes",Json::array({section(Json::array({lane("a",Json::array({delay({{"delay.feedback.percent",70}})})),
            lane("b",Json::array({reverb(1,80)}),{{"lane.delay.ms",250},{"gain.db",12}}),lane("c",Json::array())}))})},
        {"chorus",Json::array({mod({{"modulation.mix.percent",100},{"modulation.compander.percent",100},{"modulation.drive.percent",100}})})},
        {"three-voice chorus",Json::array({mod({{"modulation.type",1}})})},
        {"flanger",Json::array({mod({{"modulation.type",2},{"modulation.feedback.percent",90},{"modulation.manual.ms",8},{"modulation.depth.percent",0}})})},
        {"phaser",Json::array({mod({{"modulation.type",3},{"modulation.feedback.percent",90},{"modulation.stages",3},{"modulation.depth.percent",0}})})},
        {"vibrato",Json::array({mod({{"modulation.type",4}})})},{"harmonic tremolo",Json::array({mod({{"modulation.type",7}})})},
        {"pitch up",Json::array({pitchtest::block(12,60)})},{"pitch down",Json::array({pitchtest::block(-24,60,50)})},{"pitch up, attacks held",Json::array({pitchtest::aligned(24,60)})},{"pitch down, attacks held",Json::array({pitchtest::aligned(-24,60)})},
        {"pitch at rest",Json::array({pitchtest::block(0,20)})},
        {"harmonizer below",Json::array({harmonizertest::block(4,1,6,1,50)})},{"harmonizer above",Json::array({harmonizertest::block(0,0,3,0,100)})},
        {"stereo widener",Json::array({widenertest::block(100,32.5)})},{"stereo widener, closed",Json::array({widenertest::block(0,130)})},
        {"equaliser, flat",Json::array({equalizertest::block(Json::object())})},
        {"equaliser",Json::array({equalizertest::block({{"equalizer.band1.db",12},{"equalizer.band3.hz",60},{"equalizer.band3.db",15},{"equalizer.band3.q",8},{"equalizer.band4.db",-12},{"equalizer.band6.db",9}})})},
    };
    for(int type=0;type<5;++type)for(double decay:{0.,50.,100.})for(double damping:{0.,50.})
        chains.push_back({std::string(reverbtypestest::Names[type])+" decay "+std::to_string(int(decay))+" damping "+std::to_string(int(damping)),Json::array({reverb(type,decay,damping)})});
    std::string failures;
    for(const auto& [name,plan]:chains) {
        const double announced=Host(plan).announced();
        check(std::isfinite(announced),"this chain dies away");
        const double heard=std::max(measured(plan,true,announced*1.3+1),measured(plan,false,announced*1.3+1));
        std::cout<<"TAIL "<<name<<": announced "<<announced<<" s, heard "<<heard<<" s\n";
        if(heard>announced)failures+="\n"+name+": the sound outlasts the announced tail";
        // Announcing hours would cover any sound.
        if(announced>2*heard+1)failures+="\n"+name+": the announced tail is far longer than the sound";
    }
    std::filesystem::remove_all(folder);
    check(failures.empty(),failures.c_str());
}
void blocksAddUpAndLanesDoNot() {
    std::cout<<"TEST serial blocks add their tails, the longest lane stands for its section, a bypassed block has none\n";
    const auto of=[](const Json& plan) {return Host(plan).announced();};
    // No block here raises a quiet sound: neither lengthens the other.
    const auto echo=delay({{"delay.feedback.percent",20}}),space=reverb(0,80);
    const double none=of(Json::array()),a=of(Json::array({echo}))-none,b=of(Json::array({space}))-none;
    const double both=of(Json::array({echo,space}));
    std::cout<<"SUM alone "<<none<<", delay "<<a<<", reverb "<<b<<", in series "<<both<<"\n";
    check(a>1 && b>a+.5,"each block sounds on");
    check(std::abs(both-none-a-b)<.05,"in series, the tails add up");
    const double parallel=of(Json::array({section(Json::array({lane("a",Json::array({echo})),lane("b",Json::array({space}))}))}));
    std::cout<<"SUM in parallel "<<parallel<<"\n";
    // Two lanes may add up to 6 dB more, which the sound takes a little longer to fall by.
    check(parallel>=none+b && parallel<none+b*1.1,"in parallel, the longest one");
    check(of(Json::array({bypassed(echo)}))==none && of(Json::array({echo,bypassed(space)}))==none+a,"a bypassed block has none");
    auto off=section(Json::array({lane("a",Json::array({echo}))}));off["bypassed"]=true;
    check(of(Json::array({off}))==none,"a bypassed section has none");
    check(of(Json::array({section(Json::array({bypassed(lane("a",Json::array({echo})))}))}))==none,"a bypassed lane has none");
    check(of(Json::array({section(Json::array({lane("a",Json::array({echo}),{{"lane.solo",1}}),lane("b",Json::array({space}))}))}))==none+a,"a lane muted by another's solo has none");
    check(of(Json::array({echo,section(Json::array({lane("a",Json::array(),{{"lane.mute",1}})}))}))==0,"a chain that lets nothing through has none");
    check(Host().announced()==0,"no chain, no tail");
}
void followsTheSettings() {
    std::cout<<"TEST the announced tail follows a setting and the tempo without a new plan, read while the engine's locks are held\n";
    const auto set=[](Host& host,const Json& block) {ok(parameters(host.e.h,Json::array({Json{{"id",block.at("id")},{"parameters",block.at("parameters")}}}),1));};
    const std::vector<float> silence(4096,0.f);
    for(const bool playing:{false,true}) {
        for(const auto& [before,after]:{std::pair{delay({}),delay({{"delay.feedback.percent",90}})},std::pair{reverb(2,20),reverb(2,80)}}) {
            Host host(Json::array({before}));
            if(playing)host.play(silence);
            const double first=host.announced(),expected=Host(Json::array({after})).announced();
            check(expected>first*2,"the setting lengthens the tail");
            const auto builds=parameterPoll(host.e.h).planBuilds;
            set(host,after);
            check(host.announced()==expected,"at once, as a new plan would have it");
            if(playing)host.play(silence);
            check(host.announced()==expected && parameterPoll(host.e.h).planBuilds==builds,"and once the audio thread has taken it");
            struct Held {Host& host;double seconds=0;} held{host};
            ok(namplivi_hold_control(host.e.h,[](void* context) {
                auto& h=*static_cast<Held*>(context);
                h.seconds=std::async(std::launch::async,[&] {return h.host.announced();}).get();
            },&held));
            check(held.seconds==expected,"read on another thread while the locks are held");
            set(host,before);check(host.announced()==first,"and back");
        }
    }
    // An eighth: 250 ms at the delay's own tempo, 500 ms at 60 BPM.
    Host host(Json::array({delay({{"delay.sync",1},{"delay.division",8},{"delay.tempo.bpm",120},{"delay.feedback.percent",50}})}));
    const double none=Host(Json::array()).announced(),own=host.announced()-none;
    namplivi_host_tempo(host.audio,60);host.play(silence);
    std::cout<<"TEMPO own "<<own<<" s, 60 BPM "<<host.announced()-none<<" s\n";
    check(std::abs(host.announced()-none-2*own)<1e-9,"half the tempo, twice the echoes' length");
}
void endlessRepeatsAreAnnouncedEndless() {
    std::cout<<"TEST repeats that never die away are announced as endless, and go on\n";
    // At 4 kHz the EQ gives back more than the feedback takes.
    const auto plan=Json::array({delay({{"delay.feedback.percent",95},{"delay.time.ms",20},{"delay.mid.hz",4000},{"delay.mid.db",6},{"delay.mix.percent",100}})});
    Host host(plan);check(host.announced()==std::numeric_limits<double>::infinity(),"endless");
    check(measured(plan,true,60)>59.9,"a minute later the repeats still sound");
    check(Host(Json::array({plan[0],section(Json::array({lane("a",Json::array(),{{"lane.mute",1}})}))})).announced()==0,"unless nothing lets them through");
}
}
void tailTests() {
    tailtest::blocksAddUpAndLanesDoNot();tailtest::followsTheSettings();
    tailtest::endlessRepeatsAreAnnouncedEndless();tailtest::announcedCoversTheSound();
    std::cout<<"PASS the announced tail\n";
}
