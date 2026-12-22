cmake_minimum_required(VERSION 3.22)
# The plugins carry the application's version, `version` of [workspace.package] in Cargo.toml: a
# version bump touches only Cargo.toml and Cargo.lock.
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml")
file(READ "${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml" NAMPLIVI_CARGO)
string(FIND "${NAMPLIVI_CARGO}" "[workspace.package]" NAMPLIVI_SECTION)
if(NAMPLIVI_SECTION GREATER -1)
  string(SUBSTRING "${NAMPLIVI_CARGO}" ${NAMPLIVI_SECTION} -1 NAMPLIVI_CARGO)
  # The section ends at the next table header, which starts a line: a `[` inside a value does not.
  string(FIND "${NAMPLIVI_CARGO}" "\n[" NAMPLIVI_SECTION_END)
  string(SUBSTRING "${NAMPLIVI_CARGO}" 0 ${NAMPLIVI_SECTION_END} NAMPLIVI_CARGO)
  string(REGEX MATCH "\nversion[ \t]*=[ \t]*\"([0-9]+\\.[0-9]+\\.[0-9]+)\"" NAMPLIVI_VERSION_LINE "${NAMPLIVI_CARGO}")
endif()
if(NOT NAMPLIVI_VERSION_LINE)
  # CMake's project version, the VST3 version resource and the Audio Unit's version code take only
  # numbers: a pre-release suffix is refused here rather than cut off silently.
  message(FATAL_ERROR "Cargo.toml: no `version = \"<major>.<minor>.<patch>\"` line, numbers only, "
    "in [workspace.package]. The plugins take the application's version from it.")
endif()
set(NAMPLIVI_VERSION "${CMAKE_MATCH_1}")
project(Namplivi VERSION ${NAMPLIVI_VERSION} LANGUAGES C CXX)
set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_MSVC_RUNTIME_LIBRARY MultiThreadedDLL)
set(ROOT "${CMAKE_CURRENT_SOURCE_DIR}")
set(ENGINE "${ROOT}/engine")
set(TEXT "${ENGINE}/text")
set(PLUGIN "${ROOT}/plugin")
set(ENGINE_TESTS "${ENGINE}/tests")
set(CORE "${ROOT}/third_party/NeuralAmpModelerCore-0.7.0-a17870c")
# What differs between the platforms. Windows: clang-cl's options, the engine built for AVX2, ASIO
# and WASAPI, the plugin as VST3. macOS: clang's, Core Audio, the plugin as VST3 and as an Audio
# Unit version 3, an app extension the application carries.
if(MSVC)
  set(NAMPLIVI_CXX_OPTIONS /utf-8 /Zc:__cplusplus /arch:AVX2 /EHsc)
  set(NAMPLIVI_FORCE_INCLUDE /FI)
  set(NAMPLIVI_PRECISE_FP /fp:precise)
  set(NAMPLIVI_KEEP_ASSERTS /UNDEBUG)
  set(NAMPLIVI_DEVICE_SOURCES ${ENGINE}/asio_device.cpp ${ENGINE}/wasapi_output.cpp)
  set(NAMPLIVI_DEVICE_DEFINITIONS NAMPLIVI_ASIO=1)
  set(NAMPLIVI_PLUGIN_FORMATS VST3)
  set(NAMPLIVI_PLUGIN_OPTIONS)
elseif(APPLE)
  set(NAMPLIVI_CXX_OPTIONS -finput-charset=UTF-8)
  set(NAMPLIVI_FORCE_INCLUDE -include)
  # No fused multiply-add where the effects are compared sample by sample with their references.
  set(NAMPLIVI_PRECISE_FP -ffp-contract=off)
  set(NAMPLIVI_KEEP_ASSERTS -UNDEBUG)
  set(NAMPLIVI_DEVICE_SOURCES ${ENGINE}/asio_device.cpp ${ENGINE}/separate_output_none.cpp)
  set(NAMPLIVI_DEVICE_DEFINITIONS NAMPLIVI_COREAUDIO=1)
  set(NAMPLIVI_PLUGIN_FORMATS VST3 AUv3)
  set(NAMPLIVI_PLUGIN_OPTIONS BUNDLE_ID com.namplivi.plugin)
else()
  message(FATAL_ERROR "Namplivi builds on Windows and macOS.")
endif()
add_subdirectory("${ROOT}/third_party/JUCE" JUCE EXCLUDE_FROM_ALL)
if(APPLE AND NOT CMAKE_GENERATOR STREQUAL "Xcode")
  # JUCE offers the Audio Unit version 3 under the Xcode generator alone, though its targets build
  # under Ninja too. Here juce_add_plugin accepts the plugin's two formats, and the module target
  # of JUCE's AUv3 wrapper, which JUCE creates only under Xcode, is created the way JUCE creates
  # the others.
  function(_juce_get_platform_plugin_kinds out)
    set(${out} VST3 AUv3 PARENT_SCOPE)
  endfunction()
  _juce_add_plugin_wrapper_target(AUv3 "${ROOT}/third_party/JUCE/modules/juce_audio_plugin_client" "${ROOT}/third_party/JUCE/modules")
