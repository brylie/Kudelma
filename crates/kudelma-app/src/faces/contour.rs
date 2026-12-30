//! A contour face's picture and words, from its module's parameters and
//! its `place` display value (module-faces.md, The contour form).

use super::FaceReadings;
use kudelma_canvas::{ContourLive, ContourPicture, FaceCurve, FacePicture, FaceValue, HandlePlace, RepeatPicture};
use kudelma_core::{
    Contour, ContourAxis, ContourPart, FaceDraw, FaceSpec, MAX_VOICE_VALUES, ModuleDescriptor, ModuleId, Node,
};

/// The first read index of a contour face's voice lights: voice `n` (from
/// 0) is read `VOICE_READS + n`, and the count is read
/// `VOICE_READS + MAX_VOICE_VALUES` (telemetry.md, Voice values). Far past
/// any face's own reads.
pub(crate) const VOICE_READS: usize = 1000;

/// The first read index of the second value of each voice, for a face whose
/// module publishes two: voice `n` (from 0) is read `SECOND_READS + n`.
pub(crate) const SECOND_READS: usize = VOICE_READS + MAX_VOICE_VALUES + 1;

/// The second display a face reads from each voice, for a module that
/// publishes two: the height of a contour's dot, or the time a slide needs.
pub(crate) fn second_reads(face: &FaceSpec, d: &ModuleDescriptor) -> Option<usize> {
    let name = match face.draws {
        FaceDraw::Contour(draw) => draw.height?,
        // How long each voice still slides.
        FaceDraw::Slides(draw) => draw.left,
        _ => return None,
    };
    d.display_index(name)
}

/// The display a face reads from each voice, when the module publishes it
/// for each voice: a contour's `place`, a waveform's note, or a level
/// curve's level.
pub(crate) fn voice_reads(face: &FaceSpec, d: &ModuleDescriptor) -> Option<usize> {
    let name = match face.draws {
        FaceDraw::Contour(draw) => draw.place,
        // A waveform face reads each voice's pitch, for its notes.
        FaceDraw::Waveform(draw) => draw.notes?,
        // A level curve has a dot for each voice, at its level.
        FaceDraw::LevelCurve(draw) => draw.level,
        // Slide rows have a dot for each, where it is on its way.
        FaceDraw::Slides(draw) => draw.gap,
        _ => return None,
    };
    let index = d.display_index(name)?;
    (d.displays[index].kind == kudelma_core::DisplayKind::Voices).then_some(index)
}

/// Points across each bent stage: enough that a bend reads as a curve at
/// the largest face, and few enough that a face builds quickly.
const POINTS_PER_STAGE: usize = 24;

/// The contour at the `live` parameter values, laid on the axis of the set
/// ones, `set`, so the two lines share their time scale: what the face draws
/// dashed while a parameter is modulated. Empty when it lies on the set
/// shape (module-faces.md, The contour form, A modulated parameter). `ends`
/// says where the shape's 0 and 1 stand up the plot ([`Levels::ends`]).
pub(crate) fn live_points(draw: kudelma_core::ContourDraw, set: &[f32], live: &[f32], ends: [f32; 2]) -> Vec<[f32; 2]> {
    let (solid, moved) = ((draw.contour)(set), (draw.contour)(live));
    let axis = solid.axis(solid.seconds());
    let stages = |contour: &Contour| contour.stages().iter().map(|stage| stage.part).collect::<Vec<_>>();
    // A modulated Loop or mode plays other stages, which have no place on the
    // set shape's axis: they take their own, at the same scale.
    let moved_axis = if stages(&solid) == stages(&moved) {
        axis
    } else {
        moved.axis(solid.seconds())
    };
    let (mut a, mut b) = (Vec::new(), Vec::new());
    solid.points(&axis, POINTS_PER_STAGE, &mut a);
    moved.points(&moved_axis, POINTS_PER_STAGE, &mut b);
    // A difference under a thousandth of the face is not seen.
    let same = a.len() == b.len()
        && a.iter()
            .zip(&b)
            .all(|(p, q)| (p[0] - q[0]).abs() < 1e-3 && (p[1] - q[1]).abs() < 1e-3);
    if same { Vec::new() } else { placed(b, ends) }
}

/// The levels an axis tells apart: an input that moves by less builds no
/// picture again.
const LEVEL_STEP: f32 = 0.01;

