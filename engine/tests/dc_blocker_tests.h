// The output never carries a constant offset, whatever the chain: what leaves the engine is centred,
// before the final ceiling, and the audible band comes through as it was.
namespace dcblockertest {
constexpr double Pi=3.14159265358979323846;
std::vector<float> offsetSine(double rate,double seconds,double hertz,double level,double offset) {
    std::vector<float> signal(static_cast<size_t>(rate*seconds));
    for(size_t i=0;i<signal.size();++i)signal[i]=static_cast<float>(offset+level*std::sin(2*Pi*hertz*double(i)/rate));
    return signal;
}
// Over the last second, whole periods of every frequency played here.
double mean(const std::vector<float>& out,double rate) {
    double sum=0;const auto count=static_cast<size_t>(rate);
    for(size_t i=out.size()-count;i<out.size();++i)sum+=out[i];
    return sum/double(count);
}
double levelDb(const std::vector<float>& out,double rate,double level) {
    double energy=0;const double middle=mean(out,rate);const auto count=static_cast<size_t>(rate);
    for(size_t i=out.size()-count;i<out.size();++i)energy+=(out[i]-middle)*(out[i]-middle);
    return 10*std::log10(2*energy/double(count))-20*std::log10(level);
}
std::array<std::vector<float>,2> stereo(uint64_t handle,const std::vector<float>& input) {
    std::array<std::vector<float>,2> out{std::vector<float>(input.size()),std::vector<float>(input.size())};
    for(size_t offset=0;offset<input.size();) {
        const auto frames=std::min<size_t>(input.size()-offset,8192);
        ok(namplivi_process_stereo(handle,input.data()+offset,out[0].data()+offset,out[1].data()+offset,static_cast<uint32_t>(frames)));
        offset+=frames;
    }
    return out;
}
void offsetLeavesCentred(const Json& manifest) {
    std::cout<<"TEST a signal with an offset comes out centred: on an empty chain, after a model that adds one, at any device rate\n";
    const std::pair<const char*,Json> chains[]{{"empty",Json::array()},{"bias",Json::array({node(asset(manifest,"bias"))})}};
    for(double rate:{48000.0,44100.0})for(const auto& [name,chain]:chains) {
        Handle e;ok(namplivi_offline(e.h,rate,128));load(e.h,chain,1);ok(namplivi_mute(e.h,0));
        const auto out=stereo(e.h,offsetSine(rate,2,1000,.2,.3));
        for(const auto& channel:out) {
            const double offset=mean(channel,rate),level=levelDb(channel,rate,.2);
            std::cout<<"OFFSET rate="<<rate<<" chain="<<name<<" mean="<<offset<<" level="<<level<<" dB\n";
            check(std::abs(offset)<1e-5,"the output is centred");check(std::abs(level)<.01,"the sound keeps its level");
        }
        check(poll(e.h).faults==0 && poll(e.h).rtAllocations==0,"no fault, no allocation");
    }
}
void offsetLeavesBeforeCeiling() {
    std::cout<<"TEST the offset leaves before the ceiling: it no longer pushes one side of the sound into it\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,Json::array(),1);ok(namplivi_mute(e.h,0));
    const auto out=render(e.h,offsetSine(48000,2,1000,.8,.5));
    float high=0,low=0;for(size_t i=out.size()-48000;i<out.size();++i) {high=std::max(high,out[i]);low=std::min(low,out[i]);}
    std::cout<<"CEILING highest="<<high<<" lowest="<<low<<"\n";
    check(std::abs(high-.8f)<1e-3f && std::abs(low+.8f)<1e-3f,"a sine of .8 over an offset of .5 comes out whole");
}
void audibleBandIntact() {
    std::cout<<"TEST the audible band comes through as it was, the cutoff is 5 Hz\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,Json::array(),1);ok(namplivi_mute(e.h,0));
    const auto response=[&](double hertz) {
        const double level=levelDb(render(e.h,offsetSine(48000,3,hertz,.5,0)),48000,.5);
        std::cout<<"DC BLOCKER f="<<hertz<<" gain="<<level<<" dB\n";return level;
    };
    // A first-order high-pass at 5 Hz: -3.01 dB there, -0.26 dB at 20 Hz.
    check(std::abs(response(5)+3.01)<.02,"the cutoff is at 5 Hz");
    check(response(1)<-13,"what moves slower than that leaves");
    check(response(20)>-.3,"the lowest audible frequency keeps its level");
    // 31 Hz is a five-string bass's lowest note, 82 Hz a guitar's.
    check(response(31)>-.15 && response(82)>-.02,"the lowest notes keep their level");
    for(double hertz:{440.0,1000.0,5000.0,20000.0})check(std::abs(response(hertz))<.001,"the rest is untouched");
}
void stateSurvivesChainChange() {
    std::cout<<"TEST a change of chain does not let the offset back through\n";
    for(bool scheduled:{false,true}) {
        Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,Json::array(),1);ok(namplivi_mute(e.h,0));
        ok(namplivi_offline_schedule(e.h,scheduled ? 1 : 0));
        const std::vector<float> offset(48000,.3f);
        check(std::abs(render(e.h,offset).back())<1e-6f,"a constant input is silent once settled");
        auto gain=node(nullptr,"gain");gain["processor"]=1;load(e.h,Json::array({gain}),2);ok(namplivi_mute(e.h,0));
        float highest=0;for(float value:render(e.h,offset))highest=std::max(highest,std::abs(value));
        std::cout<<"CHANGE scheduled="<<scheduled<<" highest="<<highest<<"\n";
        check(poll(e.h).appliedRevision==2,"the new chain plays");
        check(highest<1e-6f,"the offset stays out across the change");
    }
}
}
void dcBlockerTests(const Json& manifest) {
    dcblockertest::offsetLeavesCentred(manifest);dcblockertest::offsetLeavesBeforeCeiling();
    dcblockertest::audibleBandIntact();dcblockertest::stateSurvivesChainChange();
    std::cout<<"PASS the output is centred, its audible band intact\n";
}