endif()
set(NAM_SRC ${CORE}/NAM/activations.cpp ${CORE}/NAM/container.cpp ${CORE}/NAM/conv1d.cpp
  ${CORE}/NAM/convnet.cpp ${CORE}/NAM/dsp.cpp ${CORE}/NAM/get_dsp.cpp ${CORE}/NAM/linear.cpp
  ${CORE}/NAM/lstm.cpp ${CORE}/NAM/nam_file.cpp ${CORE}/NAM/ring_buffer.cpp ${CORE}/NAM/sequential.cpp
  ${CORE}/NAM/util.cpp ${CORE}/NAM/wav.cpp
  ${CORE}/NAM/standard/a2/model.cpp ${CORE}/NAM/wavenet/model.cpp ${CORE}/NAM/wavenet/slimmable.cpp)
# NAM A2 Engine, which plays the models of the A2 shape through NAM Core's factory for them: its
# adapter, what installs it, and its two C files.
set(A2 "${ROOT}/third_party/nam-a2-engine")
list(APPEND NAM_SRC ${A2}/adapters/nam-core/a2_engine_dsp.cpp ${ENGINE}/a2_engine.cpp)
set_source_files_properties(${NAM_SRC} PROPERTIES COMPILE_DEFINITIONS NAM_ENABLE_A2_FAST
  INCLUDE_DIRECTORIES "${A2}/adapters/nam-core;${A2}/engines/simd/a2lite;${A2}/engines/simd/a2full")
# The allocation hooks are C++: the C files stay out of them, and allocate nothing.
set_source_files_properties(${NAM_SRC} ${ENGINE}/allocation_selftest.cpp PROPERTIES COMPILE_OPTIONS "${NAMPLIVI_FORCE_INCLUDE}${ENGINE}/nam_allocation_hooks.h")
list(APPEND NAM_SRC ${A2}/engines/simd/a2lite/nam_a2lite.c ${A2}/engines/simd/a2full/nam_a2full.c)
# Gives `target` engine/text: `tr()` and its translations of the texts the listed sources give it,
# read from the application's catalogues at build time (scripts/cpp_catalogue.py).
find_package(Python3 COMPONENTS Interpreter REQUIRED)
function(namplivi_catalogue target)
  set(NAMPLIVI_CATALOGUE_DIR "${CMAKE_CURRENT_BINARY_DIR}/catalogue/${target}")
  file(GLOB NAMPLIVI_CATALOGUES CONFIGURE_DEPENDS "${ROOT}/crates/namplivi-core/po/*.po")
  add_custom_command(OUTPUT "${NAMPLIVI_CATALOGUE_DIR}/namplivi_catalogue.inc"
    COMMAND Python3::Interpreter -I -X utf8 "${ROOT}/scripts/cpp_catalogue.py" "${ROOT}/crates/namplivi-core/po"
      "${NAMPLIVI_CATALOGUE_DIR}/namplivi_catalogue.inc" "${TEXT}/text.cpp" ${ARGN}
    DEPENDS "${ROOT}/scripts/cpp_catalogue.py" "${TEXT}/text.cpp" ${NAMPLIVI_CATALOGUES} ${ARGN}
    VERBATIM)
  target_sources(${target} PRIVATE "${TEXT}/text.cpp" "${NAMPLIVI_CATALOGUE_DIR}/namplivi_catalogue.inc")
  target_include_directories(${target} PRIVATE "${NAMPLIVI_CATALOGUE_DIR}")
  target_include_directories(${target} PUBLIC "${TEXT}")
endfunction()

# The recording every model's loudness is measured on, built into the engine, and so into the plugin.
set(NAMPLIVI_REFERENCE "${CMAKE_CURRENT_BINARY_DIR}/reference/guitar_di.cpp")
file(MAKE_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}/reference")
add_custom_command(OUTPUT "${NAMPLIVI_REFERENCE}"
  COMMAND "${CMAKE_COMMAND}" "-DINPUT=${ENGINE}/reference/guitar-di.wav" "-DOUTPUT=${NAMPLIVI_REFERENCE}"
    -P "${ENGINE}/reference/embed.cmake"
  DEPENDS "${ENGINE}/reference/guitar-di.wav" "${ENGINE}/reference/embed.cmake"
  VERBATIM)
