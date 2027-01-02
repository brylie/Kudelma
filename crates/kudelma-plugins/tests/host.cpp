// End-to-end tests exercise the exported entry points of both actual bundles.
// The host links no Kudelma rendering code and reads no installed plug-ins.
#ifdef __OBJC__
#import <AppKit/AppKit.h>
#elif defined(__linux__)
#include <clap/ext/timer-support.h>
#include <X11/keysym.h>
#include <xcb/xcb.h>
#else
#include <windows.h>
#endif
#include "instrument.hpp"
#ifdef KP_PLAYER_LSAN
#include <sanitizer/lsan_interface.h>
#endif
#ifndef _WIN32
#include <dlfcn.h>
#endif
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <chrono>
#include <time.h>
#include <vector>
#include <span>
#include <string>
#include <limits>
#include <type_traits>
#include <clap/entry.h>
#include <clap/factory/plugin-factory.h>
#include <clap/ext/gui.h>
#include <clap/ext/note-ports.h>
#include <clap/ext/params.h>
#include <clap/ext/state.h>
#include <clap/ext/tail.h>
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

namespace {
using namespace kudelma;
using namespace Steinberg;
using namespace Steinberg::Vst;
using Stereo = std::array<float,2>;
using Sound = std::vector<Stereo>;

/// The public metadata and preset size are checked independently of the plug-in.
constexpr std::array<const char *, count> names{
#ifdef KP_PLAYER
    "Macro 1", "Macro 2", "Macro 3", "Macro 4", "Macro 5", "Macro 6", "Macro 7", "Macro 8", "Level", "Bypass"
#else
    "Piano", "Voicing", "Lid", "Hammer", "Resonance", "Room", "Action",
    "Sustain", "Soft pedal", "Level", "Bypass"
#endif
};
using Chunk = std::vector<uint8_t>;

/// A failed check is a normal failing tool exit, even with NDEBUG.
void check(bool valid, const char *description, int line) {
    if (!valid) {
        std::fprintf(stderr, "%s host check failed on line %d: %s\n", product, line, description);
        std::exit(1);
    }
}
#define REQUIRE(expr) check(bool(expr), #expr, __LINE__)

enum class Kind { strike, lift, cc, param, cut, raw };
/// One action on the test timeline. Time is an absolute sample index.
struct Point {
    uint32_t time;
    Kind kind;
    int data;
    double v;
    int32_t id = -1;
    int16_t channel = 0;
};
using Score = std::vector<Point>;
using Points = std::span<const Point>;

/// Host buffers with a guard cell on either side of the writable region.
template<class T> struct Bus {
    std::array<T,4098> left, right;
    T *channels[2] = {left.data() + 1, right.data() + 1};
    uint32_t n;
    explicit Bus(uint32_t frames) : n(frames) {
        REQUIRE(n <= 4096);
        for (auto *channel : channels) {
            channel[-1] = channel[n] = T(7);
            std::fill_n(channel, n, std::numeric_limits<T>::quiet_NaN());
        }
    }
    void collect(Sound &out) {
        for (auto *ch : channels) REQUIRE(ch[-1] == T(7) && ch[n] == T(7));
        for (uint32_t i = 0; i < n; ++i) {
            for (auto *ch : channels) {
                REQUIRE(std::isfinite(ch[i]) && std::abs(ch[i]) <= 0.961);
                REQUIRE(std::fpclassify(ch[i]) != FP_SUBNORMAL);
                REQUIRE(ch[i] == double(float(ch[i])));
            }
            out.push_back({float(channels[0][i]),float(channels[1][i])});
        }
    }
};

/// Resolve the exact local bundle without a host scan or installation.
void *library(const char *package, bool vst3) {
    std::filesystem::path file = package;
#if defined(_WIN32)
    if (vst3) file /= std::string("Contents/x86_64-win/") + product + ".vst3";
    auto h = LoadLibraryW(file.c_str());
    if (!h) std::fprintf(stderr, "LoadLibrary failed with error %lu\n", GetLastError());
#else
#ifdef __linux__
    if (vst3) file /= std::string("Contents/x86_64-linux/") + product + ".so";
#else
    (void)vst3;
    file /= std::string("Contents/MacOS/") + product;
#endif
    auto h = dlopen(file.c_str(), RTLD_NOW | RTLD_LOCAL);
    if (!h) std::fprintf(stderr, "%s\n", dlerror());
#endif
    REQUIRE(h);
    return h;
}

void *symbol(void *h, const char *name) {
#ifdef _WIN32
    return reinterpret_cast<void *>(GetProcAddress(static_cast<HMODULE>(h), name));
#else
    return dlsym(h, name);
#endif
}

void unload(void *h) {
#ifdef _WIN32
    REQUIRE(FreeLibrary(static_cast<HMODULE>(h)));
#else
    REQUIRE(dlclose(h) == 0);
#endif
}

/// Read the CPU time of the calling thread only.
uint64_t threadNanos() {
#ifdef _WIN32
    FILETIME created{}, exited{}, kernel{}, user{};
    REQUIRE(GetThreadTimes(GetCurrentThread(), &created, &exited, &kernel, &user));
    auto ticks = [](FILETIME t) { return (uint64_t(t.dwHighDateTime) << 32) + t.dwLowDateTime; };
    return (ticks(kernel) + ticks(user)) * 100;
#elif defined(__linux__)
    timespec t{};
    REQUIRE(clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t) == 0);
    return uint64_t(t.tv_sec) * 1000000000 + t.tv_nsec;
#else
    return clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID);
