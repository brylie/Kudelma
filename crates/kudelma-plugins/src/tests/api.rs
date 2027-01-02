//! Exercise the same entry points that both native adapters call.
use crate::{api::*, engine::*, keyboard::N, state::*};

/// A host may reject the rate, activate, stop, and activate again on the same instance.
#[test]
fn the_host_owns_one_engine_per_activation() {
    for rate in [f64::NAN, f64::INFINITY, -1., 999., 1_536_001.] {
        assert!(kp_activate(&Shared::new(), rate).is_null());
    }
    let raw = kp_new();
    // SAFETY: this test is the sole owner until kp_delete below.
    let shared = unsafe { &*raw };
    for rate in [1000., 8000., 44100., 96000.] {
        let handle = kp_activate(shared, rate);
        assert!(!handle.is_null());
        // SAFETY: the owner lends the live engine to one thread until kp_deactivate.
        let engine = unsafe { &mut *handle };
        kp_begin(engine, shared);
        kp_note(engine, shared, ON, 60, 3, 29, 0.8);
        assert_eq!(kp_held(shared, 60), 0.8);
        assert!(kp_alive(engine, 60, 3, 29));
        kp_controller(engine, shared, 64, 0.63, 0);
        let audio = kp_render(engine, shared, N as u32);
        // SAFETY: both planes contain N samples and no other call can overwrite them.
        let samples = unsafe { std::slice::from_raw_parts(audio, 2 * N) };
        for channel in samples.as_chunks::<N>().0 {
            assert!(channel.iter().all(|x| x.is_finite() && x.abs() <= 0.96));
            assert!(channel.iter().any(|x| x.abs() > 0.001));
        }
        assert!(kp_motion(engine));
        assert_eq!(kp_pedal(shared, 0), 0.63);
        kp_reset(engine, shared);
        assert!(!kp_motion(engine));
        assert_eq!(kp_held(shared, 60), 0.);
        assert_eq!(kp_pedal(shared, 0), 0.);
        kp_audition(shared, 33, 0.4);
        kp_begin(engine, shared);
        assert_eq!(kp_held(shared, 33), 0.4);
        kp_panic(shared);
        kp_begin(engine, shared);
        assert_eq!(kp_held(shared, 33), 0.);
        // SAFETY: all engine and audio borrows have ended. Return this activation once.
        unsafe { kp_deactivate(handle) };
    }
    // SAFETY: all engines are gone and the control pointer has no remaining users.
    unsafe { kp_delete(raw) };
}

/// Presets can move between instances. The on-wire field order is part of the format.
#[test]
fn state_is_portable_and_invalid_inputs_do_not_change_it() {
    let source = Shared::new();
    let dest = Shared::new();
    let mut chunk = [0; BYTES];
    let values = [1., 1., 0.21, 0.32, 0.43, 0.54, 0.65, 0.76, 0.87, 0.98, 1.];
    for (id, value) in values.into_iter().enumerate() {
        let id = id as u32;
        assert_eq!(kp_get(&source, id), kp_default(id));
        assert!(kp_set(&source, id, value));
        assert!(!kp_set(&source, id, f64::NAN));
    }
    assert!(source.save(&mut chunk));
    assert_eq!(&chunk[..8], b"KDPI\x01\x00\x0b\x00");
    for (slot, &word) in chunk[8..].as_chunks::<8>().0.iter().enumerate() {
        assert_eq!(word, values[slot].to_le_bytes());
    }
    assert!(dest.load(&chunk));
    assert_eq!(dest.snapshot(), Some(values));
    for position in [0, 4, 6] {
        let mut bad = chunk;
        bad[position] ^= 1;
        assert!(!dest.load(&bad));
    }
    for (position, value) in [(BYPASS, 0.5_f64), (LID, -0.5), (LEVEL, 1.1), (ACTION, f64::INFINITY)] {
        let mut bad = chunk;
        bad[8..].as_chunks_mut::<8>().0[position] = value.to_le_bytes();
        assert!(!dest.load(&bad));
    }
    assert_eq!(dest.snapshot(), Some(values));
    assert!(!kp_set(&dest, u32::MAX, 1.));
    assert_eq!(kp_get(&dest, u32::MAX), 0.);
    assert_eq!(kp_default(u32::MAX), 0.);
    assert!(kp_set(&dest, MODEL as u32, 0.49));
    assert!(kp_set(&dest, LEVEL as u32, 2.));
    assert_eq!(dest.get(MODEL), 0.);
    assert_eq!(dest.get(LEVEL), 1.);
}