add_library(NampliviEngine SHARED ${ENGINE}/engine.cpp ${ENGINE}/reference/recording.cpp "${NAMPLIVI_REFERENCE}" ${NAMPLIVI_DEVICE_SOURCES}
  ${ENGINE}/allocation.cpp ${ENGINE}/allocation_selftest.cpp ${NAM_SRC}
  ${ENGINE}/effects/noise_gate.cpp ${ENGINE}/effects/tone_stack.cpp ${ENGINE}/effects/ir.cpp
  ${ENGINE}/effects/compressor.cpp ${ENGINE}/effects/pedal_compressor.cpp ${ENGINE}/effects/reverb.cpp ${ENGINE}/effects/delay.cpp
  ${ENGINE}/effects/modulation.cpp ${ENGINE}/effects/equalizer.cpp ${ENGINE}/effects/stereo_widener.cpp ${ENGINE}/effects/pitch.cpp ${ENGINE}/effects/harmonizer.cpp)
target_include_directories(NampliviEngine SYSTEM PRIVATE ${CORE} ${CORE}/Dependencies/nlohmann ${ROOT}/third_party/eigen ${ROOT}/third_party/AudioDSPTools)
target_compile_options(NampliviEngine PRIVATE ${NAMPLIVI_CXX_OPTIONS})
# ASIO, with the ASIO headers JUCE bundles, is the application's engine's only driver: in a DAW
# the host holds the driver, so the plugin compiles none. JUCE's ASIO device is compiled by
# asio_device.cpp (NAMPLIVI_ASIO), not by the module (JUCE_ASIO=0): two copies of it would clash.
target_compile_definitions(NampliviEngine PRIVATE JUCE_USE_CURL=0 JUCE_WEB_BROWSER=0 JUCE_STANDALONE_APPLICATION=1
  JUCE_WASAPI=0 JUCE_DIRECTSOUND=0 JUCE_ASIO=0 ${NAMPLIVI_DEVICE_DEFINITIONS} NOMINMAX WIN32_LEAN_AND_MEAN _CRT_SECURE_NO_WARNINGS=1)
target_link_libraries(NampliviEngine PRIVATE juce::juce_audio_devices juce::juce_audio_basics juce::juce_events juce::juce_cryptography)
# macOS: only the API (NAMPLIVI_API) leaves the library, as only dllexport leaves the Windows DLL.
# The loader would otherwise merge the library's inline and template code, NAM Core's registries
# among them, with a program's own copy (plugin_tests).
if(APPLE)
  set_target_properties(NampliviEngine PROPERTIES CXX_VISIBILITY_PRESET hidden VISIBILITY_INLINES_HIDDEN ON)
endif()
option(NAMPLIVI_ASAN "Address sanitizer for the engine, its tests and the effect benches, on Windows" OFF)
option(NAMPLIVI_ASSERTS "Keep assertions in optimized builds" OFF)
if(NAMPLIVI_ASAN)
  execute_process(COMMAND "${CMAKE_CXX_COMPILER}" /clang:-print-resource-dir OUTPUT_VARIABLE NAMPLIVI_CLANG_RESOURCE OUTPUT_STRIP_TRAILING_WHITESPACE COMMAND_ERROR_IS_FATAL ANY)
  set(NAMPLIVI_ASAN_DIR "${NAMPLIVI_CLANG_RESOURCE}/lib/windows")
endif()
# Gives `target` the address sanitizer when the build asks for it. CMake links with lld-link itself,
# which, unlike clang-cl, adds no sanitizer runtime.
# No use-after-return: for it, clang 22 moves a function's locals to a frame chosen as it runs, and a
# `throw;` from a catch block of such a function then crashes in the C++ runtime, in a program of a
# few lines as in the engine. The runtime leaves that detection off on Windows in any case.
function(namplivi_sanitize target)
  if(NAMPLIVI_ASAN)
    target_compile_options(${target} PRIVATE /fsanitize=address /clang:-fsanitize-address-use-after-return=never /Zi)
    target_link_options(${target} PRIVATE /INCREMENTAL:NO /DEBUG
      /include:__asan_seh_interceptor "/wholearchive:${NAMPLIVI_ASAN_DIR}/clang_rt.asan_dynamic_runtime_thunk-x86_64.lib")
    target_link_libraries(${target} PRIVATE "${NAMPLIVI_ASAN_DIR}/clang_rt.asan_dynamic-x86_64.lib")
  endif()
endfunction()
namplivi_sanitize(NampliviEngine)
if(NAMPLIVI_ASAN)
  add_custom_command(TARGET NampliviEngine POST_BUILD COMMAND ${CMAKE_COMMAND} -E copy_if_different "${NAMPLIVI_ASAN_DIR}/clang_rt.asan_dynamic-x86_64.dll" "$<TARGET_FILE_DIR:NampliviEngine>")
endif()
if(NAMPLIVI_ASSERTS)
  target_compile_options(NampliviEngine PRIVATE ${NAMPLIVI_KEEP_ASSERTS})