#endif
}

/// Capture changes initiated by the editor and ask the host to rescan on load.
struct Gestures {
    std::vector<std::pair<uint32_t,int>> actions;
    unsigned rescans = 0, requests = 0, dirtyCount = 0;
    void verify(uint32_t id) {
        REQUIRE(actions.size() == 3);
        for (int i = 0; i < 3; ++i) REQUIRE(actions[i] == std::make_pair(id,i));
        actions.clear();
    }
};

/// Deliberately short stream transfers exercise both adapters' state loops.
struct Memory {
    Chunk chunk{};
    size_t cursor = 0, limit = SIZE_MAX;
    size_t transfer(void *data, size_t n, bool writing) {
        auto end = writing ? limit : std::min(limit,chunk.size());
        if (cursor >= end || !n) return 0;
        size_t piece = std::min({n, end - cursor, size_t(7)});
        if (writing) chunk.resize(cursor + piece);
        if (writing) std::memcpy(chunk.data() + cursor, data, piece);
        else std::memcpy(data, chunk.data() + cursor, piece);
        cursor += piece;
        return piece;
    }
};

/// Record elapsed and thread CPU microseconds outside the plug-in.
struct TimeSample {
    double elapsed;
    double cpu;
};

/// Time just the host call. Event creation and checking the output are outside it.
template<class Callback>
void callback(TimeSample *micros, Callback &&invoke) {
    if (!micros) {
        invoke();
        return;
    }
    using Clock = std::chrono::steady_clock;
    const auto cpu = threadNanos();
    const auto start = Clock::now();
    invoke();
    micros->elapsed = std::chrono::duration<double, std::micro>(Clock::now() - start).count();
    const auto finish = threadNanos();
    REQUIRE(cpu != 0 && finish >= cpu);
    micros->cpu = double(finish - cpu) * 0.001;
}

/// During resize the host can ask for the new size and can also refuse it.
struct Resize {
    bool allow = true;
    unsigned calls = 0;
    bool request(uint32_t w, uint32_t h) {
        REQUIRE((w == width && h == height) || (w == 2 * width && h == 2 * height));
        ++calls;
        return allow;
    }
};

#include "clap.hpp"
#include "vst3.hpp"

/// Render a fixed timeline in arbitrary host blocks. Check every returned cell.
template<class Sample = float, class Instance>
Sound play(Instance &x, const Score &score, uint32_t length, uint32_t block, bool reset = true) {
    if (reset) x.reset();
    Sound out;
    out.reserve(length);
    size_t i = 0;
    for (uint32_t t = 0; t < length; t += block) {
        uint32_t frames = std::min(block,length - t);
        size_t first = i;
        while (i < score.size() && score[i].time < t + frames) ++i;
        x.template render<Sample>(out, t, frames, Points(score).subspan(first, i - first));
    }
    REQUIRE(i == score.size() && out.size() == length);
    return out;
}

/// RMS on both channels, allowing a test to isolate one part of a decay.
double rms(const Sound &s, size_t start, size_t end) {
    double sum = 0.;
    REQUIRE(start < end && end <= s.size());
    for (size_t i = start; i < end; ++i) for (double v : s[i]) sum += v*v;
    return std::sqrt(sum / (2 * (end - start)));
}

