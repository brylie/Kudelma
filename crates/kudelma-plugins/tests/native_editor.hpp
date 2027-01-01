// Load the actual plug-in window inside a test parent. All input goes through
// the OS, with no access to the editor's code or storage.
using Picture = std::vector<uint32_t>;
enum class Mouse { down, drag, up };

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
    void open(Host &x) {
        child = 0;
        x.open(reinterpret_cast<void *>(uintptr_t(parent)));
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

    template<class Host>
    Picture read(Host &x) {
        Picture pixels(width * height);
        // The child's connection can still be sending the bottom of the picture.
        auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(3);
        do {
            x.tick();
            auto get = xcb_get_image(display,XCB_IMAGE_FORMAT_Z_PIXMAP,child,0,0,width,height,~0u);
            auto image = xcb_get_image_reply(display,get,nullptr);
            REQUIRE(image && xcb_get_image_data_length(image) == int(width * height * 4));
            std::memcpy(pixels.data(), xcb_get_image_data(image), pixels.size()*4);
            std::free(image);
            if ((pixels.back() & 0xffffff) == 0x101719) break;
        } while (std::chrono::steady_clock::now() < deadline);
        return pixels;
    }
};
#else
struct Parent {
    HWND parent = CreateWindowExW(0,L"STATIC",L"Piano host",WS_POPUP,0,0,width,height,
                                  nullptr,nullptr,GetModuleHandleW(nullptr),nullptr);
    HWND child = nullptr;
    ~Parent() { REQUIRE(DestroyWindow(parent)); }

    template<class Host>
    void open(Host &x) {
        REQUIRE(parent);
        x.open(parent);
        child = GetWindow(parent,GW_CHILD);
        REQUIRE(child && GetParent(child) == parent && (GetWindowLongW(child,GWL_STYLE) & WS_VISIBLE));
    }

    template<class Host>
    void send(Host &, Mouse kind, int px, int py, bool fine) {
        UINT message = kind == Mouse::down ? WM_LBUTTONDOWN :
                       kind == Mouse::up ? WM_LBUTTONUP : WM_MOUSEMOVE;
        SendMessageW(child,message,fine ? MK_SHIFT : 0,MAKELPARAM(px,py));
    }

    /// WM_PRINTCLIENT exercises the same DIB paint path with a hidden parent.
    template<class Host>
    Picture read(Host &) {
        HDC dc = CreateCompatibleDC(nullptr);
        BITMAPINFO info{};
        info.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = -LONG(height);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        void *bytes = nullptr;
        HBITMAP buffer = CreateDIBSection(dc,&info,DIB_RGB_COLORS,&bytes,nullptr,0);
        REQUIRE(dc && buffer && bytes);
        auto old = SelectObject(dc,buffer);
        SendMessageW(child,WM_PRINTCLIENT,reinterpret_cast<WPARAM>(dc),PRF_CLIENT);
        GdiFlush();
        Picture pixels(width * height);
        std::memcpy(pixels.data(),bytes,pixels.size()*4);
        SelectObject(dc,old);
        DeleteObject(buffer);
        DeleteDC(dc);
        return pixels;
    }
};
#endif

/// Check that the OS received a painted keyboard and save a local visual check.
void capture(const Picture &pixels, const char *folder, const std::string &name) {
    REQUIRE((pixels[height * width - 1] & 0xffffff) == 0x101719);
    REQUIRE((pixels[390 * width + 23] & 0xffffff) > 0xcc0000);
    std::ofstream out(std::filesystem::path(folder) / (name + ".ppm"),std::ios::binary);
    out << "P6\n" << width << " " << height << "\n255\n";
    for (auto v : pixels) { out.put(char(v >> 16)); out.put(char(v >> 8)); out.put(char(v)); }
    REQUIRE(out.good());
}

template<class Host>
void editor(Host &x, const char *folder, const std::string &name, Chunk initial) {
    REQUIRE(x.load(initial));
    x.reset();
    Parent host;
    host.open(x);
    auto mouse = [&](Mouse kind, int px, int py, bool fine = false) {
        host.send(x,kind,px,py,fine);
        x.flush();
    };
    capture(host.read(x),folder,name);
#ifdef __linux__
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
#ifdef _WIN32
    else {
        REQUIRE(SendMessageW(host.child,WM_GETDLGCODE,VK_RETURN,0) & DLGC_WANTMESSAGE);
        REQUIRE(!(SendMessageW(host.child,WM_GETDLGCODE,VK_ESCAPE,0) & DLGC_WANTMESSAGE));
        SendMessageW(host.child,WM_KEYDOWN,VK_RETURN,0);
        x.flush();
        x.verify(lid);
        REQUIRE(x.getValue(lid) == 0.5);
        x.set(lid,saved);
    }
#endif
    mouse(Mouse::down,130,124);
    mouse(Mouse::up,130,124);
    x.verify(model);
    REQUIRE(x.getValue(model) == 1.);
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
    std::printf("%s editor passed input, automation, painting, close and reopen.\n",name.c_str());
}