endif()
# The engine again, with its test hooks, for engine_tests alone: the application's DLL has none.
get_target_property(NAMPLIVI_ENGINE_ALL_SOURCES NampliviEngine SOURCES)
add_library(NampliviEngineTests SHARED ${NAMPLIVI_ENGINE_ALL_SOURCES})
target_include_directories(NampliviEngineTests SYSTEM PRIVATE $<TARGET_PROPERTY:NampliviEngine,INCLUDE_DIRECTORIES>)
target_compile_definitions(NampliviEngineTests PRIVATE $<TARGET_PROPERTY:NampliviEngine,COMPILE_DEFINITIONS> NAMPLIVI_TEST_HOOKS=1)
target_compile_options(NampliviEngineTests PRIVATE $<TARGET_PROPERTY:NampliviEngine,COMPILE_OPTIONS>)
target_link_options(NampliviEngineTests PRIVATE $<TARGET_PROPERTY:NampliviEngine,LINK_OPTIONS>)
target_link_libraries(NampliviEngineTests PRIVATE juce::juce_audio_devices juce::juce_audio_basics juce::juce_events juce::juce_cryptography)
if(APPLE)
  set_target_properties(NampliviEngineTests PROPERTIES CXX_VISIBILITY_PRESET hidden VISIBILITY_INLINES_HIDDEN ON)
endif()
if(NAMPLIVI_ASAN)
  target_link_libraries(NampliviEngineTests PRIVATE "${NAMPLIVI_ASAN_DIR}/clang_rt.asan_dynamic-x86_64.lib")
endif()
add_executable(engine_tests ${ENGINE_TESTS}/engine_tests.cpp)
target_include_directories(engine_tests PRIVATE ${ENGINE} ${CORE}/Dependencies/nlohmann)
target_compile_options(engine_tests PRIVATE ${NAMPLIVI_CXX_OPTIONS})
# The room level tests play through two of NAM Core's example models, trained amplifiers.
target_compile_definitions(engine_tests PRIVATE NAMPLIVI_TEST_HOOKS=1 NAMPLIVI_CORE_MODELS="${CORE}/example_models")
# The normalization tests play real guitar notes, which stay in the workshop: a public clone runs
# without them.
if(EXISTS "${ROOT}/fixtures/tuner/idmt-smt-guitar")
  target_compile_definitions(engine_tests PRIVATE NAMPLIVI_GUITAR_RECORDINGS="${ROOT}/fixtures/tuner/idmt-smt-guitar")
endif()
target_link_libraries(engine_tests PRIVATE NampliviEngineTests)
if(APPLE)
  target_sources(engine_tests PRIVATE ${ENGINE_TESTS}/core_audio_system.cpp)
  target_link_libraries(engine_tests PRIVATE "-framework CoreAudio" "-framework CoreFoundation")
endif()
namplivi_sanitize(engine_tests)

# The effect benches: each effect against its reference, sample by sample. Each is a program of
# its own because each replaces the global allocator to count what its effect allocates. The
# effects' texts go through tr(), on JUCE's strings: each bench takes the English catalogue below.
function(namplivi_bench name)
  add_executable(${name} ${ARGN})
  target_include_directories(${name} PRIVATE ${ENGINE})
  target_compile_options(${name} PRIVATE ${NAMPLIVI_CXX_OPTIONS} ${NAMPLIVI_KEEP_ASSERTS})
  target_link_libraries(${name} PRIVATE juce::juce_core)
  target_compile_definitions(${name} PRIVATE JUCE_USE_CURL=0 JUCE_WEB_BROWSER=0 JUCE_STANDALONE_APPLICATION=1
    NOMINMAX WIN32_LEAN_AND_MEAN _CRT_SECURE_NO_WARNINGS=1)
  namplivi_sanitize(${name})
endfunction()
set(BENCHES "${ENGINE_TESTS}/effects")
namplivi_bench(compressor_tests ${BENCHES}/compressor/compressor_tests.cpp ${BENCHES}/compressor/reference.cpp
  ${BENCHES}/compressor/memory_probe.cpp ${ENGINE}/effects/compressor.cpp)
target_compile_options(compressor_tests PRIVATE ${NAMPLIVI_PRECISE_FP})
namplivi_bench(delay_tests ${BENCHES}/delay/delay_tests.cpp ${BENCHES}/delay/memory_probe.cpp ${ENGINE}/effects/delay.cpp)
namplivi_bench(ir_tests ${BENCHES}/ir/ir_tests.cpp ${BENCHES}/ir/memory_probe.cpp ${ENGINE}/effects/ir.cpp)
namplivi_bench(reverb_tests ${BENCHES}/reverb/reverb_tests.cpp ${BENCHES}/reverb/reference.cpp ${BENCHES}/reverb/juce_reference.cpp
  ${BENCHES}/reverb/memory_probe.cpp ${ENGINE}/effects/reverb.cpp)
