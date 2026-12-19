// Has NAM Core build the A2 models on NAM A2 Engine. A model that does not declare its rate is not
// given to it: NAM Core's own A2 calculation plays that one.
#include <a2_engine_install.h>
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
#include "api.h"
#include <atomic>
namespace { std::atomic<uint64_t> built{0}; }
NAMPLIVI_API uint64_t namplivi_test_a2_models() { return built; }
#endif
namespace {
std::unique_ptr<nam::DSP> build(nam::a2::SlimmingMode mode,const std::vector<float>& weights) {
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
    ++built;
#endif
    return nam_a2_engine::factory(mode,weights);
}
// Installed as the library loads, before any model can.
[[maybe_unused]] const auto previous=nam::a2::set_factory(build);
}
