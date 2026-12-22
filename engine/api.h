#pragma once
#include <stdint.h>
#ifdef _WIN32
#define NAMPLIVI_API extern "C" __declspec(dllexport)
#else
// JUCE builds with hidden symbols: the engine's API is made visible explicitly.
#define NAMPLIVI_API extern "C" __attribute__((visibility("default")))
#endif
// Control calls may block: run off UI/audio. cancel/mute stay concurrent.
// Handles never repeat. Strong references held outside audio delay destruction
// until in-flight calls return. Error text is per thread, until its next call.
// Error text is valid UTF-8, bounded to 4095 bytes at a complete code point.
// needed includes NUL; null/0 queries size; undersized output stays untouched.
enum { NAMPLIVI_OK=0, NAMPLIVI_ERROR=1, NAMPLIVI_BUFFER=2, NAMPLIVI_CANCELLED=3, NAMPLIVI_BUSY=4 };
enum { NAMPLIVI_FEATURE_PARALLEL=2u, NAMPLIVI_FEATURE_NAM_TONE_STACK=4u, NAMPLIVI_FEATURE_NAM_IR=8u, NAMPLIVI_FEATURE_NAM_OUTPUT=16u, NAMPLIVI_FEATURE_NAM_METER=32u, NAMPLIVI_FEATURE_DELAY=64u, NAMPLIVI_FEATURE_REVERB=128u, NAMPLIVI_FEATURE_COMPRESSOR=256u, NAMPLIVI_FEATURE_ASIO=512u, NAMPLIVI_FEATURE_NOISE_GATE=1024u, NAMPLIVI_FEATURE_PEDAL_COMPRESSOR=2048u, NAMPLIVI_FEATURE_CONVOLUTION=4096u, NAMPLIVI_FEATURE_COREAUDIO=8192u, NAMPLIVI_FEATURE_TUNER=16384u, NAMPLIVI_FEATURE_MODULATION=32768u, NAMPLIVI_FEATURE_EQUALIZER=65536u, NAMPLIVI_FEATURE_STEREO_WIDENER=131072u, NAMPLIVI_FEATURE_PITCH=262144u, NAMPLIVI_FEATURE_HARMONIZER=524288u };
struct NampliviTelemetry {
    uint32_t size, abi;
    uint64_t callbacks, renderedBlocks, appliedRevision, faults, overloads, rtAllocations;
    double sampleRate, cpuLast, cpuMax, inputPeak, outputPeak;
    // leaving: 1 while the plan appliedRevision replaced is still read, for its ramps. Once it is 0, the
    // next namplivi_collect frees that plan and what it alone held.
    uint32_t effectiveFrames, blockFrames, inputLatency, outputLatency, adapterLatency, running, muted, leaving;
};
// Additive ABI-1 extension. Sequence is scoped to the published structure revision.
// Control counters measure successful construction, never a claim of audible output.
struct NampliviParameterTelemetry {
    uint32_t size, abi;
    uint64_t structureRevision, publishedSequence, appliedSequence, modelLoads, planBuilds;
};
// Additive ABI-1 extension. The chain always runs at chainRate; at any other device rate a
// resampling boundary stands between the two. Latencies are measured, in device frames:
// boundaryLatency the boundary's own, totalLatency the boundary, the block adapter and what the chain's
// blocks delay the sound by: read it again after each plan. Within a section, the lane delayed most
// counts. boundaryLatency depends only on the device rate.
struct NampliviRateInfo {
    uint32_t size, abi;
    double deviceRate, chainRate;
    uint32_t boundaryActive, boundaryLatency, totalLatency, reserved;
};
// Additive ABI-1 extension: the tuner (tuner.h). On, it hears the device's input and adds its
// tone to the output. under is what plays under the tone: 0 the chain, 1 the dry input in its
// place, 2 nothing, the tone alone; wave is 0 square,
// 1 sawtooth, 2 sine, 3 triangle. Levels in dB. The caller keeps the values within its bounds;
// a value that is not finite, or a reference or threshold not above zero, is refused.
struct NampliviTunerSettings {
    uint32_t size, enabled, under, wave;
    double referenceHz, thresholdCents, hysteresisMs, toneDb, baseDb, octaveOneDb, octaveTwoDb;
};
// The note last locked (a MIDI number) and the input's distance from it; locks counts the locks,
// so that a reader sees a new lock of the same note. played counts the notes struck whose pitch has
// settled, changed the times the distance changed while a note rang; settledCents is the distance at
// the last of these. A reader of the struct as it was before played passes its smaller size.
struct NampliviTunerReading {
    uint32_t size, locked;
    int32_t note, reserved;
    uint64_t locks;
    double cents, frequency;
    uint64_t played, changed;
    double settledCents;
};
// Additive ABI-1 extension: a NAM model's loudness on the engine's reference recording, by which
// the output mode Normalized corrects it, to -18. reference is the version of the recording and of
// the measurement: a loudness stored with another version is to be measured again. failure: 0,
// measured; 1, the model is silent on the recording; 2, its output on it is not finite. loudnessDb
// is 0 on a failure.
struct NampliviModelLoudness {
    uint32_t size, reference, failure, reserved;
    double loudnessDb;
};
// Measures the model of a plan's asset, {"path","sha256","submodel"}, on any thread, with no handle
// and no lock: several threads may measure at once. A model whose file gives no sample rate is
// measured at 48 kHz, the chain's rate, without consent, since nothing plays. Refused: a file a plan
// would refuse, a model whose known rate is not 48 kHz.
// A plan's asset may carry what this call gave, as "measured": {"reference","failure","loudnessDb"}:
// the block is then not measured again as it loads. A value of another reference, or malformed, is
// left aside and the model measured.
NAMPLIVI_API int32_t namplivi_measure_model(const char* json, uint32_t length, NampliviModelLoudness* out, uint32_t size);
// The version of the reference recording and of the measurement this engine makes.
NAMPLIVI_API uint32_t namplivi_loudness_reference();
// Additive ABI-1 extension: what a NAM model does to the timing and the sign of what it receives,
// by which a section aligns its lanes. method is the version of the measurement: an alignment stored
// with another one is to be measured again. verdict: 0, known; 1, the model's output does not answer
// its input clearly enough to tell; 2, two arrivals under a millisecond apart weigh the same.
// delayFrames, at 48 kHz, whole or not, and inverted are 0 unless the verdict is.
struct NampliviModelAlignment {
    uint32_t size, method, verdict, inverted;
    double delayFrames;
};
// Measures the model of a plan's asset as namplivi_measure_model does, under the same conditions.
// A plan's "measured" may carry the result as "alignment": {"method","verdict","delayFrames",
// "inverted"}, the last one a boolean, with or without the loudness: each is taken, or measured as the
// block loads, apart from the other.
NAMPLIVI_API int32_t namplivi_measure_alignment(const char* json, uint32_t length, NampliviModelAlignment* out, uint32_t size);
// The version of the measurement of alignment this engine makes.
NAMPLIVI_API uint32_t namplivi_alignment_method();
NAMPLIVI_API int32_t namplivi_rate_info(uint64_t handle, NampliviRateInfo* out, uint32_t size);
NAMPLIVI_API uint32_t namplivi_abi_version();
NAMPLIVI_API uint32_t namplivi_features();
NAMPLIVI_API int32_t namplivi_create(uint64_t* handle);
NAMPLIVI_API int32_t namplivi_destroy(uint64_t handle);
NAMPLIVI_API int32_t namplivi_error(char* out, uint32_t capacity, uint32_t* needed);
// The calling thread's last error as JSON {"text","values":[value]}: its sentence, in English in
// this DLL, with {0}, {1}… where namplivi_error has the values, which are given apart for the
// application to translate the sentence and fill it. Additive ABI-1 extension.
NAMPLIVI_API int32_t namplivi_error_reason(char* out, uint32_t capacity, uint32_t* needed);
// The ASIO drivers installed, feature ASIO, or on macOS the Core Audio devices, as JSON
// {"drivers":[{"name","inputs":[name],"outputs":[name],"sampleRates":[hz],"bufferSizes":[frames],
// "currentRate","preferredFrames","error"}]}, each driver loaded to be read unless it is the one
// this handle has open; a driver that fails to load is listed with its error and empty lists. The
// devices that play come first, then those that only record, which list no output. Loads and
// closes drivers: call it on the thread that opens and closes them.
NAMPLIVI_API int32_t namplivi_asio_drivers(uint64_t handle, char* out, uint32_t capacity, uint32_t* needed);
// {"driver","sampleRate","requestedFrames","inputChannel","outputLeft","outputRight"}; channels
// count from 0. driver names the ASIO driver, the input and the output; one without inputs plays
// with silence in. An optional "inputDevice", on macOS, names another device the input comes from:
// JUCE joins the two in a private aggregate, clocked by the output, the input's drift corrected.
// An ASIO driver is refused any input device but itself. A sampleRate of 0 is the driver's current rate and requestedFrames of 0 its
// preferred size. An optional "output", the name of a WASAPI render endpoint, sends the sound to
// that endpoint, opened in shared mode, instead of the driver's outputs, which stay silent: the
// driver's callback stays the clock master, and a buffer with a variable-ratio resampler steered
// by its fill bridges the two clocks. namplivi_device_state then reports it under "output"; outputLatency
// in NampliviTelemetry is the buffer's target plus the endpoint's queue and stream latency, in the
// driver's frames. namplivi_mute(1) also drops what the endpoint queued.
NAMPLIVI_API int32_t namplivi_open(uint64_t handle, const char* json, uint32_t length);
// The WASAPI render endpoints active now, as JSON {"outputs":[name]}, by their friendly names.
// Call it on the thread that opens and closes devices.
NAMPLIVI_API int32_t namplivi_wasapi_outputs(char* out, uint32_t capacity, uint32_t* needed);
NAMPLIVI_API int32_t namplivi_offline(uint64_t handle, double rate, uint32_t block);
// Offline test harness: schedule plan exchanges through the same ramps and retirement
// path as the device callback. namplivi_process drives time; no device is touched.
NAMPLIVI_API int32_t namplivi_offline_schedule(uint64_t handle, uint32_t enabled);
NAMPLIVI_API int32_t namplivi_stop(uint64_t handle);
NAMPLIVI_API int32_t namplivi_collect(uint64_t handle);
NAMPLIVI_API int32_t namplivi_cancel(uint64_t handle, uint64_t revision);
// The plan: the list of the chain's nodes, or {"nodes":[...],"volumeDb":dB}, the volume of the whole
// chain, -60 to 24, 0 when it is not given. It acts before the final ceiling, and not on the tuner.
NAMPLIVI_API int32_t namplivi_plan(uint64_t handle, const char* json, uint32_t length, uint64_t revision);
// Additive ABI-1 extension: a file of a plan, in memory. sha256 is its fingerprint, 64 hexadecimal
// digits and a NUL.
struct NampliviFile { const char* sha256; const void* bytes; uint64_t size; };
// namplivi_plan, its NAM models and IRs taken from `files` by their "sha256": no file is opened and
// "path" is left aside. Nothing of `files` is kept after the call, so each plan comes with all of its
// own, those of the plan that plays included.
NAMPLIVI_API int32_t namplivi_plan_files(uint64_t handle, const char* json, uint32_t length, uint64_t revision,
    const NampliviFile* files, uint32_t count);
