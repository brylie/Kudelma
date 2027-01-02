// Native Cocoa editor shared by both adapters. All methods run on the main thread.
#import <AppKit/AppKit.h>
#include <dlfcn.h>
#include "instrument.hpp"

// A host may open both formats at the same time. Cocoa class names are global.
#ifdef KP_CLAP
#define KPPanel KudelmaClapPianoView
#define KPTrim KudelmaClapPianoTrim
#define KPButton KudelmaClapPianoButton
#else
#define KPPanel KudelmaVstPianoView
#define KPTrim KudelmaVstPianoTrim
#define KPButton KudelmaVstPianoButton
#endif

namespace {
using namespace kudelma;

constexpr CGFloat hero = 158, keyTop = 296, keyHeight = 134, edge = 16;
constexpr CGFloat step = (width - 2 * edge) / 52.0;
constexpr unsigned ivory = 0xfff8ea, gold = 0xf0c782, grey = 0xc3cfcc;
constexpr NSInteger grandButton = 40, uprightButton = 41, warmButton = 42, deepButton = 43;
constexpr NSInteger resetButton = 44, stopButton = 45, bypassButton = 46;

/// Device-independent colours for the editor.
NSColor *color(unsigned rgb, CGFloat alpha = 1) {
    return [NSColor colorWithSRGBRed:((rgb >> 16) & 255) / 255.
                             green:((rgb >> 8) & 255) / 255.
                              blue:(rgb & 255) / 255. alpha:alpha];
}

/// A solid rounded surface with an optional hairline edge.
void box(NSRect r, CGFloat radius, NSColor *fill, NSColor *stroke = nil) {
    NSBezierPath *path = [NSBezierPath bezierPathWithRoundedRect:r xRadius:radius yRadius:radius];
    [fill setFill]; [path fill];
    if (stroke) { path.lineWidth = 0.8; [stroke setStroke]; [path stroke]; }
}

/// A gradient clipped exactly to a rounded button, key or dial.
void wash(NSRect r, CGFloat radius, NSArray<NSColor *> *colors, CGFloat angle = 90) {
    NSBezierPath *path = [NSBezierPath bezierPathWithRoundedRect:r xRadius:radius yRadius:radius];
    NSGradient *g = [[NSGradient alloc] initWithColors:colors];
    [g drawInBezierPath:path angle:angle];
}

/// Typography shared by the readouts and switches.
NSFont *font(CGFloat size, NSFontWeight weight = NSFontWeightRegular) {
    return [NSFont systemFontOfSize:size weight:weight];
}

/// Draw in a flipped view. The optional X anchor is the centre of a label.
void label(NSString *text, CGFloat x, CGFloat y, NSFont *face, NSColor *ink,
           bool centered = false, CGFloat tracking = 0.) {
    NSDictionary *attrs = @{NSFontAttributeName:face, NSForegroundColorAttributeName:ink,
                            NSKernAttributeName:@(tracking)};
    if (centered) x -= [text sizeWithAttributes:attrs].width / 2;
    [text drawAtPoint:NSMakePoint(x, y) withAttributes:attrs];
}

/// Read our own drawing from this bundle, without relying on the host's main bundle.
NSImage *plate(NSString *name) {
    Dl_info info{};
    if (!dladdr(reinterpret_cast<const void *>(&plate), &info)) return nil;
    NSString *bundle = [[@(info.dli_fname) stringByDeletingLastPathComponent] stringByDeletingLastPathComponent];
    NSString *path = [[bundle stringByAppendingPathComponent:@"Resources"] stringByAppendingPathComponent:name];
    return [[NSImage alloc] initWithContentsOfFile:path];
}

/// A real white-key sequence, including the two notes below the first C.
bool black(int key) {
    switch (key % 12) {
        case 1: case 3: case 6: case 8: case 10: return true;
        default: return false;
    }
}

/// Display concert note names with C4 for MIDI 60.
NSString *noteName(int key) {
    NSArray *names = @[@"C",@"C♯",@"D",@"E♭",@"E",@"F",@"F♯",@"G",@"A♭",@"A",@"B♭",@"B"];
    return [NSString stringWithFormat:@"%@%d", names[key % 12], key / 12 - 1];
}

/// A tap, key command or accessibility action is one complete host edit.
void gesture(Surface &s, uint32_t id, double value) {
    s.beginGesture(id);
    s.edit(id, value);
    s.endGesture(id);
}

/// Draw the open arc of a continuous trim from left to right.
void arc(CGFloat x, CGFloat y, CGFloat r, double amount, NSColor *ink) {
    if (amount <= 0.) return;
    auto path = [NSBezierPath bezierPath];
    [path appendBezierPathWithArcWithCenter:NSMakePoint(x, y) radius:r
                                startAngle:138 endAngle:138 + 264 * amount clockwise:NO];
    path.lineWidth = 2.2;
    path.lineCapStyle = NSLineCapStyleRound;
    [ink setStroke]; [path stroke];
}
} // namespace

