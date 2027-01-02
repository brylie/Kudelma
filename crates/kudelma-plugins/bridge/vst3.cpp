// Kudelma's implementation of the official MIT VST 3 interfaces.
// A single component also provides the editor controller and MIDI map.
#include "instrument.hpp"
#ifdef __APPLE__
#include <CoreFoundation/CoreFoundation.h>
#endif
#include <pluginterfaces/base/ibstream.h>
#include <pluginterfaces/base/keycodes.h>
#include <pluginterfaces/gui/iplugview.h>
#if defined(_WIN32) || defined(__linux__)
#include <pluginterfaces/gui/iplugviewcontentscalesupport.h>
#endif
#include <pluginterfaces/vst/ivstaudioprocessor.h>
#include <pluginterfaces/vst/ivsteditcontroller.h>
#include <pluginterfaces/vst/ivstevents.h>
#include <pluginterfaces/vst/ivstmidicontrollers.h>
#include <pluginterfaces/vst/ivstparameterchanges.h>
#include <pluginterfaces/vst/ivstprocesscontext.h>
#include <pluginterfaces/vst/vstspeaker.h>

namespace {
using namespace kudelma;
using namespace Steinberg;
using namespace Steinberg::Vst;

#ifdef KP_PLAYER
constexpr TUID uid = INLINE_UID(0x81365D2C, 0x53A64DA5, 0x90D7CA03, 0x7A13204F);
#else
constexpr TUID uid = INLINE_UID(0x50A66A9F, 0x4E894F07, 0xBCAE178D, 0x6F1E7F7A);
#endif

/// All interface IDs come from the SDK headers.
bool equal(const TUID a, const TUID b) {
    return a && b && !std::memcmp(a, b, sizeof(TUID));
}

/// Return an owned reference through the exact interface requested.
template<class T>
tresult give(void **out, T *ref) {
    *out = ref;
    ref->addRef();
    return kResultOk;
}

/// A host may replace the component handler, or release it before termination.
template<class T>
void replace(T *&old, T *next) {
    if (next) next->addRef();
    if (old) old->release();
    old = next;
}

#if defined(__linux__)
const auto platform = kPlatformTypeX11EmbedWindowID;

/// Linux hosts can expose the run loop through the factory context or the frame.
struct Loop {
    Linux::IRunLoop *host = nullptr;
    Loop() = default;
    Loop(const Loop &) = delete;
    Loop &operator=(const Loop &) = delete;
    ~Loop() { if (host) host->release(); }

