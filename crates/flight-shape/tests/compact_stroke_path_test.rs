//! flight-compiler: target-native

use flight_path::create_path;
use flight_shape::contract::*;

use crate::support::*;

mod compact_stroke_path {
    use super::*;

    #[test]
    fn writes_an_empty_path_for_an_empty_stroke() {
        let path = create_path(Some(flight_path::PathWinding::NonZero));
        let mut compacted = create_path(Some(flight_path::PathWinding::NonZero));
        compact_stroke_path(&mut compacted, &path, &stroke_style(), None);
        assert!(compacted.commands.is_empty());
    }
}

mod compact_stroke_path_source_parity {
    use super::*;
    use flight_path::PathCommand;

    #[test]
    fn converts_an_open_centerline_into_a_closed_fill_outline() {
        let mut centerline: flight_path::Path =
            create_path(Some(flight_path::PathWinding::NonZero));
        centerline.commands = vec![PathCommand::MOVE_TO as u8, PathCommand::LINE_TO as u8];
        centerline.data = vec![0.0, 0.0, 20.0, 0.0];
        let style = flight_path::StrokeStyle {
            width: Some(4.0),
            cap: Some(flight_path::StrokeCap::Square),
            join: Some(flight_path::StrokeJoin::Miter),
            miter_limit: Some(10.0),
            dash: Some(Vec::new()),
            dash_offset: Some(0.0),
        };
        let mut compacted = create_path(Some(flight_path::PathWinding::NonZero));
        compact_stroke_path(&mut compacted, &centerline, &style, None);
        assert_eq!(
            compacted.commands.first(),
            Some(&(PathCommand::MOVE_TO as u8))
        );
        assert_eq!(compacted.commands.last(), Some(&(PathCommand::CLOSE as u8)));
        assert!(compacted.data.contains(&-2.0));
        assert!(compacted.data.contains(&22.0));
    }

    #[test]
    fn outlines_a_closed_centerline_as_a_ring_of_two_loops_of_opposite_winding() {
        let mut centerline: flight_path::Path =
            create_path(Some(flight_path::PathWinding::NonZero));
        centerline.commands = vec![
            PathCommand::MOVE_TO as u8,
            PathCommand::LINE_TO as u8,
            PathCommand::LINE_TO as u8,
            PathCommand::LINE_TO as u8,
            PathCommand::CLOSE as u8,
        ];
        centerline.data = vec![0.0, 0.0, 40.0, 0.0, 40.0, 20.0, 0.0, 20.0];
        let style = flight_path::StrokeStyle {
            width: Some(4.0),
            cap: Some(flight_path::StrokeCap::Butt),
            join: Some(flight_path::StrokeJoin::Miter),
            miter_limit: Some(4.0),
            dash: None,
            dash_offset: None,
        };
        let mut outline = create_path(Some(flight_path::PathWinding::NonZero));
        compact_stroke_path(&mut outline, &centerline, &style, None);
        let count = |verb: PathCommand| {
            outline
                .commands
                .iter()
                .filter(|c| **c == verb as u8)
                .count()
        };
        assert_eq!(count(PathCommand::MOVE_TO), 2);
        assert_eq!(count(PathCommand::CLOSE), 2);
        let loops = flight_path::flatten_path(&outline, Some(0.1));
        // The closing edge is stroked: the left side of the ring reaches x = -2 along its whole height.
        assert_ne!(winding_at(&loops, -1.0, 10.0), 0);
        assert_ne!(winding_at(&loops, 1.0, 10.0), 0);
        assert_eq!(winding_at(&loops, 20.0, 10.0), 0);
        assert_eq!(winding_at(&loops, -3.0, 10.0), 0);
        assert_eq!(
            signed_area(&loops[0]).signum(),
            -signed_area(&loops[1]).signum()
        );
    }

    #[test]
    fn returns_an_empty_path_for_a_centerline_without_a_segment() {
        let mut centerline: flight_path::Path =
            create_path(Some(flight_path::PathWinding::NonZero));
        centerline.commands = vec![PathCommand::MOVE_TO as u8];
        centerline.data = vec![0.0, 0.0];
        let style = flight_path::StrokeStyle {
            width: Some(4.0),
            cap: Some(flight_path::StrokeCap::Round),
            join: Some(flight_path::StrokeJoin::Miter),
            miter_limit: Some(10.0),
            dash: Some(Vec::new()),
            dash_offset: Some(0.0),
        };
        let mut compacted = create_path(Some(flight_path::PathWinding::NonZero));
        compact_stroke_path(&mut compacted, &centerline, &style, None);
        assert!(compacted.commands.is_empty());
    }
}

fn signed_area(points: &[f64]) -> f64 {
    let count = points.len() / 2;
    let mut area = 0.0;
    for k in 0..count {
        let next = (k + 1) % count;
        area += points[k * 2] * points[next * 2 + 1] - points[next * 2] * points[k * 2 + 1];
    }
    return area / 2.0;
}

// The nonzero winding number of the closed polygons `loops` at (x, y).
fn winding_at(loops: &[Vec<f64>], x: f64, y: f64) -> i32 {
    let mut winding = 0;
    for points in loops {
        let count = points.len() / 2;
        for k in 0..count {
            let next = (k + 1) % count;
            let (x0, y0, x1, y1) = (
                points[k * 2],
                points[k * 2 + 1],
                points[next * 2],
                points[next * 2 + 1],
            );
            let side = (x1 - x0) * (y - y0) - (x - x0) * (y1 - y0);
            if y0 <= y && y1 > y && side > 0.0 {
                winding += 1;
            } else if y0 > y && y1 <= y && side < 0.0 {
                winding -= 1;
            }
        }
    }
    return winding;
}
