// Virtual controls owned by the Mac view. Rust supplies their logical
// bounds, labels, values, availability, focus and automation gestures.
#pragma once

/// AppKit can keep an element after its page or window disappears.
/// Its weak accessibility parent is cleared when that happens.
@interface KPPlayerElement : NSAccessibilityElement
@property(nonatomic) uint32_t ordinal;
@property(nonatomic) uint64_t listing;
@property(nonatomic) PanelRole kind;
- (void)update:(const PanelItem &)item name:(NSString *)name;
@end

@implementation KPPlayerElement

/// Only offer actions the item can actually perform.
- (BOOL)isAccessibilitySelectorAllowed:(SEL)selector {
    if (selector == @selector(accessibilityPerformIncrement) ||
        selector == @selector(accessibilityPerformDecrement) ||
        selector == @selector(setAccessibilityValue:))
        return self.isAccessibilityEnabled && _kind == PanelRole::dial;
    if (selector == @selector(accessibilityPerformPress))
        return self.isAccessibilityEnabled && _kind != PanelRole::text && _kind != PanelRole::dial;
    if (selector == @selector(setAccessibilityFocused:))
        return self.isAccessibilityEnabled && _kind != PanelRole::text && _kind != PanelRole::pianoKey;
    return [super isAccessibilitySelectorAllowed:selector];
}

/// The enclosing view checks that the current page still owns this item.
- (BOOL)send:(PanelAction)action value:(double)value {
    KPPlayerView *view = self.accessibilityParent;
    return self.isAccessibilityEnabled && [view act:action on:self value:value];
}

- (BOOL)accessibilityPerformPress { return [self send:PanelAction::press value:0]; }
- (BOOL)accessibilityPerformIncrement { return [self send:PanelAction::increment value:0]; }
- (BOOL)accessibilityPerformDecrement { return [self send:PanelAction::decrement value:0]; }

- (void)setAccessibilityValue:(id)value {
    if (_kind == PanelRole::dial && [value isKindOfClass:NSNumber.class])
        [self send:PanelAction::set value:[value doubleValue]];
}

- (void)setAccessibilityFocused:(BOOL)focused {
    if (focused) [self send:PanelAction::focus value:0];
}

/// AppKit converts parent coordinates to the current screen on demand.
- (void)update:(const PanelItem &)item name:(NSString *)name {
    _kind = item.role;
    self.accessibilityFrameInParentSpace = NSMakeRect(item.x, int(height) - item.y - item.h, item.w, item.h);
    self.accessibilityEnabled = item.enabled;
    self.accessibilityLabel = name;
    [super setAccessibilityFocused:item.focused];
    switch (_kind) {
        case PanelRole::text:
            self.accessibilityRole = NSAccessibilityStaticTextRole;
            [super setAccessibilityValue:name];
            break;
        case PanelRole::dial:
            self.accessibilityRole = NSAccessibilitySliderRole;
            self.accessibilityMinValue = @0;
            self.accessibilityMaxValue = @1;
            [super setAccessibilityValue:@(item.value)];
            self.accessibilityValueDescription = [NSString stringWithFormat:@"%.0f%%", item.value * 100.];
            break;
        case PanelRole::filter:
        case PanelRole::toggle:
            self.accessibilityRole = _kind == PanelRole::toggle ?
                NSAccessibilityCheckBoxRole : NSAccessibilityRadioButtonRole;
            [super setAccessibilityValue:@(item.value >= .5)];
            break;
        case PanelRole::pianoKey:
            // The view observes this value to notify clients on both edges.
            [super setAccessibilityValue:@(item.value != 0.)];
            self.accessibilityValueDescription = item.value ? @"Pressed" : nil;
            [[fallthrough]];
        case PanelRole::button:
            self.accessibilityRole = NSAccessibilityButtonRole;
            break;
        case PanelRole::end: break;
    }
}
@end
