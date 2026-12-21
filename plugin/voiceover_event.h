#pragma once
// macOS: VoiceOver's own command to say a text, sent as an Apple event, which it obeys whatever
// application is in front.
#include <string>

namespace npl {

// Whether this process runs in a sandbox, as the Audio Unit's does.
bool inASandbox();
// `Later` while macOS's question to the user, which the first call opens, waits for its answer.
enum class Sent { Yes, No, Later };
// Has VoiceOver say `text`; `No` when it is not running or when the user refused it.
Sent sayByEvent(const std::string& text);

}