#ifndef KP_PLAYER
/// The first 73 frames must remain exactly silent. All events are off the grid.
Score study() {
    using enum Kind;
    return {{73,strike,21,0.82,1},{126,strike,60,0.66,2},{371,strike,72,0.51,3},
        {880,cc,64,76},{980,lift,21,0.,1},{1015,cc,67,103},{1137,strike,60,0.55,4},
        {1314,lift,60,0.,2},{1907,lift,60,0.,4},{2331,cc,67,0},{2690,cc,128,11264},
        {3382,lift,72,0.,3},{4087,cc,128,8192},{4891,cc,64,127},{5900,strike,108,0.73,5},
        {6081,lift,108,0.,5},{14319,cc,64,0},{14888,strike,48,0.87,6},{17947,lift,48,0.,6}};
}

/// Exercise each real stream adapter. Rust checks every truncation and invalid value.
template<class Host>
void presets(Host &x, Chunk before) {
    x.set(model,1.);
    x.set(voicing,1.);
    x.set(damper,0.4321);
    x.set(soft,0.13);
    x.set(level,0.7896);
    auto valid = x.save();
    REQUIRE(valid != before && x.load(before));
    REQUIRE(!x.load(valid,valid.size() - 1) && x.save() == before);
    auto bad = valid;
    bad[4] = 9;
    REQUIRE(!x.load(bad) && x.save() == before);
    REQUIRE(x.load(valid) && x.save() == valid);
    REQUIRE(x.getValue(model) == 1. && x.getValue(damper) == 0.4321);
    REQUIRE(x.load(before));
}

/// Compare every sample, including stereo position and release tails.
void parity(Clap &c,VstHost &v,Chunk initial) {
    auto events = study();
    Sound other;
    for (int type : {0,1}) {
        c.set(model,type); v.set(model,type);
        auto saved = c.save();
        auto a = play(c,events,32000,257);
        REQUIRE(a == play(v,events,32000,59));
        REQUIRE(a == play(c,events,32000,4096));
        REQUIRE(a == play<double>(c,events,32000,117));
        REQUIRE(a == play(v,events,32000,1));
        REQUIRE(rms(a,0,73) == 0 && rms(a,73,125) > 0);
        REQUIRE(std::any_of(a.begin(),a.end(),[](auto p){return p[0] != p[1];}));
        REQUIRE(c.save() == saved && v.save() == saved);
        v.stop(); v.activate(48000.,true);
        REQUIRE(a == play<double>(v,events,32000,2049));
        v.stop(); v.activate(48000.);
        REQUIRE(other.empty() || a != other);
        other = a;
        std::printf("%s: identical stereo, 32/64 bits, 1 to 4096 frames, RMS %.6f\n",
                    type ? "Upright" : "Concert Grand", rms(a,0,a.size()));
    }
    REQUIRE(c.load(initial) && v.load(initial));
}

/// Test continuous controllers against separate physical outcomes.
void performance(Clap &c,VstHost &v,Chunk initial) {
    using enum Kind;
    double levels[3]{};
    int i = 0;
    for (int pedal : {0,64,127}) {
        Score s{{0,strike,52,0.8,62},{1010,cc,64,double(pedal)},{6010,lift,52,0.,62}};
        auto a = play(c,s,50000,101);
        REQUIRE(a == play(v,s,50000,121));
        levels[i++] = rms(a,18800,28800);
    }
    std::printf("Pedal release RMS up %.7f, half %.7f, down %.7f\n",levels[0],levels[1],levels[2]);
    REQUIRE(levels[2] > levels[1] && levels[1] > levels[0]);
    Score s{{0,strike,63,0.8,17},{97,strike,63,0.77,18},{331,lift,63,0.,17},
            {1088,cc,128,5000},{2288,cc,121,0},{8200,cc,123,0},{9901,cc,120,0}};
    auto a = play(c,s,12300,481);
    REQUIRE(a == play(v,s,12300,211));
    REQUIRE(rms(a,1200,8200) > 0.0001 && rms(a,9901,12300) == 0.);
    REQUIRE(std::find(c.ended.begin(),c.ended.end(),17) != c.ended.end());
    REQUIRE(std::find(c.ended.begin(),c.ended.end(),18) != c.ended.end());
    s.erase(s.begin()+2);
    REQUIRE(a == play(c,s,12300,171));
    // The middle pedal holds a key already down. Repeated high controller
    // values must not catch the next note. Releasing it restores normal damping.
    Score catchLow{{0,strike,53,0.72},{200,cc,66,64},{1200,lift,53,0.},
        {1600,strike,60,0.70},{1900,cc,66,127},{2600,lift,60,0.},{19000,cc,66,63}};
    auto caught = play(c,catchLow,30000,187);
    REQUIRE(caught == play(v,catchLow,30000,353));
    Score held{{0,strike,53,0.72},{1600,strike,60,0.70},{2600,lift,60,0.},{19000,lift,53,0.}};
    REQUIRE(caught == play(c,held,30000,113));
    auto rawNotes = play(c,{{2,raw,50,87},{400,raw,50,0}},8000,75);
    REQUIRE(rawNotes == play(v,{{2,strike,50,87.f / 127.f},{400,lift,50,0}},8000,313));
    auto mute = play(c,{{0,strike,63,0.8},{928,param,bypass,1.}},3000,151);
    REQUIRE(rms(mute,0,928) > 0.001 && rms(mute,928,3000) == 0.);
    REQUIRE(c.load(initial));
    auto cutSound = play(c,{{0,strike,47,0.9,10},{1,strike,50,0.9,12},{147,cut,-1,0.}},3000,255);
    REQUIRE(c.ended.size() == 2 && rms(cutSound,0,147) > 0.);
    REQUIRE(c.save() == initial && v.save() == initial);
    // At capacity the host cannot accept even one more note-end. The old
    // and new IDs must both reach it when there is space in the next block.
    c.full = true;
    auto busy = play(c,{{0,strike,60,0.75,27},{230,strike,60,0.61,28},{804,cut,60,0.,28}},900,1024);
    REQUIRE(c.ended.empty() && rms(busy,0,800) > 0.0001);
    c.full = false;
    play(c,{},20,20,false);
    REQUIRE(c.ended == std::vector<int32_t>({27,28}));
    // Compare the VST3 ramp with an explicit CLAP value on each frame.
    Score steps{{0,strike,50,0.66},{500,param,level,0.6}};
    for (int k = 1; k <= 1200; ++k)
        steps.push_back({uint32_t(500+k),param,level,std::lerp(0.6,0.15,k/1200.)});
    auto ramp = play(v,{{0,strike,50,0.66},{500,param,level,0.6},{1700,param,level,0.15}},4000,4096);
    REQUIRE(ramp == play(c,steps,4000,222));
    REQUIRE(c.load(initial) && v.load(initial));
    std::puts("MIDI, pedal, bypass, release tokens, re-strikes and sample ramps passed.");
}

