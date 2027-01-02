/// Host-side storage. The plug-in sees these events only through the CLAP ABI.
struct ClapEvents {
    union Packet {
        clap_event_header_t head;
        clap_event_note_t note;
        clap_event_midi_t midi;
        clap_event_param_value_t param;
        clap_event_transport_t transport;
    };
    std::vector<Packet> packets;
    clap_input_events_t in{
        this,
        [](const clap_input_events_t *list) -> uint32_t {
            return uint32_t(static_cast<ClapEvents *>(list->ctx)->packets.size());
        },
        [](const clap_input_events_t *list, uint32_t index) -> const clap_event_header_t * {
            return &static_cast<ClapEvents *>(list->ctx)->packets.at(index).head;
        }
    };
    void add(Point p, uint32_t origin) {
        Packet b{};
        auto head = [&](uint32_t size, uint16_t type) {
            return clap_event_header_t{size,p.time - origin,CLAP_CORE_EVENT_SPACE_ID,type,0};
        };
        switch (p.kind) {
            case Kind::param:
                b.param = {};
                b.param.header = head(sizeof(b.param),CLAP_EVENT_PARAM_VALUE);
                b.param.param_id = p.data;
                b.param.port_index = b.param.channel = b.param.key = b.param.note_id = -1;
                b.param.value = p.v;
                break;
            case Kind::raw:
            case Kind::cc: {
                b.midi = {};
                b.midi.header = head(sizeof(b.midi), CLAP_EVENT_MIDI);
                if (p.data == 128) {
                    int word = int(p.v);
                    b.midi.data[0] = 0xe0;
                    b.midi.data[1] = word & 127;
                    b.midi.data[2] = word >> 7;
                } else {
                    b.midi.data[0] = p.kind == Kind::raw ? 0x90 : 0xb0;
                    b.midi.data[1] = p.data;
                    b.midi.data[2] = uint8_t(p.v);
                }
                b.midi.data[0] |= uint8_t(p.channel);
                break;
            }
            default:
#ifdef KP_PLAYER
                REQUIRE(p.kind == Kind::strike || p.kind == Kind::lift);
                b.midi = {};
                b.midi.header = head(sizeof(b.midi), CLAP_EVENT_MIDI);
                b.midi.data[0] = uint8_t((p.kind == Kind::strike ? 0x90 : 0x80) | p.channel);
                b.midi.data[1] = uint8_t(p.data);
                b.midi.data[2] = p.kind == Kind::strike ? uint8_t(std::clamp(std::lround(float(p.v)*127.f),1L,127L)) : 0;
#else
                b.note = {};
                b.note.header = head(sizeof(b.note),p.kind == Kind::strike ? CLAP_EVENT_NOTE_ON :
                                     p.kind == Kind::cut ? CLAP_EVENT_NOTE_CHOKE : CLAP_EVENT_NOTE_OFF);
                b.note.channel = p.channel;
                b.note.key = p.data; b.note.note_id = p.id; b.note.velocity = p.v;
#endif
        }
        packets.push_back(b);
    }
};

