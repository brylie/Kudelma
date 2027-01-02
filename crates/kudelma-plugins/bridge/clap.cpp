// Kudelma's adapter for the MIT CLAP interface. No wrapper framework.
#include "instrument.hpp"
#include <clap/entry.h>
#include <clap/factory/plugin-factory.h>
#include <clap/plugin-features.h>
#include <clap/ext/audio-ports.h>
#include <clap/ext/note-ports.h>
#include <clap/ext/gui.h>
#include <clap/ext/params.h>
#include <clap/ext/state.h>
#include <clap/ext/tail.h>
#ifdef __linux__
#include <clap/ext/timer-support.h>
#endif

namespace {
using namespace kudelma;
#if defined(__linux__)
constexpr auto windowAPI = CLAP_WINDOW_API_X11;
void *parentHandle(const clap_window_t &w) { return reinterpret_cast<void *>(uintptr_t(w.x11)); }
#elif defined(_WIN32)
constexpr auto windowAPI = CLAP_WINDOW_API_WIN32;
void *parentHandle(const clap_window_t &w) { return w.win32; }
#else
constexpr auto windowAPI = CLAP_WINDOW_API_COCOA;
void *parentHandle(const clap_window_t &w) { return w.cocoa; }
#endif

using Plugin = const clap_plugin_t *;
using In = const clap_input_events_t *;
using Out = const clap_output_events_t *;
using Head = clap_event_header_t;
using Note = clap_event_note_t;
using Value = clap_event_param_value_t;
constexpr const char *features[] = {
    CLAP_PLUGIN_FEATURE_INSTRUMENT, CLAP_PLUGIN_FEATURE_SYNTHESIZER,
    CLAP_PLUGIN_FEATURE_STEREO, nullptr
};
constexpr clap_plugin_descriptor_t descriptor{
    CLAP_VERSION, identifier, product, brand, site, "", "", version,
    description, features
};
constexpr unsigned start = 1, change = 2, finish = 4;
static_assert(std::atomic<unsigned>::is_always_lock_free);

/// A note token remains live past note-off until the strings stop.
struct Token {
    int32_t id = -1;
    int16_t channel = -1;
};

/// One instance with no process-time ownership shared with another instance.
struct ClapInstrument final : Instrument {
    clap_plugin_t api{};
    const clap_host_t *host;
    const clap_host_params_t *parameters = nullptr;
    void *view = nullptr;
    const clap_host_gui_t *hostGui = nullptr;
    ViewSize size, requested{0};
    bool embedded = false;
#ifdef __linux__
    const clap_host_timer_support_t *timers = nullptr;
    clap_id timer = CLAP_INVALID_ID;
#endif
#ifndef KP_PLAYER
    std::array<Token, 128> tokens{};
    // The host can run out of event space on a dense re-strike. Two
    // full MIDI keyboards fit here without allocating on the audio thread.
    std::array<Note, 256> deferred{};
    size_t read = 0, pending = 0;
    uint32_t quiet = 0;
#endif
    std::array<std::atomic<unsigned>, kudelma::count> gestures{};

    explicit ClapInstrument(const clap_host_t *h) : host(h) {}
    ~ClapInstrument() override { destroyEditor(); }

    bool hasEditor() const {
#ifdef __linux__
        return timers && timers->register_timer && timers->unregister_timer;
#else
        return true;
#endif
    }

    bool createEditor() {
        view = openView(*this, KeySource::window);
        if (!view) return false;
#ifdef __linux__
        if (!timers->register_timer(host, 33, &timer)) {
            closeView(view);
            view = nullptr;
            return false;
        }
#endif
        return true;
    }

    void destroyEditor() {
        if (!view) return;
#ifdef __linux__
        timers->unregister_timer(host, timer);
        timer = CLAP_INVALID_ID;
#endif
        closeView(view);
        view = nullptr;
        size = {};
        requested = {0};
        embedded = false;
    }

