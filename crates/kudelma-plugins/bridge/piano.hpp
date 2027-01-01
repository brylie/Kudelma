// The format-neutral half of the two Kudelma Pianos adapters.
#pragma once

#include <algorithm>
#include <array>
#include <atomic>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>
#include <string_view>

namespace piano {
using std::uint32_t;
using std::int32_t;
using std::int16_t;
using std::uint16_t;
using std::uint8_t;
using Text = std::string_view;

/// Opaque control state shared only through atomic accessors.
struct Shared;
/// Audio-thread state. A single caller owns this handle during rendering.
struct Engine;
constexpr uint32_t first = 21, keys = 88, stride = 1024;
constexpr int16_t on = 1, off = 0, choke = 2;
enum Param : uint32_t {
    model, voicing, lid, hammer, resonance, room, action, damper, soft, level, bypass, count
};
constexpr std::array<const char *, count> names{
    "Piano", "Voicing", "Lid", "Hammer", "Resonance", "Room", "Action",
    "Sustain", "Soft pedal", "Level", "Bypass"
};
constexpr char brand[] = "Kudelma";
constexpr char product[] = "Kudelma Pianos";
constexpr char version[] = KP_VERSION;
constexpr char site[] = "https://github.com/brylie/Kudelma";
constexpr uint32_t width = 832, height = 462;
using Chunk = std::array<uint8_t, 8 + 8 * count>;

extern "C" {
Shared *kp_new();
void kp_delete(Shared *);
double kp_default(uint32_t);
double kp_get(const Shared *, uint32_t);
bool kp_set(const Shared *, uint32_t, double);
bool kp_save(const Shared *, uint8_t *);
bool kp_load(const Shared *, const uint8_t *);
void kp_audition(const Shared *, uint32_t, float);
void kp_panic(const Shared *);
float kp_held(const Shared *, uint32_t);
float kp_pedal(const Shared *, uint32_t);
Engine *kp_activate(double);
void kp_deactivate(Engine *);
void kp_reset(Engine *, const Shared *);
void kp_begin(Engine *, const Shared *);
void kp_note(Engine *, const Shared *, int16_t, int16_t, int16_t, int32_t, float);
bool kp_alive(const Engine *, uint32_t, int16_t, int32_t);
bool kp_motion(const Engine *);
void kp_controller(Engine *, const Shared *, uint16_t, float);
const float *kp_render(Engine *, const Shared *, uint32_t);
}

/// Copy a short ASCII name into a fixed host string, including UTF-16 buffers.
template<class C, size_t N>
void copy(C (&out)[N], Text text) {
    auto n = std::min(N - 1, text.size());
    std::copy_n(text.begin(), n, out);
    out[n] = 0;
}

/// The two selectable pairs and the bypass switch have one step each.
constexpr bool discrete(uint32_t id) {
    return id == model || id == voicing || id == bypass;
}

/// Name both positions of a switch. Hosts may use the names in menus.
inline const char *choice(uint32_t id, bool second) {
    if (id == model) return second ? "Upright" : "Concert Grand";
    if (id == voicing) return second ? "Deep" : "Warm";
    return second ? "On" : "Off";
}

/// Human-readable decimal percentages independent of the host locale.
inline bool format(uint32_t id, double value, char *out, uint32_t size) {
    if (id >= count || !out || !size || !std::isfinite(value)) return false;
    int n = 0;
    if (discrete(id)) {
        n = std::snprintf(out, size, "%s", choice(id, value >= 0.5));
    } else {
        unsigned v = unsigned(std::round(std::clamp(value, 0., 1.) * 10000000.));
        if (v % 100000 == 0) n = std::snprintf(out, size, "%u%%", v / 100000);
        else {
            char fraction[6];
            std::snprintf(fraction, sizeof(fraction), "%05u", v % 100000);
            for (int i = 4; i > 0 && fraction[i] == '0'; --i) fraction[i] = 0;
            n = std::snprintf(out, size, "%u.%s%%", v / 100000, fraction);
        }
    }
    return n >= 0 && uint32_t(n) < size;
}

/// Parse only a complete number or a choice published by this instrument.
inline bool parse(uint32_t id, Text text, double &out) {
    if (id >= count || text.empty()) return false;
    if (discrete(id)) {
        if (text == choice(id, false) || text == "0") out = 0;
        else if (text == choice(id, true) || text == "1") out = 1;
        else return false;
        return true;
    }
    if (text.ends_with('%')) text.remove_suffix(1);
    bool point = false, number = false;
    double v = 0., place = 1.;
    for (char c : text) {
        if (c == '.' && !point) { point = true; continue; }
        if (c < '0' || c > '9') return false;
        number = true;
        if (point) place *= 0.1;
        v = (point ? v : 10 * v) + (c - '0') * place;
    }
    if (!number || v > 100.) return false;
    out = v / 100.;
    return true;
}

/// Stable main-thread callbacks for the native editor.
struct Surface {
    Shared *const state = kp_new();
    Surface() = default;
    Surface(const Surface &) = delete;
    Surface &operator=(const Surface &) = delete;
    virtual ~Surface() { kp_delete(state); }
    virtual void beginGesture(uint32_t id) = 0;
    virtual void edit(uint32_t id, double value) = 0;
    virtual void endGesture(uint32_t id) = 0;
    virtual void wake() {}
};

/// VST3 hosts deliver keys through IPlugView. CLAP uses the child window.
enum class KeySource { host, window };
enum class Key { next, previous, less, more, minimum, maximum, press };

/// Use the same steps on the native Mac sliders and the portable controls.
inline double keyValue(Key action, Param id, double value, bool fine) {
    switch (action) {
        case Key::minimum: return 0;
        case Key::maximum: return 1;
        case Key::less: return value - (fine ? 0.002 : 0.02);
        case Key::more: return value + (fine ? 0.002 : 0.02);
        case Key::press: return id == damper || id == soft ? double(value == 0.) : kp_default(id);
        default: return value;
    }
}

/// Native editor entry points. The caller keeps its surface alive until close.
void *openView(Surface &, KeySource);
bool keyView(void *view, Key action, bool fine);
void closeView(void *);
bool attachView(void *view, void *parent);
void showView(void *view, bool visible);
#ifdef __linux__
void pollView(void *view);
#endif

/// Stereo instrument with a single contiguous allocation phase per activation.
struct Instrument : Surface {
    Engine *engine = nullptr;
    double rate = 48000.;
    ~Instrument() override { deactivate(); }