target_compile_options(reverb_tests PRIVATE ${NAMPLIVI_PRECISE_FP})
target_link_libraries(reverb_tests PRIVATE juce::juce_audio_basics)
# The tone stack's reference is NAM's own ToneStack, on AudioDSPTools' filters, copied as they are.
set(TONE_REFERENCE "${BENCHES}/tone/reference")
namplivi_bench(tone_tests ${BENCHES}/tone/tone_tests.cpp ${ENGINE}/effects/tone_stack.cpp ${ENGINE}/allocation.cpp
  ${TONE_REFERENCE}/NeuralAmpModeler/ToneStack.cpp ${TONE_REFERENCE}/AudioDSPTools/dsp/RecursiveLinearFilter.cpp
  ${TONE_REFERENCE}/AudioDSPTools/dsp/dsp.cpp)
# The parameter mailbox under concurrent readers, and the gain smoother at the rate bounds.
namplivi_bench(parameter_concurrency_tests ${ENGINE_TESTS}/parameter_concurrency_tests.cpp)
# The tuner: its pitch estimate, its note lock, its tone and its analysis thread.
namplivi_bench(tuner_tests ${ENGINE_TESTS}/tuner_tests.cpp)
# Its real guitar and bass notes stay in the workshop: a public clone's bench runs without them.
if(EXISTS "${ROOT}/fixtures/tuner/idmt-smt-guitar")
  target_compile_definitions(tuner_tests PRIVATE NAMPLIVI_TUNER_RECORDINGS="${ROOT}/fixtures/tuner/idmt-smt-guitar"
    NAMPLIVI_TUNER_BASS_RECORDINGS="${ROOT}/fixtures/tuner/idmt-smt-bass")
endif()

# The harmonizer against its first version, and what its settings cost.
namplivi_bench(harmonizer_tests ${BENCHES}/harmonizer/harmonizer_tests.cpp ${BENCHES}/harmonizer/reference.cpp
  ${ENGINE}/effects/harmonizer.cpp ${ENGINE}/effects/pitch.cpp)

# The engine's pass: `ctest --test-dir build/cmake/<config>` runs engine_tests, the benches,
# plugin_version and, on the Mac, plugin_extension.
set(ENGINE_BENCHES compressor_tests delay_tests ir_tests reverb_tests tone_tests parameter_concurrency_tests tuner_tests harmonizer_tests)
enable_testing()
foreach(test engine_tests ${ENGINE_BENCHES})
  add_test(NAME ${test} COMMAND ${test})
endforeach()

# The round trip through a loopback cable on a real ASIO driver: the application's engine, ASIO
# compiled in, with the test hooks, in one program of its own.
add_executable(loopback_tests ${ENGINE_TESTS}/loopback_tests.cpp ${NAMPLIVI_ENGINE_ALL_SOURCES})
target_include_directories(loopback_tests PRIVATE ${ENGINE})
target_include_directories(loopback_tests SYSTEM PRIVATE ${CORE} ${CORE}/Dependencies/nlohmann ${ROOT}/third_party/eigen ${ROOT}/third_party/AudioDSPTools)
target_compile_options(loopback_tests PRIVATE ${NAMPLIVI_CXX_OPTIONS})
target_compile_definitions(loopback_tests PRIVATE $<TARGET_PROPERTY:NampliviEngine,COMPILE_DEFINITIONS> NAMPLIVI_TEST_HOOKS=1)
target_link_libraries(loopback_tests PRIVATE juce::juce_audio_devices juce::juce_audio_basics juce::juce_events juce::juce_cryptography)

# The VST3 plugin and its tests. The plugin compiles the engine's own sources, with the engine's
# options and code generation flags, so that both render the same chain identically: as long as the
# output stays under the ceiling, bit for bit. Over it the application cuts, because it talks to the
# sound card itself, and the plugin lets it through, because the host is behind it and turning the
# track down must give the sound back intact.
option(NAMPLIVI_PLUGIN "Build the VST3 plugin and its tests" ON)