    /// The host sizes its frame from get_size before set_parent. A later
    /// monitor change needs the host's approval to resize that frame.
    bool setScale(double scale) {
#if defined(_WIN32) || defined(__linux__)
        if (!view || requested.factor || !ViewSize::supports(scale)) return false;
        if (size.factor == scale) return true;
        if (embedded && (!hostGui || !hostGui->request_resize)) return false;
        requested = {uint32_t(scale)};
        // CLAP can accept the request without calling set_size.
        bool ok = !embedded || hostGui->request_resize(host, requested.cols(), requested.rows());
        if (ok && view) {
            ok = scaleView(view, requested.factor);
            if (ok) size = requested;
            else if (embedded) hostGui->request_resize(host, size.cols(), size.rows());
        }
        requested = {0};
        return ok && view;
#else
        (void)scale;
        return false;
#endif
    }

    /// Report the current size while the host considers a change.
    bool dimensions(uint32_t *w, uint32_t *h) const {
        if (!view || !w || !h) return false;
        *w = size.cols();
        *h = size.rows();
        return true;
    }

    /// The host provides its extensions only after creation has returned.
    bool init() {
        if (host->get_extension) {
            hostGui = static_cast<const clap_host_gui_t *>(host->get_extension(host, CLAP_EXT_GUI));
            parameters = static_cast<const clap_host_params_t *>(host->get_extension(host, CLAP_EXT_PARAMS));
#ifdef __linux__
            timers = static_cast<const clap_host_timer_support_t *>(host->get_extension(host, CLAP_EXT_TIMER_SUPPORT));
#endif
        }
        return true;
    }

    /// An inactive host should wake up when the player tries an on-screen key.
    void wake() override { if (host->request_process) host->request_process(host); }

    /// Coalesce rapid pointer movements in a bounded slot for each parameter.
    void post(uint32_t id, unsigned flags) {
        gestures[id].fetch_or(flags, std::memory_order_release);
        if (parameters && parameters->request_flush) parameters->request_flush(host);
        else wake();
    }
    void beginGesture(uint32_t id) override { post(id, start); }
    void edit(uint32_t id, double v) override {
        if (kp_set(state, id, v)) post(id, change);
    }
    void endGesture(uint32_t id) override { post(id, finish); }

    /// Emit gesture events in order. Retain unsent events for a later callback.
    void send(Out out) {
        if (!out || !out->try_push) return;
        for (uint32_t id = 0; id < kudelma::count; ++id) {
            unsigned mask = gestures[id].exchange(0, std::memory_order_acq_rel);
            for (unsigned bit : {start, change, finish}) {
                if (!(mask & bit)) continue;
                bool ok = false;
                if (bit == change) {
                    Value v{};
                    v.header = {sizeof(v), 0, CLAP_CORE_EVENT_SPACE_ID, CLAP_EVENT_PARAM_VALUE, CLAP_EVENT_IS_LIVE};
                    v.param_id = id;
                    v.note_id = v.port_index = v.channel = v.key = -1;
                    v.value = kp_get(state, id);
                    ok = out->try_push(out, &v.header);
                } else {
                    clap_event_param_gesture_t g{};
                    g.header = {sizeof(g), 0, CLAP_CORE_EVENT_SPACE_ID, uint16_t(bit == start ?
                        CLAP_EVENT_PARAM_GESTURE_BEGIN : CLAP_EVENT_PARAM_GESTURE_END), CLAP_EVENT_IS_LIVE};
                    g.param_id = id;
                    ok = out->try_push(out, &g.header);
                }
                if (!ok) {
                    gestures[id].fetch_or(mask, std::memory_order_release);
                    return;
                }
                mask &= ~bit;
            }
        }
    }

    /// Only the piano tracks the lifetime of individual host voices.
    void clearNotes() {
#ifndef KP_PLAYER
        tokens = {};
        read = pending = quiet = 0;
#endif
    }

#ifndef KP_PLAYER
    /// Retry a bounded number of outstanding releases at the next block
    /// boundary. A full host list must never block a new acoustic strike.
    void retry(Out out) {
        while (pending && out && out->try_push) {
            if (!out->try_push(out, &deferred[read].header)) break;
            read = (read + 1) % deferred.size();
            --pending;
        }
    }

