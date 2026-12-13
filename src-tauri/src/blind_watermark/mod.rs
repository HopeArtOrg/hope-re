use std::io::Cursor;

use base64::{engine::general_purpose::STANDARD, Engine};
use bitvec::{order::Lsb0, view::BitView};
use blind_watermark::prelude::{BlockCutted, WatermarkConfig, WatermarkMode, YCrBrAMat};
use image::{DynamicImage, ImageFormat, Rgba32FImage};

use crate::image_input::decode_image;

const MAX_WATERMARK_BYTES: usize = 4096;
const MAX_WATERMARK_PIXELS: u64 = 16 * 1024 * 1024;

fn config(seed: Option<u64>) -> WatermarkConfig {
    match seed {
        Some(seed) => WatermarkConfig {
            mode: WatermarkMode::Strategy(seed),
            strength_2: Some(20),
            ..WatermarkConfig::default()
        },
        None => WatermarkConfig::default(),
    }
}

fn prepare_blocks(input: String, length: usize) -> Result<BlockCutted, String> {
    if !(1..=MAX_WATERMARK_BYTES).contains(&length) {
        return Err(format!(
            "watermark_len must be between 1 and {MAX_WATERMARK_BYTES}"
        ));
    }

    let image = decode_image(&input)?;
    drop(input);
    let (width, height) = (image.width(), image.height());
    if u64::from(width) * u64::from(height) > MAX_WATERMARK_PIXELS {
        return Err("image dimensions exceed watermark limit".into());
    }
    let blocks = (width.div_ceil(2) / 4) * (height.div_ceil(2) / 4);
    if length * 8 > blocks as usize {
        return Err("watermark exceeds image capacity".into());
    }

    let matrix = YCrBrAMat::from(image.into_rgba32f());
    Ok(matrix.add_padding().dwt().cut())
}

#[tauri::command]
pub async fn embed_watermark(
    image_base64: String,
    watermark: String,
    seed: Option<u64>,
) -> Result<String, String> {
    let blocks = prepare_blocks(image_base64, watermark.len())?;
    let bits = watermark.as_bytes().view_bits::<Lsb0>();
    let processed = blocks
        .embed_watermark_bits(bits, &config(seed))
        .assemble()
        .idwt()
        .remove_padding();
    let image = DynamicImage::ImageRgba32F(Rgba32FImage::from(processed)).into_rgb8();
    let mut output = Cursor::new(Vec::new());
    image
        .write_to(&mut output, ImageFormat::Png)
        .map_err(|e| format!("failed to encode watermark: {e}"))?;
    let mut encoded = String::from("data:image/png;base64,");
    STANDARD.encode_string(output.into_inner(), &mut encoded);
    Ok(encoded)
}

#[tauri::command]
pub async fn extract_watermark(
    image_base64: String,
    watermark_len: usize,
    seed: Option<u64>,
) -> Result<String, String> {
    let blocks = prepare_blocks(image_base64, watermark_len)?;
    let bits = blocks.extract_watermark_bits(watermark_len * 8, &config(seed));
    String::from_utf8(bits.into_vec()).map_err(|e| format!("failed to extract watermark: {e}"))
}
