#pragma once
// The VST3 plugin: the engine, hosted, playing the state package the application made. The plugin
// knows neither the chain nor the project format: it validates the package and gives the engine its
// plan and its files, from memory.
#include "announcer.h"
#include "api.h"
#include "instance_state.h"
#include "levels.h"
#include "link.h"
#include "overshoot.h"
#include <juce_audio_processors/juce_audio_processors.h>
#include <array>
#include <mutex>
#include <optional>
#include <utility>

namespace npl {

// What the window shows. Read on the message thread.
struct Status {
    juce::String project; // empty: nothing loaded
    juce::String error;   // empty: no error
    juce::String link; // the link being made or made; empty: none
    juce::String linkError; // why the link failed or was refused; empty: nothing to say
    juce::String overshoot; // how far the output goes over the ceiling; empty: it does not
};

class Processor final : public juce::AudioProcessor, public juce::ChangeBroadcaster, private LinkInstance, private Announcing {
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
    // Where the instances made from now on read the application's settings, its language apart. None: nowhere, so that
    // the tests never depend on the user's.
    static void setSettingsFolderForTests(const juce::File& folder);
    // What says the announcements, instead of the screen reader: the tests never speak to the user's.
    // None: nothing, and no announcement is said.
    static void setVoiceForTests(const Voice& voice);
#endif

    // Takes the state of a host's session (instance_state.h): its chain, or none, and its two host
    // parameters. A refused state leaves an instance that has a chain as it was; one without a
    // chain takes the parameters alone and keeps the rest for the host (`Refused`). The window says
    // why. Any thread but the audio thread, at any time, the sound running or not.
    bool restore(const void* data,size_t size);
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
    // The chain's tail, infinite when its repeats never die away; 0 without a chain. Any thread.
    double getTailLengthSeconds() const override;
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
    // Validates and plays the package of a chain, with the `measurements` of its models
    // that came with it; what was playing keeps playing on failure. The host parameters stay;
    // `raiseDb` is what they add to the sound, or will once set (raiseOf). Under `control`.
    bool restoreChain(std::string_view data,const nlohmann::json& measurements,double raiseDb,std::string& failure);
    // By how many dB the two host parameters raise the sound: one that turns it down counts for
    // nothing, as the host may turn it up while the sound dies away.
    static double raiseOf(double inputGainDb,double outputVolumeDb) { return std::max(0.,inputGainDb)+std::max(0.,outputVolumeDb); }
    double raise() const { return raiseOf(inputGain->load(std::memory_order_relaxed),outputVolume->load(std::memory_order_relaxed)); }
    // Leaves the instance without a chain, silent, as one just inserted. Under `control`.
    bool dropChain(std::string& failure);
    void prepare(double sampleRate);
    // `files`: those of the plan's package.
    bool publish(const nlohmann::json& plan,double volumeDb,const std::vector<StateFile>& files,InputMode mode,std::string& failure);
    uint32_t chainChannels(InputMode mode) const;
    void requireEngine() const;
    // Takes `settings` as the machine's sound settings; one the engine refuses changes nothing. Returns
    // whether the chain has to be given again for them to be heard whole.
    bool takeSoundSettings(const std::string& settings);
    // Keeps the playing chain's tail as the engine lets go of its plan. Under `control`.
    void rest();
    // Tells the host what the engine last gave as its delay. Outside `control`: a host may stop and
    // prepare the plugin as it hears of it.
    void tellLatency() {setLatencySamples(latency);}
    void readLatency();
    std::atomic<int> latency{0};
    // Gives the engine the tuner the application wants, off while the host renders offline, and
    // returns its status. Under `control`.
    int32_t applyTuner();
    Message hello() override;
    std::optional<nlohmann::json> answer(const Message& request) override;
    std::optional<Message> hostState() override;
    nlohmann::json telemetry() override;
    // What each block of the chain costs, as namplivi_block_costs; null when the engine does not tell.
    nlohmann::json blockCosts();
    // What the sound did since the last call, the link's being the only one; null without an engine.
    nlohmann::json levels();
    // The level of each lane of `nodes`, those of the plan (namplivi_lane_level). Under `control`.
    nlohmann::json laneLevels(const nlohmann::json& nodes) const;
    // The note each harmonizer of `nodes` recognizes, those of the plan (namplivi_harmonizer_note). Under `control`.
    nlohmann::json harmonizerNotes(const nlohmann::json& nodes) const;
    void emergencyMute(bool muted) override;
    void soundSettings(const nlohmann::json& settings) override;
    void linkChanged(const juce::String& text,const juce::String& error) override;
    void setStatus(std::function<void(Status&)> change);
    static BusesProperties buses();
    // The language setLanguageForTests imposes; always empty in the shipped plugin (test_hooks.cpp).
    static std::string languageForTests();
    // The application's data folder; in the tests, the one setSettingsFolderForTests gives.
    static juce::File settingsFolder();
    // The screen reader's; in the tests, the one setVoiceForTests gives.
    static Voice voice();
    // Reads the output's level for the announcement and the window. Called on the announcer's thread.
    std::optional<std::string> sentence() override;
    void unsaid() override { overshoot.notAnnounced(); }
    static juce::AudioProcessorValueTreeState::ParameterLayout layout();

