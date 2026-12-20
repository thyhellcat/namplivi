// The Core Audio and Core Foundation calls of core_audio_tests.h, apart from engine_tests.cpp:
// MacTypes.h declares a Handle of its own.
#include <CoreAudio/CoreAudio.h>
#include <algorithm>
#include <atomic>
#include <chrono>
#include <cstdint>
#include <string>
#include <thread>
#include <utility>
#include <vector>

namespace coreaudio {
struct Candidate { uint32_t device=0;std::string name;double rate=0,other=0; };
namespace {
template<typename T> std::vector<T> property(AudioObjectID object,AudioObjectPropertySelector selector) {
    const AudioObjectPropertyAddress address{selector,kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain};
    UInt32 size=0;
    if(AudioObjectGetPropertyDataSize(object,&address,0,nullptr,&size)!=noErr)return {};
    std::vector<T> values(size/sizeof(T));
    if(values.empty() || AudioObjectGetPropertyData(object,&address,0,nullptr,&size,values.data())!=noErr)return {};
    return values;
}
int channels(AudioObjectID device,AudioObjectPropertyScope scope) {
    const AudioObjectPropertyAddress address{kAudioDevicePropertyStreamConfiguration,scope,kAudioObjectPropertyElementMain};
    UInt32 size=0;
    if(AudioObjectGetPropertyDataSize(device,&address,0,nullptr,&size)!=noErr || size==0)return 0;
    std::vector<char> data(size);
    if(AudioObjectGetPropertyData(device,&address,0,nullptr,&size,data.data())!=noErr)return 0;
    const auto* list=reinterpret_cast<const AudioBufferList*>(data.data());int count=0;
    for(UInt32 i=0;i<list->mNumberBuffers;++i)count+=static_cast<int>(list->mBuffers[i].mNumberChannels);
    return count;
}
std::string name(AudioObjectID device) {
    const AudioObjectPropertyAddress address{kAudioObjectPropertyName,kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain};
    CFStringRef value=nullptr;UInt32 size=sizeof(value);
    if(AudioObjectGetPropertyData(device,&address,0,nullptr,&size,&value)!=noErr || value==nullptr)return {};
    char text[512]{};CFStringGetCString(value,text,sizeof(text),kCFStringEncodingUTF8);CFRelease(value);return text;
}
}
int runLoopUntil(const std::atomic<bool>& done) {
    int handled=0;
    while(!done)if(CFRunLoopRunInMode(kCFRunLoopDefaultMode,.005,true)==kCFRunLoopRunHandledSource)++handled;
    return handled;
}
Candidate playingDeviceWithTwoRates() {
    for(const auto device:property<AudioObjectID>(kAudioObjectSystemObject,kAudioHardwarePropertyDevices)) {
        const auto deviceName=name(device);
        if(deviceName.empty() || deviceName.rfind("_JucePrivateAggregateDevice_",0)==0)continue;
        if(channels(device,kAudioObjectPropertyScopeInput)!=0 || channels(device,kAudioObjectPropertyScopeOutput)<2)continue;
        const auto rates=property<Float64>(device,kAudioDevicePropertyNominalSampleRate);
        if(rates.empty())continue;
        for(const auto& range:property<AudioValueRange>(device,kAudioDevicePropertyAvailableNominalSampleRates))
            for(const double other:{44100.,48000.})
                if(other!=rates.front() && other>=range.mMinimum && other<=range.mMaximum)return {device,deviceName,rates.front(),other};
    }
    return {};
}
double rate(uint32_t device) {
    const auto rates=property<Float64>(device,kAudioDevicePropertyNominalSampleRate);
    return rates.empty() ? 0 : rates.front();
}
bool setRate(uint32_t device,double rate) {
    const AudioObjectPropertyAddress address{kAudioDevicePropertyNominalSampleRate,kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain};
    const Float64 value=rate;
    return AudioObjectSetPropertyData(device,&address,0,nullptr,sizeof(value),&value)==noErr;
}
uint32_t privateAggregate(uint32_t except) {
    for(const auto device:property<AudioObjectID>(kAudioObjectSystemObject,kAudioHardwarePropertyDevices))
        if(device!=except && name(device).rfind("_JucePrivateAggregateDevice_",0)==0)return device;
    return 0;
}
uint32_t frames(uint32_t device) {
    const auto values=property<UInt32>(device,kAudioDevicePropertyBufferFrameSize);
    return values.empty() ? 0 : values.front();
}
std::pair<uint32_t,uint32_t> frameRange(uint32_t device) {
    const auto values=property<AudioValueRange>(device,kAudioDevicePropertyBufferFrameSizeRange);
    return values.empty() ? std::pair<uint32_t,uint32_t>{0,0} : std::pair{static_cast<uint32_t>(values.front().mMinimum),static_cast<uint32_t>(values.front().mMaximum)};
}
bool setFrames(uint32_t device,uint32_t value) {
    const AudioObjectPropertyAddress address{kAudioDevicePropertyBufferFrameSize,kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain};
    const UInt32 frames=value;
    return AudioObjectSetPropertyData(device,&address,0,nullptr,sizeof(frames),&frames)==noErr;
}
uint32_t createAggregate(uint32_t device,const std::string& aggregateName) {
    const auto uids=property<CFStringRef>(device,kAudioDevicePropertyDeviceUID);
    if(uids.empty())return 0;
    const auto text=[](const std::string& value) {return CFStringCreateWithCString(nullptr,value.c_str(),kCFStringEncodingUTF8);};
    CFStringRef nameText=text(aggregateName),uidText=text("namplivi.test."+aggregateName);
    int isPrivate=1;CFNumberRef privateNumber=CFNumberCreate(nullptr,kCFNumberIntType,&isPrivate);
    CFMutableDictionaryRef sub=CFDictionaryCreateMutable(nullptr,0,&kCFTypeDictionaryKeyCallBacks,&kCFTypeDictionaryValueCallBacks);
    CFDictionarySetValue(sub,CFSTR(kAudioSubDeviceUIDKey),uids.front());
    CFMutableArrayRef subs=CFArrayCreateMutable(nullptr,0,&kCFTypeArrayCallBacks);CFArrayAppendValue(subs,sub);
    CFMutableDictionaryRef description=CFDictionaryCreateMutable(nullptr,0,&kCFTypeDictionaryKeyCallBacks,&kCFTypeDictionaryValueCallBacks);
    CFDictionarySetValue(description,CFSTR(kAudioAggregateDeviceNameKey),nameText);
    CFDictionarySetValue(description,CFSTR(kAudioAggregateDeviceUIDKey),uidText);
    CFDictionarySetValue(description,CFSTR(kAudioAggregateDeviceIsPrivateKey),privateNumber);
    CFDictionarySetValue(description,CFSTR(kAudioAggregateDeviceSubDeviceListKey),subs);
    AudioObjectID aggregate=kAudioObjectUnknown;
    const bool made=AudioHardwareCreateAggregateDevice(description,&aggregate)==noErr;
    CFRelease(description);CFRelease(subs);CFRelease(sub);CFRelease(privateNumber);CFRelease(uidText);CFRelease(nameText);CFRelease(uids.front());
    if(!made)return 0;
    // Core Audio returns the new device before its own list of devices holds it (measured: most often
    // absent at the first read, there within a millisecond): an engine opening it by its name at once
    // would find it missing.
    const auto deadline=std::chrono::steady_clock::now()+std::chrono::seconds(5);
    while(std::chrono::steady_clock::now()<deadline) {
        const auto devices=property<AudioObjectID>(kAudioObjectSystemObject,kAudioHardwarePropertyDevices);
        if(std::find(devices.begin(),devices.end(),aggregate)!=devices.end())return aggregate;
        std::this_thread::sleep_for(std::chrono::milliseconds(1));
    }
    AudioHardwareDestroyAggregateDevice(aggregate);
    return 0;
}
bool destroyAggregate(uint32_t device) { return AudioHardwareDestroyAggregateDevice(device)==noErr; }
}
