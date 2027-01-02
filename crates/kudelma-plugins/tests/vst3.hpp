/// Borrowed test services have a lifetime longer than any process call.
template<class T>
struct Service : T {
    uint32_t refs = 1;
    tresult PLUGIN_API queryInterface(const TUID,void **o) override { *o = nullptr; return kNoInterface; }
    uint32 PLUGIN_API addRef() override { return ++refs; }
    uint32 PLUGIN_API release() override { return --refs; }
};

/// A host state stream that can fail or return a short transfer.
struct Stream : Service<IBStream>, Memory {
    tresult PLUGIN_API read(void *bytes, int32 n, int32 *got) override {
        *got = int32(transfer(bytes,n,false)); return kResultOk;
    }
    tresult PLUGIN_API write(void *bytes, int32 n, int32 *sent) override {
        *sent = int32(transfer(bytes,n,true)); return kResultOk;
    }
    tresult PLUGIN_API seek(int64, int32, int64 *) override { return kNotImplemented; }
    tresult PLUGIN_API tell(int64 *position) override { *position = int64(cursor); return kResultOk; }
};

/// Ordered notes. The controller queues are independent of this stream.
struct Notes : Service<IEventList> {
    std::vector<Event> notes;
    int32 PLUGIN_API getEventCount() override { return int32(notes.size()); }
    tresult PLUGIN_API getEvent(int32 i, Event &e) override { e = notes.at(i); return kResultOk; }
    tresult PLUGIN_API addEvent(Event &e) override { notes.push_back(e); return kResultOk; }
};

/// One VST3 automation lane.
struct PointsQueue final : Service<IParamValueQueue> {
    ParamID id;
    std::vector<std::pair<int32,double>> points;
    ParamID PLUGIN_API getParameterId() override { return id; }
    int32 PLUGIN_API getPointCount() override { return int32(points.size()); }
    tresult PLUGIN_API getPoint(int32 index, int32 &offset, ParamValue &value) override {
        auto [t, v] = points.at(index); offset = t; value = v; return kResultOk;
    }
    tresult PLUGIN_API addPoint(int32 offset, ParamValue value, int32 &i) override {
        i = int32(points.size()); points.emplace_back(offset,value); return kResultOk;
    }
};

/// Host parameter data can arrive in an arbitrary lane order.
struct Changes : Service<IParameterChanges> {
    std::vector<PointsQueue> lanes;
    int32 PLUGIN_API getParameterCount() override { return int32(lanes.size()); }
    IParamValueQueue *PLUGIN_API getParameterData(int32 index) override { return &lanes.at(index); }
    IParamValueQueue *PLUGIN_API addParameterData(const ParamID &id, int32 &index) override {
        for (auto &lane : lanes) if (lane.id == id) return &lane;
        index = int32(lanes.size());
        auto &lane = lanes.emplace_back();
        lane.id = id;
        return &lane;
    }
};

/// A component handler records native automation from the editor.
struct Handler : Service<IComponentHandler>, Gestures {
    tresult PLUGIN_API beginEdit(ParamID id) override { actions.emplace_back(id,0); return kResultOk; }
    tresult PLUGIN_API performEdit(ParamID id, ParamValue) override { actions.emplace_back(id,1); return kResultOk; }
    tresult PLUGIN_API endEdit(ParamID id) override { actions.emplace_back(id,2); return kResultOk; }
    tresult PLUGIN_API restartComponent(int32 flags) override {
        if (flags & kParamValuesChanged) ++rescans;
        return kResultOk;
    }
};

/// The host retains the timer until removal and responds to scale requests.
struct Frame final : IPlugFrame
#ifdef __linux__
    , Linux::IRunLoop
