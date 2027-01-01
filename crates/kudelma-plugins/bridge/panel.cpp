// Input and painting for the two native child windows. No window toolkit
// or graphics library needs to be loaded into the player's host.
#include "panel.hpp"
#include <string>

namespace piano {
namespace {
#include "assets.hpp"

constexpr int hero = 158, keyTop = 296, keyHeight = 134, edge = 16;
constexpr int pedalStart = 613, pedalTravel = 193;
constexpr int ivory = 0xfff8ea, gold = 0xf0c782, grey = 0xc3cfcc;
constexpr int keyCount = int(keys);
constexpr int lowest = int(first);

/// Draw and hit-test the same rectangles, including the staggered black keys.
struct Rect {
    int x, y, w, h;
    bool has(int px, int py) const {
        return px >= x && px < x + w && py >= y && py < y + h;
    }
};
struct Control {
    Rect box;
    Param id;
    const char *label;
};
enum Button { grand, upright, warm, deep, reset, silence, mute, buttons };
constexpr Control controls[] = {
    {{26,109,78,31}, model, "Grand"}, {{106,109,78,31}, model, "Upright"},
    {{203,109,67,31}, voicing, "Warm"}, {{272,109,67,31}, voicing, "Deep"},
    {{619,17,58,28}, count, "Reset"}, {{681,17,64,28}, count, "Silence"},
    {{749,17,65,28}, bypass, "Bypass"},
    {{12,167,95,112}, lid, nullptr}, {{107,167,95,112}, hammer, nullptr},
    {{202,167,95,112}, resonance, nullptr}, {{297,167,95,112}, room, nullptr},
    {{392,167,95,112}, action, nullptr}, {{487,167,95,112}, level, nullptr},
    {{604,169,211,49}, damper, nullptr}, {{604,226,211,49}, soft, nullptr}
};
constexpr int total = int(std::size(controls));

constexpr bool black(int note) {
    int k = note % 12;
    return k == 1 || k == 3 || k == 6 || k == 8 || k == 10;
}
constexpr auto keyboard = [] {
    std::array<Rect, keys> result{};
    auto left = [](int i) { return edge + (i * (int(width) - edge * 2) + 26) / 52; };
    for (int i = 0, white = 0; i < keyCount; ++i) {
        int n = (lowest + i) % 12, x = left(white);
        if (black(n)) {
            int bias = n == 1 || n == 6 ? -1 : n == 3 || n == 10 ? 1 : 0;
            result[i] = {x - 5 + bias, keyTop, 10, 82};
        } else {
            result[i] = {x, keyTop, left(white + 1) - x, keyHeight};
            ++white;
        }
    }
    return result;
}();

std::string noteName(int n) {
    constexpr const char *notes[] = {"C","C#","D","D#","E","F","F#","G","G#","A","A#","B"};
    return notes[n % 12] + std::to_string(n / 12 - 1);
}
double pedalValue(int x) {
    return std::clamp(double(x - pedalStart) / pedalTravel, 0., 1.);
}
} // namespace

Panel::Panel(Surface &s) : surface(s) {}

/// Each click reports a complete gesture, even when the host is stopped.
void Panel::change(Param id, double value) {
    surface.beginGesture(id);
    surface.edit(id, std::clamp(value, 0., 1.));
    surface.endGesture(id);
}

void Panel::click() {
    switch (focus) {
        case grand: case upright: change(model, focus == upright); break;
        case warm: case deep: change(voicing, focus == deep); break;
        case mute: change(bypass, kp_get(surface.state, bypass) < 0.5); break;
        case silence: kp_panic(surface.state); surface.wake(); break;
        case reset:
            for (int i = buttons; i < total; ++i) {
                Param id = controls[i].id;
                change(id, kp_default(id));
            }
            break;
    }
}

/// A pointer crossing a black key must first lift the previous key.
void Panel::play(int x, int y) {
    int hit = -1;
    if (kp_get(surface.state, bypass) < 0.5) {
        for (int i = 0; i < keyCount; ++i) {
            if (!keyboard[i].has(x, y)) continue;
            hit = i;
            if (black(lowest + i)) break;
        }
    }
    if (touch == hit) return;
    if (touch >= 0) kp_audition(surface.state, lowest + touch, 0);
    touch = hit;
    if (hit >= 0) {
        float velocity = 0.17f + 0.82f * (y - keyTop) / keyboard[hit].h;
        kp_audition(surface.state, lowest + hit, velocity);
    }
    surface.wake();
}

void Panel::press(int x, int y, bool twice) {
    release();
    focused = true;
    for (int i = 0; i < total; ++i) {
        auto [box, id, label] = controls[i];
        if (!box.has(x, y)) continue;
        focus = i;
        if (label) { click(); return; }
        if (twice) { change(id, kp_default(id)); return; }
        lastX = x;
        lastY = y;
        start = kp_get(surface.state, id);
        drag = id;
        surface.beginGesture(drag);
        if (id == damper || id == soft)
            surface.edit(id, y < box.y + 24 ? double(start == 0.) : pedalValue(x));
        return;
    }
    focus = -1;
    playing = y >= keyTop && y < keyTop + keyHeight;
    if (playing) play(x, y);
}

void Panel::move(int x, int y, bool fine) {
    if (playing) play(x, y);
    if (drag == count) return;
    double d = (lastY - y + (x - lastX) * 0.45) / (fine ? 1120. : 145.);
    start = drag == damper || drag == soft ? pedalValue(x) : std::clamp(start + d, 0., 1.);
    lastX = x;
    lastY = y;
    surface.edit(drag, start);
}

void Panel::release() {
    if (playing) play(-1, -1);
    playing = false;
    if (drag != count) {
        Param id = drag;
        drag = count;
        surface.endGesture(id);
    }
}

void Panel::blur() {
    release();
    focused = false;
}

/// Losing window focus hides the ring but keeps the last control for re-entry.
void Panel::enter(Focus where) {
    focused = true;
    if (where == Focus::first) focus = 0;
    if (where == Focus::last) focus = total - 1;
}

/// Let the host continue tabbing outside the instrument at either end.
bool Panel::atBoundary(Key action) const {
    if (!focused || drag != count || playing) return false;
    return (action == Key::previous && focus == 0) || (action == Key::next && focus == total - 1);
}

bool Panel::key(Key k, bool fine) {
    if (drag != count || playing) return false;
    if (k == Key::next || k == Key::previous) {
        if (atBoundary(k)) return false;
        if (!focused || focus < 0) enter(k == Key::next ? Focus::first : Focus::last);
        else focus += k == Key::next ? 1 : -1;
        return true;
    }
    if (!focused || focus < 0) return false;
    if (focus < buttons) {
        if (k != Key::press) return false;
        click();
        return true;
    }
    Param id = controls[focus].id;
    change(id, keyValue(k, id, kp_get(surface.state, id), fine));
    return true;
}

/// Do no drawing on idle ticks. Key pressure only affects the display at zero.
bool Panel::refresh() {
    Snapshot next;
    for (uint32_t i = 0; i < count; ++i) next.values[i] = kp_get(surface.state, i);
    for (uint32_t i = 0; i < keys; ++i) next.held[i] = kp_held(surface.state, first + i) > 0;
    for (uint32_t i = 0; i < next.pedals.size(); ++i) next.pedals[i] = kp_pedal(surface.state, i);
    next.focus = focused ? focus : -1;
    if (!firstPaint && next == drawn) return false;
    firstPaint = false;
    drawn = next;
    draw();
    return true;
}

namespace {
using Color = uint32_t;
enum Font { tiny, small, normal, brandSize, title };
constexpr Color rail = 0x53605d, dark = 0x101719, bronze = 0xa18455;

Color mix(Color a, Color b, double portion) {
    auto u = unsigned(std::clamp(portion, 0., 1.) * 256);
    auto blend = [&](unsigned mask) { return (((a & mask) * (256 - u) + (b & mask) * u) >> 8) & mask; };
    return blend(0xff00ff) | blend(0x00ff00);
}

/// A top-down 32-bit RGB surface shared by Win32 DIB and X11 ZPixmap.
struct Painter {
    Color *pixels;
    void dot(int x, int y, Color color, double alpha = 1.) {
        if (unsigned(x) >= width || unsigned(y) >= height || alpha <= 0.) return;
        Color &pixel = pixels[y * width + x];
        pixel = alpha >= 1. ? color : mix(pixel, color, alpha);
    }

