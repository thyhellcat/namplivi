// The modulation block through the engine: each type does what its circuit does, a dry setting
// leaves the sound untouched, the chorus types widen to two channels, and no setting, however
// extreme, renders anything but finite, bounded sound without allocating. The engine holds no
// default and no bound of a setting: a plan carries all eleven, bounded by the application.
#include "effects/modulation.h"
namespace modulationtest {
constexpr double Rate=48000;
constexpr double TwoPi=2*3.14159265358979323846;
// Every setting, at the values a new block gets in the application, its character settings at 0.
Json settingsWith(const Json& settings) {
    Json parameters={{"modulation.type",0},{"modulation.rate.hz",.8},{"modulation.depth.percent",50},{"modulation.mix.percent",50},
        {"modulation.feedback.percent",0},{"modulation.manual.ms",2},{"modulation.stages",0},{"modulation.width.percent",100},
        {"modulation.age.percent",0},{"modulation.drive.percent",0},{"modulation.compander.percent",0}};
    for(const auto& [key,value]:settings.items())parameters[key]=value;
    return parameters;
}
Json block(const Json& settings) {
    return {{"id","mod"},{"kind",0},{"processor",8},{"bypassed",false},{"parameters",settingsWith(settings)}};
}
std::vector<float> sine(double hz,double amplitude,double seconds) {
    std::vector<float> v(static_cast<size_t>(seconds*Rate));
    for(size_t i=0;i<v.size();++i)v[i]=static_cast<float>(amplitude*std::sin(TwoPi*hz*double(i)/Rate));
    return v;
}
struct Stereo { std::vector<float> left,right; };
// Through the engine, both sides of its bus; the engine's one block of delay taken off.
Stereo through(const Json& settings,const std::vector<float>& input) {
    Handle e;ok(namplivi_offline(e.h,Rate,128));load(e.h,Json::array({block(settings)}),1);ok(namplivi_mute(e.h,0));
    // The ramp in passes on silence first.
    std::vector<float> l(4096),r(4096),silence(4096,0);ok(namplivi_process_stereo(e.h,silence.data(),l.data(),r.data(),4096));
    auto padded=input;padded.resize(input.size()+128,0);
    Stereo out{std::vector<float>(padded.size()),std::vector<float>(padded.size())};
    for(size_t at=0;at<padded.size();at+=4096) {
        const auto n=static_cast<uint32_t>(std::min<size_t>(4096,padded.size()-at));
        ok(namplivi_process_stereo(e.h,padded.data()+at,out.left.data()+at,out.right.data()+at,n));
    }
    out.left.erase(out.left.begin(),out.left.begin()+128);out.right.erase(out.right.begin(),out.right.begin()+128);
    out.left.resize(input.size());out.right.resize(input.size());
    const auto t=poll(e.h);
    check(t.faults==0 && t.rtAllocations==0,"the modulation renders without fault or allocation");
    return out;
}
double rms(const std::vector<float>& v,size_t from,size_t to) {
    double sum=0;for(size_t i=from;i<to;++i)sum+=double(v[i])*v[i];return std::sqrt(sum/double(to-from));
}
double db(double x) { return 20*std::log10(std::max(x,1e-12)); }
// The level, in 10 ms windows, from `from` seconds on.
std::vector<double> envelope(const std::vector<float>& v,double from) {
    std::vector<double> e;const size_t w=480;
    for(size_t at=static_cast<size_t>(from*Rate);at+w<=v.size();at+=w)e.push_back(rms(v,at,at+w));
    return e;
}
double correlation(const std::vector<double>& a,const std::vector<double>& b) {
    const size_t n=std::min(a.size(),b.size());double ma=0,mb=0;
    for(size_t i=0;i<n;++i){ma+=a[i];mb+=b[i];}ma/=double(n);mb/=double(n);
    double ab=0,aa=0,bb=0;
    for(size_t i=0;i<n;++i){ab+=(a[i]-ma)*(b[i]-mb);aa+=(a[i]-ma)*(a[i]-ma);bb+=(b[i]-mb)*(b[i]-mb);}
    return ab/std::sqrt(aa*bb);
}
// The gain, in dB, of a steady sine at `hz` through `settings`, measured after 0.5 s.
double sineGain(const Json& settings,double hz) {
    const auto in=sine(hz,.1,1);const auto out=through(settings,in);
    return db(rms(out.left,24000,48000)/rms(in,24000,48000));
}

void dryIsUntouched() {
    std::cout<<"TEST a dry modulation leaves the sound as it is\n";
    const auto in=sine(440,.1,.5),expected=centred(in);
    for(int type:{0,1,2,3}) {
        const auto out=through({{"modulation.type",type},{"modulation.mix.percent",0}},in);
        float worst=0;for(size_t i=0;i<in.size();++i)worst=std::max({worst,std::abs(out.left[i]-expected[i]),std::abs(out.right[i]-expected[i])});
        std::cout<<"DRY type="<<type<<" worst difference="<<worst<<"\n";
        check(worst<1e-6f,"at a mix of 0 % the sound passes unchanged, on both sides");
    }
    const auto still=through({{"modulation.type",5},{"modulation.depth.percent",0}},in);
    float worst=0;for(size_t i=0;i<in.size();++i)worst=std::max(worst,std::abs(still.left[i]-expected[i]));
    check(worst<1e-6f,"an optical tremolo at a depth of 0 % changes nothing");
}
void defaultsKeepTheLevel() {
    std::cout<<"TEST at its usual settings, all wet, each type keeps a guitar's level\n";
    const auto in=sine(440,.1,1.5);
    for(int type=0;type<8;++type) {
        Handle e;ok(namplivi_offline(e.h,Rate,128));
        load(e.h,Json::array({block({{"modulation.type",type},{"modulation.mix.percent",100},{"modulation.depth.percent",type>=5 ? 0 : 50},
            {"modulation.age.percent",50},{"modulation.drive.percent",25},{"modulation.compander.percent",50}})}),1);
        ok(namplivi_mute(e.h,0));
        std::vector<float> l(in.size()),r(in.size());
        for(size_t at=0;at<in.size();at+=4096) {
            const auto n=static_cast<uint32_t>(std::min<size_t>(4096,in.size()-at));
            ok(namplivi_process_stereo(e.h,in.data()+at,l.data()+at,r.data()+at,n));
        }
        const double level=db(rms(l,24000,in.size())/rms(in,24000,in.size()));
        std::cout<<"LEVEL type="<<type<<" "<<level<<" dB\n";
        check(std::abs(level)<3,"the level stays within 3 dB");
    }
}
void chorusWidens() {
    std::cout<<"TEST the chorus spreads its voices from one channel to two, and Width brings them together\n";
    const auto in=sine(440,.1,1.5);
    const auto wide=through({{"modulation.type",0},{"modulation.mix.percent",100},{"modulation.depth.percent",100},{"modulation.rate.hz",1.5}},in);
    double difference=0;for(size_t i=24000;i<in.size();++i)difference=std::max(difference,double(std::abs(wide.left[i]-wide.right[i])));
    const double level=db(rms(wide.left,24000,in.size())/rms(in,24000,in.size()));
    std::cout<<"CHORUS sides differ by up to "<<difference<<", left at "<<level<<" dB\n";
    check(difference>.01,"the two voices differ from side to side");
    check(std::abs(level)<3,"the voices keep the level of the sound");
    const auto narrow=through({{"modulation.type",0},{"modulation.mix.percent",100},{"modulation.width.percent",0}},in);
    float apart=0;for(size_t i=0;i<in.size();++i)apart=std::max(apart,std::abs(narrow.left[i]-narrow.right[i]));
    check(apart<1e-6f,"at a width of 0 % both sides are the same");
    const auto three=through({{"modulation.type",1},{"modulation.mix.percent",100},{"modulation.depth.percent",100}},in);
    double spread=0;for(size_t i=24000;i<in.size();++i)spread=std::max(spread,double(std::abs(three.left[i]-three.right[i])));
    check(spread>.01,"the three-voice chorus spreads too");
}
void flangerCombs() {
    std::cout<<"TEST the flanger, still at 1 ms, cuts 500 Hz and passes 1 kHz\n";
    const Json still={{"modulation.type",2},{"modulation.depth.percent",0},{"modulation.manual.ms",1},{"modulation.mix.percent",50}};
    double notch=0;for(double hz=470;hz<=530;hz+=5)notch=std::min(notch,sineGain(still,hz));
    const double peak=sineGain(still,1000);
    std::cout<<"FLANGER notch="<<notch<<" dB, peak="<<peak<<" dB\n";
    check(notch< -20,"half a cycle of delay cancels the sound");
    check(std::abs(peak)<1.5,"a whole cycle adds it back at its level");
}
void phaserNotches() {
    std::cout<<"TEST the phaser's all-pass stages, mixed with the dry sound, cut notches\n";
    const Json still={{"modulation.type",3},{"modulation.depth.percent",0},{"modulation.mix.percent",50}};
    double notch=0,peak=-100;
    for(double hz=100;hz<3000;hz*=1.02) {const double g=sineGain(still,hz);notch=std::min(notch,g);peak=std::max(peak,g);}
    std::cout<<"PHASER deepest="<<notch<<" dB, highest="<<peak<<" dB\n";
    check(notch< -20,"a notch where the stages turn the sound over");
    check(peak> -1,"elsewhere the sound passes");
}
void vibratoBends() {
    std::cout<<"TEST the vibrato bends the pitch and keeps the level\n";
    const auto in=sine(1000,.1,1.5);
    const auto out=through({{"modulation.type",4},{"modulation.depth.percent",100},{"modulation.rate.hz",5}},in);
    std::vector<double> periods;double last=-1;
    for(size_t i=24001;i<out.left.size();++i)if(out.left[i-1]<0 && out.left[i]>=0) {
        const double at=double(i-1)+out.left[i-1]/(out.left[i-1]-out.left[i]);
        if(last>=0)periods.push_back(at-last);last=at;
    }
    const auto [shortest,longest]=std::minmax_element(periods.begin(),periods.end());
    const double level=db(rms(out.left,24000,in.size())/rms(in,24000,in.size()));
    std::cout<<"VIBRATO periods "<<*shortest<<".."<<*longest<<" samples, level "<<level<<" dB\n";
    check(*longest / *shortest>1.1,"the pitch rises and falls");
    check(std::abs(level)<1,"the level stays");
}
void tremolos() {
    std::cout<<"TEST the tremolos swing the level; the harmonic one swings lows and highs against each other\n";
    const auto in=sine(1000,.1,2);
    for(int kind:{0,1,2}) {
        const auto out=through({{"modulation.type",5+kind},{"modulation.depth.percent",100},{"modulation.rate.hz",4}},in);
        const auto e=envelope(out.left,.5);
        const auto [low,high]=std::minmax_element(e.begin(),e.end());
        std::cout<<"TREMOLO kind="<<kind<<" swing="<<db(*high / *low)<<" dB\n";
        check(db(*high / *low)>(kind==2 ? 6 : 12),"the level swings");
        check(*high<=.1*1.0001,"never above the sound's own level");
    }
    const Json harmonic={{"modulation.type",7},{"modulation.depth.percent",100},{"modulation.rate.hz",3}};
    const double r=correlation(envelope(through(harmonic,sine(120,.1,2)).left,.5),envelope(through(harmonic,sine(6000,.1,2)).left,.5));
    std::cout<<"HARMONIC lows against highs: correlation "<<r<<"\n";
    check(r< -.8,"the lows swell as the highs fade");
}
void extremesStayBounded() {
    std::cout<<"TEST every type at its extremes renders finite, bounded sound\n";
    std::vector<float> noise(96000);uint32_t seed=1;
    for(auto& s:noise){seed=seed*1664525u+1013904223u;s=static_cast<float>((double(seed>>8)/8388608.0-1)*.5);}
    for(int type=0;type<8;++type)for(double feedback:{-95.0,95.0}) {
        const auto out=through({{"modulation.type",type},{"modulation.depth.percent",100},{"modulation.rate.hz",10},
            {"modulation.feedback.percent",feedback},{"modulation.drive.percent",100},{"modulation.compander.percent",100},
            {"modulation.age.percent",100},{"modulation.mix.percent",100},{"modulation.stages",3},{"modulation.manual.ms",10}},noise);
        float peak=0;for(size_t i=0;i<out.left.size();++i)peak=std::max({peak,std::abs(out.left[i]),std::abs(out.right[i])});
        std::cout<<"EXTREME type="<<type<<" feedback="<<feedback<<" peak="<<peak<<"\n";
        check(std::isfinite(peak) && peak<8,"bounded");
    }
}
void typeChangeNeedsAPlanForChannels() {
    std::cout<<"TEST a change of type that changes the channels needs a new plan\n";
    Handle e;ok(namplivi_offline(e.h,Rate,128));load(e.h,Json::array({block({{"modulation.type",2}})}),1);
    const auto update=[](const Json& settings) {return Json::array({Json{{"id","mod"},{"parameters",settingsWith(settings)}}});};
    check(::parameters(e.h,update({{"modulation.type",0}}),1)==NAMPLIVI_ERROR,"a flanger fed mono cannot become a stereo chorus in place");
    check(::parameters(e.h,update({{"modulation.type",3}}),1)==NAMPLIVI_OK,"but it becomes a phaser, mono too");
}
void everySettingIsSent() {
    std::cout<<"TEST the engine assumes no modulation setting: a plan or an update without one is refused\n";
    const auto all=settingsWith({});
    for(const auto& [missing,unused]:all.items()) {
        auto settings=all;settings.erase(missing);
        Handle e;ok(namplivi_offline(e.h,Rate,128));ok(namplivi_cancel(e.h,1));
        check(submit(e.h,Json::array({Json{{"id","mod"},{"kind",0},{"processor",8},{"bypassed",false},{"parameters",settings}}}),1)==NAMPLIVI_ERROR,
            "a plan without one of the eleven settings is refused");
        load(e.h,Json::array({block({})}),2);
        check(::parameters(e.h,Json::array({Json{{"id","mod"},{"parameters",settings}}}),2)==NAMPLIVI_ERROR,
            "an update without one of the eleven settings is refused");
    }
}
void choicesAreRefusedOutsideTheirValues() {
    std::cout<<"TEST a type or a number of stages the engine does not have is refused; other values are the application's to bound\n";
    for(const Json& wrong:{Json{{"modulation.type",8}},Json{{"modulation.type",-1}},Json{{"modulation.type",1.5}},
        Json{{"modulation.stages",4}},Json{{"modulation.stages",-1}},Json{{"modulation.stages",1.5}}}) {
        Handle e;ok(namplivi_offline(e.h,Rate,128));ok(namplivi_cancel(e.h,1));
        check(submit(e.h,Json::array({block(wrong)}),1)==NAMPLIVI_ERROR,"refused in a plan");
        load(e.h,Json::array({block({{"modulation.type",2}})}),2);
        check(::parameters(e.h,Json::array({Json{{"id","mod"},{"parameters",settingsWith(wrong)}}}),2)==NAMPLIVI_ERROR,"refused in an update");
    }
}
// Stands for the modulation in the reservation's test: the engine library exports only its C API.
struct ModulationTestDouble final : namplivi::ProcessingNode {
    namplivi::Memory memory() const noexcept override {return namplivi::Memory::None;}
    namplivi::Tail tail(const namplivi::NodeParameters&,const namplivi::TailQuery&) const noexcept override{return {};}
    bool process(const namplivi::ProcessBlock&,const namplivi::NodeParameters&) noexcept override{return false;}
};
void memoryBudget() {
    std::cout<<"TEST each modulation reserves its memory, within the plan's and the instances' budgets; factory TEST DOUBLE\n";
    check(namplivi::modulationLineBytes({192000,128,2})<=namplivi::ModulationInstanceMemoryBytes,
        "the delay lines at the highest rate fit the instance's reservation");
    check(namplivi::ModulationMaximumPlanMemoryBytes==32*namplivi::ModulationInstanceMemoryBytes
        && namplivi::ModulationMaximumLiveMemoryBytes==2*namplivi::ModulationMaximumPlanMemoryBytes,"a plan of 32 blocks, two plans in flight");
    uint64_t planned=0;
    for(int i=0;i<32;++i)namplivi::admitModulationPlanMemory(planned);
    bool refused=false;try{namplivi::admitModulationPlanMemory(planned);}catch(const std::invalid_argument&){refused=true;}
    check(refused && planned==namplivi::ModulationMaximumPlanMemoryBytes,"a 33rd modulation in one plan is over budget");
    auto budget=std::make_shared<namplivi::ModulationMemoryBudget>();
    namplivi::NodeParameters initial{};
    const auto all=settingsWith({});
    for(const auto& [key,value]:all.items())initial[namplivi::modulationParameterSlot(key)]=value.get<double>();
    const auto create=[](const auto&,const auto&) {return std::make_unique<ModulationTestDouble>();};
    {
        std::vector<namplivi::PreparedModulation> live;
        for(int i=0;i<64;++i)live.push_back(namplivi::prepareModulation({48000,128,2},initial,budget,create));
        check(budget->used==namplivi::ModulationMaximumLiveMemoryBytes,"each instance holds its reservation");
        refused=false;try{namplivi::prepareModulation({48000,128,2},initial,budget,create);}catch(const std::invalid_argument&){refused=true;}
        check(refused,"one more than the instances' budget is refused");
    }
    check(budget->used==0,"the reservations are released with their instances");
    initial[namplivi::ModulationStagesIndex]=4;refused=false;
    try{namplivi::prepareModulation({48000,128,2},initial,budget,create);}catch(const std::invalid_argument&){refused=true;}
    check(refused && budget->used==0,"invalid settings reserve nothing");
}
}
void modulationTests() {
    modulationtest::dryIsUntouched();
    modulationtest::defaultsKeepTheLevel();
    modulationtest::chorusWidens();
    modulationtest::flangerCombs();
    modulationtest::phaserNotches();
    modulationtest::vibratoBends();
    modulationtest::tremolos();
    modulationtest::extremesStayBounded();
    modulationtest::typeChangeNeedsAPlanForChannels();
    modulationtest::everySettingIsSent();
    modulationtest::choicesAreRefusedOutsideTheirValues();
    modulationtest::memoryBudget();
    std::cout<<"PASS modulation\n";
}
