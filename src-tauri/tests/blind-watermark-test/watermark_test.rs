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

#[test]
fn watermark_utf8_round_trip() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let text = "希望 Chào";
    runtime.block_on(async {
        for seed in [None, Some(7)] {
            let signed = embed_watermark(sample_png_base64(), text.into(), seed)
                .await
                .unwrap();
            assert!(signed.starts_with("data:image/png;base64,"));
            assert_eq!(
                extract_watermark(signed, text.len(), seed).await.unwrap(),
                text
            );
        }
    });
}

#[test]
fn checks_byte_limits_before_image_decode() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    runtime.block_on(async {
        for text in [String::new(), "界".repeat(1366)] {
            let length = text.len();
            for error in [
                embed_watermark(String::new(), text, None)
                    .await
                    .unwrap_err(),
                extract_watermark(String::new(), length, None)
                    .await
                    .unwrap_err(),
            ] {
                assert!(error.contains("between 1 and 4096"), "{error}");
            }
        }
        assert!(embed_watermark(String::new(), "é".repeat(2048), None)
            .await
            .unwrap_err()
            .contains("image"));
    });
}

#[test]
fn rejects_messages_larger_than_image_capacity() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    runtime.block_on(async {
        let input = sample_png_base64();
        assert!(embed_watermark(input.clone(), "a".repeat(129), None)
            .await
            .is_err());
        assert!(extract_watermark(input, 129, None).await.is_err());
    });
}

#[test]
fn rejects_excessive_dimensions() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let mut png = Cursor::new(Vec::new());
    image::RgbImage::new(16385, 8)
        .write_to(&mut png, ImageFormat::Png)
        .unwrap();
    let input = base64::engine::general_purpose::STANDARD.encode(png.into_inner());
    let error = runtime
        .block_on(extract_watermark(input, 1, None))
        .unwrap_err();
    assert!(error.contains("dimensions"), "{error}");
}

#[test]
fn rejects_unsupported_image_formats() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let mut bmp = Cursor::new(Vec::new());
    image::RgbImage::new(64, 64)
        .write_to(&mut bmp, ImageFormat::Bmp)
        .unwrap();
    let input = base64::engine::general_purpose::STANDARD.encode(bmp.into_inner());
    let error = runtime
        .block_on(embed_watermark(input, "x".into(), None))
        .unwrap_err();
    assert!(error.contains("unsupported"), "{error}");
}

#[test]
fn checks_input_size_before_base64_decode() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let input = "!".repeat((64_usize * 1024 * 1024).div_ceil(3) * 4 + 1);
    let error = runtime
        .block_on(extract_watermark(input, 1, None))
        .unwrap_err();
    assert!(error.contains("64 MiB"), "{error}");
}