/// A minimal host with parameter notifications and a Linux UI timer.
struct Clap : Gestures {
    std::vector<int32_t> ended;
    bool full = false;
    static Gestures &get(const clap_host_t *h) { return *static_cast<Gestures *>(h->host_data); }
    clap_host_state_t dirty{[](const clap_host_t *h) { get(h).dirtyCount++; }};
    clap_host_params_t controller{
        [](const clap_host_t *h, clap_param_rescan_flags flags) {
            REQUIRE(flags & CLAP_PARAM_RESCAN_VALUES);
            get(h).rescans++;
        },
        [](const clap_host_t *, clap_id, clap_param_clear_flags) {},
        [](const clap_host_t *h) { get(h).requests++; }
    };
#ifdef __linux__
    bool registered = false, reject = false;
    clap_host_timer_support_t timers{
        [](const clap_host_t *h, uint32_t ms, clap_id *id) {
            auto &x = static_cast<Clap &>(get(h));
            REQUIRE(ms > 0 && !x.registered);
            if (x.reject) return false;
            x.registered = true;
            *id = 19;
            return true;
        },
        [](const clap_host_t *h, clap_id id) {
            auto &x = static_cast<Clap &>(get(h));
            REQUIRE(x.registered && id == 19);
            x.registered = false;
            return true;
        }
    };
    void tick() {
        auto ext = static_cast<const clap_plugin_timer_support_t *>(p->get_extension(p,CLAP_EXT_TIMER_SUPPORT));
        REQUIRE(ext && registered);
        ext->on_timer(p, 19);
    }
#endif
    Resize resize;
    clap_host_gui_t windowHost{
        nullptr,
        [](const clap_host_t *h, uint32_t w, uint32_t hgt) {
            auto &x = static_cast<Clap &>(get(h));
            uint32_t a, b;
            REQUIRE(x.gui->get_size(x.p,&a,&b) && a != w && b != hgt);
            return x.resize.request(w,hgt);
        },
        nullptr, nullptr, nullptr
    };
    clap_host_t host{
        CLAP_VERSION, static_cast<Gestures *>(this), "Kudelma test host", brand, site, kudelma::version,
        [](const clap_host_t *h, const char *type) -> const void * {
#ifdef __linux__
            if (Text(type) == CLAP_EXT_TIMER_SUPPORT) return &static_cast<Clap &>(get(h)).timers;
#endif
            if (Text(type) == CLAP_EXT_STATE) return &static_cast<Clap &>(get(h)).dirty;
            if (Text(type) == CLAP_EXT_GUI) return &static_cast<Clap &>(get(h)).windowHost;
            return Text(type) == CLAP_EXT_PARAMS ? &static_cast<Clap &>(get(h)).controller : nullptr;
        },
        [](const clap_host_t *) {},
        [](const clap_host_t *h) { get(h).requests++; },
        [](const clap_host_t *) {}
    };
    clap_output_events_t out{
        this,
        [](const clap_output_events_t *o, const clap_event_header_t *h) {
            auto &c = *static_cast<Clap *>(o->ctx);
            if (c.full) return false;
            if (h->type == CLAP_EVENT_NOTE_END) {
                c.ended.push_back(reinterpret_cast<const clap_event_note_t *>(h)->note_id);
            } else if (h->type == CLAP_EVENT_PARAM_VALUE) {
                c.actions.emplace_back(reinterpret_cast<const clap_event_param_value_t *>(h)->param_id, 1);
            } else {
                auto p = reinterpret_cast<const clap_event_param_gesture_t *>(h);
                c.actions.emplace_back(p->param_id, h->type == CLAP_EVENT_PARAM_GESTURE_BEGIN ? 0 : 2);
            }
            return true;
        }
    };
    const clap_plugin_entry_t *entry;
    const clap_plugin_t *p;
    const clap_plugin_params_t *params;
    const clap_plugin_gui_t *gui;
    const clap_plugin_state_t *states;
    bool running = false;
    const clap_event_transport_t *clock = nullptr;
    clap_process_status status = CLAP_PROCESS_CONTINUE;

