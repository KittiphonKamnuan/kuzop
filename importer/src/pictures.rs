//! A picture must be whole and of a kind the site build can resize: Zola stops the whole build
//! on a cut-off file, and its WebP encoder takes 8-bit RGB and RGBA only.

use std::io::Cursor;

use image::codecs::gif::GifDecoder;
use image::codecs::jpeg::JpegEncoder;
use image::{AnimationDecoder, ColorType, DynamicImage, ImageFormat};

use super::Res;

const JPEG_QUALITY: u8 = 95;

/// Decodes all of a PNG, JPEG, GIF or WebP picture; other kinds are not looked at.
/// Ok(None): good as it is. Ok(Some): the same picture as 8-bit RGB(A), in the same file format.
pub fn check(bytes: &[u8]) -> Res<Option<Vec<u8>>> {
    let Ok(format) = image::guess_format(bytes) else {
        return Ok(None);
    };
    match format {
        ImageFormat::Gif => {
            for frame in GifDecoder::new(Cursor::new(bytes))?.into_frames() {
                frame?;
            }
            return Ok(None);
        }
        // the decoder fills in what a cut-off JPEG is missing
        ImageFormat::Jpeg if !jpeg_is_whole(bytes) => {
            return Err("the JPEG is cut off (no end marker)".into());
        }
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP => {}
        _ => return Ok(None),
    }
    let picture = image::load_from_memory_with_format(bytes, format)?;
    if matches!(picture.color(), ColorType::Rgb8 | ColorType::Rgba8) {
        return Ok(None);
    }
    let picture = if picture.color().has_alpha() {
        DynamicImage::ImageRgba8(picture.to_rgba8())
    } else {
        DynamicImage::ImageRgb8(picture.to_rgb8())
    };
    let mut out = Vec::new();
    if format == ImageFormat::Jpeg {
        picture.write_with_encoder(JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY))?;
    } else {
        picture.write_to(&mut Cursor::new(&mut out), format)?;
    }
    Ok(Some(out))
}

/// True when the end marker follows the data of the last scan. Segments are skipped by their
/// length, so the end marker of a thumbnail inside one does not count.
fn jpeg_is_whole(bytes: &[u8]) -> bool {
    let mut i = 2; // after the start marker
    let mut scanned = false;
    while i + 1 < bytes.len() {
        if bytes[i] != 0xFF {
            i += 1; // compressed data of a scan
            continue;
        }
        match bytes[i + 1] {
            0xD9 => return scanned,
            // fill byte
            0xFF => i += 1,
            // markers without a length; 0x00 is a plain 0xFF in the data
            0x00 | 0x01 | 0xD0..=0xD8 => i += 2,
            marker => {
                let Some(len) = bytes.get(i + 2..i + 4) else {
                    return false;
                };
                scanned |= marker == 0xDA;
                i += 2 + usize::from(u16::from_be_bytes([len[0], len[1]]));
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Frame, RgbaImage, codecs::gif::GifEncoder};

    /// Not compressible to nothing, so that half a file is half a picture.
    fn noise(x: u32, y: u32) -> u8 {
        (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)).to_be_bytes()[1]
    }

    fn picture(color: ColorType) -> DynamicImage {
        let gray = image::GrayImage::from_fn(64, 48, |x, y| image::Luma([noise(x, y)]));
        let gray = DynamicImage::ImageLuma8(gray);
        match color {
            ColorType::L8 => gray,
            ColorType::La8 => DynamicImage::ImageLumaA8(gray.to_luma_alpha8()),
            ColorType::L16 => DynamicImage::ImageLuma16(gray.to_luma16()),
            ColorType::La16 => DynamicImage::ImageLumaA16(gray.to_luma_alpha16()),
            ColorType::Rgb16 => DynamicImage::ImageRgb16(gray.to_rgb16()),
            ColorType::Rgba16 => DynamicImage::ImageRgba16(gray.to_rgba16()),
            ColorType::Rgba8 => DynamicImage::ImageRgba8(gray.to_rgba8()),
            _ => DynamicImage::ImageRgb8(gray.to_rgb8()),
        }
    }

    fn encode(picture: &DynamicImage, format: ImageFormat) -> Vec<u8> {
        let mut out = Vec::new();
        picture
            .write_to(&mut Cursor::new(&mut out), format)
            .unwrap();
        out
    }

    fn animation() -> Vec<u8> {
        let mut out = Vec::new();
        let mut gif = GifEncoder::new(&mut out);
        for k in 0..2 {
            let frame = RgbaImage::from_fn(64, 48, |x, y| {
                image::Rgba([noise(x + k, y), noise(y, x), 0, 255])
            });
            gif.encode_frame(Frame::new(frame)).unwrap();
        }
        drop(gif);
        out
    }

    #[test]
    fn a_cut_off_picture_is_refused() {
        let rgb = picture(ColorType::Rgb8);
        for (name, whole) in [
            ("png", encode(&rgb, ImageFormat::Png)),
            ("jpeg", encode(&rgb, ImageFormat::Jpeg)),
            ("webp", encode(&rgb, ImageFormat::WebP)),
            ("gif", animation()),
        ] {
            assert!(check(&whole).unwrap().is_none(), "{name}");
            // half of it, and all but the last bytes of the data (second frame of the GIF)
            for keep in [whole.len() / 2, whole.len() * 9 / 10] {
                assert!(check(&whole[..keep]).is_err(), "{name} cut at {keep}");
            }
        }
        let jpeg = encode(&rgb, ImageFormat::Jpeg);
        assert!(check(&jpeg[..jpeg.len() - 2]).is_err());
        // bytes after the end marker do no harm
        assert!(check(&[jpeg.clone(), vec![0; 9]].concat()).is_ok());
        // the end marker of a thumbnail in an earlier segment is not the end
        let mut thumb = vec![0xFF, 0xD8, 0xFF, 0xE1, 0, 6, 0xFF, 0xDA, 0xFF, 0xD9];
        thumb.extend(&jpeg[2..jpeg.len() / 2]);
        assert!(!jpeg_is_whole(&thumb));
    }

    #[test]
    fn only_pictures_the_build_cannot_use_are_converted() {
        for color in [ColorType::Rgb8, ColorType::Rgba8] {
            assert!(
                check(&encode(&picture(color), ImageFormat::Png))
                    .unwrap()
                    .is_none()
            );
        }
        for (color, format, want) in [
            (ColorType::L8, ImageFormat::Png, ColorType::Rgb8),
            (ColorType::La8, ImageFormat::Png, ColorType::Rgba8),
            (ColorType::L16, ImageFormat::Png, ColorType::Rgb8),
            (ColorType::La16, ImageFormat::Png, ColorType::Rgba8),
            (ColorType::Rgb16, ImageFormat::Png, ColorType::Rgb8),
            (ColorType::Rgba16, ImageFormat::Png, ColorType::Rgba8),
            (ColorType::L8, ImageFormat::Jpeg, ColorType::Rgb8),
        ] {
            let bytes = encode(&picture(color), format);
            let new = check(&bytes).unwrap().expect("converted");
            assert_eq!(image::guess_format(&new).unwrap(), format, "{color:?}");
            let got = image::load_from_memory(&new).unwrap();
            assert_eq!((got.color(), got.width(), got.height()), (want, 64, 48));
            assert!(check(&new).unwrap().is_none(), "{color:?} twice");
        }
    }
}
