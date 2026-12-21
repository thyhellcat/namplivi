#pragma once
// What the sound did between two looks at it, for whoever reads it slower than the audio thread
// writes: peaks held until they are read, and counts that only grow. One audio thread writes; it
// takes no lock, allocates nothing, and waits for no reader.
#include <algorithm>
#include <array>
#include <atomic>
#include <cstdint>

namespace namplivi {

// The largest value a 16-bit converter gives: at it or above, the signal of an interface of any
// depth is at its maximum.
inline constexpr double ConverterFullScale=32767.0/32768.0;
// Where the chain's output is cut, on either side of zero, except in a host.
inline constexpr double OutputCeiling=0.944060876;

// The largest value since each reader's last look: a reader that takes it leaves the others'.
class HeldPeak {
public:
    static constexpr uint32_t Readers=4;
    // Audio thread. Only a reader taking the peak makes the exchange fail, so it is tried again
    // once per look at the most.
    void raise(double value) noexcept {
        for(auto& peak:held) {
            double seen=peak.load(std::memory_order_relaxed);
            while(value>seen && !peak.compare_exchange_weak(seen,value,std::memory_order_relaxed)) {}
        }
    }
    double take(uint32_t reader) noexcept { return held[reader].exchange(0,std::memory_order_relaxed); }
private:
    static_assert(std::atomic<double>::is_always_lock_free);
    std::array<std::atomic<double>,Readers> held{};
};

// A total one thread adds to and any thread reads.
template<typename T> class Total {
public:
    void add(T value) noexcept { total.store(total.load(std::memory_order_relaxed)+value,std::memory_order_relaxed); }
    T get() const noexcept { return total.load(std::memory_order_relaxed); }
private:
    static_assert(std::atomic<T>::is_always_lock_free);
    std::atomic<T> total{};
};

// What a lane's blocks give, since its plan plays (namplivi_lane_level).
struct LaneLevel {
    Total<double> energy;
    Total<uint64_t> frames;
};

// One side of the sound, its input or its output. A frame counts once, however many of its
// channels are clipped.
struct Level {
    HeldPeak peak;
    Total<uint64_t> clipped;
    void note(double highest,uint64_t frames) noexcept { peak.raise(highest);if(frames)clipped.add(frames); }
};

}
