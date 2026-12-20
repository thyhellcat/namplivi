// The NAM models computed at 2, 4 or 8 times the chain's rate: less aliasing, a delay that is the one
// announced, and the lanes, the mix and the LSTM models that follow.
namespace oversamplingtest {
constexpr double Rate=48000,Pi=std::numbers::pi;
// The model that saturates, lowered: the output's ceiling would saturate it again, at the chain's rate.
Json saturated(const Json& manifest) {
    auto amp=node(asset(manifest,"saturating"));amp["parameters"]={{"nam.output.gain.db",-20}};return Json::array({amp});
}
constexpr int Factors[]{1,2,4,8};
int factor(uint64_t h,Json value) {return namoutputtest::soundSettings(h,{{"oversampling",std::move(value)}});}
std::vector<float> tone(double hertz,float level,size_t frames) {
    std::vector<float> signal(frames);
    for(size_t i=0;i<frames;++i)signal[i]=level*static_cast<float>(std::sin(2*Pi*hertz*double(i)/Rate));
    return signal;
}
// The component at `hertz`, a whole number, of the last second of `signal`, itself whole seconds
// long: its amplitude, and its phase against a sine that starts with it.
std::complex<double> component(const std::vector<float>& signal,double hertz) {
    std::complex<double> sum=0;
    for(size_t i=signal.size()-48000;i<signal.size();++i)sum+=double(signal[i])*std::polar(1.,-2*Pi*hertz*double(i)/Rate);
    return sum*std::complex<double>(0,2/Rate);
}
struct Player {
    Handle e;uint64_t revision=0;
    explicit Player(int times) {ok(namplivi_offline(e.h,Rate,128));ok(factor(e.h,times));}
    void set(const Json& plan) {load(e.h,plan,++revision);ok(namplivi_mute(e.h,0));}
    std::vector<float> play(double hertz,float level) {return render(e.h,tone(hertz,level,96000));}
    uint32_t declared() {NampliviRateInfo info{};ok(namplivi_rate_info(e.h,&info,sizeof(info)));return info.totalLatency;}
    void sound() {const auto t=poll(e.h);check(t.rtAllocations==0 && t.faults==0,"no allocation, no fault");}
};

void lessAliasing(const Json& manifest) {
    std::cout<<"TEST a high tone in a model that saturates gives less folded frequencies at each factor\n";
    double before=0;
    for(const int times:Factors) {
        Player player(times);player.set(saturated(manifest));
        const auto out=player.play(7000,.5f);
        double total=0;for(size_t i=out.size()-48000;i<out.size();++i)total+=2*double(out[i])*out[i]/Rate;
        // Below half the rate, the saturated tone itself holds only the tone and its third harmonic.
        const double own=std::norm(component(out,7000)),third=std::norm(component(out,21000));
        const double folded=10*std::log10((total-own-third)/own);
        std::cout<<"ALIASING x"<<times<<": folded "<<folded<<" dB, third harmonic "<<10*std::log10(third/own)<<" dB\n";
        check(times==1 || folded<before-5,"less than at the factor before");before=folded;
        // Nearly a square wave, whose fundamental is 4/pi and its third harmonic a third of that.
        check(std::abs(std::sqrt(own)-.4/Pi)<.005 && std::abs(10*std::log10(third/own)+9.54)<1.5,"the harmonics that belong there stay");
        player.sound();
    }
}
void theDelayIsTheOneAnnounced(const Json& manifest) {
    std::cout<<"TEST the delay announced is the one measured, one block or three in a row\n";
    for(const int times:Factors)for(const size_t blocks:{size_t{1},size_t{3}}) {
        auto plan=Json::array();for(size_t i=0;i<blocks;++i)plan.push_back(node(asset(manifest,"half-scale"),"nam"+std::to_string(i)));
        Player player(times);player.set(plan);
        constexpr double Hertz=100;
        const auto heard=component(player.play(Hertz,.2f),Hertz);
        // What the output's DC blocker, at 5 Hz, advances this tone by.
        const double advance=std::atan(std::tan(Pi*5/Rate)/std::tan(Pi*Hertz/Rate));
        const double delay=std::fmod(advance-std::arg(heard)+2*Pi,2*Pi)/(2*Pi*Hertz)*Rate;
        std::cout<<"DELAY x"<<times<<", "<<blocks<<" blocks: measured "<<delay<<", announced "<<player.declared()<<"\n";
        check(std::abs(delay-player.declared())<=.51,"within half a frame");
        check(times!=1 || player.declared()==128,"none without the setting");
        check(std::abs(std::abs(heard)-.2*std::pow(.5,double(blocks)))<.001,"at its level");
        player.sound();
    }
}
void theLanesStayAligned(const Json& manifest) {
    std::cout<<"TEST the lanes of a section stay in time and of one sign at every factor\n";
    const auto split=[&](const Json& one,const Json& other,const char* muted) {
        const auto lane=[&](const char* id,const Json& blocks) {
            return Json{{"id",id},{"kind",2},{"bypassed",false},{"parameters",{{"lane.mute",std::string(muted)==id ? 1 : 0}}},{"children",blocks}};};
        return Json::array({Json{{"id","split"},{"kind",1},{"bypassed",false},{"children",Json::array({lane("A",one),lane("B",other)})}}});};
    // Beside a lane without a model, one whose model delays and inverts, and an LSTM, which is not
    // computed at a higher rate.
    const auto half=Json::array({node(asset(manifest,"half-scale"),"half")});
    const auto lstm=Json::array({roomleveltest::amplifier("lstm.nam")});
    double plain=0;
    for(const int times:Factors)for(const auto& [name,other]:{std::pair{"nothing",Json::array()},
        std::pair{"a late model",Json::array({node(asset(manifest,"delayed-inverted"),"late")})},std::pair{"an LSTM",lstm}}) {
        const auto heard=[&](const char* muted) {
            Player player(times);player.set(split(half,other,muted));const auto out=player.play(3000,.1f);player.sound();return component(out,3000);};
        const auto both=heard(""),first=heard("B"),second=heard("A");
        const double angle=std::arg(first/second)*180/Pi;
        std::cout<<"LANES x"<<times<<", beside "<<name<<": "<<angle<<" degrees apart at 3 kHz, "<<std::abs(both)/(std::abs(first)+std::abs(second))<<" of the whole sum\n";
        if(std::string(name)=="an LSTM") {if(times==1)plain=angle;check(std::abs(angle-plain)<4,"as far apart as without the setting");}
        else check(std::abs(angle)<4 && std::abs(both)>.99*(std::abs(first)+std::abs(second)),"the two lanes add up whole");
    }
}
void theMixStaysWhole(const Json& manifest) {
    std::cout<<"TEST a NAM block's input and its model's sound add up whole at every factor, up to the highest notes\n";
    for(const int times:Factors) {
        Player player(times);
        for(const double mix:{0.,50.,100.}) {
            player.set(Json::array({nammixtest::mixed(node(asset(manifest,"half-scale")),mix)}));
            for(const double hertz:{100.,5000.,15000.}) {
                const double level=std::abs(component(player.play(hertz,.2f),hertz));
                check(std::abs(level-(mix==0 ? .2 : mix==50 ? .3 : .1))<.001,"the input, both, or the model");
            }
        }
        player.sound();
    }
}
void anLstmStaysAtItsRate() {
    std::cout<<"TEST an LSTM model gives the same samples at every factor, without delay\n";
    const auto plan=Json::array({roomleveltest::amplifier("lstm.nam")});
    Player plain(1);plain.set(plan);const auto reference=plain.play(440,.2f);
    for(const int times:{2,4,8}) {
        Player player(times);player.set(plan);
        check(player.play(440,.2f)==reference && player.declared()==128,"the same to the bit");player.sound();
    }
}
void aChangeTakesTheNextPlan(const Json& manifest) {
    std::cout<<"TEST a new factor plays from the next plan on, nothing read nor measured again, and a wrong one is refused\n";
    const auto plan=saturated(manifest);
    const auto folded=[](Player& player) {return std::abs(component(player.play(7000,.5f),13000));};
    Player player(1);player.set(plan);const double plain=folded(player);const auto loads=parameterPoll(player.e.h).modelLoads;
    ok(factor(player.e.h,4));check(folded(player)>.9*plain,"the chain that plays goes on as it was");
    player.set(plan);check(folded(player)<.1*plain,"the next one has it");
    check(parameterPoll(player.e.h).modelLoads==loads,"the model in memory is enough");
    for(const Json& wrong:{Json(3),Json(0),Json(16),Json("2"),Json(2.5)})check(factor(player.e.h,wrong)==NAMPLIVI_ERROR,"refused");
    player.set(Json::array({aGain("other")}));player.set(plan);check(folded(player)<.1*plain,"a refused factor changes nothing");
    ok(factor(player.e.h,nullptr));player.set(plan);check(folded(player)>.9*plain,"none: the models play at their own rate");
    player.sound();
}
void aDelaysModelFollows(const Json& manifest) {
    std::cout<<"TEST a delay's model is computed at the same factor, its repeats on time\n";
    struct Echo {double folded,phase;};
    const auto echo=[&](int times) {
        const auto chain=[&](const char* model) {return Json::array({Json{{"id","echo"},{"kind",0},{"processor",2},{"bypassed",false},
            {"parameters",delaycontracttest::delaySettings({{"delay.mix.percent",100},{"delay.feedback.percent",0}})},{"model",asset(manifest,model)}}});};
        Player player(times);player.set(chain("saturating"));const auto out=player.play(7000,.5f);
        const double folded=std::abs(component(out,13000)/component(out,7000));
        player.set(chain("half-scale"));const double phase=std::arg(component(player.play(100,.1f),100));
        player.sound();return Echo{folded,phase};
    };
    const auto plain=echo(1);
    for(const int times:{2,4,8}) {
        const auto higher=echo(times);const double late=std::remainder(plain.phase-higher.phase,2*Pi)/(2*Pi*100)*Rate;
        std::cout<<"ECHO x"<<times<<": folded at 13 kHz "<<higher.folded<<" of the tone, "<<plain.folded<<" without; "<<late<<" frames late\n";
        check(times==2 || higher.folded<.1*plain.folded,"its repeats hold less folded frequencies");
        check(std::abs(late)<=.51,"and come when they did");
    }
}
void theTailCoversTheFilters(const Json& manifest) {
    std::cout<<"TEST the tail announced covers the end of the sound at every factor\n";
    const auto amp=roomleveltest::amplifier("wavenet.nam");
    auto echo=tailtest::delay({{"delay.feedback.percent",60},{"delay.mix.percent",50}});echo["model"]=amp.at("model");
    for(const int times:{2,8})for(const auto& [name,plan]:{std::pair{"amplifier",Json::array({amp})},std::pair{"its input alone",Json::array({nammixtest::mixed(amp,0)})},
        std::pair{"saturated",saturated(manifest)},std::pair{"delay through a model",Json::array({echo})}}) {
        tailtest::Host host;ok(factor(host.e.h,times));load(host.e.h,plan,1);
        host.play(std::vector<float>(4096,0.f));
        const double end=(double(host.play(tailtest::stopped(true,host.announced()+1)))-128)/Rate-2;
        std::cout<<"TAIL x"<<times<<" "<<name<<": heard "<<end<<" s, announced "<<host.announced()<<" s\n";
        check(host.announced()>=end,"announced at least what is heard");
    }
}
}
void oversamplingTests(const Json& manifest) {
    using namespace oversamplingtest;
    lessAliasing(manifest);theDelayIsTheOneAnnounced(manifest);theLanesStayAligned(manifest);theMixStaysWhole(manifest);
    anLstmStaysAtItsRate();aChangeTakesTheNextPlan(manifest);aDelaysModelFollows(manifest);theTailCoversTheFilters(manifest);
    std::cout<<"PASS the models computed at a higher rate\n";
}
