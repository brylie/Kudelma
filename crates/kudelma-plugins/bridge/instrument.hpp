// The private Rust interface shared by both native instruments and both formats.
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

namespace kudelma {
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
constexpr char brand[] = "Kudelma";
#ifdef KP_PLAYER
constexpr bool player = true;
constexpr char product[] = "Kudelma Patch Player";
constexpr char identifier[] = "org.kudelma.patch-player";
constexpr char description[] = "Play Kudelma patches with MIDI, automation and host sync.";
enum Param : uint32_t { macro1, macro2, macro3, macro4, macro5, macro6, macro7, macro8, level, bypass, count };
#else
constexpr bool player = false;
constexpr char product[] = "Kudelma Pianos";
constexpr char identifier[] = "org.kudelma.pianos";
constexpr char description[] = "A concert grand and an upright with continuous pedals.";
enum Param : uint32_t {
    model, voicing, lid, hammer, resonance, room, action, damper, soft, level, bypass, count
};
#endif
constexpr char version[] = KP_VERSION;
constexpr char site[] = "https://github.com/brylie/Kudelma";
constexpr uint32_t width = 832, height = 462;
using Step = int64_t (*)(void *, uint8_t *, int32_t);

extern "C" {
Shared *kp_new();
void kp_delete(Shared *);
double kp_default(uint32_t);
double kp_get(const Shared *, uint32_t);
bool kp_set(const Shared *, uint32_t, double);
const char *kp_name(uint32_t);
bool kp_stepped(uint32_t);
bool kp_format(uint32_t, double, char *, uint32_t);
bool kp_parse(uint32_t, const char *, double *);
bool kp_stream(const Shared *, bool load, void *, Step);
void kp_audition(const Shared *, uint32_t, float);
void kp_panic(const Shared *);
float kp_held(const Shared *, uint32_t);
float kp_pedal(const Shared *, uint32_t);
Engine *kp_activate(const Shared *, double);
void kp_deactivate(Engine *);
void kp_reset(Engine *, const Shared *);
void kp_begin(Engine *, const Shared *);
void kp_note(Engine *, const Shared *, int16_t, int16_t, int16_t, int32_t, float);
#ifndef KP_PLAYER
bool kp_alive(const Engine *, uint32_t, int16_t, int32_t);
bool kp_motion(const Engine *);
#else
void kp_transport(Engine *, bool, bool, double, double, uint32_t, uint32_t, double);
#endif
void kp_controller(Engine *, const Shared *, uint16_t, float, uint8_t = 0);
const float *kp_render(Engine *, const Shared *, uint32_t);
}

/// Copy a short ASCII name into a fixed host string, including UTF-16 buffers.
template<class C, size_t N>
void copy(C (&out)[N], Text text) {
    auto n = std::min(N - 1, text.size());
    std::copy_n(text.begin(), n, out);
    out[n] = 0;
}

/// Borrow a host operation only until the preset transfer returns.
template<class F>
bool transfer(const Shared *state, bool load, F step) {
    return kp_stream(state, load, &step, [](void *ctx, uint8_t *bytes, int32_t n) -> int64_t {
        return (*static_cast<F *>(ctx))(bytes, n);
    });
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
    virtual void replaced() {}
};

/// VST3 hosts deliver keys through IPlugView. CLAP uses the child window.
enum class KeySource { host, window };
enum class Key : uint32_t { next, previous, less, more, minimum, maximum, press, up, down, cancel };
extern "C" double kp_key_value(Key, uint32_t, double, bool);
extern "C" double kp_drag(double, double, double, bool);

/// Native editor entry points. The caller keeps its surface alive until close.
void *openView(Surface &, KeySource);
bool keyView(void *view, Key action, bool fine);
void closeView(void *);
bool attachView(void *view, void *parent);
void showView(void *view, bool visible);
#if defined(_WIN32) || defined(__linux__)
bool scaleView(void *view, uint32_t scale);
#endif

/// The desktop editor has two native resolutions. AppKit works in points.
struct ViewSize {
    uint32_t factor = 1;
    static bool supports(double scale) { return scale == 1. || scale == 2.; }
    uint32_t cols() const { return width * factor; }
    uint32_t rows() const { return height * factor; }
    bool matches(uint32_t w, uint32_t h) const { return factor && w == cols() && h == rows(); }
};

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
        engine = kp_activate(state, sampleRate);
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

    /// A patch can play forever. A bass wire can ring for 38 seconds. Leave six 2.14-second room
    /// decays and a margin for the filters to reach numerical silence.
    uint32_t tail() const { return player ? UINT32_MAX : uint32_t(std::ceil(rate * 52.)); }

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
} // namespace kudelma