    /// The host calls this before handing the instance to its audio thread.
    bool activate(double sampleRate) {
        if (engine || !std::isfinite(sampleRate)) return false;
        engine = kp_activate(sampleRate);
        if (!engine) return false;
        rate = sampleRate;
        return true;
    }

    /// No more blocks can arrive until the next activation.
    void deactivate() {
        if (engine) {
            kp_reset(engine, state);
            kp_deactivate(engine);
            engine = nullptr;
        }
    }

    /// A bass wire can ring for 38 seconds. Leave six 2.14-second room
    /// decays and a margin for the filters to reach numerical silence.
    uint32_t tail() const { return uint32_t(std::ceil(rate * 52.)); }

    /// Advance exactly to the next event. Each chunk has a fixed stereo stride.
    template<class T>
    bool audio(T **dst, uint32_t start, uint32_t end) {
        bool audible = false;
        while (start < end) {
            uint32_t n = std::min(end - start, stride);
            const float *src = kp_render(engine, state, n);
            for (uint32_t ch = 0; ch < 2; ++ch) {
                for (uint32_t i = 0; i < n; ++i) {
                    const float x = src[ch * stride + i];
                    if (dst && dst[ch]) dst[ch][start + i] = T(x);
                    audible |= x != 0.f;
                }
            }
            start += n;
        }
        return audible;
    }
};
} // namespace piano
