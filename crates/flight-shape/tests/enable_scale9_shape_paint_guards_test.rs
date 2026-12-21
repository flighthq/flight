//! flight-compiler: target-native

use std::sync::{Arc, Mutex};

use flight_geometry::create_rectangle;
use flight_log::{LogData, LogEntry, LogValue, add_log_sink};
use flight_shape::contract::*;

use crate::support::*;

fn gradient_panel() -> Vec<ShapeCommandToken> {
    return stream(&[
        (
            "beginGradientFill",
            vec![
                string("linear"),
                numbers(&[255.0]),
                numbers(&[0.0]),
                null_token(),
                string("pad"),
                string("rgb"),
                number(0.0),
            ],
        ),
        (
            "drawRectangle",
            vec![number(0.), number(0.), number(100.), number(100.)],
        ),
        ("endFill", vec![]),
    ]);
}

fn map_panel(state: &ShapeBoundsStateRef) {
    let bounds = create_rectangle(0., 0., 100., 100.);
    let grid = create_rectangle(20., 20., 60., 60.);
    let mapper = create_shape_scale9_mapper_from_grid(&bounds, &grid, 4., 2.).unwrap();
    let mut out = Vec::new();
    map_scale9_shape_commands(&mut out, &gradient_panel(), &mapper, Some(state));
}

fn recorded(log: &flight_log::LogStateRef) -> Arc<Mutex<Vec<LogEntry>>> {
    let entries: Arc<Mutex<Vec<LogEntry>>> = Arc::new(Mutex::new(Vec::new()));
    let recorder = entries.clone();
    add_log_sink(
        log,
        Arc::new(move |entry: &LogEntry| recorder.lock().unwrap().push(entry.clone())),
    );
    return entries;
}

mod are_scale9_shape_paint_guards_enabled {
    use super::*;

    #[test]
    fn reports_whether_the_guard_is_installed() {
        let state = create_shape_bounds_state();
        assert!(!are_scale9_shape_paint_guards_enabled(&state));
        enable_scale9_shape_paint_guards(&state, &log_state(), 0.0);
        assert!(are_scale9_shape_paint_guards_enabled(&state));
    }
}

mod disable_scale9_shape_paint_guards {
    use super::*;

    #[test]
    fn restores_the_silent_default() {
        let state = create_shape_bounds_state();
        let log = log_state();
        let entries = recorded(&log);
        enable_scale9_shape_paint_guards(&state, &log, 0.0);
        disable_scale9_shape_paint_guards(&state);
        map_panel(&state);
        assert!(entries.lock().unwrap().is_empty());
    }
}

mod enable_scale9_shape_paint_guards {
    use super::*;

    #[test]
    fn names_the_unmapped_paint_once_and_points_to_the_explanation() {
        let state = create_shape_bounds_state();
        let log = log_state();
        let entries = recorded(&log);
        enable_scale9_shape_paint_guards(&state, &log, 0.0);
        map_panel(&state);
        map_panel(&state);
        let entries = entries.lock().unwrap();
        let reasons: Vec<String> = entries
            .iter()
            .map(|entry| {
                let LogData::Record(record) = &entry.data else {
                    panic!("expected a record entry");
                };
                let Some(LogValue::Str(reason)) = record.get("unmappedPaint") else {
                    panic!("expected the unmapped paint");
                };
                let Some(LogValue::Str(message)) = record.get("message") else {
                    panic!("expected a message");
                };
                assert!(message.contains("explainScale9ShapePaint"));
                reason.clone()
            })
            .collect();
        assert_eq!(reasons, ["split", "beginGradientFill"]);
    }

    #[test]
    fn stays_silent_once_paint_is_registered() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let log = log_state();
        let entries = recorded(&log);
        enable_scale9_shape_paint_guards(&state, &log, 0.0);
        map_panel(&state);
        assert!(entries.lock().unwrap().is_empty());
    }
}
