use image::DynamicImage;
use rayon::prelude::*;

fn seeded_rand(seed: u32) -> f32 {
    let mut state = seed;
    state = state.wrapping_mul(1103515245).wrapping_add(12345);
    ((state >> 16) & 0x7fff) as f32 / 32768.0
}

fn seeded_rand_pair(seed: u32) -> (f32, f32) {
    let a = seeded_rand(seed);
    let b = seeded_rand(seed.wrapping_mul(2654435761));
    (a, b)
}

pub fn apply_fallback_noise(
    img: &DynamicImage,
    intensity: f32,
    seed: u32,
    iterations: u32,
    mut cancelled: impl FnMut() -> bool,
) -> Result<DynamicImage, String> {
    let mut rgba = img.to_rgba8();
    let width = rgba.width();
    let height = rgba.height();
    let num_pixels = (width * height) as usize;
    let iterations = iterations.max(1);
    let epsilon = intensity * 255.0;

    if num_pixels == 0 {
        return Ok(DynamicImage::ImageRgba8(rgba));
    }
    let mut perturbation = vec![[0.0f32; 3]; num_pixels];
    let mut horizontal = vec![0.0f32; width as usize];

    for k in 0..iterations {
        if cancelled() {
            return Err("Protection cancelled".to_string());
        }
        let step_size = epsilon / (1.0 + k as f32 * 0.3);
        let iter_seed = seed.wrapping_add(k.wrapping_mul(7919));

        let noise_scales: [u32; 3] = [4 + (k % 6) * 2, 8 + (k % 5) * 4, 16 + (k % 4) * 8];

        let (phase_x, phase_y) = seeded_rand_pair(iter_seed.wrapping_add(k));
        let freq = (2.0 + (k % 7) as f32) * std::f32::consts::PI * 2.0;

        for (x, value) in horizontal.iter_mut().enumerate() {
            *value = (x as f32 * freq / width as f32 + phase_x * std::f32::consts::TAU).sin();
        }

        perturbation
            .par_chunks_mut(width as usize)
            .enumerate()
            .for_each_init(
                || vec![[0.0f32; 3]; width as usize],
                |noise, (y, row)| {
                    noise.fill([0.0; 3]);
                    for (si, &scale) in noise_scales.iter().enumerate() {
                        let row_seed = iter_seed
                            .wrapping_add((y as u32 / scale).wrapping_mul(17))
                            .wrapping_add(si as u32 * 9973);
                        let weight = 1.0 / (si as f32 + 1.0);
                        for (bx, block) in noise.chunks_mut(scale as usize).enumerate() {
                            let seed = row_seed.wrapping_add((bx as u32).wrapping_mul(31));
                            let rgb = [1, 2, 3]
                                .map(|i| (seeded_rand(seed.wrapping_add(i)) - 0.5) * weight);
                            for pixel in block {
                                for c in 0..3 {
                                    pixel[c] += rgb[c];
                                }
                            }
                        }
                    }
                    let vertical =
                        (y as f32 * freq / height as f32 + phase_y * std::f32::consts::TAU).cos();
                    for ((pixel, delta), x) in row.iter_mut().zip(noise.iter()).zip(&horizontal) {
                        let wave = x * vertical * 0.15;
                        let waves = [wave, wave * 0.8, wave * 1.2];
                        for c in 0..3 {
                            pixel[c] = (pixel[c] + (delta[c] + waves[c]) * step_size)
                                .clamp(-epsilon, epsilon);
                        }
                    }
                },
            );
    }

    rgba.as_mut()
        .par_chunks_mut(4)
        .zip(perturbation.par_iter())
        .for_each(|(pixel, delta)| {
            for c in 0..3 {
                pixel[c] = (pixel[c] as f32 + delta[c]).clamp(0.0, 255.0) as u8;
            }
        });

    Ok(DynamicImage::ImageRgba8(rgba))
}

pub fn encode_image_to_base64(img: &DynamicImage, quality: u8) -> Result<String, String> {
    let pixel_count = (img.width() * img.height()) as usize;
    let estimated_size = if quality < 100 {
        pixel_count / 4
    } else {
        pixel_count * 3
    };
    let mut output = std::io::Cursor::new(Vec::with_capacity(estimated_size));

    if quality < 100 {
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut output, quality);
        img.to_rgb8()
            .write_with_encoder(encoder)
            .map_err(|e| format!("Failed to encode image as JPEG: {}", e))?;
        let encoded = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            output.into_inner(),
        );
        Ok(format!("data:image/jpeg;base64,{}", encoded))
    } else {
        img.write_to(&mut output, image::ImageFormat::Png)
            .map_err(|e| format!("Failed to encode image as PNG: {}", e))?;
        let encoded = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            output.into_inner(),
        );
        Ok(format!("data:image/png;base64,{}", encoded))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_stops_when_cancelled_between_iterations() {
        let mut checks = 0;
        let result = apply_fallback_noise(&DynamicImage::new_rgb8(32, 32), 0.3, 1, 375, || {
            checks += 1;
            checks == 2
        });
        assert_eq!(result.unwrap_err(), "Protection cancelled");
        assert_eq!(checks, 2);
    }
}
