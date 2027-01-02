// Public host behaviour only. The Rust suite covers patch construction,
// frame-by-frame engine agreement, the bank and file errors.

/// Replace the source payload in a saved project to exercise a host
/// reopening a different graph. The original host never sees its file.
Chunk clockPatch(Chunk saved) {
    constexpr Text text = R"(Patch(version:1, modules:[
        PatchModule(id:1, kind:"core.clock.transport@1", params:{"tempo":90.0}),
        PatchModule(id:2, kind:"core.io.audio-out@1")],
        cables:[PatchCable(from:(1,"beat_phase"),to:(2,"in"))]))";
    saved.resize(12 + 8 * kudelma::count);
    for (int i = 0; i < 4; ++i) saved[8 + i] = uint8_t(text.size() >> (i * 8));
    saved.insert(saved.end(), text.begin(), text.end());
    return saved;
}

/// The audible signal is the patch's beat phase. Both adapters see the
/// same host data through their separate public time structures.
void clockChecks(Clap &c, VstHost &v, const Chunk &initial) {
    using Context = ProcessContext;
    auto needs = v.query<IProcessContextRequirements>(IProcessContextRequirements_iid);
    auto mask = needs->getProcessContextRequirements();
    needs->release();
    using Req = IProcessContextRequirements;
    for (auto bit : {Req::kNeedTempo, Req::kNeedTransportState, Req::kNeedProjectTimeMusic, Req::kNeedTimeSignature}) {
        REQUIRE((mask & bit) != 0);
    }
    clap_event_transport_t a{};
    a.header = {sizeof(a),0,CLAP_CORE_EVENT_SPACE_ID,CLAP_EVENT_TRANSPORT,0};
    Context b{};
    b.sampleRate = 48000.;
    auto clock = [&](double beats, double bpm, bool run) {
        a.song_pos_beats = clap_beattime(beats * CLAP_BEATTIME_FACTOR);
        a.tempo = b.tempo = bpm;
        b.projectTimeMusic = beats;
        a.flags = CLAP_TRANSPORT_HAS_BEATS_TIMELINE | CLAP_TRANSPORT_HAS_TEMPO | CLAP_TRANSPORT_HAS_TIME_SIGNATURE;
        b.state = Context::kProjectTimeMusicValid | Context::kTempoValid | Context::kTimeSigValid;
        a.tsig_num = b.timeSigNumerator = 4;
        a.tsig_denom = b.timeSigDenominator = 4;
        if (run) { a.flags |= CLAP_TRANSPORT_IS_PLAYING; b.state |= Context::kPlaying; }
        c.clock = &a;
        v.clock = &b;
    };
    auto patch = clockPatch(initial);
    auto start = [&] {
        REQUIRE(c.load(patch) && v.load(c.save()) && v.save() == patch);
    };
    auto span = [&] {
        auto left = play(c,{},2048,2048,false);
        REQUIRE(left == play(v,{},2048,2048,false));
        return left;
    };
    start();
    auto local = span();
    // A CLAP host can send a seek inside the buffer. A VST3 host splits
    // the same render at the seek. They must move on the very same frame.
    start();
    constexpr uint32_t jump = 743;
    clock(0., 90., true);
    auto first = a;
    Sound split, timed;
    v.render<float>(split, 0, jump, {});
    clock(.5, 135., true);
    v.render<float>(split, jump, 2048 - jump, {});
    c.clock = &first;
    a.header.time = jump;
    c.render<float>(timed, 0, 2048, {}, nullptr, &a);
    REQUIRE(timed == split && timed != local);
    REQUIRE(std::equal(local.begin(), local.begin() + jump, timed.begin()));
    a.header.time = 0;
    start();
    clock(0.,90.,true);
    REQUIRE(span() == local && rms(local,0,2048) > 0.0001);
    clock(.5,180.,true);
    auto moved = span();
    REQUIRE(moved != local);
    // The host loops while playing. Compare the next span with the
    // same lead-in and uninterrupted beat position in both formats.
    clock(0.,180.,true);
    a.flags |= CLAP_TRANSPORT_IS_LOOP_ACTIVE;
    b.state |= Context::kCycleActive;
    auto looped = span();
    start();
    clock(0.,90.,true);
    REQUIRE(span() == local);
    clock(.5,180.,true);
    REQUIRE(span() == moved);
    clock(.5 + 2048. * 180. / (60. * 48000.),180.,true);
    REQUIRE(span() != looped);
    start();
    clock(0.,180.,true);
    auto faster = span();
    REQUIRE(faster != local && faster != moved);
    start();
    clock(0.,180.,false);
    REQUIRE(rms(span(),0,2048) == 0.);
    v.clock = nullptr;
    c.clock = nullptr;
    auto resumed = span();
    // The engine's output fade belongs to the first block, even when it
    // is silent. Compare with the same stopped lead-in and an explicit tempo.
    start();
    clock(0.,180.,false);
    REQUIRE(rms(span(),0,2048) == 0.);
    clock(0.,90.,true);
    REQUIRE(resumed == span() && rms(resumed,0,2048) > .0001);
    v.clock = nullptr;
    c.clock = nullptr;
    std::puts("Host playback, tempo, musical position and return to the patch clock passed.");
}

