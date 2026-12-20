// The equaliser through the engine: each band raises or cuts what its frequency says, over its width,
// and leaves the rest; at 0 dB the block hands the sound on, bit for bit. The expected levels are those
// that define a band: its gain at its centre, half of it (in dB) where its width ends or at a shelf's
// frequency, nothing far away. The engine holds no default: a plan carries every setting.
#include "effects/equalizer.h"
namespace equalizertest {
constexpr double Rate=48000;
constexpr double Centres[]{100,250,650,1600,3500,8000};
Json settingsWith(const Json& settings) {
    Json parameters=Json::object();
    for(int band=0;band<6;++band) {
        const auto id="equalizer.band"+std::to_string(band+1);
        parameters[id+".hz"]=Centres[band];parameters[id+".db"]=0;
        if(band>0 && band<5)parameters[id+".q"]=1;
    }
    for(const auto& [key,value]:settings.items())parameters[key]=value;
    return parameters;
}
Json node(const Json& parameters) {return Json{{"id","eq"},{"kind",0},{"processor",9},{"bypassed",false},{"parameters",parameters}};}
Json block(const Json& settings) {return node(settingsWith(settings));}
std::string setting(int band,const char* name) {return "equalizer.band"+std::to_string(band)+"."+name;}
std::vector<float> sine(double hz,double amplitude,double seconds) {
    std::vector<float> v(static_cast<size_t>(seconds*Rate));
    for(size_t i=0;i<v.size();++i)v[i]=static_cast<float>(amplitude*std::sin(2*3.14159265358979323846*hz*double(i)/Rate));
    return v;
}
std::vector<float> noise(size_t frames) {
    std::vector<float> v(frames);uint32_t seed=1;
    for(auto& s:v) {seed=seed*1664525u+1013904223u;s=static_cast<float>((double(seed>>8)/8388608.0-1)*.1);}
    return v;
}
struct Player {
    Handle e;
    explicit Player(const Json& chain) {ok(namplivi_offline(e.h,Rate,128));load(e.h,chain,1);ok(namplivi_mute(e.h,0));}
    std::vector<float> play(const std::vector<float>& in) {
        std::vector<float> out(in.size());
        for(size_t at=0;at<in.size();at+=4096)
            ok(namplivi_process(e.h,in.data()+at,out.data()+at,static_cast<uint32_t>(std::min<size_t>(4096,in.size()-at))));
        const auto t=poll(e.h);check(t.faults==0 && t.rtAllocations==0,"the equaliser renders without fault or allocation");
        return out;
    }
    void set(const Json& settings) {ok(::parameters(e.h,Json::array({Json{{"id","eq"},{"parameters",settingsWith(settings)}}}),1));}
};
double rms(const std::vector<float>& v,size_t from) {
    double sum=0;for(size_t i=from;i<v.size();++i)sum+=double(v[i])*v[i];return std::sqrt(sum/double(v.size()-from));
}
// The gain, in dB, of a steady sine at `hz`, against the same sine through an empty chain.
double gainAt(const Json& settings,double hz) {
    const auto in=sine(hz,.02,1);
    return 20*std::log10(rms(Player(Json::array({block(settings)})).play(in),24000)/rms(Player(Json::array()).play(in),24000));
}
void level(const char* what,double got,double wanted) {
    std::cout<<"EQ "<<what<<": "<<got<<" dB, wanted "<<wanted<<"\n";
    check(std::abs(got-wanted)<.15,what);
}
void bells() {
    std::cout<<"TEST a bell gives its gain at its centre, half of it at the ends of its width, nothing far away\n";
    for(int band=2;band<=5;++band)for(const double db:{12.,-12.}) {
        const double centre=Centres[band-1],q=2;
        const Json settings={{setting(band,"db"),db},{setting(band,"q"),q}};
        level("at the centre",gainAt(settings,centre),db);
        // The ends of a width of centre/Q, on a logarithmic scale.
        const double half=std::sqrt(1+1/(4*q*q)),low=centre*(half-1/(2*q)),high=centre*(half+1/(2*q));
        level("at the lower end",gainAt(settings,low),db/2);
        if(band<5)level("at the upper end",gainAt(settings,high),db/2);
        level("far below",gainAt(settings,centre/30),0);
        if(band<3)level("far above",gainAt(settings,centre*30),0);
    }
}
void shelves() {
    std::cout<<"TEST the first band acts under its frequency, the last one above, and each gives half its gain at it\n";
    for(const double db:{12.,-12.}) {
        const Json low={{"equalizer.band1.db",db},{"equalizer.band1.hz",400}},high={{"equalizer.band6.db",db},{"equalizer.band6.hz",1500}};
        level("under the low shelf",gainAt(low,30),db);level("at the low shelf",gainAt(low,400),db/2);level("above the low shelf",gainAt(low,8000),0);
        level("above the high shelf",gainAt(high,18000),db);level("at the high shelf",gainAt(high,1500),db/2);level("under the high shelf",gainAt(high,80),0);
    }
}
void bandsFollowTheirFrequency() {
    std::cout<<"TEST a band moved to another frequency acts there, and the bands add up\n";
    level("at the new frequency",gainAt({{"equalizer.band2.hz",5000},{"equalizer.band2.db",9},{"equalizer.band2.q",4}},5000),9);
    level("at the former one",gainAt({{"equalizer.band2.hz",5000},{"equalizer.band2.db",9},{"equalizer.band2.q",4}},250),0);
    level("two bands at one frequency",gainAt({{"equalizer.band2.hz",1000},{"equalizer.band2.db",6},{"equalizer.band3.hz",1000},{"equalizer.band3.db",5}},1000),11);
}
void flatIsTheSoundItself() {
    std::cout<<"TEST at 0 dB, whatever the frequencies and widths, the sound passes bit for bit, and so it does again after a band came and went\n";
    const auto in=noise(48000);
    const auto empty=Player(Json::array()).play(in);
    check(Player(Json::array({block(Json::object())})).play(in)==empty,"flat, the sound itself");
    check(Player(Json::array({block({{"equalizer.band3.hz",20},{"equalizer.band3.q",10},{"equalizer.band1.hz",20000}})})).play(in)==empty,"frequency and width alone change nothing");
    Player played(Json::array({block(Json::object())})),reference(Json::array());
    played.play(in);reference.play(in);
    played.set({{"equalizer.band2.db",15},{"equalizer.band2.hz",60},{"equalizer.band2.q",8}});
    check(played.play(in)!=reference.play(in),"a band raised is heard");
    played.set(Json::object());played.play(in);reference.play(in);
    check(played.play(in)==reference.play(in),"back at 0 dB, the sound itself again");
}
void changesMakeNoClick() {
    std::cout<<"TEST a band that comes, moves from one end to the other, narrows and goes makes no step in a held note\n";
    constexpr int Ramp=240;
    const auto in=sine(60,.1,1);
    const auto largest=[](const std::vector<float>& v,size_t from,size_t to) {float most=0;for(size_t i=from;i<to;++i)most=std::max(most,std::abs(v[i]-v[i-1]));return most;};
    const auto loudest=[](const std::vector<float>& v,size_t from) {float most=0;for(size_t i=from;i<v.size();++i)most=std::max(most,std::abs(v[i]));return most;};
    const auto band=[](double hz,double db,double q) {return Json{{"equalizer.band3.hz",hz},{"equalizer.band3.db",db},{"equalizer.band3.q",q}};};
    Player eq(Json::array({block(Json::object())}));auto before=eq.play(in);
    for(const auto& [name,settings]:{std::pair<const char*,Json>{"comes",band(60,15,2)},{"moves away",band(20000,15,2)},{"moves back, narrow",band(60,15,10)},
        {"moves down",band(20,15,10)},{"turns over",band(60,-15,10)},{"moves up",band(1000,15,.1)},{"goes",Json::object()}}) {
        eq.set(settings);const auto after=eq.play(in);
        // Between two samples, a ramp from one sound to the other moves by no more than the faster of the
        // two, plus the ramp's share of what separates them, at most the sum of their peaks.
        const float steady=std::max(largest(before,before.size()-9600,before.size()),largest(after,after.size()-9600,after.size()));
        const float limit=steady*1.02f+(loudest(before,before.size()-9600)+loudest(after,0))/Ramp,step=std::max(std::abs(after[0]-before.back()),largest(after,1,after.size()));
        std::cout<<"EQ "<<name<<": largest step "<<step<<", steady "<<steady<<", limit "<<limit<<", peak "<<loudest(after,0)<<"\n";
        check(step<=limit,"no step");check(loudest(after,0)<.1*5.7,"never above the band's own gain");
        before=after;
    }
}
void settingsAreChecked() {
    std::cout<<"TEST a plan without one of the sixteen settings, or with one out of range, is refused\n";
    const auto all=settingsWith(Json::object());check(all.size()==16,"sixteen settings");
    const auto refused=[](const Json& settings) {
        Handle e;ok(namplivi_offline(e.h,Rate,128));ok(namplivi_cancel(e.h,1));
        return submit(e.h,Json::array({node(settings)}),1)==NAMPLIVI_ERROR;
    };
    check(!refused(all),"the sixteen are taken");
    for(const auto& [missing,unused]:all.items()) {auto settings=all;settings.erase(missing);check(refused(settings),"one missing");}
    for(const Json& wrong:{Json{{"equalizer.band1.hz",19}},Json{{"equalizer.band6.hz",20001}},Json{{"equalizer.band2.db",15.1}},Json{{"equalizer.band2.db",-15.1}},
        Json{{"equalizer.band2.q",.05}},Json{{"equalizer.band5.q",10.5}}})check(refused(settingsWith(wrong)),"one out of range");
    for(const char* unknown:{"equalizer.band1.q","equalizer.band7.hz","equalizer.band0.hz","equalizer.band2"}) {
        auto settings=all;settings.erase("equalizer.band2.q");settings[unknown]=1;check(refused(settings),"an unknown one");
    }
}
}
void equalizerTests() {
    equalizertest::bells();equalizertest::shelves();equalizertest::bandsFollowTheirFrequency();
    equalizertest::flatIsTheSoundItself();equalizertest::changesMakeNoClick();equalizertest::settingsAreChecked();
}
