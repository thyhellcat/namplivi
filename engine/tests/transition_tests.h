// A change of chain while the sound passes, through the path a device and a host take: each block
// comes and goes by itself, and what stays in place never stops.
namespace transitiontest {
constexpr size_t Ramp=240,Block=128; // 5 ms at the chain's rate; the chain's block.
Json block(const char* id,int processor,Json parameters) {
    return Json{{"id",id},{"kind",0},{"processor",processor},{"bypassed",false},{"model",nullptr},{"parameters",std::move(parameters)}};
}
Json gain(const char* id,double db) { return block(id,1,{{"gain.db",db}}); }
Json delay(const char* id,double mode=0,double mix=100) {
    return block(id,2,delaycontracttest::delaySettings({{"delay.time.ms",90},{"delay.feedback.percent",80},{"delay.mix.percent",mix},{"delay.mode",mode}}));
}
Json reverb(const char* id,double type,double mix=100) {
    return block(id,3,{{"reverb.decay.percent",80},{"reverb.mix.percent",mix},{"reverb.type",type}});
}
// Stereo out of a mono guitar.
Json chorus(const char* id) { auto node=modulationtest::block(Json::object());node["id"]=id;return node; }
Json lane(const char* id,Json blocks,Json parameters=Json::object()) {
    return Json{{"id",id},{"kind",2},{"bypassed",false},{"parameters",std::move(parameters)},{"children",std::move(blocks)}};
}
Json section(const char* id,Json lanes) { return Json{{"id",id},{"kind",1},{"bypassed",false},{"children",std::move(lanes)}}; }
Json off(Json node) { node["bypassed"]=true;return node; }
using Stereo=std::array<std::vector<float>,2>;
struct Bench {
    Handle e;uint64_t revision=0;
    explicit Bench(const Json& chain) { ok(namplivi_offline(e.h,48000,Block));ok(namplivi_offline_schedule(e.h,1));change(chain);ok(namplivi_mute(e.h,0)); }
    void change(const Json& chain) { load(e.h,chain,++revision); }
    Stereo play(const std::vector<float>& in) {
        Stereo out{std::vector<float>(in.size()),std::vector<float>(in.size())};
        for(size_t at=0;at<in.size();) {
            const auto n=std::min<size_t>(in.size()-at,512);
            ok(namplivi_process_stereo(e.h,in.data()+at,out[0].data()+at,out[1].data()+at,static_cast<uint32_t>(n)));at+=n;
        }
        return out;
    }
    void sound() {
        const auto t=poll(e.h);
        check(t.appliedRevision==revision,"the new chain plays");check(t.faults==0 && t.rtAllocations==0,"no fault and no allocation on the audio thread");
    }
};
std::vector<float> sine(size_t frames,size_t from=0,double hertz=110,double level=.2) {
    std::vector<float> out(frames);for(size_t i=0;i<frames;++i)out[i]=static_cast<float>(level*std::sin((from+i)*2*3.14159265358979323846*hertz/48000));return out;
}
float step(const std::vector<float>& x,size_t from,size_t to) { float s=0;for(size_t i=std::max<size_t>(1,from);i<to;++i)s=std::max(s,std::abs(x[i]-x[i-1]));return s; }
float peak(const std::vector<float>& x,size_t from,size_t to) { float s=0;for(size_t i=from;i<to;++i)s=std::max(s,std::abs(x[i]));return s; }
// The lowest level over one period of the 110 Hz sine.
double lowest(const std::vector<float>& x,size_t from,size_t to) {
    double least=1e9;constexpr size_t Period=436;
    for(size_t at=from;at+Period<=to;at+=32) {double e=0;for(size_t i=at;i<at+Period;++i)e+=double(x[i])*x[i];least=std::min(least,std::sqrt(e/Period));}
    return least;
}
constexpr size_t Before=24000,After=24000;
// Plays a held note through `from`, then `to`. Between two samples, a mix of two signals over 240
// samples moves by no more than the faster of the two, plus a 240th of what separates them, which
// is at most the sum of their peaks: that is the threshold, and one sample out of place passes it.
// A passage through the dry sound adds the dry signal to those mixed.
void seamless(const char* name,const Json& from,const Json& to,double floor=.9) {
    Bench b(from);const auto before=b.play(sine(Before));b.change(to);const auto after=b.play(sine(After,Before));b.sound();
    const auto dry=sine(Before);
    for(int c=0;c<2;++c) {
        auto all=before[c];all.insert(all.end(),after[c].begin(),after[c].end());
        const size_t end=all.size();
        const float steady=std::max({step(all,Before-4800,Before),step(all,end-4800,end),step(dry,0,4800)});
        const float peaks=std::max({peak(all,Before-4800,Before),peak(all,end-4800,end),.2f});
        const float limit=steady*1.02f+2*peaks/Ramp,largest=step(all,Before,Before+4800);
        const double quiet=std::min({lowest(all,Before-4800,Before),lowest(all,end-4800,end),.2/std::sqrt(2.)}),hole=lowest(all,Before,Before+4800);
        std::cout<<"SEAMLESS "<<name<<" side="<<c<<" largest step="<<largest<<" limit="<<limit<<" lowest level="<<hole<<" of "<<quiet<<"\n";
        check(largest<=limit,"no step beyond the ramps");
        check(hole>=floor*quiet,"no hole in the sound");
    }
}
void continuity(const Json& manifest) {
    std::cout<<"TEST a block comes and goes alone: no step, no hole\n";
    const auto a=gain("a",-6),b=gain("b",-3);
    seamless("bypass",Json::array({a,b}),Json::array({off(a),b}));
    seamless("activation",Json::array({off(a),b}),Json::array({a,b}));
    seamless("addition",Json::array({b}),Json::array({a,b}));
    seamless("addition to an empty chain",Json::array(),Json::array({a}));
    seamless("removal",Json::array({a,b}),Json::array({b}));
    seamless("removal of the last block",Json::array({a}),Json::array());
    const auto half=node(asset(manifest,"half-scale"),"nam");auto other=node(asset(manifest,"my_model"),"nam");other["model"]["assumedSampleRate"]=48000;
    seamless("model",Json::array({half,b}),Json::array({other,b}));
    seamless("model of the only block",Json::array({half}),Json::array({other}));
    seamless("model, then bypass",Json::array({other,b}),Json::array({off(other),b}));
    const auto left=lane("l",Json::array({a})),right=lane("r",Json::array({b}));
    const auto both=section("s",Json::array({left,right}));
    seamless("section bypassed",Json::array({both,gain("c",-1)}),Json::array({off(both),gain("c",-1)}));
    seamless("section activated",Json::array({off(both),gain("c",-1)}),Json::array({both,gain("c",-1)}));
    seamless("lane added",Json::array({section("s",Json::array({left}))}),Json::array({both}));
    seamless("lane removed",Json::array({both}),Json::array({section("s",Json::array({left}))}));
    seamless("lane bypassed",Json::array({both}),Json::array({section("s",Json::array({off(left),right}))}));
    seamless("block of a lane",Json::array({both}),Json::array({section("s",Json::array({lane("l",Json::array({a,gain("d",-4)})),right}))}));
    seamless("block into a lane",Json::array({gain("d",-4),both}),Json::array({section("s",Json::array({lane("l",Json::array({a,gain("d",-4)})),right}))}));
    // A block put in parallel, and back: the section comes and goes around the block, which stays.
    const auto around=[](Json inside,Json beside) {return section("s",Json::array({lane("l",std::move(inside)),lane("r",std::move(beside),{{"gain.db",-6}})}));};
    seamless("only block put in parallel",Json::array({a}),Json::array({around(Json::array({a}),Json::array())}));
    seamless("only block out of its section",Json::array({around(Json::array({a}),Json::array({b}))}),Json::array({a}));
    seamless("lane's blocks left by their section",Json::array({around(Json::array({a,b}),Json::array()),gain("c",-1)}),Json::array({a,b,gain("c",-1)}));
    seamless("delay put in parallel",Json::array({delay("d",0,40)}),Json::array({around(Json::array({delay("d",0,40)}),Json::array())}));
    // A lane that plays late holds the sound too: its delay would give back a step long after the ramps.
    const auto late=section("s",Json::array({lane("l",Json::array({a})),lane("r",Json::array(),{{"lane.delay.ms",40}})}));
    const auto alone=section("s",Json::array({lane("l",Json::array({a}))}));const auto c=gain("c",-1);
    seamless("block put beside a late lane",Json::array({a}),Json::array({late}),.5);
    seamless("block out from beside a late lane",Json::array({late}),Json::array({a}),.5);
    seamless("section of a late lane activated",Json::array({c,off(late)}),Json::array({c,late}),.5);
    seamless("section of a late lane bypassed",Json::array({c,late}),Json::array({c,off(late)}),.5);
    seamless("late lane added",Json::array({alone}),Json::array({late}),.5);
    seamless("late lane removed",Json::array({late}),Json::array({alone}),.5);
    // The chorus widens the chain, and narrows it when it goes: the sides part, then meet, by a ramp.
    // Its sound and the dry one partly cancel as they cross: the level may dip below both.
    seamless("chorus added",Json::array({b,gain("c",-1)}),Json::array({b,chorus("w"),gain("c",-1)}),.5);
    seamless("chorus removed",Json::array({b,chorus("w"),gain("c",-1)}),Json::array({b,gain("c",-1)}),.5);
    seamless("chorus removed before a delay",Json::array({chorus("w"),delay("d",0,40)}),Json::array({delay("d",0,40)}),.5);
    seamless("delay bypassed",Json::array({b,delay("d",0,40)}),Json::array({b,off(delay("d",0,40))}),.5);
    seamless("reverb bypassed",Json::array({b,reverb("r",1,40)}),Json::array({b,off(reverb("r",1,40))}),.5);
    seamless("boost moved",Json::array({a,half,b}),Json::array({half,a,b}));
}
// With nothing played, only what rings sounds, and a change ahead of it leaves it exactly as it would
// have been.
void ringing(const Json& manifest) {
    std::cout<<"TEST the delays and the reverbs that stay go on to the bit through a change of chain\n";
    const auto a=gain("a",-6),c=gain("c",3);const auto half=node(asset(manifest,"half-scale"),"nam"),fir=node(asset(manifest,"fir"),"nam");
    const auto wide=chorus("w");
    const auto keeps=[&](const std::string& name,const Json& from,const Json& to,double tolerance,int sides=2) {
        Bench changed(from),witness(from);const auto burst=sine(9600);const std::vector<float> silence(48000,0);
        changed.play(burst);witness.play(burst);changed.play(std::vector<float>(2400,0));witness.play(std::vector<float>(2400,0));
        changed.change(to);const auto out=changed.play(silence),expected=witness.play(silence);changed.sound();
        double apart=0;for(int s=0;s<sides;++s)for(size_t i=0;i<out[s].size();++i)apart=std::max(apart,std::abs(double(out[s][i])-expected[s][i]));
        const float level=peak(expected[0],Ramp+Block*3,48000);
        std::cout<<"RINGS "<<name<<" level="<<level<<" largest difference="<<apart<<"\n";
        check(level>1e-3f,"it rings");check(apart<=tolerance,"it rings on as if nothing had changed");
    };
    for(const auto& [name,ring]:{std::pair<std::string,Json>{"delay",delay("ring")},{"ping-pong",delay("ring",1)},{"digital",reverb("ring",0)},{"room",reverb("ring",1)},{"plate",reverb("ring",2)},{"spring",reverb("ring",3)}}) {
        const auto chain=[&](Json before) {before.push_back(ring);return before;};
        keeps(name+", a block bypassed",chain(Json::array({a})),chain(Json::array({off(a)})),0);
        keeps(name+", a block added",chain(Json::array({a})),chain(Json::array({a,c})),0);
        keeps(name+", a block removed",chain(Json::array({a})),chain(Json::array()),0);
        keeps(name+", two blocks exchanged",chain(Json::array({a,c})),chain(Json::array({c,a})),0);
        keeps(name+", a block moved from after it",Json::array({off(a),ring,gain("z",0)}),Json::array({gain("z",0),off(a),ring}),0);
        keeps(name+", a model changed",chain(Json::array({half})),chain(Json::array({fir})),1e-7);
        // What enters has two channels from now on, or one.
        keeps(name+", a stereo block added before it",chain(Json::array({a})),chain(Json::array({a,wide})),1e-7);
        // Alone in the chain, then beside an empty lane, and back.
        const auto wrapped=Json::array({section("s",Json::array({lane("l",Json::array({ring})),lane("m",Json::array())}))});
        keeps(name+", put in parallel",Json::array({ring}),wrapped,1e-7);
        keeps(name+", out of its section",wrapped,Json::array({ring}),1e-7);
        keeps(name+", put in parallel between two blocks",Json::array({a,ring,c}),Json::array({a,wrapped[0],c}),1e-7);
        // A delay that plays what it receives has one side left, the left one.
        keeps(name+", a stereo block removed before it",chain(Json::array({a,wide})),chain(Json::array({a})),1e-7,name=="delay" ? 1 : 2);
    }
}
void bypassedRingingEnds() {
    std::cout<<"TEST a delay or a reverb bypassed dies away by a short fade\n";
    for(const auto& ring:{delay("ring"),delay("ring",1),reverb("ring",0),reverb("ring",1)}) {
        Bench b(Json::array({ring}));b.play(sine(9600));b.play(std::vector<float>(1200,0));
        b.change(Json::array({off(ring)}));const auto out=b.play(std::vector<float>(48000,0));b.sound();
        check(peak(out[0],0,Block)>1e-3f,"it rang");
        // Two blocks of adapter and of wait, the ramp, then only what the offset filter lets go.
        const size_t ended=2*Block+Ramp;float rough=0;for(size_t i=ended+1;i<out[0].size();++i)rough=std::max(rough,std::abs(out[0][i]-out[0][i-1]));
        std::cout<<"ENDS largest step after the fade="<<rough<<" last="<<std::abs(out[0].back())<<"\n";
        check(rough<2e-4f && std::abs(out[0].back())<1e-6f,"nothing rings after the fade");
    }
}
void nothingInCommon() {
    std::cout<<"TEST two chains with nothing in common go through silence, never through the dry guitar\n";
    const auto quiet=[](const char* id) {return Json::array({gain(id,-40)});};
    Bench b(quiet("a"));b.play(sine(Before));b.change(quiet("b"));const auto out=b.play(sine(After,Before));b.sound();
    std::cout<<"APART peak="<<peak(out[0],0,After)<<" chains at .002\n";
    check(peak(out[0],0,After)<.0021f,"no burst of the dry guitar between two quiet chains");
    // The plugin's plan of an instance left without a chain: a muted lane.
    b.change(Json::array({section("silence",Json::array({lane("muted",Json::array(),{{"lane.mute",1}})}))}));
    const auto silent=b.play(sine(After,Before));b.sound();
    check(peak(silent[0],0,After)<.0021f && peak(silent[0],After-480,After)<1e-7f && peak(silent[1],After-480,After)<1e-7f,"silent for good, by a fade");
    b.change(quiet("a"));check(peak(b.play(sine(After,Before))[0],0,After)<.0021f,"and back, without a burst");b.sound();
}
void noFalseClipping() {
    std::cout<<"TEST a transition through a loud dry guitar counts no clipping\n";
    const auto clipped=[](Bench& b) {NampliviLevels l{};ok(namplivi_levels(b.e.h,3,&l,sizeof(l)));return l.outputClipped;};
    const auto a=gain("a",-12),c=gain("c",1);
    Bench b(Json::array({a,c}));const auto loud=alternating(9600,.98f);b.play(loud);const auto before=clipped(b);
    float highest=0;
    for(const auto& chain:{Json::array({c,a}),Json::array({a,c}),Json::array({gain("d",-12),c}),Json::array({a,c})}) {b.change(chain);highest=std::max(highest,peak(b.play(loud)[0],0,loud.size()));b.sound();}
    std::cout<<"CLIPPING each chain at "<<.98*std::pow(10.,-11/20.)<<", on the way "<<highest<<" after the clipping\n";
    check(before==0 && highest>.944f,"the dry guitar does reach the ceiling on the way");
    check(clipped(b)==before,"and is not counted");
}
void stillSilent(const Json& manifest) {
    std::cout<<"TEST the emergency mute, the start and a refused chain still silence the output\n";
    const auto a=gain("a",-6.020599913279624),c=gain("c",3);
    Handle fresh;ok(namplivi_offline(fresh.h,48000,Block));ok(namplivi_offline_schedule(fresh.h,1));ok(namplivi_mute(fresh.h,0));
    check(peak(render(fresh.h,sine(4800)),0,4800)==0,"silent before the first chain");
    render(fresh.h,alternating(4800,.2f,true));
    load(fresh.h,Json::array({a}),1);const auto first=render(fresh.h,alternating(2400,.2f)),coming=levels(first);
    check(step(coming,0,coming.size())<.001f,"the first chain comes in by a ramp");near(levelOf(first),.1f,"and plays");

    Bench b(Json::array({a}));const auto held=alternating(4800,.2f);b.play(held);
    b.change(Json::array({a,c}));b.play(std::vector<float>(held.begin(),held.begin()+Block+64)); // Within the ramp.
    ok(namplivi_mute(b.e.h,1));const auto cut=b.play(held);
    check(peak(cut[0],0,held.size())==0 && peak(cut[1],0,held.size())==0,"the emergency mute cuts at once, in the middle of a transition too");
    b.change(Json::array({a}));check(peak(b.play(held)[0],0,held.size())==0,"a new chain does not lift it");
    ok(namplivi_mute(b.e.h,0));near(levelOf(b.play(held)[0]),.1f,"lifted, the chain sounds");

    auto missing=node(asset(manifest,"half-scale"),"nam");missing["model"]["path"]="absent.nam";
    ok(namplivi_cancel(b.e.h,++b.revision));check(submit(b.e.h,Json::array({missing}),b.revision)==NAMPLIVI_ERROR,"refused");
    const auto out=levels(b.play(held)[0]);check(poll(b.e.h).muted,"a refused chain leaves the engine muted");
    check(step(out,0,out.size())<.001f && peak(out,Ramp+1,out.size())==0,"the sound goes by a ramp, and stays out");
    ok(namplivi_mute(b.e.h,0));near(levelOf(b.play(held)[0]),.1f,"the chain before it is still there");
    // Given up for a newer one, a chain silences nothing: the first is replaced while it loads, or waits.
    ok(namplivi_cancel(b.e.h,++b.revision));check(submit(b.e.h,Json::array({a,c}),b.revision-1)==NAMPLIVI_CANCELLED,"cancelled");
    check(!poll(b.e.h).muted,"the sound goes on");near(levelOf(b.play(held)[0]),.1f,"with the chain that played");
    b.change(Json::array({a,c}));b.change(Json::array({a,c,gain("d",0)}));b.play(held);b.sound();
}
void theReplacedPlanIsFreed() {
    std::cout<<"TEST the plan replaced is freed by the first collect once the telemetry says it is no longer read\n";
    const auto a=Json::array({gain("a",-6)});Bench b(a);b.play(sine(4800));
    ok(namplivi_collect(b.e.h));const auto held=namplivi_test_plans();
    b.change(Json::array({a[0],gain("b",-3)}));
    const std::vector<float> one(64,0.f);std::vector<float> l(64),r(64);
    const auto render=[&] {ok(namplivi_process_stereo(b.e.h,one.data(),l.data(),r.data(),64));return poll(b.e.h);};
    auto t=render();while(t.appliedRevision!=b.revision)t=render();
    check(t.leaving==1,"read while the block added comes in");
    ok(namplivi_collect(b.e.h));check(namplivi_test_plans()==held+1,"and kept meanwhile");
    int blocks=0;while(t.leaving) {t=render();check(++blocks<20,"the ramps end");}
    ok(namplivi_collect(b.e.h));check(namplivi_test_plans()==held,"then freed");
}
void state(const Json& manifest) {
    std::cout<<"TEST models, values sent and quick changes survive the transitions\n";
    auto nam=node(asset(manifest,"half-scale"),"nam");const auto a=gain("a",-6),c=gain("c",-3);
    Bench b(Json::array({nam,a}));b.play(sine(4800));const auto loads=parameterPoll(b.e.h).modelLoads;
    for(const auto& chain:{Json::array({off(nam),a}),Json::array({nam,a}),Json::array({a,nam}),Json::array({a,c,nam}),Json::array({section("s",Json::array({lane("l",Json::array({nam}))})),a})}) {b.change(chain);b.play(sine(2400));b.sound();}
    check(parameterPoll(b.e.h).modelLoads==loads,"no model loaded again");
    // A value sent right after the chain, before the audio thread takes it, is the one heard.
    b.change(Json::array({a}));const auto update=Json::array({Json{{"id","a"},{"parameters",{{"gain.db",-20}}}}});
    ok(::parameters(b.e.h,update,b.revision));const auto out=b.play(alternating(9600,.2f));near(levelOf(out[0]),.02f,"the last value sent");
    // Faster than the ramps, each change replaces one not taken yet or waits for the ramp in course.
    Bench fast(Json::array({a,delay("d",0,40)}));fast.play(sine(Before));
    std::vector<float> all;size_t at=Before;uint32_t seed=7;
    for(int i=0;i<200;++i) {
        seed=seed*1664525u+1013904223u;Json chain=Json::array({a,c,delay("d",0,40)});
        if(seed>>31)std::swap(chain[0],chain[1]);
        chain[(seed>>28)%3]["bypassed"]=bool((seed>>27)&1);if((seed>>25)&1)chain.erase((seed>>23)&1);
        fast.change(chain);const auto part=fast.play(sine(37+(seed>>8)%300,at));at+=part[0].size();all.insert(all.end(),part[0].begin(),part[0].end());
    }
    fast.play(sine(4800));fast.sound();
    const float largest=step(all,0,all.size());std::cout<<"QUICK largest step="<<largest<<"\n";
    // The note's own steps are under .003, its echoes' as much; a ramp adds at most .4/240.
    check(largest<.008f,"quick changes never step");
}
// The held note moves by .003 a sample; with the delay, the reverb and the lanes' sum it reaches
// three times that, and the ramps add a 240th of the level at most.
constexpr float QuickLimit=.0125f;
// The second side of a delay gone and back before its line has gone round.
void sideBack() {
    std::cout<<"TEST a delay that goes from two sides to one and back within its time holds no step\n";
    const auto d=delay("d",0,40);const auto wide=Json::array({chorus("w"),d}),narrow=Json::array({d});
    Bench b(wide);b.play(sine(Before));size_t at=Before;std::vector<float> all;
    const auto play=[&](const Json& chain,size_t frames) {b.change(chain);const auto out=b.play(sine(frames,at));at+=frames;all.insert(all.end(),out[1].begin(),out[1].end());};
    for(const size_t away:{1200u,2000u,2900u}) {play(narrow,away);play(wide,14400);}
    // The same while the delay is not played at all, its section bypassed.
    for(const size_t away:{1200u,2900u}) {play(Json::array({off(section("s",Json::array({lane("l",narrow)})))}),away);play(wide,14400);}
    b.sound();const float largest=step(all,0,all.size());std::cout<<"SIDE BACK largest step="<<largest<<"\n";
    check(largest<QuickLimit,"no step");
}
// Any chain after any other: blocks that hold the sound, one that widens, a section and its lanes.
Json anyChain(uint32_t& seed) {
    const auto draw=[&](uint32_t n) {seed=seed*1664525u+1013904223u;return (seed>>8)%n;};
    const auto turned=[&](Json node) {return draw(4)==0 ? off(node) : node;};
    std::vector<Json> pool{gain("a",-6),gain("b",-3),delay("d",0,40),reverb("r",1,30),chorus("w"),gain("c",-4)};
    for(size_t i=pool.size();i>1;--i)std::swap(pool[i-1],pool[draw(static_cast<uint32_t>(i))]);
    Json chain=Json::array(),inside=Json::array();
    for(auto& node:pool)switch(draw(4)) {case 0:break;case 1:inside.push_back(turned(node));break;default:chain.push_back(turned(node));}
    if(draw(2)) {
        auto lanes=Json::array({turned(lane("l",inside,{{"gain.db",-6}}))});
        if(draw(2))lanes.push_back(lane("m",Json::array(),{{"gain.db",-6}}));
        chain.insert(chain.begin()+draw(static_cast<uint32_t>(chain.size()+1)),turned(section("s",lanes)));
    }
    return chain;
}
// The chain in short: its blocks' identifiers, a minus before what is bypassed.
std::string described(const Json& chain) {
    std::string text;
    for(const auto& item:chain) {
        text+=(item.at("bypassed").get<bool>() ? " -" : " ")+item.at("id").get<std::string>();
        if(item.at("kind")!=0)text+="("+described(item.at("children"))+" )";
    }
    return text;
}
// `longest`: the frames played between two changes, at most; under a thousand, ramps meet.
void anyAfterAny(size_t shortest,size_t longest,uint32_t seed) {
    std::cout<<"TEST any chain after any other, "<<shortest<<" to "<<longest<<" frames apart\n";
    auto before=anyChain(seed);Bench b(before);size_t at=0;std::array<float,2> last{};size_t offset=0;int side=0;
    const auto play=[&](size_t frames) {
        const auto out=b.play(sine(frames,at));at+=frames;float largest=0;
        for(int c=0;c<2;++c)for(size_t i=0;i<frames;++i) {
            const float value=out[c][i],jump=std::abs(value-last[c]);last[c]=value;
            if(jump>largest) {largest=jump;offset=i;side=c;}
        }
        return largest;
    };
    play(9600);float worst=0;std::string chains;
    for(int i=0;i<600;++i) {
        auto next=anyChain(seed);b.change(next);const float largest=play(shortest+(longest-shortest)*(i%7)/6);
        if(largest>worst) {worst=largest;chains="change "+std::to_string(i)+", side "+std::to_string(side)+", sample "+std::to_string(offset)+":"+described(before)+"  then "+described(next);}
        before=std::move(next);
    }
    play(4800);b.sound();
    std::cout<<"ANY CHAIN largest step="<<worst<<" at "<<chains<<"\n";
    check(worst<QuickLimit,"no step");
}
void anyOrder() {
    std::cout<<"TEST any chain after any other, taken by an audio thread of its own, as in a host\n";
    Handle e;ok(namplivi_host_prepare(e.h,48000,Block));NampliviHostAudio* audio=nullptr;ok(namplivi_host_audio(e.h,&audio));
    std::atomic<bool> done=false;std::atomic<uint64_t> played=0;float largest=0;size_t worst=0;
    uint32_t seed=11;load(e.h,Json::array(),1);
    std::thread playing([&] {
        std::array<float,2> last{};size_t at=0;
        while(!done.load()) {
            const auto in=sine(64,at);std::array<float,64> l{},r{};
            namplivi_host_render(audio,in.data(),nullptr,l.data(),r.data(),64);
            for(int i=0;i<64;++i) {
                for(const float jump:{std::abs(l[i]-last[0]),std::abs(r[i]-last[1])})if(jump>largest) {largest=jump;worst=at+i;}
                last={l[i],r[i]};
            }
            at+=64;played=at;
        }
    });
    // The first chain an engine plays is not a change of chain: the whole output comes in by a ramp, but a
    // delay's line starts with the sound already there. Its first echo is then a step, .016 in this
    // sine, measured, over the limit below: the first chain here holds nothing.
    // A read of the telemetry may meet the audio thread's write: it is read again.
    for(NampliviTelemetry t{};t.appliedRevision!=1 || played.load()<4800;std::this_thread::yield())namplivi_poll(e.h,&t,sizeof(t));
    std::string failure;
    for(uint64_t revision=2;revision<400 && failure.empty();++revision) {
        ok(namplivi_cancel(e.h,revision));if(submit(e.h,anyChain(seed),revision)!=NAMPLIVI_OK)failure=lastError();
        // Some plans replace one not taken yet; before the others, the ramps have had their time.
        if(revision%3) {const auto until=played.load()+(revision%5)*400;while(played.load()<until)std::this_thread::yield();}
    }
    done=true;playing.join();check(failure.empty(),failure.c_str());
    const auto t=poll(e.h);check(t.faults==0 && t.rtAllocations==0,"no fault and no allocation on the audio thread");
    std::cout<<"ANY ORDER largest step="<<largest<<" at "<<worst<<" of "<<played<<"\n";
    check(largest<QuickLimit,"no step");
    // A chain refused leaves the one before it sounding.
    load(e.h,Json::array({gain("a",0)}),500);std::vector<float> in=alternating(9600,.2f),l(9600),r(9600);
    for(int pass=0;pass<8;++pass)for(size_t at=0;at<in.size();at+=4800)namplivi_host_render(audio,in.data()+at,nullptr,l.data()+at,r.data()+at,4800);
    ok(namplivi_cancel(e.h,501));check(submit(e.h,Json::array({node(nullptr,"nam")}),501)==NAMPLIVI_ERROR,"refused");
    namplivi_host_render(audio,in.data(),nullptr,l.data(),r.data(),4800);l.resize(4800);near(levelOf(l),.2f,"hosted, a refused chain silences nothing");
}
// Hosted, the chain last accepted is the one heard, whether or not the host had played a block since,
// and whatever becomes of a newer one.
void refusedBeforeTheLastIsTaken() {
    std::cout<<"TEST hosted, a chain accepted while the host is stopped plays though a newer one is refused, or still being prepared\n";
    for(const bool refused:{true,false}) {
        Handle e;ok(namplivi_host_prepare(e.h,48000,Block));NampliviHostAudio* audio=nullptr;ok(namplivi_host_audio(e.h,&audio));
        const auto level=[&] {
            const auto in=alternating(4800,.2f);std::vector<float> l(4800),r(4800);
            namplivi_host_render(audio,in.data(),nullptr,l.data(),r.data(),4800);return levelOf(l);
        };
        load(e.h,Json::array({gain("a",0)}),1);level();near(level(),.2f,"the first chain plays");
        load(e.h,Json::array({gain("a",-6.020599913279624)}),2);
        ok(namplivi_cancel(e.h,3));
        if(refused) {check(submit(e.h,Json::array({node(nullptr,"nam")}),3)==NAMPLIVI_ERROR,"refused");ok(namplivi_cancel(e.h,2));}
        level();near(level(),.1f,"the chain last accepted plays");
    }
}
void twoInputs() {
    std::cout<<"TEST a second input channel comes and goes by a ramp\n";
    Handle e;ok(namplivi_host_prepare(e.h,48000,Block));NampliviHostAudio* audio=nullptr;ok(namplivi_host_audio(e.h,&audio));
    size_t at=0;std::vector<float> all;
    const auto play=[&] {
        const auto left=sine(24000,at),right=sine(24000,at,70,.3);std::vector<float> l(24000),r(24000);
        for(size_t i=0;i<24000;i+=4800)namplivi_host_render(audio,left.data()+i,right.data()+i,l.data()+i,r.data()+i,4800);
        at+=24000;all.insert(all.end(),r.begin(),r.end());return r;
    };
    uint64_t revision=0;const auto chain=Json::array({gain("a",0),delay("d",0,40)});
    load(e.h,chain,++revision);play();play();const size_t from=all.size();
    for(const uint32_t channels:{2u,1u,2u}) {ok(namplivi_input_channels(e.h,channels));load(e.h,chain,++revision);play();}
    const float largest=step(all,from,all.size());std::cout<<"TWO INPUTS largest step="<<largest<<"\n";
    check(largest<.02f,"no step on the right side");check(poll(e.h).faults==0,"no fault");
}
}
void transitionTests(const Json& manifest) {
    transitiontest::continuity(manifest);transitiontest::ringing(manifest);transitiontest::bypassedRingingEnds();
    transitiontest::nothingInCommon();transitiontest::noFalseClipping();transitiontest::stillSilent(manifest);transitiontest::theReplacedPlanIsFreed();transitiontest::state(manifest);
    transitiontest::refusedBeforeTheLastIsTaken();transitiontest::twoInputs();transitiontest::anyAfterAny(4800,5184,5);
    for(uint32_t seed=11;seed<15;++seed)transitiontest::anyAfterAny(40,seed%2 ? 600 : 3000,seed);
    transitiontest::sideBack();transitiontest::anyOrder();
    std::cout<<"PASS transitions block by block\n";
}
