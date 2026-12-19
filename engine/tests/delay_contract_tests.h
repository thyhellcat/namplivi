#include "delay_contract.h"
#include "gain_node.h"
namespace delaycontracttest {
// Every delay setting, at the values a new block gets in the application, then `overrides`.
Json delaySettings(const Json& overrides=Json::object()) {
    Json all={{"delay.mode",0},{"delay.time.ms",400},{"delay.feedback.percent",25},{"delay.mix.percent",25},
        {"delay.width.percent",100},{"delay.right.first",0},{"delay.spread.ms",20},{"delay.right.ahead",0},
        {"delay.sync",0},{"delay.division",5},{"delay.tempo.bpm",120},{"delay.lowcut.hz",20},{"delay.highcut.hz",20000},
        {"delay.low.hz",200},{"delay.low.db",0},{"delay.mid.hz",1000},{"delay.mid.db",0},{"delay.mid.q",.7},
        {"delay.high.hz",4000},{"delay.high.db",0},{"delay.model.input.db",0},{"delay.model.output.db",0}};
    for(const auto& [key,value]:overrides.items())all[key]=value;
    return all;
}
Json delayBlock(const Json& overrides=Json::object()) {
    return {{"id","echo"},{"kind",0},{"processor",2},{"bypassed",false},{"parameters",delaySettings(overrides)}};
}
// The engine holds no delay default and no bound the application sets: a plan or an update
// carries all 22 settings, and only what the engine cannot play is refused.
void everySettingIsSent() {
    std::cout<<"TEST the engine assumes no delay setting: a plan or an update without one is refused\n";
    const auto all=delaySettings();
    check(all.size()==22,"the delay has 22 settings");
    for(const auto& [missing,unused]:all.items()) {
        auto settings=all;settings.erase(missing);
        Handle e;ok(namplivi_offline(e.h,48000,128));ok(namplivi_cancel(e.h,1));
        check(submit(e.h,Json::array({Json{{"id","echo"},{"kind",0},{"processor",2},{"bypassed",false},{"parameters",settings}}}),1)==NAMPLIVI_ERROR,
            "a plan without one of the 22 settings is refused");
        load(e.h,Json::array({delayBlock()}),2);
        check(::parameters(e.h,Json::array({Json{{"id","echo"},{"parameters",settings}}}),2)==NAMPLIVI_ERROR,
            "an update without one of the 22 settings is refused");
    }
}
void onlyWhatCannotPlayIsRefused() {
    std::cout<<"TEST a delay value out of the application's bounds plays; a value the engine cannot play is refused\n";
    const std::vector<Json> played{Json{{"delay.time.ms",2500}},Json{{"delay.feedback.percent",96}},Json{{"delay.mix.percent",120}},
        Json{{"delay.spread.ms",1500},{"delay.mode",2}},Json{{"delay.tempo.bpm",400},{"delay.sync",1}},Json{{"delay.low.hz",10}},
        Json{{"delay.model.input.db",30}},Json{{"delay.spread.ms",2.5}}};
    for(const auto& value:played) {
        Handle e;ok(namplivi_offline(e.h,48000,128));ok(namplivi_cancel(e.h,1));
        check(submit(e.h,Json::array({delayBlock(value)}),1)==NAMPLIVI_OK,"a value the application bounds is not the engine's to refuse");
    }
    const std::vector<Json> refused{Json{{"delay.mode",3}},Json{{"delay.mode",.5}},Json{{"delay.division",14}},Json{{"delay.division",-1}},
        Json{{"delay.sync",.5}},Json{{"delay.right.first",2}},Json{{"delay.tempo.bpm",0}},Json{{"delay.feedback.percent",100}},
        Json{{"delay.mid.q",0}},Json{{"delay.low.hz",0}},Json{{"delay.lowcut.hz",-5}}};
    for(const auto& value:refused) {
        Handle e;ok(namplivi_offline(e.h,48000,128));ok(namplivi_cancel(e.h,1));
        check(submit(e.h,Json::array({delayBlock(value)}),1)==NAMPLIVI_ERROR,"a choice it does not have, or a value no filter or line can play, is refused");
    }
    // A time past the line plays at the line's end: 2500 ms is heard as 2000.
    const auto arrival=[](double ms) {
        Handle e;ok(namplivi_offline(e.h,48000,128));
        load(e.h,Json::array({delayBlock({{"delay.time.ms",ms},{"delay.feedback.percent",0},{"delay.mix.percent",100}})}),1);ok(namplivi_mute(e.h,0));
        std::vector<float> in(48000*3,0);in[0]=.5f;
        const auto out=render(e.h,in);
        for(size_t i=1;i<out.size();++i)if(std::abs(out[i])>1e-6f)return i;
        return out.size();
    };
    check(arrival(2500)==arrival(2000) && arrival(2000)<48000*3,"a time past the line's end plays at its end");
}
template<class F> void rejects(F action,const char* message) {bool rejected=false;try{action();}catch(const std::exception&){rejected=true;}check(rejected,message);}
struct WrongLatencyDouble final : namplivi::ProcessingNode {
    namplivi::Memory memory() const noexcept override {return namplivi::Memory::None;}
    namplivi::Tail tail(const namplivi::NodeParameters&,const namplivi::TailQuery&) const noexcept override{return {};}
    bool process(const namplivi::ProcessBlock&,const namplivi::NodeParameters&) noexcept override{return false;}
    uint32_t latencyFrames() const noexcept override{return 1;}
};
void admission() {
    std::cout<<"TEST delay contract, physical parameters and memory admission; GainNode factory TEST DOUBLE, no delay DSP\n";
    namplivi::NodeParameters values{};
    const auto settings=delaySettings();
    for(const auto& [key,value]:settings.items())values[namplivi::delayParameterSlot(key)]=value.get<double>();
    check(values[0]==400 && values[1]==25 && values[2]==25 && namplivi::validDelayParameters(values),"a new block's settings are valid");
    values[namplivi::delayParameterSlot("delay.time.ms")]=1234.567;values[namplivi::delayParameterSlot("delay.feedback.percent")]=94.875;
    values[namplivi::delayParameterSlot("delay.mix.percent")]=37.125;
    check(values[0]==1234.567 && values[1]==94.875 && values[2]==37.125,"public IDs map to exact physical slots");
    for(const char* key:{"gain.db","nam.output.gain.db","lane.delay.ms","delay.unknown"})rejects([&]{namplivi::delayParameterSlot(key);},"foreign delay parameter rejected");
    for(uint32_t slot=0;slot<namplivi::DelayParameterCount;++slot)for(double bad:{std::numeric_limits<double>::infinity(),std::numeric_limits<double>::quiet_NaN()}) {
        auto invalid=values;invalid[slot]=bad;check(!namplivi::validDelayParameters(invalid),"delay nonfinite rejected");
    }
    auto budget=std::make_shared<namplivi::DelayMemoryBudget>();unsigned calls=0;
    auto gainTestDouble=[&](const namplivi::PrepareSpec& spec,const namplivi::NodeParameters& initial)->std::unique_ptr<namplivi::ProcessingNode> {
        ++calls;check(budget->used>=namplivi::DelayInstanceMemoryBytes,"reservation exists before factory");
        check(initial==values,"factory receives all physical targets unchanged");
        return std::make_unique<namplivi::GainNode>(spec,0); // Explicitly a gain, never a delay implementation.
    };
    for(uint32_t channels:{1u,2u})for(double rate:{8000.0,44100.0,48000.25,192000.0}) {
        auto prepared=namplivi::prepareDelay({rate,97,channels},values,budget,gainTestDouble);
        check(budget->used==namplivi::DelayInstanceMemoryBytes && prepared.processor->latencyFrames()==0,"admitted instance reservation and zero algorithmic latency");
        std::array<double,4> left{.25,-.5,0,1},right{-.75,.125,1,0};const auto oldLeft=left,oldRight=right;
        const double* input[]{left.data(),right.data()};double* output[]{left.data(),right.data()};namplivi::NodeParameters gainValues{};
        check(prepared.processor->process({input,output,channels,4},gainValues) && left==oldLeft && right==oldRight,
            "real GainNode test double preserves independent channels and in-place contract");
    }
    check(calls==8 && budget->used==0,"all admitted test double leases reclaimed outside processing");
    check(namplivi::delayLineBytes({192000,256,2})==9216032,"two lines of maximum time plus spread fit declared instance budget");
    for(const namplivi::PrepareSpec invalid:std::array<namplivi::PrepareSpec,5>{{{7999,128,1},{192001,128,1},{48000,31,1},{48000,257,1},{48000,128,3}}})
        rejects([&]{namplivi::prepareDelay(invalid,values,budget,gainTestDouble);},"bad preparation rejected before factory");
    check(calls==8 && budget->used==0,"invalid preparation never reserves or invokes factory");
    auto invalid=values;invalid[namplivi::DelayModeIndex]=3;rejects([&]{namplivi::prepareDelay({48000,128,1},invalid,budget,gainTestDouble);},"invalid initial delay rejected before factory");
    rejects([&]{namplivi::prepareDelay({48000,128,1},values,budget,[](auto&,auto&)->std::unique_ptr<namplivi::ProcessingNode>{throw std::bad_alloc();});},"factory allocation failure contained");
    rejects([&]{namplivi::prepareDelay({48000,128,1},values,budget,[](auto&,auto&)->std::unique_ptr<namplivi::ProcessingNode>{return nullptr;});},"null factory result rejected");
    rejects([&]{namplivi::prepareDelay({48000,128,1},values,budget,[](auto&,auto&){return std::make_unique<WrongLatencyDouble>();});},"nonzero algorithmic latency rejected");
    check(budget->used==0,"all rejected factory results release reservation");
    uint64_t planBytes=0;for(int i=0;i<32;++i)namplivi::admitDelayPlanMemory(planBytes);
    rejects([&]{namplivi::admitDelayPlanMemory(planBytes);},"per-plan admission rejects 33rd reservation");
    check(planBytes==namplivi::DelayMaximumPlanMemoryBytes,"failed plan admission leaves count intact");
    std::vector<std::shared_ptr<namplivi::DelayMemoryLease>> leases;
    for(int i=0;i<64;++i)leases.push_back(std::make_shared<namplivi::DelayMemoryLease>(budget));
    rejects([&]{auto overflow=std::make_shared<namplivi::DelayMemoryLease>(budget);},"live admission includes retained plans");
    auto retained=leases.back();leases.pop_back();check(budget->used==namplivi::DelayMaximumLiveMemoryBytes,"same runtime shared by plans is reserved once and retained");
    retained.reset();check(budget->used==63*namplivi::DelayInstanceMemoryBytes,"last owner releases one reservation");
    leases.clear();check(budget->used==0,"all delay reservations recovered without audio callbacks");
    std::cout<<"PASS delay contract: 8 real GainNode test doubles, 32 plan/64 live reservation bounds; no delay buffers or response measured\n";
}
void absent(const Json& manifest) {
    if(namplivi_features() & NAMPLIVI_FEATURE_DELAY) {std::cout<<"SKIP absent-delay branch: real DSP feature present\n";return;}
    std::cout<<"TEST absent delay capability refuses active/bypassed blocks and retains actual Gain/NAM\n";
    Handle e;ok(namplivi_offline(e.h,48000,128));Json gain={{"id","gain"},{"kind",0},{"processor",1},{"bypassed",false},{"model",nullptr}};
    const auto nam=node(asset(manifest,"half-scale"));load(e.h,Json::array({gain,nam}),42);ok(namplivi_mute(e.h,0));
    near(levelOf(render(e.h,alternating(1024,.2f))),.1f,"Gain and NAM witness before delay refusal");const auto before=parameterPoll(e.h);
    Json delay={{"id","echo"},{"kind",0},{"processor",2},{"bypassed",false},{"model",nullptr},
        {"parameters",delaySettings({{"delay.time.ms",2000},{"delay.feedback.percent",95},{"delay.mix.percent",100}})}};
    for(bool bypass:{false,true}) {
        delay["bypassed"]=bypass;check(submit(e.h,Json::array({gain,delay,nam}),42)==NAMPLIVI_ERROR,"delay plan refused regardless of bypass");
        check(parameterPoll(e.h).planBuilds==before.planBuilds && parameterPoll(e.h).modelLoads==before.modelLoads
            && parameterPoll(e.h).publishedSequence==before.publishedSequence,"refusal publishes no new plan or parameters");
        ok(namplivi_mute(e.h,0));near(levelOf(render(e.h,alternating(1024,.2f))),.1f,"refused delay never substitutes a passthrough for existing chain");
    }
    const auto update=Json::array({Json{{"id","gain"},{"parameters",{{"delay.time.ms",400}}}},Json{{"id","one"},{"parameters",Json::object()}}});
    check(::parameters(e.h,update,42)==NAMPLIVI_ERROR && parameterPoll(e.h).publishedSequence==before.publishedSequence,"delay keys on real gain refused atomically");
    check(::poll(e.h).rtAllocations==0,"existing musical witness retains allocation guard");
    std::cout<<"PASS unavailable delay: no production capability or DSP substituted; prior NAM/Gain retained\n";
}
}
void delayContractTests(const Json& manifest) {delaycontracttest::admission();delaycontracttest::absent(manifest);
    delaycontracttest::everySettingIsSent();delaycontracttest::onlyWhatCannotPlayIsRefused();}
