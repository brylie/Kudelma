// Load the actual plug-in window inside a test parent. All input goes through
// the OS, with no access to the editor's code or storage.
using Picture = std::vector<uint32_t>;
enum class Mouse { down, drag, up };

/// Wait for the bottom row of the requested page. The previous page
/// may still be visible while X11 copies the window in strips.
constexpr uint32_t corner(bool library) { return library ? 0x172326 : 0x101719; }

#ifdef __linux__
struct Parent {
    xcb_connection_t *display = xcb_connect(nullptr, nullptr);
    xcb_window_t parent = 0, child = 0;
    xcb_atom_t embed = 0;
    uint32_t time = 1000;

    Parent() {
        REQUIRE(display && !xcb_connection_has_error(display));
        auto atom = xcb_intern_atom_reply(display,xcb_intern_atom(display,0,7,"_XEMBED"),nullptr);
        REQUIRE(atom);
        embed = atom->atom;
        std::free(atom);
        auto screen = xcb_setup_roots_iterator(xcb_get_setup(display)).data;
        parent = xcb_generate_id(display);
        auto create = xcb_create_window_checked(display, XCB_COPY_FROM_PARENT, parent, screen->root,
            0, 0, width, height, 0, XCB_WINDOW_CLASS_INPUT_OUTPUT, screen->root_visual, 0, nullptr);
        REQUIRE(!xcb_request_check(display,create));
        REQUIRE(!xcb_request_check(display,xcb_map_window_checked(display,parent)));
    }
    ~Parent() { xcb_disconnect(display); }

    /// Act as an XEmbed host on a connection independent of the child.
    template<class Host>
    void message(Host &x, uint32_t type, uint32_t detail = 0) {
        xcb_client_message_event_t e{};
        e.response_type = XCB_CLIENT_MESSAGE;
        e.window = child;
        e.type = embed;
        e.format = 32;
        e.data.data32[1] = type;
        e.data.data32[2] = detail;
        auto sent = xcb_send_event_checked(display,0,child,0,reinterpret_cast<const char *>(&e));
        REQUIRE(!xcb_request_check(display,sent));
        x.tick();
    }

    /// A boundary Tab has to reach the parent even when it has no siblings.
    void expectFocus(uint32_t type) {
        auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(3);
        do {
            auto event = xcb_poll_for_event(display);
            if (!event) continue;
            auto *e = reinterpret_cast<xcb_client_message_event_t *>(event);
            bool received = (event->response_type & 0x7f) == XCB_CLIENT_MESSAGE &&
                e->type == embed && e->window == parent && e->data.data32[1] == type;
            std::free(event);
            if (received) return;
        } while (std::chrono::steady_clock::now() < deadline);
        REQUIRE(false);
    }

    /// The two connections are independent. Wait for the mapped child, then
    /// let the registered host timer deliver the expose event.
    template<class Host>
    void open(Host &x, uint32_t factor = 1) {
        child = 0;
        uint32_t size[] = {width * factor, height * factor};
        auto request = xcb_configure_window_checked(display,parent,
            XCB_CONFIG_WINDOW_WIDTH | XCB_CONFIG_WINDOW_HEIGHT,size);
        REQUIRE(!xcb_request_check(display,request));
        x.open(reinterpret_cast<void *>(uintptr_t(parent)),factor);
        auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(3);
        do {
            auto tree = xcb_query_tree_reply(display,xcb_query_tree(display,parent),nullptr);
            REQUIRE(tree);
            if (xcb_query_tree_children_length(tree) == 1) child = *xcb_query_tree_children(tree);
            std::free(tree);
            if (!child) continue;
            auto attr = xcb_get_window_attributes_reply(display,xcb_get_window_attributes(display,child),nullptr);
            REQUIRE(attr);
            bool visible = attr->map_state == XCB_MAP_STATE_VIEWABLE;
            std::free(attr);
            if (visible) { x.tick(); return; }
        } while (std::chrono::steady_clock::now() < deadline);
        REQUIRE(false);
    }

    template<class Host>
    void send(Host &x, Mouse kind, int px, int py, bool fine) {
        xcb_button_press_event_t e{};
        e.response_type = kind == Mouse::down ? XCB_BUTTON_PRESS :
                          kind == Mouse::up ? XCB_BUTTON_RELEASE : XCB_MOTION_NOTIFY;
        e.event = child;
        e.detail = 1;
        e.time = time += 500;
        e.event_x = px;
        e.event_y = py;
        e.state = fine ? XCB_MOD_MASK_SHIFT : 0;
        auto event = xcb_send_event_checked(display,0,child,0,reinterpret_cast<const char *>(&e));
        REQUIRE(!xcb_request_check(display,event));
        x.tick();
    }