    void query(FUnknown *source) {
        void *out = nullptr;
        if (source && source->queryInterface(Linux::IRunLoop_iid, &out) != kResultOk) out = nullptr;
        if (host) host->release();
        host = static_cast<Linux::IRunLoop *>(out);
    }
};

/// The timer holds no view reference. A late callback after removal is inert.
class Timer final : public Linux::ITimerHandler {
    std::atomic<uint32> refs{1};
public:
    void *target = nullptr;
    tresult PLUGIN_API queryInterface(const TUID iid, void **out) override {
        if (!out) return kInvalidArgument;
        *out = nullptr;
        if (equal(iid, FUnknown_iid) || equal(iid, Linux::ITimerHandler_iid))
            return give(out, static_cast<Linux::ITimerHandler *>(this));
        return kNoInterface;
    }
    uint32 PLUGIN_API addRef() override { return ++refs; }
    uint32 PLUGIN_API release() override {
        uint32 n = --refs;
        if (!n) delete this;
        return n;
    }
    void PLUGIN_API onTimer() override { if (target) pollView(target); }
};
#elif defined(_WIN32)
const auto platform = kPlatformTypeHWND;
#else
const auto platform = kPlatformTypeNSView;
#endif

/// One native attachment for one editor. It keeps the instrument alive.
class View final : public IPlugView
#if defined(_WIN32) || defined(__linux__)
    , public IPlugViewContentScaleSupport
#endif
{
    ViewSize dimensions, requested{0};
    IPlugFrame *hostFrame = nullptr;
    std::atomic<uint32> refs{1};
    Surface &surface;
    IEditController *owner;
    void *view = nullptr;
    std::array<bool, KEY_ENTER + 1> handled{};

    /// Some hosts send an ASCII character without a virtual key code.
    static int16 virtualKey(char16 text, int16 code) {
        if (code) return code;
        switch (text) {
            case '\t': return KEY_TAB;
            case ' ': return KEY_SPACE;
            case '\r': case '\n': return KEY_RETURN;
            default: return 0;
        }
    }
#ifdef __linux__
    Loop frame;
    Timer *timer = nullptr;
    Linux::IRunLoop *activeLoop() const { return frame.host ? frame.host : context.host; }
    bool startTimer() {
        auto loop = activeLoop();
        if (!loop) return false;
        timer = new (std::nothrow) Timer;
        if (!timer) return false;
        timer->target = view;
        if (loop->registerTimer(timer, 33) == kResultOk) return true;
        timer->target = nullptr;
        timer->release();
        timer = nullptr;
        return false;
    }
    void stopTimer() {
        if (!timer) return;
        timer->target = nullptr;
        activeLoop()->unregisterTimer(timer);
        timer->release();
        timer = nullptr;
    }
#endif
public:
#ifdef __linux__
    Loop context;
#endif
    View(Surface &s, IEditController *c) : surface(s), owner(c) { owner->addRef(); }
    ~View() { removed(); if (hostFrame) hostFrame->release(); owner->release(); }
    tresult PLUGIN_API queryInterface(const TUID iid, void **out) override {
        if (!out) return kInvalidArgument;
        *out = nullptr;
        if (equal(iid, FUnknown_iid) || equal(iid, IPlugView_iid))
            return give(out, static_cast<IPlugView *>(this));
#if defined(_WIN32) || defined(__linux__)
        if (equal(iid, IPlugViewContentScaleSupport_iid))
            return give(out, static_cast<IPlugViewContentScaleSupport *>(this));
#endif
        return kNoInterface;
    }
    uint32 PLUGIN_API addRef() override { return ++refs; }
    uint32 PLUGIN_API release() override {
        uint32 n = --refs;
        if (!n) delete this;
        return n;
    }
    tresult PLUGIN_API isPlatformTypeSupported(FIDString type) override {
        return type && Text(type) == platform ? kResultTrue : kResultFalse;
    }
    tresult PLUGIN_API attached(void *parent, FIDString type) override {
        if (!parent || view || isPlatformTypeSupported(type) != kResultTrue) return kResultFalse;
#ifdef __linux__
        if (!activeLoop()) return kResultFalse;
#endif
        view = openView(surface, KeySource::host);
        if (!view) return kResultFalse;
#if defined(_WIN32) || defined(__linux__)
        if (!scaleView(view, dimensions.factor)) { removed(); return kResultFalse; }
#endif
        if (!attachView(view, parent)) { removed(); return kResultFalse; }
#ifdef __linux__
        if (!startTimer()) { removed(); return kResultFalse; }
#endif
        showView(view, true);
        return kResultOk;
    }
    tresult PLUGIN_API removed() override {
#ifdef __linux__
        stopTimer();
#endif
        if (view) closeView(view);
        view = nullptr;
        handled.fill(false);
        return kResultOk;
    }
    tresult PLUGIN_API onWheel(float) override { return kResultFalse; }
    /// Leave host shortcuts and keys outside the active control with the DAW.
    tresult PLUGIN_API onKeyDown(char16 text, int16 code, int16 modifiers) override {
        if (!view || (modifiers & ~kShiftKey)) return kResultFalse;
        bool fine = modifiers & kShiftKey;
        Key action;
        code = virtualKey(text, code);
        switch (code) {
            case KEY_TAB: action = fine ? Key::previous : Key::next; break;
            case KEY_LEFT: action = Key::less; break;
            case KEY_DOWN: action = Key::down; break;
            case KEY_RIGHT: action = Key::more; break;
            case KEY_UP: action = Key::up; break;
            case KEY_ESCAPE: action = Key::cancel; break;
            case KEY_HOME: action = Key::minimum; break;
            case KEY_END: action = Key::maximum; break;
            case KEY_SPACE: case KEY_RETURN: case KEY_ENTER: action = Key::press; break;
            default: return kResultFalse;
        }
        if (!keyView(view, action, fine)) return kResultFalse;
        handled[code] = true;
        return kResultTrue;
    }
    /// Pair only consumed keys. All edits, including repeats, happen on key down.
    tresult PLUGIN_API onKeyUp(char16 text, int16 code, int16) override {
        code = virtualKey(text, code);
        if (code <= 0 || code > KEY_ENTER || !handled[code]) return kResultFalse;
        handled[code] = false;
        return kResultTrue;
    }
    tresult PLUGIN_API getSize(ViewRect *size) override {
        if (!size) return kInvalidArgument;
        *size = ViewRect(0, 0, int32(dimensions.cols()), int32(dimensions.rows()));
        return kResultOk;
    }
    /// Only onSize commits a live resize. Until then getSize reports the old child.
    tresult PLUGIN_API onSize(ViewRect *size) override {
        if (!size) return kInvalidArgument;
        if (dimensions.matches(size->getWidth(), size->getHeight())) return kResultTrue;
#if defined(_WIN32) || defined(__linux__)
        if (requested.matches(size->getWidth(), size->getHeight())) {
            if (view && !scaleView(view, requested.factor)) return kResultFalse;
            dimensions = requested;
            return kResultTrue;
        }
#endif
        return kResultFalse;
    }
    tresult PLUGIN_API onFocus(TBool focused) override {
        if (!focused) handled.fill(false);
        return kResultOk;
    }
#if defined(_WIN32) || defined(__linux__)
    /// Hosts can set the scale before providing a frame or attaching a child.
    tresult PLUGIN_API setContentScaleFactor(ScaleFactor factor) override {
        if (requested.factor || !ViewSize::supports(factor)) return kResultFalse;
        if (dimensions.factor == factor) return kResultTrue;
        if (!hostFrame) {
            if (view) return kResultFalse;
            dimensions = {uint32_t(factor)};
            return kResultTrue;
        }
        requested = {uint32_t(factor)};
        ViewRect rect(0, 0, int32(requested.cols()), int32(requested.rows()));
        auto result = hostFrame->resizeView(this, &rect);
        requested = {0};
        return result == kResultTrue && dimensions.factor == factor ? kResultTrue : kResultFalse;
    }
#endif
    tresult PLUGIN_API setFrame(IPlugFrame *next) override {
#if defined(_WIN32) || defined(__linux__)
        replace(hostFrame, next);
#else
        (void)next;
#endif
#ifdef __linux__
        stopTimer();
        frame.query(next);
        if (view && next && !startTimer()) return kResultFalse;
#endif
        return kResultOk;
    }
    tresult PLUGIN_API canResize() override { return kResultFalse; }
    tresult PLUGIN_API checkSizeConstraint(ViewRect *rect) override {
        if (rect && requested.matches(rect->getWidth(), rect->getHeight())) return kResultTrue;
        return getSize(rect);
    }
};

/// Extra parameter IDs are MIDI destinations only. They are never saved in a preset.
struct Mapping {
    CtrlNumber controller;
    const char *title;
    uint16_t code;
};
#ifdef KP_PLAYER
// One hidden destination per channel and controller. A patch can use any
// of the 128 CCs. Channel pressure and pitch wheel follow them in the SDK.
constexpr ParamID total = kudelma::count + 16 * kCountCtrlNumber;
Mapping mapping(ParamID id) {
    auto cc = CtrlNumber((id - kudelma::count) % kCountCtrlNumber);
    if (cc == kPitchBend) return {cc, "Pitch wheel", 128};
    if (cc == kAfterTouch) return {cc, "Pressure", 129};
    return {cc, "CC", uint16_t(cc)};
}
uint8_t channelOf(ParamID id) { return uint8_t((id - kudelma::count) / kCountCtrlNumber); }
#else
constexpr Mapping mappings[] = {
    {64, "MIDI sustain", 64}, {67, "MIDI soft", 67}, {kPitchBend, "Pitch wheel", 128},
    {120, "All sound off", 120}, {121, "Reset controllers", 121}, {123, "All notes off", 123},
    {66, "MIDI sostenuto", 66}
};
constexpr ParamID total = kudelma::count + std::size(mappings);
Mapping mapping(ParamID id) { return mappings[id - kudelma::count]; }
uint8_t channelOf(ParamID) { return 0; }
#endif

/// A bounded cursor over one of the block's host-owned automation queues.
struct Lane {
    IParamValueQueue *queue = nullptr;
    ParamID id = kNoParamId;
    int32 index = 0, size = 0, at = 0, previous = -1;
    double target = 0, origin = 0;

