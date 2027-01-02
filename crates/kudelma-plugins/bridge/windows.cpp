// Win32 child window. The host owns the parent and pumps its messages.
#include "panel.hpp"
#include <windows.h>
#include <windowsx.h>

extern "C" IMAGE_DOS_HEADER __ImageBase;

namespace kudelma {
namespace {
#if defined(KP_PLAYER)
constexpr wchar_t className[] = L"Kudelma.PatchPlayer.Editor";
constexpr wchar_t windowName[] = L"Kudelma Patch Player";
#else
constexpr wchar_t className[] = L"Kudelma.Pianos.Editor";
constexpr wchar_t windowName[] = L"Kudelma Pianos";
#endif
constexpr UINT_PTR refreshTimer = 1;

/// Keep the window class local to the DLL, even if a host opens both formats.
HINSTANCE module() { return reinterpret_cast<HINSTANCE>(&__ImageBase); }

struct Window {
    Panel panel;
    KeySource keysFrom;
    HWND child = nullptr;
    Window(Surface &s, KeySource source) : panel(s), keysFrom(source) {}

    void paint(HDC dc) {
        uint32_t w = panel.cols(), h = panel.rows();
        BITMAPINFO bitmap{};
        bitmap.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
        bitmap.bmiHeader.biWidth = LONG(w);
        bitmap.bmiHeader.biHeight = -LONG(h);
        bitmap.bmiHeader.biPlanes = 1;
        bitmap.bmiHeader.biBitCount = 32;
        bitmap.bmiHeader.biCompression = BI_RGB;
        panel.refresh();
        SetDIBitsToDevice(dc, 0, 0, w, h, 0, 0, 0, h, panel.pixels,
                          &bitmap, DIB_RGB_COLORS);
    }

    /// Do not claim a host shortcut during dialog routing or key delivery.
    bool acceptsKeys() const {
        return keysFrom == KeySource::window &&
               !((GetKeyState(VK_CONTROL) | GetKeyState(VK_MENU) | GetKeyState(VK_LWIN) |
                  GetKeyState(VK_RWIN)) & 0x8000);
    }

    bool key(WPARAM code, bool shift) {
        switch (code) {
            case VK_TAB: return panel.key(shift ? Key::previous : Key::next, shift);
            case VK_LEFT: return panel.key(Key::less, shift);
            case VK_DOWN: return panel.key(Key::down, shift);
            case VK_RIGHT: return panel.key(Key::more, shift);
            case VK_UP: return panel.key(Key::up, shift);
            case VK_ESCAPE: return panel.key(Key::cancel, shift);
            case VK_HOME: return panel.key(Key::minimum, shift);
            case VK_END: return panel.key(Key::maximum, shift);
            case VK_SPACE: case VK_RETURN: return panel.key(Key::press, shift);
            default: return false;
        }
    }

