// JUCE's ASIO device, compiled here, unmodified, rather than by the juce_audio_devices module, which
// the engine builds with JUCE_ASIO=0: only in this file is its class complete, and the engine needs
// it to see a reset the driver asked for. JUCE carries such a reset out on a timer of the device,
// reopening the driver at the rate the device last opened it at: a rate changed in the driver's own
// panel is set back at once. The timer is a private base of the device; a cast reaches it.
#if defined(NAMPLIVI_ASIO) && NAMPLIVI_ASIO
// Before any JUCE header: they bring the Windows headers the ASIO device uses.
#define JUCE_CORE_INCLUDE_COM_SMART_PTR 1
#define JUCE_CORE_INCLUDE_NATIVE_HEADERS 1
#define JUCE_EVENTS_INCLUDE_WIN32_MESSAGE_WINDOW 1
#include "asio_device.h"
#include <juce_audio_devices/audio_io/juce_SampleRateHelpers.cpp>
#include <juce_audio_devices/native/asio/iasiodrv.h>
#include <juce_audio_devices/native/juce_ASIO_windows.cpp>

namespace npl {
juce::AudioIODeviceType* makeAsioType() { return new juce::ASIOAudioIODeviceType(); }
bool asioResetPending(juce::AudioIODevice& device) {
    auto* asio=dynamic_cast<juce::ASIOAudioIODevice*>(&device);
    // The driver's own thread starts the timer: the read races with it, and a reset asked for
    // meanwhile is seen at the next read.
    return asio!=nullptr && ((juce::Timer*)asio)->isTimerRunning();
}
juce::StringArray recordingChannels(const juce::String&) { return {}; }
}
#elif defined(NAMPLIVI_COREAUDIO) && NAMPLIVI_COREAUDIO
// macOS: the application's engine plays through Core Audio, JUCE's device type for it standing
// where ASIO's stands on Windows. An input device and an output device are opened by their names,
// the same one or two; JUCE joins them in a private aggregate either way. Core Audio asks for no
// reset as an ASIO driver does: the engine follows a change of rate or period, and a loss, itself (SetupWatch).
#include "asio_device.h"
#include <CoreAudio/CoreAudio.h>
#include <algorithm>
#include <cmath>
#include <optional>
#include <unistd.h>
#include <vector>
namespace npl {
juce::AudioIODeviceType* makeAsioType() { return juce::AudioIODeviceType::createAudioIODeviceType_CoreAudio(); }
bool asioResetPending(juce::AudioIODevice&) { return false; }
namespace {
juce::String text(AudioObjectID object,AudioObjectPropertySelector selector,AudioObjectPropertyScope scope,AudioObjectPropertyElement element) {
    const AudioObjectPropertyAddress address{selector,scope,element};
    CFStringRef value=nullptr;UInt32 size=sizeof(value);
    if(AudioObjectGetPropertyData(object,&address,0,nullptr,&size,&value)!=noErr || value==nullptr)return {};
    const auto result=juce::String::fromCFString(value);CFRelease(value);return result;
}
int channels(AudioObjectID device,AudioObjectPropertyScope scope) {
    const AudioObjectPropertyAddress address{kAudioDevicePropertyStreamConfiguration,scope,kAudioObjectPropertyElementMain};
    UInt32 size=0;
    if(AudioObjectGetPropertyDataSize(device,&address,0,nullptr,&size)!=noErr || size==0)return 0;
    juce::HeapBlock<char> data(size);
    if(AudioObjectGetPropertyData(device,&address,0,nullptr,&size,data.get())!=noErr)return 0;
    const auto* list=reinterpret_cast<const AudioBufferList*>(data.get());int count=0;
    for(UInt32 i=0;i<list->mNumberBuffers;++i)count+=static_cast<int>(list->mBuffers[i].mNumberChannels);
    return count;
}
// The device Core Audio lists as `name` among those with channels in `scope`, as JUCE's
// CoreAudioIODeviceType::scanForDevices lists and names them; kAudioObjectUnknown for a name absent.
AudioObjectID listed(const juce::String& name,AudioObjectPropertyScope scope) {
    const AudioObjectPropertyAddress address{kAudioHardwarePropertyDevices,kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain};
    UInt32 size=0;
    if(AudioObjectGetPropertyDataSize(kAudioObjectSystemObject,&address,0,nullptr,&size)!=noErr)return kAudioObjectUnknown;
    std::vector<AudioObjectID> all(size/sizeof(AudioObjectID));
    if(AudioObjectGetPropertyData(kAudioObjectSystemObject,&address,0,nullptr,&size,all.data())!=noErr)return kAudioObjectUnknown;
    juce::StringArray names;std::vector<AudioObjectID> devices;
    for(const auto device:all) {
        const auto deviceName=text(device,kAudioObjectPropertyName,kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain);
        if(deviceName.startsWith("_JucePrivateAggregateDevice_") || channels(device,scope)==0)continue;
        names.add(deviceName);devices.push_back(device);
    }
    names.appendNumbersToDuplicates(false,true);
    const int at=names.indexOf(name);
    return at<0 ? kAudioObjectUnknown : devices[static_cast<size_t>(at)];
}
// A rate (Float64) or a period (UInt32) of `device`; nothing when the device does not answer.
std::optional<double> number(AudioObjectID device,AudioObjectPropertySelector selector) {
    const AudioObjectPropertyAddress address{selector,kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain};
    if(selector==kAudioDevicePropertyBufferFrameSize) {
        UInt32 value=0;UInt32 size=sizeof(value);
        if(AudioObjectGetPropertyData(device,&address,0,nullptr,&size,&value)!=noErr)return std::nullopt;
        return static_cast<double>(value);
    }
    Float64 value=0;UInt32 size=sizeof(value);
    if(AudioObjectGetPropertyData(device,&address,0,nullptr,&size,&value)!=noErr)return std::nullopt;
    return value;
}
bool alive(AudioObjectID device) {
    const AudioObjectPropertyAddress address{kAudioDevicePropertyDeviceIsAlive,kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain};
    UInt32 value=0;UInt32 size=sizeof(value);
    return AudioObjectGetPropertyData(device,&address,0,nullptr,&size,&value)==noErr && value!=0;
}
// The devices an aggregate plays and records through now; nothing for a device that is no aggregate.
std::optional<std::vector<uint32_t>> activeSubDevices(AudioObjectID device) {
    const AudioObjectPropertyAddress address{kAudioAggregateDevicePropertyActiveSubDeviceList,kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain};
    UInt32 size=0;
    if(AudioObjectGetPropertyDataSize(device,&address,0,nullptr,&size)!=noErr)return std::nullopt;
    std::vector<uint32_t> sub(size/sizeof(AudioObjectID));
    if(AudioObjectGetPropertyData(device,&address,0,nullptr,&size,sub.data())!=noErr)return std::nullopt;
    return sub;
}
void sortUnique(std::vector<uint32_t>& devices) {
    std::sort(devices.begin(),devices.end());devices.erase(std::unique(devices.begin(),devices.end()),devices.end());
}
// JUCE's private aggregate of this process made of `opened` and nothing else, or
// kAudioObjectUnknown unless there is exactly one: the engine's thread alone creates JUCE's
// devices, so the open one's is the only such aggregate while no other handle lists the devices.
// JUCE puts the devices of an opened aggregate, not the aggregate itself, in its own.
AudioObjectID aggregateOf(const std::vector<uint32_t>& opened) {
    std::vector<uint32_t> devices;
    for(const auto device:opened) {
        const auto sub=activeSubDevices(device);
        if(sub)devices.insert(devices.end(),sub->begin(),sub->end());else devices.push_back(device);
    }
    sortUnique(devices);
    const AudioObjectPropertyAddress address{kAudioHardwarePropertyDevices,kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain};
    UInt32 size=0;
    if(AudioObjectGetPropertyDataSize(kAudioObjectSystemObject,&address,0,nullptr,&size)!=noErr)return kAudioObjectUnknown;
    std::vector<AudioObjectID> all(size/sizeof(AudioObjectID));
    if(AudioObjectGetPropertyData(kAudioObjectSystemObject,&address,0,nullptr,&size,all.data())!=noErr)return kAudioObjectUnknown;
    const auto own="_JucePrivateAggregateDevice_"+juce::String(static_cast<int>(getpid()));
    AudioObjectID found=kAudioObjectUnknown;
    for(const auto device:all) {
        if(text(device,kAudioObjectPropertyName,kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain)!=own)continue;
        auto sub=activeSubDevices(device);
        if(!sub)continue;
        sortUnique(*sub);
        if(*sub!=devices)continue;
        if(found!=kAudioObjectUnknown)return kAudioObjectUnknown;
        found=device;
    }
    return found;
}
}
// As JUCE's CoreAudioIODevice::getChannelNames names a recording device's channels.
juce::StringArray recordingChannels(const juce::String& name) {
    const auto device=listed(name,kAudioObjectPropertyScopeInput);
    if(device==kAudioObjectUnknown)return {};
    juce::StringArray names;
    for(int i=0,count=channels(device,kAudioObjectPropertyScopeInput);i<count;++i) {
        auto channel=text(device,kAudioObjectPropertyElementName,kAudioObjectPropertyScopeInput,static_cast<AudioObjectPropertyElement>(i+1));
        names.add(channel.isEmpty() ? "Input "+juce::String(i+1) : channel);
    }
    return names;
}
SetupWatch::SetupWatch(const juce::String& output,const juce::String& input) {
    for(const auto device:{listed(output,kAudioObjectPropertyScopeOutput),listed(input,kAudioObjectPropertyScopeInput)})
        if(device!=kAudioObjectUnknown && std::find(devices.begin(),devices.end(),device)==devices.end())devices.push_back(device);
    const auto keep=[&](AudioObjectID device,AudioObjectPropertySelector selector) {
        if(const auto value=number(device,selector))values.push_back({device,selector,*value});
    };
    // Input and output may run at rates of their own: each is compared with its own.
    for(const auto device:devices)keep(device,kAudioDevicePropertyNominalSampleRate);
    // JUCE stops calling the engine once a period differs from the one it opened at.
    if(const auto aggregate=aggregateOf(devices);aggregate!=kAudioObjectUnknown) {
        keep(aggregate,kAudioDevicePropertyNominalSampleRate);keep(aggregate,kAudioDevicePropertyBufferFrameSize);
    }
}
SetupWatch::Setup SetupWatch::check() {
    const auto now=std::chrono::steady_clock::now();
    if(now-read<Every)return Setup::same;
    read=now;
    if(!std::all_of(devices.begin(),devices.end(),alive))return Setup::gone;
    for(const auto& v:values) {
        const auto current=number(v.device,v.selector);
        if(!current)return Setup::gone;
        if(std::abs(*current-v.value)>.5)return Setup::changed;
    }
    return Setup::same;
}
}
#else
#include "asio_device.h"
namespace npl {
juce::AudioIODeviceType* makeAsioType() { return nullptr; }
bool asioResetPending(juce::AudioIODevice&) { return false; }
juce::StringArray recordingChannels(const juce::String&) { return {}; }
}
#endif
#if !(defined(NAMPLIVI_COREAUDIO) && NAMPLIVI_COREAUDIO)
namespace npl {
SetupWatch::SetupWatch(const juce::String&,const juce::String&) {}
SetupWatch::Setup SetupWatch::check() { return Setup::same; }
}
#endif
