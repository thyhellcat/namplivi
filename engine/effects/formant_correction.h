#pragma once
// The harmonizer's formant correction, by linear prediction. The envelope of the original sound is
// estimated as an all-pole filter (autocorrelation, Levinson's recursion). The voice is that sound read
// `ratio` times faster, so that its envelope is the original's stretched by `ratio`: its autocorrelation
// is the original's read at `ratio` times each lag. The voice goes through the inverse of that stretched
// envelope, which flattens it, then through the original's.
// Both filters are lattices, whose reflection coefficients move from one estimate to the next sample by
// sample: between two stable filters, every one passed is stable. The block's latency does not change: the
// envelope is that of the sound already received. Allocates at construction alone.
#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <vector>

namespace namplivi::effects {
class FormantCorrection {
public:
    static constexpr int Order=32;
    // The furthest the voice is read faster or slower: two octaves.
    static constexpr double FurthestRatio=4;
    // The stretch of sound the envelope is estimated on, and how often.
    static constexpr double WindowMs=21.3,HopMs=5.33;
    // The envelope is smoothed over this width, so that it does not follow the partials of a note.
    static constexpr double SmoothingHz=100;
    // The voice keeps its level within these bounds of what the two envelopes give it.
    static constexpr double LeastGain=.25,MostGain=4;

    explicit FormantCorrection(double rate)
        :sampleRate(rate),window(std::max(Lags+2,static_cast<int>(std::lround(rate*WindowMs/1000)))),hop(std::max(1,static_cast<int>(std::lround(rate*HopMs/1000)))),
         fade(std::ceil(rate*.005)) {
        origin.assign(static_cast<size_t>(2*window),0);
        shape.resize(static_cast<size_t>(window));
        for(int i=0;i<window;++i)shape[static_cast<size_t>(i)]=.5-.5*std::cos(2*Pi*(i+.5)/window);
        scratch.resize(static_cast<size_t>(window));
    }
    // `frames` frames of the voice, in place, read `ratio` times faster than `original`, the original
    // sound at the voice's delay. Off, and once its fade out has ended, the voice passes as it is.
    template<size_t N> void process(const std::array<double*,2>& voice,const std::array<std::array<double,N>,2>& original,uint32_t channels,uint32_t frames,
        double ratio,bool on) noexcept {
        const double step=1/fade;
        for(uint32_t i=0;i<frames;++i) {
            const double x=channels==2 ? .5*(original[0][i]+original[1][i]) : original[0][i];
            origin[static_cast<size_t>(at)]=origin[static_cast<size_t>(at+window)]=x;
            at=at+1==window ? 0 : at+1;
            share=on ? std::min(1.,share+step) : std::max(0.,share-step);
            if(++since==hop) {since=0;if(share>0 || on)estimate(ratio);}
            if(share==0) {if(!on)for(auto& channel:state)channel={};continue;}
            const double t=double(since)/hop,gain=fromGain+(toGain-fromGain)*t;
            for(size_t k=0;k<Order;++k) {flat[k]=fromFlat[k]+(toFlat[k]-fromFlat[k])*t;color[k]=fromColor[k]+(toColor[k]-fromColor[k])*t;}
            for(uint32_t c=0;c<channels;++c) {
                auto& s=state[c];const double raw=voice[c][i];
                // The voice flattened: the lattice of the inverse of its envelope.
                double f=raw,b=raw;
                for(size_t k=0;k<Order;++k) {
                    const double before=s.flat[k],forward=f+flat[k]*before,backward=before+flat[k]*f;
                    s.flat[k]=b;f=forward;b=backward;
                }
                // Then given the original's envelope: the lattice of its all-pole filter.
                double y=f;
                for(size_t k=Order;k-->0;) {
                    y-=color[k]*s.color[k];
                    if(k+1<Order)s.color[k+1]=s.color[k]+color[k]*y;
                }
                s.color[0]=y;
                const double corrected=gain*y;
                voice[c][i]=std::isfinite(corrected) ? raw+share*(corrected-raw) : raw;
            }
        }
    }
private:
    static constexpr double Pi=3.141592653589793;
    // The lags the stretched autocorrelation reads, at the furthest ratio.
    static constexpr int Lags=static_cast<int>(Order*FurthestRatio)+2;
    double sampleRate;
    int window,hop;
    double fade,share=0;
    int at=0,since=0;
    std::vector<double> origin,shape,scratch;
    std::array<double,Lags+1> correlation{};
    std::array<double,Order> fromFlat{},toFlat{},fromColor{},toColor{},flat{},color{};
    double fromGain=1,toGain=1;
    struct Lattices {std::array<double,Order> flat{},color{};};
    std::array<Lattices,2> state{};
    // The reflection coefficients of the all-pole envelope of autocorrelation `r`, smoothed, and the share
    // of the power the prediction leaves; none for a silence.
    double reflections(std::array<double,Order+1> r,std::array<double,Order>& k) const noexcept {
        k={};
        if(!(r[0]>1e-12*window))return 1;
        for(size_t lagged=1;lagged<=Order;++lagged) {const double w=2*Pi*SmoothingHz*double(lagged)/sampleRate;r[lagged]*=std::exp(-.5*w*w);}
        r[0]*=1.0001;
        std::array<double,Order+1> a{},previous{};a[0]=1;double error=r[0];
        for(size_t i=1;i<=Order;++i) {
            double sum=r[i];for(size_t j=1;j<i;++j)sum+=a[j]*r[i-j];
            const double reflection=std::clamp(-sum/error,-.999,.999);
            previous=a;for(size_t j=1;j<i;++j)a[j]=previous[j]+reflection*previous[i-j];
            a[i]=reflection;k[i-1]=reflection;error*=1-reflection*reflection;
        }
        return error/r[0];
    }
    void estimate(double ratio) noexcept {
        fromFlat=toFlat;fromColor=toColor;fromGain=toGain;
        ratio=std::clamp(ratio,1/FurthestRatio,FurthestRatio);
        const double* x=origin.data()+at;
        for(int i=0;i<window;++i)scratch[static_cast<size_t>(i)]=x[i]*shape[static_cast<size_t>(i)];
        const int lags=std::min(Lags,std::max(Order,static_cast<int>(std::ceil(Order*ratio))+1));
        for(int lagged=0;lagged<=lags;++lagged) {
            double sum=0;for(int i=lagged;i<window;++i)sum+=scratch[static_cast<size_t>(i)]*scratch[static_cast<size_t>(i-lagged)];
            correlation[static_cast<size_t>(lagged)]=sum;
        }
        std::array<double,Order+1> own{},stretched{};
        for(size_t lagged=0;lagged<=Order;++lagged) {
            own[lagged]=correlation[lagged];
            const double read=double(lagged)*ratio;const auto whole=static_cast<size_t>(read);const double part=read-double(whole);
            stretched[lagged]=whole+1<=static_cast<size_t>(lags) ? correlation[whole]*(1-part)+correlation[whole+1]*part : correlation[whole];
        }
        const double voiceShare=reflections(stretched,toFlat),originShare=reflections(own,toColor);
        toGain=std::clamp(std::sqrt(originShare/voiceShare),LeastGain,MostGain);
    }
};
}
