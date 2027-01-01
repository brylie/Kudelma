// The Linux and Windows editors share one panel. Only the host UI thread uses it.
#pragma once
#include "piano.hpp"

namespace piano {
/// Entry from a neighbouring control or reactivation of the same editor.
enum class Focus { first, last, current };

/// Each instance owns its pixels, contact and automation gesture.
class Panel {
public:
    explicit Panel(Surface &);
    ~Panel() { release(); }

    void press(int x, int y, bool twice);
    void move(int x, int y, bool fine);
    void release();
    void blur();
    void enter(Focus where);
    bool atBoundary(Key action) const;
    bool key(Key action, bool fine);

    /// Return true when the host needs to present new pixels.
    bool refresh();
    std::array<uint32_t, width * height> pixels{};

private:
    struct Snapshot {
        std::array<double, count> values{};
        std::array<bool, keys> held{};
        std::array<float, 3> pedals{};
        int focus = -1;
        bool operator==(const Snapshot &) const = default;
    };
    Surface &surface;
    Snapshot drawn;
    bool firstPaint = true;
    bool playing = false;
    bool focused = false;
    int touch = -1, focus = -1, lastX = 0, lastY = 0;
    Param drag = count;
    double start = 0;
    void play(int x, int y);
    void change(Param id, double value);
    void click();
    void draw();
};
} // namespace piano