/// How the shape's heights, 0 where it starts and ends and 1 at its top, lie
/// up the plot. For most contours they are the plot's own; one that falls to
/// an input stands on that input's level, on an axis that holds 0, 1, and
/// the input (module-faces.md, The contour form, A rise and a fall).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Levels {
    /// The level the shape starts and ends at.
    rest: f32,
    /// The plot's lowest level and its highest.
    axis: [f32; 2],
}

impl Levels {
    /// A shape that starts and ends at `rest`, to a hundredth, so an input
    /// that moves by less builds no picture again.
    pub(crate) fn from(rest: f32) -> Self {
        let rest = if rest.is_finite() {
            (rest * 100.0).round() / 100.0
        } else {
            0.0
        };
        Self {
            rest,
            axis: [rest.min(0.0), rest.max(1.0)],
        }
    }

    /// The same with room for a voice that plays at `level`. For a level
    /// past an end, that end goes on to the next whole number, and not to the
    /// level itself, so it does not move while the voice does.
    fn holding(mut self, level: f32) -> Self {
        if level < self.axis[0] - LEVEL_STEP {
            self.axis[0] = level.floor();
        }
        if level > self.axis[1] + LEVEL_STEP {
            self.axis[1] = level.ceil();
        }
        self
    }

    /// The levels face `widget` of module `id` draws at now: from its target
    /// display's newest reading, or from 0 before one and for a contour with
    /// no target. The axis holds every voice that plays.
    pub(crate) fn now(
        (id, widget): (ModuleId, usize),
        face: &FaceSpec,
        d: &ModuleDescriptor,
        readings: &FaceReadings,
    ) -> Self {
        let target = match face.draws {
            FaceDraw::Contour(draw) => draw.target,
            _ => None,
        };
        let rest = target.and_then(|name| place(id, widget, face, d, name, readings));
        let voices = voices((id, widget), face, d, readings).1;
        let playing = voices.iter().filter(|voice| voice.place >= 1.0);
        playing
            .filter_map(|voice| voice.level)
            .fold(Self::from(rest.unwrap_or(0.0)), Self::holding)
    }

    /// Where `level` stands up the plot, from 0 to 1.
    fn height(self, level: f32) -> f32 {
        (level - self.axis[0]) / (self.axis[1] - self.axis[0])
    }

    /// Where the shape's own 0 and its 1 stand up the plot.
    pub(crate) fn ends(self) -> [f32; 2] {
        [self.height(self.rest), self.height(1.0)]
    }

    /// Where the shape's own height `y` stands up the plot.
    fn up(self, y: f32) -> f32 {
        up(y, self.ends())
    }
}

/// Where a shape's own height `y` stands up the plot, between where its 0
/// and its 1 do.
fn up(y: f32, [low, high]: [f32; 2]) -> f32 {
    low + (high - low) * y
}

/// A shape's points, moved to where they stand up the plot.
fn placed(points: Vec<[f32; 2]>, ends: [f32; 2]) -> Vec<[f32; 2]> {
    points.into_iter().map(|[x, y]| [x, up(y, ends)]).collect()
}