    /// Deliver the real keycode for this X server, including its modifier mask.
    void key(Clap &x, xcb_keysym_t symbol, uint16_t state) {
        auto setup = xcb_get_setup(display);
        auto map = xcb_get_keyboard_mapping(display,setup->min_keycode,
                                            setup->max_keycode - setup->min_keycode + 1);
        auto reply = xcb_get_keyboard_mapping_reply(display,map,nullptr);
        REQUIRE(reply && reply->keysyms_per_keycode);
        auto symbols = xcb_get_keyboard_mapping_keysyms(reply);
        xcb_key_press_event_t e{};
        for (int i = 0; i < xcb_get_keyboard_mapping_keysyms_length(reply); i += reply->keysyms_per_keycode) {
            if (symbols[i] != symbol) continue;
            e.detail = setup->min_keycode + i / reply->keysyms_per_keycode;
            break;
        }
        std::free(reply);
        REQUIRE(e.detail);
        e.response_type = XCB_KEY_PRESS;
        e.event = child;
        e.state = state;
        auto event = xcb_send_event_checked(display,0,child,0,reinterpret_cast<const char *>(&e));
        REQUIRE(!xcb_request_check(display,event));
        x.tick();
        x.flush();
    }

    /// The positive case proves the events reached the focused control.
    void shortcuts(Clap &x) {
        for (auto mask : {XCB_MOD_MASK_CONTROL, XCB_MOD_MASK_1, XCB_MOD_MASK_4}) {
            key(x,XK_Left,mask);
            key(x,XK_Home,mask | XCB_MOD_MASK_SHIFT);
            REQUIRE(x.actions.empty());
        }
        key(x,XK_Left,XCB_MOD_MASK_SHIFT);
    }

    /// Only the dedicated Xvfb test can take over display-wide input.
    bool privateDisplay() const {
        auto isolated = std::getenv("KUDELMA_TEST_X11_FOCUS");
        return isolated && Text(isolated) == "1";
    }

#ifndef KP_PLAYER
    /// Only run in a private Xvfb server. Observe the server's real FocusOut
    /// events independently of the editor, including two keyboard transfers.
    template<class Host>
    void focusChanges(Host &x) {
        if (!privateDisplay()) return;
        auto checked = [&](xcb_void_cookie_t cookie) { REQUIRE(!xcb_request_check(display,cookie)); };
        auto focus = [&](xcb_window_t target) {
            checked(xcb_set_input_focus_checked(display,XCB_INPUT_FOCUS_PARENT,target,XCB_CURRENT_TIME));
            x.tick();
            x.flush();
        };
        auto grab = [&](xcb_window_t target) {
            auto request = xcb_grab_keyboard(display,0,target,XCB_CURRENT_TIME,XCB_GRAB_MODE_ASYNC,XCB_GRAB_MODE_ASYNC);
            auto result = xcb_grab_keyboard_reply(display,request,nullptr);
            REQUIRE(result && result->status == XCB_GRAB_STATUS_SUCCESS);
            std::free(result);
            checked(xcb_ungrab_keyboard_checked(display,XCB_CURRENT_TIME));
            x.tick();
            x.flush();
        };
        uint32_t mask = XCB_EVENT_MASK_FOCUS_CHANGE;
        checked(xcb_change_window_attributes_checked(display,child,XCB_CW_EVENT_MASK,&mask));
        auto proxy = xcb_generate_id(display);
        checked(xcb_create_window_checked(display,XCB_COPY_FROM_PARENT,proxy,parent,0,0,1,1,0,
              XCB_WINDOW_CLASS_INPUT_OUTPUT,XCB_COPY_FROM_PARENT,0,nullptr));
        checked(xcb_map_window_checked(display,proxy));
        checked(xcb_warp_pointer_checked(display,XCB_NONE,child,0,0,0,0,60,220));
        focus(parent);
        while (auto event = xcb_poll_for_event(display)) std::free(event);
        send(x,Mouse::down,60,220,false);
        x.flush();
        focus(proxy);
        grab(child);
        focus(child);
        grab(parent);
        bool pointer = false, grabbed = false, ungrabbed = false;
        while (auto event = xcb_poll_for_event(display)) {
            if (event->response_type == XCB_FOCUS_OUT) {
                auto &e = *reinterpret_cast<xcb_focus_out_event_t *>(event);
                pointer |= e.mode == XCB_NOTIFY_MODE_NORMAL && e.detail == XCB_NOTIFY_DETAIL_POINTER;
                grabbed |= e.mode == XCB_NOTIFY_MODE_GRAB;
                ungrabbed |= e.mode == XCB_NOTIFY_MODE_UNGRAB;
            }
            std::free(event);
        }
        REQUIRE(pointer && grabbed && ungrabbed);
        REQUIRE(x.actions.size() == 1 && x.actions[0].second == 0);
        send(x,Mouse::drag,60,190,false);
        x.flush();
        REQUIRE(x.getValue(lid) > .69);
        focus(parent); // A genuine loss of focus must still finish the gesture.
        send(x,Mouse::up,60,190,false);
        x.flush();
        x.verify(lid);
        x.set(lid,.5);
        checked(xcb_destroy_window_checked(display,proxy));
        std::puts("X11 pointer focus, keyboard grab, ungrab and real focus loss passed.");
    }
#endif