    static LRESULT CALLBACK handle(HWND hwnd, UINT msg, WPARAM w, LPARAM l) {
        auto *self = reinterpret_cast<Window *>(GetWindowLongPtrW(hwnd, GWLP_USERDATA));
        if (msg == WM_NCCREATE) {
            self = static_cast<Window *>(reinterpret_cast<CREATESTRUCTW *>(l)->lpCreateParams);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(self));
            self->child = hwnd;
        }
        if (!self) return DefWindowProcW(hwnd, msg, w, l);
        auto &panel = self->panel;
        switch (msg) {
            case WM_GETDLGCODE: {
                if (!self->acceptsKeys()) return 0;
                bool back = (GetKeyState(VK_SHIFT) & 0x8000) != 0;
                int flags = DLGC_WANTARROWS;
                if (!panel.atBoundary(back ? Key::previous : Key::next)) flags |= DLGC_WANTTAB;
                if (w == VK_RETURN || (w == VK_ESCAPE && !panel.atBoundary(Key::cancel)))
                    flags |= DLGC_WANTMESSAGE;
                return flags;
            }
            case WM_KEYDOWN:
                if (!self->acceptsKeys() || !self->key(w, (GetKeyState(VK_SHIFT) & 0x8000) != 0))
                    return DefWindowProcW(hwnd, msg, w, l);
                break;
            case WM_LBUTTONDOWN: case WM_LBUTTONDBLCLK:
                SetFocus(hwnd);
                SetCapture(hwnd);
                panel.press(GET_X_LPARAM(l), GET_Y_LPARAM(l), msg == WM_LBUTTONDBLCLK);
                break;
            case WM_MOUSEMOVE:
                if (GetCapture() != hwnd) return 0;
                panel.move(GET_X_LPARAM(l), GET_Y_LPARAM(l), (w & MK_SHIFT) != 0);
                break;
            case WM_LBUTTONUP: case WM_CANCELMODE:
                panel.release();
                if (GetCapture() == hwnd) ReleaseCapture();
                break;
            case WM_CAPTURECHANGED: panel.release(); break;
            case WM_SETFOCUS: panel.enter(Focus::current); break;
            case WM_KILLFOCUS: panel.blur(); break;
            case WM_ERASEBKGND: return 1;
            case WM_PRINTCLIENT: self->paint(reinterpret_cast<HDC>(w)); return 0;
            case WM_PAINT: {
                PAINTSTRUCT paint{};
                HDC dc = BeginPaint(hwnd, &paint);
                self->paint(dc);
                EndPaint(hwnd, &paint);
                return 0;
            }
            case WM_TIMER:
                if (w == refreshTimer && IsWindowVisible(hwnd) && panel.refresh())
                    InvalidateRect(hwnd, nullptr, FALSE);
                return 0;
            case WM_NCDESTROY:
                KillTimer(hwnd, refreshTimer);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                self->child = nullptr;
                panel.blur();
                return DefWindowProcW(hwnd, msg, w, l);
            default: return DefWindowProcW(hwnd, msg, w, l);
        }
        InvalidateRect(hwnd, nullptr, FALSE);
        return 0;
    }
};
} // namespace

void *openView(Surface &surface, KeySource source) { return new (std::nothrow) Window(surface, source); }

bool keyView(void *view, Key action, bool fine) {
    auto *win = static_cast<Window *>(view);
    if (!win->child || !win->panel.key(action, fine)) return false;
    InvalidateRect(win->child, nullptr, FALSE);
    return true;
}

bool attachView(void *view, void *parent) {
    auto *win = static_cast<Window *>(view);
    HWND host = static_cast<HWND>(parent);
    if (win->child || !IsWindow(host)) return false;
    WNDCLASSW cls{};
    cls.hInstance = module();
    cls.lpfnWndProc = Window::handle;
    cls.lpszClassName = className;
    cls.hCursor = LoadCursorW(nullptr, IDC_ARROW);
    cls.style = CS_DBLCLKS;
    if (!RegisterClassW(&cls) && GetLastError() != ERROR_CLASS_ALREADY_EXISTS) return false;
    HWND child = CreateWindowExW(0, className, windowName, WS_CHILD | WS_TABSTOP,
                                 0, 0, int(win->panel.cols()), int(win->panel.rows()), host, nullptr, module(), win);
    if (!child) return false;
    if (SetTimer(child, refreshTimer, 33, nullptr)) return true;
    DestroyWindow(child);
    return false;
}

/// SetWindowPos may send paint messages before it returns.
bool scaleView(void *view, uint32_t scale) {
    auto &win = *static_cast<Window *>(view);
    auto previous = win.panel.scale;
    win.panel.scale = scale;
    if (!win.child) return true;
    if (!SetWindowPos(win.child, nullptr, 0, 0, int(win.panel.cols()), int(win.panel.rows()),
                      SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE)) {
        win.panel.scale = previous;
        return false;
    }
    InvalidateRect(win.child, nullptr, FALSE);
    return true;
}

void showView(void *view, bool visible) {
    auto *win = static_cast<Window *>(view);
    if (!visible) win->panel.blur();
    if (win->child) ShowWindow(win->child, visible ? SW_SHOWNA : SW_HIDE);
}

void closeView(void *view) {
    auto *win = static_cast<Window *>(view);
    if (win->child) DestroyWindow(win->child);
    // Windows keeps the class registered while any other child still uses it.
    UnregisterClassW(className, module());
    delete win;
}
} // namespace kudelma
