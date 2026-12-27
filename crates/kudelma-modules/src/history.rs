//! What a module played in the last seconds, for a face with time across
//! (docs/design/module-faces.md, The shape form, Time across).

use kudelma_core::StateSink;

/// How many pictures a second a module gives its face.
const PICTURES: f32 = 60.0;

/// The last `N` kept points of what a module played, an even time apart. It
/// never allocates, so the audio thread fills it, and it never changes what
/// the module plays.
#[derive(Debug, Clone)]
pub(crate) struct History<const N: usize> {
    /// The kept points; `next` is the place of the oldest once it is full.
    points: [[f32; 2]; N],
    next: usize,
    held: usize,
    /// Frames from one kept point to the next.
    every: u32,
    /// Frames since the last kept point, less than `every`.
    since: u32,
    /// Frames since the last picture.
    unshown: u32,
    /// Frames from one picture to the next.
    pace: u32,
}

impl<const N: usize> History<N> {
    /// How many points one picture gives: the header, and the kept points.
    pub(crate) const POINTS: usize = N + 1;

    /// An empty history of the last `seconds`, for a face that draws them.
    pub(crate) fn new(seconds: f32, sample_rate: f32) -> Self {
        let every = (seconds * sample_rate / N as f32).round().max(1.0) as u32;
        Self {
            points: [[0.0; 2]; N],
            next: 0,
            held: 0,
            every,
            since: every - 1,
            unshown: 0,
            pace: (sample_rate / PICTURES).max(1.0) as u32,
        }
    }

    /// Counts one frame. True when its point is one to keep.
    #[inline]
    pub(crate) fn due(&mut self) -> bool {
        self.since += 1;
        let due = self.since >= self.every;
        if due {
            self.since = 0;
        }
        due
    }

    /// Keeps `point` and forgets the oldest.
    #[inline]
    pub(crate) fn keep(&mut self, point: [f32; 2]) {
        self.points[self.next] = point;
        self.next = (self.next + 1) % N;
        self.held = (self.held + 1).min(N);
    }

    /// Forgets it all, as after a reset: a line from the last place to the
    /// new one would show a way the system never went. The next frame is
    /// kept.
    pub(crate) fn clear(&mut self) {
        self.held = 0;
        self.since = self.every - 1;
    }

    /// Frames from now to the next kept point.
    pub(crate) fn ahead(&self) -> u32 {
        self.every - self.since
    }

    /// Frames from one kept point to the next.
    pub(crate) fn every(&self) -> u32 {
        self.every
    }

    /// Counts a block of `frames`, for the pace of the pictures.
    pub(crate) fn played(&mut self, frames: usize) {
        self.unshown = self.unshown.saturating_add(frames as u32);
    }

    /// Gives the start of a picture, when it is time for one: how far now is
    /// past the last kept point, as a share of the way to the next, then
    /// every kept point, oldest first. Before it is full, the missing ones
    /// come first and are not numbers. Returns false when it gave nothing.
    pub(crate) fn give(&mut self, sink: &mut StateSink<'_>) -> bool {
        if self.unshown < self.pace {
            return false;
        }
        self.unshown = 0;
        sink.point([self.since as f32 / self.every as f32, 0.0]);
        for _ in self.held..N {
            sink.point([f32::NAN; 2]);
        }
        for i in 0..self.held {
            sink.point(self.points[(self.next + N - self.held + i) % N]);
        }
        true
    }
}

/// How many steps ago each of `count` kept points was played, oldest first,
/// as a number of 0 or less, when now is `since` of a step past the newest.
pub(crate) fn ages(count: usize, since: f32) -> impl Iterator<Item = f32> {
    (0..count).map(move |i| -(since + (count - 1 - i) as f32))
}

#[cfg(test)]
mod tests;
