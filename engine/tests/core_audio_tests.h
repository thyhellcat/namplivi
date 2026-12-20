// macOS: what Core Audio does by itself while the engine's thread uses its devices. JUCE delivers
// its messages on the main thread's run loop, the one the application's Cocoa loop runs, never on
// the engine's thread: anything JUCE did there on a device change would race with the engine.

// Core Audio and Core Foundation themselves, in core_audio_system.cpp: their MacTypes.h declares a
// Handle of its own.
namespace coreaudio {
// Runs the calling thread's run loop until `done`: how many sources it ran meanwhile.
int runLoopUntil(const std::atomic<bool>& done);
// A device that only plays, at least in stereo, whose rate can change between 44100 and 48000 Hz:
// its identifier, name, rate and the other rate; an identifier of 0 when there is none.
struct Candidate { uint32_t device=0;std::string name;double rate=0,other=0; };
Candidate playingDeviceWithTwoRates();
double rate(uint32_t device);
bool setRate(uint32_t device,double rate);
// A private aggregate JUCE made for an open device, other than `except`, or 0.
uint32_t privateAggregate(uint32_t except=0);
// A device's period for this process, the bounds it takes, and setting it.
uint32_t frames(uint32_t device);
std::pair<uint32_t,uint32_t> frameRange(uint32_t device);
bool setFrames(uint32_t device,uint32_t frames);
// A private aggregate of `device` alone, seen by this process only, named `name`, once Core Audio
// lists it; 0 if refused or never listed.
uint32_t createAggregate(uint32_t device,const std::string& name);
bool destroyAggregate(uint32_t device);
}

// Each listing creates JUCE's device for every output and destroys it, which adds and removes a
// private aggregate device: a device list change Core Audio tells every listener of. The main
// thread runs its run loop as the application's does, and runs nothing of the engine's devices: JUCE
// runs its own there through its message manager only. The sources the run loop ran are no proof:
// Core Foundation also answers there a preference changed by any program (measured: one source for
// each such notification posted).
void deviceListChangeTests() {
    std::cout<<"TEST device list changes while the engine's thread lists the devices\n";
    std::atomic<bool> done=false;std::atomic<int> listings=0;std::string failure;
    std::thread engine([&] {
        try {
            Handle e;std::string text(1<<20,'\0');
            const auto deadline=std::chrono::steady_clock::now()+std::chrono::seconds(3);
            while(std::chrono::steady_clock::now()<deadline) {
                uint32_t needed=0;ok(namplivi_asio_drivers(e.h,text.data(),static_cast<uint32_t>(text.size()),&needed));++listings;
            }
        } catch(const std::exception& ex) {failure=ex.what();}
        done=true;
    });
    const int handled=coreaudio::runLoopUntil(done);
    engine.join();
    std::cout<<"DEVICE LIST CHANGES listings="<<listings<<" sources run by the main thread="<<handled<<"\n";
    check(failure.empty(),failure.c_str());
    check(listings>0,"the engine lists the devices");
    check(namplivi_test_message_manager()==0,"the engine makes no JUCE message manager: the main thread runs nothing of its devices");
}

// Another program, or Audio MIDI Setup, changes the rate of the device the engine plays through:
// the engine's own thread reopens it at that rate at its next namplivi_device_settle, as the
// application's engine thread calls it between jobs, and plays on. A device that only plays is
// taken: one opened with an input asks the user for the microphone.
void coreAudioRateChangeTests() {
    std::cout<<"TEST a rate changed outside the engine is followed by the engine's thread\n";
    const auto candidate=coreaudio::playingDeviceWithTwoRates();
    if(!candidate.device) {std::cout<<"SKIP rate change: no device that only plays offers 44100 and 48000 Hz\n";return;}
    // The Restore below sets the rate back on every way out, an exception included; a process
    // killed meanwhile leaves the device at the other rate.
    const double from=candidate.rate,to=candidate.other;
    std::cout<<"RATE CHANGE device="<<candidate.name<<" from="<<from<<" to="<<to<<"\n";
    // Core Audio takes a rate after the call that sets it (measured: the next test opened the
    // device before the rate came back, and its watch then saw it change): the way out waits for it.
    struct Restore { uint32_t device;double rate;~Restore(){
        coreaudio::setRate(device,rate);
        const auto deadline=std::chrono::steady_clock::now()+std::chrono::seconds(5);
        while(coreaudio::rate(device)!=rate && std::chrono::steady_clock::now()<deadline)std::this_thread::sleep_for(std::chrono::milliseconds(10));
    } } restore{candidate.device,from};
    Handle e;
    const auto text=Json{{"driver",candidate.name},{"sampleRate",from},{"requestedFrames",0},{"inputChannel",0},{"outputLeft",0},{"outputRight",1}}.dump();
    ok(namplivi_open(e.h,text.data(),static_cast<uint32_t>(text.size())));
    NampliviRateInfo rate{};ok(namplivi_rate_info(e.h,&rate,sizeof(rate)));
    check(rate.deviceRate==from,"the device opens at its rate");
    check(coreaudio::setRate(candidate.device,to),"Core Audio takes the other rate");
    const auto deadline=std::chrono::steady_clock::now()+std::chrono::seconds(5);
    while(std::chrono::steady_clock::now()<deadline) {
        ok(namplivi_device_settle(e.h));ok(namplivi_rate_info(e.h,&rate,sizeof(rate)));
        if(rate.deviceRate==to && poll(e.h).running)break;
        std::this_thread::sleep_for(std::chrono::milliseconds(10));
    }
    const auto state=deviceState(e.h);
    std::cout<<"RATE CHANGE deviceRate="<<rate.deviceRate<<" restarts="<<state.at("restarts")<<" lost="<<state.at("lost")<<"\n";
    check(rate.deviceRate==to,"the engine takes the device's new rate");
    check(poll(e.h).running && !state.at("lost").get<bool>(),"the device plays on, not lost");
    check(state.at("restarts").get<uint64_t>()>=1,"the reopening is a restart");
    ok(namplivi_stop(e.h));
}