    /// Fill a rounded rectangle with a vertical wash.
    void fill(Rect r, Color a, Color b, int radius = 0, double alpha = 1.) {
        for (int j = 0; j < r.h; ++j) {
            Color c = mix(a, b, double(j) / std::max(1, r.h - 1));
            double dy = radius - std::min(j, r.h - 1 - j) - 0.5;
            for (int i = 0; i < r.w; ++i) {
                double dx = radius - std::min(i, r.w - 1 - i) - 0.5;
                double amount = dx > 0 && dy > 0 ? radius + 0.5 - std::sqrt(dx*dx + dy*dy) : 1.;
                dot(r.x + i, r.y + j, c, alpha * std::clamp(amount, 0., 1.));
            }
        }
    }

    void text(Text label, int x, int baseline, Font font, Color color, bool centre = false) {
        auto glyph = [font](unsigned char c) -> const Glyph & {
            return glyphs[font][(c >= 32 && c < 127 ? c : '?') - 32];
        };
        float pen = float(x);
        if (centre) for (char c : label) pen -= glyph(c).advance / 2;
        for (char c : label) {
            const Glyph &g = glyph(c);
            const auto *mask = ink + g.offset;
            int left = int(std::round(pen)) + g.left;
            for (int j = 0; j < g.h; ++j)
                for (int i = 0; i < g.w; ++i)
                    dot(left + i, baseline - g.top + j, color, *mask++ / 255.);
            pen += g.advance;
        }
    }

