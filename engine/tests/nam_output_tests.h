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
}
void namOutputTests(const Json& manifest) {namoutputtest::stage();namoutputtest::native(manifest);}