    // Control side: everything below up to `audio` is touched under `control` only.
    mutable std::mutex control;
    uint64_t engine=0;
    const NampliviTail* engineTail=nullptr; // Set once, by the constructor.
    // While the plugin is not prepared, the engine holds no plan: the tail of the chain it waits with.
    std::atomic<double> restingTail{0};
    std::atomic<bool> resting{true};
    uint64_t revision=0,playing=0;
    bool prepared=false;
    // The only copy of the chain's models and IRs, compressed: the engine keeps what it prepared, not
    // the files, which are read from here each time it has to prepare them again.
    juce::MemoryBlock package;
    // What the host gave an instance without a chain and the plugin could not load: given back in the
    // host's state and sent to the application, so that nothing erases it, until a chain loads or
    // the host gives another state.
    struct Refused {
        bool whole=false; // The state itself, unreadable; otherwise the package of its chain.
        juce::MemoryBlock bytes;
        nlohmann::json measured; // Those that came with the package.
    };
    std::optional<Refused> refused;
    nlohmann::json plan;
    double planVolumeDb=0; // The volume of the plan's chain.
    const juce::File settingsFrom; // The folder of the application's settings.
    // The machine's sound settings, the object namplivi_sound_settings takes: the application's
    // settings file holds it when the instance is made, then the application gives it at each change.
    std::string sound="{}";
    // The measurements of every model the instance has held, one for each fingerprint and size: those
    // of the host's state, those the application sent and those the engine made. Given to the engine
    // with each plan, so that no model is measured twice; the host's state takes the chain's.
    nlohmann::json measured=nlohmann::json::array();
    // The blocks of the plan last taken that Normalized cannot correct, for the application to say.
    nlohmann::json uncorrected=nlohmann::json::array();
    InputMode planMode=InputMode::Average;
    bool hasPlan=false;
    // How many times, since the link's first message, the instance took another chain than the
    // application's: the host's. Each edit of the application carries the count it was made under,
    // and one made before the host's last change is refused: it would bring the old chain back.
    uint64_t hostStates=0,hostStatesTold=0;
    // The application's last edit was refused: its tab shows another chain than the instance's.
    bool tabDiffers=false;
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
    // to the engine, which ramps from one plan to the next.
    std::atomic<InputMode> inputMode{InputMode::Average};
    // The application's emergency mute: the output falls to zero at once, and comes back over a
    // 5 ms ramp of the processor's own. It outlives the link: only the application lifts it.
    std::atomic<bool> emergency{false};
    float emergencyGain=1.f,emergencyStep=1.f;
    std::array<float,8192> mono{},second{};
    // The host's signal as it comes, before the instance's gain and its input mode: its maximum is
    // the interface's, which the engine, after them, cannot tell. Read as the link's telemetry.
    namplivi::Level hostInput;
    // The frames over the ceiling in what the host receives, the output volume and the mute included.
    namplivi::Total<uint64_t> received;

    // How many times the chain was given or its values changed, for the announcer's thread, which alone touches
    // the lines below it.
    std::atomic<uint64_t> chainChanges{0};
    uint64_t chainRead=0;
    float gainRead=0;
    Overshoot overshoot;
    bool silenced=false; // The option to announce clipping was off when last read.
    std::shared_ptr<Announcer> announcer;
    uint64_t announced=0; // Its number there.

    // Last: its thread calls the members above, and stops before they go.
    Link link{*this};

    JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(Processor)
};

}