/// Native buttons retain keyboard focus and accessibility actions.
@interface KPButton : NSButton
@end
@implementation KPButton
- (BOOL)isFlipped { return YES; }
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
#ifdef KP_VST3
- (BOOL)acceptsFirstResponder { return YES; }
// VST3 routes the keystroke through IPlugView after checking host shortcuts.
- (void)keyDown:(NSEvent *)event { [self.nextResponder keyDown:event]; }
#endif
- (void)drawRect:(NSRect)dirty {
    bool selected = self.state == NSControlStateValueOn;
    auto ink = selected ? gold : ivory;
    auto border = self.window.firstResponder == self ? gold : selected ? 0x9a8058 : 0x4d5653;
    auto fill = self.highlighted ? 0x55472f : selected ? 0x37362d : 0x141d1e;
    box(NSInsetRect(self.bounds, 0.7, 0.7), 5, color(fill, 0.95), color(border));
    label(self.title, NSMidX(self.bounds), NSMidY(self.bounds) - 7.6, font(12.5, NSFontWeightMedium), color(ink), true);
}
@end

/// Rotary trims and linear pedals share a real accessible NSSlider.
@interface KPTrim : NSSlider
@property(nonatomic, assign) Surface *surface;
@property(nonatomic, copy) NSString *caption;
@property(nonatomic) double external;
- (void)finishDrag;
@end