    /// Reject bad points before they enter the processor.
    bool next(int32 frames) {
        while (index < size) {
            if (queue->getPoint(index++, at, target) == kResultOk && at >= 0 &&
                at < std::max(1, frames) && at >= previous && std::isfinite(target)) {
                target = std::clamp(target, 0., 1.);
                return true;
            }
        }
        queue = nullptr;
        return false;
    }

    /// The previous block's last value lies at sample -1. Interpolate through
    /// consecutive points. Mapped MIDI data and switch changes are steps.
    bool ramp() const {
        return id < kudelma::count && !kp_stepped(id) && origin != target;
    }
};

/// One VST3 object implements both halves of a non-distributable instrument.
class VstInstrument final : public Instrument, public IComponent, public IAudioProcessor,
                       public IEditController, public IMidiMapping, public IProcessContextRequirements {
    std::atomic<uint32> refs{1};
    IComponentHandler *handler = nullptr;
    bool initialized = false;
    bool output = true, events = true;
    double requestedRate = 48000.;
    // Room for all host mappings, off the audio thread's stack. Process only
    // touches the prefix of lanes the host actually supplied.
    std::array<Lane, total> lanes{};

public:
#ifdef __linux__
    Loop context;
#endif
    ~VstInstrument() override { setComponentHandler(nullptr); }

    /// Every interface hands out the same canonical FUnknown identity.
    tresult PLUGIN_API queryInterface(const TUID iid, void **out) override {
        if (!out) return kInvalidArgument;
        *out = nullptr;
        if (equal(iid, FUnknown_iid) || equal(iid, IComponent_iid) || equal(iid, IPluginBase_iid))
            return give(out, static_cast<IComponent *>(this));
        if (equal(iid, IAudioProcessor_iid)) return give(out, static_cast<IAudioProcessor *>(this));
        if (equal(iid, IEditController_iid)) return give(out, static_cast<IEditController *>(this));
        if (equal(iid, IProcessContextRequirements_iid))
            return give(out, static_cast<IProcessContextRequirements *>(this));
        if (equal(iid, IMidiMapping_iid)) return give(out, static_cast<IMidiMapping *>(this));
        return kNoInterface;
    }
    uint32 PLUGIN_API addRef() override { return ++refs; }
    uint32 PLUGIN_API release() override {
        uint32 n = --refs;
        if (!n) delete this;
        return n;
    }
    tresult PLUGIN_API initialize(FUnknown *) override {
        if (initialized) return kResultFalse;
        initialized = true;
        return kResultOk;
    }
    tresult PLUGIN_API terminate() override {
        deactivate();
        setComponentHandler(nullptr);
        initialized = false;
        return kResultOk;
    }
    tresult PLUGIN_API getControllerClassId(TUID) override { return kNotImplemented; }
    tresult PLUGIN_API setIoMode(IoMode) override { return kResultOk; }

    /// There is one 16-channel keyboard input and one stereo audio output.
    int32 PLUGIN_API getBusCount(MediaType type, BusDirection dir) override {
        return (type == kAudio && dir == kOutput) || (type == kEvent && dir == kInput);
    }
    tresult PLUGIN_API getBusInfo(MediaType type, BusDirection dir, int32 index, BusInfo &info) override {
        if (index || !getBusCount(type, dir)) return kInvalidArgument;
        info = {};
        info.mediaType = type;
        info.direction = dir;
        info.channelCount = type == kAudio ? 2 : 16;
        copy(info.name, type == kAudio ? "Stereo" : "Keyboard and pedals");
        info.busType = kMain;
        info.flags = BusInfo::kDefaultActive;
        return kResultOk;
    }
    tresult PLUGIN_API getRoutingInfo(RoutingInfo &, RoutingInfo &) override { return kNotImplemented; }
    tresult PLUGIN_API activateBus(MediaType type, BusDirection dir, int32 index, TBool active) override {
        if (index || !getBusCount(type, dir)) return kInvalidArgument;
        (type == kAudio ? output : events) = active != 0;
        return kResultOk;
    }
    tresult PLUGIN_API setActive(TBool value) override {
        if (value) return initialized && activate(requestedRate) ? kResultOk : kResultFalse;
        deactivate();
        return kResultOk;
    }
    tresult PLUGIN_API setBusArrangements(SpeakerArrangement *, int32 ins, SpeakerArrangement *out, int32 outs) override {
        return !ins && outs == 1 && out && out[0] == SpeakerArr::kStereo ? kResultTrue : kResultFalse;
    }
    tresult PLUGIN_API getBusArrangement(BusDirection dir, int32 index, SpeakerArrangement &arr) override {
        if (dir != kOutput || index) return kInvalidArgument;
        arr = SpeakerArr::kStereo;
        return kResultOk;
    }
    tresult PLUGIN_API canProcessSampleSize(int32 size) override {
        return size == kSample32 || size == kSample64 ? kResultTrue : kResultFalse;
    }
    /// Only the modular instrument follows the host timeline.
    uint32 PLUGIN_API getProcessContextRequirements() override {
        return player ? kNeedTransportState | kNeedTempo | kNeedProjectTimeMusic | kNeedTimeSignature : 0;
    }
    uint32 PLUGIN_API getLatencySamples() override { return 0; }
    uint32 PLUGIN_API getTailSamples() override { return tail(); }
    tresult PLUGIN_API setupProcessing(ProcessSetup &setup) override {
        if (engine || setup.maxSamplesPerBlock < 1 ||
            !(setup.sampleRate >= 1000. && setup.sampleRate <= 1536000.) ||
            canProcessSampleSize(setup.symbolicSampleSize) != kResultTrue) return kResultFalse;
        requestedRate = setup.sampleRate;
        return kResultOk;
    }
    tresult PLUGIN_API setProcessing(TBool processing) override {
        if (!engine) return kResultFalse;
        if (!processing) kp_reset(engine, state);
        return kResultOk;
    }
    tresult PLUGIN_API process(ProcessData &block) override;

    /// The controller is part of this instance and has the same state chunk.
    tresult PLUGIN_API setComponentState(IBStream *stream) override { return setState(stream); }
    tresult PLUGIN_API setState(IBStream *stream) override { return preset(stream, true); }
    tresult PLUGIN_API getState(IBStream *stream) override { return preset(stream, false); }

    /// Convert a stream result to a count or an error.
    tresult preset(IBStream *stream, bool load) {
        if (!stream) return kInvalidArgument;
        bool ok = transfer(state, load, [stream, load](uint8_t *bytes, int32 n) {
            int32 done = 0;
            auto r = load ? stream->read(bytes, n, &done) : stream->write(bytes, n, &done);
            return r == kResultOk ? done : -1;
        });
        return ok ? kResultOk : kResultFalse;
    }

    /// Public parameters have the same IDs in both formats.
    int32 PLUGIN_API getParameterCount() override { return total; }
    tresult PLUGIN_API getParameterInfo(int32 index, ParameterInfo &info) override {
        if (index < 0 || uint32(index) >= total) return kInvalidArgument;
        ParamID id = uint32(index);
        info = {};
        info.id = id;
        bool mapped = id >= kudelma::count;
        const char *name = mapped ? mapping(id).title : kp_name(id);
#ifdef KP_PLAYER
        char label[48];
        if (mapped) {
            auto cc = mapping(id).controller;
            if (cc < 128) std::snprintf(label, sizeof(label), "Ch %d CC %d", channelOf(id) + 1, int(cc));
            else std::snprintf(label, sizeof(label), "Ch %d %s", channelOf(id) + 1, name);
            name = label;
        }
#endif
        copy(info.title, name);
        copy(info.shortTitle, name);
        if (!kp_stepped(id)) copy(info.units, "%");
        info.stepCount = kp_stepped(id) ? 1 : 0;
        info.defaultNormalizedValue = mapped ? getParamNormalized(id) : kp_default(id);
        info.flags = mapped ? ParameterInfo::kIsHidden | ParameterInfo::kIsReadOnly :
                              ParameterInfo::kCanAutomate;
        if (id == bypass) info.flags |= ParameterInfo::kIsBypass;
        if (kp_stepped(id) && id != bypass) info.flags |= ParameterInfo::kIsList;
        return kResultOk;
    }
    tresult PLUGIN_API getParamStringByValue(ParamID id, ParamValue v, String128 text) override {
        if (!text || id >= total) return kInvalidArgument;
        char buf[64];
        if (!kp_format(id >= kudelma::count ? uint32(level) : id, v, buf, sizeof(buf))) return kResultFalse;
        auto n = std::strlen(buf);
        if (n && buf[n - 1] == '%') buf[--n] = 0;
        std::copy_n(buf, n + 1, text);
        return kResultOk;
    }
    tresult PLUGIN_API getParamValueByString(ParamID id, TChar *text, ParamValue &v) override {
        if (!text || id >= total) return kInvalidArgument;
        char buf[128]{};
        size_t n = 0;
        while (n < sizeof(buf) - 1 && text[n]) {
            if (text[n] > 127) return kResultFalse;
            buf[n] = char(text[n]);
            ++n;
        }
        if (text[n]) return kResultFalse;
        return kp_parse(id >= kudelma::count ? uint32(level) : id, buf, &v) ? kResultTrue : kResultFalse;
    }
    ParamValue PLUGIN_API normalizedParamToPlain(ParamID id, ParamValue v) override {
        return kp_stepped(id) ? std::round(v) : v * 100.;
    }
    ParamValue PLUGIN_API plainParamToNormalized(ParamID id, ParamValue v) override {
        return std::clamp(kp_stepped(id) ? std::round(v) : v / 100., 0., 1.);
    }
    ParamValue PLUGIN_API getParamNormalized(ParamID id) override {
        if (id >= kudelma::count)
            return id < total && mapping(id).controller == kPitchBend ? 0.5 : 0.;
        return kp_get(state, id);
    }
    tresult PLUGIN_API setParamNormalized(ParamID id, ParamValue value) override {
        if (id >= total || !std::isfinite(value)) return kInvalidArgument;
        if (id < kudelma::count) kp_set(state, id, value);
        return kResultOk;
    }
    tresult PLUGIN_API getMidiControllerAssignment(int32 bus, int16 channel, CtrlNumber cc, ParamID &id) override {
        id = kNoParamId;
        if (bus != 0 || channel < 0 || channel >= 16) return kResultFalse;
#ifdef KP_PLAYER
        if (cc < 0 || cc >= kCountCtrlNumber) return kResultFalse;
        id = kudelma::count + ParamID(channel) * kCountCtrlNumber + ParamID(cc);
        return kResultTrue;
#else
        for (uint32 i = 0; i < std::size(mappings); ++i) {
            if (mappings[i].controller == cc) {
                id = kudelma::count + i;
                return kResultTrue;
            }
        }
        return kResultFalse;
#endif
    }
    tresult PLUGIN_API setComponentHandler(IComponentHandler *h) override {
        replace(handler, h);
        return kResultOk;
    }
    IPlugView *PLUGIN_API createView(FIDString name) override {
        if (!name || Text(name) != ViewType::kEditor) return nullptr;
        auto editor = new (std::nothrow) View(*this, this);
#ifdef __linux__
        if (editor) replace(editor->context.host, context.host);
#endif
        return editor;
    }

#ifdef KP_PLAYER
    /// Opening a file replaces private state and refreshes the host controls.
    void replaced() override {
        if (!handler) return;
        void *ext = nullptr;
        if (handler->queryInterface(IComponentHandler2_iid, &ext) == kResultOk && ext) {
            auto *h = static_cast<IComponentHandler2 *>(ext);
            h->setDirty(true);
            h->release();
        }
        if (handler) handler->restartComponent(kParamValuesChanged);
    }
#endif

    /// Only main-thread gestures talk to the host's component handler.
    void beginGesture(uint32_t id) override { if (handler) handler->beginEdit(id); }
    void edit(uint32_t id, double v) override {
        if (kp_set(state, id, v) && handler) handler->performEdit(id, kp_get(state, id));
    }
    void endGesture(uint32_t id) override { if (handler) handler->endEdit(id); }

private:
    /// Apply a control at the exact sample requested by the host.
    void apply(ParamID id, double v) {
        if (id < kudelma::count) kp_set(state, id, v);
        else if (engine) kp_controller(engine, state, mapping(id).code, float(v), channelOf(id));
    }

    /// VST3 notes can overlap at the same pitch. Release by note ID.
    void note(const Event &e) {
        if (!engine || !events || e.busIndex != 0) return;
        if (e.type == Event::kNoteOnEvent) {
            auto &n = e.noteOn;
            if (n.channel < 0 || n.channel >= 16 || n.pitch < 0 || n.pitch > 127) return;
            kp_note(engine, state, on, n.pitch, n.channel, n.noteId, n.velocity);
        } else if (e.type == Event::kNoteOffEvent) {
            auto &n = e.noteOff;
            if (n.channel < 0 || n.channel >= 16 || n.pitch < 0 || n.pitch > 127) return;
            kp_note(engine, state, off, n.pitch, n.channel, n.noteId, n.velocity);
        } else if (player && e.type == Event::kPolyPressureEvent) {
            auto &n = e.polyPressure;
            if (n.channel < 0 || n.channel >= 16 || n.pitch < 0 || n.pitch > 127) return;
            kp_controller(engine, state, uint16_t(130 + n.pitch), n.pressure, uint8_t(n.channel));
        }
    }
};

/// Merge sorted parameter queues and the event bus with bounded storage.
tresult PLUGIN_API VstInstrument::process(ProcessData &block) {
    int32 frames = block.numSamples;
    if (frames < 0 || (!engine && frames) ||
        (frames && canProcessSampleSize(block.symbolicSampleSize) != kResultTrue))
        return kInvalidArgument;
    auto bus = block.numOutputs > 0 ? block.outputs : nullptr;
    if (bus && bus->numChannels != 2 && bus->numChannels != 0) return kInvalidArgument;
    bool write = output && bus && bus->numChannels == 2;
    if (engine) kp_begin(engine, state);

#ifdef KP_PLAYER
    if (engine) {
        auto ctx = block.processContext;
        auto flags = ctx ? ctx->state : 0;
        bool meter = flags & ProcessContext::kTimeSigValid;
        kp_transport(engine, ctx != nullptr, (flags & ProcessContext::kPlaying) != 0,
            (flags & ProcessContext::kTempoValid) ? ctx->tempo : NAN,
            (flags & ProcessContext::kProjectTimeMusicValid) ? ctx->projectTimeMusic : NAN,
            meter ? ctx->timeSigNumerator : 0, meter ? ctx->timeSigDenominator : 0, 0.);
    }
#endif

    size_t used = 0;
    auto changes = block.inputParameterChanges;
    int32 number = changes ? changes->getParameterCount() : 0;
    for (int32 i = 0; i < number; ++i) {
        auto q = changes->getParameterData(i);
        if (!q) continue;
        auto id = q->getParameterId();
        if (id >= total || used == lanes.size()) continue;
        auto &lane = lanes[used++];
        lane = {};
        lane.id = id;
        lane.queue = q;
        lane.size = q->getPointCount();
        lane.origin = getParamNormalized(id);
        lane.next(frames);
    }

    auto list = block.inputEvents;
    int32 n = list ? list->getEventCount() : 0, index = 0;
    Event e{};
    auto take = [&]() -> bool {
        while (index < n) {
            if (list->getEvent(index++, e) == kResultOk && e.sampleOffset >= 0 &&
                e.sampleOffset < std::max(frames, 1)) return true;
        }
        return false;
    };
    bool have = take(), audible = false;
    int32 at = 0;
    do {
        int32 end = frames;
        for (size_t i = 0; i < used; ++i) {
            auto &lane = lanes[i];
            while (lane.queue && lane.at <= at) {
                apply(lane.id, lane.target);
                lane.previous = lane.at;
                lane.origin = lane.target;
                lane.next(frames);
            }
            if (!lane.queue) continue;
            if (lane.ramp()) {
                double t = (double(at) - lane.previous) / (double(lane.at) - lane.previous);
                apply(lane.id, std::lerp(lane.origin, lane.target, t));
                end = std::min(end, at + 1);
            } else end = std::min(end, lane.at);
        }
        while (have && e.sampleOffset <= at) {
            note(e);
            have = take();
        }
        if (have) end = std::min(end, e.sampleOffset);
        if (frames) {
            if (block.symbolicSampleSize == kSample32)
                audible |= audio<Sample32>(write ? bus->channelBuffers32 : nullptr, at, end);
            else audible |= audio<Sample64>(write ? bus->channelBuffers64 : nullptr, at, end);
        }
        at = end;
    } while (at < frames);
    if (bus) bus->silenceFlags = write && audible ? 0 : 3;
    return kResultOk;
}

/// Fill both ASCII and Unicode class records from one stable identity.
template<class Info>
tresult describe(int32 index, Info *info) {
    if (!info || index) return kInvalidArgument;
    *info = {};
    std::memcpy(info->cid, uid, sizeof(uid));
    info->cardinality = PClassInfo::kManyInstances;
    copy(info->category, kVstAudioEffectClass);
    copy(info->name, product);
    if constexpr (requires { info->vendor; }) {
        copy(info->vendor, brand);
        copy(info->version, kudelma::version);
        copy(info->sdkVersion, kVstVersionString);
        copy(info->subCategories, player ? PlugType::kInstrumentSynth : PlugType::kInstrumentPiano);
    }
    return kResultOk;
}

/// A fresh non-global factory can be released independently by each host.
class Factory final : public IPluginFactory3 {
#ifdef __linux__
    Loop context;
#endif
    std::atomic<uint32> refs{1};
public:
    tresult PLUGIN_API queryInterface(const TUID iid, void **out) override {
        if (!out) return kInvalidArgument;
        *out = nullptr;
        if (equal(iid, FUnknown_iid) || equal(iid, IPluginFactory_iid) ||
            equal(iid, IPluginFactory2_iid) || equal(iid, IPluginFactory3_iid))
            return give(out, static_cast<IPluginFactory3 *>(this));
        return kNoInterface;
    }
    uint32 PLUGIN_API addRef() override { return ++refs; }
    uint32 PLUGIN_API release() override {
        uint32 n = --refs;
        if (!n) delete this;
        return n;
    }
    tresult PLUGIN_API getFactoryInfo(PFactoryInfo *info) override {
        if (!info) return kInvalidArgument;
        *info = PFactoryInfo(brand, site, "", PFactoryInfo::kUnicode);
        return kResultOk;
    }
    int32 PLUGIN_API countClasses() override { return 1; }
    tresult PLUGIN_API getClassInfo(int32 i, PClassInfo *info) override { return describe(i, info); }
    tresult PLUGIN_API getClassInfo2(int32 i, PClassInfo2 *info) override { return describe(i, info); }
    tresult PLUGIN_API getClassInfoUnicode(int32 i, PClassInfoW *info) override { return describe(i, info); }
    tresult PLUGIN_API setHostContext(FUnknown *host) override {
#ifdef __linux__
        context.query(host);
#else
        (void)host;
#endif
        return kResultOk;
    }
    tresult PLUGIN_API createInstance(FIDString cid, FIDString iid, void **out) override {
        if (!out) return kInvalidArgument;
        *out = nullptr;
        if (!equal(cid, uid)) return kNoInterface;
        auto component = new (std::nothrow) VstInstrument;
        if (!component) return kOutOfMemory;
#ifdef __linux__
        replace(component->context.host, context.host);
#endif
        auto result = component->queryInterface(iid, out);
        component->release();
        return result;
    }
};
} // namespace

/// Native module entry points. No mutable global state needs initialisation.
#if defined(__linux__)
extern "C" SMTG_EXPORT_SYMBOL bool ModuleEntry(void *) { return true; }
extern "C" SMTG_EXPORT_SYMBOL bool ModuleExit() { return true; }
#elif defined(_WIN32)
extern "C" SMTG_EXPORT_SYMBOL bool InitDll() { return true; }
extern "C" SMTG_EXPORT_SYMBOL bool ExitDll() { return true; }
#else
extern "C" SMTG_EXPORT_SYMBOL bool bundleEntry(CFBundleRef) { return true; }
extern "C" SMTG_EXPORT_SYMBOL bool bundleExit() { return true; }
#endif
extern "C" SMTG_EXPORT_SYMBOL Steinberg::IPluginFactory *PLUGIN_API GetPluginFactory() {
    return new (std::nothrow) Factory;
}