/// Compare raw MIDI wheel events with VST3 automation across a soft repeat.
/// The Rust performance test measures where the fading strings end up.
void bendOverlap(Clap &c, VstHost &v, Chunk initial) {
    using enum Kind;
    Score motion{{0,strike,57,1.,1},{3840,cc,128,12288},{4800,strike,57,.08,2},{5280,cc,128,16383}};
    for (int which : {0, 1}) {
        c.set(model, which);
        c.set(room, 0.);
        REQUIRE(v.load(c.save()));
        auto bent = play(c,motion,13920,169);
        REQUIRE(bent == play(v,motion,13920,89));
        motion[1].v = 8192;
        auto straight = play(c,motion,13920,169);
        REQUIRE(bent != straight && straight == play(v,motion,13920,89));
        motion[1].v = 12288;
    }
    REQUIRE(c.load(initial) && v.load(initial));
}

/// Two instances of a single format must never share strings, pedals or presets.
template<class Instance>
void separate(Instance &a, Instance &b, Chunk initial) {
    b.activate(48000.);
    b.set(model,1.);
    b.set(voicing,1.);
    auto second = b.save();
    REQUIRE(second != initial && a.save() == initial);
    const auto solo = play(a,study(),22000,121);
    const auto duo = play(b,study(),22000,491);
    REQUIRE(solo != duo);
    auto first = play(a,study(),19000,511);
    auto muted = play(b,{},879,113);
    REQUIRE(rms(muted,0,879) == 0.);
    auto tail = play(a,{},3000,789,false);
    first.insert(first.end(),tail.begin(),tail.end());
    REQUIRE(first == solo && a.save() == initial && b.save() == second);
    REQUIRE(duo == play(b,study(),22000,121));
}

