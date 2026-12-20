#pragma once
#include <algorithm>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <vector>

// What the effects around a moving delay share.
namespace namplivi::effects {
// A deterministic noise source: the same hiss and drift at each run, between -1 and 1.
struct Noise {
    uint32_t seed;
    explicit Noise(uint32_t start):seed(start) {}
    double next() noexcept {seed=seed*1664525u+1013904223u;return static_cast<double>(seed>>8)/8388608.0-1;}
};

// A delay line, read between samples by a four-point Hermite curve.
struct Line {
    std::vector<double> data;
    size_t at=0;
    void allocate(size_t frames) {data.assign(frames,0);}
    void clear() noexcept {std::fill(data.begin(),data.end(),0.0);at=0;}
    void write(double x) noexcept {data[at]=x;at=at+1==data.size() ? 0 : at+1;}
    // The value written `delay` samples before the last one written; 1 at least.
    double read(double delay) const noexcept {
        const size_t n=data.size();
        delay=std::clamp(delay,1.0,static_cast<double>(n-4));
        const auto whole=static_cast<size_t>(delay);
        const double f=delay-static_cast<double>(whole);
        auto back=[&](size_t frames) {return data[(at+2*n-1-frames)%n];};
        const double xm1=back(whole-1),x0=back(whole),x1=back(whole+1),x2=back(whole+2);
        const double c1=.5*(x1-xm1),c2=xm1-2.5*x0+2*x1-.5*x2,c3=.5*(x2-xm1)+1.5*(x0-x1);
        return ((c3*f+c2)*f+c1)*f+x0;
    }
};
}
