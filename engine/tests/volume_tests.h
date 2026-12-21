// The chain's volume, its plan's own, over all its blocks: after the filter against a constant
// offset and before the final ceiling. A plan or a set of values that says nothing of it is heard
// as it was before there was one.
namespace volumetest {
Json at(const Json& volume,const Json& nodes) { return {{"volumeDb",volume},{"nodes",nodes}}; }
Json gain(double db) {
    auto block=node(nullptr,"gain");block["processor"]=1;block["parameters"]={{"gain.db",db}};
    return Json::array({block});
}
// A sine of whole periods over a second.
std::vector<float> sine(size_t frames,double level) {
    std::vector<float> out(frames);
    for(size_t i=0;i<frames;++i)out[i]=static_cast<float>(level*std::sin(2*3.14159265358979323846*1000*double(i)/48000));
    return out;
}
void setsTheLevel() {
    std::cout<<"TEST the chain's volume sets the output's level, from its plan then from its values\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));
    const auto level=[&](const Json& plan,uint64_t revision) {
        load(e.h,plan,revision);ok(namplivi_mute(e.h,0));return levelOf(render(e.h,alternating(4096,.2f,true)));
    };
    near(level(Json::array(),1),.2f,"a plan without a volume");
    near(level({{"nodes",Json::array()}},2),.2f,"a plan that names none");
    near(level(at(0,Json::array()),3),.2f,"0 dB");
    near(level(at(-20,Json::array()),4),.02f,"-20 dB, with no block");
    near(level(at(6.020599913279624,gain(-20)),5),.04f,"6 dB over a block at -20 dB");
    const auto built=parameterPoll(e.h);
    ok(parameters(e.h,at(-6.020599913279624,Json::array({gainParameter("gain",-20)})),5));
    near(levelOf(render(e.h,alternating(2048,.2f))),.01f,"-6 dB from the values");
    ok(parameters(e.h,Json::array({gainParameter("gain",0)}),5));
    near(levelOf(render(e.h,alternating(2048,.2f))),.1f,"values that say nothing of the volume leave it");
    check(parameterPoll(e.h).planBuilds==built.planBuilds,"no plan is built again");
    for(const Json& refused:{Json(-60.1),Json(24.1),Json("0"),Json(nullptr)}) {
        ok(namplivi_cancel(e.h,6));check(submit(e.h,at(refused,Json::array()),6)==NAMPLIVI_ERROR,"a volume out of its bounds is refused in a plan");
        ok(namplivi_cancel(e.h,5));
        check(parameters(e.h,at(refused,Json::array({gainParameter("gain",0)})),5)==NAMPLIVI_ERROR,"and among the values");
    }
    check(parameters(e.h,{{"volumeDb",0}},5)==NAMPLIVI_ERROR,"values without their nodes are refused");
    ok(namplivi_mute(e.h,0)); // A plan refused silences the output.
    near(levelOf(render(e.h,alternating(2048,.2f))),.1f,"what is refused changes nothing");
    check(poll(e.h).rtAllocations==0 && poll(e.h).faults==0,"no fault, no allocation");
}
void movesWithoutAStep() {
    std::cout<<"TEST a change of volume is a ramp, from its values as from a new plan\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,at(0,gain(0)),1);ok(namplivi_mute(e.h,0));
    render(e.h,alternating(4096,.2f,true));
    ok(parameters(e.h,at(-60,Json::array({gainParameter("gain",0)})),1));
    const auto down=levels(render(e.h,alternating(1024,.2f)));
    for(size_t i=1;i<down.size();++i)check(down[i]<=down[i-1]+1e-6f && down[i-1]-down[i]<.00084f,"240 steps down, no more");
    near(down.back(),.0002f,"-60 dB reached");
    // Scheduled, as a device has it: the plan that plays gives way to the next.
    Handle s;ok(namplivi_offline(s.h,48000,128));ok(namplivi_offline_schedule(s.h,1));
    load(s.h,at(0,gain(0)),1);ok(namplivi_mute(s.h,0));render(s.h,alternating(4096,.2f,true));
    auto next=gain(0);next.push_back(node(nullptr,"second"));next[1]["processor"]=1;
    load(s.h,at(-6.020599913279624,next),2);
    const auto over=levels(render(s.h,alternating(4096,.2f)));
    for(size_t i=1;i<over.size();++i)check(std::abs(over[i-1]-over[i])<.00084f,"no step between the two plans");
    near(over.back(),.1f,"the new plan's volume");
}
void loweredEndsTheClipping() {
    std::cout<<"TEST lowering the volume ends the clipping of the output: the sound comes out whole\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,at(0,gain(12)),1);ok(namplivi_mute(e.h,0));
    render(e.h,sine(48000,.5));
    const auto hot=levels(e.h);
    check(hot.outputClipped>1000,"half the maximum, 12 dB up, is clipped");
    ok(parameters(e.h,at(-12,Json::array({gainParameter("gain",12)})),1));render(e.h,sine(4800,.5));
    const auto settled=levels(e.h).outputClipped;
    const auto out=render(e.h,sine(48000,.5));
    check(levels(e.h).outputClipped==settled,"nothing is clipped any more");
    float highest=0;for(const float sample:out)highest=std::max(highest,std::abs(sample));
    check(std::abs(highest-.5f)<1e-3f,"the sine is whole, at its own level");
}
void leavesTheTunerAlone() {
    std::cout<<"TEST the volume does not act on the tuner's tone nor on the dry guitar it lets through\n";
    const auto heard=[](double volume,tunertest::Under under) {
        Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,at(volume,Json::array()),1);ok(namplivi_mute(e.h,0));
        auto on=tunertest::settings(true,under);on.toneDb=tunertest::LoudToneDb;ok(namplivi_tuner(e.h,&on,sizeof(on)));
        const double sharp=110*std::pow(2.0,12/1200.0);
        tunertest::playUntilLocked(e.h,sharp,std::chrono::seconds(5));
        check(tunertest::reading(e.h).locked,"a note is heard");
        return tunertest::peak(render(e.h,tunertest::string(sharp,0,48000)),24000);
    };
    const float alone=heard(0,tunertest::Nothing),lowered=heard(-60,tunertest::Nothing);
    const float dry=heard(0,tunertest::DryInput),dryLowered=heard(-60,tunertest::DryInput);
    std::cout<<"VOLUME tone="<<alone<<" lowered="<<lowered<<" dry="<<dry<<" lowered="<<dryLowered<<"\n";
    check(std::abs(alone-.125f)<.01f && std::abs(lowered-alone)<1e-3f,"the tone keeps its level");
    check(dry>.2f && std::abs(dryLowered-dry)<.02f,"the dry guitar too");
    check(std::abs(heard(-60,tunertest::Chain)-.125f)<.01f,"the chain under the tone has its volume");
}
void standsBesideTheCalibration() {
    std::cout<<"TEST the machine's calibration and the chain's volume add up, each kept when the other changes\n";
    std::ifstream file(repository()/"fixtures/levels/nam-output/manifest.json");const auto manifest=Json::parse(file);
    // It multiplies by .5 and declares 12.3 dBu at its maximum.
    const auto plan=Json::array({node(asset(manifest,"half"),"amp")});
    Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,at(-20,plan),1);ok(namplivi_mute(e.h,0));
    const auto level=[&] {return levelOf(render(e.h,alternating(32768,.02f,true)));};
    near(level(),.001f,"the volume alone");
    ok(namoutputtest::soundSettings(e.h,{{"inputMaximumDbu",18.3}}));
    const float calibrated=static_cast<float>(.001*std::pow(10.,6/20.));
    near(level(),calibrated,"calibrated by 6 dB, the volume kept");
    ok(parameters(e.h,at(0,Json::array({Json{{"id","amp"},{"parameters",Json::object()}}})),1));
    near(level(),10*calibrated,"the volume back at 0 dB, the calibration kept");
}
void raisesTheTail() {
    std::cout<<"TEST the volume counts in the tail announced to a host\n";
    const auto announced=[](double volume) {
        tailtest::Host host(at(volume,Json::array({tailtest::delay({{"delay.feedback.percent",80}})})));
        return host.announced();
    };
    const double normal=announced(0),raised=announced(24),lowered=announced(-60);
    std::cout<<"VOLUME tail="<<normal<<" raised="<<raised<<" lowered="<<lowered<<"\n";
    check(raised>normal && lowered<normal,"a louder chain is heard for longer");
}
}
void volumeTests() {
    volumetest::setsTheLevel();volumetest::movesWithoutAStep();volumetest::loweredEndsTheClipping();
    volumetest::leavesTheTunerAlone();volumetest::standsBesideTheCalibration();volumetest::raisesTheTail();
}
