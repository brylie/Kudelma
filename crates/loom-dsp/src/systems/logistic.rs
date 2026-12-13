//! The logistic map, `x → r x (1 − x)`: one line that settles, doubles its
//! period again and again, and turns chaotic as `r` rises (R. M. May,
//! "Simple Mathematical Models with Very Complicated Dynamics", *Nature* 261,
//! 1976). For `r` from 0 to 4 it maps 0 to 1 onto itself.

/// The logistic map's state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Logistic {
    x: f64,
}

impl Logistic {
    /// A map at `x0`, held in 0 to 1.
    #[inline]
    pub fn new(x0: f64) -> Self {
        Self {
            x: if x0.is_finite() { x0.clamp(0.0, 1.0) } else { 0.5 },
        }
    }

    /// The value now, from 0 to 1.
    #[inline]
    pub fn value(&self) -> f64 {
        self.x
    }

    /// One step with `r` held in 0 to 4, so the value stays in 0 to 1. An `r`
    /// that is not a finite number leaves the value as it is.
    #[inline]
    pub fn step(&mut self, r: f64) -> f64 {
        if r.is_finite() {
            let r = r.clamp(0.0, 4.0);
            self.x = (r * self.x * (1.0 - self.x)).clamp(0.0, 1.0);
        }
        self.x
    }
}

#[cfg(test)]
mod tests;