    /// GetImage requires the entire child to fit on the screen.
    bool fits(uint32_t factor) {
        auto geometry = xcb_get_geometry_reply(display,xcb_get_geometry(display,child),nullptr);
        REQUIRE(geometry && geometry->width == width * factor && geometry->height == height * factor);
        std::free(geometry);
        auto screen = xcb_setup_roots_iterator(xcb_get_setup(display)).data;
        bool enough = screen->width_in_pixels >= width * factor && screen->height_in_pixels >= height * factor;
        if (privateDisplay()) REQUIRE(enough);
        return enough;
    }

    template<class Host>
    Picture read(Host &x, uint32_t factor = 1, bool library = false) {
        auto w = width * factor, h = height * factor;
        Picture pixels(w * h);
        // The child's connection can still be sending the bottom of the picture.
        auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(3);
        do {
            x.tick();
            auto get = xcb_get_image(display,XCB_IMAGE_FORMAT_Z_PIXMAP,child,0,0,w,h,~0u);
            auto image = xcb_get_image_reply(display,get,nullptr);
            REQUIRE(image && xcb_get_image_data_length(image) == int(w * h * 4));
            std::memcpy(pixels.data(), xcb_get_image_data(image), pixels.size()*4);
            std::free(image);
            if ((pixels.back() & 0xffffff) == corner(library)) break;
        } while (std::chrono::steady_clock::now() < deadline);
        return pixels;
    }
};
#else
struct Parent {
    HWND parent = CreateWindowExW(0,L"STATIC",L"Kudelma test host",WS_POPUP,0,0,width,height,
                                  nullptr,nullptr,GetModuleHandleW(nullptr),nullptr);
    HWND child = nullptr;
    ~Parent() { REQUIRE(DestroyWindow(parent)); }

    template<class Host>
    void open(Host &x, uint32_t factor = 1) {
        REQUIRE(parent);
        REQUIRE(SetWindowPos(parent,nullptr,0,0,int(width * factor),int(height * factor),SWP_NOACTIVATE));
        x.open(parent,factor);
        child = GetWindow(parent,GW_CHILD);
        REQUIRE(child && GetParent(child) == parent && (GetWindowLongW(child,GWL_STYLE) & WS_VISIBLE));
    }

    template<class Host>
    void send(Host &, Mouse kind, int px, int py, bool fine) {
        UINT message = kind == Mouse::down ? WM_LBUTTONDOWN :
                       kind == Mouse::up ? WM_LBUTTONUP : WM_MOUSEMOVE;
        SendMessageW(child,message,fine ? MK_SHIFT : 0,MAKELPARAM(px,py));
    }

    /// Modify only this test thread's keyboard state, never system input.
    void shortcuts(Clap &x) {
        BYTE saved[256]{}, keys[256]{};
        REQUIRE(GetKeyboardState(saved));
        for (int mask : {VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN}) {
            keys[mask] = 0x80;
            REQUIRE(SetKeyboardState(keys));
            REQUIRE(SendMessageW(child,WM_GETDLGCODE,VK_LEFT,0) == 0);
            SendMessageW(child,WM_KEYDOWN,VK_LEFT,0);
            SendMessageW(child,WM_KEYDOWN,VK_HOME,0);
            x.flush();
            REQUIRE(x.actions.empty());
            keys[mask] = 0;
        }
        keys[VK_SHIFT] = 0x80;
        REQUIRE(SetKeyboardState(keys));
        REQUIRE(SendMessageW(child,WM_GETDLGCODE,VK_LEFT,0) & DLGC_WANTARROWS);
        SendMessageW(child,WM_KEYDOWN,VK_LEFT,0);
        REQUIRE(SetKeyboardState(saved));
        x.flush();
    }

