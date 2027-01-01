// Kudelma's implementation of the official MIT VST 3 interfaces.
// A single component also provides the editor controller and MIDI map.
#include "piano.hpp"
#ifdef __APPLE__
#include <CoreFoundation/CoreFoundation.h>
#endif
#include <pluginterfaces/base/ibstream.h>
#include <pluginterfaces/base/keycodes.h>
#include <pluginterfaces/gui/iplugview.h>
#include <pluginterfaces/vst/ivstaudioprocessor.h>
#include <pluginterfaces/vst/ivsteditcontroller.h>
#include <pluginterfaces/vst/ivstevents.h>
#include <pluginterfaces/vst/ivstmidicontrollers.h>
#include <pluginterfaces/vst/ivstparameterchanges.h>
#include <pluginterfaces/vst/vstspeaker.h>

namespace {
using namespace piano;
using namespace Steinberg;
using namespace Steinberg::Vst;

constexpr TUID uid = INLINE_UID(0x50A66A9F, 0x4E894F07, 0xBCAE178D, 0x6F1E7F7A);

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
class View final : public IPlugView {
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
    ~View() { removed(); owner->release(); }
    tresult PLUGIN_API queryInterface(const TUID iid, void **out) override {
        if (!out) return kInvalidArgument;
        *out = nullptr;
        if (equal(iid, FUnknown_iid) || equal(iid, IPlugView_iid))
            return give(out, static_cast<IPlugView *>(this));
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
            case KEY_LEFT: case KEY_DOWN: action = Key::less; break;
            case KEY_RIGHT: case KEY_UP: action = Key::more; break;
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
        *size = ViewRect(0, 0, width, height);
        return kResultOk;
    }
    tresult PLUGIN_API onSize(ViewRect *size) override {
        return size && size->getWidth() == int32(width) && size->getHeight() == int32(height)
            ? kResultTrue : kResultFalse;
    }
    tresult PLUGIN_API onFocus(TBool focused) override {
        if (!focused) handled.fill(false);
        return kResultOk;
    }
    tresult PLUGIN_API setFrame(IPlugFrame *next) override {
#ifdef __linux__
        stopTimer();
        frame.query(next);
        if (view && next && !startTimer()) return kResultFalse;
#else
        (void)next;
#endif
        return kResultOk;
    }
    tresult PLUGIN_API canResize() override { return kResultFalse; }
    tresult PLUGIN_API checkSizeConstraint(ViewRect *rect) override { return getSize(rect); }
};

/// Extra parameter IDs are MIDI destinations only. They are never saved in a preset.
struct Mapping {
    CtrlNumber controller;
    const char *title;
    uint16_t code;
};
constexpr Mapping mappings[] = {
    {64, "MIDI sustain", 64}, {67, "MIDI soft", 67}, {kPitchBend, "Pitch wheel", 128},
    {120, "All sound off", 120}, {121, "Reset controllers", 121}, {123, "All notes off", 123},
    {66, "MIDI sostenuto", 66}
};
constexpr ParamID total = piano::count + std::size(mappings);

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
        return id < piano::count && !discrete(id) && origin != target;
    }
};

