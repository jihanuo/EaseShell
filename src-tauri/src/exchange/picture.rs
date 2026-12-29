//! Normalize a single image, stripping clipboard metadata and animation.
use super::{IMAGE_LIMIT, R};
use png::{BitDepth, ColorType, Decoder, Encoder, Limits, Transformations};
pub(super) const RAW_LIMIT: usize = 64 * 1024 * 1024;
const TOO_LARGE: &str = "图片过大，请使用不超过 1600 万像素、16 MiB 的 PNG";
const BAD: &str = "无法读取剪贴板图片";

pub(super) fn dimensions(w: u32, h: u32) -> R<usize> {
    let n = (w as usize).checked_mul(h as usize).ok_or(TOO_LARGE)?;
    if n == 0 || n > RAW_LIMIT / 4 || w > 16384 || h > 16384 {
        return Err(TOO_LARGE.into());
    }
    Ok(n)
}
fn encode(w: u32, h: u32, color: ColorType, pixels: &[u8]) -> R<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut encoder = Encoder::new(&mut out, w, h);
        encoder.set_color(color);
        encoder.set_depth(BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header().map_err(|_| BAD)?;
        writer.write_image_data(pixels).map_err(|_| BAD)?;
        writer.finish().map_err(|_| BAD)?;
    }
    if out.len() > IMAGE_LIMIT {
        return Err(TOO_LARGE.into());
    }
    Ok(out)
}
pub(super) fn normalize(bytes: &[u8]) -> R<Vec<u8>> {
    if bytes.len() > IMAGE_LIMIT {
        return Err(TOO_LARGE.into());
    }
    let mut decoder =
        Decoder::new_with_limits(std::io::Cursor::new(bytes), Limits { bytes: RAW_LIMIT });
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder.set_transformations(Transformations::normalize_to_color8());
    let header = decoder.read_header_info().map_err(|_| BAD)?;
    dimensions(header.width, header.height)?;
    let mut reader = decoder.read_info().map_err(|_| BAD)?;
    let size = reader
        .output_buffer_size()
        .filter(|n| *n <= RAW_LIMIT)
        .ok_or(TOO_LARGE)?;
    let mut pixels = vec![0; size];
    let info = reader.next_frame(&mut pixels).map_err(|_| BAD)?;
    encode(
        info.width,
        info.height,
        info.color_type,
        &pixels[..info.buffer_size()],
    )
}
#[cfg(any(windows, test))]
pub(super) fn dib(b: &[u8]) -> R<Vec<u8>> {
    if b.len() < 40 {
        return Err(BAD.into());
    }
    let field =
        |offset| u32::from_le_bytes([b[offset], b[offset + 1], b[offset + 2], b[offset + 3]]);
    let header = field(0) as usize;
    let w = field(4);
    let height = field(8) as i32;
    let h = height.unsigned_abs();
    let pixels = dimensions(w, h)?;
    let depth = u16::from_le_bytes([b[14], b[15]]);
    let compression = field(16);
    if !matches!(header, 40 | 52 | 56 | 108 | 124)
        || b.len() < header
        || !matches!(depth, 24 | 32)
        || b[12..14] != [1, 0]
        || !matches!(compression, 0 | 3)
        || field(32) != 0
    {
        return Err(BAD.into());
    }
    let start = if compression == 3 {
        if depth != 32
            || b.len() < 52
            || field(40) != 0xff0000
            || field(44) != 0xff00
            || field(48) != 0xff
        {
            return Err(BAD.into());
        }
        header.max(52)
    } else {
        header
    };
    let bytes = depth as usize / 8;
    let stride = (w as usize * bytes).next_multiple_of(4);
    let rows = b.get(start..start + stride * h as usize).ok_or(BAD)?;
    // BI_RGB's fourth byte is reserved, not an alpha channel.
    let alpha = compression == 3 && header >= 56 && field(52) == 0xff000000;
    let mut out = Vec::with_capacity(pixels * 4);
    for y in 0..h {
        let row = if height < 0 { y } else { h - 1 - y } as usize * stride;
        for px in rows[row..row + w as usize * bytes].chunks_exact(bytes) {
            out.extend([px[2], px[1], px[0], if alpha { px[3] } else { 255 }]);
        }
    }
    encode(w, h, ColorType::Rgba, &out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_padded_bgr_to_png() {
        let mut sample = vec![0; 40];
        sample[0] = 40;
        sample[4] = 1;
        sample[8] = 2;
        sample[12] = 1;
        sample[14] = 24;
        sample.extend([10, 20, 30, 0, 40, 50, 60, 0]);
        let image = normalize(&dib(&sample).unwrap()).unwrap();
        let mut decoder = Decoder::new(std::io::Cursor::new(image))
            .read_info()
            .unwrap();
        let mut px = [0; 8];
        decoder.next_frame(&mut px).unwrap();
        assert_eq!(px, [60, 50, 40, 255, 30, 20, 10, 255]);
        for n in 0..sample.len() {
            assert!(dib(&sample[..n]).is_err());
        }
        sample[6] = 255;
        assert!(dib(&sample).is_err());
        assert!(normalize(&[0; 123]).is_err());
        assert!(dimensions(65535, 65535).is_err());
    }
}
