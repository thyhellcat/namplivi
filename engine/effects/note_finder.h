#pragma once
// The note a string plays, for the harmonizer: the tuner's YIN on the audio thread, soon rather than
// precise. Allocates at construction alone.
#include "../tuner.h"
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <vector>

namespace namplivi::effects {
class NoteFinder {
public:
    static constexpr int None=-1;
    // YIN needs two periods of the lowest note it looks for, and that is most of the time a note takes to
    // be found: a short window finds the usual notes soon, a long one the lower notes the short one misses.
    static constexpr double ShortLowestHz=78,LowestHz=50,HighestHz=1500;
    // YIN runs on the sound averaged down to about this rate.
    static constexpr double Rate=12000;
    // The averaged samples between two estimates.
    static constexpr int Hop=16;
    // A note found is kept until the pitch is this far from it, in semitones: past halfway, so that a
    // vibrato or a bend does not make the interval waver between two notes.
    static constexpr double Kept=.65;

    explicit NoteFinder(double soundRate,double shortLowest=ShortLowestHz,double lowest=LowestHz)
        :group(std::max(1,static_cast<int>(soundRate/Rate))),rate(soundRate/group),usual(static_cast<int>(std::ceil(rate/shortLowest))),
         longest(static_cast<int>(std::ceil(rate/lowest))),shortest(std::max(2,static_cast<int>(rate/HighestHz))),size(2*longest) {
        heard.assign(static_cast<size_t>(2*size),0);scratch.assign(static_cast<size_t>(longest+2),0);
    }
    // The frames it can hear before it may change the note.
    uint32_t untilEstimate() const noexcept {return static_cast<uint32_t>((Hop-since)*group-gathered);}
    void hear(double x) noexcept {
        sum+=x;
        if(++gathered<group)return;
        heard[static_cast<size_t>(at)]=heard[static_cast<size_t>(at+size)]=static_cast<float>(sum/group);
        at=(at+1)%size;sum=0;gathered=0;
        if(++since==Hop) {since=0;estimate();}
    }
    // A MIDI number, A 4 at `hz`.
    int note() const noexcept {return current;}
    void tune(double hz) noexcept {reference=hz;}
private:
    int group;
    double rate;
    int usual,longest,shortest,size;
    // The last `size` averaged samples, each written twice so that they always lie in one piece.
    std::vector<float> heard,scratch;
    int at=0,gathered=0,since=0,current=None;
    double sum=0,reference=440;
    bool low=false; // The long window found the note.
    // The pitch over two periods of `period`, 0 for none, and for one whose period is cut short at the end
    // of the search.
    double pitch(int period) noexcept {
        const double hz=tuner::yin(heard.data()+at+size-2*period,2*period,shortest,period,rate,scratch.data());
        return hz>rate/period ? hz : 0;
    }
    void estimate() noexcept {
        // While a low string rings, the long window is asked first: less than two of its periods can pass
        // for a higher note.
        double hz=low ? pitch(longest) : 0;
        if(hz==0) {
            hz=pitch(usual);low=false;
            if(hz==0 && longest>usual) {hz=pitch(longest);low=hz>0;}
        }
        if(hz==0) {current=None;return;}
        const double heardNote=69+12*std::log2(hz/reference);
        if(current==None || std::abs(heardNote-current)>Kept)current=static_cast<int>(std::lround(heardNote));
    }
};
}
