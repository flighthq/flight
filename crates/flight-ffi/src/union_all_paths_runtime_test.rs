use std::ffi::c_void;
use std::sync::{Arc, RwLock};

use super::*;

fn rectangle(x: f64, y: f64, width: f64, height: f64) -> flight_sdk::Ref<flight_sdk::Path> {
    let mut path = flight_sdk::create_path(None);
    flight_sdk::append_path_rectangle(&mut path, x, y, width, height);
    return Arc::new(RwLock::new(path));
}

fn bounds(path: &flight_sdk::Ref<flight_sdk::Path>) -> (f64, f64, f64, f64) {
    let mut out = flight_sdk::create_rectangle(0.0, 0.0, 0.0, 0.0);
    assert!(flight_sdk::get_path_bounds(&path.read().unwrap(), &mut out));
    return (out.x, out.y, out.width, out.height);
}

#[test]
fn c_unions_a_path_list_into_a_separate_output() {
    let kernel = flight_sdk::create_martinez_path_boolean_kernel();
    let left = rectangle(0.0, 0.0, 10.0, 10.0);
    let right = rectangle(5.0, 0.0, 10.0, 10.0);
    let out = rectangle(100.0, 100.0, 1.0, 1.0);
    let pointer =
        |path: &flight_sdk::Ref<flight_sdk::Path>| std::ptr::from_ref(path).cast::<c_void>();
    let paths = [pointer(&left), pointer(&right), pointer(&left)];

    unsafe {
        flight_union_all_paths(
            pointer(&out).cast_mut(),
            &kernel,
            paths.as_ptr(),
            paths.len(),
            std::ptr::null(),
        )
    };
    assert_eq!(
        bounds(&out),
        (0.0, 0.0, 15.0, 10.0),
        "a repeated input is read once"
    );

    let aliased = [pointer(&left), pointer(&out)];
    unsafe {
        flight_union_all_paths(
            pointer(&out).cast_mut(),
            &kernel,
            aliased.as_ptr(),
            aliased.len(),
            std::ptr::null(),
        )
    };
    assert_eq!(
        bounds(&out),
        (0.0, 0.0, 15.0, 10.0),
        "an output that is also an input is refused"
    );

    let with_null = [pointer(&left), std::ptr::null()];
    unsafe {
        flight_union_all_paths(
            pointer(&out).cast_mut(),
            &kernel,
            with_null.as_ptr(),
            with_null.len(),
            std::ptr::null(),
        )
    };
    assert_eq!(
        bounds(&out),
        (0.0, 0.0, 15.0, 10.0),
        "a NULL element is refused"
    );
}
