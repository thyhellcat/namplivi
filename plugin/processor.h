#pragma once
// The VST3 plugin: the engine, hosted, playing the state package the application made. The plugin
// knows neither the chain nor the project format: it validates the package, copies its files into
// a cache named by fingerprint, points the plan at them and gives the plan to the engine.
#include "api.h"
#include "state_package.h"
#include "link.h"
#include <juce_audio_processors/juce_audio_processors.h>
#include <array>
#include <mutex>

namespace npl {

// What the window shows. Read on the message thread.
struct Status {
    juce::String project; // empty: nothing loaded
    juce::String error;   // empty: no error
    juce::String link; // the link being made or made; empty: none
    juce::String linkError; // why the link failed or was refused; empty: nothing to say
};

class Processor final : public juce::AudioProcessor, public juce::ChangeBroadcaster, private LinkInstance {
public:
    // The chain's block, in chain frames: the engine's adapter delays the chain by this much,
    // whatever block the host sends.
    static constexpr uint32_t ChainBlock=128;
    static constexpr const char* InputGainId="inputGain";
    static constexpr const char* OutputVolumeId="outputVolume";

    Processor();
    ~Processor() override;

#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
    // The language of the instances made from now on, instead of the application's: the tests'
    // own. Empty: the application's again.
    static void setLanguageForTests(const std::string& language);
#endif

    // Validates, extracts and plays a package; what was playing keeps playing on failure, and the
    // window says why. Any thread but the audio thread, at any time, the sound running or not.
    bool restore(const void* data,size_t size);
    // The cache the package's files go to; tests point it elsewhere.
    void setCacheFolder(const juce::File& folder);
    // The cache of a new instance: Plugin cache in the application's data folder.
    static juce::File defaultCacheFolder();
    // Where the link finds the application, for the tests (Link::setDiscoveryFile, setApplication).
    void setDiscoveryFile(const juce::File& file) { link.setDiscoveryFile(file); }
    void setApplication(const juce::File& application) { link.setApplication(application); }
    void setProtocolForTests(uint32_t version) { link.setProtocolForTests(version); }
    Status status() const;
    // "Edit in Namplivi": links to the application, or brings the instance's tab to the front.
    void editRequested();
    bool linked() const { return link.linked(); }
    // Tests only: runs `f` holding the processor's own locks, so that a test can show that a path
    // takes neither.
    template<class F> void holdingLocksForTests(F&& f) { std::scoped_lock locks(control,statusLock);f(); }
    // The engine's handle, for the tests that look at the engine itself.
    uint64_t engineHandle() const { return engine; }

    void prepareToPlay(double sampleRate,int maximumBlock) override;
    void releaseResources() override;
    bool isBusesLayoutSupported(const BusesLayout& layouts) const override;
    void processBlock(juce::AudioBuffer<float>&,juce::MidiBuffer&) override;
    using juce::AudioProcessor::processBlock;

    juce::AudioProcessorEditor* createEditor() override;
    bool hasEditor() const override { return true; }
    const juce::String getName() const override { return "Namplivi"; }
    bool acceptsMidi() const override { return false; }
    bool producesMidi() const override { return false; }
    double getTailLengthSeconds() const override { return 0; }
    int getNumPrograms() override { return 1; }
    int getCurrentProgram() override { return 0; }
    void setCurrentProgram(int) override {}
    const juce::String getProgramName(int) override { return {}; }
    void changeProgramName(int,const juce::String&) override {}
    // Offline, the tuner stays off: no reference tone ends up in a mixed file.
    void setNonRealtime(bool isNonRealtime) noexcept override;
    void getStateInformation(juce::MemoryBlock& destination) override;
    void setStateInformation(const void* data,int size) override;
    void updateTrackProperties(const TrackProperties& properties) override;

    juce::AudioProcessorValueTreeState parameters;

private:
    // The same, the package's models with the `measurements` the application sent beside it.
    bool restore(const void* data,size_t size,const nlohmann::json& measurements,std::string& failure);
    bool publish(const nlohmann::json& plan,InputMode mode,std::string& failure);
    uint32_t chainChannels(InputMode mode) const;
    void requireEngine() const;
    // Gives the engine the tuner the application wants, off while the host renders offline. Under
    // `control`.
    void applyTuner();
    Message hello() override;
    std::optional<nlohmann::json> answer(const Message& request) override;
    nlohmann::json telemetry() override;
    void emergencyMute(bool muted) override;
    void linkChanged(const juce::String& text,const juce::String& error) override;
    void setStatus(std::function<void(Status&)> change);
    static BusesProperties buses();
    // The language setLanguageForTests imposes; always empty in the shipped plugin (test_hooks.cpp).
    static std::string languageForTests();
    static juce::AudioProcessorValueTreeState::ParameterLayout layout();

    // Control side: everything below up to `audio` is touched under `control` only.
    mutable std::mutex control;
    uint64_t engine=0;
    uint64_t revision=0,playing=0;
    bool prepared=false;
    juce::MemoryBlock package;
    nlohmann::json plan;
    // The measurements of the last package's models, by fingerprint and size, those the application
    // sent and those the engine made: given to the engine with each plan, so that no model is
    // measured twice, and no part of the package the host keeps.
    nlohmann::json measured=nlohmann::json::array();
    // The blocks of the plan last taken that Normalized cannot correct, for the application to say.
    nlohmann::json uncorrected=nlohmann::json::array();
    InputMode planMode=InputMode::Average;
    bool hasPlan=false;
    juce::File cache;
    // The instance's stable identifier: made once, then the one its package carries.
    std::string instance;
    juce::String track;
    // The tuner as the application last asked for it; never part of the host's state, and off
    // once the link closes.
    NampliviTunerSettings tuner{};
    Status current;
    mutable std::mutex statusLock;

    // Audio side, set by prepareToPlay, which the host never runs alongside processBlock.
    NampliviHostAudio* audio=nullptr;
    std::atomic<float>* inputGain=nullptr;
    std::atomic<float>* outputVolume=nullptr;
    juce::SmoothedValue<float> inputSmoothed,outputSmoothed;
    // The mode of the package playing, which the audio thread reads; set once its plan is given
    // to the engine, which fades from one plan to the next.
    std::atomic<InputMode> inputMode{InputMode::Average};
    // The application's emergency mute: the output falls to zero at once, and comes back over a
    // 5 ms ramp of the processor's own. It outlives the link: only the application lifts it.
    std::atomic<bool> emergency{false};
    float emergencyGain=1.f,emergencyStep=1.f;
    std::array<float,8192> mono{},second{};

    // Last: its thread calls the members above, and stops before they go.
    Link link{*this};

    JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(Processor)
};

}