/// The face's value: its picture, the parts of its line that a player drags, and
/// the still part of its spoken line, the settings the mode shows in shape
/// order. `held` is the axis's span while a handle drag is held, so the
/// axis does not move under the pointer; `None` lays the axis out afresh
/// (module-faces.md, The contour form, The axis holds still during a drag).
pub(crate) fn value(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    node: &Node,
    held: Option<f32>,
    levels: Levels,
) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let FaceDraw::Contour(draw) = face.draws else {
        return FaceValue::default();
    };
    let params = &node.params;
    let contour = (draw.contour)(params);
    let axis = contour.axis(held.unwrap_or_else(|| contour.seconds()));
    let mut parts = vec![format!("{}.", super::name(d, face, params))];
    let mut said = Vec::new();
    let mut handles = Vec::new();
    let mut lines = Vec::new();
    for (handle, &part) in face.handles.iter().zip(draw.parts) {
        let mut line = Vec::new();
        contour.part(&axis, part, POINTS_PER_STAGE, &mut line);
        lines.push(placed(line, levels.ends()));
        let Some(index) = d.param_index(handle.along) else {
            handles.push(HandlePlace::default());
            continue;
        };
        let spec = &d.params[index];
        let shown = d.is_shown(index, params);
        let [x, y] = contour.handle(&axis, part).unwrap_or([0.0, 0.0]);
        handles.push(HandlePlace {
            x,
            y: levels.up(y),
            shown,
        });
        // The delay and the hold are said only when they take time, so the
        // usual line stays the four stages a player knows.
        let quiet = matches!(part, ContourPart::Delay | ContourPart::Hold) && params[index] <= 0.0;
        if shown && !quiet {
            said.push(format!(
                "{} {}",
                spec.label.to_lowercase(),
                super::value_words(spec, params[index])
            ));
        }
    }
    for index in draw.says.iter().filter_map(|name| d.param_index(name)) {
        if d.is_shown(index, params) {
            let spec = &d.params[index];
            let words = super::value_words(spec, params[index]);
            said.push(format!("{} {words}", spec.label.to_lowercase()));
        }
    }
    // What a rise and a fall does at its top and at its end.
    if draw.target.is_some() && contour.has_plateau() {
        said.push("holds at the top".to_string());
    }
    if draw.target.is_some() && contour.loops {
        said.push("loops".to_string());
    }
    if let Some(first) = said.first_mut() {
        // The first word of the sentence takes its capital again.
        let mut letters = first.chars();
        if let Some(c) = letters.next() {
            *first = c.to_uppercase().chain(letters).collect();
        }
        parts.push(format!("{}.", said.join(", ")));
    }
    let mut points = Vec::new();
    contour.points(&axis, POINTS_PER_STAGE, &mut points);
    let points = placed(points, levels.ends());
    let picture = ContourPicture {
        signal: signal(d),
        parts: lines,
        live: Vec::new(),
        zero: levels.height(0.0),
        rest: draw
            .target
            .and_then(|name| d.display_index(name))
            .map(|index| d.displays[index].label),
        ends: levels.ends(),
        repeat: repeat(&contour, &axis, draw.parts, levels.ends()),
    };
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    let corners = picture.repeat.iter().flat_map(|repeat| &repeat.corners);
    for [x, y] in points.iter().chain(corners) {
        x.to_bits().hash(&mut hasher);
        y.to_bits().hash(&mut hasher);
    }
    for place in &handles {
        place.x.to_bits().hash(&mut hasher);
        place.y.to_bits().hash(&mut hasher);
        place.shown.hash(&mut hasher);
    }
    levels.rest.to_bits().hash(&mut hasher);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        handles,
        curves: vec![FaceCurve {
            hue: None,
            name: String::new(),
            output: 0,
            points,
            columns: Vec::new(),
        }],
        picture: FacePicture::Contour(picture),
        ..FaceValue::default()
    }
}

/// The part of `contour` that repeats, as the face draws it, for a contour that
/// loops. `parts` are the stages that the face's handles move.
fn repeat(contour: &Contour, axis: &ContourAxis, parts: &[ContourPart], ends: [f32; 2]) -> Option<RepeatPicture> {
    let round = contour.repeat(axis)?;
    let (level, top) = (up(round.level, ends), up(1.0, ends));
    let sustain = parts.iter().position(|part| *part == ContourPart::Sustain);
    Some(RepeatPicture {
        // An input over 1 puts the level that the fall goes to over the peak.
        corners: [[round.start, level.min(top)], [round.end, level.max(top)]],
        level: sustain.map(|handle| {
            let mut fall = Vec::new();
            contour.part(axis, ContourPart::Decay, POINTS_PER_STAGE, &mut fall);
            (handle, placed(fall, ends))
        }),
    })
}

/// The signal colour of the module's first output, which the line takes.
fn signal(d: &ModuleDescriptor) -> kudelma_style::SignalRole {
    d.outputs.first().map_or(kudelma_style::SignalRole::Modulation, |port| {
        crate::scene::signal_role(port.signal)
    })
}