/// Stress every key, the room and the output ceiling. Different sample
/// formats and callback lengths must agree all the way to a MIDI stop.
void fullKeyboard(Clap &c,VstHost &v,Chunk initial) {
    using enum Kind;
    Score all{{0,cc,64,127}};
    for (int n = 21; n <= 108; ++n) all.push_back({17,strike,n,1.,n});
    for (int n = 21; n <= 108; ++n) all.push_back({937,lift,n,0.,n});
    all.push_back({1031,cc,128,13511});
    all.push_back({1549,cc,67,101});
    all.push_back({1747,strike,53,0.87,153});
    all.push_back({1843,lift,53,0.,153});
    all.push_back({4003,cc,120,0.});
    for (double rate : {8000.,32000.,44100.,48000.,88200.,96000.,192000.}) {
        c.stop(); v.stop();
        c.activate(rate); v.activate(rate,true);
        for (int which : {0,1}) {
            c.set(model,which);
            for (auto k : {voicing,lid,hammer,room,action,resonance,level}) c.set(k,1.);
            REQUIRE(v.load(c.save()));
            auto sound = play(c,all,4251,237);
            REQUIRE(sound == play<double>(v,all,4251,4096));
            REQUIRE(rms(sound,0,17) == 0. && rms(sound,40,4003) > 0.005);
            REQUIRE(rms(sound,4003,4251) == 0.);
        }
    }
    REQUIRE(c.load(initial) && v.load(initial));
    c.stop(); v.stop(); c.activate(48000.); v.activate(48000.);
    std::puts("88 simultaneous strikes in both models at 8 to 192 kHz passed.");
}

/// A muted fader is not a pause. A host may stop calling process as soon
/// as CLAP says it can sleep, so check every block before lifting the fader.
void hiddenTails(Clap &c, VstHost &v, Chunk initial) {
    using enum Kind;
    for (auto input : {strike, raw}) {
        REQUIRE(c.load(initial));
        c.set(level, 0.);
        REQUIRE(v.load(c.save()));
        c.reset();
        v.reset();
        Score notes{{0,input,48,input == raw ? 96. : 96.f/127.f,input == raw ? -1 : 7}};
        Score reference{{0,strike,48,96.f/127.f,7}};
        Sound a, b;
        constexpr uint32_t liftAt = 96 * 256;
        for (uint32_t t = 0; t < liftAt; t += 256) {
            c.render<float>(a, t, 256, t == 0 ? Points(notes) : Points{});
            v.render<float>(b, t, 256, t == 0 ? Points(reference) : Points{});
            REQUIRE(c.status != CLAP_PROCESS_SLEEP && c.ended.empty());
        }
        REQUIRE(a == b && rms(a,0,liftAt) == 0.);
        c.set(level, .6);
        v.set(level, .6);
        c.render<float>(a, liftAt, 4096, {});
        v.render<float>(b, liftAt, 4096, {});
        REQUIRE(a == b && rms(a,liftAt,a.size()) > .001);
    }

    // Close the room fader and choke the string. Wait for the stereo pickup
    // filters to clear. The hidden return must keep decaying behind the fader.
    REQUIRE(c.load(initial));
    c.set(room, 0.);
    auto dry = play(c, {{0,strike,48,.85,8},{4800,cut,48,0.,8}}, 60000, 256);
    REQUIRE(c.ended == std::vector<int32_t>{8});
    REQUIRE(rms(dry,48000,60000) == 0.);
    REQUIRE(c.status != CLAP_PROCESS_SLEEP);
    c.set(room,1.);
    auto wet = play(c, {}, 4096, 128, false);
    REQUIRE(rms(wet,0,4096) > .000001);
    REQUIRE(c.load(initial) && v.load(initial));
    c.reset();
    v.reset();
    std::puts("CLAP kept the hidden strings and room moving at zero level.");
}

/// The quietest rooms still have a last sample. Follow a full pedal-down
/// release, check the tokens once, then play another note after host sleep.
void finalRelease(Clap &c, VstHost &v, Chunk initial) {
    using enum Kind;
    auto tail = static_cast<const clap_plugin_tail_t *>(c.p->get_extension(c.p, CLAP_EXT_TAIL));
    REQUIRE(tail && tail->get(c.p) == v.processor->getTailSamples());
    const uint32_t length = tail->get(c.p);
    REQUIRE(length >= 48000 && length <= 60 * 48000);
    Score notes{{0,cc,64,127},{12,strike,21,1.,1},{19,strike,60,.85,2},{27,strike,108,.75,3},
                {1921,lift,21,0.,1},{1939,lift,60,0.,2},{1962,lift,108,0.,3}};
    for (int which : {0, 1}) {
        REQUIRE(c.load(initial));
        c.set(model, which);
        c.set(room, 1.);
        c.set(resonance, 1.);
        REQUIRE(v.load(c.save()));
        c.reset();
        v.reset();
        Sound a, b;
        uint32_t last = 0;
        bool slept = false;
        for (uint32_t t = 0; t < length; t += 2048) {
            uint32_t n = std::min(length - t, 2048u);
            a.clear();
            b.clear();
            auto events = t == 0 ? Points(notes) : Points{};
            c.render<float>(a, t, n, events);
            v.render<float>(b, t, n, events);
            REQUIRE(a == b);
            bool quiet = std::all_of(a.begin(), a.end(), [](const auto &f) { return f == Stereo{}; });
            REQUIRE(quiet == v.silent);
            if (!quiet) last = t + n;
            if (slept || c.status == CLAP_PROCESS_SLEEP) {
                REQUIRE(quiet && c.ended.size() == 3);
                slept = true;
            }
        }
        std::printf("%s ends by %.3f s within a %.1f s tail.\n", which ? "Upright" : "Grand",
                    double(last) / 48000., double(length) / 48000.);
        std::sort(c.ended.begin(), c.ended.end());
        REQUIRE(slept && last > 1921 && c.ended == std::vector<int32_t>({1, 2, 3}));
        auto wake = play(c, {{55,strike,60,.6,4}}, 2000, 129, false);
        REQUIRE(c.status != CLAP_PROCESS_SLEEP && rms(wake, 55, 2000) > .0001);
        REQUIRE(wake == play(v, {{55,strike,60,.6,4}}, 2000, 447, false));
    }
    REQUIRE(c.load(initial) && v.load(initial));
    c.reset();
    v.reset();
}

