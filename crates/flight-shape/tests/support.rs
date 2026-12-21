use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_geometry::Matrix;
use flight_geometry::create_matrix;
use flight_path::{Path, StrokeCap, StrokeJoin, StrokeStyle, create_path, create_path_morph};
use flight_shape::contract::*;
use flight_texture::contract::{Texture, create_texture};

pub fn shape() -> Ref<Shape> {
    return create_shape();
}

pub fn morph() -> Ref<MorphShape> {
    let start: Path = create_path(Some(flight_path::PathWinding::NonZero));
    let end: Path = create_path(Some(flight_path::PathWinding::NonZero));
    let morph = create_path_morph(&start, &end).expect("morph");
    return create_morph_shape(&Arc::new(RwLock::new(morph)));
}

pub fn scale9_grid() -> ShapeScale9Grid {
    return ShapeScale9Grid {
        x: 1.0,
        y: 2.0,
        width: 9.0,
        height: 18.0,
    };
}

pub fn scale9() -> Ref<Scale9Shape> {
    return create_scale9_shape(&scale9_grid());
}

pub fn texture() -> Ref<Texture> {
    return Arc::new(RwLock::new(create_texture(None)));
}

pub fn stroke_style() -> StrokeStyle {
    return StrokeStyle {
        width: Some(2.0),
        cap: Some(StrokeCap::Round),
        join: Some(StrokeJoin::Miter),
        miter_limit: Some(4.0),
        dash: Some(Vec::new()),
        dash_offset: Some(0.0),
    };
}

pub fn number(value: f64) -> ShapeCommandToken {
    return ShapeCommandToken::Number(value);
}

pub fn numbers(values: &[f64]) -> ShapeCommandToken {
    return ShapeCommandToken::Numbers(ShapeCommandNumbers {
        values: values.to_vec(),
    });
}

pub fn string(value: &str) -> ShapeCommandToken {
    return ShapeCommandToken::String(String::from(value));
}

pub fn null_token() -> ShapeCommandToken {
    return ShapeCommandToken::Null;
}

pub struct Args {
    pub tokens: Vec<ShapeCommandToken>,
}

impl ShapeCommandArgumentCursor for Args {
    fn length(&self) -> usize {
        return self.tokens.len();
    }

    fn get_argument(&self, relative_index: usize) -> Option<&ShapeCommandToken> {
        return self.tokens.get(relative_index);
    }
}

pub fn args(tokens: Vec<ShapeCommandToken>) -> Args {
    return Args { tokens };
}

#[derive(Default)]
pub struct RecordingContext {
    pub circles: usize,
    pub closed: usize,
    pub curves: usize,
    pub ellipses: usize,
    pub expanded: usize,
    pub flushed: usize,
    pub lines: usize,
    pub miter_limit: f64,
    pub moves: usize,
    pub rectangles: usize,
    pub stroke_width: f64,
    pub styles: usize,
}

impl ShapeBoundsContext for RecordingContext {
    fn close_path(&mut self) {
        self.closed += 1;
    }

    fn cubic_curve_to(
        &mut self,
        _control_x1: f64,
        _control_y1: f64,
        _control_x2: f64,
        _control_y2: f64,
        _x: f64,
        _y: f64,
    ) {
        self.curves += 1;
    }

    fn draw_circle(&mut self, _center_x: f64, _center_y: f64, _radius: f64) {
        self.circles += 1;
    }

    fn draw_ellipse(&mut self, _center_x: f64, _center_y: f64, _radius_x: f64, _radius_y: f64) {
        self.ellipses += 1;
    }

    fn draw_rectangle(&mut self, _x: f64, _y: f64, _width: f64, _height: f64) {
        self.rectangles += 1;
    }

    fn draw_rounded_rectangle(
        &mut self,
        _x: f64,
        _y: f64,
        _width: f64,
        _height: f64,
        _radius: f64,
    ) {
        self.rectangles += 1;
    }

    fn expand_point(&mut self, _x: f64, _y: f64) {
        self.expanded += 1;
    }

    fn flush_path(&mut self) {
        self.flushed += 1;
    }

    fn line_to(&mut self, _x: f64, _y: f64) {
        self.lines += 1;
    }

    fn move_to(&mut self, _x: f64, _y: f64) {
        self.moves += 1;
    }

    fn quadratic_curve_to(&mut self, _control_x: f64, _control_y: f64, _x: f64, _y: f64) {
        self.curves += 1;
    }

    fn set_stroke_style(
        &mut self,
        width: f64,
        _caps: CapsStyle,
        _joints: JointStyle,
        miter_limit: f64,
    ) {
        self.miter_limit = miter_limit;
        self.stroke_width = width;
        self.styles += 1;
    }
}

pub fn recording() -> RecordingContext {
    return RecordingContext::default();
}

pub fn identity() -> Matrix {
    return create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
}

pub fn stream(parts: &[(&str, Vec<ShapeCommandToken>)]) -> Vec<ShapeCommandToken> {
    let mut out = Vec::new();
    for (name, values) in parts {
        out.push(string(name));
        out.push(number(values.len() as f64));
        out.extend(values.iter().cloned());
    }
    return out;
}

pub fn log_state() -> flight_log::LogStateRef {
    return Arc::new(RwLock::new(flight_log::create_log_state()));
}

pub fn tokens<T: ShapeNode + 'static>(shape: &Ref<T>) -> Vec<ShapeCommandToken> {
    return shape.read().unwrap().shape_commands().clone();
}

