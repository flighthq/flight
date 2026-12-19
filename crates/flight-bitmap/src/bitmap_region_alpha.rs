//! flight-compiler: target-native

use crate::bitmap::invalidate_bitmap;
use crate::bitmap_format::storage_offsets;
use crate::region_access::{get_region_axis_span, write_region_with_sources};
use crate::types::*;

enum Operation {
    Copy(AlphaType),
    Over(bool),
    Mask,
}

/// Copies straight RGB from source and multiplies its alpha by mask alpha, rounded
/// to the nearest byte. All three rectangles align at their top-left corners.
/// Either input can overlap the destination.
pub fn combine_bitmap_alpha_mask(
    dest: &mut BitmapRegion,
    source: &BitmapRegion,
    mask: &BitmapRegion,
) {
    apply(dest, [source, mask], Operation::Mask);
}

/// Composites premultiplied source over premultiplied dest. An opaque destination
/// ignores the stored destination alpha and writes 255. Overlapping regions are safe.
pub fn composite_premultiplied_bitmap_region(
    dest: &mut BitmapRegion,
    source: &BitmapRegion,
    opaque_destination: bool,
) {
    apply(dest, [source], Operation::Over(opaque_destination));
}

/// Copies the common area, converting straight RGB to premultiplied for Premultiplied,
/// unpremultiplying for Straight, or keeping RGB and forcing alpha to 255 for Opaque.
/// The caller selects the conversion independently of whole-bitmap metadata, which
/// is unchanged. Overlapping regions read the original pixels.
pub fn copy_bitmap_region_with_alpha(
    dest: &mut BitmapRegion,
    source: &BitmapRegion,
    target: AlphaType,
) {
    apply(dest, [source], Operation::Copy(target));
}

fn scale(value: u8, factor: u8) -> u8 {
    ((u16::from(value) * u16::from(factor) + 127) / 255) as u8
}

// Clip in region-relative coordinates so a negative origin skips the matching
// pixels on every input, including a mask with its own origin and row stride.
fn apply<const N: usize>(dest: &BitmapRegion, sources: [&BitmapRegion; N], op: Operation) {
    write_region_with_sources(dest, sources, |bitmap, inputs| {
        let mut columns = 0..dest.width.max(0) as usize;
        let mut rows = 0..dest.height.max(0) as usize;
        for (region, width, height) in std::iter::once((dest, bitmap.width, bitmap.height)).chain(
            sources
                .iter()
                .zip(&inputs)
                .map(|(&region, pixels)| (region, pixels.width, pixels.height)),
        ) {
            let Some((x, _, w)) = get_region_axis_span(region.x, region.width, width) else {
                return;
            };
            let Some((y, _, h)) = get_region_axis_span(region.y, region.height, height) else {
                return;
            };
            columns.start = columns.start.max(x);
            columns.end = columns.end.min(x + w);
            rows.start = rows.start.max(y);
            rows.end = rows.end.min(y + h);
        }
        if columns.is_empty() || rows.is_empty() {
            return;
        }
        let offsets = storage_offsets(bitmap.format);
        let source = &inputs[0];
        for y in rows {
            let start = |region: &BitmapRegion, width: u32| {
                let row = (i64::from(region.y) + y as i64) as usize;
                let x = (i64::from(region.x) + columns.start as i64) as usize;
                (row * width as usize + x) * 4
            };
            let mut di = start(dest, bitmap.width);
            let mut si = start(sources[0], source.width);
            let mut mi = if N == 2 {
                start(sources[1], inputs[1].width)
            } else {
                0
            };
            for _ in columns.clone() {
                let a = source[si + 3];
                for c in 0..3 {
                    let value = source[si + c];
                    let d = &mut bitmap.data[di + offsets[c]];
                    *d = match op {
                        Operation::Copy(AlphaType::Premultiplied) => scale(value, a),
                        Operation::Copy(AlphaType::Straight) if a == 0 => 0,
                        Operation::Copy(AlphaType::Straight) => {
                            ((u32::from(value) * 255 + u32::from(a) / 2) / u32::from(a)).min(255)
                                as u8
                        }
                        Operation::Copy(AlphaType::Opaque) | Operation::Mask => value,
                        Operation::Over(_) => value.saturating_add(scale(*d, 255 - a)),
                    };
                }
                let alpha = &mut bitmap.data[di + 3];
                *alpha = match op {
                    Operation::Copy(AlphaType::Opaque) | Operation::Over(true) => 255,
                    Operation::Copy(_) => a,
                    Operation::Over(false) => a + scale(*alpha, 255 - a),
                    Operation::Mask => scale(a, inputs[1][mi + 3]),
                };
                si += 4;
                di += 4;
                mi += 4;
            }
        }
        invalidate_bitmap(bitmap);
    });
}
