#[test]
fn median_and_nearest_rank_p95_handle_even_and_odd_samples() {
    assert_eq!(summary(&[4., 1., 3., 2.]), (2.5, 4.));
    assert_eq!(summary(&[3., 1., 2.]), (2., 3.));
    assert_eq!(
        summary(&(1..=20).map(f64::from).collect::<Vec<_>>()),
        (10.5, 19.)
    );
}

fn summary(samples: &[f64]) -> (f64, f64) {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable_by(f64::total_cmp);
    let n = sorted.len();
    let median = (sorted[(n - 1) / 2] + sorted[n / 2]) / 2.;
    (median, sorted[(95 * n).div_ceil(100) - 1])
}

use super::*;
use image::{DynamicImage, RgbaImage};
use std::time::Instant;

#[test]
fn quality_measures_rgb_error_and_preserves_alpha() {
    let before = DynamicImage::ImageRgba8(RgbaImage::from_pixel(2, 1, image::Rgba([1, 2, 3, 4])));
    let after = DynamicImage::ImageRgba8(RgbaImage::from_pixel(2, 1, image::Rgba([2, 3, 4, 4])));
    assert!((psnr(&before, &after) - 48.1308).abs() < 0.0001);
    assert!(psnr(&before, &before).is_infinite());
    let encoded = encode_image_to_base64(&after, 100).unwrap();
    assert_eq!(decode_image(&encoded).unwrap().to_rgba8(), after.to_rgba8());
}

#[test]
fn rejects_pointer_instead_of_benchmarking_fallback() {
    let file = std::env::temp_dir().join(format!("{}.onnx", uuid::Uuid::new_v4()));
    std::fs::write(&file, b"version https://git-lfs.github.com/spec/v1\n").unwrap();
    let result = load_model(&file);
    std::fs::remove_file(file).unwrap();
    assert!(matches!(result, Err(e) if e.contains("Git LFS pointer")));
}

#[test]
#[ignore = "release CPU benchmark requires HOPE_MODELS and HOPE_IMAGE"]
fn cpu_baseline() {
    let algorithm = std::env::var("HOPE_ALGORITHM").unwrap_or_else(|_| "noise".into());

    let model = (algorithm != "fallback").then(|| load_case(&algorithm));
    measure(&algorithm, model);
}

fn psnr(before: &DynamicImage, after: &DynamicImage) -> f64 {
    let (a, b) = (before.to_rgb8(), after.to_rgb8());
    assert_eq!(a.dimensions(), b.dimensions());
    let error: f64 = a
        .iter()
        .zip(b.iter())
        .map(|(x, y)| f64::from(x.abs_diff(*y)).powi(2))
        .sum();
    10. * (255_f64.powi(2) * a.len() as f64 / error).log10()
}

type Run = fn(&mut Session, &Array4<f32>) -> Result<f32, String>;

fn load_case(name: &str) -> (Session, Run, AlgorithmParams) {
    assert!(
        crate::onnx_integration::capabilities::build_execution_providers().is_empty(),
        "Run model benchmarks on a CPU-only build without acceleration providers"
    );
    let path = std::path::PathBuf::from(std::env::var_os("HOPE_MODELS").unwrap())
        .join(format!("{name}_algorithm.onnx"));
    let start = Instant::now();
    let mut session = load_model(&path).unwrap();
    println!("{name} load_ms={:.3}", ms(start));
    let state = ProtectionState::default();
    state.is_cancelled.store(true, Ordering::SeqCst);
    let cancelled = apply_model_protection(
        &DynamicImage::new_rgb8(224, 224),
        &mut session,
        &get_noise_params(0.3),
        1,
        &mut |_, _| panic!("inference after cancellation"),
        None,
        &state,
    );
    assert_eq!(cancelled.unwrap_err(), "Protection cancelled");
    match name {
        "noise" => (session, run_noise_model, get_noise_params(0.3)),
        "glaze" => (
            session,
            |s, t| run_glaze_model(s, t, 0),
            get_glaze_params(0.3),
        ),
        "nightshade" => (
            session,
            |s, t| run_nightshade_model(s, t, 0),
            get_nightshade_params(0.3),
        ),
        _ => panic!("unknown model"),
    }
}

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.
}

fn setting(key: &str, default: u32) -> u32 {
    let value = std::env::var(key).map_or(default, |v| v.parse().unwrap());
    assert!(value > 0);
    value
}

