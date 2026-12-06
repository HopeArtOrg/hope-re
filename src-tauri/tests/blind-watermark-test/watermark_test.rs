use std::io::Cursor;

use base64::Engine;
use hope_remake_lib::blind_watermark::{embed_watermark, extract_watermark};
use image::{ImageBuffer, ImageFormat, Rgb};

const WATERMARK: &str = "hope-re-test";

fn sample_png_base64() -> String {
    let image: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(256, 256, |x, y| {
        Rgb([(x % 256) as u8, (y % 256) as u8, 160])
    });

    let mut cursor = Cursor::new(Vec::new());

    image
        .write_to(&mut cursor, ImageFormat::Png)
        .expect("sample image must encode");

    let encoded = base64::engine::general_purpose::STANDARD.encode(cursor.into_inner());

    format!("data:image/png;base64,{encoded}")
}

#[test]
fn rejects_invalid_base64() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");

    let result = runtime.block_on(embed_watermark(
        "not-an-image".to_string(),
        WATERMARK.to_string(),
        None,
    ));

    assert!(result.is_err());
}

#[test]
fn rejects_empty_watermark_length() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");

    let result = runtime.block_on(extract_watermark(sample_png_base64(), 0, None));

    assert!(result.is_err());
}

#[test]
fn watermark_round_trip() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let runtime = runtime.block_on(async {
        let embedded = embed_watermark(sample_png_base64(), WATERMARK.to_string(), Some(7)).await?;
        extract_watermark(embedded, WATERMARK.len(), Some(7)).await
    });

    assert_eq!(runtime.expect("watermark round trip"), WATERMARK);
}
