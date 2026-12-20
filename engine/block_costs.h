#pragma once
// What each block of the chain takes of the time there is to compute it: the mean of the last second,
// as a share of the sound's own duration, 1 being all of it. Written by the audio thread alone.
#include "transition.h"
#include <algorithm>
#include <array>
#include <chrono>
#include <cstdint>

namespace namplivi {

// The shares of a plan's nodes, in the plan's order. publication: which plan, 0 for none.
struct BlockCosts {
    uint64_t publication=0;
    std::array<float,MaxPlanNodes> shares{};
};

class CostMeter {
public:
    static constexpr double Seconds=1; // How far back the mean looks.
    using Clock=std::chrono::steady_clock;
    // Times one node, from its construction to its end. A node not timed cost nothing.
    class Timed {
    public:
        explicit Timed(Clock::duration& total) noexcept :spent(total),start(Clock::now()) {}
        ~Timed() { spent+=Clock::now()-start; }
        Timed(const Timed&)=delete;
        Timed& operator=(const Timed&)=delete;
    private:
        Clock::duration& spent;
        const Clock::time_point start;
    };
    Timed time(size_t node) noexcept { return Timed(spent[node]); }
    // Once the plan has rendered a block that lasts `seconds`. Until a second has played, the mean is
    // that of the whole time since the plan came.
    void finish(size_t nodes,double seconds) noexcept {
        const double weight=std::max(1/static_cast<double>(++blocks),std::min(1.0,seconds/Seconds));
        for(size_t i=0;i<nodes;++i) {
            means[i]+=(std::chrono::duration<double>(spent[i]).count()/seconds-means[i])*weight;
            spent[i]={};
        }
    }
    BlockCosts read(uint64_t publication) const noexcept {
        BlockCosts costs{publication};
        for(size_t i=0;i<means.size();++i)costs.shares[i]=static_cast<float>(means[i]);
        return costs;
    }
private:
    std::array<Clock::duration,MaxPlanNodes> spent{};
    std::array<double,MaxPlanNodes> means{};
    uint64_t blocks=0;
};

}
