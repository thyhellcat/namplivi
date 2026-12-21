// The plugin's test hooks. The shared code the VST3 and plugin_tests both link is compiled once,
// without NAMPLIVI_TEST_HOOKS: this file goes into the embedded engine's two copies instead, of which
// only plugin_tests' has the hooks.
#include "processor.h"

namespace npl {
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
namespace {
std::mutex lock;
std::string imposed;
juce::File folder;
Voice given;
}

void Processor::setLanguageForTests(const std::string& language) { std::lock_guard guard(lock);imposed=language; }
std::string Processor::languageForTests() { std::lock_guard guard(lock);return imposed; }
void Processor::setSettingsFolderForTests(const juce::File& from) { std::lock_guard guard(lock);folder=from; }
juce::File Processor::settingsFolder() { std::lock_guard guard(lock);return folder; }
void Processor::setVoiceForTests(const Voice& voice) { std::lock_guard guard(lock);given=voice; }
// Read at each sentence: the announcer keeps the voice it was made with.
Voice Processor::voice() { return [](const std::string& text) {std::lock_guard guard(lock);return given && given(text);}; }
#else
std::string Processor::languageForTests() { return {}; }
juce::File Processor::settingsFolder() { return dataFolder(); }
Voice Processor::voice() { return screenReaderVoice(); }
#endif
}