    /// The same four bends as the mark in the Mac editor.
    void mark() {
        for (int j = 20; j <= 41; ++j) {
            for (int i = 26; i <= 58; ++i) {
                double d = 10.;
                constexpr int y[] = {29, 36, 25, 33};
                for (int k = 0; k < 4; ++k) {
                    double x = 28 + k * 7;
                    int from = k ? y[k-1] : 33;
                    double dy = j - std::clamp(j, std::min(from,y[k]), std::max(from,y[k]));
                    d = std::min(d, std::hypot(i-x,dy));
                    if ((k % 2 == 0) == (j <= y[k]) || j == y[k])
                        d = std::min(d, std::abs(std::hypot(i-x-3.5,j-y[k])-3.5));
                }
                d = std::min(d, std::hypot(i-56,j-std::clamp(j,29,33)));
                dot(i,j,gold,1.8-d);
            }
        }
    }

    /// The brass rim and pointer use one sweep, from 138 to 402 degrees.
    void dial(int x, int y, double value, bool selected) {
        constexpr double rad = 3.141592653589793 / 180.;
        double angle = (138 + 264 * value) * rad;
        double dx = std::cos(angle), dy = std::sin(angle);
        for (int j = -34; j <= 34; ++j) {
            for (int i = -34; i <= 34; ++i) {
                double r = std::sqrt(i*i + j*j);
                if (r > 33) continue;
                if (r > 29) {
                    double theta = std::atan2(j, i);
                    if (theta < 90 * rad) theta += 360 * rad;
                    if (theta >= 138 * rad && theta <= 402 * rad)
                        dot(x+i, y+j, theta <= angle ? gold : rail, 1.55 - std::abs(r - 31));
                } else {
                    double shine = 0.5 + (i+j) / 74.;
                    dot(x+i, y+j+1, 0x070b0c, 28.5 - r);
                    Color edgeColor = mix(0xffdb9a, 0x594325, shine);
                    dot(x+i, y+j, selected ? ivory : edgeColor, 27.1 - r);
                    dot(x+i, y+j, mix(0x54605f, 0x101314, shine), 25.3 - r);
                    double d = std::clamp(i * dx + j * dy, 14., 22.);
                    dot(x+i, y+j, 0xffdc9d, 1.65 - std::hypot(i - dx*d, j - dy*d));
                }
            }
        }
    }

    void button(Rect r, Text label, bool onNow, bool selected) {
        Color border = selected ? ivory : onNow ? bronze : rail;
        fill(r, border, border, 6);
        Color base = onNow ? 0x39362b : 0x151d1d;
        fill({r.x+1, r.y+1, r.w-2, r.h-2}, base, base, 5);
        text(label, r.x + r.w/2, r.y + r.h/2 + 5, small, onNow ? gold : ivory, true);
    }

    void pedal(int y, double value, double live, Text label, Text percent, bool selected) {
        text(label, pedalStart, y + 17, normal, selected ? gold : ivory);
        text(percent, pedalStart + pedalTravel - 15, y + 17, small, gold, true);
        int start = pedalStart, top = y + 33;
        fill({start,top, pedalTravel,3}, rail, rail, 1);
        int pos = int(std::round(value * pedalTravel));
        fill({start,top,pos,3}, gold, bronze, 1);
        fill({start+pos-6,top-5,12,12}, 0xffda9b, 0xe7b56f, 6);
        if (live > 0) fill({start+int(std::round(live*pedalTravel))-1,top-8,3,19}, ivory, ivory, 1);
    }