if(NAMPLIVI_PLUGIN)
  # Prism, the library that talks to the screen reader, as scripts/build_prism.* install it for the
  # application: in the folder PRISM_LIB_DIR names for prism-sys (scripts/build_engine.* pass it on),
  # otherwise in the one named after the version of prism-sys Cargo.lock holds.
  set(NAMPLIVI_PRISM_ROOT "${ROOT}/build/prism" CACHE PATH "The folder of Prism's builds, one per version")
  set(NAMPLIVI_PRISM_LIB_DIR "" CACHE PATH "The folder of Prism's library, instead of one under NAMPLIVI_PRISM_ROOT")
  if(NAMPLIVI_PRISM_LIB_DIR)
    get_filename_component(NAMPLIVI_PRISM "${NAMPLIVI_PRISM_LIB_DIR}/.." ABSOLUTE)
  else()
    set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${ROOT}/Cargo.lock")
    file(READ "${ROOT}/Cargo.lock" NAMPLIVI_LOCK)
    if(NOT NAMPLIVI_LOCK MATCHES "name = \"prism-sys\"\r?\nversion = \"([^\"]+)\"")
      message(FATAL_ERROR "Cargo.lock names no version of prism-sys.")
    endif()
    set(NAMPLIVI_PRISM "${NAMPLIVI_PRISM_ROOT}/${CMAKE_MATCH_1}")
  endif()
  if(NOT EXISTS "${NAMPLIVI_PRISM}/share/prism/prism-config.cmake")
    message(FATAL_ERROR "Prism is not built in ${NAMPLIVI_PRISM}: run scripts/build_prism.cmd, or scripts/build_prism.sh on a Mac, first.")
  endif()
  # A folder found once stays in the cache, whatever folder is asked for next.
  unset(prism_DIR CACHE)
  find_package(prism CONFIG REQUIRED PATHS "${NAMPLIVI_PRISM}" NO_DEFAULT_PATH)
  set(NAMPLIVI_ENGINE_SOURCES ${NAMPLIVI_ENGINE_ALL_SOURCES})
  list(REMOVE_ITEM NAMPLIVI_ENGINE_SOURCES ${NAM_SRC})
  # NAM Core registers its architectures from static objects that nothing references: inside a
  # static library the linker would drop them. As an object library they enter each binary whole.
  add_library(NampliviNam OBJECT ${NAM_SRC})
  target_include_directories(NampliviNam SYSTEM PRIVATE ${CORE} ${CORE}/Dependencies/nlohmann ${ROOT}/third_party/eigen)
  target_compile_options(NampliviNam PRIVATE ${NAMPLIVI_CXX_OPTIONS})
  target_compile_definitions(NampliviNam PRIVATE NOMINMAX WIN32_LEAN_AND_MEAN _CRT_SECURE_NO_WARNINGS=1)
  # The codes name the plugin in every host session that holds it: they never change.
  juce_add_plugin(NampliviPlugin
    COMPANY_NAME "Namplivi"
    VERSION ${NAMPLIVI_VERSION}
    PLUGIN_MANUFACTURER_CODE Nmlv
    PLUGIN_CODE Nplv
    FORMATS ${NAMPLIVI_PLUGIN_FORMATS}
    ${NAMPLIVI_PLUGIN_OPTIONS}
    PRODUCT_NAME "Namplivi"
    IS_SYNTH FALSE
    NEEDS_MIDI_INPUT FALSE
    NEEDS_MIDI_OUTPUT FALSE
    VST3_CATEGORIES Fx Distortion
    COPY_PLUGIN_AFTER_BUILD FALSE
    NEEDS_WEB_BROWSER FALSE
    NEEDS_CURL FALSE)
  target_sources(NampliviPlugin PRIVATE ${PLUGIN}/processor.cpp ${PLUGIN}/editor.cpp ${PLUGIN}/state_package.cpp ${PLUGIN}/instance_state.cpp ${PLUGIN}/link.cpp ${PLUGIN}/host_focus.cpp
    ${PLUGIN}/announcer.cpp ${PLUGIN}/voice.cpp)
  if(APPLE)
    target_sources(NampliviPlugin PRIVATE ${PLUGIN}/launch_mac.mm ${PLUGIN}/voiceover_event_mac.mm)
  endif()
  # The embedded engine speaks the plugin's language: its texts join the plugin's catalogue.
  file(GLOB_RECURSE NAMPLIVI_ENGINE_TEXTS CONFIGURE_DEPENDS "${ENGINE}/*.cpp" "${ENGINE}/*.h")
  list(FILTER NAMPLIVI_ENGINE_TEXTS EXCLUDE REGEX "^(${TEXT}|${ENGINE_TESTS})/")
  namplivi_catalogue(NampliviPlugin ${PLUGIN}/processor.cpp ${PLUGIN}/editor.cpp ${PLUGIN}/state_package.cpp ${PLUGIN}/instance_state.cpp ${PLUGIN}/link.cpp ${NAMPLIVI_ENGINE_TEXTS})
  target_include_directories(NampliviPlugin PUBLIC ${ENGINE} ${PLUGIN})
  target_include_directories(NampliviPlugin SYSTEM PUBLIC ${CORE} ${CORE}/Dependencies/nlohmann ${ROOT}/third_party/eigen ${ROOT}/third_party/AudioDSPTools)
  target_compile_options(NampliviPlugin PRIVATE ${NAMPLIVI_CXX_OPTIONS})
  target_compile_definitions(NampliviPlugin PUBLIC JUCE_WEB_BROWSER=0 JUCE_USE_CURL=0 JUCE_VST3_CAN_REPLACE_VST2=0
    JUCE_WASAPI=0 JUCE_DIRECTSOUND=0 JUCE_ASIO=0 NOMINMAX WIN32_LEAN_AND_MEAN _CRT_SECURE_NO_WARNINGS=1 NAMPLIVI_EMBEDDED=1)
  target_link_libraries(NampliviPlugin PRIVATE juce::juce_audio_utils juce::juce_audio_devices juce::juce_cryptography
    PUBLIC prism::prism)
  # The embedded engine twice, each with the plugin's hooks file: the plugin's, and the tests',
  # which alone has the test hooks.
  foreach(NAMPLIVI_COPY NampliviPluginEngine NampliviPluginEngineTests)
    add_library(${NAMPLIVI_COPY} OBJECT ${NAMPLIVI_ENGINE_SOURCES} ${PLUGIN}/test_hooks.cpp)
    target_include_directories(${NAMPLIVI_COPY} PRIVATE $<TARGET_PROPERTY:NampliviPlugin,INCLUDE_DIRECTORIES>)
    target_compile_definitions(${NAMPLIVI_COPY} PRIVATE $<TARGET_PROPERTY:NampliviPlugin,COMPILE_DEFINITIONS>)
    target_compile_options(${NAMPLIVI_COPY} PRIVATE ${NAMPLIVI_CXX_OPTIONS})
  endforeach()
  target_compile_definitions(NampliviPluginEngineTests PRIVATE NAMPLIVI_TEST_HOOKS=1)
  foreach(NAMPLIVI_FORMAT ${NAMPLIVI_PLUGIN_FORMATS})
    # JUCE's Audio Unit version 3 is an app extension whose executable only loads a framework,
    # which holds the plugin's code.
    set(NAMPLIVI_CODE NampliviPlugin_${NAMPLIVI_FORMAT})
    if(TARGET ${NAMPLIVI_CODE}_Framework)
      set(NAMPLIVI_CODE ${NAMPLIVI_CODE}_Framework)
    endif()
    target_link_libraries(${NAMPLIVI_CODE} PRIVATE NampliviNam NampliviPluginEngine)
    if(APPLE)
      # Prism marks its functions for export even in a static library: left visible, they could meet
      # those of a host that has its own Prism.
      target_link_options(${NAMPLIVI_CODE} PRIVATE "LINKER:-unexported_symbol,_prism_*")
    endif()
  endforeach()
  if(APPLE)
    # The extension is code of the application, Namplivi.app/Contents/PlugIns/Namplivi.appex, its
    # framework beside the application's code in Contents/Frameworks: macOS accepts an
    # extension only under the identifier of the application that carries it, as a prefix. JUCE
    # names it after the VST3's, which has to stay com.namplivi.plugin.
    get_target_property(NAMPLIVI_APPEX_PLIST NampliviPlugin_AUv3 MACOSX_BUNDLE_INFO_PLIST)
    file(READ "${NAMPLIVI_APPEX_PLIST}" NAMPLIVI_APPEX_INFO)
    string(REPLACE "<string>com.namplivi.plugin.pluginAUv3</string>" "<string>com.namplivi.app.audiounit</string>"
      NAMPLIVI_APPEX_INFO "${NAMPLIVI_APPEX_INFO}")
    if(NOT NAMPLIVI_APPEX_INFO MATCHES "<string>com.namplivi.app.audiounit</string>")
      message(FATAL_ERROR "${NAMPLIVI_APPEX_PLIST}: JUCE no longer names the extension com.namplivi.plugin.pluginAUv3.")
    endif()
    # AudioComponentBundle lets a host load the framework into its own process, where the plugin
    # would run under the host's sandbox, which denies it the discovery file and the settings without
    # a word. Without it, every host loads the extension in its own sandbox.
    set(NAMPLIVI_IN_PROCESS "<key>AudioComponentBundle</key>[ \t\r\n]*<string>[^<]*</string>[ \t\r\n]*")
    if(NOT NAMPLIVI_APPEX_INFO MATCHES "${NAMPLIVI_IN_PROCESS}")
      message(FATAL_ERROR "${NAMPLIVI_APPEX_PLIST}: no AudioComponentBundle to remove: JUCE writes the extension's Info.plist otherwise.")
    endif()
    string(REGEX REPLACE "${NAMPLIVI_IN_PROCESS}" "" NAMPLIVI_APPEX_INFO "${NAMPLIVI_APPEX_INFO}")
    file(WRITE "${CMAKE_BINARY_DIR}/Namplivi.appex.plist" "${NAMPLIVI_APPEX_INFO}")
    set_target_properties(NampliviPlugin_AUv3_Framework PROPERTIES OUTPUT_NAME NampliviAudioUnit)
    set_target_properties(NampliviPlugin_AUv3 PROPERTIES MACOSX_BUNDLE_INFO_PLIST "${CMAKE_BINARY_DIR}/Namplivi.appex.plist"
      INSTALL_RPATH "@executable_path/../../../../Frameworks" BUILD_WITH_INSTALL_RPATH ON)
    # An extension's executable starts in Foundation's NSExtensionMain, as Xcode links it.
    target_link_options(NampliviPlugin_AUv3 PRIVATE LINKER:-e,_NSExtensionMain)
  endif()
  # The tests drive the plugin's shared code directly, and load NampliviEngine.dll for reference renders.
  add_executable(plugin_tests ${PLUGIN}/tests/plugin_tests.cpp)
  add_dependencies(plugin_tests NampliviEngine NampliviPlugin_VST3)
  target_link_libraries(plugin_tests PRIVATE NampliviPlugin NampliviNam NampliviPluginEngineTests)
  target_include_directories(plugin_tests PRIVATE $<TARGET_PROPERTY:NampliviPlugin,INCLUDE_DIRECTORIES>)
  target_compile_definitions(plugin_tests PRIVATE $<TARGET_PROPERTY:NampliviPlugin,COMPILE_DEFINITIONS>
    NAMPLIVI_PLUGIN_BINARY="$<TARGET_FILE:NampliviPlugin_VST3>" NAMPLIVI_REPOSITORY="${ROOT}" NAMPLIVI_TEST_HOOKS=1)
  target_compile_options(plugin_tests PRIVATE ${NAMPLIVI_CXX_OPTIONS})
  if(MSVC)
    # The version resource of the built VST3.
    target_link_libraries(plugin_tests PRIVATE version)
  elseif(APPLE)
    add_dependencies(plugin_tests NampliviPlugin_AUv3)
    target_compile_definitions(plugin_tests PRIVATE NAMPLIVI_AU_BUNDLE="$<TARGET_BUNDLE_DIR:NampliviPlugin_AUv3>"
      NAMPLIVI_AU_FRAMEWORK="$<TARGET_BUNDLE_DIR:NampliviPlugin_AUv3_Framework>")
    # The host that plays the plugin for the tests that hear it on a Mac.
    juce_add_gui_app(NampliviTestHost PRODUCT_NAME "Namplivi Test Host" BUNDLE_ID com.namplivi.testhost)
    target_sources(NampliviTestHost PRIVATE ${PLUGIN}/tests/test_host.mm)
    target_compile_definitions(NampliviTestHost PRIVATE JUCE_PLUGINHOST_VST3=1 JUCE_PLUGINHOST_AU=1
      JUCE_USE_CURL=0 JUCE_WEB_BROWSER=0)
    target_link_libraries(NampliviTestHost PRIVATE juce::juce_audio_utils juce::juce_audio_processors)
  endif()
  # The engine's pass checks the version the built plugins carry; the rest of plugin_tests runs apart.
  add_test(NAME plugin_version COMMAND plugin_tests --suite version)
  if(APPLE)
    add_test(NAME plugin_extension COMMAND plugin_tests --suite extension)
  endif()
  # The bundle again beside NampliviEngine.dll, at a path that does not depend on JUCE's layout:
  # the release assembly and the tests take it there.
  set(NAMPLIVI_BUNDLE "${CMAKE_BINARY_DIR}/Namplivi.vst3")
  add_custom_target(NampliviBundle ALL
    COMMAND "${CMAKE_COMMAND}" -E rm -rf "${NAMPLIVI_BUNDLE}"
    COMMAND "${CMAKE_COMMAND}" -E copy_directory "${CMAKE_BINARY_DIR}/NampliviPlugin_artefacts/$<CONFIG>/VST3/Namplivi.vst3" "${NAMPLIVI_BUNDLE}"
    VERBATIM)
  add_dependencies(NampliviBundle NampliviPlugin_VST3)