#endif
{
    uint32 refs = 1;
    Resize resize;
#ifdef __linux__
    Linux::ITimerHandler *timer = nullptr;
#endif
    tresult PLUGIN_API queryInterface(const TUID id, void **out) override {
        *out = nullptr;
#ifdef __linux__
        if (!std::memcmp(id,Linux::IRunLoop_iid,sizeof(TUID))) {
            *out = static_cast<Linux::IRunLoop *>(this);
            addRef();
            return kResultOk;
        }
#else
        (void)id;
#endif
        return kNoInterface;
    }
    uint32 PLUGIN_API addRef() override { return ++refs; }
    uint32 PLUGIN_API release() override { return --refs; }
    tresult PLUGIN_API resizeView(IPlugView *caller, ViewRect *size) override {
        ViewRect rect{};
        REQUIRE(caller->getSize(&rect) == kResultOk && size);
        // A host can suppress the onSize call when getSize already reports the target.
        REQUIRE(size->getWidth() != rect.getWidth() && size->getHeight() != rect.getHeight());
        if (!resize.request(size->getWidth(),size->getHeight())) return kResultFalse;
        REQUIRE(caller->onSize(size) == kResultTrue);
        REQUIRE(caller->getSize(&rect) == kResultOk);
        REQUIRE(size->getWidth() == rect.getWidth() && size->getHeight() == rect.getHeight());
        return kResultTrue;
    }
#ifdef __linux__
    tresult PLUGIN_API registerEventHandler(Linux::IEventHandler *,Linux::FileDescriptor) override {
        return kResultFalse;
    }
    tresult PLUGIN_API unregisterEventHandler(Linux::IEventHandler *) override { return kResultFalse; }
    tresult PLUGIN_API registerTimer(Linux::ITimerHandler *t, Linux::TimerInterval ms) override {
        REQUIRE(!timer && t && ms > 0);
        timer = t;
        timer->addRef();
        return kResultOk;
    }
    tresult PLUGIN_API unregisterTimer(Linux::ITimerHandler *t) override {
        REQUIRE(timer && t == timer);
        timer->release();
        timer = nullptr;
        return kResultOk;
    }
#endif
};

/// Load the component and obtain all additional interfaces through FUnknown.
struct VstHost : Handler {
    ProcessContext *clock = nullptr;
    Frame frame;
    Resize &resize = frame.resize;
#ifdef __linux__
    void tick() { REQUIRE(frame.timer); frame.timer->onTimer(); }
#endif
    bool (*leave)();
    IPluginFactory *factory;
    IComponent *component;
    IAudioProcessor *processor;
    IEditController *controller;
    IMidiMapping *midi;
    IPlugView *view = nullptr;
    bool running = false;
    bool silent = false;
    bool high = false;