// Full [{id,parameters:{"gain.db":dB,...}}] snapshot for the latest plan; omitted
// gain = 0. No plan cancellation, suspension or model loading; an accepted update
// cancels the meter request in flight. Reject the entire update on error. The list may stand as the
// "nodes" of an object, beside "volumeDb", the chain's volume; without one, the volume stays.
NAMPLIVI_API int32_t namplivi_parameters(uint64_t handle, const char* json, uint32_t length, uint64_t structureRevision);
// Additive ABI-1 extension: the machine's sound settings, as JSON {"inputMaximumDbu","oversampling"}, whole each time: a
// key absent or null is not set, one this engine does not know is left aside. They outlive every open,
// stop and plan of the handle, and take effect at once on the chain that plays, which is not loaded
// again; a change then counts as one of parameters. inputMaximumDbu, from -60 to 60: the level in dBu
// at the interface's input that reaches its maximum. Each NAM block that plays with no other one that
// plays before it on its path, each lane counting apart, then gets that level less the one its model
// declares as a gain before it, 60 dB at the most; none without a declared level. A NAM block, Raw or
// Normalized, that plays into another one, whatever other blocks are between them, is given the level its
// model declares for its output less inputMaximumDbu, within the same bound, instead of its mode's gain;
// the one it plays into then gets its input's gain too, so that the two exchange a real level whatever
// the interface's. Only if each NAM block it plays into declares an input level, and each other one that
// plays into those gives its real level too: otherwise all keep their own mode. Without a declared
// output level, it changes nothing. A NAM block that is not heard, its mix at 0 % or its lane
// muted or silenced by another's solo, counts for no other one; the gains follow these settings without
// another plan. A delay's loop model
// never takes part. namplivi_nam_output_info gives these gains as inputCalibrationDb and transmittedDb.
// oversampling, 1, 2, 4 or 8: how many times the chain's rate the NAM models are computed at, a delay's
// loop model included, so that a strong saturation folds fewer frequencies back; an LSTM model, which
// cannot be, plays as with 1. It is the one setting that waits for the next plan: the caller gives the
// chain again, and its models are prepared again without being read. Each NAM block then delays the
// sound by a few frames, which the lanes' alignment and namplivi_rate_info count.
NAMPLIVI_API int32_t namplivi_sound_settings(uint64_t handle, const char* json, uint32_t length);
NAMPLIVI_API int32_t namplivi_parameter_poll(uint64_t handle, NampliviParameterTelemetry* out, uint32_t size);
// Additive ABI-1, feature NAM_OUTPUT. Control-only JSON snapshot, <=65536 bytes
// including NUL. Prepared model metadata, availability and requested target;
// appliedSequence acknowledges snapshot consumption, not completion of smoothing.
// A block that asks for Normalized on a model whose correction is not available is accepted and
// plays Raw: its normalization.reason then says why, in English as namplivi_error_reason's text;
// null when the correction is available or no model is prepared. requestedMode stays the mode the
// block asks for while transmittedDb replaces its gain. normalization.measured is the
// model's measurement as a plan's asset carries it, normalization.stored whether the plan brought it.
// alignment.measured and alignment.stored say the same of the model's alignment; measured is null when
// no model is prepared.
// modelSubmodel is the size the plan named.
NAMPLIVI_API int32_t namplivi_nam_output_info(uint64_t handle, char* out, uint32_t capacity, uint32_t* needed);
// Descriptive meter: one request, exact 2-second processed window. No device opening.
NAMPLIVI_API int32_t namplivi_nam_meter_start(uint64_t handle, const char* nodeId, uint32_t nodeIdLength,
    uint64_t structureRevision, uint64_t parameterSequence, uint64_t* requestId);
