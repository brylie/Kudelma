//! Phase Warp after 0.1.0: a drawn curve takes the place of the list Shape
//! (`docs/design/p2-modules.md`, Phase Warp patches from 0.1.0).

use super::OldModule;
use kudelma_core::SavedValue;

/// How far the old Skew moved its corner from the middle at an amount of 1.
const SKEW_RANGE: f32 = 7.0 / 16.0;

/// The old list Shape.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Bend,
    SCurve,
    Skew,
}

impl Shape {
    /// The shape that `saved` names, by its name or its place in the list. A
    /// file leaves out Bend, the default.
    fn of(saved: Option<SavedValue>) -> Self {
        match saved {
            Some(SavedValue::Choice(name)) if name == "S-curve" => Self::SCurve,
            Some(SavedValue::Choice(name)) if name == "Skew" => Self::Skew,
            Some(SavedValue::Number(place)) if place >= 1.5 => Self::Skew,
            Some(SavedValue::Number(place)) if place >= 0.5 => Self::SCurve,
            _ => Self::Bend,
        }
    }

    /// The curve that plays as this shape did at `amount`, as a file has it.
    /// A curve's positive bend lies above the straight line, and a positive
    /// amount started below it, so the bends have the other sign.
    fn curve(self, amount: f32) -> String {
        // From 0, so that no file has a bend of -0.0.
        let turned = 0.0 - amount;
        let points = match self {
            Self::Bend => format!("(0.0, 0.0, {turned:?})"),
            Self::SCurve => format!("(0.0, 0.0, {turned:?}), (0.5, 0.5, {amount:?})"),
            Self::Skew => format!("(0.0, 0.0, 0.0), ({:?}, 0.5, 0.0)", 0.5 + SKEW_RANGE * amount),
        };
        format!("Curve(points: [{points}, (1.0, 1.0, 0.0)])")
    }
}

/// Draws the old Shape as a curve and takes Shape out.
///
/// With one still Amount, the curve holds the old Amount and the new one is 1,
/// so the sound is the same. Otherwise the curve is the whole shape and each
/// Amount stays, which is near and not the same, so the player is told.
pub(super) fn change(module: &mut OldModule<'_>) {
    if module.has_data("curve") {
        return;
    }
    let shape = Shape::of(module.value("shape"));
    // It was 0 when the file has none. NaN counted as 0 too.
    let amount = module.value("amount").and_then(|value| value.number()).unwrap_or(0.0);
    let amount = if amount.is_nan() { 0.0 } else { amount.clamp(-1.0, 1.0) };
    let is_moved = module.is_moved("amount");
    let copies_differ = module.differs("amount");
    let shapes_differ = module.differs("shape");
    if is_moved || copies_differ {
        // Below 0 the new Amount turns the curve half round. That is the old
        // opposite bend and skew. An S-curve stays as it is, so it is drawn
        // for the side that the Amount is on.
        let is_below = shape == Shape::SCurve && amount < 0.0;
        module.set_data("curve", &shape.curve(if is_below { -1.0 } else { 1.0 }));
        module.fill("amount", 0.0);
    } else {
        module.set_data("curve", &shape.curve(amount));
        module.set("amount", 1.0);
    }
    module.remove("shape", "Shape");
    if is_moved {
        // A bend stays within a tenth of a cycle. The others can be further off.
        module.tell(if shape == Shape::Bend {
            "may sound a little different, because something moves its Amount."
        } else {
            "may sound different, because something moves its Amount."
        });
    }
    if copies_differ || shapes_differ {
        module.tell("may sound different in some copies, because they now share one curve.");
    }
}

#[cfg(test)]
mod tests;