endif()

# The application's engine and its tests share one catalogue, which holds none of the
# engine's texts: its reasons stay in English, for the application to translate
# (namplivi_error_reason). Given last, so that no target above copies text.cpp from the engine's sources.
namplivi_catalogue(NampliviEngine)
add_custom_target(NampliviEnglishCatalogue DEPENDS "${CMAKE_CURRENT_BINARY_DIR}/catalogue/NampliviEngine/namplivi_catalogue.inc")
foreach(NAMPLIVI_ENGLISH NampliviEngineTests loopback_tests engine_tests ${ENGINE_BENCHES})
  target_sources(${NAMPLIVI_ENGLISH} PRIVATE "${TEXT}/text.cpp")
  target_include_directories(${NAMPLIVI_ENGLISH} PRIVATE "${CMAKE_CURRENT_BINARY_DIR}/catalogue/NampliviEngine" "${TEXT}")
  add_dependencies(${NAMPLIVI_ENGLISH} NampliviEnglishCatalogue)
endforeach()
# engine_tests compiles the engine's headers, whose texts go through tr().
# The drift tests drive the separate output's buffer, whose interpolator is JUCE's.
target_link_libraries(engine_tests PRIVATE juce::juce_core juce::juce_audio_basics)
target_compile_definitions(engine_tests PRIVATE JUCE_USE_CURL=0 JUCE_WEB_BROWSER=0 NOMINMAX WIN32_LEAN_AND_MEAN _CRT_SECURE_NO_WARNINGS=1)
