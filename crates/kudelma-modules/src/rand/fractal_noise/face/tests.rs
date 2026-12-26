use super::*;

/// The module's parameters at their defaults, with this many layers.
fn params(layers: f32) -> Vec<f32> {
    let mut values: Vec<f32> = super::super::FRACTAL_NOISE.params.iter().map(|p| p.default).collect();
    values[FractalNoise::LAYERS] = layers;
    values
}

/// The first layer's part is what is left of the sum when the other layers
/// are taken out: the same share of 1 as its height has.
#[test]
fn the_first_layer_is_as_tall_as_its_part() {
    let mut noise = Fbm::new(9);
    noise.tick(3.4, 1);
    let alone = noise.value(1) as f32;
    assert_eq!(first_layer(&noise, 1), alone);
    assert!((first_layer(&noise, 2) - alone / 1.5).abs() < 1e-6);
    assert!((first_layer(&noise, 4) - alone / 1.875).abs() < 1e-6);
}

/// The curve is bright up to now and dim after it, and both meet there. The
/// first layer lies behind, but one layer alone is the curve itself.
#[test]
fn past_and_coming_meet_at_now() {
    let mut points = vec![[0.5, 0.0], [0.1, 0.05], [0.2, 0.1], [0.3, 0.1]];
    points.extend((0..POINTS).map(|i| [i as f32 / 1000.0, 0.0]));
    let picture = now(&params(4.0), &points);
    let looks: Vec<StateLook> = picture.runs.iter().map(|run| run.look).collect();
    use StateLook::{Bright, Edge, Guide, Thin};
    assert_eq!(looks, [Guide, Thin, Thin, Edge, Bright]);
    let (coming, played) = (&picture.runs[3].points, &picture.runs[4].points);
    assert_eq!(played[..], [[-1.5 * STEP, 0.1], [-0.5 * STEP, 0.2], [0.0, 0.3]]);
    assert_eq!(coming[..2], [[0.0, 0.3], [0.5 * STEP, 0.0]]);
    assert_eq!(picture.path, [[0.0, 0.3]]);
    assert_eq!(now(&params(1.0), &points).runs.len(), 4);
}

/// The still shape fills the picture, from one end to the other.
#[test]
fn the_still_shape_is_the_curve_from_its_start() {
    let runs = shape(&params(4.0));
    let line = &runs.last().expect("the curve").points;
    assert_eq!(line[0], [-SECONDS, 0.0]);
    assert!((line[line.len() - 1][0] - SECONDS).abs() < 1e-4);
    assert!(line.iter().any(|p| p[1].abs() > 0.1));
}
