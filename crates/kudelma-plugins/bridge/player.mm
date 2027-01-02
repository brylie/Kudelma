// Window and input only. Drawing, hit testing, file selection and edits live in Rust.
#import <AppKit/AppKit.h>
#include "panel.hpp"
#include <memory>

// Both formats can be open at once in the same Objective-C runtime.
#ifdef KP_CLAP
#define KPPlayerView KudelmaClapPlayerView
#else
#define KPPlayerView KudelmaVstPlayerView
#endif

using namespace kudelma;

/// The host owns the parent window. One view owns the panel for one attachment.
@interface KPPlayerView : NSView
- (instancetype)initWithSurface:(Surface *)surface source:(KeySource)source;
- (void)shutdown;
- (void)refresh;
- (void)blur;
- (BOOL)route:(Key)action fine:(BOOL)fine;
@end

@implementation KPPlayerView {
    std::unique_ptr<Panel> _panel;
    KeySource _source;
    NSTimer *_timer;
}

/// Poll changed values on the UI thread, including during a mouse drag.
- (instancetype)initWithSurface:(Surface *)surface source:(KeySource)source {
    self = [super initWithFrame:NSMakeRect(0, 0, width, height)];
    if (self) {
        _panel = std::make_unique<Panel>(*surface);
        _source = source;
        self.hidden = YES;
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
    if (_panel->refresh()) self.needsDisplay = YES;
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
    if (_panel) _panel->blur();
}

/// Convert AppKit's lower-left coordinates to the panel's upper-left origin.
- (void)pointer:(NSEvent *)event press:(BOOL)press {
    if (!_panel) return;
    NSPoint pos = [self convertPoint:event.locationInWindow fromView:nil];
    int x = int(std::floor(pos.x)) * int(_panel->scale);
    int y = int(std::floor(height - pos.y)) * int(_panel->scale);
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
