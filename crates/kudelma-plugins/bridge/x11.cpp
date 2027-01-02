// XEmbed on X11 or XWayland. A private connection leaves the host's queue alone.
// The host calls pollView on its main thread. The plug-in starts no event thread.
#include "panel.hpp"
#include <X11/keysym.h>
#include <xcb/xcb.h>
#include <cstdlib>

namespace kudelma {
namespace {
// XEmbed 0.5, message types and focus details.
constexpr uint32_t requestFocus = 3, focusIn = 4, focusOut = 5, focusNext = 6, focusPrev = 7;
constexpr uint32_t modalityOn = 10, modalityOff = 11, firstControl = 1, lastControl = 2, mapped = 1;

struct Window {
    Panel panel;
    KeySource keysFrom;
    xcb_connection_t *connection = nullptr;
    xcb_window_t parent = 0, child = 0;
    xcb_gcontext_t gc = 0;
    xcb_atom_t embed = 0, info = 0;
    bool visible = false, modal = false;
    uint8_t depth = 0;
    xcb_timestamp_t lastClick = 0;
    int lastX = 0, lastY = 0;

    Window(Surface &s, KeySource source) : panel(s), keysFrom(source) {}
    ~Window() {
        // Disconnecting destroys only our own X resources, even if the host
        // has already destroyed the parent and its children.
        if (connection) xcb_disconnect(connection);
    }

    xcb_atom_t atom(Text name) {
        auto cookie = xcb_intern_atom(connection, 0, uint16_t(name.size()), name.data());
        auto reply = xcb_intern_atom_reply(connection, cookie, nullptr);
        auto result = reply ? reply->atom : XCB_ATOM_NONE;
        std::free(reply);
        return result;
    }

    bool attach(xcb_window_t host) {
        if (!host || connection) return false;
        connection = xcb_connect(nullptr, nullptr);
        if (!connection || xcb_connection_has_error(connection)) return false;
        parent = host;
        auto geometry = xcb_get_geometry_reply(connection, xcb_get_geometry(connection, parent), nullptr);
        if (!geometry) return false;
        depth = geometry->depth;
        std::free(geometry);
        if (depth != 24 && depth != 32) return false;
        embed = atom("_XEMBED");
        info = atom("_XEMBED_INFO");
        if (!embed || !info) return false;
        child = xcb_generate_id(connection);
        uint32_t mask = XCB_EVENT_MASK_EXPOSURE | XCB_EVENT_MASK_BUTTON_PRESS |
                        XCB_EVENT_MASK_BUTTON_RELEASE | XCB_EVENT_MASK_BUTTON_1_MOTION |
                        XCB_EVENT_MASK_FOCUS_CHANGE | XCB_EVENT_MASK_STRUCTURE_NOTIFY;
        if (keysFrom == KeySource::window) mask |= XCB_EVENT_MASK_KEY_PRESS;
        auto request = xcb_create_window_checked(connection, depth, child, parent,
            0, 0, uint16_t(panel.cols()), uint16_t(panel.rows()), 0,
            XCB_WINDOW_CLASS_INPUT_OUTPUT, XCB_COPY_FROM_PARENT,
            XCB_CW_EVENT_MASK, &mask);
        if (auto error = xcb_request_check(connection, request)) {
            std::free(error);
            child = 0;
            return false;
        }
        gc = xcb_generate_id(connection);
        xcb_create_gc(connection, gc, child, 0, nullptr);
        show(false);
        return true;
    }

    void show(bool onScreen) {
        if (!child) return;
        visible = onScreen;
        const uint32_t data[] = {0, visible ? mapped : 0};
        xcb_change_property(connection, XCB_PROP_MODE_REPLACE, child, info, info, 32, 2, data);
        if (visible) xcb_map_window(connection, child);
        else {
            panel.blur();
            xcb_unmap_window(connection, child);
        }
        xcb_flush(connection);
    }

    /// Keep each transfer below X11's ordinary request size.
    void paint() {
        uint32_t w = panel.cols(), h = panel.rows();
        for (uint32_t y = 0; y < h; y += 32) {
            uint32_t rows = std::min(32u, h - y);
            const auto *pixels = reinterpret_cast<const uint8_t *>(panel.pixels + y * w);
            xcb_put_image(connection, XCB_IMAGE_FORMAT_Z_PIXMAP, child, gc, w, rows, 0, y, 0,
                          depth, rows * w * 4, pixels);
        }
        xcb_flush(connection);
    }

    /// XEmbed wraps locally if the host has no other focusable controls.
    bool dispatch(Key action, bool fine, xcb_timestamp_t time) {
        if (!child || !visible || modal) return false;
        if (panel.atBoundary(action)) {
            bool forward = action == Key::next;
            panel.enter(forward ? Focus::first : Focus::last);
            request(forward ? focusNext : focusPrev, time);
            return true;
        }
        return panel.key(action, fine);
    }

    void key(const xcb_key_press_event_t &event) {
        // Leave shortcuts to the host. Shift is fine adjustment. Caps and Num
        // Lock do not change the meaning of navigation keys.
        constexpr auto shortcuts = XCB_MOD_MASK_CONTROL | XCB_MOD_MASK_1 | XCB_MOD_MASK_3 |
                                   XCB_MOD_MASK_4 | XCB_MOD_MASK_5;
        if (keysFrom != KeySource::window || modal || (event.state & shortcuts)) return;
        auto mapping = xcb_get_keyboard_mapping(connection, event.detail, 1);
        auto reply = xcb_get_keyboard_mapping_reply(connection, mapping, nullptr);
        if (!reply) return;
        auto symbol = reply->keysyms_per_keycode ? *xcb_get_keyboard_mapping_keysyms(reply) : 0;
        std::free(reply);
        bool fine = event.state & XCB_MOD_MASK_SHIFT;
        switch (symbol) {
            case XK_Tab: dispatch(fine ? Key::previous : Key::next, fine, event.time); break;
            case XK_Left: panel.key(Key::less, fine); break;
            case XK_Down: panel.key(Key::down, fine); break;
            case XK_Right: panel.key(Key::more, fine); break;
            case XK_Up: panel.key(Key::up, fine); break;
            case XK_Escape: panel.key(Key::cancel, fine); break;
            case XK_Home: panel.key(Key::minimum, fine); break;
            case XK_End: panel.key(Key::maximum, fine); break;
            case XK_space: case XK_Return: panel.key(Key::press, fine); break;
        }
    }