/// What module `id`'s contour face, its widget `widget`, shows live: a dot
/// for each playing voice where its place puts it on the shape, under the
/// same axis as the picture (`held`), and each playing voice's stage, by
/// voice number. A module that publishes voice 1 only, or whose voice
/// values have not come yet, shows voice 1's dot (module-faces.md, One
/// voice).
pub(crate) fn live(
    id: ModuleId,
    widget: usize,
    face: &FaceSpec,
    node: &Node,
    readings: &FaceReadings,
    held: Option<f32>,
) -> (ContourLive, Vec<(usize, ContourPart)>) {
    let FaceDraw::Contour(draw) = face.draws else {
        return (ContourLive::default(), Vec::new());
    };
    let contour = (draw.contour)(&node.params);
    let axis = contour.axis(held.unwrap_or_else(|| contour.seconds()));
    let levels = Levels::now((id, widget), face, node.descriptor, readings);
    let (every_voice, voices) = voices((id, widget), face, node.descriptor, readings);
    let mut live = ContourLive {
        every_voice,
        ..ContourLive::default()
    };
    // The first eight playing voices take the dots, in voice order; an
    // idle voice takes none, and "+N" counts the playing voices past them.
    let mut playing = 0;
    let mut stages = Vec::new();
    for &VoiceNow { voice, place, level } in &voices {
        let Some([x, y]) = contour.dot(&axis, place) else {
            continue;
        };
        // The level it plays, where that does not follow from its place.
        let y = level.map_or(levels.up(y), |level| levels.height(level).clamp(0.0, 1.0));
        let dot = [x, y];
        if let Some(slot) = live.dots.get_mut(playing) {
            *slot = Some(dot);
        } else {
            live.more += 1;
        }
        playing += 1;
        if let Some(part) = ContourPart::from_number(place as u32) {
            stages.push((voice, part));
        }
    }
    (live, stages)
}

/// Where one voice is now.
#[derive(Debug, Clone, Copy, PartialEq)]
struct VoiceNow {
    /// The voice, from 0.
    voice: usize,
    /// Its stage's number plus how far through it, 0 at idle.
    place: f32,
    /// The level it plays, for a face that reads it ([`second_reads`]).
    level: Option<f32>,
}

/// Where each voice of a contour face is now, idle ones too, and whether
/// they are every voice: before any voice values come, it is voice 1 alone,
/// from the face's own reads.
fn voices(
    (id, widget): (ModuleId, usize),
    face: &FaceSpec,
    d: &ModuleDescriptor,
    readings: &FaceReadings,
) -> (bool, Vec<VoiceNow>) {
    let FaceDraw::Contour(draw) = face.draws else {
        return (false, Vec::new());
    };
    let read = |index: usize| {
        let value = readings.reads.get(&(id.0, widget, index)).copied();
        value.filter(|value| value.is_finite())
    };
    let count = voice_reads(face, d)
        .and_then(|_| read(VOICE_READS + MAX_VOICE_VALUES))
        .map_or(0, |count| count.max(0.0) as usize);
    let second = second_reads(face, d);
    if count > 0 {
        let each = (0..count.min(MAX_VOICE_VALUES)).filter_map(|voice| {
            Some(VoiceNow {
                voice,
                place: read(VOICE_READS + voice)?,
                level: second.and_then(|_| read(SECOND_READS + voice)),
            })
        });
        return (true, each.collect());
    }
    let first = |name| place(id, widget, face, d, name, readings);
    let one = first(draw.place).map(|place| VoiceNow {
        voice: 0,
        place,
        level: draw.height.and_then(first),
    });
    (false, one.into_iter().collect())
}

/// The `place` value the face reads now, if the module has sent one.
fn place(
    id: ModuleId,
    widget: usize,
    face: &FaceSpec,
    d: &ModuleDescriptor,
    name: &str,
    readings: &FaceReadings,
) -> Option<f32> {
    let index = face.reads.iter().position(|read| *read == name)?;
    d.display_index(name)?;
    let value = readings.reads.get(&(id.0, widget, index)).copied()?;
    value.is_finite().then_some(value)
}

/// What the spoken line adds while voices play, by voice number and stage:
/// "Voice 1: decay." for one, "3 voices: 1 decay, 2 sustain, 3 release."
/// for more (module-faces.md, One voice). A voice at idle is not said.
pub(crate) fn live_words(stages: &[(usize, ContourPart)]) -> Vec<String> {
    match stages {
        [] => Vec::new(),
        [(voice, part)] => vec![format!("Voice {}: {}.", voice + 1, part.word())],
        _ => {
            let each: Vec<String> = stages
                .iter()
                .map(|(voice, part)| format!("{} {}", voice + 1, part.word()))
                .collect();
            vec![format!("{} voices: {}.", stages.len(), each.join(", "))]
        }
    }
}

#[cfg(test)]
mod tests;
