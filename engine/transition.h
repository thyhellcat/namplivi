#pragma once
#include "processing_node.h"
#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <span>

namespace namplivi {
// Most nodes a plan holds, containers included.
inline constexpr size_t MaxPlanNodes=32;
inline constexpr uint8_t NoNode=255;

// The length of a ramp between two plans, the blocks' and the whole output's alike, and of the sound
// let in or faded out.
inline constexpr double RampSeconds=.005;
// A weight the audio thread moves in a straight line, over RampSeconds from one end to the other.
struct Fade {
    double value=1,target=1;
    bool moving() const noexcept { return value!=target; }
    void hold(double at) noexcept { value=target=at; }
    // The weight of each of `frames` samples, the last one left as the value reached.
    void render(double* weights,uint32_t frames,double step) noexcept {
        for(uint32_t i=0;i<frames;++i) {
            value=value<target ? std::min(target,value+step) : std::max(target,value-step);
            weights[i]=value;
        }
    }
};

// For two sequences of nodes, which of the next one's stay in place: the heaviest set of pairs met
// in the same order in both. `weight(i,j)` is 0 when the two are no pair. kept[j] is then the index
// in the former sequence, or NoNode. Audio thread: bounded work, no allocation.
template<class Weight> void keepInOrder(size_t former,size_t next,Weight weight,std::span<uint8_t,MaxPlanNodes> kept) noexcept {
    std::array<std::array<uint32_t,MaxPlanNodes+1>,MaxPlanNodes+1> best; // Of the sequences' ends, from i and j.
    for(size_t i=0;i<=former;++i)best[i][next]=0;
    for(size_t j=0;j<=next;++j)best[former][j]=0;
    for(size_t i=former;i-->0;)for(size_t j=next;j-->0;) {
        best[i][j]=std::max(best[i+1][j],best[i][j+1]);
        if(const uint32_t w=weight(i,j))best[i][j]=std::max(best[i][j],w+best[i+1][j+1]);
    }
    std::fill_n(kept.begin(),next,NoNode);
    for(size_t i=0,j=0;i<former && j<next;) {
        const uint32_t w=weight(i,j);
        if(w && best[i][j]==w+best[i+1][j+1]) {kept[j]=static_cast<uint8_t>(i);++i;++j;}
        else if(best[i][j]==best[i+1][j])++i;
        else ++j;
    }
}
}
