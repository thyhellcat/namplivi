#include "nam_output.h"
namespace namoutputtest {
// The reference recording's own loudness, ungated K-weighted over its 16 s, computed apart from the
// engine with the coefficients BS.1770-4 tabulates for 48 kHz.
constexpr double ReferenceLoudness=-36.46136881213364;
// What Normalized corrects a model that only multiplies by `gain`.
double correction(double gain) {return -18-(ReferenceLoudness+20*std::log10(gain));}
double linear(double decibels) {return std::pow(10.0,decibels/20);}
bool corrects(const Json& node,double gain) {
    const auto& n=node["normalization"];
    return n["availability"]==0 && std::abs(n["correctionDb"].get<double>()-correction(gain))<1e-4
        && std::abs(n["loudnessDb"].get<double>()+18+correction(gain))<1e-4;
}
Json info(uint64_t h) {
    uint32_t needed=0;check(namplivi_nam_output_info(h,nullptr,0,&needed)==NAMPLIVI_BUFFER && needed<=65536,"NAM output size query bounded");
    std::vector<char> bytes(needed);ok(namplivi_nam_output_info(h,bytes.data(),needed,&needed));
    check(bytes[needed-1]==0,"NAM output JSON terminated");return Json::parse(bytes.data());
}
template<class F> void rejects(F f) {bool failed=false;try {f();}catch(const std::invalid_argument&){failed=true;}check(failed,"invalid output stage input refused");}
void stage() {
    std::cout<<"TEST NAM output formula, 5ms coherent coefficient, retarget, stereo and alias\n";
    for(double rate:{8000.0,44100.0,48000.0,192000.0}) {
        namplivi::NamOutputStage stage({rate,32,2},1);namplivi::NodeParameters values{};values[namplivi::OutputCoefficient]=2;
        double left=1,right=-2,outLeft=0,outRight=0;
        const double* input[]{&left,&right};double* output[]{&outLeft,&outRight};
        const int duration=static_cast<int>(std::ceil(rate*.005));
        for(int i=1;i<=duration;++i) {
            check(stage.process({input,output,2,1},values),"output ramp processes");
            check(std::abs(outLeft-(1.0+double(i)/duration))<2e-12 && outRight==-2*outLeft,"exact same coefficient on both channels");
        }
        check(outLeft==2 && stage.latencyFrames()==0,"output target reached in exactly 5ms without latency");
        values[namplivi::OutputCoefficient]=.5;
        for(int i=0;i<duration/2;++i)check(stage.process({input,output,2,1},values),"falling ramp");
        const double reached=outLeft;values[namplivi::OutputCoefficient]=1.5;
        check(stage.process({input,output,2,1},values) && std::abs(outLeft-(reached+(1.5-reached)/duration))<2e-12,"retarget continues actual coefficient");
        for(int i=1;i<duration;++i)check(stage.process({input,output,2,1},values),"retarget finishes");
        double* inplace[]{&left,&right};check(stage.process({input,inplace,2,1},values) && left==1.5 && right==-3,"inplace output stage");
        outLeft=outRight=.77;
        check(!stage.process({input,output,1,1},values) && !stage.process({input,output,2,33},values),"unprepared channels and block bound");
        for(double bad:{0.0,1e-6,1e6,std::numeric_limits<double>::infinity(),std::numeric_limits<double>::quiet_NaN()}) {
            values[namplivi::OutputCoefficient]=bad;check(!stage.process({input,output,2,1},values),"invalid coefficient rejected before output");
        }
        check(outLeft==.77 && outRight==.77,"rejected output buffers untouched");
    }
    rejects([]{namplivi::NamOutputStage bad({0,128,1},1);});rejects([]{namplivi::NamOutputStage bad({48000,128,1},0);});
    namplivi::NodeParameters values{};values[namplivi::OutputMode]=1;values[namplivi::OutputGainDb]=-2;
    const auto known=namplivi::normalizationInfo(namplivi::ModelLevels{{-30,{}},{},{}});
    namplivi::prepareOutputParameters(values,known);check(std::abs(values[namplivi::OutputCoefficient]-std::sqrt(10.0))<1e-12,"manual plus -18-L is one coefficient");
    for(double mode:{1.0,0.0}) {
        values[namplivi::OutputMode]=mode;namplivi::prepareOutputParameters(values,{});
        check(std::abs(values[namplivi::OutputCoefficient]-std::pow(10.0,-.1))<1e-12,"without a correction either mode plays Raw, with manual gain");
    }
}
void native(const Json& base) {
    std::cout<<"TEST NAM output prepared metadata, formula, publication refusal and absence of reload\n";
    check(namplivi_features() & NAMPLIVI_FEATURE_NAM_OUTPUT,"output feature advertises real stage");
    std::ifstream file(repository()/"fixtures/levels/nam-output/manifest.json");
    check(bool(file),"NAM output fixture manifest missing");const auto manifest=Json::parse(file);
    Handle e;ok(namplivi_offline(e.h,48000,128));
    auto snapshot=info(e.h);check(snapshot["nodes"].empty() && snapshot["structureRevision"]==0,"no published model remains unprepared");
    auto plan=Json::array({node(asset(manifest,"half"))});load(e.h,plan,1);ok(namplivi_mute(e.h,0));
    near(levelOf(render(e.h,alternating(2048,.02f))),.01f,"Raw default keeps old output");
    snapshot=info(e.h);auto current=snapshot["nodes"][0];
    check(current["modelSha256"]==manifest["half"]["sha256"] && corrects(current,.5),"the hashed musical instance is measured, whatever loudness it declares");
    std::cout<<"PREPARED "<<current.dump()<<"\n";
    check(current["inputLevelDbu"]==static_cast<double>(12.3f) && current["outputLevelDbu"]==-2.5 && current["targetGainDb"]==0,"declared calibration metadata reflects upstream float storage and is informational");
    uint32_t needed=0;check(namplivi_nam_output_info(e.h,nullptr,0,&needed)==NAMPLIVI_BUFFER,"snapshot size query");
    std::vector<char> small(needed,'!');check(namplivi_nam_output_info(e.h,small.data(),needed-1,&needed)==NAMPLIVI_BUFFER,"snapshot small buffer rejected");
    check(std::all_of(small.begin(),small.end(),[](char c){return c=='!';}),"small snapshot buffer intact");
    check(namplivi_nam_output_info(e.h,nullptr,1,&needed)==NAMPLIVI_ERROR && namplivi_nam_output_info(e.h,small.data(),1,nullptr)==NAMPLIVI_ERROR,"snapshot pointer validation");
    const auto before=parameterPoll(e.h);
    auto update=Json::array({Json{{"id","one"},{"parameters",{{"nam.output.mode",1},{"nam.output.gain.db",-2}}}}});
    ok(parameters(e.h,update,1));snapshot=info(e.h);
    check(snapshot["publishedSequence"]==before.publishedSequence+1 && snapshot["appliedSequence"]==before.appliedSequence
        && std::abs(snapshot["nodes"][0]["targetGainDb"].get<double>()-(correction(.5)-2))<1e-4,"published target distinct from applied sequence and ramp");
    near(levelOf(render(e.h,alternating(2048,.02f))),static_cast<float>(.01*linear(correction(.5)-2)),"normalized -18-L plus manual output gain");
    for(const auto& invalid:std::vector<Json>{{{"nam.output.mode",.5}},{{"nam.output.mode",2}},{{"nam.output.gain.db",40.1}},
        {{"nam.output.gain.db",-40.1}},{{"nam.output.correction.db",12}},{{"nam.output.coefficient",2}}}) {
        const auto held=info(e.h);update[0]["parameters"]=invalid;
        check(parameters(e.h,update,1)==NAMPLIVI_ERROR,"invalid output update refused");
        check(info(e.h)==held,"invalid snapshot preserves entire published state");
    }
    for(int i=0;i<10;++i) {
        update[0]["parameters"]={{"nam.output.mode",i%2},{"nam.output.gain.db",0}};ok(parameters(e.h,update,1));
        near(levelOf(render(e.h,alternating(1024,.02f))),static_cast<float>(.01*(i%2 ? linear(correction(.5)) : 1)),"mode changes use existing prepared stage");
    }
    const auto after=parameterPoll(e.h);check(after.modelLoads==before.modelLoads && after.planBuilds==before.planBuilds,"ordinary output edits reload neither model nor plan");
    uint64_t revision=1;
    // Long enough for the output's DC blocker to forget a far louder chain played before.
    constexpr size_t Settled=32768;
    const auto normalized=[&](const char* name,double manual) {
        auto block=node(asset(manifest,name));block["parameters"]={{"nam.output.mode",1},{"nam.output.gain.db",manual}};
        load(e.h,Json::array({block}),++revision);ok(namplivi_mute(e.h,0));
        // Whatever its gain, a model that only multiplies comes out at the reference's correction.
        const double expected=1e-8*linear(correction(1)+manual),value=levelOf(render(e.h,alternating(Settled,1e-8f)));
        check(std::abs(value-expected)<=expected*1e-6,"normalization and manual gain bounds numerically applied");
    };
    normalized("double",0);check(corrects(info(e.h)["nodes"][0],2) && info(e.h)["nodes"][0]["normalization"]["reason"].is_null(),"the same declaration, another gain, another correction");
    normalized("upper",40);normalized("lower",-40);
    for(const char* name:{"null","absent","metadata-null"})normalized(name,0);
    for(const auto& [name,reason]:std::vector<std::pair<const char*,const char*>>{
        {"silent","Normalization unavailable: the model is silent on the reference recording."},
        {"too-quiet","Normalization correction out of range (-60 to +60 dB)."},
        {"too-loud","Normalization correction out of range (-60 to +60 dB)."}}) {
        auto block=node(asset(manifest,name));block["parameters"]={{"nam.output.mode",1},{"nam.output.gain.db",-6.020599913279624}};
        load(e.h,Json::array({block}),++revision);ok(namplivi_mute(e.h,0));
        const double gain=Json::parse(std::ifstream(fromUtf8(block["model"]["path"].get<std::string>())))["weights"][0];
        const auto playsRaw=[&] {
            const double expected=1e-4*gain*.5,value=levelOf(render(e.h,alternating(Settled,1e-4f)));
            // The floor is for the silent model: what the blocker still holds of the chain before.
            check(std::abs(value-expected)<=expected*1e-6+1e-15,"the block plays Raw, its manual gain kept");
        };
        playsRaw();
        const bool silent=std::string(name)=="silent";
        auto block0=info(e.h)["nodes"][0];auto levels=block0["normalization"];
        check(levels["correctionDb"].is_null() && levels["loudnessDb"].is_null()==silent && levels["availability"]==(silent ? 2 : 3)
            && levels["reason"]==reason,"the plan is accepted and says why its block is not normalized");
        check(block0["requestedMode"]==1 && block0["targetGainDb"]==-6.020599913279624,"the mode asked for is kept, the gain applied is Raw's");
        for(int mode:{0,1}) {
            update[0]["parameters"]={{"nam.output.mode",mode},{"nam.output.gain.db",-6.020599913279624}};
            ok(parameters(e.h,update,revision));playsRaw();
            check(info(e.h)["nodes"][0]["normalization"]==levels,"an edit asking for either mode is accepted and says the same");
        }
    }
    for(const char* name:{"bad-string","bad-bool","bad-metadata","bad-input","bad-output"}) {
        const auto held=info(e.h);ok(namplivi_cancel(e.h,++revision));
        check(submit(e.h,Json::array({node(asset(manifest,name))}),revision)==NAMPLIVI_ERROR,"malformed level metadata refused even Raw");
        check(info(e.h)==held,"bad prepared metadata cannot replace publication");
    }
    auto bypass=node(Json());bypass["bypassed"]=true;bypass["parameters"]={{"nam.output.mode",1}};
    load(e.h,Json::array({bypass}),++revision);current=info(e.h)["nodes"][0];
    check(!current["active"].get<bool>() && current["modelSha256"].is_null() && current["normalization"]["availability"]==1
        && current["targetGainDb"]==0 && current["normalization"]["reason"].is_null(),"bypassed missing model retains requested mode without claiming normalization");
    update[0]["parameters"]={{"nam.output.mode",0}};ok(parameters(e.h,update,revision));
    check(info(e.h)["nodes"][0]["requestedMode"]==0,"Raw recovery when no model prepared");
    auto bias=node(asset(base,"bias"));bias["parameters"]={{"gain.db",-6.020599913279624},{"nam.output.gain.db",-6.020599913279624}};
    load(e.h,Json::array({bias}),++revision);ok(namplivi_mute(e.h,0));
    near(blockOutput(e.h,"one",.2f),.075f,"output gain follows biased NAM and is distinct from input gain");
    // Exercise output placement on a stereo parallel route, using distinct NAMs.
    auto left=node(asset(manifest,"half"),"left");left["parameters"]={{"nam.output.mode",1},{"nam.output.gain.db",-12}};
    auto right=node(asset(manifest,"double"),"right");right["parameters"]={{"nam.output.mode",1},{"nam.output.gain.db",6}};
    auto lane=[](const char* id,double pan,const Json& block) {return Json{{"id",id},{"kind",2},{"bypassed",false},
        {"parameters",{{"lane.pan",pan}}},{"children",Json::array({block})}};};
    auto split=Json{{"id","parallel"},{"kind",1},{"bypassed",false},{"children",Json::array({lane("A",-1,left),lane("B",1,right)})}};
    load(e.h,Json::array({split}),++revision);ok(namplivi_mute(e.h,0));
    const auto in=alternating(2048,.02f);std::vector<float> outLeft(2048),outRight(2048);render(e.h,alternating(Settled,.02f));
    ok(namplivi_process_stereo(e.h,in.data(),outLeft.data(),outRight.data(),2048));
    near(levelOf(outLeft),static_cast<float>(.01*linear(correction(.5)-12)),"parallel left normalization and manual gain");near(levelOf(outRight),static_cast<float>(.04*linear(correction(2)+6)),"parallel right distinct normalization");
    check(info(e.h)["nodes"].size()==2,"output metadata excludes lane and split containers");
    ok(namplivi_offline_schedule(e.h,1));
    load(e.h,Json::array({node(asset(manifest,"double"))}),++revision);
    snapshot=info(e.h);
    check(snapshot["structureRevision"]==revision && snapshot["appliedSequence"]==0 && poll(e.h).appliedRevision!=revision
        && corrects(snapshot["nodes"][0],2),"pending plan metadata does not claim old audio is already replaced");
    render(e.h,std::vector<float>(2048,.02f));ok(namplivi_collect(e.h));snapshot=info(e.h);
    check(poll(e.h).appliedRevision==revision && snapshot["publishedSequence"]==snapshot["appliedSequence"],"pending output metadata revision is eventually consumed");
    check(poll(e.h).rtAllocations==0 && poll(e.h).faults==0,"NAM output rendering without observed allocation or fault");
    ok(namplivi_stop(e.h));check(info(e.h)["nodes"].empty(),"stopped engine exposes no stale prepared levels");
}
int soundSettings(uint64_t h,const Json& settings) {
    const auto text=settings.dump();return namplivi_sound_settings(h,text.data(),static_cast<uint32_t>(text.size()));
}
void calibration() {
    std::cout<<"TEST the interface's maximum calibrates the input of the first models alone\n";
    std::ifstream file(repository()/"fixtures/levels/nam-output/manifest.json");const auto manifest=Json::parse(file);
    // Models that multiply by .5, the first declaring 12.3 dBu at its maximum, the other nothing.
    const auto calibrated=[&](const char* id) {return node(asset(manifest,"half"),id);};
    const auto unknown=node(asset(fixtures(),"half-scale"),"unknown");
    const auto blind=[&](const char* id) {return node(asset(fixtures(),"half-scale"),id);};
    Handle e;ok(namplivi_offline(e.h,48000,128));
    uint64_t revision=0;
    const auto play=[&](const Json& plan) {load(e.h,plan,++revision);ok(namplivi_mute(e.h,0));};
    // Long enough for the output's DC blocker to forget the chain before.
    const auto level=[&] {return levelOf(render(e.h,alternating(32768,.02f)));};
    const auto gains=[&] {
        Json result=Json::object();const auto said=info(e.h);
        for(const auto& one:said["nodes"])result[one["nodeId"].get<std::string>()]=one["inputCalibrationDb"];
        return result;
    };
    const auto is=[&](const Json& gain,double expected) {return gain.is_number() && std::abs(gain.get<double>()-expected)<1e-5;};

    play(Json::array({calibrated("amp")}));
    near(level(),.01f,"without the setting, no gain");check(gains()["amp"].is_null(),"nor any said");
    const auto loads=parameterPoll(e.h).modelLoads;
    ok(soundSettings(e.h,{{"inputMaximumDbu",18.3}}));
    near(level(),static_cast<float>(.01*linear(6)),"18.3 dBu less 12.3: 6 dB, on the chain that plays");
    // What the input's check reads: the interface's signal, before any calibration.
    NampliviLevels input{};ok(namplivi_levels(e.h,3,&input,sizeof(input)));level();
    ok(namplivi_levels(e.h,3,&input,sizeof(input)));near(static_cast<float>(input.inputPeak),.02f,"the input's level is the interface's");
    check(is(gains()["amp"],6),"as it is said");
    check(parameterPoll(e.h).modelLoads==loads,"no model loaded again");
    // The user's own gain adds up, and an edit keeps the calibration.
    ok(parameters(e.h,Json::array({Json{{"id","amp"},{"parameters",{{"gain.db",-6}}}}}),revision));
    near(level(),.01f,"the user's gain comes on top");
    // The block's direct sound is what enters it, before any gain.
    auto direct=calibrated("amp");direct["parameters"]={{"nam.mix.percent",0}};
    play(Json::array({direct}));check(is(gains()["amp"],6),"calibrated");near(level(),.02f,"at 0 % of the model, the input as it came");
    play(Json::array({unknown}));
    near(level(),.01f,"a model that declares no level gets no gain");check(gains()["unknown"].is_null(),"nor any said");

    // Two in a row, the second declaring nothing, so that the first gives it no real level: the
    // second hears the first, not the interface.
    play(Json::array({calibrated("pedal"),blind("amp")}));
    check(is(gains()["pedal"],6) && gains()["amp"].is_null(),"the first of two alone");
    near(level(),static_cast<float>(.005*linear(6)),"one gain in the chain");
    auto off=Json::array({calibrated("pedal"),calibrated("amp")});off[0]["bypassed"]=true;
    play(off);check(gains()["pedal"].is_null() && is(gains()["amp"],6),"a bypassed one is no first");
    // Each lane counts apart, and what follows the section hears a model.
    const auto lane=[](const char* id,const Json& blocks) {return Json{{"id",id},{"kind",2},{"bypassed",false},{"parameters",Json::object()},{"children",blocks}};};
    const auto split=[&](const Json& one,const Json& other) {return Json{{"id","split"},{"kind",1},{"bypassed",false},{"children",Json::array({lane("A",one),lane("B",other)})}};};
    play(Json::array({split(Json::array({calibrated("a1"),blind("a2")}),Json::array({calibrated("b")})),blind("after")}));
    check(is(gains()["a1"],6) && gains()["a2"].is_null() && is(gains()["b"],6) && gains()["after"].is_null(),"the first of each lane");
    play(Json::array({calibrated("before"),split(Json::array({blind("a1")}),Json::array())}));
    check(is(gains()["before"],6) && gains()["a1"].is_null(),"none after a model before the section");

    for(const Json& wrong:{Json{{"inputMaximumDbu",61}},Json{{"inputMaximumDbu","12"}},Json::array()})
        check(soundSettings(e.h,wrong)==NAMPLIVI_ERROR && is(gains()["before"],6),"a refused setting changes nothing");
    // Kept by the engine, whatever opens; a later version's key is left aside.
    ok(soundSettings(e.h,{{"inputMaximumDbu",6.3},{"later",2}}));ok(namplivi_offline(e.h,48000,128));
    play(Json::array({calibrated("amp")}));near(level(),static_cast<float>(.01*linear(-6)),"a quieter interface lowers");
    ok(soundSettings(e.h,Json::object()));near(level(),.01f,"unset, no gain again");
    check(poll(e.h).rtAllocations==0 && poll(e.h).faults==0,"no allocation, no fault");
    std::cout<<"PASS the input's calibration\n";
}
// A block nobody hears counts for no other one, and starts to count without a load nor a click.
template<class Calibrated,class Unknown> void heard(const Calibrated& calibrated,const Unknown& unknown) {
    const auto lane=[](const char* id,const Json& blocks) {return Json{{"id",id},{"kind",2},{"bypassed",false},{"parameters",Json::object()},{"children",blocks}};};
    const auto split=[&](const Json& one,const Json& other) {return Json{{"id","split"},{"kind",1},{"bypassed",false},{"children",Json::array({lane("A",one),lane("B",other)})}};};
    Handle e;ok(namplivi_offline(e.h,48000,128));
    const std::string settings=R"({"inputMaximumDbu":10})";ok(namplivi_sound_settings(e.h,settings.data(),static_cast<uint32_t>(settings.size())));
    uint64_t revision=0;
    const auto given=[&](const char* id,const char* what) {
        const auto said=info(e.h);
        for(const auto& one:said["nodes"])if(one["nodeId"]==id)return !one[what].is_null();
        throw std::runtime_error("no such block");
    };
    // The whole chain's settings, those of `changed` on top.
    const auto set=[&](const std::vector<std::string>& ids,const Json& changed) {
        auto all=Json::array();
        for(const auto& id:ids) {
            auto values=changed.value(id,Json::object());
            if(id[0]>='a' && id[0]<='z' && id!="split")values["nam.output.mode"]=1;
            all.push_back({{"id",id},{"parameters",values}});
        }
        const auto loads=parameterPoll(e.h).modelLoads;
        const auto before=std::abs(render(e.h,alternating(4096,.001f)).back());
        ok(parameters(e.h,all,revision));
        const auto out=render(e.h,alternating(4096,.001f));
        // Each side of the test signal glides from the former level to the new one over ramps of 240
        // frames, at most twice as loud on the way, since a mix halfway plays both its sounds whole: no
        // burst, and no frame takes more than a small part of the way.
        const double after=std::abs(out.back()),loudest=2*std::max<double>(before,after);double last=before;
        for(const auto value:out) {
            const double size=std::abs(value);
            check(size<=loudest && std::abs(size-last)<=loudest*.05,"no click");last=size;
        }
        check(parameterPoll(e.h).modelLoads==loads,"no model loaded again");
    };
    const auto play=[&](const Json& plan) {load(e.h,plan,++revision);ok(namplivi_mute(e.h,0));};

    play(Json::array({calibrated("pedal"),calibrated("amp"),calibrated("last")}));
    const std::vector<std::string> series{"pedal","amp","last"};
    check(given("pedal","transmittedDb") && given("amp","transmittedDb"),"each gives the next one its real level");
    set(series,{{"last",{{"nam.mix.percent",0}}}});
    check(given("pedal","transmittedDb") && !given("amp","transmittedDb"),"before one whose mix is at 0 %, it is the last");
    set(series,Json::object());
    check(given("amp","transmittedDb"),"heard again, it counts again");
    set(series,{{"pedal",{{"nam.mix.percent",0}}}});
    check(!given("pedal","transmittedDb") && given("amp","inputCalibrationDb") && given("amp","transmittedDb"),"after one whose mix is at 0 %, it is the first");
    set(series,Json::object());
    check(given("pedal","transmittedDb"),"heard again, it counts again");

    const std::vector<std::string> section{"pedal","split","A","a","B","b","amp"};
    play(Json::array({calibrated("pedal"),split(Json::array({calibrated("a")}),Json::array({unknown("b")})),calibrated("amp")}));
    check(!given("pedal","transmittedDb") && !given("a","transmittedDb"),"the unknown lane is heard");
    for(const auto& silent:{Json{{"B",{{"lane.mute",1}}}},Json{{"A",{{"lane.solo",1}}}}}) {
        set(section,silent);
        check(given("pedal","transmittedDb") && given("a","transmittedDb") && given("amp","inputCalibrationDb"),"a lane muted, or silenced by another's solo, counts no more");
        set(section,Json::object());
        check(!given("pedal","transmittedDb") && !given("a","transmittedDb"),"heard again, its lane counts again");
    }
    set(section,{{"A",{{"lane.mute",1}}},{"B",{{"lane.mute",1}}}});
    check(!given("pedal","transmittedDb"),"before silent lanes alone, it is the last");
    check(poll(e.h).rtAllocations==0 && poll(e.h).faults==0,"no allocation, no fault");
}
void transmission() {
    std::cout<<"TEST a calibrated pedal, Raw or Normalized, gives the amplifier after it its real level, whatever the interface\n";
    std::ifstream file(repository()/"fixtures/levels/nam-output/manifest.json");const auto manifest=Json::parse(file);
    // Models that multiply by .5, the first declaring 12.3 dBu at the maximum of its input and -2.5 at that
    // of its output, the other nothing.
    const auto block=[](Json model,const char* id,int normalized) {
        auto one=node(std::move(model),id);one["parameters"]={{"nam.output.mode",normalized}};return one;
    };
    const auto calibrated=[&](const char* id,int normalized=1) {return block(asset(manifest,"half"),id,normalized);};
    const auto unknown=[&](const char* id) {return block(asset(fixtures(),"half-scale"),id,1);};
    Handle e;ok(namplivi_offline(e.h,48000,128));
    uint64_t revision=0;
    const auto play=[&](const Json& plan) {load(e.h,plan,++revision);ok(namplivi_mute(e.h,0));};
    const auto set=[&](const Json& settings) {
        const auto text=settings.dump();ok(namplivi_sound_settings(e.h,text.data(),static_cast<uint32_t>(text.size())));
    };
    // Low enough for two corrections of 24.5 dB to stay under the final clipping.
    const auto level=[&] {return levelOf(render(e.h,alternating(32768,.001f)));};
    const auto of=[&](const char* id,const char* what) {
        const auto said=info(e.h);
        for(const auto& one:said["nodes"])if(one["nodeId"]==id)return one[what];
        throw std::runtime_error("no such block");
    };
    const auto is=[&](const Json& gain,double expected) {return gain.is_number() && std::abs(gain.get<double>()-expected)<1e-4;};
    // The amplifier's own normalization, and that of a pedal no calibration touches.
    const double normalized=correction(.5);

    const auto chain=Json::array({calibrated("pedal"),calibrated("amp")});
    play(chain);
    near(level(),static_cast<float>(.00025*linear(2*normalized)),"without the setting, each is normalized");
    for(const double maximum:{18.3,10.0}) {
        set({{"inputMaximumDbu",maximum}});
        const double first=maximum-static_cast<double>(12.3f),given=-2.5-maximum;
        check(is(of("pedal","transmittedDb"),given) && is(of("pedal","targetGainDb"),given),"the level the pedal declares less the interface's");
        check(of("amp","transmittedDb").is_null() && is(of("amp","targetGainDb"),normalized),"the last one stays normalized");
        check(is(of("amp","inputCalibrationDb"),first),"the amplifier's input is calibrated from it");
        // -2.5 dBu into 12.3: the same 14.8 dB whatever the interface's maximum.
        near(level(),static_cast<float>(.00025*linear(first-2.5-static_cast<double>(12.3f)+normalized)),"what the amplifier hears is the pedal's real level");
    }
    const auto loads=parameterPoll(e.h).modelLoads;
    // Set to Raw while it plays, the pedal still gives the amplifier its real level: the same sound.
    const float real=static_cast<float>(.00025*linear(10-static_cast<double>(12.3f)-2.5-static_cast<double>(12.3f)+normalized));
    ok(parameters(e.h,Json::array({Json{{"id","pedal"},{"parameters",{{"nam.output.mode",0}}}},Json{{"id","amp"},{"parameters",{{"nam.output.mode",1}}}}}),revision));
    check(is(of("pedal","transmittedDb"),-12.5) && is(of("pedal","targetGainDb"),-12.5) && of("pedal","requestedMode")==0
        && is(of("amp","inputCalibrationDb"),-2.3),"a pedal set to Raw");
    near(level(),real,"Raw gives the same level as Normalized");
    check(parameterPoll(e.h).modelLoads==loads,"no model loaded again");
    play(Json::array({calibrated("pedal",0),calibrated("amp")}));
    near(level(),real,"the same, published");
    // The last one keeps its own mode.
    play(Json::array({calibrated("pedal",0),calibrated("amp",0)}));
    check(of("amp","transmittedDb").is_null() && of("amp","targetGainDb")==0,"the last one stays Raw");
    // Without a level on either side, the Raw pedal plays at the level of its recording.
    const auto raw=[&](const char* id) {return of(id,"transmittedDb").is_null() && of(id,"targetGainDb")==0;};
    auto quiet=unknown("pedal");quiet["parameters"]["nam.output.mode"]=0;
    play(Json::array({quiet,calibrated("amp")}));
    check(raw("pedal") && of("amp","inputCalibrationDb").is_null(),"a Raw pedal that declares nothing");
    play(Json::array({calibrated("pedal",0),unknown("amp")}));
    check(raw("pedal"),"a Raw pedal before an amplifier that declares no input level");
    near(level(),static_cast<float>(.00025*linear(10-static_cast<double>(12.3f)+normalized)),"Raw as before");

    // Another block between the two, then a bypassed one; the pedal's own output gain comes on top.
    auto gain=node(nullptr,"boost");gain["processor"]=1;gain["parameters"]={{"gain.db",6.0}};
    auto off=calibrated("off");off["bypassed"]=true;
    auto louder=calibrated("pedal");louder["parameters"]["nam.output.gain.db"]=3;
    play(Json::array({louder,gain,off,calibrated("amp")}));
    check(is(of("pedal","transmittedDb"),-12.5) && is(of("pedal","targetGainDb"),-9.5) && of("off","transmittedDb").is_null() && is(of("amp","inputCalibrationDb"),-2.3),"to the next one that plays");
    auto last=Json::array({calibrated("pedal"),off});play(last);
    check(of("pedal","transmittedDb").is_null() && is(of("pedal","targetGainDb"),normalized),"before a bypassed one alone, it is the last");

    // A model without a declared level keeps its normalization, and what follows it no calibration.
    play(Json::array({unknown("pedal"),calibrated("amp")}));
    check(of("pedal","transmittedDb").is_null() && is(of("pedal","targetGainDb"),normalized) && of("amp","inputCalibrationDb").is_null(),"a pedal that declares nothing");

    // Into a section: the first block of each lane; out of it: every lane's last one.
    const auto lane=[](const char* id,const Json& blocks) {return Json{{"id",id},{"kind",2},{"bypassed",false},{"parameters",Json::object()},{"children",blocks}};};
    const auto split=[&](const Json& one,const Json& other) {return Json{{"id","split"},{"kind",1},{"bypassed",false},{"children",Json::array({lane("A",one),lane("B",other)})}};};
    play(Json::array({calibrated("pedal"),split(Json::array({calibrated("a")}),Json::array({calibrated("b")}))}));
    check(is(of("pedal","transmittedDb"),-12.5) && is(of("a","inputCalibrationDb"),-2.3) && is(of("b","inputCalibrationDb"),-2.3)
        && of("a","transmittedDb").is_null() && of("b","transmittedDb").is_null(),"into each lane, whose last ones stay normalized");
    play(Json::array({split(Json::array({calibrated("a")}),Json::array({calibrated("b")})),calibrated("amp")}));
    check(is(of("a","transmittedDb"),-12.5) && is(of("b","transmittedDb"),-12.5) && is(of("amp","inputCalibrationDb"),-2.3),"out of each lane");
    play(Json::array({split(Json::array({calibrated("a")}),Json::array({unknown("b")})),calibrated("amp")}));
    const auto normal=[&](const char* id) {return of(id,"transmittedDb").is_null() && is(of(id,"targetGainDb"),normalized);};
    check(normal("a") && normal("b") && of("amp","inputCalibrationDb").is_null(),"a lane without a real level leaves every lane normalized");

    // An amplifier that does not say what level it expects would take a real one for any other.
    play(Json::array({calibrated("pedal"),unknown("amp")}));
    check(normal("pedal") && normal("amp"),"before a model that declares no input level, the pedal stays normalized");
    play(Json::array({calibrated("pedal"),split(Json::array({calibrated("a")}),Json::array({unknown("b")}))}));
    check(normal("pedal") && of("a","inputCalibrationDb").is_null(),"nor into two lanes of which one declares nothing");
    // The amplifier hears a, which plays into the unknown model too, and c, which plays into the amplifier alone.
    const auto second=Json{{"id","second"},{"kind",1},{"bypassed",false},{"children",Json::array({lane("C",Json::array({unknown("b")})),lane("D",Json::array())})}};
    play(Json::array({split(Json::array({calibrated("a")}),Json::array({calibrated("c")})),second,calibrated("amp")}));
    check(normal("a") && normal("c") && of("amp","inputCalibrationDb").is_null(),"what one feeder gives up, those beside it give up");

    heard(calibrated,unknown);

    play(chain);set(Json::object());
    near(level(),static_cast<float>(.00025*linear(2*normalized)),"unset, each is normalized again");
    play(Json::array({calibrated("pedal",0),calibrated("amp")}));
    check(raw("pedal"),"unset, a Raw pedal gives nothing");
    near(level(),static_cast<float>(.00025*linear(normalized)),"unset, a Raw pedal plays at the level of its recording");
    check(poll(e.h).rtAllocations==0 && poll(e.h).faults==0,"no allocation, no fault");
    std::cout<<"PASS the level between two models\n";
}
}
void namOutputTests(const Json& manifest) {namoutputtest::stage();namoutputtest::native(manifest);namoutputtest::calibration();namoutputtest::transmission();}