    /// The off-screen DIB has no dependence on the monitor's size.
    bool fits(uint32_t factor) {
        RECT r{};
        REQUIRE(GetClientRect(child,&r));
        REQUIRE(r.right == LONG(width * factor) && r.bottom == LONG(height * factor));
        return true;
    }

    /// WM_PRINTCLIENT exercises the same DIB paint path with a hidden parent.
    template<class Host>
    Picture read(Host &, uint32_t factor = 1, bool = false) {
        auto w = width * factor, h = height * factor;
        HDC dc = CreateCompatibleDC(nullptr);
        BITMAPINFO info{};
        info.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
        info.bmiHeader.biWidth = LONG(w);
        info.bmiHeader.biHeight = -LONG(h);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        void *bytes = nullptr;
        HBITMAP buffer = CreateDIBSection(dc,&info,DIB_RGB_COLORS,&bytes,nullptr,0);
        REQUIRE(dc && buffer && bytes);
        auto old = SelectObject(dc,buffer);
        SendMessageW(child,WM_PRINTCLIENT,reinterpret_cast<WPARAM>(dc),PRF_CLIENT);
        GdiFlush();
        Picture pixels(w * h);
        std::memcpy(pixels.data(),bytes,pixels.size()*4);
        SelectObject(dc,old);
        DeleteObject(buffer);
        DeleteDC(dc);
        return pixels;
    }
};
#endif

/// Check that the OS received the expected page and save a visual check.
void capture(const Picture &pixels, const char *folder, const std::string &name, uint32_t factor = 1,
             bool library = false) {
    auto w = width * factor, h = height * factor;
    REQUIRE(pixels.size() == w * h && (pixels.back() & 0xffffff) == corner(library));
    if (library) REQUIRE((pixels[(100 * w + 25) * factor] & 0xffffff) == 0x38352c);
    else REQUIRE((pixels[(390 * w + 23) * factor] & 0xffffff) > 0xcc0000);
    std::ofstream out(std::filesystem::path(folder) / (name + ".ppm"),std::ios::binary);
    out << "P6\n" << w << " " << h << "\n255\n";
    for (auto v : pixels) { out.put(char(v >> 16)); out.put(char(v >> 8)); out.put(char(v)); }
    REQUIRE(out.good());
}