/// One VST3 object implements both halves of a non-distributable instrument.
class PianoVst final : public Instrument, public IComponent, public IAudioProcessor,
                       public IEditController, public IMidiMapping, public IProcessContextRequirements {
    std::atomic<uint32> refs{1};
    IComponentHandler *handler = nullptr;
    bool initialized = false;
    bool output = true, events = true;
    double requestedRate = 48000.;

public:
#ifdef __linux__
    Loop context;
#endif
    ~PianoVst() override { setComponentHandler(nullptr); }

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
    /// Neither the hammer nor the room requires a tempo, bar or transport clock.
    uint32 PLUGIN_API getProcessContextRequirements() override { return 0; }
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
    tresult PLUGIN_API setState(IBStream *stream) override {
        if (!stream) return kInvalidArgument;
        Chunk b;
        for (size_t i = 0; i < b.size();) {
            int32 got = 0;
            auto remaining = int32(b.size() - i);
            if (stream->read(b.data() + i, remaining, &got) != kResultOk ||
                got <= 0 || got > remaining) return kResultFalse;
            i += got;
        }
        return kp_load(state, b.data()) ? kResultOk : kResultFalse;
    }
    tresult PLUGIN_API getState(IBStream *stream) override {
        if (!stream) return kInvalidArgument;
        Chunk b;
        if (!kp_save(state, b.data())) return kResultFalse;
        for (size_t i = 0; i < b.size();) {
            int32 sent = 0;
            auto remaining = int32(b.size() - i);
            if (stream->write(b.data() + i, remaining, &sent) != kResultOk ||
                sent <= 0 || sent > remaining) return kResultFalse;
            i += sent;
        }
        return kResultOk;
    }

    /// The first eleven parameters have the same IDs in both formats.
    int32 PLUGIN_API getParameterCount() override { return total; }
    tresult PLUGIN_API getParameterInfo(int32 index, ParameterInfo &info) override {
        if (index < 0 || uint32(index) >= total) return kInvalidArgument;
        ParamID id = uint32(index);
        info = {};
        info.id = id;
        bool mapped = id >= piano::count;
        const char *name = mapped ? mappings[id - piano::count].title : names[id];
        copy(info.title, name);
        copy(info.shortTitle, name);
        if (!discrete(id)) copy(info.units, "%");
        info.stepCount = discrete(id) ? 1 : 0;
        info.defaultNormalizedValue = mapped ? getParamNormalized(id) : kp_default(id);
        info.flags = mapped ? ParameterInfo::kIsHidden | ParameterInfo::kIsReadOnly :
                              ParameterInfo::kCanAutomate;
        if (id == bypass) info.flags |= ParameterInfo::kIsBypass;
        if (id == model || id == voicing) info.flags |= ParameterInfo::kIsList;
        return kResultOk;
    }
    tresult PLUGIN_API getParamStringByValue(ParamID id, ParamValue v, String128 text) override {
        if (!text || id >= total) return kInvalidArgument;
        char buf[64];
        if (!format(id >= piano::count ? uint32(lid) : id, v, buf, sizeof(buf))) return kResultFalse;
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
        return parse(id >= piano::count ? uint32(lid) : id, buf, v) ? kResultTrue : kResultFalse;
    }
    ParamValue PLUGIN_API normalizedParamToPlain(ParamID id, ParamValue v) override {
        return discrete(id) ? std::round(v) : v * 100.;
    }
    ParamValue PLUGIN_API plainParamToNormalized(ParamID id, ParamValue v) override {
        return std::clamp(discrete(id) ? std::round(v) : v / 100., 0., 1.);
    }
    ParamValue PLUGIN_API getParamNormalized(ParamID id) override {
        if (id >= piano::count)
            return id < total && mappings[id - piano::count].controller == kPitchBend ? 0.5 : 0.;
        return kp_get(state, id);
    }
    tresult PLUGIN_API setParamNormalized(ParamID id, ParamValue value) override {
        if (id >= total || !std::isfinite(value)) return kInvalidArgument;
        if (id < piano::count) kp_set(state, id, value);
        return kResultOk;
    }
    tresult PLUGIN_API getMidiControllerAssignment(int32 bus, int16 channel, CtrlNumber cc, ParamID &id) override {
        id = kNoParamId;
        if (bus != 0 || channel < 0 || channel >= 16) return kResultFalse;
        for (uint32 i = 0; i < std::size(mappings); ++i) {
            if (mappings[i].controller == cc) {
                id = piano::count + i;
                return kResultTrue;
            }
        }
        return kResultFalse;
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

    /// Only main-thread gestures talk to the host's component handler.
    void beginGesture(uint32_t id) override { if (handler) handler->beginEdit(id); }
    void edit(uint32_t id, double v) override {
        if (kp_set(state, id, v) && handler) handler->performEdit(id, kp_get(state, id));
    }
    void endGesture(uint32_t id) override { if (handler) handler->endEdit(id); }

private:
    /// Apply a control at the exact sample requested by the host.
    void apply(ParamID id, double v) {
        if (id < piano::count) kp_set(state, id, v);
        else if (engine) kp_controller(engine, state, mappings[id - piano::count].code, float(v));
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
        }
    }
};

/// Merge sorted parameter queues and the event bus with bounded storage.
tresult PLUGIN_API PianoVst::process(ProcessData &block) {
    int32 frames = block.numSamples;
    if (frames < 0 || (!engine && frames) ||
        (frames && canProcessSampleSize(block.symbolicSampleSize) != kResultTrue))
        return kInvalidArgument;
    auto bus = block.numOutputs > 0 ? block.outputs : nullptr;
    if (bus && bus->numChannels != 2 && bus->numChannels != 0) return kInvalidArgument;
    bool write = output && bus && bus->numChannels == 2;
    if (engine) kp_begin(engine, state);

    std::array<Lane, total> lanes{};
    auto changes = block.inputParameterChanges;
    int32 number = changes ? changes->getParameterCount() : 0;
    for (int32 i = 0; i < number; ++i) {
        auto q = changes->getParameterData(i);
        if (!q) continue;
        auto id = q->getParameterId();
        if (id >= total) continue;
        auto &lane = lanes[id];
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
        for (auto &lane : lanes) {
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
        copy(info->version, piano::version);
        copy(info->sdkVersion, kVstVersionString);
        copy(info->subCategories, PlugType::kInstrumentPiano);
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
        auto component = new (std::nothrow) PianoVst;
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
