// The screen reader's voice, through Prism, as the application's.
#include "announcer.h"
#include <chrono>
#include <prism.h>
#if defined(__APPLE__)
#include "voiceover_event.h"
#endif

namespace npl {
namespace {
class Prism {
public:
    Prism()=default;
    Prism(const Prism&)=delete;
    Prism& operator=(const Prism&)=delete;
    ~Prism() {drop();if(context)prism_shutdown(context);}

    bool say(const std::string& text) {
        // The reader the voice was made for may have quit since, and another started.
        if(backend && !(prism_backend_get_features(backend)&PRISM_BACKEND_IS_SUPPORTED_AT_RUNTIME))drop();
        if(!backend)choose();
        if(!backend)return false;
        // The backend is kept from one sentence to the next: on the Mac, freeing it at once cancels
        // the announcement it delays on the main queue.
        if(prism_backend_output(backend,text.c_str(),false)==PRISM_OK)return true;
        drop();return false;
    }

private:
    // The first screen reader that answers, in Prism's order. prism_registry_create_best would settle
    // for a system voice, which speaks over the sound to a user who runs no screen reader.
    void choose() {
        const auto now=std::chrono::steady_clock::now();
        if(now<nextLook)return;
        nextLook=now+std::chrono::seconds(2);
        if(!context) {auto config=prism_config_init();context=prism_init(&config);}
        if(!context)return;
        for(size_t i=0;i<prism_registry_count(context) && !backend;++i) {
            backend=prism_registry_create(context,prism_registry_id_at(context,i));
            if(!backend)continue;
            const auto features=prism_backend_get_features(backend);
            if(!(features&PRISM_BACKEND_IS_SCREEN_READER) || (features&PRISM_BACKEND_REQUIRES_EXPLICIT_SELECTION)
                || prism_backend_initialize(backend)!=PRISM_OK)drop();
        }
        if(backend)nextLook={};
    }
    void drop() {if(backend)prism_backend_free(backend);backend=nullptr;}

    PrismContext* context=nullptr;
    PrismBackend* backend=nullptr;
    std::chrono::steady_clock::time_point nextLook{};
};
}

Voice screenReaderVoice() {
    return [prism=std::make_shared<Prism>()](const std::string& text) {
#if defined(__APPLE__)
        // The Audio Unit runs in a sandbox, where Prism only posts an announcement, which VoiceOver
        // takes neither without a window of the plugin's nor from behind another application.
        if(inASandbox())
            if(const Sent sent=sayByEvent(text);sent!=Sent::No)return sent==Sent::Yes;
#endif
        return prism->say(text);
    };
}

}