/// Exercise short reads, a live replacement and two sample precisions.
void playerChecks(Clap &c, VstHost &v, const Chunk &initial, void *ch, void *vh, const char *cp, const char *vp) {
    REQUIRE(initial.size() > 100 && !std::memcmp(initial.data(),"KDPP",4));
    REQUIRE(!c.load(initial,initial.size()-1) && !v.load(initial,8));
    REQUIRE(c.save() == initial && v.save() == initial);
    c.activate(48000.); v.activate(48000.);
    ParamID first = 0, last = 0;
    REQUIRE(v.midi->getMidiControllerAssignment(0,0,74,first) == kResultOk);
    REQUIRE(v.midi->getMidiControllerAssignment(0,15,74,last) == kResultOk);
    REQUIRE(first != last && first >= kudelma::count);
    using enum Kind;
    // A VST3 point interpolates from the last value. Put a point one
    // sample before each change to represent the same steps as CLAP.
    Score events{{73,strike,64,.77,4,15}, {272,param,macro1,.45}, {273,param,macro1,.86},
        {727,cc,74,42,-1,15}, {1863,param,macro5,.46}, {1864,param,macro5,.78},
        {3110,lift,64,0.,4,15}, {4002,param,level,1.}, {4003,param,level,.57}};
    auto load = [&] { REQUIRE(c.load(initial) && v.load(initial)); };
    load();
    auto firstRender = play(c, events, 8291, 257);
    REQUIRE(rms(firstRender,0,73) == 0. && rms(firstRender,73,4000) > .0001);
    REQUIRE(firstRender == play(v,events,8291,1024));
    // MIDI velocity zero is a release. The graph can ring beyond it.
    auto zero = events;
    for (auto &point : zero) if (point.kind == lift) point.kind = raw;
    REQUIRE(c.load(initial));
    REQUIRE(firstRender == play(c,zero,8291,113));
    REQUIRE(c.ended.empty() && rms(firstRender,3111,4001) > .0001);
    auto changed = c.save();
    REQUIRE(changed != initial && changed == v.save());
    {
        Clap c2(ch,cp); VstHost v2(vh,vp);
        REQUIRE(c2.save() == initial && v2.save() == initial);
        c2.activate(48000.); v2.activate(48000.,true);
        REQUIRE(play<double>(c2,events,8291,4096) == firstRender);
        REQUIRE(play<double>(v2,events,8291,63) == firstRender);
        REQUIRE(v2.load(clockPatch(initial)) && c2.load(v2.save()));
        REQUIRE(c.save() == changed && v.save() == changed);
        // A host can reopen the same project at a different sample rate.
        // Returning to 48 kHz must reproduce the original performance.
        for (double rate : {44100.,96000.,192000.,48000.}) {
            c2.stop(); v2.stop();
            REQUIRE(c2.load(initial) && v2.load(initial));
            c2.activate(rate); v2.activate(rate,true);
            auto rendered = play(c2,events,8291,1);
            REQUIRE(rendered == play<double>(v2,events,8291,4096));
            REQUIRE((rendered == firstRender) == (rate == 48000.));
            REQUIRE(c2.save() == changed && v2.save() == changed);
        }
    }
    load();
    events.erase(events.begin()+2);
    REQUIRE(play(c,events,8291,257) != firstRender);
    REQUIRE(c.load(changed) && v.load(c.save()) && v.getValue(macro1) == .86);
    REQUIRE(v.getValue(level) == .57);
    std::puts("Variable state, MIDI channel 16, macro automation, independent instances and 32/64-bit audio passed.");
    // A DAW may give VST3 the two endpoints of a slope while CLAP
    // receives explicit points. Compare the same 192-sample curve.
    load();
    Score ramp{{0,param,macro1,.84}, {0,strike,60,.78,9}};
    Score explicitValues = ramp;
    constexpr uint32_t start = 2048, length = 192;
    ramp.push_back({start,param,macro1,.84});
    ramp.push_back({start+length,param,macro1,.51});
    ramp.push_back({start+511,param,macro1,.51});
    for (uint32_t t = 0; t <= length; ++t) {
        double value = .84 - (.84 - .51) * (double(t) / length);
        explicitValues.push_back({start+t,param,macro1,value});
    }
    REQUIRE(play(c,explicitValues,4096,127) == play(v,ramp,4096,512));
    clockChecks(c,v,initial);
    load();
}

