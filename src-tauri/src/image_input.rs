use std::io::Cursor;

use base64::{engine::general_purpose::STANDARD, Engine};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

const MAX_FILE_BYTES: usize = 64 * 1024 * 1024;
const MAX_AXIS: u32 = 16384;
const MAX_PIXELS: u64 = 32 * 1024 * 1024;

fn validate_dimensions(width: u32, height: u32) -> Result<(), String> {
    if !(1..=MAX_AXIS).contains(&width)
        || !(1..=MAX_AXIS).contains(&height)
        || u64::from(width) * u64::from(height) > MAX_PIXELS
    {
        return Err("invalid or excessive image dimensions".into());
    }
    Ok(())
}

pub(crate) fn decode_image(input: &str) -> Result<DynamicImage, String> {
    let encoded = [
        "data:image/png;base64,",
        "data:image/jpeg;base64,",
        "data:image/jpg;base64,",
        "data:image/webp;base64,",
    ]
    .iter()
    .find_map(|prefix| input.strip_prefix(prefix))
    .unwrap_or(input);

    if encoded.len() > MAX_FILE_BYTES.div_ceil(3) * 4 {
        return Err("image exceeds 64 MiB".into());
    }
    let capacity = base64::decoded_len_estimate(encoded.len());
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(capacity)
        .map_err(|_| "unable to allocate image buffer")?;
    bytes.resize(capacity, 0);
    let size = STANDARD
        .decode_slice(encoded, &mut bytes)
        .map_err(|e| format!("failed to decode base64: {e}"))?;
    if size > MAX_FILE_BYTES {
        return Err("image exceeds 64 MiB".into());
    }
    bytes.truncate(size);

    let format = image::guess_format(&bytes).map_err(|_| "unknown image format")?;
    if !matches!(
        format,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP
    ) {
        return Err("unsupported image format".into());
    }

    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_AXIS);
    limits.max_image_height = Some(MAX_AXIS);
    reader.limits(limits);
    let decoder = reader
        .into_decoder()
        .map_err(|e| format!("invalid image header or dimensions: {e}"))?;
    let (width, height) = decoder.dimensions();
    validate_dimensions(width, height)?;
    DynamicImage::from_decoder(decoder).map_err(|e| format!("failed to decode image: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{engine::general_purpose::STANDARD, Engine};
    use image::{ImageFormat, RgbImage};
    use std::io::Cursor;

    #[test]
    fn accepts_raw_and_prefixed_supported_images() {
        for (mime, format) in [
            ("png", ImageFormat::Png),
            ("jpeg", ImageFormat::Jpeg),
            ("jpg", ImageFormat::Jpeg),
            ("webp", ImageFormat::WebP),
        ] {
            let mut bytes = Cursor::new(Vec::new());
            RgbImage::new(16, 8).write_to(&mut bytes, format).unwrap();
            let raw = STANDARD.encode(bytes.into_inner());
            let prefixed = format!("data:image/{mime};base64,{raw}");
            for input in [raw, prefixed] {
                let image = decode_image(&input).unwrap();
                assert_eq!((image.width(), image.height()), (16, 8));
            }
        }
    }

    #[test]
    fn bounds_pixel_count_independently_of_axis_length() {
        assert!(validate_dimensions(8192, 4096).is_ok());
        assert!(validate_dimensions(8192, 4097).is_err());
        assert!(validate_dimensions(1, 16385).is_err());
        assert!(validate_dimensions(0, 1).is_err());
        assert!(validate_dimensions(u32::MAX, u32::MAX).is_err());
    }

    #[test]
    fn rejects_invalid_data_urls_and_damaged_images() {
        for input in ["data:text/plain;base64,QQ==", "AAAA", "iVBORw0KGgo=", "???"] {
            assert!(decode_image(input).is_err());
        }
    }
}
