#pragma once
// What the plugin's instances say to the user's screen reader, on a thread of their own: never the
// audio's, nor the host's interface thread, which a call to JAWS from Reaper's held for over a second,
// measured. One announcer serves every instance of the process.
#include <condition_variable>
#include <cstdint>
#include <functional>
#include <map>
#include <memory>
#include <mutex>
#include <optional>
#include <string>

namespace npl {

// Says a sentence after what the screen reader is saying, where the reader allows it; false when
// nothing said it. Made, called and destroyed on the announcer's thread.
using Voice=std::function<bool(const std::string&)>;

// The running screen reader's voice (voice.cpp), never a system voice.
Voice screenReaderVoice();

// An instance, as the announcer asks it. Called on the announcer's thread.
struct Announcing {
    virtual ~Announcing()=default;
    // What the instance has to say now, asked again after each period and right before it is said, so that a
    // sentence that waited gives way to the latest.
    virtual std::optional<std::string> sentence()=0;
    // The last sentence given was not said.
    virtual void unsaid()=0;
};

class Announcer {
public:
    // The process's announcer, made with the first instance and ended with the last. `voice` makes
    // the one it speaks with.
    static std::shared_ptr<Announcer> shared(Voice (*voice)());
    explicit Announcer(Voice (*voice)());
    // Waits for no sentence: on the Mac, a sentence under way may itself wait for the thread that
    // destroys the instance, and macOS's question to the user for as long as it stays open.
    ~Announcer();

    uint64_t add(Announcing& instance);
    // Returns once the instance is no longer being asked anything.
    void remove(uint64_t id);

private:
    struct Shared {
        std::mutex lock;
        std::condition_variable wake;
        bool ending=false;
        uint64_t next=1;
        std::map<uint64_t,Announcing*> instances;
    };
    static void run(const std::shared_ptr<Shared>& shared,const Voice& voice);
    std::shared_ptr<Shared> state;
};

}
