#include "announcer.h"
#include <chrono>
#include <thread>
#include <vector>
#ifdef _WIN32
#include <windows.h>
#else
#include <dlfcn.h>
#endif

namespace npl {
namespace {
// As often as the link sends the application its telemetry.
constexpr std::chrono::milliseconds Period{250};

// Runs `work` on a thread nobody waits for. A host may unload the plugin once it has destroyed its last
// instance: the plugin's binary stays loaded until the thread is done.
void detached(std::function<void()> work) {
#ifdef _WIN32
    struct Start { std::function<void()> work;HMODULE module; };
    auto start=std::make_unique<Start>(Start{std::move(work),nullptr});
    GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,reinterpret_cast<LPCWSTR>(&detached),&start->module);
    const auto body=[](void* given) -> DWORD {
        HMODULE module=nullptr;
        {std::unique_ptr<Start> own(static_cast<Start*>(given));module=own->module;own->work();}
        if(module)FreeLibraryAndExitThread(module,0);
        return 0;
    };
    if(const HANDLE thread=CreateThread(nullptr,0,body,start.get(),0,nullptr)) {start.release();CloseHandle(thread);}
    else if(start->module)FreeLibrary(start->module);
#else
    // A thread cannot unload the code it returns to: the binary stays until the process ends.
    static const bool kept=[] {
        Dl_info own{};
        return dladdr(reinterpret_cast<const void*>(&detached),&own)!=0 && dlopen(own.dli_fname,RTLD_NOW|RTLD_NODELETE)!=nullptr;
    }();
    static_cast<void>(kept);
    std::thread(std::move(work)).detach();
#endif
}
}

std::shared_ptr<Announcer> Announcer::shared(Voice (*voice)()) {
    static std::mutex lock;
    static std::weak_ptr<Announcer> current;
    std::lock_guard guard(lock);
    auto announcer=current.lock();
    if(!announcer)current=announcer=std::make_shared<Announcer>(voice);
    return announcer;
}

Announcer::Announcer(Voice (*voice)()) : state(std::make_shared<Shared>()) {
    detached([shared=state,voice] {run(shared,voice());});
}

Announcer::~Announcer() {
    {std::lock_guard lock(state->lock);state->ending=true;}
    state->wake.notify_all();
}

uint64_t Announcer::add(Announcing& instance) {
    std::lock_guard lock(state->lock);
    const auto id=state->next++;state->instances[id]=&instance;return id;
}

void Announcer::remove(uint64_t id) { std::lock_guard lock(state->lock);state->instances.erase(id); }

void Announcer::run(const std::shared_ptr<Shared>& shared,const Voice& voice) {
    std::unique_lock lock(shared->lock);
    while(!shared->wake.wait_for(lock,Period,[&] {return shared->ending;})) {
        std::vector<uint64_t> ids;
        for(const auto& [id,instance]:shared->instances)ids.push_back(id);
        for(const auto id:ids) {
            // An instance may go while another's sentence is being said.
            const auto found=shared->instances.find(id);
            if(shared->ending || found==shared->instances.end())continue;
            const auto sentence=found->second->sentence();
            if(!sentence)continue;
            lock.unlock();
            const bool said=voice(*sentence);
            lock.lock();
            if(const auto still=shared->instances.find(id);!said && still!=shared->instances.end())still->second->unsaid();
        }
    }
}

}
