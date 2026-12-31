//! The frame meter's messages: the Measure and Move camera switches, and a measured
//! run's frames and end (frame-meter.md).

use crate::{App, Message, bench};

impl App {
    /// Starts or stops measuring, or counts a frame.
    pub(crate) fn measure_message(&mut self, message: Message) {
        match message {
            Message::Measure(on) => {
                self.measuring = on;
                self.meter = bench::FrameMeter::default();
                if !on {
                    self.animating = false;
                }
            }
            Message::Animate(on) => {
                self.animating = on;
                if on {
                    self.measuring = true;
                }
                self.meter = bench::FrameMeter::default();
            }
            Message::Frame(now) => {
                self.meter.record(now);
                self.update_live_values(now);
                self.session.controller.collect_garbage();
                self.update_dropouts(now);
            }
            Message::BenchDone => self.quit = true,
            other => debug_assert!(false, "not the frame meter's: {other:?}"),
        }
    }
}