    /// Release the host's note token on voice theft, mute or acoustic decay.
    void endNote(uint32_t key, uint32_t time, Out out, bool replace = false) {
        auto &t = tokens[key];
        if (t.channel < 0 || (!replace && kp_alive(engine, key, t.channel, t.id))) return;
        Note done{};
        done.header = {sizeof(done), time, CLAP_CORE_EVENT_SPACE_ID, CLAP_EVENT_NOTE_END, 0};
        done.key = int16_t(key);
        done.channel = t.channel;
        done.note_id = t.id;
        done.port_index = 0;
        if (pending || !out || !out->try_push || !out->try_push(out, &done.header)) {
            if (pending < deferred.size()) {
                done.header.time = 0;
                deferred[(read + pending) % deferred.size()] = done;
                ++pending;
            } else if (!replace) {
                // Keep the live slot until the host makes room.
                return;
            }
        }
        t = {};
    }
#endif

    /// Raw MIDI has a distinct velocity-zero convention from CLAP notes.
    void midi(const uint8_t *d, [[maybe_unused]] uint32_t time, [[maybe_unused]] Out out) {
        auto ch = int16_t(d[0] & 15);
        auto key = int16_t(d[1] & 127);
        float value = float(d[2] & 127) / 127.f;
        switch (d[0] & 0xf0) {
            case 0x80: kp_note(engine, state, off, key, ch, -1, 0.f); break;
            case 0x90:
#ifndef KP_PLAYER
                if (value > 0) endNote(key, time, out, true);
#endif
                kp_note(engine, state, value > 0 ? on : off, key, ch, -1, value);
                break;
            case 0xa0: if (player) kp_controller(engine, state, uint16_t(130 + key), value, uint8_t(ch)); break;
            case 0xb0: kp_controller(engine, state, key, value, uint8_t(ch)); break;
            case 0xd0: if (player) kp_controller(engine, state, 129, float(key) / 127.f, uint8_t(ch)); break;
            case 0xe0: {
                int word = key | (int(d[2] & 127) << 7);
                float bend = (word - 8192) / (word < 8192 ? 8192.f : 8191.f);
                kp_controller(engine, state, 128, 0.5f + 0.5f * bend, uint8_t(ch));
                break;
            }
        }
    }

    /// Only global values are advertised. Ignore polyphonic parameter changes.
    void control(const Head &h) {
        if (h.type != CLAP_EVENT_PARAM_VALUE || h.size < sizeof(Value)) return;
        auto &v = reinterpret_cast<const Value &>(h);
        if (v.note_id < 0 && v.channel < 0 && v.key < 0 && v.port_index < 0)
            kp_set(state, v.param_id, v.value);
    }

#ifdef KP_PLAYER
    /// The block and any in-block transport change describe the next sample.
    void transport(const clap_event_transport_t *t) {
        const auto flags = t ? t->flags : 0;
        const bool tempo = flags & CLAP_TRANSPORT_HAS_TEMPO;
        const bool meter = flags & CLAP_TRANSPORT_HAS_TIME_SIGNATURE;
        kp_transport(engine, t != nullptr, (flags & CLAP_TRANSPORT_IS_PLAYING) != 0,
            tempo ? t->tempo : NAN,
            (flags & CLAP_TRANSPORT_HAS_BEATS_TIMELINE) ? double(t->song_pos_beats) / CLAP_BEATTIME_FACTOR : NAN,
            meter ? t->tsig_num : 0, meter ? t->tsig_denom : 0, tempo ? t->tempo_inc : 0.);
    }

    /// Loading another document changes state even if its dials match.
    void replaced() override {
        if (parameters && parameters->rescan) parameters->rescan(host, CLAP_PARAM_RESCAN_VALUES);
        if (host->get_extension) {
            auto stateHost = static_cast<const clap_host_state_t *>(host->get_extension(host, CLAP_EXT_STATE));
            if (stateHost && stateHost->mark_dirty) stateHost->mark_dirty(host);
        }
    }
#endif

