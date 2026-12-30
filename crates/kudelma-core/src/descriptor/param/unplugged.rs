//! What an input plays with no cable, and what a cable there does (ADR-0066, ADR-0078).

use super::ParamSpec;

/// What a cable in an input does when a mode picks the input's unplugged
/// source (ADR-0066).
const MODE_CABLED: &str = "drives the module in every mode";

/// What an input plays with no cable: by the choice of a mode parameter
/// (ADR-0066), such as an LFO that runs at its rate in Hertz, or set
/// by a parameter with no choices (ADR-0078), such as the Ring
/// Modulator's own sine at its Frequency. Build it with
/// [`ParamSpec::unplugged`] or [`ParamSpec::sets_unplugged`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Unplugged {
    /// The input's name.
    pub input: &'static str,
    /// For each choice, from the first: what the module plays with no
    /// cable, in words that follow "Not connected, ", such as "runs at the
    /// rate". Empty where the input reads its default. A name in braces is a
    /// parameter of the module, and reads as its value, or as the name of its
    /// choice: "one turn in {length}" says "one turn in 2 bars". One entry on a
    /// parameter with no choice names ([`ParamSpec::sets_unplugged`]).
    pub plays: &'static [&'static str],
    /// What a cable in `input` does, in words that follow "Connected, ":
    /// "drives the module in every mode" for a mode
    /// ([`ParamSpec::unplugged`], ADR-0066), or the parameter's own words,
    /// such as "replaces the own sine" (ADR-0078).
    pub cabled: &'static str,
    /// Short reason shown in place of a choice while a cable leads it.
    pub cabled_label: Option<&'static str>,
    /// The other inputs and parameters, by name, that a cable in `input`
    /// leaves unused, such as an LFO's rate. The mode parameter itself is
    /// always one.
    pub unused: &'static [&'static str],
}

impl ParamSpec {
    /// Says what `input` plays while unplugged under each choice of this
    /// parameter, one entry per choice, empty where the input reads its
    /// default (ADR-0066). `unused` names the other inputs and parameters
    /// a cable in `input` leaves unused. The inspector, the port's hover
    /// text, and the screen reader say both. The registry refuses an input
    /// the module does not have, a parameter without choice names, a count
    /// that does not match them, and an unused name the module does not
    /// have.
    pub const fn unplugged(
        mut self,
        input: &'static str,
        plays: &'static [&'static str],
        unused: &'static [&'static str],
    ) -> Self {
        self.options.unplugged = Some(Unplugged {
            input,
            plays,
            cabled: MODE_CABLED,
            cabled_label: None,
            unused,
        });
        self
    }

    /// What a cable in the input of [`ParamSpec::unplugged`] does, in words
    /// that follow "Connected, ", for a choice that is no mode, such as a
    /// loop switch. Call it after that one.
    pub const fn cable_does(mut self, words: &'static str) -> Self {
        if let Some(mut unplugged) = self.options.unplugged {
            unplugged.cabled = words;
            self.options.unplugged = Some(unplugged);
        }
        self
    }

    /// Use short words in place of the usual cable explanation when
    /// something else leads this choice, for example "Led by Lungs".
    pub const fn cabled_label(mut self, words: &'static str) -> Self {
        if let Some(mut unplugged) = self.options.unplugged {
            unplugged.cabled_label = Some(words);
            self.options.unplugged = Some(unplugged);
        }
        self
    }

    /// Says what `input` plays while unplugged, for a parameter with no
    /// choice names that sets that source, such as the Ring Modulator's
    /// Frequency, which sets its own sine (ADR-0078). `plays` has one
    /// entry, in words that follow "Not connected, ", such as "plays its
    /// own sine". `cabled` says what a cable does, in words that follow
    /// "Connected, ", such as "replaces the own sine". `unused` names the
    /// other inputs and parameters a cable leaves unused; this parameter
    /// is always one. The registry refuses an input the module does not
    /// have, a parameter with choice names, a `plays` that is not one
    /// entry, empty words, and an unused name the module does not have.
    pub const fn sets_unplugged(
        mut self,
        input: &'static str,
        plays: &'static [&'static str],
        cabled: &'static str,
        unused: &'static [&'static str],
    ) -> Self {
        self.options.unplugged = Some(Unplugged {
            input,
            plays,
            cabled,
            cabled_label: None,
            unused,
        });
        self
    }
}
