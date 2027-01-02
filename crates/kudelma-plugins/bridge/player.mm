// Window and input only. Drawing, hit testing, file selection and edits live in Rust.
#import <AppKit/AppKit.h>
#include "panel.hpp"
#include <memory>

// Both formats can be open at once in the same Objective-C runtime.
#ifdef KP_CLAP
#define KPPlayerView KudelmaClapPlayerView
#define KPPlayerElement KudelmaClapPlayerElement
#else
#define KPPlayerView KudelmaVstPlayerView
#define KPPlayerElement KudelmaVstPlayerElement
#endif

using namespace kudelma;
@class KPPlayerElement;

/// The host owns the parent window. One view owns the panel for one attachment.
@interface KPPlayerView : NSView
- (instancetype)initWithSurface:(Surface *)surface source:(KeySource)source;
- (void)shutdown;
- (BOOL)act:(PanelAction)action on:(KPPlayerElement *)element value:(double)value;
- (void)refresh;
- (void)blur;
- (BOOL)route:(Key)action fine:(BOOL)fine;
@end

#include "player_accessibility.hpp"

@implementation KPPlayerView {
    std::unique_ptr<Panel> _panel;
    KeySource _source;
    NSTimer *_timer;
    NSArray<KPPlayerElement *> *_elements;
    NSTimeInterval _tap;
}

/// Poll changed values on the UI thread, including during a mouse drag.
- (instancetype)initWithSurface:(Surface *)surface source:(KeySource)source {
    self = [super initWithFrame:NSMakeRect(0, 0, width, height)];
    if (self) {
        _panel = std::make_unique<Panel>(*surface);
        _source = source;
        self.hidden = YES;
        self.accessibilityElement = YES;
        self.accessibilityRole = NSAccessibilityGroupRole;
        self.accessibilityLabel = @"Kudelma Patch Player";
        __weak KPPlayerView *weak = self;
        _timer = [NSTimer timerWithTimeInterval:1. / 30 repeats:YES block:^(NSTimer *) {
            [weak refresh];
        }];
        [NSRunLoop.mainRunLoop addTimer:_timer forMode:NSRunLoopCommonModes];
    }
    return self;
}

/// AppKit measures in points. The pixel grid follows the attached display.
- (void)refresh {
    if (!_panel || self.hidden) return;
    _panel->scale = self.window.backingScaleFactor >= 1.5 ? 2 : 1;
    if (_tap && NSProcessInfo.processInfo.systemUptime >= _tap) [self endTap];
    if (_panel && _panel->refresh()) {
        self.needsDisplay = YES;
        if (_elements) [self updateElements];
    }
}

/// Build the tree on the first accessibility request. Keep element
/// identities while a dial moves, and detach stale rows on a page change.
- (void)updateElements {
    if (!_panel) return;
    NSMutableArray<KPPlayerElement *> *next = [NSMutableArray array];
    NSMutableArray<KPPlayerElement *> *changed = [NSMutableArray array];
    KPPlayerElement *focus = nil;
    for (uint32_t i = 0;; ++i) {
        auto item = _panel->item(i);
        if (item.role == PanelRole::end) break;
        NSString *name = [NSString stringWithUTF8String:item.label];
        KPPlayerElement *element = i < _elements.count ? _elements[i] : nil;
        if (!element || element.kind != item.role || element.listing != item.listing ||
            (item.role != PanelRole::text && ![element.accessibilityLabel isEqualToString:name])) {
            element = [KPPlayerElement new];
            element.ordinal = i;
            element.listing = item.listing;
            element.accessibilityParent = self;
            element.accessibilityElement = YES;
        }
        id previous = element.accessibilityValue;
        if (item.focused && !element.isAccessibilityFocused) focus = element;
        [element update:item name:name];
        if (previous && ![previous isEqual:element.accessibilityValue]) [changed addObject:element];
        [next addObject:element];
    }
    BOOL layout = ![_elements isEqualToArray:next];
    if (layout) {
        for (KPPlayerElement *element in _elements) {
            if (element.ordinal >= next.count || next[element.ordinal] != element) {
                element.accessibilityParent = nil;
                element.accessibilityEnabled = NO;
            }
        }
        _elements = [next copy];
        NSAccessibilityPostNotification(self, NSAccessibilityLayoutChangedNotification);
    }
    for (KPPlayerElement *element in changed)
        NSAccessibilityPostNotification(element, NSAccessibilityValueChangedNotification);
    if (focus) NSAccessibilityPostNotification(focus, NSAccessibilityFocusedUIElementChangedNotification);
}