@implementation KPTrim {
    double _start;
    NSPoint _down;
    BOOL _dragging;
}
- (BOOL)isFlipped { return YES; }
- (BOOL)acceptsFirstResponder { return YES; }
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
- (BOOL)isPedal { return self.tag == damper || self.tag == soft; }
/// Announce both positions when the player's foot travels farther than
/// the saved pedal setting. The slider still edits only the saved value.
- (NSString *)accessibilityValueDescription {
    double value = self.doubleValue;
    if (self.isPedal && self.external > value + 0.001)
        return [NSString stringWithFormat:@"%.0f%%, saved %.0f%%", self.external * 100., value * 100.];
    return [NSString stringWithFormat:@"%.0f%%", value * 100.];
}
/// A discrete adjustment is one complete automation gesture.
- (BOOL)adjust:(double)value {
    if (!_surface || !std::isfinite(value)) return NO;
    [self finishDrag];
    self.doubleValue = std::clamp(value, 0., 1.);
    gesture(*_surface, uint32_t(self.tag), self.doubleValue);
    self.needsDisplay = YES;
    return YES;
}
/// Match the ordinary up-arrow step.
- (BOOL)accessibilityPerformIncrement { return [self adjust:kp_key_value(Key::more, uint32_t(self.tag), self.doubleValue, false)]; }
/// Match the ordinary down-arrow step.
- (BOOL)accessibilityPerformDecrement { return [self adjust:kp_key_value(Key::less, uint32_t(self.tag), self.doubleValue, false)]; }
- (void)sendValue:(double)value {
    self.doubleValue = std::clamp(value, 0., 1.);
    if (_surface) _surface->edit(uint32_t(self.tag), self.doubleValue);
    self.needsDisplay = YES;
}
- (void)finishDrag {
    if (_dragging && _surface) _surface->endGesture(uint32_t(self.tag));
    _dragging = NO;
}
- (BOOL)dragging { return _dragging; }
- (double)position:(NSEvent *)event {
    NSPoint p = [self convertPoint:event.locationInWindow fromView:nil];
    return (p.x - 9.) / (NSWidth(self.bounds) - 18.);
}
- (void)mouseDown:(NSEvent *)event {
    if (!_surface) return;
    [self.window makeFirstResponder:self];
    [self finishDrag];
    _down = [self convertPoint:event.locationInWindow fromView:nil];
    _start = self.doubleValue;
    if (event.clickCount == 2) {
        [self adjust:kp_default(uint32_t(self.tag))];
        return;
    }
    if (self.isPedal && _down.y < 24) {
        [self adjust:kp_key_value(Key::press, uint32_t(self.tag), _start, false)];
        return;
    }
    _dragging = YES;
    _surface->beginGesture(uint32_t(self.tag));
    if (self.isPedal) [self sendValue:[self position:event]];
}
- (void)mouseDragged:(NSEvent *)event {
    if (!_dragging || !_surface) return;
    NSPoint p = [self convertPoint:event.locationInWindow fromView:nil];
    bool fine = event.modifierFlags & NSEventModifierFlagShift;
    [self sendValue:self.isPedal ? [self position:event] :
             kp_drag(_start, p.x - _down.x, _down.y - p.y, fine)];
    // Switching to fine adjustment in the middle of a drag must
    // change the slope from here without jumping back to the start.
    _start = self.doubleValue;
    _down = p;
}
- (void)mouseUp:(NSEvent *)event { [self finishDrag]; }
- (void)keyDown:(NSEvent *)event {
#ifdef KP_CLAP
    if (!_surface) return;
    if (event.modifierFlags & (NSEventModifierFlagControl | NSEventModifierFlagOption |
                               NSEventModifierFlagCommand)) {
        [self.nextResponder keyDown:event];
        return;
    }
    Key action;
    switch (event.keyCode) {
        case 123: case 125: action = Key::less; break;
        case 124: case 126: action = Key::more; break;
        case 115: action = Key::minimum; break;
        case 119: action = Key::maximum; break;
        case 49: action = Key::press; break;
        default: [super keyDown:event]; return;
    }
    bool fine = event.modifierFlags & NSEventModifierFlagShift;
    [self adjust:kp_key_value(action, Param(self.tag), self.doubleValue, fine)];
#else
    [self.nextResponder keyDown:event];
#endif
}
- (void)drawRect:(NSRect)dirty {
    double v = self.doubleValue;
    NSRect b = self.bounds;
    if (self.window && self.window.firstResponder == self)
        box(NSInsetRect(b, 1, 1), 6, color(gold, 0.025), color(gold, 0.55));
    NSFont *digits = [NSFont monospacedDigitSystemFontOfSize:11 weight:NSFontWeightRegular];
    if (self.isPedal) {
        CGFloat start = 9, span = NSWidth(b) - 2 * start;
        double travel = std::max(v, self.external);
        label(self.caption, start, 4, font(13, NSFontWeightMedium), color(travel > 0 ? gold : ivory));
        NSString *readout = [NSString stringWithFormat:@"%.0f%%", travel * 100.];
        label(readout, NSWidth(b) - 26, 6, digits, color(gold), true);
        box(NSMakeRect(start, 33, span, 3.2), 1.6, color(0x53605e));
        if (travel > 0) box(NSMakeRect(start, 33, span * travel, 3.2), 1.6, color(gold));
        if (travel > v + 0.001)
            box(NSMakeRect(start + travel * span - 3.5, 31, 7, 7), 3.5, color(ivory));
        box(NSMakeRect(start + v * span - 6, 28.5, 12, 12), 6, color(gold), color(0x392c1f));
    } else {
        CGFloat x = NSMidX(b), y = 41;
        arc(x, y, 31, 1, color(0x525e5b));
        arc(x, y, 31, v, color(gold));
        box(NSMakeRect(x - 27, y - 25.5, 54, 54), 27, color(0, 0.56));
        wash(NSMakeRect(x - 26.5, y - 26.5, 53, 53), 26.5,
             @[color(0xffdfaa),color(0x847255),color(0x282620),color(0x78684d)], 57);
        wash(NSMakeRect(x - 24.7, y - 24.7, 49.4, 49.4), 24.7,
             @[color(0x535e5d),color(0x303838),color(0x171c1d)], 58);
        double a = (138. + v * 264.) * M_PI / 180.;
        NSBezierPath *needle = [NSBezierPath bezierPath];
        [needle moveToPoint:NSMakePoint(x + 14 * cos(a), y + 14 * sin(a))];
        [needle lineToPoint:NSMakePoint(x + 22 * cos(a), y + 22 * sin(a))];
        needle.lineCapStyle = NSLineCapStyleRound; needle.lineWidth = 2.1;
        [color(0xffdfa1) setStroke]; [needle stroke];
        label([NSString stringWithFormat:@"%.0f%%", 100. * v], x, 70, digits, color(gold), true);
        label(self.caption, x, 88, font(12.5, NSFontWeightMedium), color(ivory), true);
    }
}
@end

