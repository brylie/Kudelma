// XEmbed on X11 or XWayland. A private connection leaves the host's queue alone.
// The host calls pollView on its main thread. The plug-in starts no event thread.
#include "panel.hpp"
#include <X11/keysym.h>
#include <xcb/xcb.h>
#include <cstdlib>

namespace piano {
namespace {
constexpr uint32_t requestFocus = 3, focusOut = 5, mapped = 1;

struct Window {
    Panel panel;
    xcb_connection_t *connection = nullptr;
    xcb_window_t parent = 0, child = 0;
    xcb_gcontext_t gc = 0;
    xcb_atom_t embed = 0, info = 0;
    bool visible = false;
    uint8_t depth = 0;
    xcb_timestamp_t lastClick = 0;
    int lastX = 0, lastY = 0;

    explicit Window(Surface &s) : panel(s) {}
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
                        XCB_EVENT_MASK_KEY_PRESS | XCB_EVENT_MASK_FOCUS_CHANGE |
                        XCB_EVENT_MASK_STRUCTURE_NOTIFY;
        auto request = xcb_create_window_checked(connection, depth, child, parent,
            0, 0, width, height, 0, XCB_WINDOW_CLASS_INPUT_OUTPUT, XCB_COPY_FROM_PARENT,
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
        if (depth == 32) for (auto &pixel : panel.pixels) pixel |= 0xff000000;
        for (uint32_t y = 0; y < height; y += 32) {
            uint32_t rows = std::min(32u, height-y);
            const auto *pixels = reinterpret_cast<const uint8_t *>(panel.pixels.data() + y*width);
            xcb_put_image(connection, XCB_IMAGE_FORMAT_Z_PIXMAP, child, gc, width, rows, 0, y, 0,
                          depth, rows*width*4, pixels);
        }
        xcb_flush(connection);
    }

    void key(const xcb_key_press_event_t &event) {
        auto mapping = xcb_get_keyboard_mapping(connection, event.detail, 1);
        auto reply = xcb_get_keyboard_mapping_reply(connection, mapping, nullptr);
        if (!reply) return;
        auto symbol = reply->keysyms_per_keycode ? *xcb_get_keyboard_mapping_keysyms(reply) : 0;
        std::free(reply);
        bool fine = event.state & XCB_MOD_MASK_SHIFT;
        switch (symbol) {
            case XK_Tab: panel.key(fine ? Key::previous : Key::next, fine); break;
            case XK_Left: case XK_Down: panel.key(Key::less, fine); break;
            case XK_Right: case XK_Up: panel.key(Key::more, fine); break;
            case XK_Home: panel.key(Key::minimum, fine); break;
            case XK_End: panel.key(Key::maximum, fine); break;
            case XK_space: case XK_Return: panel.key(Key::press, fine); break;
        }
    }

    void press(const xcb_button_press_event_t &e) {
        if (e.detail != 1) return;
        xcb_client_message_event_t request{};
        request.response_type = XCB_CLIENT_MESSAGE;
        request.window = parent;
        request.type = embed;
        request.format = 32;
        request.data.data32[0] = e.time;
        request.data.data32[1] = requestFocus;
        xcb_send_event(connection, 0, parent, XCB_EVENT_MASK_NO_EVENT,
                       reinterpret_cast<const char *>(&request));
        xcb_flush(connection);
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
            } else if (visible) {
                switch (type) {
                    case XCB_EXPOSE: exposed = true; break;
                    case XCB_BUTTON_PRESS: press(*reinterpret_cast<xcb_button_press_event_t *>(event)); break;
                    case XCB_BUTTON_RELEASE:
                        if (reinterpret_cast<xcb_button_release_event_t *>(event)->detail == 1) panel.release();
                        break;
                    case XCB_MOTION_NOTIFY: {
                        auto &e = *reinterpret_cast<xcb_motion_notify_event_t *>(event);
                        panel.move(e.event_x, e.event_y, e.state & XCB_MOD_MASK_SHIFT);
                        break;
                    }
                    case XCB_KEY_PRESS: key(*reinterpret_cast<xcb_key_press_event_t *>(event)); break;
                    case XCB_CLIENT_MESSAGE: {
                        auto &e = *reinterpret_cast<xcb_client_message_event_t *>(event);
                        if (e.type == embed && e.data.data32[1] == focusOut) panel.blur();
                        break;
                    }
                    case XCB_UNMAP_NOTIFY: case XCB_FOCUS_OUT: panel.blur(); break;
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

void *openView(Surface &surface) { return new (std::nothrow) Window(surface); }
bool attachView(void *view, void *parent) {
    return static_cast<Window *>(view)->attach(xcb_window_t(reinterpret_cast<uintptr_t>(parent)));
}
void pollView(void *view) { static_cast<Window *>(view)->poll(); }
void showView(void *view, bool visible) { static_cast<Window *>(view)->show(visible); }
void closeView(void *view) { delete static_cast<Window *>(view); }
} // namespace piano