// A device createAggregate made, destroyed on every way out.
struct TestAggregate { uint32_t device;~TestAggregate(){if(device)coreaudio::destroyAggregate(device);} };

// Core Audio gives JUCE's aggregate another period than the one it opened at, here set by this
// process, whose own the period is: JUCE then stops calling the engine. The engine's thread
// reopens the device at its next namplivi_device_settle and plays on at the period it played.
void periodChange(const std::string& device,double rate) {
    Handle e;
    const auto text=Json{{"driver",device},{"sampleRate",rate},{"requestedFrames",0},{"inputChannel",0},{"outputLeft",0},{"outputRight",1}}.dump();
    ok(namplivi_open(e.h,text.data(),static_cast<uint32_t>(text.size())));
    const auto aggregate=coreaudio::privateAggregate();
    check(aggregate!=0,"JUCE's aggregate is found");
    const uint32_t opened=coreaudio::frames(aggregate);const auto [smallest,largest]=coreaudio::frameRange(aggregate);
    const uint32_t other=opened/2>=smallest ? opened/2 : opened*2;
    check(opened==poll(e.h).effectiveFrames && other>=smallest && other<=largest,"the aggregate plays the engine's period and takes another");
    // The cost of the watch: one second of namplivi_device_settle at the application's pace, two
    // calls every 10 ms, with this device open and with no device open.
    const auto cost=[](uint64_t handle) {
        std::chrono::steady_clock::duration spent{};
        const auto end=std::chrono::steady_clock::now()+std::chrono::seconds(1);
        while(std::chrono::steady_clock::now()<end) {
            const auto start=std::chrono::steady_clock::now();
            ok(namplivi_device_settle(handle));ok(namplivi_device_settle(handle));
            spent+=std::chrono::steady_clock::now()-start;            std::this_thread::sleep_for(std::chrono::milliseconds(10));
        }
        return std::chrono::duration<double,std::micro>(spent).count();
    };
    {
        Handle closed;
        std::cout<<"SETTLE microseconds per second: device open="<<cost(e.h)<<" no device="<<cost(closed.h)<<"\n";
    }
    check(coreaudio::setFrames(aggregate,other),"Core Audio takes the other period");
    const auto before=poll(e.h).callbacks;
    std::this_thread::sleep_for(std::chrono::milliseconds(300));
    std::cout<<"PERIOD CHANGE device="<<device<<" from="<<opened<<" to="<<other<<" callbacks in 300 ms without settle="<<poll(e.h).callbacks-before<<"\n";
    auto deadline=std::chrono::steady_clock::now()+std::chrono::seconds(5);
    while(std::chrono::steady_clock::now()<deadline && deviceState(e.h).at("restarts").get<uint64_t>()==0) {
        ok(namplivi_device_settle(e.h));std::this_thread::sleep_for(std::chrono::milliseconds(10));
    }
    const auto reopened=poll(e.h).callbacks;
    deadline=std::chrono::steady_clock::now()+std::chrono::seconds(5);
    while(std::chrono::steady_clock::now()<deadline && poll(e.h).callbacks<=reopened+8) {
        ok(namplivi_device_settle(e.h));std::this_thread::sleep_for(std::chrono::milliseconds(10));
    }
    const auto state=deviceState(e.h);const auto t=poll(e.h);
    std::cout<<"PERIOD CHANGE restarts="<<state.at("restarts")<<" lost="<<state.at("lost")<<" effectiveFrames="<<t.effectiveFrames<<"\n";
    check(state.at("restarts").get<uint64_t>()>=1,"the reopening is a restart");
    check(t.running && !state.at("lost").get<bool>() && t.callbacks>reopened+8,"the device calls the engine again");
    check(t.effectiveFrames==opened,"the engine plays at the period it played");
    ok(namplivi_stop(e.h));
}
// Two engines open, one on a device, the other on an aggregate of it: JUCE's two aggregates are made
// alike, so the second engine can tell neither for its own and watches none. A new period of either
// is tried: whichever it had picked, one of the two would reopen it.
void periodOfTwoAlike(const std::string& device,const std::string& aggregate,double rate) {
    const auto open=[&](uint64_t handle,const std::string& name) {
        const auto text=Json{{"driver",name},{"sampleRate",rate},{"requestedFrames",0},{"inputChannel",0},{"outputLeft",0},{"outputRight",1}}.dump();
        ok(namplivi_open(handle,text.data(),static_cast<uint32_t>(text.size())));
    };
    Handle first,second;
    open(first.h,device);const auto firsts=coreaudio::privateAggregate();
    open(second.h,aggregate);const auto seconds=coreaudio::privateAggregate(firsts);
    check(firsts!=0 && seconds!=0,"JUCE's two aggregates are found");
    const auto change=[](uint32_t changed) {
        const uint32_t opened=coreaudio::frames(changed);
        const uint32_t other=opened/2>=coreaudio::frameRange(changed).first ? opened/2 : opened*2;
        check(coreaudio::setFrames(changed,other),"Core Audio takes the other period");
    };
    const auto settle=[](uint64_t handle) {
        const auto deadline=std::chrono::steady_clock::now()+std::chrono::milliseconds(500);
        while(std::chrono::steady_clock::now()<deadline) {ok(namplivi_device_settle(handle));std::this_thread::sleep_for(std::chrono::milliseconds(10));}
        return deviceState(handle);
    };
    change(firsts);const auto before=poll(second.h).callbacks;
    const auto ofFirst=settle(second.h);const auto callbacks=poll(second.h).callbacks-before;
    change(seconds);const auto ofSecond=settle(second.h);
    std::cout<<"PERIOD OF TWO ALIKE the first's: restarts="<<ofFirst.at("restarts")<<" callbacks in 500 ms="<<callbacks
        <<", the second's: restarts="<<ofSecond.at("restarts")<<" lost="<<ofSecond.at("lost")<<"\n";
    check(ofFirst.at("restarts").get<uint64_t>()==0 && callbacks>8,"the other engine's aggregate is not taken for this one's");
    check(ofSecond.at("restarts").get<uint64_t>()==0 && !ofSecond.at("lost").get<bool>(),"neither of two aggregates alike is picked");
    ok(namplivi_stop(second.h));ok(namplivi_stop(first.h));
}
// On a device, then on an aggregate of it, as the user composes one in Audio MIDI Setup: JUCE's own
// is then made of the aggregate's devices, not of the aggregate.
void coreAudioPeriodChangeTests() {
    std::cout<<"TEST a period changed outside the engine is followed by the engine's thread\n";
    const auto candidate=coreaudio::playingDeviceWithTwoRates();
    if(!candidate.device) {std::cout<<"SKIP period change: no device that only plays offers 44100 and 48000 Hz\n";return;}
    periodChange(candidate.name,candidate.rate);
    const std::string name="Namplivi test aggregate";
    const TestAggregate aggregate{coreaudio::createAggregate(candidate.device,name)};
    check(aggregate.device!=0,"Core Audio makes the test aggregate");
    periodChange(name,candidate.rate);
    periodOfTwoAlike(candidate.name,name,candidate.rate);
}

