#pragma once
#include <algorithm>
#include <atomic>
#include <cmath>
#include <cstdint>
#include <numbers>
namespace namplivi {
// The test sound of the outputs: one beep on the left, a silence, the same beep on the right. Asked
// for by control, played by the audio thread over what the chain plays.
class TestSound {
public:
    static constexpr double Hz=880,BeepSeconds=.35,PauseSeconds=.35,RampSeconds=.01;
    // Its peak, -15 dBFS: a mean level of -18 dBFS, that of a normalized model.
    static constexpr double Level=.178;
    // Any thread. Asked again while it plays, it goes on as it began. `lone`: it plays in place of the
    // chain, at its own level, where otherwise it follows the output's gain over what plays.
    void ask(bool lone=false) noexcept { solo.store(lone,std::memory_order_relaxed);sounding.store(true,std::memory_order_relaxed);asked.store(true,std::memory_order_release); }
    // Any thread: asked and not yet over.
    bool playing() const noexcept { return sounding.load(std::memory_order_acquire); }
    // No callback runs: what was asked for is dropped.
    void prepare(double rate) noexcept { asked.store(false,std::memory_order_relaxed);at=Idle;sounding.store(false,std::memory_order_release);beep=std::lround(rate*BeepSeconds);pause=std::lround(rate*PauseSeconds);sampleRate=rate; }
    // Audio thread, before the frames of a callback: whether it plays in them.
    bool on() noexcept {
        if(asked.exchange(false,std::memory_order_acquire) && at==Idle) {at=0;alone=solo.load(std::memory_order_relaxed);}
        return at!=Idle;
    }
    // Audio thread, while it plays: in place of the chain.
    bool lone() const noexcept { return alone; }
    // The emergency mute ends it: lifted, the rest is not heard.
    void drop() noexcept { asked.store(false,std::memory_order_relaxed);at=Idle;sounding.store(false,std::memory_order_release); }
    // Its next frame, on the side it plays.
    void next(float& left,float& right) noexcept {
        left=right=0;
        if(at==Idle)return;
        if(at<beep)left=sample(at);
        else if(at>=beep+pause)right=sample(at-beep-pause);
        if(++at>=2*beep+pause) {at=Idle;sounding.store(false,std::memory_order_release);}
    }
private:
    static constexpr int64_t Idle=-1;
    float sample(int64_t i) const noexcept {
        const double edge=std::min(double(i),double(beep-1-i))/(sampleRate*RampSeconds);
        const double gain=edge<1 ? .5-.5*std::cos(std::numbers::pi*edge) : 1;
        return static_cast<float>(Level*gain*std::sin(2*std::numbers::pi*Hz*double(i)/sampleRate));
    }
    std::atomic<bool> asked{false},solo{false},sounding{false};
    bool alone=false;
    int64_t at=Idle,beep=0,pause=0;
    double sampleRate=48000;
};
}