- (NSArray *)accessibilityChildren {
    if (!_elements) [self updateElements];
    return _elements ?: @[];
}

/// Hit testing follows screen coordinates. A black key sits on top.
- (id)accessibilityHitTest:(NSPoint)point {
    KPPlayerElement *hit = nil;
    for (KPPlayerElement *item in self.accessibilityChildren) {
        if (!NSPointInRect(point, item.accessibilityFrame)) continue;
        if (!hit || item.accessibilityFrame.size.height < hit.accessibilityFrame.size.height) hit = item;
    }
    return hit ?: self;
}

/// A piano key activated by a screen reader has no mouse-up event.
- (void)endTap {
    if (_tap && _panel) {
        _tap = 0;
        _panel->release();
    }
}

- (BOOL)act:(PanelAction)action on:(KPPlayerElement *)element value:(double)value {
    if (!_panel || !self.window || self.hidden || element.ordinal >= _elements.count ||
        _elements[element.ordinal] != element) return NO;
    [self endTap];
    if (action == PanelAction::focus && ![self.window makeFirstResponder:self]) return NO;
    if (!_panel || !_panel->action(element.ordinal, action, value)) return NO;
    if (element.kind == PanelRole::pianoKey) _tap = NSProcessInfo.processInfo.systemUptime + 0.25;
    [self refresh];
    return YES;
}

/// Give Core Graphics its own immutable image. The Rust frame may be
/// replaced as soon as the next timer or event fires.
- (void)drawRect:(NSRect)dirty {
    (void)dirty;
    if (!_panel || !_panel->pixels) return;
    size_t w = _panel->cols(), h = _panel->rows();
    NSData *image = [NSData dataWithBytes:_panel->pixels length:w * h * 4];
    auto provider = CGDataProviderCreateWithCFData((__bridge CFDataRef)image);
    auto rgb = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    auto format = CGBitmapInfo(kCGImageAlphaNoneSkipFirst) | CGBitmapInfo(kCGBitmapByteOrder32Little);
    auto bitmap = CGImageCreate(w, h, 8, 32, w * 4, rgb, format, provider, nullptr, false, kCGRenderingIntentDefault);
    if (bitmap) {
        CGContextDrawImage(NSGraphicsContext.currentContext.CGContext, self.bounds, bitmap);
        CGImageRelease(bitmap);
    }
    CGColorSpaceRelease(rgb);
    CGDataProviderRelease(provider);
}

- (BOOL)acceptsFirstResponder { return YES; }
- (BOOL)acceptsFirstMouse:(NSEvent *)event { (void)event; return YES; }

- (BOOL)becomeFirstResponder {
    if (!_panel || ![super becomeFirstResponder]) return NO;
    _panel->enter(Focus::current);
    return YES;
}

- (BOOL)resignFirstResponder {
    [self blur];
    return [super resignFirstResponder];
}

/// Leaving the window can interrupt a gesture without sending mouseUp.
- (void)viewDidMoveToWindow {
    [super viewDidMoveToWindow];
    NSNotificationCenter *center = NSNotificationCenter.defaultCenter;
    [center removeObserver:self name:NSWindowDidResignKeyNotification object:nil];
    if (self.window) {
        [center addObserver:self selector:@selector(lostFocus:) name:NSWindowDidResignKeyNotification object:self.window];
        [self refresh];
    } else {
        [self blur];
    }
}