    /// Handle one event between two sample spans.
    void receive(const Head &h, uint32_t time, Out out) {
#ifdef KP_PLAYER
        if (h.type == CLAP_EVENT_TRANSPORT && h.size >= sizeof(clap_event_transport_t)) {
            transport(reinterpret_cast<const clap_event_transport_t *>(&h));
            return;
        }
#endif
        if (h.type == CLAP_EVENT_PARAM_VALUE) { control(h); return; }
        if (h.type == CLAP_EVENT_MIDI && h.size >= sizeof(clap_event_midi_t)) {
            auto &m = reinterpret_cast<const clap_event_midi_t &>(h);
            if (!m.port_index) midi(m.data, time, out);
            return;
        }
#ifndef KP_PLAYER
        if (h.size < sizeof(Note) || h.type > CLAP_EVENT_NOTE_CHOKE) return;
        auto &n = reinterpret_cast<const Note &>(h);
        if (n.channel < -1 || n.channel >= 16 || n.port_index < -1 || n.port_index > 0 ||
            n.key < -1 || n.key > 127 || n.note_id < -1) return;
        if (h.type == CLAP_EVENT_NOTE_ON) {
            if (n.channel < 0 || n.key < 0 || n.port_index < 0 || !std::isfinite(n.velocity)) return;
            endNote(n.key, time, out, true);
            tokens[n.key] = {n.note_id, n.channel};
            kp_note(engine, state, on, n.key, n.channel, n.note_id, float(n.velocity));
        } else {
            kp_note(engine, state, h.type == CLAP_EVENT_NOTE_OFF ? off : choke,
                    n.key, n.channel, n.note_id, 0.f);
        }
#endif
    }

