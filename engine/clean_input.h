#pragma once
// The chain's input as it entered, before any block, kept for the blocks that listen to it: a
// harmonizer recognizes its notes on it. One channel, the mean of the two. Allocates at construction
// alone; the audio thread writes each block once, then reads it back at a block's delay.
#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <vector>

namespace namplivi {
class CleanInput {
public:
    // The longest delay kept, in frames, beside the block being read: over 2.7 s at 48 kHz.
    static constexpr size_t Frames=size_t{1}<<17;
    static constexpr size_t LongestDelay=Frames-256;
    CleanInput():line(Frames,0) {}
    void clear() noexcept {std::fill(line.begin(),line.end(),0);end=0;}
    template<size_t N> void write(const std::array<std::array<double,N>,2>& input,int n) noexcept {
        for(int i=0;i<n;++i) {line[end]=.5*(input[0][static_cast<size_t>(i)]+input[1][static_cast<size_t>(i)]);end=(end+1)&(Frames-1);}
    }
    // The `n` frames that ended `delay` frames before the last one written.
    void read(size_t delay,int n,double* to) const noexcept {
        size_t from=(end+Frames-std::min(delay,LongestDelay)-static_cast<size_t>(n))&(Frames-1);
        for(int i=0;i<n;++i) {to[i]=line[from];from=(from+1)&(Frames-1);}
    }
private:
    std::vector<double> line;
    size_t end=0;
};
}