/// The surface draws the piano cabinet and the playable keyboard. Its timer
/// samples only scalar indicators, so a hidden editor costs no audio work.
@interface KPPanel : NSView
- (instancetype)initWithSurface:(Surface *)surface;
- (void)shutdown;
- (void)refresh;
- (void)endInteraction;
@end

@implementation KPPanel {
    Surface *_surface;
    NSImage *_grand, *_upright;
    NSTimer *_timer;
    NSMutableArray<KPButton *> *_buttons;
    NSMutableArray<KPTrim *> *_trims;
    NSRect _keys[128];
    float _pressure[128];
    int _touch;
    BOOL _shortScale, _deep, _bypassed, _sostenuto;
}
- (BOOL)isFlipped { return YES; }
- (BOOL)isOpaque { return YES; }
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }

- (void)addButton:(NSString *)title frame:(NSRect)rect tag:(NSInteger)tag tip:(NSString *)tip {
    KPButton *b = [[KPButton alloc] initWithFrame:rect];
    b.title = title; b.tag = tag; b.bordered = NO;
    b.buttonType = NSButtonTypeMomentaryChange;
    b.target = self; b.action = @selector(press:); b.toolTip = tip;
    [b setAccessibilityLabel:title]; [b setAccessibilityHelp:tip];
    [_buttons addObject:b];
    [self addSubview:b];
}
- (void)addTrim:(uint32_t)id frame:(NSRect)rect tip:(NSString *)tip {
    KPTrim *dial = [[KPTrim alloc] initWithFrame:rect];
    dial.surface = _surface; dial.tag = id;
    dial.caption = @(kp_name(id)); dial.minValue = 0.; dial.maxValue = 1.;
    dial.target = self; dial.action = @selector(valueChanged:);
    dial.doubleValue = kp_get(_surface->state, id);
    dial.toolTip = tip;
    [dial setAccessibilityLabel:dial.caption]; [dial setAccessibilityHelp:tip];
    [_trims addObject:dial];
    [self addSubview:dial];
}
- (instancetype)initWithSurface:(Surface *)surface {
    self = [super initWithFrame:NSMakeRect(0, 0, width, height)];
    if (!self) return nil;
    self.appearance = [NSAppearance appearanceNamed:NSAppearanceNameDarkAqua];
    _surface = surface;
    _grand = plate(@"grand.png"); _upright = plate(@"upright.png");
    _buttons = [NSMutableArray array]; _trims = [NSMutableArray array];
    _touch = -1;
    [self setAccessibilityLabel:@"Kudelma Pianos"];
    [self addButton:@"Grand" frame:NSMakeRect(26, 109, 78, 31) tag:grandButton
                 tip:@"Choose the concert grand. Changing piano stops the old strings."];
    [self addButton:@"Upright" frame:NSMakeRect(106, 109, 78, 31) tag:uprightButton
                 tip:@"Choose shorter strings and the more direct upright sound."];
    [self addButton:@"Warm" frame:NSMakeRect(203, 109, 67, 31) tag:warmButton
                 tip:@"Use the warm, clear voicing."];
    [self addButton:@"Deep" frame:NSMakeRect(272, 109, 67, 31) tag:deepButton
                 tip:@"Use softer felt, stronger bass and a more resonant room."];
    [self addButton:@"Reset" frame:NSMakeRect(619, 17, 58, 28) tag:resetButton
                 tip:@"Reset the six trims and both pedals. Keep the piano and voicing."];
    [self addButton:@"Silence" frame:NSMakeRect(681, 17, 64, 28) tag:stopButton
                 tip:@"Stop the strings and clear the room now."];
    [self addButton:@"Bypass" frame:NSMakeRect(749, 17, 65, 28) tag:bypassButton
                 tip:@"Silence the instrument until the next press."];
    const uint32_t ids[] = {lid, hammer, resonance, room, action, level};
    NSArray *tips = @[@"Open the lid for clearer upper harmonics.", @"Change the firmness of the next strike.",
        @"Adjust sympathetic string resonance.", @"Set the amount of reflected sound.",
        @"Set the sound of the hammer mechanism and keys.", @"Set the stereo output level."];
    for (int i = 0; i < 6; ++i)
        [self addTrim:ids[i] frame:NSMakeRect(12 + i * 95, 167, 95, 112) tip:tips[i]];
    [self addTrim:damper frame:NSMakeRect(604, 169, 211, 49)
              tip:@"Raise the dampers. Click the name to latch or drag below it for half pedal."];
    [self addTrim:soft frame:NSMakeRect(604, 226, 211, 49)
              tip:@"The grand shifts its action. The upright shortens hammer travel. Click the name or drag."];
    int white = 0;
    for (int key = 21; key <= 108; ++key) {
        CGFloat x = edge + step * white;
        if (!black(key)) {
            _keys[key] = NSMakeRect(x + 0.45, keyTop, step - 0.9, keyHeight);
            ++white;
        } else {
            CGFloat bias = (key % 12 == 1 || key % 12 == 6) ? -1.1 :
                           (key % 12 == 3 || key % 12 == 10) ? 1.1 : 0.;
            _keys[key] = NSMakeRect(x - step * 0.3 + bias, keyTop, step * 0.60, keyHeight * 0.61);
        }
    }
    [self refresh];
    return self;
}
- (void)valueChanged:(KPTrim *)dial {
    if (_surface && !dial.dragging) gesture(*_surface, uint32_t(dial.tag), dial.doubleValue);
}
- (void)press:(KPButton *)sender {
    if (!_surface) return;
    switch (sender.tag) {
        case grandButton: case uprightButton: gesture(*_surface, model, sender.tag == uprightButton); break;
        case warmButton: case deepButton: gesture(*_surface, voicing, sender.tag == deepButton); break;
        case bypassButton: gesture(*_surface, bypass, !_bypassed); break;
        case stopButton:
            [self releaseTouch];
            kp_panic(_surface->state);
            _surface->wake();
            break;
        case resetButton:
            for (auto id : {lid, hammer, resonance, room, action, level, damper, soft})
                gesture(*_surface, id, kp_default(id));
            break;
    }
    [self refresh];
}
- (void)refresh {
    if (!_surface) return;
    Shared *s = _surface->state;
    BOOL upright = kp_get(s, model) >= 0.5;
    BOOL deep = kp_get(s, voicing) >= 0.5;
    BOOL muted = kp_get(s, bypass) >= 0.5;
    BOOL captured = kp_pedal(s, 2) >= 0.5;
    if (captured != _sostenuto) {
        _sostenuto = captured;
        [self setNeedsDisplayInRect:NSMakeRect(0, 434, width, height - 434)];
    }
    if (_shortScale != upright || _deep != deep || muted != _bypassed) {
        _shortScale = upright; _deep = deep; _bypassed = muted;
        self.needsDisplay = YES;
    }
    for (KPButton *b in _buttons) {
        BOOL selected = (b.tag == (_shortScale ? uprightButton : grandButton)) ||
                        (b.tag == (_deep ? deepButton : warmButton)) ||
                        (b.tag == bypassButton && _bypassed);
        auto state = selected ? NSControlStateValueOn : NSControlStateValueOff;
        if (b.state != state) { b.state = state; b.needsDisplay = YES; }
    }
    for (KPTrim *t in _trims) {
        double value = kp_get(s, uint32_t(t.tag));
        if (!t.dragging && value != t.doubleValue) { t.doubleValue = value; t.needsDisplay = YES; }
        if (t.tag == soft) {
            NSString *name = _shortScale ? @"Soft pedal" : @"Una corda";
            if (![t.caption isEqualToString:name]) {
                t.caption = name; [t setAccessibilityLabel:name]; t.needsDisplay = YES;
            }
        }
        if (t.isPedal) {
            double external = kp_pedal(s, t.tag == damper ? 0 : 1);
            if (t.external != external) { t.external = external; t.needsDisplay = YES; }
        }
    }
    for (int key = 21; key <= 108; ++key) {
        float v = kp_held(s, key);
        if (_pressure[key] == v) continue;
        _pressure[key] = v;
        [self setNeedsDisplayInRect:NSInsetRect(_keys[key], -4, -5)];
        [self setNeedsDisplayInRect:NSMakeRect(0, 434, width, height - 434)];
    }
}
- (void)viewDidMoveToWindow {
    [super viewDidMoveToWindow];
    [_timer invalidate]; _timer = nil;
    if (self.window && _surface) {
        __weak KPPanel *weak = self;
        _timer = [NSTimer timerWithTimeInterval:1.0/30.0 repeats:YES block:^(NSTimer * _Nonnull) {
            KPPanel *panel = weak;
            if (panel && !panel.hiddenOrHasHiddenAncestor) [panel refresh];
        }];
        _timer.tolerance = 1.0/120.0;
        [NSRunLoop.mainRunLoop addTimer:_timer forMode:NSRunLoopCommonModes];
    } else [self endInteraction];
}
- (void)endInteraction {
    [self releaseTouch];
    for (KPTrim *dial in _trims) [dial finishDrag];
}
- (void)shutdown {
    [_timer invalidate]; _timer = nil;
    [self releaseTouch];
    for (KPTrim *dial in _trims) { [dial finishDrag]; dial.surface = nullptr; }
    _surface = nullptr;
    [self removeFromSuperview];
}
- (void)releaseTouch {
    if (_touch >= 0 && _surface) {
        kp_audition(_surface->state, uint32_t(_touch), 0.);
        _surface->wake();
    }
    _touch = -1;
}
- (void)tryKey:(NSEvent *)event {
    if (!_surface || _bypassed) return;
    NSPoint pos = [self convertPoint:event.locationInWindow fromView:nil];
    int hit = -1;
    for (bool dark : {true, false}) {
        for (int key = 21; key <= 108; ++key) {
            if (black(key) == dark && NSPointInRect(pos, _keys[key])) { hit = key; break; }
        }
        if (hit >= 0) break;
    }
    if (hit == _touch) return;
    [self releaseTouch];
    if (hit < 0) return;
    _touch = hit;
    float velocity = 0.17f + 0.82f * (pos.y - keyTop) / NSHeight(_keys[hit]);
    kp_audition(_surface->state, uint32_t(hit), velocity);
    _surface->wake();
}
- (void)mouseDown:(NSEvent *)event { [self tryKey:event]; }
- (void)mouseDragged:(NSEvent *)event { [self tryKey:event]; }
- (void)mouseUp:(NSEvent *)event { [self releaseTouch]; }