#ifndef KP_PLAYER
template<class Host>
void editor(Host &x, const char *folder, const std::string &name, Chunk initial) {
    REQUIRE(x.load(initial));
    x.reset();
    Parent host;
    host.open(x);
    REQUIRE(host.fits(1));
    auto mouse = [&](Mouse kind, int px, int py, bool fine = false) {
        host.send(x,kind,px,py,fine);
        x.flush();
    };
    capture(host.read(x),folder,name);
#ifdef __linux__
    host.focusChanges(x);
    // A modal dialog cancels the gesture and blocks new input until it closes.
    mouse(Mouse::down,60,220);
    host.message(x,10);
    x.flush();
    REQUIRE(x.actions.size() == 2 && x.actions[0].second == 0 && x.actions[1].second == 2);
    x.actions.clear();
    mouse(Mouse::drag,60,180);
    mouse(Mouse::down,130,124);
    mouse(Mouse::up,130,124);
    REQUIRE(x.actions.empty() && x.getValue(model) == 0. && x.getValue(lid) == 0.5);
    host.message(x,11);
#endif
    mouse(Mouse::down,60,220);
    mouse(Mouse::drag,60,190);
    auto coarse = x.getValue(lid);
    REQUIRE(coarse > 0.69 && coarse < 0.72);
    mouse(Mouse::drag,60,188,true);
    REQUIRE(x.getValue(lid) > coarse && x.getValue(lid) - coarse < 0.002);
    mouse(Mouse::up,60,188);
    REQUIRE(x.actions.size() == 4 && x.actions[0].second == 0 && x.actions[3].second == 2);
    x.actions.clear();
    auto saved = x.getValue(lid);
    if constexpr (std::is_same_v<Host, VstHost>) {
#ifdef _WIN32
        SendMessageW(host.child,WM_KEYDOWN,VK_UP,0);
        REQUIRE(x.actions.empty() && x.getValue(lid) == saved);
#endif
        x.keyboard();
#ifdef __linux__
        // Enter at the first control, then leave backwards. Restore the last
        // control after focus loss and leave forwards.
        host.message(x,4,1);
        REQUIRE(x.view->onKeyDown(0,KEY_TAB,kShiftKey) == kResultTrue);
        REQUIRE(x.view->onKeyUp(0,KEY_TAB,0) == kResultTrue);
        host.expectFocus(7);
        host.message(x,4,2);
        host.message(x,5);
        host.message(x,4,0);
        REQUIRE(x.view->onKeyDown(0,KEY_TAB,0) == kResultTrue);
        REQUIRE(x.view->onKeyUp(0,KEY_TAB,0) == kResultTrue);
        host.expectFocus(6);
#endif
        x.set(lid,saved);
    }
    else {
        host.shortcuts(x);
        x.verify(lid);
        REQUIRE(std::abs(x.getValue(lid) - (saved - .002)) < .00001);
#ifdef _WIN32
        REQUIRE(SendMessageW(host.child,WM_GETDLGCODE,VK_RETURN,0) & DLGC_WANTMESSAGE);
        REQUIRE(!(SendMessageW(host.child,WM_GETDLGCODE,VK_ESCAPE,0) & DLGC_WANTMESSAGE));
        SendMessageW(host.child,WM_KEYDOWN,VK_RETURN,0);
        x.flush();
        x.verify(lid);
        REQUIRE(x.getValue(lid) == 0.5);
#endif
        x.set(lid,saved);
    }
    mouse(Mouse::down,130,124);
    mouse(Mouse::up,130,124);
    x.verify(model);
    REQUIRE(x.getValue(model) == 1.);
    // Windows can send a move while the pointer is stationary.
    for (auto id : {damper,soft}) {
        int y = id == damper ? 180 : 238;
        for (int dx : {0,1}) {
            mouse(Mouse::down,640,y);
            mouse(Mouse::drag,640 + dx,y);
            mouse(Mouse::up,640 + dx,y);
            x.verify(id);
            REQUIRE(x.getValue(id) == (dx == 0 ? 1. : 0.));
        }
    }
    mouse(Mouse::down,710,203);
    mouse(Mouse::up,710,203);
    x.verify(damper);
    REQUIRE(std::abs(x.getValue(damper) - .5) < .01);
    play(x,{{0,Kind::strike,60,.75,12},{4,Kind::cc,64,99}},2300,311,false);
    capture(host.read(x),folder,name + "-upright");
    x.close();
    host.open(x);
    auto tail = play(x,{},4096,128,false);
    REQUIRE(rms(tail,0,4000) > .0005 && x.getValue(model) == 1.);
    // Closing a window with a key down has the same effect as lifting the finger.
    auto audition = [&](bool close) {
        REQUIRE(x.load(initial));
        x.reset();
        mouse(Mouse::down,364,402);
        auto key = play(x,{},3200,511,false);
        REQUIRE(rms(key,0,3200) > .001);
        if (close) x.close();
        else mouse(Mouse::up,364,402);
        return play(x,{},24000,512,false);
    };
    auto lifted = audition(false);
    REQUIRE(audition(true) == lifted);
    REQUIRE(x.load(initial));
    x.reset();
    host.open(x,2);
    bool visible = host.fits(2);
    if (visible) capture(host.read(x,2),folder,name + "-2x",2);
    mouse(Mouse::down,1280,360);
    mouse(Mouse::drag,1281,360);
    mouse(Mouse::up,1281,360);
    x.verify(damper);
    REQUIRE(x.getValue(damper) == 1.);
    x.resize.allow = false;
    REQUIRE(!x.scale(1) && x.resize.calls == 1);
    x.expectSize(2);
    REQUIRE(host.fits(2) == visible);
    x.resize.allow = true;
    REQUIRE(x.scale(1) && x.resize.calls == 2);
    x.expectSize(1);
    REQUIRE(host.fits(1));
    mouse(Mouse::down,640,180);
    mouse(Mouse::up,640,180);
    x.verify(damper);
    REQUIRE(x.getValue(damper) == 0.);
    x.close();
    REQUIRE(x.load(initial));
    std::printf("%s editor passed input, automation, painting, close and reopen.\n",name.c_str());
}
#endif
