//! Stereo pickups and early reflections feed a diffuse, eight-delay room.

/// A delay with one-pole loss. Reflection times are in seconds.
struct Wall {
    echo: Vec<f32>,
    at: usize,
    feedback: f32,
    low: f32,
    alpha: f32,
}
impl Wall {
    /// Tune the length, reflectivity and high frequency loss of one wall.
    fn new(rate: f32, ms: f32, t60: f32, cutoff: f32) -> Self {
        let n = (ms * 0.001 * rate).round() as usize | 1;
        Self {
            echo: vec![0.; n],
            at: 0,
            feedback: 10f32.powf(-3. * n as f32 / (rate * t60)),
            low: 0.,
            alpha: 1. - (-std::f32::consts::TAU * cutoff / rate).exp(),
        }
    }
    /// Return the oldest sample and reflect the new one.
    fn bounce(&mut self, x: f32) -> f32 {
        let y = self.echo[self.at];
        self.low += self.alpha * (x - self.low);
        if self.low.abs() < 1.0e-16 {
            self.low = 0.0;
        }
        self.echo[self.at] = if self.low.abs() < 1e-16 {
            0.
        } else {
            self.low * self.feedback
        };
        self.at += 1;
        if self.at == self.echo.len() {
            self.at = 0
        };
        y
    }
}
/// A lossless diffuser. It changes phase without notching out frequencies.
struct Scatter {
    line: Vec<f32>,
    at: usize,
    g: f32,
}
impl Scatter {
    /// Set the length and coefficient of one all-pass section.
    fn new(rate: f32, ms: f32, g: f32) -> Self {
        Self {
            line: vec![0.; (rate * ms * 0.001).round() as usize | 1],
            at: 0,
            g,
        }
    }
    /// Diffuse one sample with unit energy gain.
    fn tick(&mut self, x: f32) -> f32 {
        let a = self.line[self.at];
        let w = x - self.g * a;
        self.line[self.at] = if w.abs() < 1e-16 { 0. } else { w };
        self.at = (self.at + 1) % self.line.len();
        a + self.g * w
    }
}
/// A pair of distant pickups receives waves from different parts of the
/// board. Keep the low bass central. The extra pickup cancels in mono.
struct Field {
    cross: [Scatter; 4],
    low: f32,
    alpha: f32,
}
impl Field {
    /// Prepare the decorrelating filters for the side pickup.
    fn new(rate: f32) -> Self {
        Self {
            cross: [(0.73, -0.23), (1.6, 0.63), (2.93, 0.48), (5.27, -0.74)].map(|(ms, g)| Scatter::new(rate, ms, g)),
            low: 0.,
            alpha: 1. - (-std::f32::consts::TAU * 229. / rate).exp(),
        }
    }
    /// Return the difference between the two microphone positions.
    fn tick(&mut self, mid: f32) -> f32 {
        self.low += self.alpha * (mid - self.low);
        if self.low.abs() < 1.0e-16 {
            self.low = 0.0;
        }
        let mut x = mid - self.low;
        for q in &mut self.cross {
            x = q.tick(x);
        }
        0.53 * x
    }
}
/// Early energy scattered by the lid, floor and surrounding surfaces.
/// The scattered echoes lead into a longer, darker diffuse return.
pub(crate) struct Hall {
    early: [Wall; 6],
    walls: [Wall; 8],
    tail: [f32; 8],
    scatter: [Scatter; 4],
    air: f32,
    filter: f32,
    field: Field,
}
impl Hall {
    /// Set up a stereo room with eight late reflections.
    pub(crate) fn new(rate: f32) -> Self {
        Self {
            early: [8.17, 10.43, 14.61, 18.86, 22.37, 26.61].map(|ms| Wall::new(rate, ms, 0.57, 7400.)),
            walls: [21.57, 25.86, 30.23, 35.86, 39.12, 45.53, 53.01, 61.97].map(|ms| Wall::new(rate, ms, 2.14, 5290.)),
            tail: [0.; 8],
            air: 0.,
            filter: 1. - (-std::f32::consts::TAU * 4200. / rate).exp(),
            scatter: [(4.13, 0.6), (8.27, -0.55), (12.47, 0.35), (17.83, -0.66)]
                .map(|(ms, g)| Scatter::new(rate, ms, g)),
            field: Field::new(rate),
        }
    }
    /// Mix the late returns through a normalised Hadamard matrix.
    #[inline]
    pub(crate) fn room(&mut self, l: f32, r: f32) -> (f32, f32, f32) {
        let middle = (l + r) * 0.5;
        let side = (l - r) * 0.5;
        let width = self.field.tick(middle);
        self.air += self.filter * (middle - self.air);
        if self.air.abs() < 1e-16 {
            self.air = 0.;
        }
        let mut a = [0.; 6];
        for (i, value) in a.iter_mut().enumerate() {
            *value = self.early[i].bounce(if i % 2 == 0 { l + 0.5 * width } else { r - 0.5 * width });
        }
        let near_l = 0.49 * a[0] - 0.38 * a[3] + 0.34 * a[4] + 0.24 * a[5];
        let near_r = 0.49 * a[1] - 0.38 * a[2] + 0.34 * a[5] + 0.24 * a[4];
        let mut wash = self.air;
        for q in &mut self.scatter {
            wash = q.tick(wash);
        }
        let fed = [wash + side, wash - side, -a[0], a[1], a[3], -a[4], -near_r, near_l];
        let mut s = self.tail;
        for half in [1, 2, 4] {
            for j in (0..8).step_by(2 * half) {
                for k in j..j + half {
                    let (x, y) = (s[k], s[k + half]);
                    s[k] = x + y;
                    s[k + half] = x - y;
                }
            }
        }
        for (i, send) in fed.iter().enumerate() {
            self.tail[i] = self.walls[i].bounce(*send + s[(i + 3) % 8] * 0.35355338);
        }
        (near_l + 0.26 * s[1], near_r + 0.26 * s[6], width)
    }

    /// Empty the delay lines and filters without reallocating them.
    pub(crate) fn clear(&mut self) {
        for wall in self.walls.iter_mut().chain(self.early.iter_mut()) {
            wall.echo.fill(0.);
            wall.low = 0.;
            wall.at = 0;
        }
        for q in self.scatter.iter_mut().chain(self.field.cross.iter_mut()) {
            q.line.fill(0.);
            q.at = 0;
        }
        self.air = 0.;
        self.tail.fill(0.);
        self.field.low = 0.;
    }
}