#endif

#ifdef __OBJC__
/// Render the editor in an off-screen window owned by this test process.
void capture(NSView *view, NSString *folder, NSString *stem) {
    auto bitmap = [view bitmapImageRepForCachingDisplayInRect:view.bounds];
    [view cacheDisplayInRect:view.bounds toBitmapImageRep:bitmap];
    NSData *png = [bitmap representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
    NSString *path = [folder stringByAppendingPathComponent:[stem stringByAppendingString:@".png"]];
    REQUIRE(png.length > 20000 && [png writeToFile:path atomically:YES]);
}

/// Run the host's UI loop without bringing any window on screen.
void settle() {
    [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.065]];
}

#ifndef KP_PLAYER
/// Exercise the physical keybed, automation, host changes, and view lifetime.
template<class Host>
void editor(Host &x, NSString *folder, NSString *name, Chunk initial) {
    REQUIRE(x.load(initial));
    x.reset();
    NSWindow *window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,width,height)
                          styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
    window.releasedWhenClosed = NO;
    auto parent = window.contentView;
    x.open((__bridge void *)parent);
    REQUIRE(parent.subviews.count == 1);
    NSView *view = parent.subviews.firstObject;
    REQUIRE(!view.hidden && view.subviews.count >= 15);
    settle();
    capture(view,folder,name);
    NSButton *switcher = nil;
    NSSlider *pedal = nil, *dial = nil;
    for (NSView *child in view.subviews) {
        if ([child isKindOfClass:NSButton.class] && [[(NSButton *)child title] isEqualToString:@"Upright"])
            switcher = (NSButton *)child;
        if ([child isKindOfClass:NSSlider.class] && child.tag == damper) pedal = (NSSlider *)child;
        if ([child isKindOfClass:NSSlider.class] && child.tag == lid) dial = (NSSlider *)child;
    }
    REQUIRE(switcher && pedal && dial);
    [switcher performClick:nil];
    x.flush();
    x.verify(model);
    REQUIRE(x.getValue(model) == 1);
    auto press = [&](NSView *target,NSEventType type,CGFloat px,CGFloat py,
                     NSEventModifierFlags flags = 0,NSInteger clicks = 1) {
        NSPoint pt = [target convertPoint:NSMakePoint(px,py) toView:nil];
        auto event = [NSEvent mouseEventWithType:type location:pt modifierFlags:flags timestamp:0
                          windowNumber:window.windowNumber context:nil eventNumber:1 clickCount:clicks pressure:1.0];
        if (type == NSEventTypeLeftMouseDown) [target mouseDown:event];
        else if (type == NSEventTypeLeftMouseDragged) [target mouseDragged:event];
        else [target mouseUp:event];
    };
    // The modifier changes sensitivity from the current pointer position.
    press(dial,NSEventTypeLeftMouseDown,50,78);
    press(dial,NSEventTypeLeftMouseDragged,50,48);
    x.flush();
    auto coarse = x.getValue(lid);
    REQUIRE(coarse > 0.69 && coarse < 0.72);
    press(dial,NSEventTypeLeftMouseDragged,50,46,NSEventModifierFlagShift);
    x.flush();
    auto fine = x.getValue(lid);
    REQUIRE(fine > coarse && fine - coarse < 0.002);
    press(dial,NSEventTypeLeftMouseUp,50,46);
    x.flush();
    REQUIRE(x.actions.size() == 4 && x.actions[0].second == 0 && x.actions[3].second == 2);
    x.actions.clear();
    press(dial,NSEventTypeLeftMouseDown,50,45,0,2);
    x.flush(); x.verify(lid);
    REQUIRE(x.getValue(lid) == 0.5);
    // Repeated keyboard changes also work between two display updates.
    if constexpr (std::is_same_v<Host, VstHost>) {
        x.keyboard();
    } else {
        auto key = [&](unsigned short code, NSEventModifierFlags flags, bool repeat = false) {
            auto event = [NSEvent keyEventWithType:NSEventTypeKeyDown location:NSZeroPoint
                  modifierFlags:flags timestamp:0 windowNumber:window.windowNumber context:nil
                  characters:@"" charactersIgnoringModifiers:@"" isARepeat:repeat keyCode:code];
            [dial keyDown:event];
            x.flush();
        };
        for (auto mask : {NSEventModifierFlagControl, NSEventModifierFlagOption, NSEventModifierFlagCommand}) {
            key(123,mask); // Left
            key(115,mask); // Home
            REQUIRE(x.actions.empty() && x.getValue(lid) == 0.5);
        }
        for (int i = 0; i < 2; ++i) {
            key(126,0,i != 0); // Up
            x.verify(lid);
        }
    }
    REQUIRE(std::abs(x.getValue(lid) - 0.54) < 0.00001);
    press(dial,NSEventTypeLeftMouseDown,50,45,0,2);
    x.flush(); x.verify(lid);
    REQUIRE([dial.accessibilityValueDescription isEqualToString:@"50%"]);
    REQUIRE([dial accessibilityPerformIncrement]);
    x.flush(); x.verify(lid);
    REQUIRE([dial.accessibilityValueDescription isEqualToString:@"52%"]);
    REQUIRE(std::abs(x.getValue(lid) - 0.52) < 0.00001);
    REQUIRE([dial accessibilityPerformDecrement]);
    x.flush(); x.verify(lid);
    REQUIRE(x.getValue(lid) == 0.5);
    // The label toggles at mouse down. Even a forwarded drag cannot turn it
    // into a track adjustment, and every toggle has one complete gesture.
    for (int dx : {0, 1}) {
        press(pedal,NSEventTypeLeftMouseDown,36,12);
        press(pedal,NSEventTypeLeftMouseDragged,36 + dx,12);
        press(pedal,NSEventTypeLeftMouseUp,36 + dx,12);
        x.flush(); x.verify(damper);
        REQUIRE(x.getValue(damper) == (dx == 0 ? 1. : 0.));
    }
    press(pedal,NSEventTypeLeftMouseDown,NSMidX(pedal.bounds),33);
    press(pedal,NSEventTypeLeftMouseUp,NSMidX(pedal.bounds),33);
    x.flush();
    x.verify(damper);
    REQUIRE(std::abs(x.getValue(damper) - 0.5) < 0.01);
    press(view,NSEventTypeLeftMouseDown,310,399);
    press(view,NSEventTypeLeftMouseUp,310,399);
    auto tap = play(x,{},2304,1152,false);
    REQUIRE(rms(tap,0,2304) > 0.001);
    x.reset();
    press(view,NSEventTypeLeftMouseDown,364,402);
    auto key = play(x,{},3200,511,false);
    REQUIRE(rms(key,0,3200) > 0.001);
    press(view,NSEventTypeLeftMouseUp,364,402);
    Score chord{{0,Kind::strike,41,0.68,10},{2,Kind::strike,60,0.7,12},
                {6,Kind::strike,64,0.55,13},{9,Kind::strike,69,0.62,14},{15,Kind::cc,64,99}};
    play(x,chord,2300,311,false);
    // AppKit can coalesce timers in an off-screen window. Observe an
    // actual MIDI refresh before taking the picture of the held chord.
    NSString *travel = @"78%, saved 50%";
    for (int i = 0; i < 24 && ![pedal.accessibilityValueDescription isEqualToString:travel]; ++i) settle();
    REQUIRE([pedal.accessibilityValueDescription isEqualToString:travel]);
    capture(view,folder,[name stringByAppendingString:@"-upright"]);
    x.close();
    REQUIRE(!parent.subviews.count);
    x.open((__bridge void *)parent);
    REQUIRE(parent.subviews.count == 1);
    auto tail = play(x,{},4096,128,false);
    REQUIRE(rms(tail,0,4000) > 0.0005 && x.getValue(model) == 1.);
    x.close();
    [window close];
    REQUIRE(x.load(initial));
    std::printf("%s editor: gestures, controls, audition and reopen passed.\n",name.UTF8String);
}