- (void)lostFocus:(NSNotification *)note { (void)note; [self blur]; }

- (void)blur {
    _tap = 0;
    if (_panel) _panel->blur();
}

/// Convert AppKit's lower-left coordinates to the panel's upper-left origin.
- (void)pointer:(NSEvent *)event press:(BOOL)press {
    if (!_panel) return;
    NSPoint pos = [self convertPoint:event.locationInWindow fromView:nil];
    int x = int(std::floor(pos.x)) * int(_panel->scale);
    int y = int(std::floor(height - pos.y)) * int(_panel->scale);
    if (press) _tap = 0;
    if (press) _panel->press(x, y, event.clickCount == 2);
    else _panel->move(x, y, (event.modifierFlags & NSEventModifierFlagShift) != 0);
    [self refresh];
}

- (void)mouseDown:(NSEvent *)event {
    [self.window makeFirstResponder:self];
    [self pointer:event press:YES];
}

- (void)mouseDragged:(NSEvent *)event { [self pointer:event press:NO]; }

- (void)mouseUp:(NSEvent *)event {
    (void)event;
    if (_panel) _panel->release();
    [self refresh];
}

/// VST3 routes actions through IPlugView. CLAP uses native key events.
- (BOOL)route:(Key)action fine:(BOOL)fine {
    if (!_panel || !self.window || self.hidden || !_panel->key(action, fine)) return NO;
    [self refresh];
    return YES;
}

- (void)keyDown:(NSEvent *)event {
    auto shortcuts = NSEventModifierFlagCommand | NSEventModifierFlagOption | NSEventModifierFlagControl;
    if (_source != KeySource::window || (event.modifierFlags & shortcuts)) {
        [super keyDown:event];
        return;
    }
    bool fine = (event.modifierFlags & NSEventModifierFlagShift) != 0;
    Key action;
    switch (event.keyCode) {
        case 48: action = fine ? Key::previous : Key::next; break;
        case 123: action = Key::less; break;
        case 124: action = Key::more; break;
        case 125: action = Key::down; break;
        case 126: action = Key::up; break;
        case 115: action = Key::minimum; break;
        case 119: action = Key::maximum; break;
        case 53: action = Key::cancel; break;
        case 36: case 49: case 76: action = Key::press; break;
        default: [super keyDown:event]; return;
    }
    if (![self route:action fine:fine]) [super keyDown:event];
}

/// Stop the timer and finish the gesture while the surface still exists.
- (void)shutdown {
    [_timer invalidate];
    [self removeFromSuperview];
    _panel.reset();
    for (KPPlayerElement *item in _elements) {
        item.accessibilityParent = nil;
        item.accessibilityEnabled = NO;
    }
    _elements = nil;
}
@end

namespace kudelma {
/// Hold the view until the host's matching close, even before attachment.
void *openView(Surface &surface, KeySource source) {
    if (!NSThread.isMainThread) return nullptr;
    KPPlayerView *view = [[KPPlayerView alloc] initWithSurface:&surface source:source];
    return (__bridge_retained void *)view;
}

/// A VST3 host forwards only the keys it leaves to the player.
bool keyView(void *view, Key action, bool fine) {
    return [(__bridge KPPlayerView *)view route:action fine:fine];
}

/// Return ownership to ARC after detaching the editor.
void closeView(void *view) {
    KPPlayerView *panel = (__bridge_transfer KPPlayerView *)view;
    [panel shutdown];
}

/// Embed without creating an application or a top-level window.
bool attachView(void *view, void *parent) {
    NSView *container = (__bridge NSView *)parent;
    if (!view || ![container isKindOfClass:NSView.class]) return false;
    [container addSubview:(__bridge KPPlayerView *)view];
    return true;
}

/// A hidden editor cannot keep a note or automation gesture held.
void showView(void *view, bool visible) {
    KPPlayerView *panel = (__bridge KPPlayerView *)view;
    panel.hidden = !visible;
    if (visible) [panel refresh];
    else [panel blur];
}
} // namespace kudelma
