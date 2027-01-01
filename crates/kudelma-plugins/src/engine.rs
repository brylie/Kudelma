//! The event boundary is the sample immediately before a span of rendered audio.
use crate::controls as key;
use crate::keyboard::{FIRST, Keyboard, VOICES};
use crate::state::*;
use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};

const GUI: i16 = 16;
const FREE: i16 = -1;
pub(crate) const ON: i16 = 1;
pub(crate) const OFF: i16 = 0;
pub(crate) const CHOKE: i16 = 2;

/// The owner of a set of strings. Keep the identity through the decay.
#[derive(Copy, Clone)]
struct Owner {
    channel: i16,
    id: i32,
}
impl Owner {
    const EMPTY: Self = Self { channel: FREE, id: -1 };

    /// Address a specific key owner, or a wildcard host release.
    fn matches(self, channel: i16, id: i32) -> bool {
        self.channel != FREE
            && (channel == self.channel || channel == -1 && self.channel != GUI)
            && (id == -1 || id == self.id)
    }
}

/// A host note. Release and choke can include wildcard address fields.
#[derive(Clone, Copy)]
pub(crate) struct Event {
    pub(crate) kind: i16,
    pub(crate) key: i16,
    pub(crate) channel: i16,
    pub(crate) id: i32,
    pub(crate) velocity: f32,
}

/// One player's transient MIDI controls. Neither pitch nor the external
/// pedals should be written back into the saved instrument preset.
#[derive(Default)]
struct Performance {
    damper: f32,
    soft: f32,
    sostenuto: f32,
    bend: f32,
}

/// The audio thread owns this structure from activation to deactivation.
pub(crate) struct Engine {
    board: Keyboard,
    output: crate::rates::Output,
    owners: [Owner; VOICES],
    midi: Performance,
    controls: Params,
    fresh: bool,
    dirty: bool,
}

impl Engine {
    /// Allocate the entire keyboard outside processing.
    pub(crate) fn new(rate: f32) -> Self {
        let output = crate::rates::Output::new(rate);
        Self {
            board: Keyboard::new(rate * output.factor as f32),
            output,
            owners: [Owner::EMPTY; VOICES],
            midi: Performance::default(),
            controls: DEFAULT,
            fresh: true,
            dirty: true,
        }
    }

    /// Stop the strings and room. Preserve the host's parameter values.
    pub(crate) fn reset(&mut self, shared: &Shared) {
        self.board.clear();
        self.output.clear();
        self.midi = Performance::default();
        self.fresh = true;
        self.dirty = true;
        self.free_keys(shared);
        for pedal in &shared.pedals {
            pedal.store(0, Relaxed)
        }
    }

    /// Give up all key identities and their visual indicators.
    fn free_keys(&mut self, shared: &Shared) {
        self.owners.fill(Owner::EMPTY);
        for key in &shared.keys {
            key.store(0, Relaxed)
        }
    }

    /// Respond to automation before a strike or a new span, even at frame zero.
    fn sync(&mut self, s: &Shared) {
        let p = s.snapshot().unwrap_or(self.controls);
        if p == self.controls && !self.dirty {
            return;
        }
        if p[MODEL] != self.controls[MODEL] {
            self.output.clear();
            self.board.update(key::MODEL, p[MODEL] as f32);
            self.free_keys(s);
            self.fresh = true;
        }
        if p[BYPASS] != self.controls[BYPASS] {
            self.reset(s)
        }
        self.controls = p;
        self.dirty = false;
        // The middle of each trim keeps the player's chosen voicing.
        let [lid, hammer, bridge, room, action, bass] = key::voicing(p[MODEL] != 0., p[VOICING] != 0.);
        let damper = self.midi.damper.max(p[DAMPER] as f32);
        let soft = self.midi.soft.max(p[SOFT] as f32);
        s.pedals[0].store(damper.to_bits(), Release);
        s.pedals[1].store(soft.to_bits(), Release);
        s.pedals[2].store(self.midi.sostenuto.to_bits(), Release);
        self.board.update(key::SOSTENUTO, self.midi.sostenuto);
        for (index, value) in [
            (key::LID, trim(p[LID], lid)),
            (key::SUSTAIN, 100. * damper),
            (key::HARDNESS, trim(p[HAMMER], hammer)),
            (key::SOFT, 100. * soft),
            (key::RESONANCE, trim(p[RESONANCE], bridge)),
            (key::ACTION, trim(p[ACTION], action)),
            (key::ROOM, trim(p[ROOM], room) / 100.),
            (key::VOLUME, key::gain(p[LEVEL])),
            (key::BEND, self.midi.bend),
            (key::BASS, bass),
        ] {
            self.board.update(index, value);
        }
    }

