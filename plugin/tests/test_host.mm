// A host that plays the plugin on the Mac, for the tests that hear it. It loads Namplivi as VST3
// (`vst3 <log> <state> <bundle>`), in its own process, or as the Audio Unit (`au <log> <state>`), out
// of process, gives it the file <state> as its state, names its track "guitar", raises its output
// volume to the top, and plays it a sine at 0.8 of full scale over and over, to no device: how loud it
// comes out is written in the log. The plugin's window is never opened: the host shows one of its own.
#import <Foundation/Foundation.h>
#include <juce_audio_utils/juce_audio_utils.h>
#include <atomic>
#include <thread>

namespace {
constexpr double Rate=48000;
constexpr int Block=512;
constexpr float Level=.8f;

class Window final : public juce::DocumentWindow {
public:
    Window() : juce::DocumentWindow("Namplivi Test Host",juce::Colours::white,juce::DocumentWindow::closeButton) {
        setUsingNativeTitleBar(true);
        setContentOwned(new juce::Label("host","Playing"),true);
        centreWithSize(400,200);setVisible(true);toFront(true);
    }
    void closeButtonPressed() override { juce::JUCEApplication::getInstance()->systemRequestedQuit(); }
};

class TestHost final : public juce::JUCEApplication, private juce::Timer {
public:
    const juce::String getApplicationName() override { return "Namplivi Test Host"; }
    const juce::String getApplicationVersion() override { return "0"; }
    bool moreThanOneInstanceAllowed() override { return true; }

    void initialise(const juce::String&) override {
        args=getCommandLineParameterArray();
        juce::addDefaultFormatsToManager(formats);
        window=std::make_unique<Window>();
        timerCallback();
    }

    void shutdown() override {
        playing=false;
        if(player.joinable())player.join();
        plugin.reset();window.reset();
    }

private:
    void log(const juce::String& line) { juce::File(args[1]).appendText(line+"\n",false,false,"\n"); }

    // Looks for the plugin once a second for half a minute: macOS shows a newly registered Audio Unit
    // a moment after its registration.
    void timerCallback() override {
        stopTimer();
        juce::OwnedArray<juce::PluginDescription> found;
        for(auto* format : formats.getFormats()) {
            if(args[0]=="vst3" && format->getName()=="VST3")format->findAllTypesForFile(found,args[3]);
            if(args[0]=="au" && format->getName()=="AudioUnit")
                for(const auto& id : format->searchPathsForPlugins({},true,true)) {
                    if(!id.contains("Nplv"))continue;
                    // Scanning a version 3 Audio Unit from this thread gives nothing: its identifier
                    // is enough to make one.
                    auto* one=found.add(new juce::PluginDescription);
                    one->pluginFormatName="AudioUnit";one->fileOrIdentifier=id;one->name="Namplivi";
                }
        }
        if(found.isEmpty()) {
            if(++looks<30)startTimer(1000);
            else log("no plugin found");
            return;
        }
        formats.createPluginInstanceAsync(*found[0],Rate,Block,[this](std::unique_ptr<juce::AudioPluginInstance> made,const juce::String& error) {
            if(!made) {log("refused: "+error);return;}
            plugin=std::move(made);
            juce::AudioProcessor::TrackProperties track;track.name="guitar";
            plugin->updateTrackProperties(track);
            restore();
            for(auto* parameter : plugin->getParameters())
                if(parameter->getName(64)=="Output volume")parameter->setValueNotifyingHost(1.f);
            plugin->prepareToPlay(Rate,Block);
            player=std::thread([this] {play();});
        });
    }

    // The state wrapped as each of JUCE's formats takes it from its host.
    void restore() {
        juce::MemoryBlock state,wrapped;
        juce::File(args[2]).loadFileAsData(state);
        if(args[0]=="vst3") {
            juce::XmlElement xml("VST3PluginState");
            xml.createNewChildElement("IComponent")->addTextElement(state.toBase64Encoding());
            juce::AudioProcessor::copyXmlToBinary(xml,wrapped);
        } else {
            juce::MemoryBlock current;
            plugin->getStateInformation(current);
            NSMutableDictionary* list=[NSPropertyListSerialization propertyListWithData:[NSData dataWithBytes:current.getData() length:current.getSize()]
                options:NSPropertyListMutableContainers format:nil error:nil];
            list[@"jucePluginState"]=[NSData dataWithBytes:state.getData() length:state.getSize()];
            NSData* bytes=[NSPropertyListSerialization dataWithPropertyList:list format:NSPropertyListBinaryFormat_v1_0 options:0 error:nil];
            wrapped.append(bytes.bytes,bytes.length);
        }
        plugin->setStateInformation(wrapped.getData(),static_cast<int>(wrapped.getSize()));
    }

    void play() {
        const int channels=std::max(2,std::max(plugin->getTotalNumInputChannels(),plugin->getTotalNumOutputChannels()));
        juce::AudioBuffer<float> sound(channels,Block);juce::MidiBuffer midi;
        const double step=juce::MathConstants<double>::twoPi*1000./Rate;
        int frame=0,blocks=0;float highest=0;
        while(playing) {
            for(int i=0;i<Block;++i,++frame)
                for(int channel=0;channel<channels;++channel)
                    sound.setSample(channel,i,Level*static_cast<float>(std::sin(step*(frame%48))));
            {const juce::ScopedLock lock(plugin->getCallbackLock());plugin->processBlock(sound,midi);}
            highest=std::max(highest,sound.getMagnitude(0,Block));
            if(++blocks==94)log("peak="+juce::String(highest,3)); // A second of sound.
            std::this_thread::sleep_for(std::chrono::microseconds(static_cast<int64_t>(1e6*Block/Rate)));
        }
    }

    juce::StringArray args;
    int looks=0;
    juce::AudioPluginFormatManager formats;
    std::unique_ptr<Window> window;
    std::unique_ptr<juce::AudioPluginInstance> plugin;
    std::atomic<bool> playing{true};
    std::thread player;
};
}

START_JUCE_APPLICATION(TestHost)