- (void)drawCabinet {
    NSRect rect = NSMakeRect(0, 0, width, hero);
    NSImage *photo = _shortScale ? _upright : _grand;
    [photo drawInRect:rect fromRect:NSZeroRect operation:NSCompositingOperationSourceOver
             fraction:1 respectFlipped:YES hints:nil];
    NSBezierPath *mark = [NSBezierPath bezierPath];
    [mark moveToPoint:NSMakePoint(28, 33)];
    [mark lineToPoint:NSMakePoint(28, 29)];
    [mark curveToPoint:NSMakePoint(35, 29) controlPoint1:NSMakePoint(28, 24.5) controlPoint2:NSMakePoint(35, 24.5)];
    [mark lineToPoint:NSMakePoint(35, 36)];
    [mark curveToPoint:NSMakePoint(42, 36) controlPoint1:NSMakePoint(35, 41) controlPoint2:NSMakePoint(42, 41)];
    [mark lineToPoint:NSMakePoint(42, 25)];
    [mark curveToPoint:NSMakePoint(49, 25) controlPoint1:NSMakePoint(42, 20) controlPoint2:NSMakePoint(49, 20)];
    [mark lineToPoint:NSMakePoint(49, 33)];
    [mark curveToPoint:NSMakePoint(56, 33) controlPoint1:NSMakePoint(49, 38) controlPoint2:NSMakePoint(56, 38)];
    [mark lineToPoint:NSMakePoint(56, 29)];
    mark.lineWidth = 2.5; mark.lineCapStyle = NSLineCapStyleRound;
    [color(gold) setStroke]; [mark stroke];
    label(@"Kudelma", 65, 20, font(17.5, NSFontWeightSemibold), color(ivory), false, -0.5);
    NSFont *book = [NSFont fontWithName:@"Baskerville" size:49] ?: font(43);
    NSFont *italic = [NSFont fontWithName:@"Baskerville-Italic" size:49] ?: book;
    NSString *firstWord = _shortScale ? @"Upright" : @"Concert";
    NSString *secondWord = _shortScale ? @"Piano" : @"Grand";
    CGFloat a = [firstWord sizeWithAttributes:@{NSFontAttributeName:book, NSKernAttributeName:@(-1.5)}].width;
    label(firstWord, 25, 45, book, color(ivory), false, -1.5);
    label(secondWord, 35 + a, 45, italic, color(ivory), false, -1.5);
}
- (void)drawWhite:(int)key {
    NSRect r = _keys[key];
    BOOL held = _pressure[key] > 0;
    if (held) r.size.height -= 2.6;
    wash(r, 1.8, held ? @[color(0xae8a56),color(0xffdb94),color(0xe4ac5c)] :
        @[color(0xb1a78f),color(0xfaf5e9),color(0xfffdf4),color(0xf5f0e2),color(0xbcb19c)], held ? 90 : 0);
    box(NSMakeRect(NSMinX(r), NSMaxY(r) - 3.2, NSWidth(r), 3.), 1.5, color(held ? 0x996421 : 0x9d8f78, 0.62));
    if (key % 12 == 0)
        label(noteName(key), NSMidX(r), NSMaxY(r) - 20, font(8.5, NSFontWeightMedium), color(0x736855), true);
}
- (void)drawBlack:(int)key {
    NSRect r = _keys[key];
    BOOL held = _pressure[key] > 0;
    if (held) r.size.height -= 2.;
    box(NSOffsetRect(NSInsetRect(r, -1.4, -1.4), 0.7, 2.), 2.9, color(0x000000, 0.25));
    box(r, 1.9, color(0x050607));
    NSRect surface = NSInsetRect(r, 0.7, 0.4);
    surface.size.height -= 5.2;
    wash(surface, 1.1, held ? @[color(0x2a2119),color(0x865431),color(0xf2bc70)] :
        @[color(0x424547),color(0x222326),color(0x121416),color(0x17191a),color(0x3c3e40)], held ? 90 : 0);
    box(NSMakeRect(NSMinX(r) + 1, NSMaxY(r) - 5.4, NSWidth(r) - 2, 1.1), 0.5, color(held ? gold : 0x545353));
    box(NSMakeRect(NSMinX(r) + 1, NSMaxY(r) - 4.2, NSWidth(r) - 2, 2), 0.8, color(0x232424));
}
- (void)drawRect:(NSRect)dirty {
    [color(0x101719) setFill]; NSRectFill(dirty);
    if (NSMinY(dirty) < hero) [self drawCabinet];
    if (NSMinY(dirty) < keyTop && NSMaxY(dirty) >= hero) {
        wash(NSMakeRect(0, hero, width, 130), 0, @[color(0x242d2d),color(0x171f20)]);
        box(NSMakeRect(0, hero, width, 1.3), 0, color(0xaf9461, 0.65));
        box(NSMakeRect(592, 178, 1, 92), 0, color(0x4b5553));
        wash(NSMakeRect(edge, 288, width - edge * 2, 8), 0,
            @[color(0xe4b069),color(0x2f1512),color(0xa12434),color(0x520611)]);
    }
    if (NSMaxY(dirty) >= keyTop && NSMinY(dirty) < keyTop + keyHeight + 4) {
        for (int k = 21; k <= 108; ++k)
            if (!black(k) && [self needsToDrawRect:_keys[k]]) [self drawWhite:k];
        for (int k = 21; k <= 108; ++k)
            if (black(k) && [self needsToDrawRect:NSInsetRect(_keys[k], -4, -5)]) [self drawBlack:k];
        wash(NSMakeRect(edge, keyTop, width - edge * 2, 16), 0, @[color(0, 0.5),color(0, 0.)]);
    }
    if (NSMaxY(dirty) >= 434) {
        NSMutableArray *held = [NSMutableArray array];
        for (int k = 21; k <= 108; ++k) if (_pressure[k] > 0) [held addObject:noteName(k)];
        NSString *left = @"Play near the front of a key for a stronger strike";
        if (held.count > 0)
            left = held.count > 10 ? [NSString stringWithFormat:@"%ld keys down", long(held.count)] :
                    [held componentsJoinedByString:@"   "];
        if (_sostenuto) left = held.count ? [@"Sostenuto   ·   " stringByAppendingString:left] : @"Sostenuto";
        if (_bypassed) left = @"Bypassed   ·   Press Bypass to play again";
        label(left, 17, 439, font(11.5), color(held.count || _bypassed ? gold : grey));
        label(@"Shift for fine control     ·     Double-click to reset", 562, 439, font(11.5), color(grey));
    }
}
@end