/// Recreate the original offline study as native host notes and MIDI pedals.
void studyRender(Clap &c,VstHost &v,NSString *folder,Chunk initial) {
    NSData *bytes = [NSData dataWithContentsOfFile:@"player/dawn2.json"];
    REQUIRE(bytes);
    NSArray *rows = [NSJSONSerialization JSONObjectWithData:bytes options:0 error:nil];
    Score music;
    for (NSArray *row in rows) {
        uint32_t t = uint32_t(std::round([row[0] doubleValue] * 48000.));
        bool control = [row[1] boolValue];
        double value = [row[3] doubleValue];
        if (control) {
            REQUIRE([row[2] intValue] == 1);
            music.push_back({t,Kind::cc,64,std::round(1.27 * value)});
        } else {
            music.push_back({t,value > 0 ? Kind::strike : Kind::lift,[row[2] intValue],value});
        }
    }
    REQUIRE(!music.empty());
    uint32_t length = music.back().time;
    music.pop_back();
    for (int type : {0,1}) {
        REQUIRE(c.load(initial) && v.load(initial));
        c.set(model,type); v.set(model,type);
        auto a = play(c,music,length,311);
        auto b = play(v,music,length,1024);
        REQUIRE(a == b);
        NSString *file = [folder stringByAppendingPathComponent:type ? @"nativeU.f32" : @"nativeG.f32"];
        auto data = [NSData dataWithBytes:a.data() length:a.size()*sizeof(Stereo)];
        REQUIRE([data writeToFile:file atomically:YES]);
        std::printf("First Light %s: %u frames match across formats, RMS %.6f\n",
                    type ? "Upright" : "Concert Grand",length,rms(a,0,length));
    }
}
#endif
#else
#include "native_editor.hpp"
#endif
#ifdef KP_PLAYER
#include "patch_player.hpp"
#endif
} // namespace

