// Win32 child window. The host owns the parent and pumps its messages.
#include "panel.hpp"
#include <windows.h>
#include <windowsx.h>

extern "C" IMAGE_DOS_HEADER __ImageBase;

namespace piano {
namespace {
constexpr wchar_t className[] = L"Kudelma.Pianos.Editor";
constexpr UINT_PTR refreshTimer = 1;

/// Keep the window class local to the DLL, even if a host opens both formats.
HINSTANCE module() { return reinterpret_cast<HINSTANCE>(&__ImageBase); }

struct Window {
    Panel panel;
    HWND child = nullptr;
    explicit Window(Surface &s) : panel(s) {}

    void paint(HDC dc) {
        BITMAPINFO bitmap{};
        bitmap.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
        bitmap.bmiHeader.biWidth = width;
        bitmap.bmiHeader.biHeight = -LONG(height);
        bitmap.bmiHeader.biPlanes = 1;
        bitmap.bmiHeader.biBitCount = 32;
        bitmap.bmiHeader.biCompression = BI_RGB;
        panel.refresh();
        SetDIBitsToDevice(dc, 0, 0, width, height, 0, 0, 0, height, panel.pixels.data(),
                          &bitmap, DIB_RGB_COLORS);
    }

    bool key(WPARAM code, bool shift) {
        switch (code) {
            case VK_TAB: return panel.key(shift ? Key::previous : Key::next, shift);
            case VK_LEFT: case VK_DOWN: return panel.key(Key::less, shift);
            case VK_RIGHT: case VK_UP: return panel.key(Key::more, shift);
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
            case WM_GETDLGCODE: return DLGC_WANTARROWS | DLGC_WANTTAB;
            case WM_KEYDOWN:
                if (!self->key(w, (GetKeyState(VK_SHIFT) & 0x8000) != 0))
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

void *openView(Surface &surface) { return new (std::nothrow) Window(surface); }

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
    HWND child = CreateWindowExW(0, className, L"Kudelma Pianos", WS_CHILD | WS_TABSTOP,
                                 0, 0, width, height, host, nullptr, module(), win);
    if (!child) return false;
    if (SetTimer(child, refreshTimer, 33, nullptr)) return true;
    DestroyWindow(child);
    return false;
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
} // namespace piano
