// The pitch block through the engine: it gives the note asked for, at its level, delays the sound by what
// it declares, and a parallel section and the host's total count that delay once and where it belongs.
#include "effects/pitch.h"
namespace pitchtest {
constexpr double Rate=48000,Pi=3.14159265358979323846;
Json settings(double semitones,double window=30,double mix=100,bool aligned=false) {
    return {{"pitch.semitones",semitones},{"pitch.window.ms",window},{"pitch.mix.percent",mix},{"pitch.attack.aligned",aligned ? 1 : 0}};
}
Json node(const Json& parameters,const char* id="pitch") {return Json{{"id",id},{"kind",0},{"processor",11},{"bypassed",false},{"parameters",parameters}};}
Json block(double semitones,double window=30,double mix=100,const char* id="pitch") {return node(settings(semitones,window,mix),id);}
Json aligned(double semitones,double window=30,double mix=100,const char* id="pitch") {return node(settings(semitones,window,mix,true),id);}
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
void raisedWhileItCrossesItReadsOnlySoundReceived() {
    std::cout<<"TEST the transposition raised while two places cross over reads nothing ahead of the sound received\n";
    // Older than this noise there is only silence, which is what a reading ahead finds in the ring.
    const auto worst=[](bool aligned,double window,double from,double by,double to,size_t apart) {
        Player player(Json::array({node(settings(from,window,100,aligned))}));
        const auto in=noise(.5);const auto part=[&](size_t at,size_t count) {return player.play(std::vector<float>(in.begin()+static_cast<ptrdiff_t>(at),in.begin()+static_cast<ptrdiff_t>(at+count)));};
        const size_t first=9600+apart;part(0,first);
        size_t at=first;if(by!=from) {player.set(settings(by,window,100,aligned));part(at,512);at+=512;}
        player.set(settings(to,window,100,aligned));const auto out=part(at,7200);
        double least=1;for(size_t k=0;k+240<=out.size();k+=48)least=std::min(least,rms(std::vector<float>(out.begin()+static_cast<ptrdiff_t>(k),out.begin()+static_cast<ptrdiff_t>(k+240))));
        return least/rms(in);
    };
    double lowest=1;
    for(const bool aligned:{false,true})for(const double window:{20.,30.,40.,60.})for(const auto& [from,by,to]:{std::array{-12.,0.,7.},std::array{-12.,0.,12.},std::array{-5.,0.,24.},std::array{12.,0.,24.},std::array{-12.,-12.,12.},std::array{-1.,-1.,24.},std::array{1.,1.,24.}}) {
        double least=1;for(size_t apart=0;apart<4800;apart+=240)least=std::min(least,worst(aligned,window,from,by,to,apart));
        std::cout<<"PITCH raised while it crosses, held "<<aligned<<", window "<<window<<", "<<from<<" to "<<by<<" to "<<to<<" semitones: lowest level "<<least<<" of the sound's\n";
        lowest=std::min(lowest,least);
    }
    check(lowest>.4,"no hole");
}
// Notes plucked at `starts`, in seconds, each over what is left of the one before.
std::vector<float> plucked(const std::vector<double>& starts,double seconds) {
    std::vector<float> v(static_cast<size_t>(seconds*Rate));const double notes[]{110,146.83,196,130.81};
    for(size_t n=0;n<starts.size();++n) {
        const auto from=static_cast<size_t>(starts[n]*Rate),to=n+1<starts.size() ? static_cast<size_t>(starts[n+1]*Rate) : v.size();
        for(size_t i=from;i<to;++i) {
            const double t=double(i-from)/Rate;double x=.6*std::exp(-t/.0015)*std::sin(2*Pi*4300*t);
            for(int k=1;k<=5;++k)x+=.3/k*std::exp(-t*(2+k))*std::sin(2*Pi*notes[n%4]*k*t);
            v[i]=static_cast<float>(x);
        }
    }
    return v;
}
void uncheckedNothingChanges() {
    std::cout<<"TEST the attack not held, a saved chain keeps its sound\n";
    // One sample every 3001 frames from the 5000th, for each transposition, the attack not held. A saved
    // chain with no choice of holding it plays this way: these samples are the sound it was saved with.
    const std::vector<std::pair<double,std::vector<float>>> heard{
        {-12.,{0.f,0.029562829f,-0.10045942f,0.041747142f,-0.15292604f,-0.26822883f,0.048118174f,0.10343754f,-0.04061025f,-0.40770885f,0.22721365f,-0.23272669f,-0.1799704f,-0.17973636f,-0.12994988f}},
        {-5.,{0.f,0.36602008f,0.18891388f,0.074648246f,-0.012055982f,-0.32771605f,-0.19672294f,-0.076687343f,-0.012340922f,-0.3844105f,0.32517579f,0.42156649f,0.18870249f,0.07539998f,0.0076125455f}},
        {7.,{0.f,0.2100435f,-0.012196517f,-0.16715315f,0.18277583f,-0.28554142f,-0.072280817f,0.074583165f,-0.13945118f,0.1023187f,0.43497553f,-0.31666869f,0.18402816f,0.03566777f,-0.094580829f}},
    };
    const auto in=plucked({.1,.35,.6,.7},1);
    for(const auto& [semitones,wanted]:heard) {
        const auto out=Player(Json::array({block(semitones,40)})).play(in);float worst=0;
        for(size_t k=0;k<wanted.size();++k)worst=std::max(worst,std::abs(out[5000+3001*k]-wanted[k]));
        std::cout<<"PITCH not held, "<<semitones<<" semitones: largest difference "<<worst<<"\n";check(worst<1e-6f,"the same samples");
    }
}
// Where the attacks of `v` start, in seconds: its sound over `level` after `apart` seconds that stayed under it.
std::vector<double> attacks(const std::vector<float>& v,double level,double apart) {
    std::vector<double> found;double last=-1;
    for(size_t i=0;i<v.size();++i)if(std::abs(v[i])>level) {const double t=double(i)/Rate;if(last<0 || t-last>apart)found.push_back(t);last=t;}
    return found;
}
constexpr double AllShifts[]{-24.,-12.,-5.,-2.,-1.,.5,1.,2.,5.,7.,12.,24.},Windows[]{20.,30.,40.,60.};
void heldAnAttackComesAtTheDeclaredDelay() {
    std::cout<<"TEST held, the attack of a note comes at the delay declared, after silence or over a note that rings, sharp or round, up and down, with every window\n";
    const double at=1.25;double earliest=0,latest=0;
    // A finger's attack rises over a few milliseconds, a pick's at once.
    for(const double rise:{0.,.003})for(const bool ringing:{false,true})for(const double window:Windows)for(const double semitones:AllShifts) {
        auto in=sine(110,2,ringing ? .05 : 0);const auto from=static_cast<size_t>(at*Rate);
        for(size_t i=from;i<in.size();++i) {
            const double t=double(i-from)/Rate;in[i]=static_cast<float>(.5*(t<rise ? .5-.5*std::cos(Pi*t/rise) : 1)*std::exp(-5*t)*(std::sin(2*Pi*196*t)+std::sin(2*Pi*1960*t)));
        }
        Player player(Json::array({aligned(semitones,window)}));const auto out=player.play(in);
        const auto heard=attacks(out,.12,1),played=attacks(in,.12,1);check(!heard.empty(),"the attack is heard");
        // The engine's own block comes on top of the delay declared. What a round attack takes to be loud is transposed too.
        const double off=(heard[0]-at-(played[0]-at)/std::pow(2.,semitones/12))*1000-double(player.declared()+128)/Rate*1000;
        std::cout<<"PITCH held attack, "<<(rise>0 ? "round, " : "sharp, ")<<(ringing ? "ringing" : "silence")<<", window "<<window<<", "<<semitones<<" semitones: "<<off<<" ms from the delay declared\n";
        earliest=std::min(earliest,off);latest=std::max(latest,off);
        // Over another note, a round attack is told from it a little after it starts.
        check(std::abs(off)<(rise>0 ? 2 : .5),"at the delay declared");
    }
    std::cout<<"PITCH held attack: from "<<earliest<<" to "<<latest<<" ms\n";
}
void heldAnAttackIsHeardOnce() {
    std::cout<<"TEST held, each attack is heard once and on time, notes close together or not\n";
    // Each attack alone, very short: whatever plays it twice shows.
    const std::vector<double> starts{.2,.5,.62,.72,.8,.86,1.2};
    for(const double window:Windows)for(const double semitones:AllShifts) {
        std::vector<float> in=sine(110,1.5,.03);
        for(const double start:starts)for(size_t i=static_cast<size_t>(start*Rate);i<in.size();++i) {
            const double t=double(i)/Rate-start;if(t>.02)break;in[i]+=static_cast<float>(.6*std::exp(-t/.002)*std::sin(2*Pi*4300*t));
        }
        Player player(Json::array({aligned(semitones,window)}));const auto out=player.play(in);const auto heard=attacks(out,.13,.02);
        const double late=double(player.declared()+128)/Rate;double worst=0;
        for(size_t k=0;k<std::min(heard.size(),starts.size());++k)worst=std::max(worst,std::abs(heard[k]-starts[k]-late)*1000);
        std::cout<<"PITCH held attacks, window "<<window<<", "<<semitones<<" semitones: "<<heard.size()<<" heard of "<<starts.size()<<", at most "<<worst<<" ms off\n";
        check(heard.size()==starts.size(),"each attack once");check(worst<.5,"each on time");
    }
}
void heldThereIsNoClickAndNoHole() {
    std::cout<<"TEST held, notes that ring have no step beside their attacks and no hole\n";
    const std::vector<double> starts{.1,.35,.6,.72,1.1,1.5};const auto in=plucked(starts,2);
    for(const double window:Windows)for(const double semitones:AllShifts) {
        const double ratio=std::pow(2.,semitones/12);
        Player plain(Json::array({block(semitones,window)})),player(Json::array({aligned(semitones,window)}));
        const auto before=plain.play(in),out=player.play(in);const double late=double(player.declared()+128)/Rate;
        float step=0;double least=1,without=1;
        for(size_t i=1;i<out.size();++i) {
            bool attack=false;for(const double start:starts) {const double t=double(i)/Rate-start-late;attack|=t>-.0005 && t<.012*std::max(1.,1/ratio)+.004;}
            if(!attack)step=std::max(step,std::abs(out[i]-out[i-1]));
        }
        const auto level=[](const std::vector<float>& v,size_t at) {double sum=0;for(size_t i=at;i<at+960;++i)sum+=double(v[i])*v[i];return std::sqrt(sum/960);};
        for(size_t at=7200;at+960<=out.size();at+=240) {least=std::min(least,level(out,at));without=std::min(without,level(before,at));}
        // The steepest the five partials of the highest note add up to.
        const double steepest=.3*5*2*Pi*196/Rate*ratio;
        std::cout<<"PITCH held, window "<<window<<", "<<semitones<<" semitones: largest step "<<step<<" of "<<steepest<<", lowest level "<<least<<", not held "<<without<<"\n";
        check(step<steepest*1.1,"no step");check(least>.8*without,"no hole");
    }
}
void holdingChangesWithoutAClick() {
    std::cout<<"TEST holding the attacks or not, changed while a note rings, makes no step and no hole\n";
    for(const double window:Windows)for(const double semitones:AllShifts) {
        Player player(Json::array({block(semitones,window)}));player.play(sine(220,.5));std::vector<float> out;
        for(size_t k=0;k<20;++k) {
            player.set(settings(semitones,window,100,k%2==0));const auto part=player.play(sine(220,.05,.1,24000+2400*k));out.insert(out.end(),part.begin(),part.end());
        }
        float step=0;for(size_t i=1;i<out.size();++i)step=std::max(step,std::abs(out[i]-out[i-1]));
        double least=1;for(size_t at=0;at+1200<=out.size();at+=240) {double sum=0;for(size_t i=at;i<at+1200;++i)sum+=double(out[i])*out[i];least=std::min(least,std::sqrt(sum/1200));}
        const double steepest=.1*2*Pi*220/Rate*std::pow(2.,semitones/12);
        std::cout<<"PITCH holding changed, window "<<window<<", "<<semitones<<" semitones: largest step "<<step<<" of "<<steepest<<", lowest level "<<least<<"\n";
        check(step<steepest*1.6,"no step");check(least>.07*.5,"no hole");
    }
}
void heldWithoutShiftNothingChanges() {
    std::cout<<"TEST without transposition, holding the attack changes nothing, and never the delay declared\n";
    const auto in=plucked({.1,.35,.6},1);
    for(const double window:Windows) {
        Player held(Json::array({aligned(0,window)})),plain(Json::array({block(0,window)}));
        check(held.declared()==plain.declared() && Player(Json::array({aligned(-5,window)})).declared()==plain.declared(),"the same delay declared");
        check(held.play(in)==plain.play(in),"the same samples");
    }
}
void heldASectionStaysTogether() {
    std::cout<<"TEST in a parallel section, a held attack falls on the other lanes' own\n";
    const auto in=plucked({.3},.8);
    for(const double semitones:{-12.,-5.,7.})for(const double window:{30.,60.}) {
        const auto of=[&](bool first) {
            const Json quiet{{"lane.mute",1}};
            return attacks(Player(Json::array({section(Json::array({lane("a",Json::array({aligned(semitones,window)}),first ? Json::object() : quiet),lane("dry",Json::array(),first ? quiet : Json::object())}))})).play(in),.1,1);
        };
        const auto shifted=of(true),dry=of(false);check(shifted.size()==1 && dry.size()==1,"both lanes are heard");
        const double off=(shifted[0]-dry[0])*1000;std::cout<<"PITCH held in a section, window "<<window<<", "<<semitones<<" semitones: "<<off<<" ms from the dry lane\n";
        check(std::abs(off)<1,"together");
    }
}
void aWindowNeedsAPlan() {
    std::cout<<"TEST a change of window needs a new plan, since it changes the delay; a setting missing or out of range is refused\n";
    Handle e;ok(namplivi_offline(e.h,Rate,128));load(e.h,Json::array({block(-5)}),1);
    const auto update=[&](const Json& parameters) {return ::parameters(e.h,Json::array({Json{{"id","pitch"},{"parameters",parameters}}}),1);};
    check(update(settings(-4,30,80))==NAMPLIVI_OK && update(settings(-4,40,80))==NAMPLIVI_ERROR,"the window alone is refused");
    const auto refused=[](const Json& parameters) {Handle h;ok(namplivi_offline(h.h,Rate,128));ok(namplivi_cancel(h.h,1));return submit(h.h,Json::array({node(parameters)}),1)==NAMPLIVI_ERROR;};
    for(const Json& wrong:{settings(-24.5),settings(25),settings(0,25),settings(0,30,101),Json{{"pitch.semitones",0}},Json{{"pitch.semitones",0},{"pitch.window.ms",30},{"pitch.mix.percent",100},{"pitch.attack.aligned",.5}}})check(refused(wrong),"refused");
}
}
void pitchTests(const Json& manifest) {
    pitchtest::givesTheNoteAskedFor();pitchtest::withoutShiftItIsItsDeclaredDelay();pitchtest::transposedItsDelayStaysAroundTheDeclaredOne();pitchtest::anAttackComesAtOnce();
    pitchtest::sectionsCountItsDelay(manifest);pitchtest::changesMakeNoClickAndNoHole();pitchtest::aWindowNeedsAPlan();
    pitchtest::raisedWhileItCrossesItReadsOnlySoundReceived();
    pitchtest::uncheckedNothingChanges();pitchtest::heldWithoutShiftNothingChanges();pitchtest::heldAnAttackComesAtTheDeclaredDelay();
    pitchtest::heldAnAttackIsHeardOnce();pitchtest::heldThereIsNoClickAndNoHole();pitchtest::holdingChangesWithoutAClick();pitchtest::heldASectionStaysTogether();
}
