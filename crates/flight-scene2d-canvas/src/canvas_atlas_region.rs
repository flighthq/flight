//! flight-compiler: target-native

//! Drawing one packed texture-atlas rectangle upright into a Canvas 2D context.

// flight-lint: allow-file(contract-vocabulary) D17 atlas regions are drawn through the host Canvas 2D API trait object
// flight-lint: allow-file(f64) D1: destination rectangles are the TS Number lane drawImage carries

use flight_host::{Canvas2DContext, HostImageSource};
use flight_textureatlas::{TextureAtlasRegion, TextureAtlasRotation};

/// Draws `region` of `source` upright into the destination rectangle in the context's current
/// local space (TS `drawCanvasAtlasRegion`). TexturePacker and Starling store a rotated frame
/// clockwise and libGDX counterclockwise; the matching inverse quarter-turn maps either to the
/// logical destination without materializing an unrotated image.
pub fn draw_canvas_atlas_region(
    context: &dyn Canvas2DContext,
    source: &HostImageSource,
    region: &TextureAtlasRegion,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    let (rx, ry) = (f64::from(region.x), f64::from(region.y));
    let (rw, rh) = (f64::from(region.width), f64::from(region.height));
    if region.rotation == TextureAtlasRotation::None {
        context.draw_image_region(source, rx, ry, rw, rh, x, y, width, height);
        return;
    }
    let scale_x = width / rh;
    let scale_y = height / rw;
    context.save();
    if region.rotation == TextureAtlasRotation::Counterclockwise90 {
        context.transform(
            0.0,
            scale_y,
            -scale_x,
            0.0,
            x + scale_x * (ry + rh),
            y - scale_y * rx,
        );
    } else {
        context.transform(
            0.0,
            -scale_y,
            scale_x,
            0.0,
            x - scale_x * ry,
            y + scale_y * (rx + rw),
        );
    }
    context.draw_image_region(source, rx, ry, rw, rh, rx, ry, rw, rh);
    context.restore();
}