namespace kudelma {
/// Keep the Cocoa object alive between the two explicit host callbacks.
void *openView(Surface &surface, KeySource) {
    if (!NSThread.isMainThread) return nullptr;
    KPPanel *view = [[KPPanel alloc] initWithSurface:&surface];
    view.hidden = YES;
    return (__bridge_retained void *)view;
}

/// Follow the editor's control order and leave shortcuts outside it to the host.
bool keyView(void *opaque, Key action, bool fine) {
    KPPanel *panel = (__bridge KPPanel *)opaque;
    if (!panel.window || panel.hidden) return false;
    auto controls = panel.subviews;
    NSResponder *responder = panel.window.firstResponder;
    NSUInteger index = [controls indexOfObjectIdenticalTo:(id)responder];
    if (action == Key::cancel) return false;
    if (action == Key::next || action == Key::previous) {
        NSInteger step = action == Key::next ? 1 : -1;
        NSInteger start = step > 0 ? -1 : NSInteger(controls.count);
        NSInteger next = (index == NSNotFound ? start : NSInteger(index)) + step;
        if (next < 0 || NSUInteger(next) >= controls.count) return false;
        return [panel.window makeFirstResponder:controls[next]];
    }
    if (index == NSNotFound) return false;
    if ([responder isKindOfClass:KPTrim.class]) {
        KPTrim *dial = (KPTrim *)responder;
        return [dial adjust:kp_key_value(action, Param(dial.tag), dial.doubleValue, fine)];
    }
    if (action != Key::press || ![responder isKindOfClass:KPButton.class]) return false;
    [(KPButton *)responder performClick:nil];
    return true;
}

/// Stop timers and pending gestures before releasing the controls.
void closeView(void *opaque) {
    KPPanel *panel = (__bridge_transfer KPPanel *)opaque;
    [panel shutdown];
}

/// Attach to the supplied host view without creating a window or an application.
bool attachView(void *opaque, void *parent) {
    KPPanel *panel = (__bridge KPPanel *)opaque;
    NSView *container = (__bridge NSView *)parent;
    if (!panel || ![container isKindOfClass:NSView.class]) return false;
    [container addSubview:panel];
    return true;
}

/// Hosts can hide the existing view without destroying its parameter controls.
void showView(void *opaque, bool visible) {
    KPPanel *panel = (__bridge KPPanel *)opaque;
    if (visible) [panel refresh];
    else [panel endInteraction];
    panel.hidden = !visible;
}
} // namespace kudelma
