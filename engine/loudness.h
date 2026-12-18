#pragma once
// What Normalized corrects a NAM model by: the model's loudness on the reference recording, a
// guitar played into an interface (engine/reference/guitar-di.wav, 16 s, 48 kHz), measured once
// for each model and never adapted to what the user plays, so that a clean and a distorted model
// keep reacting differently to a harder or a softer guitar.
#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <limits>
#include <numbers>
#include <optional>
#include <span>
#include <vector>

namespace namplivi {
// Changes whenever the reference recording or the way a model is played and measured on it
// changes: a loudness stored with another version is measured again.
inline constexpr uint32_t ReferenceVersion=1;
inline constexpr double ReferenceRate=48000;
// The level Normalized brings a model to, in the units of kWeightedLoudness.
inline constexpr double NormalizedTarget=-18;
// The block the model renders the reference in: the measured value must not depend on the chain's
// block, which differs between machines.
inline constexpr int ReferenceBlock=256;

// The K-weighting of ITU-R BS.1770: a high shelf then a high-pass, designed for `rate` by the
// bilinear transform of libebur128, which gives the standard's own coefficients at 48 kHz.
class KWeighting {
    struct Biquad {
        double b0,b1,b2,a1,a2,z1=0,z2=0;
        double next(double x) {const double y=b0*x+z1;z1=b1*x-a1*y+z2;z2=b2*x-a2*y;return y;}
    };
    Biquad shelf{},highPass{};
public:
    explicit KWeighting(double rate) {
        double k=std::tan(std::numbers::pi*1681.974450955533/rate);
        const double q=0.7071752369554196,vh=std::pow(10.0,3.999843853973347/20),vb=std::pow(vh,0.4996667741545416);
        double a0=1+k/q+k*k;
        shelf={(vh+vb*k/q+k*k)/a0,2*(k*k-vh)/a0,(vh-vb*k/q+k*k)/a0,2*(k*k-1)/a0,(1-k/q+k*k)/a0};
        k=std::tan(std::numbers::pi*38.13547087602444/rate);
        const double r=0.5003270373238773;a0=1+k/r+k*k;
        highPass={1,-2,1,2*(k*k-1)/a0,(1-k/r+k*k)/a0};
    }
    std::array<double,5> shelfCoefficients() const {return {shelf.b0,shelf.b1,shelf.b2,shelf.a1,shelf.a2};}
    std::array<double,5> highPassCoefficients() const {return {highPass.b0,highPass.b1,highPass.b2,highPass.a1,highPass.a2};}
    double next(double x) {return highPass.next(shelf.next(x));}
};

// BS.1770's loudness of a mono signal without its gates: -0.691 + 10 log10 of the mean square of
// the K-weighted signal, over all of it. Ungated, the pauses of a recording count the same for
// every model. Minus infinity for a silent signal, NaN when a sample is not finite.
template<class Sample> double kWeightedLoudness(std::span<const Sample> signal,double rate) {
    KWeighting weighting(rate);double sum=0;
    for(const Sample value:signal) {const double y=weighting.next(static_cast<double>(value));sum+=y*y;}
    if(signal.empty())return -std::numeric_limits<double>::infinity();
    return -0.691+10*std::log10(sum/static_cast<double>(signal.size()));
}

// The reference recording, decoded from the bytes built into the engine.
std::span<const double> referenceRecording();

enum class MeasurementFailure : uint32_t {None=0,Silent=1,NotFinite=2};
struct LoudnessMeasurement {
    std::optional<double> loudness;
    MeasurementFailure failure=MeasurementFailure::None;
};

// Plays the whole reference recording, pauses included, through `model` (a nam::DSP) from rest at
// ReferenceRate, and measures its output. `checkpoint` is called before each block, so that a
// cancelled load stops measuring.
template<class Model,class Checkpoint> LoudnessMeasurement measureLoudness(Model& model,std::span<const double> reference,Checkpoint checkpoint) {
    model.SetPrewarmOnReset(true);model.Reset(ReferenceRate,ReferenceBlock);
    std::array<double,ReferenceBlock> in{},out{};double* ip=in.data();double* op=out.data();
    std::vector<double> output;output.reserve(reference.size());
    for(size_t offset=0;offset<reference.size();offset+=ReferenceBlock) {
        checkpoint();
        const auto frames=static_cast<int>(std::min<size_t>(ReferenceBlock,reference.size()-offset));
        for(int i=0;i<frames;++i)in[i]=reference[offset+i];
        model.process(&ip,&op,frames);
        for(int i=0;i<frames;++i) {
            if(!std::isfinite(out[i]))return {{},MeasurementFailure::NotFinite};
            output.push_back(out[i]);
        }
    }
    const double loudness=kWeightedLoudness(std::span<const double>(output),ReferenceRate);
    if(!std::isfinite(loudness))return {{},std::isnan(loudness) ? MeasurementFailure::NotFinite : MeasurementFailure::Silent};
    return {loudness,MeasurementFailure::None};
}
}
