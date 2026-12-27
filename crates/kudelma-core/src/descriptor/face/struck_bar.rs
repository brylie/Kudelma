//! How a struck bar looks from the side (module-faces.md, The body form, A
//! struck bar).

/// What a bar's face draws of the instrument it belongs to. The lengths and
/// the thicknesses are typical proportions, chosen for the picture and not
/// measured; the arch comes from the module's own modes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StruckBar {
    /// Its length, in percent of the face's plot.
    pub long: u8,
    /// Its thickness at its ends, in percent of the plot's height.
    pub thick: u8,
    /// How much of its thickness is cut away under its middle, in percent.
    pub arch: u8,
    /// Whether it is wood, drawn dark with a light outline, and not metal,
    /// drawn light.
    pub wood: bool,
    /// What stands under it.
    pub under: UnderBar,
}

/// What stands under a struck bar, which also says what holds it: cords
/// through a bar over a tube, and two supports under any other.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UnderBar {
    /// Nothing.
    #[default]
    Nothing,
    /// A wooden box, as long as the bar.
    Box,
    /// A tube, open at its top, with a disc in it that shuts it.
    Tube {
        /// Its width, in percent of the plot's.
        wide: u8,
        /// How far the disc leaves it open, in percent.
        open: u8,
        /// Whether a shaft turns the disc, so both always show. Without one
        /// the disc shows only while the tube is not all open.
        shaft: bool,
    },
}