pub fn keys<T: ShapeNode + 'static>(shape: &Ref<T>) -> Vec<String> {
    let tokens = tokens(shape);
    let mut out = Vec::new();
    let mut index = 0;
    while index + 1 < tokens.len() {
        let ShapeCommandToken::String(key) = &tokens[index] else {
            break;
        };
        let ShapeCommandToken::Number(arg_count) = &tokens[index + 1] else {
            break;
        };
        out.push(key.clone());
        index += *arg_count as usize + 2;
    }
    return out;
}

pub fn expect_commands<T: ShapeNode + 'static>(shape: &Ref<T>, expected: &[ShapeCommandToken]) {
    assert_eq!(format!("{:?}", tokens(shape)), format!("{:?}", expected));
}

pub fn matrix(a: f64, b: f64, c: f64, d: f64, tx: f64, ty: f64) -> Matrix {
    return create_matrix(a, b, c, d, tx, ty);
}

pub fn number_at<T: ShapeNode + 'static>(shape: &Ref<T>, index: usize) -> f64 {
    match &tokens(shape)[index] {
        ShapeCommandToken::Number(value) => return *value,
        other => panic!("token {} is not a number: {:?}", index, other),
    }
}

pub fn token_texture(token: &ShapeCommandToken) -> Option<&Ref<Texture>> {
    return match token {
        ShapeCommandToken::Texture(texture) => Some(texture),
        _ => None,
    };
}

pub fn registered_shape(commands: Option<Vec<ShapeCommandToken>>) -> Ref<Shape> {
    let state = create_shape_bounds_state();
    register_default_shape_bounds_commands(&state);
    let shape = create_shape();
    {
        let mut g = shape.write().unwrap();
        g.data.bounds_state = state;
        if let Some(cmds) = commands {
            g.data.commands = cmds;
        }
    }
    return shape;
}

pub fn empty_rect() -> flight_geometry::Rectangle {
    return flight_geometry::create_rectangle(0.0, 0.0, 0.0, 0.0);
}

pub fn rect_values(rect: &flight_geometry::Rectangle) -> (f64, f64, f64, f64) {
    return (rect.x, rect.y, rect.width, rect.height);
}

pub fn shape_with_state(
    state: ShapeBoundsStateRef,
    commands: Vec<ShapeCommandToken>,
) -> Ref<Shape> {
    let shape = create_shape();
    {
        let mut g = shape.write().unwrap();
        g.data.bounds_state = state;
        g.data.commands = commands;
    }
    return shape;
}

pub fn test_path_morph(offset: f64) -> Ref<flight_path::PathMorph> {
    let mut start: flight_path::Path =
        flight_path::create_path(Some(flight_path::PathWinding::NonZero));
    flight_path::append_path_move_to(&mut start, offset, offset);
    flight_path::append_path_line_to(&mut start, offset + 10.0, offset);
    let mut end: flight_path::Path =
        flight_path::create_path(Some(flight_path::PathWinding::NonZero));
    flight_path::append_path_move_to(&mut end, offset + 10.0, offset + 20.0);
    flight_path::append_path_line_to(&mut end, offset + 30.0, offset + 20.0);
    let morph = flight_path::create_path_morph(&start, &end).expect("morph");
    return Arc::new(RwLock::new(morph));
}

pub fn test_morph_shape(offset: f64) -> Ref<MorphShape> {
    return create_morph_shape(&test_path_morph(offset));
}

pub fn test_morph_shape_with_progress(offset: f64, progress: f64) -> Ref<MorphShape> {
    let ms = create_morph_shape(&test_path_morph(offset));
    set_morph_shape_progress(&ms, progress);
    return ms;
}

pub fn test_morph_shape_for_animation() -> Ref<MorphShape> {
    let mut start: flight_path::Path =
        flight_path::create_path(Some(flight_path::PathWinding::NonZero));
    flight_path::append_path_move_to(&mut start, 0.0, 0.0);
    flight_path::append_path_line_to(&mut start, 10.0, 0.0);
    let mut end: flight_path::Path =
        flight_path::create_path(Some(flight_path::PathWinding::NonZero));
    flight_path::append_path_move_to(&mut end, 20.0, 30.0);
    flight_path::append_path_line_to(&mut end, 40.0, 30.0);
    let morph = flight_path::create_path_morph(&start, &end).expect("morph");
    return create_morph_shape(&Arc::new(RwLock::new(morph)));
}

pub fn test_animation_path_morph(offset: f64) -> Ref<flight_path::PathMorph> {
    let mut start: flight_path::Path =
        flight_path::create_path(Some(flight_path::PathWinding::NonZero));
    flight_path::append_path_move_to(&mut start, offset, offset);
    flight_path::append_path_line_to(&mut start, offset + 10.0, offset);
    let mut end: flight_path::Path =
        flight_path::create_path(Some(flight_path::PathWinding::NonZero));
    flight_path::append_path_move_to(&mut end, offset + 20.0, offset + 30.0);
    flight_path::append_path_line_to(&mut end, offset + 40.0, offset + 30.0);
    let morph = flight_path::create_path_morph(&start, &end).expect("morph");
    return Arc::new(RwLock::new(morph));
}

/// A 2D texture whose source is `width` x `height`, so its view size is known.
pub fn sized_texture(width: u32, height: u32) -> Ref<Texture> {
    let mut source: flight_texture::contract::VoxelGrid = flight_entity::allocate_entity();
    source.kind = "image".to_string();
    source.width = width;
    source.height = height;
    let mut texture = flight_texture::contract::create_texture_2d();
    texture.source = Some(Arc::new(RwLock::new(source)));
    return Arc::new(RwLock::new(Texture::Texture2D(texture)));
}