fn measure(name: &str, mut model: Option<(Session, Run, AlgorithmParams)>) {
    use sha2::{Digest, Sha256};
    use std::{cell::RefCell, rc::Rc};
    let size = setting("HOPE_SIZE", 512);
    let samples = setting("HOPE_SAMPLES", 3);
    let iterations = setting("HOPE_ITERATIONS", 1);
    let source = image::open(std::env::var_os("HOPE_IMAGE").unwrap())
        .unwrap()
        .resize_to_fill(size, size, image::imageops::FilterType::Triangle);
    let input = encode_image_to_base64(&source, 100).unwrap();
    let state = ProtectionState::default();
    let mut rows = Vec::new();
    let mut digest = None;
    println!(
        "{name} size={size} iterations={iterations} samples={samples} rayon={}",
        rayon::current_num_threads()
    );
    for sample in 0..=samples {
        let times = Rc::new(RefCell::new(Vec::new()));
        let calls = times.clone();
        let start = Instant::now();
        let img = decode_image(&input).unwrap();
        let decode = ms(start);
        let output = if let Some((session, run, params)) = &mut model {
            let run = *run;
            apply_model_protection(
                &img,
                session,
                params,
                iterations,
                &mut move |s, t| {
                    let t0 = Instant::now();
                    let loss = run(s, t)?;
                    calls.borrow_mut().push((ms(t0), loss));
                    assert!(loss.is_finite());
                    Ok(loss)
                },
                None,
                &state,
            )
            .unwrap()
        } else {
            apply_fallback_noise(&img, 0.3, 1, iterations, || {
                state.is_cancelled.load(Ordering::SeqCst)
            })
            .unwrap()
        };
        let processed = ms(start);
        let encoded = encode_image_to_base64(&output, 92).unwrap();
        let total = ms(start);
        let times = times.borrow();
        let inference = times.iter().map(|v| v.0).sum::<f64>();
        let row = [
            total,
            decode,
            processed - decode - inference,
            inference,
            total - processed,
        ];
        let hash = hex(&Sha256::digest(output.as_bytes()));
        let losses = loss_fingerprint(&times);
        let measured = (&hash, &losses);
        let expected = digest.get_or_insert_with(|| (hash.clone(), losses.clone()));
        assert_eq!(measured, (&expected.0, &expected.1));
        if sample == 0 {
            if model.is_some() {
                println!("loss_sha256={losses}");
            }
            let raw = psnr(&img, &output);
            assert!(raw.is_finite());
            println!(
                "first_ms={row:.3?} calls={} raw_db={raw:.4} jpeg_db={:.4} sha256={hash}",
                times.len(),
                psnr(&img, &decode_image(&encoded).unwrap())
            );
        } else {
            rows.push(row);
        }
        if model.is_some() {
            let tiles = size
                .saturating_sub(types::TILE_OVERLAP)
                .div_ceil(types::TILE_SIZE - types::TILE_OVERLAP)
                .max(1)
                .pow(2);
            assert_eq!(
                times.len(),
                (tiles * iterations) as usize * 2 * types::SPSA_DIRECTIONS_PER_ITER
            );
        }
    }
    for (i, label) in [
        "total",
        "decode",
        "processing_excluding_inference",
        "inference",
        "encode",
    ]
    .iter()
    .enumerate()
    {
        let values: Vec<_> = rows.iter().map(|r| r[i]).collect();
        let (median, p95) = summary(&values);
        println!("{label}_ms median={median:.3} p95={p95:.3} warm={values:.3?}");
    }
}

#[test]
fn fallback_matches_reference_pixels_and_preserves_alpha() {
    let image = DynamicImage::ImageRgba8(RgbaImage::from_fn(39, 27, |x, y| {
        image::Rgba([x as u8, 127, y as u8, 42])
    }));
    let result = apply_fallback_noise(&image, 0.3, u32::MAX, 7, || false)
        .unwrap()
        .to_rgba8();
    assert!(result.pixels().all(|p| p[3] == 42));
    for (x, y, expected) in [
        (0, 0, [0, 123, 0]),
        (3, 9, [0, 170, 0]),
        (7, 5, [17, 113, 22]),
        (11, 11, [0, 177, 2]),
        (21, 23, [0, 183, 0]),
        (38, 26, [34, 88, 38]),
    ] {
        let pixel = result.get_pixel(x, y);
        for c in 0..3 {
            assert!(pixel[c].abs_diff(expected[c]) <= 1);
        }
    }
}

#[test]
fn loss_fingerprint_tracks_values_in_order() {
    assert_eq!(
        loss_fingerprint(&[(1., 0.5)]),
        loss_fingerprint(&[(2., 0.5)])
    );
    assert_ne!(
        loss_fingerprint(&[(1., 0.5), (2., 0.2)]),
        loss_fingerprint(&[(1., 0.2), (2., 0.5)])
    );
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut s, byte| {
        use std::fmt::Write;
        write!(s, "{byte:02x}").unwrap();
        s
    })
}

fn loss_fingerprint(samples: &[(f64, f32)]) -> String {
    use sha2::{Digest, Sha256};
    let mut digest = Sha256::new();
    for (_, loss) in samples {
        digest.update(loss.to_le_bytes());
    }
    hex(&digest.finalize())
}