/// Use native pointer delivery for the keyboard, one gesture and one
/// library change. A selected sound must survive closing the editor.
template<class Host, class Send, class Capture>
void playerEditor(Host &x, const Chunk &initial, Send send, Capture capture) {
    auto pointer = [&](int px, int py, int kind) { send(px,py,kind); x.flush(); };
    auto click = [&](int px, int py) { pointer(px,py,0); pointer(px,py,2); };
    capture(false);
    pointer(412,396,0);
    REQUIRE(rms(play(x,{},3072,128,false),0,3072) > .0001);
    pointer(412,396,2);
    pointer(55,210,0);
    pointer(55,186,1);
    pointer(55,186,2);
    x.verify(macro1);
    REQUIRE(x.getValue(macro1) > .55);
    auto count = x.rescans;
    auto before = x.save();
    click(472,31);
    capture(true);
    click(106,136);
    REQUIRE(x.rescans > count);
    if constexpr (std::is_same_v<Host,Clap>) REQUIRE(x.dirtyCount > 0);
    auto after = x.save();
    REQUIRE(after != initial && after != before);
    x.close();
    REQUIRE(x.save() == after && x.load(initial));
}

#ifdef __OBJC__
/// Exercise AppKit's accessibility actions without taking system focus
/// or changing the user's VoiceOver settings.
template<class Host>
void accessiblePlayer(Host &x, NSView *parent, const Chunk &initial) {
    x.open((__bridge void *)parent);
    NSView *view = parent.subviews.firstObject;
    REQUIRE(view && [view.accessibilityRole isEqualToString:NSAccessibilityGroupRole]);
    auto find = [&](NSString *name) -> NSAccessibilityElement * {
        for (NSAccessibilityElement *item in view.accessibilityChildren)
            if ([item.accessibilityLabel isEqualToString:name]) return item;
        return nil;
    };
    REQUIRE(view.accessibilityChildren.count == 1 + 14 + 88);
    REQUIRE([[[view.accessibilityChildren firstObject] accessibilityLabel] hasPrefix:@"Amber Glass"]);
    auto dial = find(@"Colour");
    REQUIRE(dial && [dial.accessibilityRole isEqualToString:NSAccessibilitySliderRole]);
    REQUIRE([dial.accessibilityValueDescription isEqualToString:@"45%"]);
    REQUIRE(dial.accessibilityParent == view && NSWidth(dial.accessibilityFrame) > 0);
    dial.accessibilityFocused = YES;
    REQUIRE(dial.isAccessibilityFocused);
    REQUIRE([dial accessibilityPerformIncrement]);
    x.flush(); x.verify(macro1);
    REQUIRE(std::abs(x.getValue(macro1) - .47) < .000001);
    REQUIRE([dial.accessibilityValueDescription isEqualToString:@"47%"]);
    REQUIRE([dial accessibilityPerformDecrement]);
    x.flush(); x.verify(macro1);
    dial.accessibilityValue = @0.28;
    x.flush(); x.verify(macro1);
    REQUIRE(x.getValue(macro1) == .28);
    auto note = find(@"C#4");
    REQUIRE([note.accessibilityValue isEqual:@NO]);
    REQUIRE(find(@"A0") && find(@"C8") && [note accessibilityPerformPress]);
    REQUIRE(rms(play(x,{},3072,128,false),0,3072) > .0001);
    // AppKit can coalesce refreshes in an off-screen window. Observe the
    // held key before processing the timed release, even on a slow runner.
    auto pressed = [&] { return [note.accessibilityValueDescription isEqualToString:@"Pressed"]; };
    for (int i = 0; i < 24 && !pressed(); ++i) settle();
    REQUIRE(pressed() && [note.accessibilityValue isEqual:@YES]);
    for (int i = 0; i < 24 && pressed(); ++i) {
        settle();
        play(x,{},128,128,false);
    }
    REQUIRE(note.accessibilityParent == view && !note.accessibilityValueDescription);
    REQUIRE([note.accessibilityValue isEqual:@NO]);
    REQUIRE([find(@"Library") accessibilityPerformPress]);
    REQUIRE(!find(@"Colour") && !dial.isAccessibilityEnabled && ![dial accessibilityPerformIncrement]);
    REQUIRE(!find(@"Previous") && [find(@"Next") accessibilityPerformPress]);
    REQUIRE([find(@"Previous") accessibilityPerformPress]);
    // The starter has the same label and position in both lists. A stale
    // reference must not activate the row in a different listing.
    NSAccessibilityElement *starter = view.accessibilityChildren[1];
    REQUIRE([find(@"Keys") accessibilityPerformPress]);
    REQUIRE([starter.accessibilityLabel isEqual:[view.accessibilityChildren[1] accessibilityLabel]]);
    REQUIRE(!starter.accessibilityParent && ![starter accessibilityPerformPress]);
    REQUIRE([find(@"Keys").accessibilityValue boolValue]);
    auto row = (NSAccessibilityElement *)view.accessibilityChildren[2];
    REQUIRE([row accessibilityPerformPress]);
    x.flush();
    REQUIRE(!find(@"Close") && ![row accessibilityPerformPress]);
    REQUIRE(x.save() != initial);
    auto library = find(@"Library");
    REQUIRE(library);
    x.close();
    REQUIRE(!library.accessibilityParent && ![library accessibilityPerformPress]);
    REQUIRE(parent.subviews.count == 0 && x.load(initial));
    std::puts("AppKit accessibility labels, gestures, keys, pages and detachment passed.");
}

