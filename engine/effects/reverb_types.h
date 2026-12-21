#pragma once
// The room, plate, spring and hall reverbs. Original code written from the published algorithms:
// J. Dattorro, "Effect Design, Part 1: Reverberator and Other Filters", JAES 1997 (the plate);
// a feedback delay network after Jot and Chaigne, 1991 (the room); V. Välimäki, J. Parker and
// J. S. Abel, "Parametric Spring Reverberation Effect", JAES 2010 (the spring);
// J. A. Moorer, "About This Reverberation Business", Computer Music Journal 1979, with a network after
// J. Stautner and M. Puckette, "Designing Multi-Channel Reverberators", Computer Music Journal 1982 (the hall).
// Each type renders one sample of a mono excitation into a left and a right output, in place in
// the storage the reverb hands it. No allocation, lock or call outside this file while processing.
#include "../reverb_contract.h"
#include "../tail.h"
#include <algorithm>
#include <array>
#include <cmath>
#include <numbers>

namespace namplivi::effects::reverbtypes {
struct DelayLine {
    double* data=nullptr;
    uint32_t length=0,position=0;
    double* attach(double* at,uint32_t size) noexcept {data=at;length=size;position=0;return at+size;}
    // The value written `delay` samples before the next write, 1 <= delay <= length.
    double read(uint32_t delay) const noexcept {
        uint32_t index=position+length-std::min(delay,length);
        if(index>=length)index-=length;
        return data[index];
    }
    double readFraction(double delay) const noexcept {
        const double whole=std::floor(delay);const double fraction=delay-whole;
        const auto first=static_cast<uint32_t>(whole);
        return read(first)+fraction*(read(first+1)-read(first));
    }
    void write(double value) noexcept {data[position]=value;if(++position==length)position=0;}
    void clear() noexcept {std::fill_n(data,length,0.);position=0;}
};
// (g + z^-N) / (1 + g z^-N) on the line's length.
inline double allpass(DelayLine& line,double input,double g) noexcept {
    const double delayed=line.read(line.length);
    const double inner=input-g*delayed;
    line.write(inner);
    return g*inner+delayed;
}
// A one-pole lowpass coefficient given at `reference` Hz, carried to `rate` with the same pole
// frequency: y = (1-c)x + c y.
inline double poleAt(double coefficient,double reference,double rate) noexcept {
    return coefficient<=0 ? 0 : std::pow(coefficient,reference/rate);
}
inline bool finite(double a,double b) noexcept {return std::isfinite(a) && std::isfinite(b);}

class Plate {
    static double tankGain(double decayPercent) noexcept {return .25+.72*decayPercent/100;}
    std::array<DelayLine,4> diffusers;
    std::array<DelayLine,2> modulated;
    // d, e, f: left first delay, allpass, second delay; a, b, c: the same on the right.
    DelayLine d,e,f,a,b,c;
    double excursion=0,bandwidth=0,damping=0,decay=.5,diffusion=.5;
    double inputLowpass=0,leftLowpass=0,rightLowpass=0,phase=0,phaseStep=0;
    std::array<double,2> modulatedCentres{};
    // Dattorro's output taps at his rate, left then right, in the order render reads them.
    static constexpr std::array<uint32_t,14> TapReferences{266,2974,1913,1996,1990,187,1066,353,3627,1228,2673,2111,335,121};
    std::array<uint32_t,14> taps{};
public:
    double* attach(double* at,const ReverbLayout& l,double rate) noexcept {
        for(size_t i=0;i<4;++i)at=diffusers[i].attach(at,l.plateDiffusers[i]);
        for(size_t i=0;i<2;++i) {
            at=modulated[i].attach(at,l.plateModulated[i]);
            modulatedCentres[i]=std::floor(PlateModulated[i]*l.plateScale);
        }
        at=d.attach(at,l.plateTank[0]);at=e.attach(at,l.plateTank[1]);at=f.attach(at,l.plateTank[2]);
        at=a.attach(at,l.plateTank[3]);at=b.attach(at,l.plateTank[4]);at=c.attach(at,l.plateTank[5]);
        excursion=l.plateExcursion;
        for(size_t i=0;i<taps.size();++i)taps[i]=std::max<uint32_t>(1,static_cast<uint32_t>(std::floor(TapReferences[i]*l.plateScale)));
        bandwidth=poleAt(.0005,PlateReferenceRate,rate);
        phaseStep=2*std::numbers::pi/rate; // One cycle a second.
        return at;
    }
    void configure(double decayPercent,double dampingPercent,double rate) noexcept {
        decay=tankGain(decayPercent);
        diffusion=std::clamp(decay+.15,.25,.5);
        damping=poleAt(.6*dampingPercent/100,PlateReferenceRate,rate);
    }
    // Half the tank, one modulated allpass, two delays and one allpass, multiplies the sound by its
    // gain twice.
    double tailSeconds(double decayPercent,double fallDb,double rate) const noexcept {
        const double half=std::max(modulatedCentres[0]+excursion+d.length+e.length+f.length,modulatedCentres[1]+excursion+a.length+b.length+c.length);
        return loopSeconds(tankGain(decayPercent)*tankGain(decayPercent),half/rate,fallDb);
    }
    void clear() noexcept {
        for(auto& line:diffusers)line.clear();
        for(auto& line:modulated)line.clear();
        for(auto* line:{&d,&e,&f,&a,&b,&c})line->clear();
        inputLowpass=leftLowpass=rightLowpass=phase=0;
    }
    bool render(double input,double& left,double& right) noexcept {
        inputLowpass=(1-bandwidth)*input+bandwidth*inputLowpass;
        double x=inputLowpass;
        x=allpass(diffusers[0],x,.75);x=allpass(diffusers[1],x,.75);
        x=allpass(diffusers[2],x,.625);x=allpass(diffusers[3],x,.625);
        const double leftIn=x+decay*c.read(c.length),rightIn=x+decay*f.read(f.length);
        phase+=phaseStep;if(phase>=2*std::numbers::pi)phase-=2*std::numbers::pi;
        const double sweep[2]{excursion*std::sin(phase),excursion*std::cos(phase)};
        const double ins[2]{leftIn,rightIn};double outs[2];
        for(size_t i=0;i<2;++i) {
            // A modulated allpass of coefficient -0.7: Dattorro's decay diffusion 1.
            auto& line=modulated[i];
            const double delayed=line.readFraction(modulatedCentres[i]+sweep[i]);
            const double inner=ins[i]+.7*delayed;
            line.write(inner);outs[i]=-.7*inner+delayed;
        }
        d.write(outs[0]);
        leftLowpass=(1-damping)*d.read(d.length)+damping*leftLowpass;
        f.write(allpass(e,decay*leftLowpass,diffusion));
        a.write(outs[1]);
        rightLowpass=(1-damping)*a.read(a.length)+damping*rightLowpass;
        c.write(allpass(b,decay*rightLowpass,diffusion));
        left=.6*(a.read(taps[0])+a.read(taps[1])-b.read(taps[2])+c.read(taps[3])
            -d.read(taps[4])-e.read(taps[5])-f.read(taps[6]));
        right=.6*(d.read(taps[7])+d.read(taps[8])-e.read(taps[9])+f.read(taps[10])
            -a.read(taps[11])-b.read(taps[12])-c.read(taps[13]));
        return finite(left,right) && finite(leftLowpass,rightLowpass);
    }
};

// Eight lines fed back through an orthonormal Hadamard matrix, each losing 60 dB in the same time and
// its highs through a lowpass; the room's and the hall's tail.
class Network {
    // Output signs of the eight lines, left and right, and of their excitation.
    static constexpr std::array<double,8> LeftSigns{1,1,-1,1,-1,-1,1,-1},RightSigns{1,-1,1,1,-1,1,-1,-1},
        InputSigns{1,-1,1,-1,1,-1,1,-1};
    std::array<DelayLine,8> lines;
    std::array<double,8> gains{},lowpass{};
    double damping=0;
public:
    double* attach(double* at,const std::array<uint32_t,8>& lengths) noexcept {
        for(size_t i=0;i<8;++i)at=lines[i].attach(at,lengths[i]);
        return at;
    }
    void configure(double seconds,double dampingPercent,double rate) noexcept {
        for(size_t i=0;i<8;++i)gains[i]=std::pow(10.,-3.*lines[i].length/(seconds*rate));
        damping=poleAt(.7*dampingPercent/100,48000,rate);
    }
    uint32_t longest() const noexcept {uint32_t most=0;for(const auto& line:lines)most=std::max(most,line.length);return most;}
    void clear() noexcept {for(auto& line:lines)line.clear();lowpass={};}
    bool render(double feed,double& left,double& right) noexcept {
        std::array<double,8> z;
        for(size_t i=0;i<8;++i)z[i]=lines[i].read(lines[i].length);
        left=right=0;
        for(size_t i=0;i<8;++i) {left+=LeftSigns[i]*z[i];right+=RightSigns[i]*z[i];}
        // The matrix, in place.
        for(size_t span=1;span<8;span*=2)for(size_t i=0;i<8;i+=2*span)for(size_t j=i;j<i+span;++j) {
            const double sum=z[j]+z[j+span],difference=z[j]-z[j+span];z[j]=sum;z[j+span]=difference;
        }
        for(size_t i=0;i<8;++i) {
            lowpass[i]=(1-damping)*(z[i]/std::sqrt(8.))+damping*lowpass[i];
            const double stored=InputSigns[i]*feed+gains[i]*lowpass[i];
            if(!std::isfinite(stored))return false;
            lines[i].write(stored);
        }
        return true;
    }
};

class Room {
    // The seconds in which the sound falls 60 dB.
    static double decayTime(double decayPercent) noexcept {return .2*std::pow(10.,decayPercent/100);}
    struct Tap {double ms,left,right;};
    static constexpr std::array<Tap,8> Taps{{{4.3,.84,.70},{7.1,.72,.80},{11.9,.62,.55},{15.3,.50,.58},
        {19.7,.42,.38},{24.1,.33,.36},{29.3,.26,.24},{35.9,.19,.21}}};
    DelayLine early;
    Network network;
    std::array<uint32_t,8> tapSamples{};
    uint32_t predelay=1;
public:
    double* attach(double* at,const ReverbLayout& l,double rate) noexcept {
        at=early.attach(at,l.roomEarly);
        at=network.attach(at,l.roomLines);
        for(size_t i=0;i<8;++i)tapSamples[i]=reverbSamples(Taps[i].ms,rate);
        predelay=reverbSamples(RoomPredelayMs,rate);
        return at;
    }
    void configure(double decayPercent,double dampingPercent,double rate) noexcept {
        network.configure(decayTime(decayPercent),dampingPercent,rate);
    }
    // The early reflections, then every line at the same rate, 60 dB in the decay time.
    double tailSeconds(double decayPercent,double fallDb,double rate) const noexcept {
        return (early.length+double(network.longest()))/rate+decayTime(decayPercent)*std::max(0.,fallDb)/60;
    }
    void clear() noexcept {early.clear();network.clear();}
    bool render(double input,double& left,double& right) noexcept {
        double earlyLeft=0,earlyRight=0;
        for(size_t i=0;i<8;++i) {
            const double value=early.read(tapSamples[i]);
            earlyLeft+=Taps[i].left*value;earlyRight+=Taps[i].right*value;
        }
        const double feed=.5*early.read(predelay);
        early.write(input);
        double lateLeft=0,lateRight=0;
        if(!network.render(feed,lateLeft,lateRight))return false;
        left=.5*earlyLeft+.35*lateLeft;right=.5*earlyRight+.35*lateRight;
        return finite(left,right);
    }
};

// Moorer's reverberator: early reflections, which with the direct sound feed a recirculating part
// whose first echo comes as they end. His six parallel combs leave a guitar's attacks a rattle of
// separate echoes: the network, behind the diffusers, is dense within a tenth of a second.
class Hall {
    // The seconds in which the sound falls 60 dB: a concert hall's 2 s at half decay.
    static double decayTime(double decayPercent) noexcept {return .8*std::pow(6.25,decayPercent/100);}
    // Moorer's nineteen taps, the direct sound apart, from the geometry of Boston Symphony Hall.
    struct Tap {double ms,gain;};
    static constexpr std::array<Tap,18> Taps{{{4.3,.841},{21.5,.504},{22.5,.491},{26.8,.379},{27.0,.380},{29.8,.346},
        {45.8,.289},{48.5,.272},{57.2,.192},{58.7,.193},{59.5,.217},{61.2,.181},{70.7,.180},{70.8,.181},{72.6,.176},
        {74.1,.142},{75.3,.167},{HallLastReflectionMs,.134}}};
    // The tail against the reflections: its level carries on from theirs.
    static constexpr double LateGain=.3;
    static constexpr std::array<double,4> Diffusions{.75,.75,.625,.625};
    DelayLine early,onset;
    std::array<DelayLine,4> diffusers;
    Network network;
    // The right side's reflections come later by a small share: alike to the ear, and unlike the left's.
    std::array<uint32_t,18> leftSamples{},rightSamples{};
public:
    double* attach(double* at,const ReverbLayout& l,double rate) noexcept {
        at=early.attach(at,l.hallEarly);at=onset.attach(at,l.hallOnset);
        for(size_t i=0;i<4;++i)at=diffusers[i].attach(at,l.plateDiffusers[i]);
        for(size_t i=0;i<Taps.size();++i) {
            leftSamples[i]=reverbSamples(Taps[i].ms,rate);rightSamples[i]=reverbSamples(Taps[i].ms*HallRightSpread,rate);
        }
        return network.attach(at,l.hallLines);
    }
    void configure(double decayPercent,double dampingPercent,double rate) noexcept {
        network.configure(decayTime(decayPercent),dampingPercent,rate);
    }
    // The reflections, which feed the tail as they come, then the diffusers, then the network. A
    // diffuser of coefficient g holds a sound back (1+g)/(1-g) times its length at most. A steady
    // sound builds the network's eight lines up over its level, from which it then falls.
    double tailSeconds(double decayPercent,double fallDb,double rate) const noexcept {
        double held=early.length+onset.length+network.longest();
        for(size_t i=0;i<4;++i)held+=(1+Diffusions[i])/(1-Diffusions[i])*diffusers[i].length;
        double fed=1;
        for(const auto& tap:Taps)fed+=tap.gain*tap.gain;
        const double kept=std::pow(10.,-6.*network.longest()/(decayTime(decayPercent)*rate));
        const double built=std::max(1.,LateGain*std::sqrt(8*fed/(1-kept)));
        return held/rate+decayTime(decayPercent)*std::max(0.,fallDb+tailDecibels(built))/60;
    }
    void clear() noexcept {early.clear();onset.clear();for(auto& line:diffusers)line.clear();network.clear();}
    bool render(double input,double& left,double& right) noexcept {
        double earlyLeft=0,earlyRight=0;
        for(size_t i=0;i<Taps.size();++i) {
            earlyLeft+=Taps[i].gain*early.read(leftSamples[i]);earlyRight+=Taps[i].gain*early.read(rightSamples[i]);
        }
        early.write(input);
        double x=onset.read(onset.length);
        onset.write(input+earlyLeft);
        for(size_t i=0;i<4;++i)x=allpass(diffusers[i],x,Diffusions[i]);
        double lateLeft=0,lateRight=0;
        if(!network.render(x,lateLeft,lateRight))return false;
        left=earlyLeft+LateGain*lateLeft;right=earlyRight+LateGain*lateRight;
        return finite(left,right);
    }
};

class Spring {
    // The seconds in which the sound falls 60 dB, the allpasses apart.
    static double decayTime(double decayPercent) noexcept {return .6*std::pow(6.,decayPercent/100);}
    static double dampingPole(double dampingPercent,double rate) noexcept {return poleAt(.6*dampingPercent/100,48000,rate);}
    struct Biquad {
        double b0=0,b1=0,b2=0,a1=0,a2=0,z1=0,z2=0;
        void lowpass(double hz,double q,double rate) noexcept {
            const double w=2*std::numbers::pi*std::min(hz,.45*rate)/rate,alpha=std::sin(w)/(2*q),cw=std::cos(w),a0=1+alpha;
            b0=(1-cw)/2/a0;b1=(1-cw)/a0;b2=b0;a1=-2*cw/a0;a2=(1-alpha)/a0;
        }
        double run(double x) noexcept {const double y=b0*x+z1;z1=b1*x-a1*y+z2;z2=b2*x-a2*y;return y;}
    };
    struct Network {
        DelayLine low,high;
        double* stages=nullptr; // SpringStages lines of springStretch samples, one shared position.
        std::array<double,SpringHighStages> highStates{};
        std::array<Biquad,2> smoothing;
        double lowpass=0,gainLow=0,gainHigh=0;
    };
    std::array<Network,2> networks;
    uint32_t channels=1,stretch=1,position=0;
    double damping=0;
    static constexpr double Dispersion=.75,HighDispersion=-.6;
public:
    double* attach(double* at,const ReverbLayout& l,double rate,uint32_t count) noexcept {
        channels=count;stretch=l.springStretch;
        for(uint32_t c=0;c<channels;++c) {
            auto& n=networks[c];
            at=n.low.attach(at,l.springLow[c]);at=n.high.attach(at,l.springHigh[c]);
            n.stages=at;at+=uint64_t(SpringStages)*stretch;
            // A fourth-order lowpass at the transition: the stretched allpasses repeat above it.
            n.smoothing[0].lowpass(SpringTransitionHz,.54,rate);n.smoothing[1].lowpass(SpringTransitionHz,1.31,rate);
        }
        return at;
    }
    void configure(double decayPercent,double dampingPercent,double rate) noexcept {
        const double seconds=decayTime(decayPercent);
        for(uint32_t c=0;c<channels;++c) {
            auto& n=networks[c];
            n.gainLow=std::pow(10.,-3.*n.low.length/(seconds*rate));
            n.gainHigh=std::pow(10.,-3.*n.high.length/(.6*seconds*rate));
        }
        damping=dampingPole(dampingPercent,rate);
    }
    // The loop of the chirps outlasts that of the highs: its allpasses hold each frequency back by a
    // delay of its own, and the one held back longest, and damped least, dies away last.
    double tailSeconds(double decayPercent,double dampingPercent,double fallDb,double rate) const noexcept {
        const double pole=dampingPole(dampingPercent,rate);
        double slowest=0,pass=0;
        for(uint32_t c=0;c<channels;++c)for(int i=0;i<=32;++i) {
            // `turn` is the stretched allpasses' own angle: half a turn at the transition.
            const double turn=std::numbers::pi*i/32,w=turn/stretch,length=networks[c].low.length;
            const double held=SpringStages*stretch*(1-Dispersion*Dispersion)/(1+Dispersion*Dispersion+2*Dispersion*std::cos(turn));
            const double kept=(1-pole)/std::sqrt(1+pole*pole-2*pole*std::cos(w));
            const double gain=std::pow(10.,-3.*length/(decayTime(decayPercent)*rate))*kept;
            const double seconds=loopSeconds(gain,(length+held)/rate,fallDb);
            slowest=std::max(slowest,seconds);pass=std::max(pass,(length+held)/rate);
        }
        return pass+slowest;
    }
    void clear() noexcept {
        position=0;
        for(uint32_t c=0;c<channels;++c) {
            auto& n=networks[c];
            n.low.clear();n.high.clear();std::fill_n(n.stages,uint64_t(SpringStages)*stretch,0.);
            n.highStates={};n.lowpass=0;
            for(auto& f:n.smoothing)f.z1=f.z2=0;
        }
    }
    bool render(double input,double& left,double& right) noexcept {
        double outs[2]{};
        for(uint32_t c=0;c<channels;++c) {
            auto& n=networks[c];
            const double returned=n.low.read(n.low.length);
            n.lowpass=(1-damping)*returned+damping*n.lowpass;
            double v=input+n.gainLow*n.lowpass;
            // Stretched first-order allpasses, (a + z^-K) / (1 + a z^-K): the spring's chirps.
            for(uint32_t s=0;s<SpringStages;++s) {
                double& cell=n.stages[uint64_t(s)*stretch+position];
                const double delayed=cell,inner=v-Dispersion*delayed;
                cell=inner;v=Dispersion*inner+delayed;
            }
            n.low.write(v);
            const double highReturned=n.high.read(n.high.length);
            double h=input+n.gainHigh*highReturned;
            for(auto& state:n.highStates) {
                const double inner=h-HighDispersion*state;
                h=HighDispersion*inner+state;state=inner;
            }
            n.high.write(h);
            outs[c]=n.smoothing[1].run(n.smoothing[0].run(returned))+.2*highReturned;
            if(!std::isfinite(outs[c]) || !std::isfinite(v) || !std::isfinite(h))return false;
        }
        if(++position==stretch)position=0;
        left=outs[0];right=channels==2?outs[1]:outs[0];
        return true;
    }
};
}
