// The stereo widener through the engine: the lows stay the same on both sides, the highs come apart,
// and the two sides added up leave no hole. The right side alone comes late; a sound already in stereo
// keeps its two sides; at 0 % nothing changes.
#include "effects/stereo_widener.h"
namespace widenertest {
constexpr double Rate=48000,Pi=3.14159265358979323846;
Json settings(double width,double split) {return {{"widener.width.percent",width},{"widener.split.hz",split}};}
Json node(const Json& parameters) {return Json{{"id","wide"},{"kind",0},{"processor",10},{"bypassed",false},{"parameters",parameters}};}
Json block(double width,double split=130) {return node(settings(width,split));}
struct Stereo { std::vector<float> left,right; };
struct Player {
    Handle e;
    explicit Player(const Json& chain) {ok(namplivi_offline(e.h,Rate,128));load(e.h,chain,1);ok(namplivi_mute(e.h,0));play(std::vector<float>(1024,0));}
    Stereo play(const std::vector<float>& in) {
        Stereo out{std::vector<float>(in.size()),std::vector<float>(in.size())};
        for(size_t at=0;at<in.size();at+=4096)
            ok(namplivi_process_stereo(e.h,in.data()+at,out.left.data()+at,out.right.data()+at,static_cast<uint32_t>(std::min<size_t>(4096,in.size()-at))));
        const auto t=poll(e.h);check(t.faults==0 && t.rtAllocations==0,"the widener renders without fault or allocation");
        return out;
    }
    void set(double width,double split) {ok(::parameters(e.h,Json::array({Json{{"id","wide"},{"parameters",settings(width,split)}}}),1));}
};
Stereo through(const Json& chain,const std::vector<float>& in) {return Player(chain).play(in);}
std::vector<float> sine(double hz,double seconds,double level=.1) {
    std::vector<float> v(static_cast<size_t>(seconds*Rate));
    for(size_t i=0;i<v.size();++i)v[i]=static_cast<float>(level*std::sin(2*Pi*hz*double(i)/Rate));
    return v;
}
std::vector<float> noise(double seconds) {
    std::vector<float> v(static_cast<size_t>(seconds*Rate));uint32_t seed=7;
    for(auto& s:v) {seed=seed*1664525u+1013904223u;s=static_cast<float>((double(seed>>8)/8388608.0-1)*.1);}
    return v;
}
double rms(const std::vector<float>& v,size_t from=24000) {
    double sum=0;for(size_t i=from;i<v.size();++i)sum+=double(v[i])*v[i];return std::sqrt(sum/double(v.size()-from));
}
double db(double x) {return 20*std::log10(std::max(x,1e-12));}
std::vector<float> combined(const std::vector<float>& a,const std::vector<float>& b,float of) {
    std::vector<float> v(a.size());for(size_t i=0;i<v.size();++i)v[i]=(a[i]+of*b[i])/2;return v;
}
double correlation(const Stereo& s,size_t from=24000) {
    double lr=0,ll=0,rr=0;for(size_t i=from;i<s.left.size();++i) {lr+=double(s.left[i])*s.right[i];ll+=double(s.left[i])*s.left[i];rr+=double(s.right[i])*s.right[i];}
    return lr/std::sqrt(ll*rr);
}
// What lies within a band of the given width around `hz`: two band-passes in a row.
std::vector<float> bandOf(std::vector<float> v,double hz,double octaves) {
    const double w=2*Pi*hz/Rate,alpha=std::sin(w)*std::sinh(std::log(2.)/2*octaves*w/std::sin(w)),a0=1+alpha;
    for(int pass=0;pass<2;++pass) {
        double x1=0,x2=0,y1=0,y2=0;
        for(auto& s:v) {const double x=s,y=(alpha*(x-x2)+2*std::cos(w)*y1-(1-alpha)*y2)/a0;x2=x1;x1=x;y2=y1;y1=y;s=static_cast<float>(y);}
    }
    return v;
}
void lowsStayInTheCentre() {
    std::cout<<"TEST under the split, both sides give the same sound, at its level\n";
    for(const auto& [hz,split]:{std::pair{30.,130.},{82.,520.}})for(const double width:{60.,100.}) {
        const auto in=sine(hz,1.5);const auto out=through(Json::array({block(width,split)}),in);
        const double apart=db(rms(combined(out.left,out.right,-1))/rms(out.left)),level=db(rms(out.left)/rms(in));
        std::cout<<"WIDE "<<hz<<" Hz split at "<<split<<" Hz, width "<<width<<": the sides differ at "<<apart<<" dB, level "<<level<<" dB\n";
        check(apart< -40,"the same on both sides");check(std::abs(level)<.3,"at its level");
    }
}
void highsComeApart() {
    std::cout<<"TEST above the split, the sides no longer go together, at about the same level\n";
    const auto in=bandOf(noise(6),2000,3);
    for(const double width:{20.,60.,100.}) {
        const auto out=through(Json::array({block(width)}),in);const double together=correlation(out),left=db(rms(out.left)/rms(in)),right=db(rms(out.right)/rms(in));
        std::cout<<"WIDE highs, width "<<width<<": correlation "<<together<<", left "<<left<<" dB, right "<<right<<" dB\n";
        check(std::abs(together)<.15,"decorrelated");check(std::abs(left)<.1,"the left keeps its level");check(std::abs(right-1.5)<.2,"the right plays 1.5 dB louder");
    }
}
void theSumHasNoHole() {
    std::cout<<"TEST the two sides added up keep every third of an octave\n";
    const auto in=noise(12);
    for(const double width:{60.,100.}) {
        const auto out=through(Json::array({block(width)}),in);const auto sum=combined(out.left,out.right,1);
        double least=100,most=-100;
        for(double hz=31.25;hz<16000;hz*=std::pow(2.,1./3)) {
            const double level=db(rms(bandOf(sum,hz,1./3))/rms(bandOf(in,hz,1./3)));least=std::min(least,level);most=std::max(most,level);
        }
        std::cout<<"WIDE sum, width "<<width<<": from "<<least<<" to "<<most<<" dB\n";
        // Two unrelated sides, one 1.5 dB louder, add up 2.2 dB under one sound on both.
        check(least> -5.2 && most<1,"no band 3 dB under two unrelated sides");
    }
}
void theRightSideAloneIsLate() {
    std::cout<<"TEST the left side comes at once, the right one after the width's share of 24 ms\n";
    std::vector<float> in(9600,0);in[2400]=.5f;
    for(const double width:{25.,60.,100.}) {
        const auto out=through(Json::array({block(width)}),in);
        const auto arrival=[](const std::vector<float>& v) {
            // Where half the energy of the highs has come.
            const auto high=bandOf(v,3000,1);double all=0,sum=0;for(const float s:high)all+=double(s)*s;
            size_t at=0;while(at<high.size() && sum<all/2) {sum+=double(high[at])*high[at];++at;}return double(at)/Rate*1000;
        };
        const double apart=arrival(out.right)-arrival(out.left);
        std::cout<<"WIDE lag, width "<<width<<": "<<apart<<" ms\n";
        // The diffusion holds these highs back a little as well.
        check(std::abs(apart-width*.24)<.6,"the width's share of 24 ms");
    }
}
void aStereoSoundKeepsItsSides() {
    std::cout<<"TEST a sound on one side only stays on it\n";
    const auto in=noise(2);
    for(const double pan:{-1.,1.}) {
        const Json lane{{"id","lane"},{"kind",2},{"bypassed",false},{"parameters",{{"lane.pan",pan}}},{"children",Json::array()}};
        const Json side{{"id","side"},{"kind",1},{"bypassed",false},{"children",Json::array({lane})}};
        const auto out=through(Json::array({side,block(100)}),in);
        const auto& [full,empty]=pan<0 ? std::tie(out.left,out.right) : std::tie(out.right,out.left);
        std::cout<<"WIDE pan "<<pan<<": "<<db(rms(full)/rms(in))<<" dB, the other side "<<db(rms(empty)/rms(in))<<" dB\n";
        check(rms(empty)<1e-7,"nothing on the other side");check(db(rms(full)/rms(in))> -.2,"the sound on its own");
    }
}
void closedIsTheSoundItself() {
    std::cout<<"TEST at 0 %, the sound passes bit for bit on both sides, and so it does again once closed\n";
    const auto in=noise(1);const auto empty=through(Json::array(),in);
    const auto same=[](const Stereo& a,const Stereo& b) {return a.left==b.left && a.right==b.right;};
    check(same(through(Json::array({block(0)}),in),empty),"closed, the sound itself");
    Player wide(Json::array({block(60)})),reference(Json::array());
    check(!same(wide.play(in),reference.play(in)),"open, another sound");
    wide.set(0,130);wide.play(in);reference.play(in);
    check(same(wide.play(in),reference.play(in)),"closed again, the sound itself");
}
void changesMakeNoClick() {
    std::cout<<"TEST the width and the split turned from one end to the other make no step in a held note\n";
    const auto in=sine(440,.5);float steady=0;for(size_t i=1;i<in.size();++i)steady=std::max(steady,std::abs(in[i]-in[i-1]));
    Player wide(Json::array({block(0)}));auto before=wide.play(in);
    for(const auto& [width,split]:{std::pair{100.,130.},{1.,130.},{100.,32.5},{100.,520.},{0.,520.},{60.,130.},{0.,130.}}) {
        wide.set(width,split);const auto after=wide.play(in);float step=0;
        for(const auto& [old,now]:{std::pair{&before.left,&after.left},{&before.right,&after.right}}) {
            step=std::max(step,std::abs((*now)[0]-old->back()));for(size_t i=1;i<now->size();++i)step=std::max(step,std::abs((*now)[i]-(*now)[i-1]));
        }
        std::cout<<"WIDE to "<<width<<" %, "<<split<<" Hz: largest step "<<step<<", the note's own "<<steady<<"\n";
        // The late side is 1.5 dB louder, and higher for a moment while its delay shortens.
        check(step<steady*1.6f,"no step");before=after;
    }
}
void settingsAreChecked() {
    std::cout<<"TEST a plan without one of the two settings, or with one out of range, is refused\n";
    const auto refused=[](const Json& parameters) {
        Handle e;ok(namplivi_offline(e.h,Rate,128));ok(namplivi_cancel(e.h,1));return submit(e.h,Json::array({node(parameters)}),1)==NAMPLIVI_ERROR;
    };
    check(!refused(settings(60,130)),"the two are taken");
    for(const Json& wrong:{settings(-1,130),settings(101,130),settings(60,32),settings(60,521),Json{{"widener.width.percent",60}},Json{{"widener.split.hz",130}},
        Json{{"widener.width.percent",60},{"widener.wobble",1}}})check(refused(wrong),"refused");
}
}
void stereoWidenerTests() {
    widenertest::lowsStayInTheCentre();widenertest::highsComeApart();widenertest::theSumHasNoHole();widenertest::theRightSideAloneIsLate();
    widenertest::aStereoSoundKeepsItsSides();widenertest::closedIsTheSoundItself();widenertest::changesMakeNoClick();widenertest::settingsAreChecked();
}