    void whiteKey(int n, Rect r, bool held) {
        if (held) r.h -= 3;
        --r.w;
        fill(r, held ? 0x996421 : 0xb9ae95, held ? 0x996421 : 0x958870, 2);
        fill({r.x,r.y,r.w,r.h-4}, held ? 0xebbf75 : 0xe1d8c6, held ? 0xf1ba60 : 0xe5dcc7, 2);
        fill({r.x+1,r.y,r.w-2,r.h-5}, held ? 0xffda8c : 0xfffdf4, held ? 0xf3b568 : 0xf5f0e2, 2);
        if (n % 12 == 0) text(noteName(n), r.x + r.w/2, r.y+r.h-11, tiny, 0x736855, true);
    }

    void blackKey(Rect r, bool held) {
        if (held) r.h -= 2;
        fill({r.x-1,r.y,r.w+3,r.h+3}, 0, 0, 3, 0.24);
        fill(r, 0x070809, 0x050607, 2);
        fill({r.x+1,r.y,r.w-2,r.h-5}, held ? 0x734728 : 0x393d3f, held ? 0xe9b469 : 0x242729, 1);
        if (!held) fill({r.x+2,r.y,r.w-4,r.h-6}, 0x232527, 0x101215, 1);
        fill({r.x+1,r.y+r.h-6,r.w-2,2}, held ? gold : 0x555758, 0x212324);
    }
};
} // namespace

void Panel::draw() {
    Painter p{pixels.data()};
    const auto &v = drawn.values;
    bool shortScale = v[model] >= 0.5;
    static_assert(std::size(grandArt) == hero * width && std::size(uprightArt) == hero * width);
    std::copy_n(shortScale ? uprightArt : grandArt, hero * width, pixels.data());
    p.mark();
    p.text(brand, 65, 37, brandSize, ivory);
    p.text(shortScale ? "Upright Piano" : "Concert Grand", 24, 88, title, ivory);
    bool active[] = {!shortScale, shortScale, v[voicing] < .5, v[voicing] >= .5, false, false, v[bypass] >= .5};
    for (int i = 0; i < buttons; ++i)
        p.button(controls[i].box, controls[i].label, active[i], drawn.focus == i);
    p.fill({0,hero,width,130}, 0x242d2d, 0x171f20);
    p.fill({0,hero,width,1}, bronze, bronze);
    p.fill({592,178,1,92}, rail, rail);
    for (int i = buttons; i < total; ++i) {
        auto &c = controls[i];
        auto id = c.id;
        auto percent = std::to_string(int(std::round(100 * v[id]))) + "%";
        if (id == damper || id == soft) {
            Text label = id == soft && !shortScale ? "Una corda" : names[id];
            p.pedal(c.box.y, v[id], drawn.pedals[id == soft], label, percent, drawn.focus == i);
        } else {
            int x = c.box.x + c.box.w / 2;
            p.dial(x, 208, v[id], drawn.focus == i);
            p.text(percent, x, 248, small, gold, true);
            p.text(names[id], x, 267, normal, ivory, true);
        }
    }
    p.fill({0,288,width,height - 288}, dark, dark);
    p.fill({edge,288,width-2*edge,3}, gold, 0x2f1512);
    p.fill({edge,291,width-2*edge,5}, 0xa12434, 0x520611);
    std::string notes;
    int down = 0;
    for (int i = 0; i < keyCount; ++i) {
        int n = lowest + i;
        if (!black(n)) p.whiteKey(n, keyboard[i], drawn.held[i]);
        if (drawn.held[i] && ++down <= 10) notes += noteName(n) + "   ";
    }
    for (int i = 0; i < keyCount; ++i)
        if (black(lowest+i)) p.blackKey(keyboard[i], drawn.held[i]);
    for (int i = 0; i < 16; ++i)
        p.fill({edge,keyTop+i,width-2*edge,1}, 0, 0, 0, (16-i)/32.);
    if (down > 10) notes = std::to_string(down) + " keys down";
    if (drawn.pedals[2] >= .5) notes = "Sostenuto   " + notes;
    if (v[bypass] >= .5) notes = "Bypassed   /   Press Bypass to play again";
    p.text(notes.empty() ? "Play near the front of a key for a stronger strike" : notes,
           17, 450, small, notes.empty() ? grey : gold);
    p.text("Shift for fine control   /   Double-click to reset", 552, 450, small, grey);
}
} // namespace piano
