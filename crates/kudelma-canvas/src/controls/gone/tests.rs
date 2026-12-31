use super::*;
use crate::WidgetValue;

/// What a module that is gone showed is forgotten, of each kind of value, and
/// the values of the others stay.
#[test]
fn the_values_of_a_module_that_is_gone_are_forgotten() {
    let mut values = PanelValues::new();
    for module in [1, 2] {
        values.set(module, 0, WidgetValue::default());
        values.set_face_text(module, 1, "a line".to_string());
        values.set_spoken(module, "a module".to_string());
        values.singing.insert((module, 1));
        values.grid_playing.insert((module, 2), Default::default());
        values.measured_live.circle.insert((module, 3), Default::default());
    }
    values.retain(|module| module == 1);
    assert_eq!(values.values.keys().collect::<Vec<_>>(), [&(1, 0)]);
    assert_eq!(values.face_texts.keys().collect::<Vec<_>>(), [&(1, 1)]);
    assert_eq!(values.spoken.keys().collect::<Vec<_>>(), [&1]);
    assert_eq!(values.singing.iter().collect::<Vec<_>>(), [&(1, 1)]);
    assert_eq!(values.grid_playing.keys().collect::<Vec<_>>(), [&(1, 2)]);
    assert_eq!(values.measured_live.circle.keys().collect::<Vec<_>>(), [&(1, 3)]);
}