/// Use a window owned by the test and never send input to another app.
template<class Host>
void editor(Host &x, NSString *folder, NSString *name, Chunk initial) {
    REQUIRE(x.load(initial));
    NSWindow *window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,width,height)
                          styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
    window.releasedWhenClosed = NO;
    auto parent = window.contentView;
    accessiblePlayer(x, parent, initial);
    x.open((__bridge void *)parent);
    REQUIRE(parent.subviews.count == 1);
    NSView *view = parent.subviews.firstObject;
    auto send = [&](int px, int py, int kind) {
        auto type = kind == 0 ? NSEventTypeLeftMouseDown : kind == 1 ? NSEventTypeLeftMouseDragged : NSEventTypeLeftMouseUp;
        NSEvent *event = [NSEvent mouseEventWithType:type location:NSMakePoint(px,height - py)
            modifierFlags:0 timestamp:0 windowNumber:window.windowNumber context:nil eventNumber:0 clickCount:1 pressure:1.];
        if (kind == 0) [view mouseDown:event];
        else if (kind == 1) [view mouseDragged:event];
        else [view mouseUp:event];
    };
    playerEditor(x,initial,send,[&](bool bank) {
        settle();
        capture(view,folder,[name stringByAppendingString:bank ? @"-bank" : @"-player"]);
    });
    REQUIRE(parent.subviews.count == 0);
    [window close];
}
#else
/// Both scaled native windows use the same Rust hit areas.
template<class Host>
void editor(Host &x, const char *folder, const std::string &name, Chunk initial) {
    REQUIRE(x.load(initial));
    Parent host;
    uint32_t factor = 2;
    host.open(x,factor);
    if (!host.fits(factor)) {
        x.close();
        factor = 1;
        host.open(x,factor);
        REQUIRE(host.fits(factor));
    }
    auto send = [&](int px, int py, int kind) {
        host.send(x,kind == 0 ? Mouse::down : kind == 1 ? Mouse::drag : Mouse::up,px*int(factor),py*int(factor),false);
    };
#ifdef _WIN32
    if constexpr (std::is_same_v<Host,Clap>) {
        auto wantsEscape = [&] { return SendMessageW(host.child,WM_GETDLGCODE,VK_ESCAPE,0) & DLGC_WANTMESSAGE; };
        REQUIRE(!wantsEscape());
        send(472,31,0); send(472,31,2);
        REQUIRE(wantsEscape());
        SendMessageW(host.child,WM_KEYDOWN,VK_ESCAPE,0);
        REQUIRE(!wantsEscape());
        // Escape leaves focus on Library. Capture the same fresh view as VST3.
        x.close();
        host.open(x,factor);
        REQUIRE(host.fits(factor));
    }
#endif
    playerEditor(x,initial,send,[&](bool bank) {
        auto image = host.read(x,factor,bank);
        capture(image,folder,name + (bank ? "-bank" : "-player"),factor,bank);
    });
}
#endif
