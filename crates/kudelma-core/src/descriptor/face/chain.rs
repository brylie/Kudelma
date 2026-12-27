//! What a chain face draws (module-faces.md, The chain form).

/// The most notes a chain face draws: as many as a Melody Chain register holds.
pub const CHAIN_NOTES: usize = 32;

/// What a chain face draws, decoded from a module's read-out: plain data,
/// so the app needs no module's word layout (module-faces.md, The chain
/// form).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainState {
    /// How many notes the register has, at most [`CHAIN_NOTES`].
    pub notes: usize,
    /// Each register note in cents from middle C, lowest first.
    pub cents: [i32; CHAIN_NOTES],
    /// The chance of each move out of the note now, in thousandths: the
    /// style and the learned moves together, as the pick used them.
    pub chances: [u16; CHAIN_NOTES],
    /// `counts[from][to]`: how many times note `to` was learned after note
    /// `from`. All 0 while the learned moves are set aside.
    pub counts: [[u16; CHAIN_NOTES]; CHAIN_NOTES],
    /// The note playing now, by its place in the register.
    pub now: Option<usize>,
    /// The note just heard while learning, until the next one.
    pub heard: Option<usize>,
    /// True while Learn is on.
    pub learning: bool,
    /// True when the last step found no scale note in the register.
    pub empty: bool,
}

impl Default for ChainState {
    /// An empty register with nothing playing.
    fn default() -> Self {
        Self {
            notes: 0,
            cents: [0; CHAIN_NOTES],
            chances: [0; CHAIN_NOTES],
            counts: [[0; CHAIN_NOTES]; CHAIN_NOTES],
            now: None,
            heard: None,
            learning: false,
            empty: false,
        }
    }
}
