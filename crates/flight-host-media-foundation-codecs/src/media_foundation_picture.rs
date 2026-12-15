//! flight-compiler: rust-only

use crate::types::MediaFoundationPictureLayout;

/// Copies the visible `width` x `height` corner of a decoded Media Foundation picture into tight
/// I420 planes (Y, then U and V at half size rounded up). `data` is the locked output buffer: the
/// luma plane holds `coded_height` rows of `pitch` bytes, followed by the chroma the layout names,
/// whose rows are `pitch` bytes (NV12) or `pitch / 2` bytes (I420) and number `coded_height / 2`
/// rounded up. `None` when the visible size exceeds the coded one or the buffer is too short for
/// the layout it claims.
pub fn copy_media_foundation_picture_planes(
    layout: MediaFoundationPictureLayout,
    data: &[u8],
    pitch: usize,
    coded_height: usize,
    width: usize,
    height: usize,
) -> Option<(Box<[u8]>, Box<[u8]>, Box<[u8]>)> {
    if width == 0 || height == 0 || width > pitch || height > coded_height {
        return None;
    }
    let chroma_width = width.div_ceil(2);
    let chroma_height = height.div_ceil(2);
    let coded_chroma_rows = coded_height.div_ceil(2);
    let luma_size = pitch.checked_mul(coded_height)?;
    let copy_rows = |offset: usize, stride: usize, row_bytes: usize, rows: usize| {
        let mut plane = Vec::with_capacity(row_bytes * rows);
        for row in 0..rows {
            let start = offset + row * stride;
            plane.extend_from_slice(&data[start..start + row_bytes]);
        }
        return plane.into_boxed_slice();
    };
    match layout {
        MediaFoundationPictureLayout::Nv12 => {
            let chroma_size = pitch.checked_mul(coded_chroma_rows)?;
            if data.len() < luma_size.checked_add(chroma_size)? {
                return None;
            }
            let y = copy_rows(0, pitch, width, height);
            let mut u = Vec::with_capacity(chroma_width * chroma_height);
            let mut v = Vec::with_capacity(chroma_width * chroma_height);
            for row in 0..chroma_height {
                let start = luma_size + row * pitch;
                for pair in data[start..start + chroma_width * 2].as_chunks::<2>().0 {
                    u.push(pair[0]);
                    v.push(pair[1]);
                }
            }
            return Some((y, u.into_boxed_slice(), v.into_boxed_slice()));
        }
        MediaFoundationPictureLayout::I420 => {
            let chroma_pitch = pitch / 2;
            if chroma_width > chroma_pitch {
                return None;
            }
            let chroma_size = chroma_pitch.checked_mul(coded_chroma_rows)?;
            if data.len() < luma_size.checked_add(chroma_size.checked_mul(2)?)? {
                return None;
            }
            return Some((
                copy_rows(0, pitch, width, height),
                copy_rows(luma_size, chroma_pitch, chroma_width, chroma_height),
                copy_rows(
                    luma_size + chroma_size,
                    chroma_pitch,
                    chroma_width,
                    chroma_height,
                ),
            ));
        }
    }
}