    template<class T>
    T *query(const TUID iid) {
        void *obj = nullptr;
        REQUIRE(component->queryInterface(iid,&obj) == kResultOk && obj);
        return static_cast<T *>(obj);
    }
    explicit VstHost(void *h, const char *package) {
#if defined(__linux__)
        (void)package;
        auto enter = reinterpret_cast<bool (*)(void *)>(symbol(h,"ModuleEntry"));
        leave = reinterpret_cast<bool (*)()>(symbol(h,"ModuleExit"));
        REQUIRE(enter && leave && enter(h));
#elif defined(_WIN32)
        (void)package;
        auto enter = reinterpret_cast<bool (*)()>(symbol(h,"InitDll"));
        leave = reinterpret_cast<bool (*)()>(symbol(h,"ExitDll"));
        REQUIRE(enter && leave && enter());
#else
        auto enter = reinterpret_cast<bool (*)(CFBundleRef)>(symbol(h,"bundleEntry"));
        leave = reinterpret_cast<bool (*)()>(symbol(h,"bundleExit"));
        NSBundle *bundle = [NSBundle bundleWithPath:@(package)];
        REQUIRE(enter && leave && enter((__bridge CFBundleRef)bundle));
#endif
        auto make = reinterpret_cast<IPluginFactory *(PLUGIN_API *)()>(symbol(h,"GetPluginFactory"));
        REQUIRE(make);
        factory = make();
        PClassInfo cls{};
        REQUIRE(factory && factory->countClasses() == 1 && factory->getClassInfo(0,&cls) == kResultOk);
        REQUIRE(Text(cls.name) == product);
#ifdef KP_PLAYER
        constexpr TUID expected = INLINE_UID(0x81365D2C,0x53A64DA5,0x90D7CA03,0x7A13204F);
#else
        constexpr TUID expected = INLINE_UID(0x50A66A9F,0x4E894F07,0xBCAE178D,0x6F1E7F7A);
#endif
        REQUIRE(!std::memcmp(cls.cid,expected,sizeof(TUID)));
        void *extended = nullptr;
        REQUIRE(factory->queryInterface(IPluginFactory2_iid,&extended) == kResultOk && extended);
        auto factory2 = static_cast<IPluginFactory2 *>(extended);
        PClassInfo2 details{};
        REQUIRE(factory2->getClassInfo2(0,&details) == kResultOk);
        REQUIRE(Text(details.version) == kudelma::version);
        factory2->release();
        void *instance = nullptr;
        REQUIRE(factory->createInstance(cls.cid,IComponent_iid,&instance) == kResultOk && instance);
        component = static_cast<IComponent *>(instance);
        REQUIRE(component->initialize(nullptr) == kResultOk);
        processor = query<IAudioProcessor>(IAudioProcessor_iid);
        controller = query<IEditController>(IEditController_iid);
        midi = query<IMidiMapping>(IMidiMapping_iid);
        REQUIRE(controller->setComponentHandler(this) == kResultOk);
        for (uint32_t i = 0; i < kudelma::count; ++i) {
            ParameterInfo p{};
            REQUIRE(controller->getParameterInfo(i,p) == kResultOk && p.id == i);
            REQUIRE(getValue(i) == p.defaultNormalizedValue);
            String128 text{};
            double v = -1.;
            REQUIRE(controller->getParamStringByValue(i,getValue(i),text) == kResultOk);
            REQUIRE(controller->getParamValueByString(i,text,v) == kResultOk && v == getValue(i));
        }
    }
    ~VstHost() {
        if (view) close();
        if (running) stop();
        controller->setComponentHandler(nullptr);
        REQUIRE(refs == 1);
        midi->release(); controller->release(); processor->release();
        REQUIRE(component->terminate() == kResultOk);
        REQUIRE(component->release() == 0);
        REQUIRE(factory->release() == 0 && leave());
    }
    void activate(double rate, bool wide = false) {
        ProcessSetup setup{kRealtime, wide ? kSample64 : kSample32, 4096, rate};
        REQUIRE(processor->setupProcessing(setup) == kResultOk);
        REQUIRE(component->setActive(true) == kResultOk);
        REQUIRE(processor->setProcessing(true) == kResultOk);
        running = true; high = wide;
    }
    void reset() {
        REQUIRE(processor->setProcessing(false) == kResultOk);
        REQUIRE(processor->setProcessing(true) == kResultOk);
    }
    void stop() {
        REQUIRE(processor->setProcessing(false) == kResultOk);
        REQUIRE(component->setActive(false) == kResultOk);
        running = false;
    }
    void set(uint32_t id, double value) {
        REQUIRE(controller->setParamNormalized(id,value) == kResultOk);
    }
    double getValue(uint32_t id) { return controller->getParamNormalized(id); }
    Chunk save() {
        Stream s;
        REQUIRE(component->getState(&s) == kResultOk && s.cursor == s.chunk.size());
        return s.chunk;
    }
    bool load(Chunk b, size_t limit = SIZE_MAX) {
        Stream s;
        s.chunk = b; s.limit = limit;
        return component->setState(&s) == kResultOk;
    }
    template<class T>
    void render(Sound &dest, uint32_t frame, uint32_t frames, Points events, TimeSample *micros = nullptr) {
        REQUIRE(high == (sizeof(T) == 8));
        Bus<T> bus(frames);
        Notes notes; Changes changes;
        for (auto p : events) {
            int32 offset = p.time - frame;
            if (p.kind == Kind::cc || p.kind == Kind::param) {
                ParamID id = p.data;
                if (p.kind == Kind::cc) {
                    CtrlNumber number = p.data == 128 ? int(kPitchBend) : p.data;
                    REQUIRE(midi->getMidiControllerAssignment(0,p.channel,number,id) == kResultOk);
                    if (p.data == 128) {
                        float bend = (float(p.v) - 8192) / (p.v < 8192 ? 8192.f : 8191.f);
                        p.v = 0.5f + 0.5f * bend;
                    } else p.v = float(p.v) / 127.f;
                }
                int32 i = -1;
                auto lane = changes.addParameterData(id,i);
                REQUIRE(lane->addPoint(offset,p.v,i) == kResultOk);
            } else {
                Event e{};
                e.sampleOffset = offset;
                if (p.kind == Kind::strike) {
                    e.type = Event::kNoteOnEvent;
                    e.noteOn.channel = p.channel; e.noteOn.pitch = p.data; e.noteOn.velocity = float(p.v); e.noteOn.noteId = p.id;
                } else {
                    REQUIRE(p.kind == Kind::lift);
                    e.type = Event::kNoteOffEvent;
                    e.noteOff.channel = p.channel; e.noteOff.pitch = p.data; e.noteOff.noteId = p.id;
                }
                REQUIRE(notes.addEvent(e) == kResultOk);
            }
        }
        AudioBusBuffers stereo{};
        if constexpr (sizeof(T) == 4) stereo.channelBuffers32 = bus.channels;
        else stereo.channelBuffers64 = bus.channels;
        stereo.numChannels = 2;
        ProcessData block{};
        block.processContext = clock;
        block.numOutputs = 1;
        block.numSamples = int32(frames);
        block.symbolicSampleSize = high ? kSample64 : kSample32;
        block.outputs = &stereo;
        block.inputEvents = &notes;
        block.inputParameterChanges = &changes;
        callback(micros, [&] { REQUIRE(processor->process(block) == kResultOk); });
        silent = (stereo.silenceFlags & 3) == 3;
        bus.collect(dest);
    }
#ifndef KP_PLAYER
    /// Drive the focused Lid through the public host callbacks, including repeats.
    void keyboard() {
        REQUIRE(view->onKeyDown(0, KEY_UP, kCommandKey) == kResultFalse);
        REQUIRE(view->onKeyUp(0, KEY_UP, 0) == kResultFalse);
        REQUIRE(view->onKeyDown('x', 0, 0) == kResultFalse && actions.empty());
        REQUIRE(view->onKeyDown(0, KEY_TAB, 0) == kResultTrue);
        REQUIRE(view->onKeyUp(0, KEY_TAB, 0) == kResultTrue);
        REQUIRE(view->onKeyDown('\t', 0, kShiftKey) == kResultTrue);
        REQUIRE(view->onKeyUp('\t', 0, 0) == kResultTrue);
        double before = getValue(lid);
        REQUIRE(view->onKeyDown(0, KEY_DOWN, kShiftKey) == kResultTrue);
        REQUIRE(view->onKeyUp(0, KEY_DOWN, 0) == kResultTrue);
        verify(lid);
        REQUIRE(std::abs(getValue(lid) - (before - 0.002)) < 0.00001);
        REQUIRE(view->onKeyDown(' ', 0, 0) == kResultTrue);
        REQUIRE(view->onKeyUp(' ', 0, 0) == kResultTrue);
        verify(lid);
        REQUIRE(getValue(lid) == 0.5);
        for (int i = 0; i < 2; ++i) {
            REQUIRE(view->onKeyDown(0, KEY_UP, 0) == kResultTrue);
            verify(lid);
        }
        REQUIRE(view->onKeyUp(0, KEY_UP, 0) == kResultTrue);
        REQUIRE(view->onKeyUp(0, KEY_UP, 0) == kResultFalse && actions.empty());
        REQUIRE(std::abs(getValue(lid) - 0.54) < 0.00001);
    }
#endif

#ifndef __OBJC__
    /// Ask for the scale interface through the binary's public virtual table.
    bool scale(double factor) {
        void *out = nullptr;
        REQUIRE(view->queryInterface(IPlugViewContentScaleSupport_iid,&out) == kResultOk && out);
        auto content = static_cast<IPlugViewContentScaleSupport *>(out);
        auto result = content->setContentScaleFactor(float(factor));
        content->release();
        return result == kResultTrue;
    }
#endif
    void expectSize(uint32_t factor) {
        ViewRect rect{};
        REQUIRE(view->getSize(&rect) == kResultOk && rect.getWidth() == int32(width * factor) &&
                rect.getHeight() == int32(height * factor));
        REQUIRE(view->onSize(&rect) == kResultTrue);
        ++rect.right;
        REQUIRE(view->onSize(&rect) == kResultFalse);
    }
    void open(void *parent, uint32_t factor = 1) {
        view = controller->createView(ViewType::kEditor);
        REQUIRE(view);
        REQUIRE(view->onKeyDown(0, KEY_TAB, 0) == kResultFalse);
        expectSize(1);
        resize = {};
#ifdef __OBJC__
        REQUIRE(factor == 1);
#else
        REQUIRE(scale(factor) && !scale(1.5));
        expectSize(factor);
#endif
#if defined(__linux__)
        auto type = kPlatformTypeX11EmbedWindowID;
        REQUIRE(view->attached(parent,type) == kResultFalse);
#elif defined(_WIN32)
        auto type = kPlatformTypeHWND;
#else
        auto type = kPlatformTypeNSView;
#endif
        REQUIRE(view->setFrame(&frame) == kResultOk && !resize.calls);
        REQUIRE(view->isPlatformTypeSupported(type) == kResultTrue);
        REQUIRE(view->attached(parent,type) == kResultOk);
    }
    void close() {
        REQUIRE(view->removed() == kResultOk);
        REQUIRE(view->onKeyDown(0, KEY_TAB, 0) == kResultFalse);
        REQUIRE(view->setFrame(nullptr) == kResultOk && view->release() == 0);
        REQUIRE(frame.refs == 1);
#ifdef __linux__
        REQUIRE(!frame.timer);
#endif
        view = nullptr;
    }
    void flush() {}
};
