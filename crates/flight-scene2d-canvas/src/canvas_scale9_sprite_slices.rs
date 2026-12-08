//! flight-compiler: target-native

//! Nine-slice blit geometry for a textured node, written as flat numbers.

// flight-lint: allow-file(f64) D1: blit rectangles are the TS Number lane drawImage carries

use flight_geometry::Rectangle;

/// The numbers each slice occupies in the output of `write_canvas_scale9_sprite_slices`: source
/// x, y, width, height, then destination x, y, width, height, the order `drawImage` takes them in
/// (TS `CANVAS_SCALE9_SPRITE_SLICE_STRIDE`).
pub const CANVAS_SCALE9_SPRITE_SLICE_STRIDE: usize = 8;

// One band per non-empty source extent: source start, source size, destination start, destination
// size.
fn write_canvas_scale9_axis_bands(
    out: &mut Vec<f64>,
    source_size: f64,
    grid_start: f64,
    grid_size: f64,
    target_size: f64,
) -> usize {
    out.clear();
    if grid_size < 0.0 || grid_start < 0.0 || grid_start + grid_size > source_size {
        return 0;
    }
    let start_size = grid_start;
    let end_size = source_size - grid_start - grid_size;
    let fixed = start_size + end_size;
    let centre = target_size - fixed;
    let (destination_start, destination_centre, destination_end) = if centre < 0.0 {
        let shrink = if fixed > 0.0 {
            target_size / fixed
        } else {
            0.0
        };
        (start_size * shrink, 0.0, end_size * shrink)
    } else {
        (start_size, centre, end_size)
    };
    let bands = [
        (0.0, start_size, destination_start),
        (grid_start, grid_size, destination_centre),
        (grid_start + grid_size, end_size, destination_end),
    ];
    let mut position = 0.0;
    let mut count = 0;
    for (source_start, size, destination_size) in bands {
        if size > 0.0 {
            out.extend_from_slice(&[source_start, size, position, destination_size]);
            count += 1;
        }
        position += destination_size;
    }
    return count;
}

/// Writes into `out` the blits that draw a `source_width`x`source_height` texture at
/// `target_width`x`target_height` under `grid`, and returns how many slices it wrote (TS
/// `writeCanvasScale9SpriteSlices`). The grid divides the source into three bands per axis;
/// corners keep their source size and the centre absorbs the difference, and when the target is
/// smaller than the corners they shrink proportionally and the centre collapses. A band with no
/// source extent is omitted. `0` means the grid cannot apply and the texture draws unsliced.
pub fn write_canvas_scale9_sprite_slices(
    out: &mut Vec<f64>,
    source_width: f64,
    source_height: f64,
    grid: &Rectangle,
    target_width: f64,
    target_height: f64,
) -> usize {
    out.clear();
    if source_width <= 0.0 || source_height <= 0.0 || target_width <= 0.0 || target_height <= 0.0 {
        return 0;
    }
    let mut columns = Vec::with_capacity(12);
    let mut rows = Vec::with_capacity(12);
    let column_count = write_canvas_scale9_axis_bands(
        &mut columns,
        source_width,
        grid.x,
        grid.width,
        target_width,
    );
    let row_count = write_canvas_scale9_axis_bands(
        &mut rows,
        source_height,
        grid.y,
        grid.height,
        target_height,
    );
    if column_count == 0 || row_count == 0 {
        return 0;
    }
    for row in rows.chunks_exact(4) {
        for column in columns.chunks_exact(4) {
            out.extend_from_slice(&[
                column[0], row[0], column[1], row[1], column[2], row[2], column[3], row[3],
            ]);
        }
    }
    return column_count * row_count;
}
