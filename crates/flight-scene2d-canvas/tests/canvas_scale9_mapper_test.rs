use flight_scene2d_canvas::*;
use flight_shape::{ShapeCommandToken, ShapeScale9Grid, append_shape_rectangle, create_shape};

fn create_rectangle_commands(width: f64, height: f64) -> Vec<ShapeCommandToken> {
    let shape = create_shape();
    append_shape_rectangle(&shape, 0.0, 0.0, width, height);
    return shape.read().unwrap().data.commands.clone();
}

fn grid(x: f64, width: f64) -> ShapeScale9Grid {
    return ShapeScale9Grid {
        x,
        y: x,
        width,
        height: width,
    };
}

mod build_canvas_scale9_mapper {
    use super::*;

    #[test]
    fn keeps_corners_and_stretches_the_centre() {
        let commands = create_rectangle_commands(10.0, 10.0);
        let mapper = build_canvas_scale9_mapper(&commands, &grid(2.0, 6.0), 2.0, 2.0).unwrap();
        assert_eq!((mapper.map_x)(0.0), 0.0);
        assert_eq!((mapper.map_x)(2.0), 2.0);
        assert_eq!((mapper.map_x)(5.0), 10.0);
        assert_eq!((mapper.map_x)(8.0), 18.0);
        assert_eq!((mapper.map_y)(10.0), 20.0);
    }

    #[test]
    fn shrinks_the_corners_when_the_target_is_smaller() {
        let commands = create_rectangle_commands(10.0, 10.0);
        let mapper = build_canvas_scale9_mapper(&commands, &grid(2.0, 6.0), 0.2, 0.2).unwrap();
        assert_eq!((mapper.map_x)(2.0), 1.0);
        assert_eq!((mapper.map_x)(5.0), 1.0);
        assert_eq!((mapper.map_x)(10.0), 2.0);
    }

    #[test]
    fn returns_none_when_the_grid_cannot_apply() {
        let commands = create_rectangle_commands(10.0, 10.0);
        assert!(build_canvas_scale9_mapper(&commands, &grid(2.0, 6.0), 0.0, 1.0).is_none());
        assert!(build_canvas_scale9_mapper(&[], &grid(2.0, 6.0), 1.0, 1.0).is_none());
        let flat = create_rectangle_commands(10.0, 0.0);
        assert!(build_canvas_scale9_mapper(&flat, &grid(2.0, 6.0), 1.0, 1.0).is_none());
    }
}