    void request(uint32_t message, xcb_timestamp_t time) {
        xcb_client_message_event_t request{};
        request.response_type = XCB_CLIENT_MESSAGE;
        request.window = parent;
        request.type = embed;
        request.format = 32;
        request.data.data32[0] = time;
        request.data.data32[1] = message;
        xcb_send_event(connection, 0, parent, XCB_EVENT_MASK_NO_EVENT,
                       reinterpret_cast<const char *>(&request));
        xcb_flush(connection);
    }

    /// A dialog may hide the editor while a key or a dial is still held.
    void message(const xcb_client_message_event_t &e) {
        if (e.type != embed || e.window != child || e.format != 32) return;
        switch (e.data.data32[1]) {
            case focusIn: {
                uint32_t detail = e.data.data32[2];
                panel.enter(detail == firstControl ? Focus::first :
                            detail == lastControl ? Focus::last : Focus::current);
                break;
            }
            case focusOut: panel.blur(); break;
            case modalityOn:
                modal = true;
                lastClick = 0;
                panel.release();
                break;
            case modalityOff: modal = false; break;
        }
    }

    void press(const xcb_button_press_event_t &e) {
        if (modal || e.detail != 1) return;
        request(requestFocus, e.time);
        bool twice = lastClick && e.time - lastClick <= 400 && std::abs(e.event_x - lastX) <= 4
                     && std::abs(e.event_y - lastY) <= 4;
        lastClick = twice ? 0 : e.time;
        lastX = e.event_x;
        lastY = e.event_y;
        panel.press(lastX, lastY, twice);
    }

    void poll() {
        if (!child) return;
        bool exposed = false;
        for (int i = 0; i < 256; ++i) {
            auto event = xcb_poll_for_event(connection);
            if (!event) break;
            uint8_t type = event->response_type & 0x7f;
            if (type == XCB_DESTROY_NOTIFY) {
                panel.blur();
                child = 0;
                visible = false;
            } else if (type == XCB_CLIENT_MESSAGE) {
                message(*reinterpret_cast<xcb_client_message_event_t *>(event));
            } else if (visible) {
                switch (type) {
                    case XCB_EXPOSE: exposed = true; break;
                    case XCB_BUTTON_PRESS: press(*reinterpret_cast<xcb_button_press_event_t *>(event)); break;
                    case XCB_BUTTON_RELEASE:
                        if (reinterpret_cast<xcb_button_release_event_t *>(event)->detail == 1) panel.release();
                        break;
                    case XCB_MOTION_NOTIFY: {
                        auto &e = *reinterpret_cast<xcb_motion_notify_event_t *>(event);
                        if (!modal) panel.move(e.event_x, e.event_y, e.state & XCB_MOD_MASK_SHIFT);
                        break;
                    }
                    case XCB_KEY_PRESS: key(*reinterpret_cast<xcb_key_press_event_t *>(event)); break;
                    case XCB_UNMAP_NOTIFY: panel.blur(); break;
                    case XCB_FOCUS_OUT: {
                        // X11 also notifies the window under the pointer when
                        // focus moves between other windows. A grab is temporary.
                        auto &e = *reinterpret_cast<xcb_focus_out_event_t *>(event);
                        if (e.detail != XCB_NOTIFY_DETAIL_POINTER && e.mode != XCB_NOTIFY_MODE_GRAB &&
                            e.mode != XCB_NOTIFY_MODE_UNGRAB) panel.blur();
                        break;
                    }
                }
            }
            std::free(event);
        }
        if (xcb_connection_has_error(connection)) {
            panel.blur();
            visible = false;
        }
        if (visible && (panel.refresh() || exposed)) paint();
    }
};
} // namespace

void *openView(Surface &surface, KeySource source) { return new (std::nothrow) Window(surface, source); }
bool keyView(void *view, Key action, bool fine) {
    return static_cast<Window *>(view)->dispatch(action, fine, XCB_CURRENT_TIME);
}
bool attachView(void *view, void *parent) {
    return static_cast<Window *>(view)->attach(xcb_window_t(reinterpret_cast<uintptr_t>(parent)));
}
/// Change the child only after the host has accepted the new size.
bool scaleView(void *view, uint32_t scale) {
    auto &win = *static_cast<Window *>(view);
    if (win.child) {
        uint32_t size[] = {width * scale, height * scale};
        auto request = xcb_configure_window_checked(win.connection, win.child,
            XCB_CONFIG_WINDOW_WIDTH | XCB_CONFIG_WINDOW_HEIGHT, size);
        if (auto error = xcb_request_check(win.connection, request)) {
            std::free(error);
            return false;
        }
    }
    win.panel.scale = scale;
    return true;
}
void pollView(void *view) { static_cast<Window *>(view)->poll(); }
void showView(void *view, bool visible) { static_cast<Window *>(view)->show(visible); }
void closeView(void *view) { delete static_cast<Window *>(view); }
} // namespace kudelma