NAMPLIVI_API int32_t namplivi_nam_meter_cancel(uint64_t handle, uint64_t requestId);
// JSON <=16384 bytes including NUL. Terminal result survives stop, until next start.
NAMPLIVI_API int32_t namplivi_nam_meter_poll(uint64_t handle, char* out, uint32_t capacity, uint32_t* needed);
NAMPLIVI_API int32_t namplivi_mute(uint64_t handle, uint32_t muted);
NAMPLIVI_API int32_t namplivi_tuner(uint64_t handle, const NampliviTunerSettings* settings, uint32_t size);
NAMPLIVI_API int32_t namplivi_tuner_poll(uint64_t handle, NampliviTunerReading* out, uint32_t size);
// Additive ABI-1 extension: one beep on the left output, a silence, the same beep on the right one, over
// what the open device plays, held by the mute and the suspension, the mute ending it. namplivi_levels
// counts none of it. Asked again while it plays, it goes on alone. Never blocks.
NAMPLIVI_API int32_t namplivi_sound_test(uint64_t handle);
// Additive ABI-1 extension: the same sound alone, at its own level, in place of what the open device
// plays: the chain is suspended and the output let out, the mute still ending it. The caller makes sure
// no emergency mute came since it decided to play it. namplivi_sound_test_playing writes 1 while a test
// sound asked for has not ended, 0 otherwise.
NAMPLIVI_API int32_t namplivi_sound_test_alone(uint64_t handle);
NAMPLIVI_API int32_t namplivi_sound_test_playing(uint64_t handle, uint32_t* playing);
NAMPLIVI_API int32_t namplivi_suspend(uint64_t handle, uint32_t suspended);
NAMPLIVI_API int32_t namplivi_poll(uint64_t handle, NampliviTelemetry* out, uint32_t size);
// Additive ABI-1 extension: the sound between two looks at it. The counts only grow, for as long as
// the handle lives; the peaks are the largest since `reader`, below 4, last called, so that readers
// do not take each other's. Frames and peaks are counted whether the sound is let out or muted.
// inputClipped counts the input's frames at the converter's maximum, outputClipped those of the chain's
// output over its ceiling, which are cut there except in a host; outputPeak is the peak before that
// cut. Neither looks at the output while the
// tuner plays in place of the chain, nor during the ramps from one plan to the next: a block that
// comes or goes passes through its dry input, so that a loud guitar clips between two chains that each
// stay 11 dB under it (measured by the engine's test of the transitions). loadPeak is the largest
// share of its period a callback took, 1 being all of it; busySeconds over playedSeconds is the
// mean share. Concurrent-safe, and never blocks.
struct NampliviLevels {
    uint32_t size, abi;
    uint64_t inputClipped, outputClipped;
    double inputPeak, outputPeak, loadPeak, busySeconds, playedSeconds;
};
NAMPLIVI_API int32_t namplivi_levels(uint64_t handle, uint32_t reader, NampliviLevels* out, uint32_t size);
// Additive ABI-1 extension: how loud a lane is, to compare it with the others of its section. energy is
// the sum, over the frames and both channels, of the square of what its blocks give, under the
// K-weighting of ITU-R BS.1770; its loudness between two looks is 10 log10 of the energy added over
// the frames added. Before the lane's own volume, pan, polarity, delay, mute and solo. Both only
// grow while the plan stays, and start again from 0 with the next; they stay still while the section
// is bypassed. An error for a node that is not a lane of the last plan. Never waits for a plan being
// prepared.
struct NampliviLaneLevel { uint32_t size, abi; uint64_t frames; double energy; };
NAMPLIVI_API int32_t namplivi_lane_level(uint64_t handle, const char* laneId, uint32_t laneIdLength, NampliviLaneLevel* out, uint32_t size);
// Additive ABI-1 extension: the note a harmonizer block of the last plan recognizes now, a MIDI number
// at the block's reference pitch, -1 while it recognizes none, bypassed included. An error for a node
// that is not a harmonizer of the last plan. Never waits for a plan being prepared.
NAMPLIVI_API int32_t namplivi_harmonizer_note(uint64_t handle, const char* blockId, uint32_t blockIdLength, int32_t* note);
// Additive ABI-1: what each block of the chain that plays takes of the time available, as JSON
// [{"id","share"}] in the plan's order, 1 being all of it: the mean of the last second, or since the
// chain plays if that is less. A block's share holds its model, its IR and its output; a bypassed one's is 0.
// Sections and lanes are not listed. Empty without a plan. Never waits for a plan being loaded.
NAMPLIVI_API int32_t namplivi_block_costs(uint64_t handle, char* out, uint32_t capacity, uint32_t* needed);
NAMPLIVI_API int32_t namplivi_process(uint64_t handle, const float* input, float* output, uint32_t frames);
// Offline stereo bus observation. namplivi_process returns the left bus.
// Output planes must not overlap; input may be exactly one output plane.
NAMPLIVI_API int32_t namplivi_process_stereo(uint64_t handle, const float* input, float* left, float* right, uint32_t frames);
NAMPLIVI_API int32_t namplivi_allocation_selftest();
// Additive ABI-1: hosting by a plugin, where the host drives time. namplivi_host_prepare configures the
// engine at the host's rate with a chain block of `block` frames, sounding. Plans go through
// namplivi_cancel and namplivi_plan as on a device: a plan replaces one the audio thread has not taken yet,
// and a failed plan leaves the playing one sounding. The output is not cut at its ceiling: under it the
// sound is bit for bit an application's, over it the host gets it whole.
NAMPLIVI_API int32_t namplivi_host_prepare(uint64_t handle, double rate, uint32_t block);
// The audio side of a prepared handle, valid until the next namplivi_host_prepare, namplivi_stop or namplivi_destroy.
typedef struct NampliviHostAudio NampliviHostAudio;
NAMPLIVI_API int32_t namplivi_host_audio(uint64_t handle, NampliviHostAudio** audio);
// Audio thread: no lock, no allocation, no handle lookup. Never concurrent with namplivi_host_prepare,
// namplivi_stop or namplivi_destroy. Input null is silence; inputRight null is input again, and only a plan of
// two input channels hears it; left and right are distinct; frames <= 8192.
NAMPLIVI_API void namplivi_host_render(NampliviHostAudio* audio, const float* input, const float* inputRight, float* left, float* right, uint32_t frames);
// Additive ABI-1, audio thread: the host's tempo in beats per minute for the blocks rendered from
// now on, 0 or below when it gives none. A delay synced to tempo follows it; without it, its own.
NAMPLIVI_API void namplivi_host_tempo(NampliviHostAudio* audio, double bpm);
// Additive ABI-1, audio thread or control: by how many dB, from 0, the host's side raises the sound
// before and after the chain, for the tail alone.
NAMPLIVI_API void namplivi_host_raise(NampliviHostAudio* audio, double decibels);
// Additive ABI-1: how long the chain goes on sounding once its input stops, until it stays under
// -100 dBFS (TailSilenceDb, tail.h): the tails of the blocks in series added up, the longest of
// parallel lanes; infinity when its repeats never die away; 0 without a plan. It follows the plan and the
// parameters as they are given, then the host's tempo and its raise. The delay the chain adds is not counted.
// The tail is valid until namplivi_destroy; its seconds are read from any thread, without a lock.
typedef struct NampliviTail NampliviTail;
NAMPLIVI_API int32_t namplivi_tail(uint64_t handle, const NampliviTail** tail);
NAMPLIVI_API double namplivi_tail_seconds(const NampliviTail* tail);
// Additive ABI-1: the input channels of the plans published from now on. 1, the default: one
// signal through the chain. 2: each input channel through the chain on its own, every block with
// its own state, a NAM block with one model per channel, so the cost of the chain doubles.
NAMPLIVI_API int32_t namplivi_input_channels(uint64_t handle, uint32_t channels);
// Additive ABI-1: what the open device did by itself, as JSON {"faults","restarts","replans",
// "lost","reason"}. faults counts the buffers the device gave wrong, apart from NampliviTelemetry.faults,
// the engine's own: a device fault silences its buffer only, and the sound comes back by the
// ordinary ramp. restarts counts the times the device started again by itself and the engine took
// its new rate and period and went on; replans, those of them that changed the chain's block: the
// plan is dropped, and plays again once a new one is published and let in. lost: the device stopped
// or failed and plays no more until opened again; reason, the last such event in the driver's
// words, or the engine's when it gave none. A new open clears lost. Concurrent-safe.
NAMPLIVI_API int32_t namplivi_device_state(uint64_t handle, char* out, uint32_t capacity, uint32_t* needed);
// Additive ABI-1: once an ASIO driver asked for a reset, as when its rate changes in its own panel,
// or JUCE reopened it by itself, reopens it with the rate and buffer size the driver has now,
// counted as one restart (namplivi_device_state). JUCE's own reopening, which a reset pending here
// forestalls, keeps the old size and asks the driver for the old rate; after it the engine plays
// nothing until this call. On macOS, once Core Audio changed the rate of a device the engine
// opened, or the period it plays at, reopens it with the device's rate, counted as one restart;
// once the device is gone, takes it for lost (namplivi_device_state). Nothing to do otherwise.
// Call it on the thread that opens and closes drivers: on Windows, which dispatches JUCE's
// messages, before and after dispatching them; on macOS, where the engine has no JUCE message
// loop, regularly, as the application does between jobs.
NAMPLIVI_API int32_t namplivi_device_settle(uint64_t handle);
// Additive ABI-1, feature ASIO: shows the named ASIO driver's own panel, in its modal loop, on the
// calling thread: the thread that opens and closes drivers. On the driver the handle plays through,
// when the panel kept the user, the driver is reopened at once with the rate and size it has now,
// counted as a restart (namplivi_device_state), and *reopened is 1.
NAMPLIVI_API int32_t namplivi_driver_panel(uint64_t handle, const char* name, uint32_t length, uint32_t* reopened);
#if defined(NAMPLIVI_TEST_HOOKS) && NAMPLIVI_TEST_HOOKS
// Test builds only: a device the test drives in place of a driver. namplivi_test_device_open opens it at
// `rate` and `frames`, two outputs and one input, an input latency of 64 and an output latency of 96; namplivi_test_device_render is one buffer of it, with
// `outputs` channels (1: the right one missing). namplivi_test_device_event does what JUCE does by
// itself: 0, a reset reopening at `rate` and `frames`; 1, a reset whose reopening fails with `text`;
// 2, an error of the driver saying `text`; 3, a stop of the device by itself; 4, the driver taking
// `rate` and `frames` by itself, in its panel, and asking for a reset that JUCE has not carried out
// yet. namplivi_test_driver_open opens, as namplivi_open opens an ASIO driver, a simulated driver at `rate` and
// `frames` whose settings outlive its devices, so that the engine can reopen it.
NAMPLIVI_API int32_t namplivi_test_device_open(uint64_t handle, double rate, uint32_t frames);
NAMPLIVI_API int32_t namplivi_test_driver_open(uint64_t handle, double rate, uint32_t frames);
NAMPLIVI_API int32_t namplivi_test_device_render(uint64_t handle, const float* input, float* left, float* right, uint32_t frames, uint32_t outputs);
NAMPLIVI_API int32_t namplivi_test_device_event(uint64_t handle, uint32_t event, double rate, uint32_t frames, const char* text, uint32_t length);
// Test builds only: calls held(context) holding the engine's control lock and its handle table, so
// that a test can show that a path takes neither.
NAMPLIVI_API int32_t namplivi_hold_control(uint64_t handle, void (*held)(void* context), void* context);
// Test builds only: listing(context) is called by namplivi_asio_drivers before it loads each driver, so
// that a test can show what that load holds.
NAMPLIVI_API int32_t namplivi_test_listing(uint64_t handle, void (*listing)(void* context), void* context);
// Test builds only: 1 when this process has JUCE's message manager, 0 otherwise. Where there is none,
// JUCE drops its messages instead of delivering them on the main thread.
NAMPLIVI_API int32_t namplivi_test_message_manager(void);
// Test builds only: namplivi_test_device_open with a simulated separate output at `outputRate`, asking
// `outputFrames` at a time, its own delay `outputFrames`; namplivi_test_output_render pulls `frames` from
// it as the endpoint's thread would.
NAMPLIVI_API int32_t namplivi_test_separate_open(uint64_t handle, double rate, uint32_t frames, double outputRate, uint32_t outputFrames);
NAMPLIVI_API int32_t namplivi_test_output_render(uint64_t handle, float* left, float* right, uint32_t frames);
// Test builds only: namplivi_test_device_open with the WASAPI endpoint `name` as the separate output,
// opened as namplivi_open opens it. The test device's callbacks run only when a test renders.
NAMPLIVI_API int32_t namplivi_test_separate_wasapi(uint64_t handle, double rate, uint32_t frames, const char* name, uint32_t length);
// Test builds only: opens the WASAPI endpoint `name` in shared mode, plays nothing, and writes its
// format as JSON {"rate","frames","bufferFrames","streamLatency","latency","format"}.
NAMPLIVI_API int32_t namplivi_test_wasapi_shared(const char* name, uint32_t length, char* out, uint32_t capacity, uint32_t* needed);
// Test builds only: tap(context, input, left, right, frames) is called in each device callback
// after the engine has written its output, to replace it. input is the configured input channel,
// or null; right is null when both outputs are one channel. Set or cleared with no device open.
NAMPLIVI_API int32_t namplivi_test_device_tap(uint64_t handle, void (*tap)(void* context, const float* input, float* left, float* right, int frames), void* context);
// Test builds only: how many models this process built on the A2 engine, so that a test can tell that
// it plays them: NAM Core's own calculations sound the same.
NAMPLIVI_API uint64_t namplivi_test_a2_models();
// Test builds only: how many plans this process holds, so that a test can tell that one was freed.
NAMPLIVI_API uint64_t namplivi_test_plans();
#endif
