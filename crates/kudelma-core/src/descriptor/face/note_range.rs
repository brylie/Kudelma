//! What a note range is worked out from (module-faces.md, The note range): a
//! band of notes on the whole MIDI range, and the last note with where it
//! went.

/// The note range of Note Split: the names of what it draws. Each is a port,
/// a parameter, or a display value of the module, which the registry checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoteRangeDraw {
    /// The pitch input.
    pub input: &'static str,
    /// The output for notes inside the range.
    pub output: &'static str,
    /// The parameters of the range's two ends, in semitones from middle C.
    pub ends: [&'static str; 2],
    /// The display value with the last note's pitch.
    pub note: &'static str,
    /// The display value with where that note went, a [`NoteRoute`].
    pub route: &'static str,
}

/// Where Note Split sent a note, and for a note outside a range, why. As a
/// display value it is its place in [`NoteRoute::ALL`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NoteRoute {
    /// No note yet.
    #[default]
    None,
    /// To Gate: it is inside both ranges.
    Gate,
    /// To Rest: its pitch is under the range.
    TooLow,
    /// To Rest: its pitch is over the range.
    TooHigh,
    /// To Rest: its velocity is under the range.
    TooSoft,
    /// To Rest: its velocity is over the range.
    TooLoud,
}

impl NoteRoute {
    /// Every route, in the order of their display values.
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::Gate,
        Self::TooLow,
        Self::TooHigh,
        Self::TooSoft,
        Self::TooLoud,
    ];

    /// Its display value.
    pub fn display(self) -> f32 {
        f32::from(self as u8)
    }

    /// The route a display value stands for; no note for any other value.
    pub fn from_display(value: f32) -> Self {
        Self::ALL
            .into_iter()
            .find(|route| (route.display() - value).abs() < 0.5)
            .unwrap_or_default()
    }
}
