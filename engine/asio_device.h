#pragma once
#include <juce_audio_devices/juce_audio_devices.h>
#include <chrono>
#include <cstdint>
#include <vector>

namespace npl {
// JUCE's ASIO device type, or nullptr in a build without ASIO (the plugin's).
juce::AudioIODeviceType* makeAsioType();
// Whether `device`, one of JUCE's ASIO devices, holds a reset its driver asked for and JUCE has not
// carried out yet. Read on the thread that dispatches JUCE's messages.
bool asioResetPending(juce::AudioIODevice& device);
// macOS: the input channels of the device Core Audio lists as `name` among those that record,
// named as JUCE names them, read without creating JUCE's device: one created with an input asks the
// user for the microphone, and waits for the answer (measured). Empty elsewhere, and for a name
// absent.
juce::StringArray recordingChannels(const juce::String& name);
// The open device as the system has it now, against what it was right after opening. macOS: Core
// Audio may change a device's rate by itself (another program, Audio MIDI Setup) or the period it
// gives the private aggregate JUCE plays through, and may lose the device (unplugged). JUCE's
// device follows the first two only through a message loop the engine does not give it: until
// reopened it plays on at the old rate, or stops calling the engine at another period; and it
// tells no one of a loss. The engine reopens the device when check() says changed, and takes it
// for lost when it says gone. Elsewhere check() always says same: an ASIO driver asks for its
// reset and reports its loss itself.
class SetupWatch {
public:
    enum class Setup { same, changed, gone };
    // `output` and `input` are the device names JUCE lists, read once the device is open.
    SetupWatch(const juce::String& output,const juce::String& input);
    // Reads Core Audio at most once per `Every`, says same in between: a change or a loss is
    // noticed that much later, and the application's two calls per 10 ms do not each pay a round
    // of Core Audio queries, the bulk of the call's cost (measured).
    static constexpr std::chrono::milliseconds Every{100};
    Setup check();
private:
    struct Value { uint32_t device=0,selector=0;double value=0; };
    // The devices opened, read for being alive.
    std::vector<uint32_t> devices;
    // Each device's own rate, and JUCE's aggregate's rate and period, as they were at the open.
    std::vector<Value> values;
    std::chrono::steady_clock::time_point read=std::chrono::steady_clock::now();
};
}