/// Unknown notes and invalid controller values leave the host and editor silent.
#[test]
fn bad_addresses_are_ignored() {
    let s = Shared::new();
    let mut e = Engine::new(48000.);
    for (key, channel, id, velocity) in [
        (20, 0, 1, 1.),
        (109, 0, 1, 1.),
        (-1, 0, 1, 1.),
        (21, -1, 1, 1.),
        (60, 17, 1, 1.),
        (60, 0, -2, 1.),
        (108, 15, 2, f32::NAN),
    ] {
        kp_note(&mut e, &s, ON, key, channel, id, velocity);
    }
    kp_controller(&mut e, &s, 64, f32::NAN, 0);
    kp_controller(&mut e, &s, 999, 1., 0);
    kp_audition(&s, 109, 0.4);
    kp_audition(&s, 60, f32::NAN);
    kp_begin(&mut e, &s);
    assert_eq!(kp_pedal(&s, 0), 0.);
    assert_eq!(kp_pedal(&s, 3), 0.);
    assert_eq!(kp_held(&s, 1), 0.);
    assert_eq!(kp_held(&s, 60), 0.);
    assert!(!kp_alive(&e, u32::MAX, -1, -1));
    assert!(e.render(&s, N).iter().all(|x| *x == 0.));
    assert!(!kp_motion(&e));
}

/// A host that offers a short prefix, then reports end of stream or an error.
struct Stream {
    bytes: Chunk,
    cursor: usize,
    limit: usize,
    loading: bool,
    stopped: i64,
}

impl Stream {
    /// Transfer at most seven bytes on each visit through the private ABI.
    unsafe extern "C" fn step(ctx: *mut std::ffi::c_void, data: *mut u8, size: i32) -> i64 {
        // SAFETY: transfer lends this fixture and the call supplies a separate,
        // initialised slice of the preset for the duration of this step.
        let (s, buf) = unsafe {
            (
                &mut *ctx.cast::<Self>(),
                std::slice::from_raw_parts_mut(data, size as usize),
            )
        };
        let n = 7.min(buf.len()).min(s.limit - s.cursor);
        if n == 0 {
            return s.stopped;
        }
        let bytes = &mut s.bytes[s.cursor..s.cursor + n];
        if s.loading {
            buf[..n].copy_from_slice(bytes);
        } else {
            bytes.copy_from_slice(&buf[..n]);
        }
        s.cursor += n;
        n as i64
    }

    /// The callback is synchronous and the host retains the storage.
    fn transfer(&mut self, s: &Shared, loading: bool) -> bool {
        self.loading = loading;
        self.cursor = 0;
        // SAFETY: step sees only the live, exclusively borrowed fixture.
        unsafe { kp_stream(s, loading, std::ptr::from_mut(self).cast(), Self::step) }
    }
}

/// A failed, truncated or over-reported transfer never partly applies a preset.
#[test]
fn short_stream_transfers_are_atomic_at_every_byte() {
    let source = Shared::new();
    let dest = Shared::new();
    source.set(MODEL, 1.);
    source.set(LEVEL, 0.7896);
    let mut stream = Stream {
        bytes: [0; BYTES],
        cursor: 0,
        limit: BYTES,
        loading: false,
        stopped: 0,
    };
    assert!(stream.transfer(&source, false));
    assert_eq!(stream.cursor, BYTES);
    for stopped in [0, -1, i64::MAX] {
        stream.stopped = stopped;
        for limit in 0..BYTES {
            stream.limit = limit;
            assert!(!stream.transfer(&source, false));
            assert!(!stream.transfer(&dest, true));
            assert_eq!(dest.snapshot(), Some(DEFAULT));
        }
    }
    stream.limit = BYTES;
    assert!(stream.transfer(&dest, true));
    assert_eq!(dest.snapshot(), source.snapshot());
    stream.bytes[4] = 9;
    assert!(!stream.transfer(&dest, true));
    assert_eq!(dest.snapshot(), source.snapshot());
}
