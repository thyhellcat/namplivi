// Included by the native harness: what namplivi_levels gives of the sound between two looks.
NampliviLevels levels(uint64_t h,uint32_t reader=0) {
    NampliviLevels value{};ok(namplivi_levels(h,reader,&value,sizeof(value)));return value;
}
// A block of gain alone, at 12 dB, sounding.
void loudGain(uint64_t h,uint64_t revision) {
    auto gain=node(nullptr,"gain");gain["processor"]=1;gain["parameters"]={{"gain.db",12.0}};
    load(h,Json::array({gain}),revision);ok(namplivi_mute(h,0));
}
// `frames` at `level`, its sign changing every `half` frames: a signal with no constant part.
std::vector<float> square(size_t frames,float level,size_t half=1) {
    std::vector<float> out(frames);
    for(size_t i=0;i<frames;++i)out[i]=(i/half)%2 ? -level : level;
    return out;
}
void clippingIsCounted() {
    std::cout<<"TEST the input's and the output's clipped frames are counted, and their peaks held for each reader\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));loudGain(e.h,700);
    render(e.h,square(4096,.1f));
    auto quiet=levels(e.h);levels(e.h,1);
    check(quiet.inputClipped==0 && quiet.outputClipped==0,"nothing clipped under the maximum");
    // 12 dB is a factor of 3.98: .25 comes out at .995, over the ceiling, and goes in well under the maximum.
    // The gain has long settled; 100 frames, then a block of the adapter to bring them out.
    auto burst=square(100,.25f);burst.resize(1024);
    render(e.h,burst,{97,31,128});
    auto hot=levels(e.h);
    check(hot.inputClipped==0 && hot.outputClipped==100,"each frame the final clipping cut counts once, on two channels");
    near(hot.inputPeak,.25f,"the input's peak, held over the callbacks since");
    // The output's filter against a constant offset settles over the burst's first frames: 0.03 % of it.
    check(std::abs(hot.outputPeak-.25*std::pow(10.,12/20.))<1e-3,"the output's peak before its clipping");
    render(e.h,std::vector<float>(1024,0.f));
    auto after=levels(e.h);
    check(after.outputClipped==100 && after.outputPeak<1e-3 && after.inputPeak==0,"the count stays, the peaks start again");
    auto other=levels(e.h,1);
    check(other.outputClipped==100 && other.outputPeak==hot.outputPeak && other.inputPeak==hot.inputPeak,"a peak one reader took is still there for another");
    // The maximum of a 16-bit converter, on either side, then one step under it.
    std::vector<float> input(512,0.f);input[10]=32767.f/32768;input[11]=-1.f;input[12]=32766.f/32768;
    render(e.h,input);
    check(levels(e.h).inputClipped==2,"the input at the converter's maximum is counted, and not one step under it");
    ok(namplivi_mute(e.h,1));render(e.h,burst);
    check(levels(e.h).outputClipped>100,"muted, the chain's clipping still counts");
    const auto counted=levels(e.h).outputClipped;
    ok(namplivi_offline(e.h,44100,128));
    check(levels(e.h).outputClipped==counted,"the counts outlive another configuration");
    loudGain(e.h,701);render(e.h,square(4410,1.f,50));
    auto resampled=levels(e.h);
    check(resampled.inputClipped==2+4410,"counted through the resampling boundary too");
    check(resampled.outputClipped>counted+3500,"the output's too");
}
void overrunsAreHeld(const Json& manifest) {
    std::cout<<"TEST an overrun is counted and its load held until it is read\n";
    Handle e;ok(namplivi_offline(e.h,48000,256));
    auto chain=Json::array();
    for(int i=0;i<16;++i)chain.push_back(node(asset(manifest,"fir"),("nam"+std::to_string(i)).c_str()));
    load(e.h,chain,710);ok(namplivi_mute(e.h,0));
    // One frame at a time: the callback that fills the adapter's block computes 256 frames in the
    // time of one, 20.8 microseconds.
    render(e.h,std::vector<float>(48000,.1f),{1});
    const auto t=poll(e.h);const auto l=levels(e.h);
    std::cout<<"OVERRUN overloads="<<t.overloads<<" loadPeak="<<l.loadPeak<<" mean="<<l.busySeconds/l.playedSeconds<<"\n";
    check(t.overloads>=100 && l.loadPeak>1,"an overrun for most of the 187 blocks, and the load that made them");
    check(l.loadPeak==t.cpuMax,"the largest load since the start, on the first look");
    check(std::abs(l.playedSeconds-1)<1e-6 && l.busySeconds>0,"the sound played, and the time it took");
    check(levels(e.h).loadPeak==0,"read: the next peak starts again");
    check(t.rtAllocations==0 && t.faults==0,"nothing allocated on the audio thread");
}
// One thread plays while two read: no peak is lost to the other, nor to a race with the writer.
void readersDoNotTakeEachOthersPeaks() {
    std::cout<<"TEST two readers at once each see the one loud frame of each round\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));
    for(int round=0;round<200;++round) {
        std::atomic<bool> done=false;std::array<double,2> seen{};
        auto look=[&](uint32_t reader) {
            bool last=false;
            for(;;) {last=done.load();seen[reader]=std::max(seen[reader],levels(e.h,reader).inputPeak);if(last)break;}
        };
        std::thread a(look,0),b(look,1);
        std::vector<float> input(2048,.1f);input[1000]=.5f+round*.001f;
        render(e.h,input,{64});done=true;a.join();b.join();
        near(static_cast<float>(seen[0]),input[1000],"the first reader saw it");near(static_cast<float>(seen[1]),input[1000],"the second too");
    }
}
NampliviLaneLevel laneLevel(uint64_t h,const std::string& id) {
    NampliviLaneLevel value{};ok(namplivi_lane_level(h,id.data(),static_cast<uint32_t>(id.size()),&value,sizeof(value)));return value;
}
// A sine at 997 Hz, the frequency BS.1770 gives its reference at: on one channel at full scale it
// reads -3.01, so on two it reads its peak in decibels.
void aLaneHasItsLevelBeforeItsVolume() {
    std::cout<<"TEST a lane's level is the loudness of its blocks, before its volume, its pan and its mute\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));
    auto twelveUnder=aGain("under"),again=aGain("again");
    for(auto* gain:{&twelveUnder,&again})(*gain)["parameters"]={{"gain.db",-12.0}};
    const auto board=[&](bool sectionBypassed) {
        auto section=aParallel(Json::array({
            aLane("plain",Json::array()),
            aLane("quiet",Json::array({twelveUnder}),{{"gain.db",-30.0},{"lane.pan",1.0}}),
            aLane("muted",Json::array({again}),{{"lane.mute",1.0}})}));
        section["bypassed"]=sectionBypassed;return Json::array({section});
    };
    load(e.h,board(false),720);ok(namplivi_mute(e.h,0));
    check(laneLevel(e.h,"plain").frames==0,"nothing played yet");
    std::vector<float> sine(48000);
    for(size_t i=0;i<sine.size();++i)sine[i]=static_cast<float>(.1*std::sin(2*3.14159265358979323846*997*static_cast<double>(i)/48000));
    render(e.h,sine);
    // From a second on, past the first strokes of the filters.
    std::map<std::string,NampliviLaneLevel> before;
    for(const char* id:{"plain","quiet","muted"})before[id]=laneLevel(e.h,id);
    render(e.h,sine);
    for(const auto& [id,expected]:{std::pair{"plain",-20.},std::pair{"quiet",-32.},std::pair{"muted",-32.}}) {
        const auto now=laneLevel(e.h,id);
        check(now.frames-before[id].frames==48000,"every frame counts once");
        const double loudness=-.691+10*std::log10((now.energy-before[id].energy)/static_cast<double>(now.frames-before[id].frames));
        std::cout<<"LANE "<<id<<" "<<loudness<<"\n";
        check(std::abs(loudness-expected)<.02,"the loudness of what its blocks give");
    }
    check(poll(e.h).rtAllocations==0,"nothing allocated on the audio thread");
    NampliviLaneLevel value{};
    for(const char* id:{"parallel","under","nowhere"})
        check(namplivi_lane_level(e.h,id,static_cast<uint32_t>(std::strlen(id)),&value,sizeof(value))==NAMPLIVI_ERROR,"only a lane has a level");
    load(e.h,board(true),721);render(e.h,sine);
    check(laneLevel(e.h,"plain").frames==0 && laneLevel(e.h,"plain").energy==0,"a new plan counts from nothing, a section bypassed plays no lane");
}
// The host is behind the plugin: what goes over the ceiling reaches it whole, still counted, with the
// tuner on as without it.
void aHostedChainIsCountedNotCut() {
    std::cout<<"TEST hosted, a chain over the ceiling is counted and comes out whole, the tuner on or not\n";
    const auto input=square(4096,.5f);
    for(const bool tuned:{false,true}) {
        Handle e;ok(namplivi_host_prepare(e.h,48000,128));NampliviHostAudio* audio=nullptr;ok(namplivi_host_audio(e.h,&audio));
        loudGain(e.h,730);
        if(tuned) {
            const auto over=tunertest::settings(true,tunertest::Chain);
            ok(namplivi_tuner(e.h,&over,sizeof(over)));
        }
        std::vector<float> left(input.size()),right(input.size());
        for(int i=0;i<2;++i)namplivi_host_render(audio,input.data(),nullptr,left.data(),right.data(),static_cast<uint32_t>(input.size()));
        const double whole=.5*std::pow(10.,12/20.);
        check(std::abs(std::abs(left.back())-whole)<.01 && std::abs(std::abs(right.back())-whole)<.01,"6.5 dB over the ceiling, whole on both sides");
        const auto now=levels(e.h);
        check(now.outputClipped>4096 && std::abs(now.outputPeak-whole)<.01,"counted, and its peak told");
        check(poll(e.h).faults==0,"no fault");
    }
}
void levelsTests(const Json& manifest) {
    Handle e;NampliviLevels value{};
    check(namplivi_levels(e.h,4,&value,sizeof(value))==NAMPLIVI_ERROR,"a reader there is not");
    check(namplivi_levels(e.h,0,&value,sizeof(value)-1)==NAMPLIVI_ERROR,"wrong size");
    check(namplivi_levels(e.h,0,nullptr,sizeof(value))==NAMPLIVI_ERROR,"null output");
    aLaneHasItsLevelBeforeItsVolume();aHostedChainIsCountedNotCut();
    clippingIsCounted();overrunsAreHeld(manifest);readersDoNotTakeEachOthersPeaks();
}