    /// Render to the next ordered event. No allocation, locks or host UI calls.
    clap_process_status process(const clap_process_t &p) {
        if (!engine || !p.audio_outputs_count || !p.audio_outputs) return CLAP_PROCESS_ERROR;
        auto &bus = p.audio_outputs[0];
        if (bus.channel_count != 2 || (!bus.data32 && !bus.data64)) return CLAP_PROCESS_ERROR;
        bus.constant_mask = 0;
        kp_begin(engine, state);
#ifdef KP_PLAYER
        transport(p.transport);
#else
        retry(p.out_events);
#endif
        send(p.out_events);
        uint32_t pos = 0;
        bool audible = false;
        auto advance = [&](uint32_t end) {
            if (end <= pos) return;
            audible |= bus.data32 ? audio(bus.data32, pos, end) : audio(bus.data64, pos, end);
            pos = end;
        };
        auto in = p.in_events;
        uint32_t n = in ? in->size(in) : 0;
        for (uint32_t i = 0; i < n; ++i) {
            auto h = in->get(in, i);
            if (!h || h->space_id != CLAP_CORE_EVENT_SPACE_ID || h->time >= p.frames_count) continue;
            advance(h->time);
            receive(*h, pos, p.out_events);
        }
        advance(p.frames_count);
#ifdef KP_PLAYER
        // A patch may become audible after an arbitrarily long rest.
        return CLAP_PROCESS_CONTINUE;
#else
        if (p.frames_count) {
            for (uint32_t key = 0; key < tokens.size(); ++key)
                endNote(key, p.frames_count - 1, p.out_events);
        }
        // Silent output can hide a sounding note or room behind a fader.
        // Let those tails decay in time, even with no native note tokens.
        if (audible || n || pending || kp_motion(engine)) quiet = 0;
        else quiet = std::min(uint32_t(rate), quiet + p.frames_count);
        return quiet > rate * 0.15 ? CLAP_PROCESS_SLEEP : CLAP_PROCESS_CONTINUE;
#endif
    }
};

/// Resolve the object attached at factory creation.
ClapInstrument &self(Plugin p) { return *static_cast<ClapInstrument *>(p->plugin_data); }

/// One stereo output with either host precision.
const clap_plugin_audio_ports_t audioPorts{
    [](Plugin, bool input) -> uint32_t { return input ? 0 : 1; },
    [](Plugin, uint32_t index, bool input, clap_audio_port_info_t *info) {
        if (index || input || !info) return false;
        *info = {};
        copy(info->name, "Stereo");
        info->flags = CLAP_AUDIO_PORT_IS_MAIN | CLAP_AUDIO_PORT_SUPPORTS_64BITS;
        info->channel_count = 2;
        info->port_type = CLAP_PORT_STEREO;
        info->in_place_pair = CLAP_INVALID_ID;
        return true;
    }
};

/// Prefer raw MIDI so pedal travel passes through on hosts that offer it.
const clap_plugin_note_ports_t notePorts{
    [](Plugin, bool input) -> uint32_t { return input ? 1 : 0; },
    [](Plugin, uint32_t index, bool input, clap_note_port_info_t *info) {
        if (index || !input || !info) return false;
        *info = {};
        copy(info->name, player ? "MIDI input" : "Keyboard and pedals");
        // A patch can mix notes and share tails across the whole graph.
        // It cannot end or choke a single native voice after that mix.
        info->supported_dialects = CLAP_NOTE_DIALECT_MIDI;
        if (!player) info->supported_dialects |= CLAP_NOTE_DIALECT_CLAP;
        info->preferred_dialect = CLAP_NOTE_DIALECT_MIDI;
        return true;
    }
};

/// Parameters and state use the same normalised values.
const clap_plugin_params_t params{
    [](Plugin) -> uint32_t { return kudelma::count; },
    [](Plugin, uint32_t i, clap_param_info_t *info) {
        if (!info || i >= kudelma::count) return false;
        *info = {};
        info->id = i;
        copy(info->name, kp_name(i));
        info->flags = CLAP_PARAM_IS_AUTOMATABLE | CLAP_PARAM_REQUIRES_PROCESS;
        if (kp_stepped(i)) info->flags |= CLAP_PARAM_IS_STEPPED | CLAP_PARAM_IS_ENUM;
        if (i == bypass) info->flags |= CLAP_PARAM_IS_BYPASS;
        info->default_value = kp_default(i);
        info->max_value = 1.;
        return true;
    },
    [](Plugin p, clap_id id, double *value) {
        if (!value || id >= kudelma::count) return false;
        *value = kp_get(self(p).state, id);
        return true;
    },
    [](Plugin, clap_id id, double v, char *out, uint32_t size) { return kp_format(id, v, out, size); },
    [](Plugin, clap_id id, const char *text, double *v) { return kp_parse(id, text, v); },
    [](Plugin p, In in, Out out) {
        auto &x = self(p);
        x.send(out);
        uint32_t n = in ? in->size(in) : 0;
        for (uint32_t i = 0; i < n; ++i) {
            auto h = in->get(in, i);
            if (h && h->space_id == CLAP_CORE_EVENT_SPACE_ID) x.control(*h);
        }
    }
};

/// Streams may return fewer bytes than requested or fail part way through.
const clap_plugin_state_t statePort{
    [](Plugin p, const clap_ostream_t *out) {
        return out && out->write && transfer(self(p).state, false, [out](uint8_t *data, int32_t n) {
            return out->write(out, data, n);
        });
    },
    [](Plugin p, const clap_istream_t *in) {
        auto &x = self(p);
        bool ok = in && in->read && transfer(x.state, true, [in](uint8_t *data, int32_t n) {
            return in->read(in, data, n);
        });
        if (ok && x.parameters && x.parameters->rescan) x.parameters->rescan(x.host, CLAP_PARAM_RESCAN_VALUES);
        return ok;
    }
};

#ifdef __linux__
/// The host calls this on its UI thread. Ignore ticks from a closed editor.
const clap_plugin_timer_support_t timerPort{
    [](Plugin p, clap_id id) {
        auto &x = self(p);
        if (x.view && x.timer == id) pollView(x.view);
    }
};
#endif

/// Embed a fixed-size native view in the host.
const clap_plugin_gui_t gui{
    [](Plugin p, const char *api, bool floating) {
        return self(p).hasEditor() && !floating && api && Text(api) == windowAPI;
    },
    [](Plugin p, const char **api, bool *floating) {
        if (!self(p).hasEditor() || !api || !floating) return false;
        *api = windowAPI;
        *floating = false;
        return true;
    },
    [](Plugin p, const char *api, bool floating) {
        auto &x = self(p);
        if (x.view || !gui.is_api_supported(p, api, floating)) return false;
        return x.createEditor();
    },
    [](Plugin p) { self(p).destroyEditor(); },
    [](Plugin p, double scale) { return self(p).setScale(scale); },
    [](Plugin p, uint32_t *w, uint32_t *h) { return self(p).dimensions(w, h); },
    [](Plugin) { return false; },
    [](Plugin, clap_gui_resize_hints_t *) { return false; },
    [](Plugin p, uint32_t *w, uint32_t *h) { return self(p).dimensions(w, h); },
    [](Plugin p, uint32_t w, uint32_t h) {
        auto &x = self(p);
        return x.view && (x.size.matches(w,h) || x.requested.matches(w,h));
    },
    [](Plugin p, const clap_window_t *parent) {
        auto &x = self(p);
        if (!x.view || x.embedded || !parent || !parent->api || Text(parent->api) != windowAPI)
            return false;
        x.embedded = attachView(x.view, parentHandle(*parent));
        return x.embedded;
    },
    [](Plugin, const clap_window_t *) { return false; },
    [](Plugin, const char *) {},
    [](Plugin p) {
        if (!self(p).view) return false;
        showView(self(p).view, true);
        return true;
    },
    [](Plugin p) {
        if (!self(p).view) return false;
        showView(self(p).view, false);
        return true;
    }
};
const clap_plugin_tail_t tailPort{[](Plugin p) { return self(p).tail(); }};

/// Return only the extensions this instrument actually implements.
const void *extension(Plugin, const char *id) {
    if (!id) return nullptr;
    Text name(id);
    if (name == CLAP_EXT_PARAMS) return &params;
    if (name == CLAP_EXT_STATE) return &statePort;
    if (name == CLAP_EXT_AUDIO_PORTS) return &audioPorts;
    if (name == CLAP_EXT_NOTE_PORTS) return &notePorts;
    if (name == CLAP_EXT_GUI) return &gui;
#ifdef __linux__
    if (name == CLAP_EXT_TIMER_SUPPORT) return &timerPort;
#endif
    if (name == CLAP_EXT_TAIL) return &tailPort;
    return nullptr;
}

/// A single instrument factory with no process-wide mutable data.
const clap_plugin_factory_t factory{
    [](const clap_plugin_factory_t *) -> uint32_t { return 1; },
    [](const clap_plugin_factory_t *, uint32_t i) { return i == 0 ? &descriptor : nullptr; },
    [](const clap_plugin_factory_t *, const clap_host_t *h, const char *id) -> Plugin {
        if (!id || Text(id) != identifier || !h || !clap_version_is_compatible(h->clap_version)) return nullptr;
        auto x = new (std::nothrow) ClapInstrument(h);
        if (!x) return nullptr;
        x->api = {
            &descriptor, x,
            [](Plugin p) { return self(p).init(); },
            [](Plugin p) { delete &self(p); },
            [](Plugin p, double rate, uint32_t min, uint32_t max) {
                auto &unit = self(p);
                unit.clearNotes();
                return min > 0 && max >= min && unit.activate(rate);
            },
            [](Plugin p) { self(p).deactivate(); },
            [](Plugin p) { return self(p).engine != nullptr; },
            [](Plugin) {},
            [](Plugin p) {
                auto &unit = self(p);
                unit.clearNotes();
                if (unit.engine) kp_reset(unit.engine, unit.state);
            },
            [](Plugin p, const clap_process_t *block) -> clap_process_status {
                return block ? self(p).process(*block) : clap_process_status(CLAP_PROCESS_ERROR);
            },
            extension,
            [](Plugin) {}
        };
        return &x->api;
    }
};
} // namespace

/// Only this public data symbol leaves the CLAP bundle.
extern "C" CLAP_EXPORT const clap_plugin_entry_t clap_entry{
    CLAP_VERSION,
    [](const char *) { return true; },
    []() {},
    [](const char *id) -> const void * {
        return id && kudelma::Text(id) == CLAP_PLUGIN_FACTORY_ID ? &factory : nullptr;
    }
};
