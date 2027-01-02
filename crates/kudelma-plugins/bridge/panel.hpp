// The native child window owns one Rust controller on the host UI thread.
#pragma once
#include "instrument.hpp"

namespace kudelma {
struct Controller;
enum class Focus : int32_t { first = 1, last = -1, current = 0 };

/// Match the fixed response from src/panel.rs. Host callbacks can synchronously
/// re-enter the editor, so none run during a mutable borrow of the controller.
struct Edit {
    double value;
    uint32_t id;
    bool begin, change, end;
};
struct Response {
    uint32_t length;
    bool wake, handled, replaced;
    Edit edits[count];
};
extern "C" {
Controller *kp_panel_new();
void kp_panel_delete(Controller *);
Response kp_panel_press(Controller *, const Shared *, int32_t, int32_t, bool);
Response kp_panel_move(Controller *, const Shared *, int32_t, int32_t, bool);
Response kp_panel_release(Controller *, const Shared *, bool);
Response kp_panel_key(Controller *, const Shared *, Key, bool);
void kp_panel_enter(Controller *, Focus);
bool kp_panel_boundary(const Controller *, Key);
const uint32_t *kp_panel_pixels(Controller *, const Shared *, int32_t);
}

/// Translate window coordinates and deliver the returned host notifications.
class Panel {
    Surface &surface;
    Controller *const controller = kp_panel_new();

    bool apply(const Response &result) {
        for (uint32_t i = 0; i < result.length; ++i) {
            const auto &e = result.edits[i];
            if (e.begin) surface.beginGesture(e.id);
            if (e.change) surface.edit(e.id, e.value);
            if (e.end) surface.endGesture(e.id);
        }
        if (result.replaced) surface.replaced();
        if (result.wake) surface.wake();
        return result.handled;
    }
    int logical(int x) const { return x / int(scale); }

public:
    explicit Panel(Surface &s) : surface(s) {}
    Panel(const Panel &) = delete;
    Panel &operator=(const Panel &) = delete;
    ~Panel() { release(); kp_panel_delete(controller); }

    uint32_t scale = 1;
    const uint32_t *pixels = nullptr;
    uint32_t cols() const { return width * scale; }
    uint32_t rows() const { return height * scale; }

    void press(int x, int y, bool twice) {
        apply(kp_panel_press(controller, surface.state, logical(x), logical(y), twice));
    }
    void move(int x, int y, bool fine) {
        apply(kp_panel_move(controller, surface.state, logical(x), logical(y), fine));
    }
    void release() { apply(kp_panel_release(controller, surface.state, false)); }
    void blur() { apply(kp_panel_release(controller, surface.state, true)); }
    void enter(Focus where) { kp_panel_enter(controller, where); }
    bool atBoundary(Key action) const { return kp_panel_boundary(controller, action); }
    bool key(Key action, bool fine) { return apply(kp_panel_key(controller, surface.state, action, fine)); }

    /// The controller owns the buffer until replacement or close.
    bool refresh() {
        auto frame = kp_panel_pixels(controller, surface.state, int32_t(scale));
        if (frame) pixels = frame;
        return frame != nullptr;
    }
};
} // namespace kudelma
