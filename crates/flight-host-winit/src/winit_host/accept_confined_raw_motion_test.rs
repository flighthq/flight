use super::*;

// A copy whose twin never arrived is followed by a different movement: the new movement is fresh.
#[test]
fn keeps_a_different_movement_after_an_unmatched_copy() {
    let mut last = None;
    assert!(accept_confined_raw_motion(&mut last, (7.0, 3.0)));
    assert!(accept_confined_raw_motion(&mut last, (2.0, -1.0)));
    assert!(!accept_confined_raw_motion(&mut last, (2.0, -1.0)));
}

// Once the remembered copy is forgotten (an interleaved button or a new batch), an identical fresh
// movement is reported instead of being taken for the old copy's twin.
#[test]
fn keeps_an_identical_movement_once_the_pairing_is_reset() {
    let mut last = None;
    assert!(accept_confined_raw_motion(&mut last, (7.0, 3.0)));
    last = None;
    assert!(accept_confined_raw_motion(&mut last, (7.0, 3.0)));
    assert!(!accept_confined_raw_motion(&mut last, (7.0, 3.0)));
}

// Two identical real movements arrive as two pairs; both are reported and both twins dropped.
#[test]
fn reports_every_repeated_identical_movement_once() {
    let mut last = None;
    let accepted: Vec<bool> = [(7.0, 3.0); 4]
        .into_iter()
        .map(|delta| accept_confined_raw_motion(&mut last, delta))
        .collect();
    assert_eq!(accepted, [true, false, true, false]);
    assert_eq!(last, None);
}
