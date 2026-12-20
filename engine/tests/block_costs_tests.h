// Included by the native harness: what namplivi_block_costs says each block takes of the time.
Json blockCosts(uint64_t h) {
    uint32_t needed=0;check(namplivi_block_costs(h,nullptr,0,&needed)==NAMPLIVI_BUFFER,"the size asked for");
    std::string text(needed+256,'\0');ok(namplivi_block_costs(h,text.data(),static_cast<uint32_t>(text.size()),&needed));
    text.resize(needed-1);return Json::parse(text);
}
double costOf(const Json& costs,const std::string& id) {
    for(const auto& block:costs)if(block["id"]==id)return block["share"].get<double>();
    throw std::runtime_error("no cost for "+id);
}
std::vector<float> costTone(size_t frames) {
    std::vector<float> tone(frames);
    for(size_t i=0;i<frames;++i)tone[i]=static_cast<float>(.1*std::sin(.0288*double(i)));
    return tone;
}
// A NAM block that plays a response of four seconds, the one thing in these tests that takes long: the
// fixtures' models are too small to cost more than a gain.
Json longResponse(const Json& manifest,const std::string& id) {
    const auto folder=std::filesystem::temp_directory_path()/"namplivi-block-costs";std::filesystem::create_directories(folder);
    const uint32_t frames=4*48000;const auto bytes=irtest::sounding(24,2,48000,frames);const auto path=folder/"long.wav";
    std::ofstream(path,std::ios::binary).write(reinterpret_cast<const char*>(bytes.data()),static_cast<std::streamsize>(bytes.size()));
    auto block=node(asset(manifest,"half-scale"),id);block["parameters"]={{"nam.ir.enabled",1}};
    block["impulseResponse"]={{"path",utf8(path)},{"sha256",irtest::sha256(bytes)},{"sampleRate",48000},{"channels",2},{"frames",frames},{"cabinet",false}};
    return block;
}
void eachBlockHasItsCost(const Json& manifest) {
    std::cout<<"TEST each block of the chain that plays has its own cost, its response included, and their sum is within the callbacks' load\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));
    check(blockCosts(e.h)==Json::array(),"nothing without a plan");
    auto off=longResponse(manifest,"off");off["bypassed"]=true;
    const auto chain=Json::array({node(asset(manifest,"half-scale"),"without"),equalizertest::block(Json::object()),longResponse(manifest,"with"),off,
        aParallel(Json::array({aLane("lane",Json::array({longResponse(manifest,"beside")})),aLane("empty",Json::array())}))});
    load(e.h,chain,720);ok(namplivi_mute(e.h,0));
    render(e.h,costTone(48000),{128});
    const auto costs=blockCosts(e.h);const auto l=levels(e.h);
    const double load=l.busySeconds/l.playedSeconds;
    double sum=0;std::vector<std::string> ids;
    for(const auto& block:costs) {ids.push_back(block["id"]);sum+=block["share"].get<double>();}
    std::cout<<"COSTS "<<costs.dump()<<" sum="<<sum<<" load="<<load<<"\n";
    check(ids==std::vector<std::string>{"without","eq","with","off","beside"},"the blocks, in order, without the section nor its lanes");
    check(costOf(costs,"off")==0,"a bypassed block costs nothing");
    check(costOf(costs,"eq")<costOf(costs,"with"),"a flat equaliser has its line too, and costs next to nothing");
    check(costOf(costs,"without")>0 && costOf(costs,"with")>2*costOf(costs,"without") && costOf(costs,"beside")>2*costOf(costs,"without"),
        "the same model costs more with a response");
    // Over the first second the costs are the mean since the plan came, as the load is.
    check(sum<=load*1.0001 && sum>load/2,"together, most of the load and never more");
    check(poll(e.h).faults==0 && poll(e.h).rtAllocations==0,"nothing allocated on the audio thread");
}
void theCostsAreThoseOfTheChainThatPlays(const Json& manifest) {
    std::cout<<"TEST the costs follow the chain that plays, not the one that waits\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));ok(namplivi_offline_schedule(e.h,1));
    load(e.h,Json::array({aGain("first")}),740);ok(namplivi_mute(e.h,0));
    render(e.h,costTone(4800));
    check(costOf(blockCosts(e.h),"first")>0,"the chain that plays");
    load(e.h,Json::array({aGain("second"),node(asset(manifest,"fir"),"third")}),741);
    auto costs=blockCosts(e.h);
    check(costs.size()==1 && costs[0]["id"]=="first","the new chain given, the former still plays");
    render(e.h,costTone(4800));
    costs=blockCosts(e.h);
    check(costs.size()==2 && costOf(costs,"second")>0 && costOf(costs,"third")>0,"then the new one's");
    ok(namplivi_stop(e.h));
    check(blockCosts(e.h)==Json::array(),"nothing once stopped");
}
void blockCostsTests(const Json& manifest) {
    Handle e;check(namplivi_block_costs(e.h,nullptr,0,nullptr)==NAMPLIVI_ERROR,"null size");
    eachBlockHasItsCost(manifest);theCostsAreThoseOfTheChainThatPlays(manifest);
}