// A device gone while it plays, as one unplugged: here a private aggregate this process made and
// destroys. JUCE only stops its processing; the engine's thread takes the device for lost at its
// next namplivi_device_settle, as the application learns of a loss on Windows.
void coreAudioLossTests() {
    std::cout<<"TEST a device gone while it plays is lost\n";
    const auto candidate=coreaudio::playingDeviceWithTwoRates();
    if(!candidate.device) {std::cout<<"SKIP loss: no device that only plays offers 44100 and 48000 Hz\n";return;}
    const std::string name="Namplivi test device";
    TestAggregate aggregate{coreaudio::createAggregate(candidate.device,name)};
    check(aggregate.device!=0,"Core Audio makes the test device");
    Handle e;
    const auto text=Json{{"driver",name},{"sampleRate",0},{"requestedFrames",0},{"inputChannel",0},{"outputLeft",0},{"outputRight",1}}.dump();
    ok(namplivi_open(e.h,text.data(),static_cast<uint32_t>(text.size())));
    check(poll(e.h).running && !deviceState(e.h).at("lost").get<bool>(),"the test device plays");
    check(coreaudio::destroyAggregate(std::exchange(aggregate.device,0)),"Core Audio destroys the test device");
    const auto deadline=std::chrono::steady_clock::now()+std::chrono::seconds(5);
    while(std::chrono::steady_clock::now()<deadline && !deviceState(e.h).at("lost").get<bool>()) {
        ok(namplivi_device_settle(e.h));std::this_thread::sleep_for(std::chrono::milliseconds(10));
    }
    const auto state=deviceState(e.h);
    std::cout<<"LOSS lost="<<state.at("lost")<<" reason="<<state.at("reason")<<" restarts="<<state.at("restarts")<<"\n";
    check(state.at("lost").get<bool>() && state.at("reason")=="The device stopped.","the device is lost, as a device stopped");
    check(!poll(e.h).running,"the engine plays no more");
    ok(namplivi_stop(e.h));
}
