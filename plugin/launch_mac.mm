#include "link.h"
#import <AppKit/AppKit.h>
#include <chrono>
#include <memory>
#include <thread>

namespace npl {

bool openApplication(const juce::File& bundle,int milliseconds,const std::atomic<bool>& stopping) {
    // Launch Services answers on a queue of its own, possibly after this function returned: the
    // answer goes to a state the answer and the wait share.
    enum Answer : int { Waiting,Opened,Refused };
    const auto answer=std::make_shared<std::atomic<int>>(Waiting);
    @autoreleasepool {
        NSURL* url=[NSURL fileURLWithPath:[NSString stringWithUTF8String:bundle.getFullPathName().toRawUTF8()] isDirectory:YES];
        NSWorkspaceOpenConfiguration* configuration=[NSWorkspaceOpenConfiguration configuration];
        configuration.activates=YES;
        // Launch Services would otherwise say its own failures in a dialog of its own (the
        // property's default is YES); the plugin's window says them.
        configuration.promptsUserIfNeeded=NO;
        [[NSWorkspace sharedWorkspace] openApplicationAtURL:url configuration:configuration
            completionHandler:^(NSRunningApplication* application,NSError* error) {
                answer->store(application!=nil && error==nil ? Opened : Refused);
            }];
    }
    // In short slices, so that a plugin removed meanwhile does not keep its host waiting. Without
    // an answer in time, the caller's own wait for the application decides.
    const auto deadline=std::chrono::steady_clock::now()+std::chrono::milliseconds(milliseconds);
    while(answer->load()==Waiting && !stopping && std::chrono::steady_clock::now()<deadline)
        std::this_thread::sleep_for(std::chrono::milliseconds(20));
    return answer->load()!=Refused;
}

}
