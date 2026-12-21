// The tuner through the engine's C API: the note it locks and its deviation, its reference tone
// alone, over the dry guitar or over the chain, the emergency mute that silences the tone, settings it
// refuses, no allocation while it plays, and a render that the tuner turned off leaves identical
// to the bit.
#include "levels.h"
namespace tunertest {
constexpr double Rate=48000;
constexpr uint32_t Block=128;

// The application's defaults (namplivi-core's tuner descriptors) but for the threshold of a cent,
// with the tuner on or off and `under` under its tone.
enum Under : uint32_t { Chain=0, DryInput=1, Nothing=2 };
NampliviTunerSettings settings(bool on,Under under) {
    NampliviTunerSettings s{};
    s.size=sizeof(s);s.enabled=on;s.under=under;s.wave=1;
    s.referenceHz=440;s.thresholdCents=1;s.hysteresisMs=100;
    s.toneDb=-18;s.baseDb=-12;s.octaveOneDb=-8;s.octaveTwoDb=-6;
    return s;
}
// The tone's level that the two tests below count their expected levels from.
constexpr double LoudToneDb=-6;

// Stands in for a guitar string at `hz`, `frames` long from `start`: a steady sum of the fundamental
// and two exact harmonics, with no attack, decay or inharmonicity, and no measure of a real string
// behind it. It drives the C API's contract (lock, tone, mute); the accuracy on real strings is
// tuner_tests' check on recordings.
std::vector<float> string(double hz,size_t start,size_t frames) {
    std::vector<float> out(frames);
    for(size_t i=0;i<frames;++i) {
        const double w=2*3.14159265358979323846*hz*double(start+i)/Rate;
        out[i]=float(.2*(std::sin(w)+.5*std::sin(2*w)+.25*std::sin(3*w))/1.75);
    }
    return out;
}

NampliviTunerReading reading(uint64_t h) {
    NampliviTunerReading r{};ok(namplivi_tuner_poll(h,&r,sizeof(r)));return r;
}

// Plays `hz` at the device's pace, block after block, until the tuner locks a note or `limit`
// passes; returns what was heard out of the engine meanwhile.
std::vector<float> playUntilLocked(uint64_t h,double hz,std::chrono::milliseconds limit) {
    std::vector<float> heard;size_t at=0;
    const auto until=std::chrono::steady_clock::now()+limit;
    while(!reading(h).locked && std::chrono::steady_clock::now()<until) {
        const auto out=render(h,string(hz,at,1024));at+=1024;
        heard.insert(heard.end(),out.begin(),out.end());
        std::this_thread::sleep_for(std::chrono::microseconds(21333));
    }
    return heard;
}

float peak(const std::vector<float>& v,size_t from=0) {
    float p=0;for(size_t i=from;i<v.size();++i)p=std::max(p,std::abs(v[i]));return p;
}

// A chain that all but silences the guitar: a gain block at -60 dB.
Json quiet() {
    return Json::array({{{"id","g"},{"kind",0},{"processor",1},{"bypassed",false},{"parameters",{{"gain.db",-60}}}}});
}

void locksTheNoteAndPlaysItsTone() {
    std::cout<<"TEST the tuner locks the note played, measures its deviation and plays its tone over the dry guitar\n";
    Handle e;ok(namplivi_offline(e.h,Rate,Block));load(e.h,quiet(),1);ok(namplivi_mute(e.h,0));
    check(namplivi_features()&NAMPLIVI_FEATURE_TUNER,"the engine says it runs a tuner");
    check(NAMPLIVI_FEATURE_TUNER!=NAMPLIVI_FEATURE_COREAUDIO,"the tuner's bit is its own");
    const auto before=render(e.h,string(110,0,4096));
    check(peak(before)<.001f,"the quiet chain before the tuner");
    auto on=settings(true,DryInput);on.toneDb=LoudToneDb;ok(namplivi_tuner(e.h,&on,sizeof(on)));
    // A2 twelve cents sharp: beyond eight thresholds of a cent by more than the reading strays,
    // so that no octave joins the tone.
    const double sharp=110*std::pow(2.0,12/1200.0);
    playUntilLocked(e.h,sharp,std::chrono::seconds(5));
    const auto r=reading(e.h);
    std::cout<<"TUNER note="<<r.note<<" cents="<<r.cents<<" locks="<<r.locks<<"\n";
    check(r.locked && r.note==45,"A2 locked");
    check(std::abs(r.cents-12)<1,"twelve cents sharp, within a cent");
    // Beyond eight thresholds: the base note alone, -6 dB and -12 dB, 0.125.
    const auto heard=render(e.h,string(sharp,0,48000));
    std::cout<<"TUNER dry and tone peak="<<peak(heard,24000)<<std::endl;
    check(peak(heard,24000)>.2f,"the dry guitar and the tone are heard in place of the quiet chain");
    auto chain=settings(true,Chain);chain.toneDb=LoudToneDb;ok(namplivi_tuner(e.h,&chain,sizeof(chain)));
    const auto tone=render(e.h,string(sharp,0,48000));
    std::cout<<"TUNER chain and tone peak="<<peak(tone,24000)<<" cents="<<reading(e.h).cents<<std::endl;
    check(std::abs(peak(tone,24000)-.125f)<.01f,"the tone over the quiet chain");
    check(poll(e.h).rtAllocations==0 && poll(e.h).faults==0,"the tuner renders without allocation or fault");
    ok(namplivi_mute(e.h,1));
    const auto muted=render(e.h,string(sharp,0,4096));
    check(peak(muted)==0,"the emergency mute silences the tone at once");
    ok(namplivi_mute(e.h,0));
    auto off=settings(false,DryInput);ok(namplivi_tuner(e.h,&off,sizeof(off)));
    const auto after=render(e.h,string(sharp,0,4096));
    check(peak(after,1024)<.001f,"off: the quiet chain alone again");
    ok(namplivi_tuner(e.h,&on,sizeof(on)));
    check(!reading(e.h).locked,"a new start forgets the last note");
    ok(namplivi_tuner(e.h,&off,sizeof(off)));
}

// The level of `x` at `hz`, over whole seconds: 1 for a sine of amplitude 1.
double levelAt(const std::vector<float>& x,double hz) {
    double re=0,im=0;
    for(size_t i=0;i<x.size();++i) {
        const double w=2*3.14159265358979323846*hz*double(i)/Rate;re+=x[i]*std::cos(w);im+=x[i]*std::sin(w);
    }
    return 2*std::sqrt(re*re+im*im)/double(x.size());
}

// The guitar plays nearly half a semitone off its note, so that its own pitch and the tone's are
// told apart in the output, each measured over two whole seconds.
void playsWhatIsChosenUnderItsTone() {
    std::cout<<"TEST the tone is heard alone, over the dry guitar or over the chain, as chosen, at once, and the chain comes back when the tuner stops\n";
    const double Guitar=113,Tone=110;
    const auto plan=Json::array({{{"id","g"},{"kind",0},{"processor",1},{"bypassed",false},{"parameters",{{"gain.db",-12}}}}});
    Handle e;ok(namplivi_offline(e.h,Rate,Block));load(e.h,plan,1);ok(namplivi_mute(e.h,0));
    const auto guitar=string(Guitar,0,size_t(2*Rate));
    const double dry=levelAt(guitar,Guitar);
    render(e.h,guitar); // Past the ramps.
    const double chain=levelAt(render(e.h,guitar),Guitar);
    check(std::abs(chain/dry-std::pow(10.0,-12/20.0))<.01,"the chain alone, 12 dB down");
    auto set=[&](bool on,Under under) {
        auto s=settings(on,under);s.wave=2;s.toneDb=LoudToneDb;s.octaveOneDb=s.octaveTwoDb=-60;ok(namplivi_tuner(e.h,&s,sizeof(s)));
    };
    set(true,Nothing);
    playUntilLocked(e.h,Guitar,std::chrono::seconds(5));
    const auto r=reading(e.h);
    check(r.locked && r.note==45,"A2 locked with the guitar out of the output");
    const double tone=std::pow(10.0,(LoudToneDb-12)/20.0);
    render(e.h,guitar); // Past the tone's glides.
    const std::vector<std::pair<Under,double>> choices{{Nothing,0.0},{DryInput,dry},{Chain,chain},{Nothing,0.0}};
    for(const auto& [under,guitarHeard] : choices) {
        set(true,under);
        // Measured from the first sample after the change, which is heard at once.
        const auto out=render(e.h,guitar);
        const double atGuitar=levelAt(out,Guitar),atTone=levelAt(out,Tone);
        std::cout<<"UNDER "<<uint32_t(under)<<" guitar="<<atGuitar<<" tone="<<atTone<<"\n";
        check(std::abs(atGuitar-guitarHeard)<.002,"the guitar is heard as chosen");
        check(std::abs(atTone-tone)<.003,"the reference tone is heard whatever the choice");
    }
    check(reading(e.h).locked,"the tuner still hears the note");
    ok(namplivi_mute(e.h,1));
    check(peak(render(e.h,guitar))==0,"the emergency mute silences the tone alone");
    ok(namplivi_mute(e.h,0));
    check(poll(e.h).rtAllocations==0 && poll(e.h).faults==0,"no allocation and no fault");
    set(false,Nothing);
    render(e.h,guitar);const auto back=render(e.h,guitar);
    check(std::abs(levelAt(back,Guitar)-chain)<.002 && levelAt(back,Tone)<.002,"the tuner off, the chain alone again");
}

void refusesSettingsItCannotPlay() {
    std::cout<<"TEST the tuner refuses settings that are not finite, or of the wrong size\n";
    Handle e;ok(namplivi_offline(e.h,Rate,Block));
    auto s=settings(true,Chain);s.referenceHz=std::numeric_limits<double>::quiet_NaN();
    check(namplivi_tuner(e.h,&s,sizeof(s))==NAMPLIVI_ERROR,"a reference that is not a number");
    s=settings(true,Chain);s.toneDb=std::numeric_limits<double>::infinity();
    check(namplivi_tuner(e.h,&s,sizeof(s))==NAMPLIVI_ERROR,"an infinite level");
    s=settings(true,Chain);s.referenceHz=0;
    check(namplivi_tuner(e.h,&s,sizeof(s))==NAMPLIVI_ERROR,"a reference of zero");
    s=settings(true,Chain);s.wave=4;
    check(namplivi_tuner(e.h,&s,sizeof(s))==NAMPLIVI_ERROR,"an unknown waveform");
    s=settings(true,Chain);s.under=3;
    check(namplivi_tuner(e.h,&s,sizeof(s))==NAMPLIVI_ERROR,"an unknown sound under the tone");
    s=settings(true,Chain);
    check(namplivi_tuner(e.h,&s,sizeof(s)-8)==NAMPLIVI_ERROR,"a size that is not the struct's");
    NampliviTunerReading r{};
    check(namplivi_tuner_poll(e.h,&r,sizeof(r)-8)==NAMPLIVI_ERROR,"a reading of the wrong size");
    const auto earlier=static_cast<uint32_t>(offsetof(NampliviTunerReading,played));
    check(namplivi_tuner_poll(e.h,&r,earlier)==NAMPLIVI_OK && r.size==earlier,"the reading as it was before the notes were told");
}

void offLeavesTheRenderIdentical() {
    std::cout<<"TEST the tuner turned off leaves the engine's render identical to the bit\n";
    const auto plan=Json::array({{{"id","g"},{"kind",0},{"processor",1},{"bypassed",false},{"parameters",{{"gain.db",-3.5}}}}});
    const auto input=string(196,0,48000);
    Handle never;ok(namplivi_offline(never.h,Rate,Block));load(never.h,plan,1);ok(namplivi_mute(never.h,0));
    Handle was;ok(namplivi_offline(was.h,Rate,Block));load(was.h,plan,1);ok(namplivi_mute(was.h,0));
    auto on=settings(true,Chain),off=settings(false,Chain);
    ok(namplivi_tuner(was.h,&on,sizeof(on)));ok(namplivi_tuner(was.h,&off,sizeof(off)));
    const auto a=render(never.h,input,{128,7,1000}),b=render(was.h,input,{128,7,1000});
    check(std::memcmp(a.data(),b.data(),a.size()*sizeof(float))==0,"identical to the bit");
    check(peak(a)>0,"the chain is heard");
}

// Both sides of what `h` gives of `input`.
std::pair<std::vector<float>,std::vector<float>> stereo(uint64_t h,const std::vector<float>& input) {
    std::vector<float> left(input.size()),right(input.size());
    for(size_t at=0;at<input.size();at+=1024) {
        const auto frames=uint32_t(std::min<size_t>(1024,input.size()-at));
        ok(namplivi_process_stereo(h,input.data()+at,left.data()+at,right.data()+at,frames));
    }
    return {left,right};
}
NampliviLevels outputLevels(uint64_t h) {
    NampliviLevels value{};ok(namplivi_levels(h,0,&value,sizeof(value)));return value;
}

// A chain driven far over its ceiling by a gain block at its +24 dB bound, and the tone at its
// bounds: the loudest waveform, every level at its top, the threshold at its widest so that both
// octaves join. A second engine that never ran a tuner hears the same guitar through the same
// chain, in the same blocks.
void theToneNeverGoesPastTheChainsCeiling() {
    std::cout<<"TEST the tone at its bounds never goes past the chain's ceiling, under each choice, and the levels stay the chain's\n";
    const auto plan=Json::array({{{"id","g"},{"kind",0},{"processor",1},{"bypassed",false},{"parameters",{{"gain.db",24}}}}});
    const float ceiling=float(namplivi::OutputCeiling);
    for(const Under under : {Chain,DryInput,Nothing}) {
        Handle with;ok(namplivi_offline(with.h,Rate,Block));load(with.h,plan,1);ok(namplivi_mute(with.h,0));
        Handle alone;ok(namplivi_offline(alone.h,Rate,Block));load(alone.h,plan,1);ok(namplivi_mute(alone.h,0));
        auto s=settings(true,under);
        s.wave=0;s.thresholdCents=10;s.toneDb=6;s.baseDb=0;s.octaveOneDb=0;s.octaveTwoDb=0;
        ok(namplivi_tuner(with.h,&s,sizeof(s)));
        size_t at=0;
        auto both=[&](size_t frames) {
            const auto in=string(110,at,frames);at+=frames;
            auto heard=stereo(with.h,in);stereo(alone.h,in);
            return heard;
        };
        const auto until=std::chrono::steady_clock::now()+std::chrono::seconds(5);
        while(!reading(with.h).locked && std::chrono::steady_clock::now()<until) {
            both(1024);std::this_thread::sleep_for(std::chrono::microseconds(21333));
        }
        check(reading(with.h).locked,"A2 locked");
        for(int k=0;k<24;++k)both(1024); // Past the tone's glides, and the octaves' 80 ms.
        const auto beforeWith=outputLevels(with.h),beforeAlone=outputLevels(alone.h);
        float highest=0;
        for(int k=0;k<48;++k) {
            const auto [left,right]=both(1024);
            highest=std::max({highest,peak(left),peak(right)});
        }
        const auto afterWith=outputLevels(with.h),afterAlone=outputLevels(alone.h);
        std::cout<<"CEILING under="<<uint32_t(under)<<" peak="<<highest<<" ceiling="<<ceiling
                 <<" clipped="<<afterWith.outputClipped-beforeWith.outputClipped<<"/"<<afterAlone.outputClipped-beforeAlone.outputClipped
                 <<" outputPeak="<<afterWith.outputPeak<<"/"<<afterAlone.outputPeak<<"\n";
        check(highest<=ceiling,"no sample past the chain's ceiling");
        check(highest>.9f*ceiling,"the tone is heard at its loudest");
        check(afterAlone.outputClipped>beforeAlone.outputClipped,"the chain alone is over its ceiling");
        if(under==Chain) {
            check(afterWith.outputClipped-beforeWith.outputClipped==afterAlone.outputClipped-beforeAlone.outputClipped,
                  "the chain's clipped frames, as without the tuner");
            check(afterWith.outputPeak==afterAlone.outputPeak,"the chain's peak, as without the tuner");
        } else {
            // The chain is not heard: nothing of the tone nor of the chain is counted.
            check(afterWith.outputClipped==beforeWith.outputClipped && afterWith.outputPeak==0,"nothing counted in place of the chain");
        }
        check(poll(with.h).faults==0,"no fault");
    }
}

// The level of the tone alone at the application's defaults, its guitar in tune so that both
// octaves join: the loudest it plays without a setting changed. Printed for each waveform, the
// sawtooth being the default.
void theToneAloneAtItsDefaults() {
    std::cout<<"TEST the level of the tone alone at the application's defaults\n";
    const char* names[]={"square","sawtooth","sine","triangle"};
    for(uint32_t wave=0;wave<4;++wave) {
        Handle e;ok(namplivi_offline(e.h,Rate,Block));load(e.h,quiet(),1);ok(namplivi_mute(e.h,0));
        auto s=settings(true,Nothing);s.wave=wave;s.thresholdCents=3;
        ok(namplivi_tuner(e.h,&s,sizeof(s)));
        playUntilLocked(e.h,110,std::chrono::seconds(5));
        check(reading(e.h).locked,"A2 locked");
        render(e.h,string(110,0,48000)); // Past the glides.
        const auto [left,right]=stereo(e.h,string(110,0,size_t(2*Rate)));
        double sum=0;float highest=0;
        for(size_t i=0;i<left.size();++i) {sum+=double(left[i])*left[i];highest=std::max({highest,std::abs(left[i]),std::abs(right[i])});}
        const double rms=std::sqrt(sum/double(left.size()));
        std::cout<<"TONE "<<names[wave]<<" toneDb="<<s.toneDb<<" peak="<<20*std::log10(highest)<<" dBFS rms="<<20*std::log10(rms)<<" dBFS\n";
        check(left==right,"the same tone on both sides");
        check(highest>0 && highest<=float(namplivi::OutputCeiling),"heard, under the ceiling");
    }
}

void tunerTests() {
    locksTheNoteAndPlaysItsTone();
    playsWhatIsChosenUnderItsTone();
    refusesSettingsItCannotPlay();
    offLeavesTheRenderIdentical();
    theToneNeverGoesPastTheChainsCeiling();
    theToneAloneAtItsDefaults();
}
}
