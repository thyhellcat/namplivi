#include "voiceover_event.h"
#import <AppKit/AppKit.h>
#include <CoreServices/CoreServices.h>
#include <atomic>
#include <cstdlib>
#include <memory>

namespace npl {
namespace {
NSString* const VoiceOver=@"com.apple.VoiceOver";

// macOS's answer on the control of VoiceOver by Namplivi, errAEEventWouldRequireUserConsent while its
// question to the user is open. Asked before each sentence: with System Integrity Protection off,
// VoiceOver obeys a command macOS says it refused, measured. The question keeps the call until it is
// answered: this thread, which speaks for every instance, does not wait for it.
OSStatus permission() {
    static std::atomic<bool> asking{false};
    if(asking.exchange(true))return errAEEventWouldRequireUserConsent;
    const auto answer=std::make_shared<std::atomic<OSStatus>>(errAEEventWouldRequireUserConsent);
    const dispatch_semaphore_t done=dispatch_semaphore_create(0);
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^{
        @autoreleasepool {
            NSAppleEventDescriptor* target=[NSAppleEventDescriptor descriptorWithBundleIdentifier:VoiceOver];
            answer->store(AEDeterminePermissionToAutomateTarget(target.aeDesc,typeWildCard,typeWildCard,true));
        }
        asking=false;
        dispatch_semaphore_signal(done);
    });
    dispatch_semaphore_wait(done,dispatch_time(DISPATCH_TIME_NOW,NSEC_PER_SEC));
    dispatch_release(done); // The block holds its own.
    return answer->load();
}
}

bool inASandbox() { return std::getenv("APP_SANDBOX_CONTAINER_ID")!=nullptr; }

Sent sayByEvent(const std::string& text) {
    @autoreleasepool {
        NSRunningApplication* running=[NSRunningApplication runningApplicationsWithBundleIdentifier:VoiceOver].firstObject;
        if(running==nil)return Sent::No;
        if(const OSStatus answer=permission();answer!=noErr)return answer==errAEEventWouldRequireUserConsent ? Sent::Later : Sent::No;
        NSAppleEventDescriptor* target=[NSAppleEventDescriptor descriptorWithBundleIdentifier:VoiceOver];
        NSAppleEventDescriptor* event=[NSAppleEventDescriptor appleEventWithEventClass:'VOAS' eventID:'outp'
            targetDescriptor:target returnID:kAutoGenerateReturnID transactionID:kAnyTransactionID];
        [event setParamDescriptor:[NSAppleEventDescriptor descriptorWithString:[NSString stringWithUTF8String:text.c_str()]]
            forKeyword:keyDirectObject];
        AEDesc reply{};
        // Two seconds, in sixtieths.
        const OSStatus sent=AESendMessage(event.aeDesc,&reply,kAEWaitReply,120);
        if(sent!=noErr) {
            AEDisposeDesc(&reply);
            // VoiceOver may still say it: saying it again another way could have it heard twice.
            return sent==errAETimeout ? Sent::Yes : Sent::No;
        }
        NSAppleEventDescriptor* answer=[[[NSAppleEventDescriptor alloc] initWithAEDescNoCopy:&reply] autorelease];
        NSAppleEventDescriptor* error=[answer paramDescriptorForKeyword:keyErrorNumber];
        return error==nil || error.int32Value==noErr ? Sent::Yes : Sent::No;
    }
}

}
