// The pitch block through the engine: it gives the note asked for, at its level, delays the sound by what
// it declares, and a parallel section and the host's total count that delay once and where it belongs.
#include "effects/pitch.h"
namespace pitchtest {
constexpr double Rate=48000,Pi=3.14159265358979323846;
Json settings(double semitones,double window=30,double mix=100) {return {{"pitch.semitones",semitones},{"pitch.window.ms",window},{"pitch.mix.percent",mix}};}
Json node(const Json& parameters,const char* id="pitch") {return Json{{"id",id},{"kind",0},{"processor",11},{"bypassed",false},{"parameters",parameters}};}
Json block(double semitones,double window=30,double mix=100,const char* id="pitch") {return node(settings(semitones,window,mix),id);}
Json lane(const char* id,Json blocks,const Json& parameters=Json::object()) {return Json{{"id",id},{"kind",2},{"bypassed",false},{"parameters",parameters},{"children",std::move(blocks)}};}
Json section(Json lanes,bool aligned=true) {return Json{{"id","section"},{"kind",1},{"bypassed",false},{"parameters",{{"parallel.compensate",aligned ? 1 : 0}}},{"children",std::move(lanes)}};}
uint32_t total(uint64_t h) {NampliviRateInfo info{};ok(namplivi_rate_info(h,&info,sizeof(info)));return info.totalLatency;}
struct Player {
    Handle e;uint64_t revision=0;uint32_t empty=0;
    explicit Player(const Json& chain,double rate=Rate) {
        ok(namplivi_offline(e.h,rate,128));ok(namplivi_offline_schedule(e.h,1));empty=total(e.h);change(chain);ok(namplivi_mute(e.h,0));play(std::vector<float>(9600,0));
    }
    void change(const Json& chain) {load(e.h,chain,++revision);}
    void set(const Json& parameters) {ok(::parameters(e.h,Json::array({Json{{"id","pitch"},{"parameters",parameters}}}),revision));}
    // The delay the blocks declare, beyond an empty chain's.
    uint32_t declared() {return total(e.h)-empty;}
    std::vector<float> play(const std::vector<float>& in) {
        std::vector<float> out(in.size());
        for(size_t at=0;at<in.size();at+=512)ok(namplivi_process(e.h,in.data()+at,out.data()+at,static_cast<uint32_t>(std::min<size_t>(512,in.size()-at))));
        const auto t=poll(e.h);check(t.faults==0 && t.rtAllocations==0,"the pitch block renders without fault or allocation");
        return out;
    }
};
std::vector<float> sine(double hz,double seconds,double level=.1,size_t from=0) {
    std::vector<float> v(static_cast<size_t>(seconds*Rate));for(size_t i=0;i<v.size();++i)v[i]=static_cast<float>(level*std::sin(2*Pi*hz*double(from+i)/Rate));return v;
}
std::vector<float> noise(double seconds) {
    std::vector<float> v(static_cast<size_t>(seconds*Rate));uint32_t seed=5;
    for(auto& s:v) {seed=seed*1664525u+1013904223u;s=static_cast<float>((double(seed>>8)/8388608.0-1)*.1);}return v;
}
double rms(const std::vector<float>& v,size_t from=0) {double sum=0;for(size_t i=from;i<v.size();++i)sum+=double(v[i])*v[i];return std::sqrt(sum/double(v.size()-from));}
// How strong a tone at `hz` is in the second half of `v`.
double tone(const std::vector<float>& v,double hz) {
    double re=0,im=0;const size_t from=v.size()/2,n=v.size()-from;
    for(size_t i=0;i<n;++i) {const double w=.5-.5*std::cos(2*Pi*double(i)/double(n)),a=2*Pi*hz*double(i)/Rate;re+=w*v[from+i]*std::cos(a);im+=w*v[from+i]*std::sin(a);}
    return 4*std::sqrt(re*re+im*im)/double(n);
}
void givesTheNoteAskedFor() {
    std::cout<<"TEST the note comes out transposed by what is asked, whole semitones or not, at its level, with every window\n";
    for(const double hz:{110.,330.})for(const double window:{20.,30.,40.,60.})for(const double semitones:{-24.,-12.,-5.,-2.,.5,7.,12.,24.}) {
        const auto out=Player(Json::array({block(semitones,window)})).play(sine(hz,4));const double wanted=hz*std::pow(2.,semitones/12);
        double cents=0,most=0;for(double c=-60;c<=60;c+=1) {const double level=tone(out,wanted*std::pow(2.,c/1200));if(level>most) {most=level;cents=c;}}
        const double level=20*std::log10(rms(out,out.size()/2)/rms(sine(hz,1)));
        std::cout<<"PITCH "<<hz<<" Hz, window "<<window<<", "<<semitones<<" semitones: off by "<<cents<<" cents, level "<<level<<" dB\n";
        check(std::abs(cents)<=5,"the note asked for");check(std::abs(level)<1,"at its level");
    }
}
void withoutShiftItIsItsDeclaredDelay() {
    std::cout<<"TEST without transposition the sound passes sample for sample, at the delay declared, whatever the window, the mix and what came before\n";
    const auto in=noise(1);
    for(const auto& [window,frames]:{std::pair{20.,528u},{30.,768u},{40.,1008u},{60.,1488u}})for(const double mix:{100.,50.,0.}) {
        Player player(Json::array({block(0,window,mix)})),reference(Json::array());
        check(player.declared()==frames,"the delay declared: halfway between 2 ms and the window");
        const auto same=[&](const char* what) {
            const auto out=player.play(in),plain=reference.play(in);float worst=0;
            // Halfway, the two sounds are both whole.
            for(size_t i=24000;i<in.size();++i)worst=std::max(worst,std::abs(out[i]-(mix==50 ? 2 : 1)*plain[i-frames]));
            std::cout<<"PITCH at rest, window "<<window<<", mix "<<mix<<", "<<what<<": largest difference "<<worst<<"\n";check(worst<1e-6f,what);
        };
        same("from the start");
        player.set(settings(-7,window,mix));player.play(in);reference.play(in);player.set(settings(0,window,mix));player.play(in);reference.play(in);
        same("after a transposition");
    }
}
void transposedItsDelayStaysAroundTheDeclaredOne() {
    std::cout<<"TEST transposed, the delay of a held note moves within the window, around the one declared\n";
    const size_t n=static_cast<size_t>(8*Rate);std::vector<float> in(n);
    const auto swell=[](double frame) {return .5-.5*std::cos(2*Pi*2*frame/Rate);};
    for(size_t i=0;i<n;++i)in[i]=static_cast<float>(.1*swell(double(i))*std::sin(2*Pi*220*double(i)/Rate));
    for(const double window:{20.,30.,60.})for(const double semitones:{-24.,-12.,-5.,-2.,-1.,1.,2.,5.,12.,24.}) {
        Player player(Json::array({block(semitones,window)}));const auto out=player.play(in);
        // The phase of the swell in the energy gives its delay.
        double re=0,im=0;for(size_t i=n/4;i<n;++i) {const double e=double(out[i])*out[i],a=2*Pi*2*double(i-128)/Rate;re-=e*std::cos(a);im-=e*std::sin(a);}
        const double heard=std::atan2(im,re)/(2*Pi*2)*1000,declared=player.declared()/Rate*1000;
        std::cout<<"PITCH delay, window "<<window<<", "<<semitones<<" semitones: heard "<<heard<<" ms, declared "<<declared<<" ms\n";
        check(heard>0 && heard<window,"within the window");
        // Further down, the crossings hold the sound longer than half the window.
        if(std::abs(semitones)<=5)check(std::abs(heard-declared)<7,"around the delay declared");
    }
}
void anAttackComesAtOnce() {
    std::cout<<"TEST the attack of a note does not wait for the drift: it comes within 9 ms\n";
    for(const double semitones:{-12.,-2.,5.}) {
        auto in=sine(110,2,.05);const size_t at=60000;
        for(size_t i=at;i<in.size();++i)in[i]=static_cast<float>(.5*std::exp(-double(i-at)/9600)*(std::sin(2*Pi*196*double(i-at)/Rate)+.5*std::sin(2*Pi*1960*double(i-at)/Rate)));
        const auto out=Player(Json::array({block(semitones,60)})).play(in);
        size_t heard=at;while(heard<out.size() && std::abs(out[heard])<.15f)++heard;
        const double ms=double(heard-at-128)/Rate*1000;std::cout<<"PITCH attack, "<<semitones<<" semitones: "<<ms<<" ms\n";check(ms<9,"the attack comes at once");
    }
}
void sectionsCountItsDelay(const Json& manifest) {
    std::cout<<"TEST a section aligns its other lanes on the one that holds a pitch block, and the delay told counts it once\n";
    const auto in=noise(1);const auto plain=Player(Json::array()).play(in);
    const auto twice=[&](const char* what,const Json& chain,uint32_t declared,size_t delay,float gain=2) {
        Player player(chain);check(player.declared()==declared,"the delay declared");
        const auto out=player.play(in);float worst=0;for(size_t i=24000;i<in.size();++i)worst=std::max(worst,std::abs(out[i]-gain*plain[i-delay]));
        std::cout<<"PITCH section, "<<what<<": declared "<<player.declared()<<", largest difference "<<worst<<"\n";check(worst<1e-5f,what);
    };
    const Json dry=lane("dry",Json::array());
    twice("a pitch block beside a dry lane",Json::array({section(Json::array({lane("a",Json::array({block(0,30)})),dry}))}),768,768);
    twice("another window in each lane",Json::array({section(Json::array({lane("a",Json::array({block(0,20)})),lane("b",Json::array({block(0,60,100,"other")}))}))}),1488,1488);
    twice("two in a row in a lane",Json::array({section(Json::array({lane("a",Json::array({block(0,20),block(0,30,100,"other")})),dry}))}),1296,1296);
    twice("one before the section too",Json::array({block(0,40,100,"first"),section(Json::array({lane("a",Json::array({block(0,20)})),dry}))}),1536,1536);
    // This model gives .8 of the sound 17 frames late, known by its measurement: the dry lane waits for both.
    twice("a model that delays the sound after it",Json::array({section(Json::array({lane("a",Json::array({block(0,30),::node(asset(manifest,"delayed"),"amp")})),dry}))}),768,785,1.8f);
    // Halfway, a NAM block plays its input whole and its model, here half of it, whole.
    auto mixed=::node(asset(manifest,"half-scale"),"amp");mixed["parameters"]={{"nam.mix.percent",50}};
    twice("a NAM block at half its mix after it",Json::array({section(Json::array({lane("a",Json::array({block(0,30),mixed})),dry}))}),768,768,2.5f);
    auto off=block(0,30);off["bypassed"]=true;
    twice("bypassed",Json::array({section(Json::array({lane("a",Json::array({off})),dry}))}),0,0);
    Player apart(Json::array({section(Json::array({lane("a",Json::array({block(0,30)})),dry}),false)}));
    const auto out=apart.play(in);float worst=0;for(size_t i=24000;i<in.size();++i)worst=std::max(worst,std::abs(out[i]-plain[i]-plain[i-768]));
    check(worst<1e-5f,"not aligned, the dry lane comes first");
    for(const double rate:{44100.,96000.}) {
        Player player(Json::array({block(0,30)}),rate);std::cout<<"PITCH at "<<rate<<" Hz: "<<player.declared()<<" frames more\n";
        check(player.declared()==static_cast<uint32_t>(std::lround(768*rate/48000)),"the delay told is in the device's frames");
    }
}
void changesMakeNoClickAndNoHole() {
    std::cout<<"TEST the transposition, the mix and the window changed during a held note make no step and no hole\n";
    Player player(Json::array({block(0)}));size_t from=0;
    const auto next=[&] {auto in=sine(220,1,.1,from);from+=in.size();return player.play(in);};
    float steady=0;{const auto in=sine(220,1);for(size_t i=1;i<in.size();++i)steady=std::max(steady,std::abs(in[i]-in[i-1]));}
    auto before=next();double semitones=0;
    const auto judged=[&](const std::string& what,double ratio,double loudest) {
        const auto after=next();float step=std::abs(after[0]-before.back());for(size_t i=1;i<after.size();++i)step=std::max(step,std::abs(after[i]-after[i-1]));
        double least=1;for(size_t at=0;at+1200<=after.size();at+=240) {double sum=0;for(size_t i=at;i<at+1200;++i)sum+=double(after[i])*after[i];least=std::min(least,std::sqrt(sum/1200));}
        std::cout<<"PITCH "<<what<<": largest step "<<step<<" of "<<steady*ratio*loudest<<", lowest level "<<least<<"\n";
        check(step<steady*ratio*loudest*1.6f,"no step");check(least>.07*.5,"no hole");before=after;
    };
    for(const double to:{-5.,7.,-12.,12.,0.}) {
        player.set(settings(to));const double ratio=std::pow(2.,std::max({0.,semitones,to})/12);judged("to "+std::to_string(int(to))+" semitones",ratio,1);semitones=to;
    }
    player.set(settings(-5));judged("to -5 semitones",1,1);
    for(const double mix:{50.,0.,100.}) {player.set(settings(-5,30,mix));judged("to a mix of "+std::to_string(int(mix)),1,2);}
    for(const double window:{60.,20.,30.}) {player.change(Json::array({block(-5,window)}));judged("to a window of "+std::to_string(int(window))+" ms",1,1);}
}
void aWindowNeedsAPlan() {
    std::cout<<"TEST a change of window needs a new plan, since it changes the delay; a setting missing or out of range is refused\n";
    Handle e;ok(namplivi_offline(e.h,Rate,128));load(e.h,Json::array({block(-5)}),1);
    const auto update=[&](const Json& parameters) {return ::parameters(e.h,Json::array({Json{{"id","pitch"},{"parameters",parameters}}}),1);};
    check(update(settings(-4,30,80))==NAMPLIVI_OK && update(settings(-4,40,80))==NAMPLIVI_ERROR,"the window alone is refused");
    const auto refused=[](const Json& parameters) {Handle h;ok(namplivi_offline(h.h,Rate,128));ok(namplivi_cancel(h.h,1));return submit(h.h,Json::array({node(parameters)}),1)==NAMPLIVI_ERROR;};
    for(const Json& wrong:{settings(-24.5),settings(25),settings(0,25),settings(0,30,101),Json{{"pitch.semitones",0}}})check(refused(wrong),"refused");
}
}
void pitchTests(const Json& manifest) {
    pitchtest::givesTheNoteAskedFor();pitchtest::withoutShiftItIsItsDeclaredDelay();pitchtest::transposedItsDelayStaysAroundTheDeclaredOne();pitchtest::anAttackComesAtOnce();
    pitchtest::sectionsCountItsDelay(manifest);pitchtest::changesMakeNoClickAndNoHole();pitchtest::aWindowNeedsAPlan();
}
