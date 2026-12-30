//! A face with no handle follows its parameters: what moves them is drawn,
//! and its words stay (module-faces.md, Which faces have a handle).

use super::*;
use kudelma_canvas::FacePicture;
use kudelma_modules::fx::{ring::RING, subharmonic::SUBHARMONIC};

/// The live marks and the spoken line of the module's face, after an
/// assignment has moved `param` by `depth` for a while.
fn moved(kind: &'static kudelma_core::ModuleDescriptor, param: ParamKey, depth: f32) -> (Vec<[f32; 2]>, String) {
    let mut preview = Preview::of(kind);
    preview.modulate(param, depth);
    preview.play();
    preview.frame(LiveScope::All);
    let index = kind.face().expect("a face").0;
    let value = preview.values.get(preview.id.0, index).expect("a value");
    let face = value.face.as_ref().expect("a face");
    let live = match &face.picture {
        FacePicture::Split(picture) => picture.live.clone(),
        FacePicture::Wave(picture) => picture.live.clone(),
        _ => panic!("a split face or a waveform"),
    };
    assert!(face.handles.is_empty(), "{}", kind.id);
    (live, face.line.clone())
}

/// An assignment on each parameter that lost its handle draws the picture it
/// plays, and the spoken line still says the value that is set.
#[test]
fn a_face_with_no_handle_follows_its_assignments() {
    for (kind, param, depth, says) in [
        (&RING, param!(RING, "frequency"), 0.2, "Frequency 100 Hz"),
        (&RING, param!(RING, "mix"), -0.5, "mix Ring"),
        (&SUBHARMONIC, param!(SUBHARMONIC, "division"), 0.5, "Division 2"),
    ] {
        let (live, line) = moved(kind, param, depth);
        assert!(!live.is_empty(), "{} {}", kind.id, param.name());
        assert!(line.contains(says), "{line}");
        let (still, _) = moved(kind, param, 0.0);
        assert!(still.is_empty(), "{} {}", kind.id, param.name());
    }
}