#include "timing.hpp"

/// No DAW settings, audio devices or MIDI devices are opened by the test.
int main(int argc, char **argv) {
#ifdef __OBJC__
    @autoreleasepool
#endif
    {
        const bool headless = argc == 5 && Text(argv[4]) == "--headless";
        const bool measure = argc == 5 && Text(argv[4]) == "--timings";
        REQUIRE(argc == 4 || headless || measure);
        std::setvbuf(stdout, nullptr, _IONBF, BUFSIZ);
#ifdef __OBJC__
        if (!headless) {
            [NSApplication.sharedApplication setActivationPolicy:NSApplicationActivationPolicyProhibited];
        }
        NSString *folder = @(argv[3]);
#endif
        auto ch = library(argv[1], false);
        auto vh = library(argv[2], true);
        {
            Clap c(ch,argv[1]); VstHost v(vh,argv[2]);
            auto initial = c.save();
            REQUIRE(initial == v.save());
#ifdef KP_PLAYER
            playerChecks(c,v,initial,ch,vh,argv[1],argv[2]);
#else
            REQUIRE(initial.size() == 8 + 8 * kudelma::count);
            presets(c,initial); presets(v,initial);
            REQUIRE(c.rescans >= 3);
            std::puts("Parameter metadata, short streams, invalid state and recall passed.");
            c.activate(48000.); v.activate(48000.);
            parity(c,v,initial);
            performance(c,v,initial);
            bendOverlap(c,v,initial);
            {
                Clap c2(ch,argv[1]); VstHost v2(vh,argv[2]);
                separate(c,c2,initial);
                separate(v,v2,initial);
            }
            std::puts("Four simultaneous instances kept independent voices and state.");
            fullKeyboard(c,v,initial);
            hiddenTails(c,v,initial);
            finalRelease(c,v,initial);
#endif
            if (!headless) {
#ifdef __OBJC__
                editor(c,folder,@"clap",initial);
                editor(v,folder,@"vst3",initial);
#else
                editor(c, argv[3], "clap", initial);
                editor(v, argv[3], "vst3", initial);
#endif
            }
#if defined(__OBJC__) && !defined(KP_PLAYER)
            studyRender(c,v,folder,initial);
#endif
            if (measure) {
                for (uint32_t frames : {128u, 256u, 512u}) {
                    timings(c, "CLAP", initial, frames);
                    timings(v, "VST3", initial, frames);
                }
            }
        }
#ifdef KP_PLAYER_LSAN
        // Every instance, editor and factory has shut down. Run the normal
        // exit check here, while both libraries still have symbols and the
        // two static TypeId values in ron still have their owning pointers.
        __lsan_do_leak_check();
#endif
        unload(vh);
        unload(ch);
        std::puts("Both bundles passed.");
    }
    return 0;
}