    explicit Clap(void *h, const char *package) {
        entry = static_cast<const clap_plugin_entry_t *>(symbol(h,"clap_entry"));
        REQUIRE(entry && entry->init(package));
        auto f = static_cast<const clap_plugin_factory_t *>(entry->get_factory(CLAP_PLUGIN_FACTORY_ID));
        REQUIRE(f && f->get_plugin_count(f) == 1);
        auto d = f->get_plugin_descriptor(f,0);
        REQUIRE(d && Text(d->name) == product && Text(d->id) == identifier);
        REQUIRE(d->version && Text(d->version) == kudelma::version);
        p = f->create_plugin(f,&host,d->id);
        REQUIRE(p && p->init(p));
        params = static_cast<const clap_plugin_params_t *>(p->get_extension(p,CLAP_EXT_PARAMS));
        gui = static_cast<const clap_plugin_gui_t *>(p->get_extension(p,CLAP_EXT_GUI));
        states = static_cast<const clap_plugin_state_t *>(p->get_extension(p,CLAP_EXT_STATE));
        REQUIRE(params && gui && states && params->count(p) == kudelma::count);
        auto ports = static_cast<const clap_plugin_note_ports_t *>(p->get_extension(p,CLAP_EXT_NOTE_PORTS));
        clap_note_port_info_t input{};
        REQUIRE(ports && ports->count(p,true) == 1 && ports->count(p,false) == 0);
        REQUIRE(ports->get(p,0,true,&input) && input.preferred_dialect == CLAP_NOTE_DIALECT_MIDI);
        REQUIRE(input.supported_dialects == (player ? CLAP_NOTE_DIALECT_MIDI :
                    (CLAP_NOTE_DIALECT_CLAP | CLAP_NOTE_DIALECT_MIDI)));
        for (uint32_t i = 0; i < kudelma::count; ++i) {
            clap_param_info_t info{};
            REQUIRE(params->get_info(p,i,&info));
            REQUIRE(Text(info.name) == names[i] && info.id == i);
            REQUIRE(getValue(i) == info.default_value);
            char text[64];
            double v = -1.;
            REQUIRE(params->value_to_text(p,i,info.default_value,text,sizeof(text)));
            REQUIRE(params->text_to_value(p,i,text,&v) && v == info.default_value);
        }
    }
    ~Clap() {
        if (running) stop();
        p->destroy(p); entry->deinit();
    }
    void activate(double rate) {
        REQUIRE(p->activate(p,rate,1,4096));
        REQUIRE(p->start_processing(p));
        running = true;
    }
    void reset() { p->reset(p); ended.clear(); }
    void stop() { p->stop_processing(p); p->deactivate(p); running = false; }
    void set(uint32_t id, double value) {
        ClapEvents q;
        q.add({0,Kind::param,int(id),value},0);
        params->flush(p,&q.in,&out);
    }
    double getValue(uint32_t id) {
        double v;
        REQUIRE(params->get_value(p,id,&v));
        return v;
    }
    Chunk save() {
        Memory mem;
        clap_ostream_t sink{&mem, [](const clap_ostream_t *o,const void *data,uint64_t n) -> int64_t {
            return static_cast<Memory *>(o->ctx)->transfer(const_cast<void *>(data),n,true);
        }};
        REQUIRE(states->save(p,&sink) && mem.cursor == mem.chunk.size());
        return mem.chunk;
    }
    bool load(Chunk b, size_t limit = SIZE_MAX) {
        Memory mem{b,0,limit};
        clap_istream_t source{&mem, [](const clap_istream_t *i,void *data,uint64_t n) -> int64_t {
            return static_cast<Memory *>(i->ctx)->transfer(data,n,false);
        }};
        return states->load(p,&source);
    }
    template<class T>
    void render(Sound &dest, uint32_t frame, uint32_t frames, Points events, TimeSample *micros = nullptr,
                const clap_event_transport_t *change = nullptr) {
        ClapEvents q;
        if (change) {
            REQUIRE(events.empty());
            ClapEvents::Packet packet{};
            packet.transport = *change;
            q.packets.push_back(packet);
        }
        for (auto p : events) q.add(p,frame);
        Bus<T> bus(frames);
        clap_audio_buffer_t stereo{};
        if constexpr (sizeof(T) == 4) stereo.data32 = bus.channels;
        else stereo.data64 = bus.channels;
        stereo.channel_count = 2;
        clap_process_t process{};
        process.transport = clock;
        process.steady_time = frame;
        process.frames_count = frames;
        process.audio_outputs = &stereo;
        process.audio_outputs_count = 1;
        process.in_events = &q.in;
        process.out_events = &out;
        callback(micros, [&] { status = p->process(p, &process); });
        REQUIRE(status != CLAP_PROCESS_ERROR);
        bus.collect(dest);
    }
    /// Exercise both negotiation before attachment and a live monitor change.
    bool scale(double factor) { return gui->set_scale(p,factor); }
    void expectSize(uint32_t factor) {
        uint32_t w,h;
        REQUIRE(gui->get_size(p,&w,&h) && w == width * factor && h == height * factor);
        REQUIRE(gui->set_size(p,w,h) && !gui->set_size(p,w + 1,h));
        uint32_t a = 1, b = 1;
        REQUIRE(gui->adjust_size(p,&a,&b) && a == w && b == h);
    }
    void open(void *parent, uint32_t factor = 1) {
        clap_window_t window{};
#ifdef __linux__
        window.api = CLAP_WINDOW_API_X11;
        window.x11 = reinterpret_cast<uintptr_t>(parent);
        reject = true;
        REQUIRE(!gui->create(p,window.api,false) && !registered);
        reject = false;
#elif defined(_WIN32)
        window.api = CLAP_WINDOW_API_WIN32;
        window.win32 = parent;
#else
        window.api = CLAP_WINDOW_API_COCOA;
        window.cocoa = parent;
#endif
        const char *api = nullptr;
        bool floating = true;
        REQUIRE(gui->get_preferred_api(p,&api,&floating) && !floating && Text(api) == window.api);
        REQUIRE(!gui->is_api_supported(p,window.api,true));
        REQUIRE(gui->create(p,window.api,false));
        expectSize(1);
        resize = {};
#ifdef __OBJC__
        REQUIRE(factor == 1 && !scale(2));
#else
        REQUIRE(scale(factor) && !scale(1.5) && !resize.calls);
        expectSize(factor);
#endif
        REQUIRE(gui->set_parent(p,&window) && gui->show(p));
    }
    void close() {
        REQUIRE(gui->hide(p));
        gui->destroy(p);
#ifdef __linux__
        REQUIRE(!registered);
#endif
    }
    void flush() {
        ClapEvents q;
        params->flush(p,&q.in,&out);
    }
};