    /// Consume view requests once per process call. The GUI cannot release
    /// a host note that has since taken ownership of the same key.
    pub(crate) fn begin(&mut self, s: &Shared) {
        self.board.motion = false;
        if s.panic.swap(false, AcqRel) {
            self.reset(s);
        }
        self.sync(s);
        if s.changed.swap(false, AcqRel) {
            for (index, msg) in s.pending.iter().enumerate() {
                let bits = msg.swap(0, Acquire);
                if bits == 0 {
                    continue;
                }
                let v = f32::from_bits(bits);
                let tap = Event {
                    kind: ON,
                    key: (index + FIRST) as i16,
                    channel: GUI,
                    id: -1,
                    velocity: v.abs(),
                };
                if tap.velocity > 0. {
                    self.note(s, tap);
                }
                if v.is_sign_negative() {
                    self.note(s, Event { kind: OFF, ..tap });
                }
            }
        }
    }

    /// Match note identity, including CLAP wildcards, before lifting any damper.
    pub(crate) fn note(&mut self, s: &Shared, event: Event) {
        let Event {
            kind,
            key,
            channel,
            id,
            velocity,
        } = event;
        if !(-1..=GUI).contains(&channel) || id < -1 {
            return;
        }
        self.sync(s);
        if self.controls[BYPASS] != 0. {
            return;
        }
        let single = (key as usize).wrapping_sub(FIRST);
        if single >= VOICES && key != -1 {
            return;
        }
        match kind {
            ON if single < VOICES && channel >= 0 && velocity.is_finite() => {
                let v = velocity.clamp(1. / 65536., 1.);
                self.owners[single] = Owner { channel, id };
                s.keys[single].store(v.to_bits(), Release);
                self.board.play(single + FIRST, v);
            }
            OFF | CHOKE => {
                let range = if key == -1 { 0..VOICES } else { single..single + 1 };
                for index in range {
                    if self.owners[index].matches(channel, id) {
                        if kind == CHOKE {
                            self.owners[index] = Owner::EMPTY;
                            self.board.choke(index);
                        } else {
                            self.board.play(index + FIRST, 0.);
                        }
                        s.keys[index].store(0, Release);
                    }
                }
            }
            _ => {}
        }
    }

    /// CLAP owns a note token until its strings fall silent or another strike wins.
    pub(crate) fn alive(&self, key: usize, channel: i16, id: i32) -> bool {
        let index = key.wrapping_sub(FIRST);
        index < VOICES && self.owners[index].matches(channel, id) && self.board.sounding(index)
    }

    /// Keep processing hidden strings and room returns when a fader is down.
    pub(crate) fn motion(&self) -> bool {
        self.board.motion
    }

    /// The special number 128 carries the normalised VST3 pitch wheel.
    pub(crate) fn controller(&mut self, s: &Shared, cc: u16, value: f32) {
        if !value.is_finite() {
            return;
        }
        let v = value.clamp(0., 1.);
        match cc {
            64 => self.midi.damper = v,
            67 => self.midi.soft = v,
            66 => self.midi.sostenuto = if v >= 0.5 { 1. } else { 0. },
            128 => self.midi.bend = 4. * v - 2.,
            120 => self.reset(s),
            121 => self.midi = Performance::default(),
            123 => self.note(
                s,
                Event {
                    kind: OFF,
                    key: -1,
                    channel: -1,
                    id: -1,
                    velocity: 0.,
                },
            ),
            _ => return,
        }
        self.dirty = true;
    }

    /// Return a pair of fixed planar buffers valid until the next engine call.
    pub(crate) fn render(&mut self, s: &Shared, count: usize) -> &[f32] {
        self.sync(s);
        if self.fresh && count > 0 {
            self.board.snap();
            self.fresh = false;
        }
        self.output.run(&mut self.board, count)
    }
}

/// Interpolate through the current physical setting at the centre of a knob.
fn trim(control: f64, relative: f32) -> f32 {
    let t = (control as f32) * 2. - 1.;
    relative + t * if t < 0. { relative } else { 100. - relative }
}
