// Film effects implementation for the film emulation pipeline
// Migrated and optimized from wedding-poc JavaScript implementation

use wasm_bindgen::prelude::*;
use rand::{Rng as RandRng, SeedableRng};
use rand_pcg::Pcg32;
use image::{ImageBuffer, RgbImage};
use serde::{Deserialize, Serialize};

// Import the console.log macro
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

use crate::utils;
use crate::color;

// Configuration structures for film effects
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GrainConfig {
    pub amount: f32,
    pub size: f32,
    pub roughness: f32,
    pub chroma: f32,
}

// ============================================================================
// HALATION EFFECT - Simpler AgX-inspired implementation
// ============================================================================
//
// The new halation pass intentionally mirrors the behaviour described by
// AgX-Emulsion: take a very small fraction of each colour layer, blur it,
// and blend it back as extra light. No multi-phase chemistry, no overlay
// tricks, just gentle diffusion controlled by three numbers per channel.

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HalationConfig {
    pub amount: f32,           // Overall strength multiplier
    pub sigma: f32,            // Base blur size in “sigma” units
    pub tint: Vec<f32>,        // Base colour tint [R, G, B]
    pub source_limiter: f32,   // Highlight threshold (0-1)
    pub background_gain: f32,  // Shadow falloff (0-1)
    pub smoothness: f32,       // Rim softness (controls yellow blur thickness)
    pub global_diffusion: f32, // Unused (kept for compatibility)
    pub hue_shift: f32,        // Optional hue modulation (-1..1)
    pub blue_compensation: f32,// Optional cool compensation (0-1)
    pub impact: f32,           // Additional strength multiplier
    #[serde(default = "default_halation_spread")]
    pub spread: f32,           // New: reach vs intensity trade-off (1.0 = default)

    pub red_amount: f32,
    pub green_amount: f32,
    pub blue_amount: f32,

    pub red_sigma: f32,
    pub green_sigma: f32,
    pub blue_sigma: f32,

    #[serde(default = "default_micro_gate_strength")]
    pub micro_gate_strength: f32, // 0 = disabled, 1 = strong suppression of micro highlights
    #[serde(default = "default_micro_gate_bias")]
    pub micro_gate_bias: f32,     // Bias threshold toward smaller/larger source areas (-1..1)

    // The remaining fields are preserved so presets keep compiling, but are
    // unused by the simplified implementation.
    pub emulsion_layers: u32,
    pub layer1_diffusion: f32,
    pub layer2_diffusion: f32,
    pub layer3_diffusion: f32,
    pub inter_layer_coupling: f32,
    pub spectral_mode: bool,
    pub red_response_boost: f32,
    pub green_response_boost: f32,
    pub blue_response_boost: f32,
    pub film_stock_type: String,
}

fn default_micro_gate_strength() -> f32 { 0.00 }
fn default_micro_gate_bias() -> f32 { -0.60 }
fn default_halation_spread() -> f32 { 2.50 }

// (Removed BloomConfig, VignetteConfig, and FadeConfig)

// ============================================================================
// FILMGRAINER-BASED GRAIN ALGORITHM
// ============================================================================
// 
// The grain implementation is inspired by filmgrainer:
// https://github.com/larspontoppidan/filmgrainer/tree/main/filmgrainer
// 
// The algorithm creates natural photographic film grain through:
//
// 1. GAUSSIAN NOISE GENERATION
//    - Generates Gaussian-distributed random noise with configurable power
//    - Uses Box-Muller transform: sqrt(-2*ln(U1)) * cos(2*pi*U2)
//    - Creates noise at a smaller resolution (determined by grain_size)
//
// 2. GRAIN SIZE SCALING  
//    - Empirically-chosen grain sizes maintain consistent visual appearance:
//      - Type 1: 0.8x scaling, power 63  (fine grain)
//      - Type 2: 1.0x scaling, power 45  (basic fine grain)
//      - Type 3: 1.5x scaling, power 50  (coarse grain)
//      - Type 4: 1.67x scaling, power 50 (coarser grain)
//    - These values were empirically determined in filmgrainer to keep
//      the standard deviation of pixel values consistent across types
//
// 3. BILINEAR RESAMPLING
//    - Upscales the small noise buffer to image dimensions
//    - Uses bilinear interpolation to ensure smooth grain transitions
//    - Maintains grain coherence without obvious grid artifacts
//
// 4. LUMINANCE-BASED DEVELOPMENT MAP
//    - Creates a 256-entry lookup table mapping original pixel brightness
//      to grain intensity multiplier
//    - Shadows (0-160): Grain intensity increases gradually (avoids noise in blacks)
//    - Midtones (160-200): Full grain development at 0.5 intensity
//    - Highlights (200-255): Grain intensity decreases (prevents blown-out noise)
//    - This mimics real film where grain is less visible in extremes
//
// 5. PER-CHANNEL APPLICATION
//    - Applies grain independently to R, G, B channels
//    - Uses the development map to blend grain based on pixel luminance
//    - Supports roughness parameter to modulate texture appearance
//    - Supports optional chromatic grain for artistic effects
//
// KEY DESIGN DECISIONS:
// - Grain generation is deterministic (fixed seed 12345) for reproducibility
// - Grain mask is generated in linear space and applied to sRGB pixels
// - Development boundaries (160, 200) come from statistical analysis
//   of real film in the original filmgrainer research
// - Bilinear resampling avoids the sharper artifacts of nearest-neighbor
// - Box-Muller transform provides proper Gaussian distribution vs simple noise
//
// ============================================================================

// Apply grain effect to image data using filmgrainer-style algorithm
pub fn apply_grain(
    image_rgba: &[u8],
    width: usize,
    height: usize,
    config: &GrainConfig,
    film_strength: f32
) -> Result<Vec<u8>, JsValue> {
    let base_strength = config.amount * film_strength;
    if base_strength <= 1e-6 {
        console_log!("Grain strength too small, skipping");
        return Ok(image_rgba.to_vec());
    }

    // Filmgrainer typically runs with overall power around 0.6-0.9.
    // Map our UI-friendly values into that working range for the lookup map.
    let noise_power = utils::clamp(base_strength * 8.0, 0.05, 1.2);
    console_log!("Applying filmgrainer-style grain (power: {:.3})", noise_power);

    let (grain_size, grain_gauss) = get_grain_type_params(config.size);
    let saturation = if config.chroma <= 1e-6 { -1.0 } else { utils::clamp(config.chroma, 0.0, 1.0) };

    let grain_mask = generate_grain_mask(
        width,
        height,
        grain_size,
        grain_gauss * (1.0 + (utils::clamp(config.roughness, 0.0, 1.0) - 0.5) * 0.4),
        saturation,
        12345,
    )?;

    let rough = utils::clamp(config.roughness, 0.0, 1.0);
    let shadow_level = utils::lerp(0.15, 0.3, rough);
    let highlight_level = utils::lerp(0.16, 0.26, 1.0 - rough * 0.6);

    let grain_map = GrainLookup::calculate(1.0, noise_power, shadow_level, highlight_level);

    let mut output = image_rgba.to_vec();
    apply_grain_lookup(&mut output, &grain_mask, width, height, &grain_map);

    Ok(output)
}

// Get grain type parameters matching filmgrainer's empirically-chosen values
fn get_grain_type_params(size_param: f32) -> (f32, f32) {
    // Map the size parameter (0.4-2.0) to filmgrainer grain types
    // Type 1: (0.8, 63) - fine grain
    // Type 2: (1.0, 45) - basic fine grain  
    // Type 3: (1.5, 50) - coarse grain
    // Type 4: (1.67, 50) - coarser grain
    let clamped_size = utils::clamp(size_param, 0.4, 2.0);
    
    if clamped_size < 0.9 {
        // Fine grain range
        let t = clamped_size / 0.9;
        let grain_size = utils::lerp(0.8, 1.0, t);
        let power = utils::lerp(63.0, 45.0, t);
        (grain_size, power)
    } else if clamped_size < 1.3 {
        // Coarse grain range
        let t = (clamped_size - 0.9) / 0.4;
        let grain_size = utils::lerp(1.0, 1.5, t);
        let power = utils::lerp(45.0, 50.0, t);
        (grain_size, power)
    } else {
        // Coarser grain range
        let t = (clamped_size - 1.3) / 0.7;
        let grain_size = utils::lerp(1.5, 1.67, t);
        let power = 50.0;
        (grain_size, power)
    }
}

// Generate grain mask by creating Gaussian noise at a reduced resolution
// and resampling it back up, matching filmgrainer's approach.
fn generate_grain_mask(
    target_width: usize,
    target_height: usize,
    grain_size: f32,
    power: f32,
    saturation: f32,
    seed: u32,
) -> Result<Vec<u8>, JsValue> {
    let mut rng = Pcg32::seed_from_u64(seed as u64);

    let grain_size = grain_size.max(0.1);
    let noise_width = target_width.max(1) as f32 / grain_size;
    let noise_height = target_height.max(1) as f32 / grain_size;
    let noise_width = noise_width.round().max(1.0) as usize;
    let noise_height = noise_height.round().max(1.0) as usize;

    console_log!("Grain mask base size: {}x{} (target: {}x{}, size: {:.2}, power: {:.1}, sat: {:.2})",
        noise_width, noise_height, target_width, target_height, grain_size, power, saturation);
    let mut noise = vec![0.0f32; noise_width * noise_height * 3];

    let mut gaussian = |rng: &mut Pcg32| -> f32 {
        let u1: f32 = rng.gen::<f32>().max(1e-6);
        let u2: f32 = rng.gen::<f32>().max(1e-6);
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos()
    };

    if saturation < 0.0 {
        for idx in 0..(noise_width * noise_height) {
            let value = 128.0 + gaussian(&mut rng) * power;
            let clamped = utils::clamp(value, 0.0, 255.0);
            let base = idx * 3;
            noise[base] = clamped;
            noise[base + 1] = clamped;
            noise[base + 2] = clamped;
        }
    } else {
        let saturation = utils::clamp(saturation, 0.0, 1.0);
        let intensity_power = power * (1.0 - saturation);
        let chroma_power = power * saturation;

        for idx in 0..(noise_width * noise_height) {
            let intens = 128.0 + gaussian(&mut rng) * intensity_power;
            let base = idx * 3;

            noise[base] = utils::clamp(intens + gaussian(&mut rng) * chroma_power, 0.0, 255.0);
            noise[base + 1] = utils::clamp(intens + gaussian(&mut rng) * chroma_power, 0.0, 255.0);
            noise[base + 2] = utils::clamp(intens + gaussian(&mut rng) * chroma_power, 0.0, 255.0);
        }
    }

    let noise_u8: Vec<u8> = noise.into_iter().map(|v| v.round() as u8).collect();

    if noise_width == target_width && noise_height == target_height {
        return Ok(noise_u8);
    }

    // Use high quality Lanczos resampling like filmgrainer (Pillow)
    let img: RgbImage = ImageBuffer::from_raw(noise_width as u32, noise_height as u32, noise_u8)
        .expect("failed to make noise image");
    let resized = image::imageops::resize(&img, target_width as u32, target_height as u32, image::imageops::FilterType::Lanczos3);
    Ok(resized.into_raw())
}

// Old bilinear resizer removed; we now use image::imageops::resize with Lanczos3.

struct GrainLookup {
    table: Vec<u8>,
}

impl GrainLookup {
    fn calculate(src_gamma: f32, noise_power: f32, shadow_level: f32, high_level: f32) -> Self {
        let mut table = vec![0u8; 256 * 256];

        let crop_top = noise_power * high_level / 12.0;
        let crop_low = noise_power * shadow_level / 20.0;
        let pic_scale = 1.0 - (crop_top + crop_low);
        let pic_offs = 255.0 * crop_low;

        for src_value in 0..256 {
            let pic_value = gamma_curve(src_gamma, src_value as f32) * 255.0;
            let gamma = pic_value * (1.5 / 256.0) + 0.5;
            let gamma_offset = gamma_curve(gamma, 128.0);
            let power = calc_development(shadow_level, high_level, pic_value);

            for noise_value in 0..256 {
                let gamma_comp = gamma_curve(gamma, noise_value as f32) - gamma_offset;
                let mut value = pic_value * pic_scale + pic_offs
                    + 255.0 * power * noise_power * gamma_comp;

                if value < 0.0 {
                    value = 0.0;
                } else if value > 255.0 {
                    value = 255.0;
                }

                table[src_value * 256 + noise_value] = value.round() as u8;
            }
        }

        GrainLookup { table }
    }

    #[inline]
    fn lookup(&self, src: u8, noise: u8) -> u8 {
        self.table[src as usize * 256 + noise as usize]
    }
}

fn gamma_curve(gamma: f32, x: f32) -> f32 {
    (x / 255.0).powf(1.0 / gamma)
}

fn calc_development(shadow_level: f32, high_level: f32, x: f32) -> f32 {
     const SHADOW_END: f32 = 160.0;
     const HIGHLIGHT_START: f32 = 200.0;

    if x < SHADOW_END {
        0.5 - (SHADOW_END - x) * (0.5 - shadow_level) / SHADOW_END
    } else if x < HIGHLIGHT_START {
             0.5
         } else {
        0.5 - (x - HIGHLIGHT_START) * (0.5 - high_level) / (255.0 - HIGHLIGHT_START)
    }
}

fn apply_grain_lookup(
    image_rgba: &mut [u8],
    grain_mask: &[u8],
    width: usize,
    height: usize,
    map: &GrainLookup,
) {
    for y in 0..height {
        for x in 0..width {
            let idx = y * width + x;
            let px_idx = idx * 4;
            let mask_idx = idx * 3;

            let r = image_rgba[px_idx];
            let g = image_rgba[px_idx + 1];
            let b = image_rgba[px_idx + 2];

            let mr = grain_mask[mask_idx];
            let mg = grain_mask[mask_idx + 1];
            let mb = grain_mask[mask_idx + 2];

            image_rgba[px_idx] = map.lookup(r, mr);
            image_rgba[px_idx + 1] = map.lookup(g, mg);
            image_rgba[px_idx + 2] = map.lookup(b, mb);
        }
    }
}

// Apply halation effect using SDF-driven (Signed Distance Field) approach.
//
// OVERVIEW:
// This function implements a physically-inspired halation effect that creates
// red-orange halos around bright light sources, matching the behavior of real film.
// The effect uses a Signed Distance Field to drive both energy distribution and
// color gradients, creating a yellow/orange rim near edges that transitions to
// deep red further outward, with a gentle gradual fade.
//
// KEY FEATURES:
// - Two-stage energy decay: bright Gaussian rim + long exponential tail
// - Distance-based color gradient: yellow/orange (edge) → red (outward)
// - Dark-side visibility bias: halation more visible on dark backgrounds
// - Gentle blur softening: avoids "solid band" artifacts
//
// PROCESSING PIPELINE:
// 1. Convert image from sRGB to linear color space (for physically correct blending)
// 2. Build source mask (identifies bright highlights via Source Limiter)
// 3. Build dark-side visibility map (biases halation toward dark backgrounds)
// 4. Build SDF from source edges (measures distance into dark regions)
// 5. Calculate energy + color per pixel based on distance from edge
// 6. Soft blur to create gentle glow
// 7. Screen-blend halation into linear image
// 8. Convert back to sRGB for output
//
// See the SDF-driven halation section below for detailed algorithm documentation.
pub fn apply_halation(
    image_rgba: &[u8],
    width: usize,
    height: usize,
    config: &HalationConfig,
    film_strength: f32,
) -> Result<Vec<u8>, JsValue> {
    let base_strength = (config.amount * config.impact * film_strength).max(0.0);
    if base_strength <= 1e-6 {
        return Ok(image_rgba.to_vec());
    }

    console_log!("Applying simplified halation: {}", base_strength);

    let size_scale = halation_resolution_scale(width, height);

    // Convert to linear space
    let pixel_count = width * height;
    let mut linear = vec![0.0; pixel_count * 3];
    for i in 0..pixel_count {
        let src_idx = i * 4;
        let r = image_rgba[src_idx] as f32 / 255.0;
        let g = image_rgba[src_idx + 1] as f32 / 255.0;
        let b = image_rgba[src_idx + 2] as f32 / 255.0;
        linear[i * 3] = utils::srgb_to_linear(r);
        linear[i * 3 + 1] = utils::srgb_to_linear(g);
        linear[i * 3 + 2] = utils::srgb_to_linear(b);
    }

    let luminance = compute_luminance(&linear);
    let mut source_mask = build_halation_mask(&luminance, config.source_limiter, config.background_gain);
    // Local darkness map (small radius) to bias halos toward dark backgrounds.
    let local_mean = local_mean_gray(&luminance, width, height, 2);
    let darkside_vis = build_darkside_visibility(&local_mean, config.background_gain);
    let tint = resolve_halation_tint(config);

    // Suppress tiny highlight features so only meaningful sources seed halation.
    let feature_gate = build_small_feature_gate(&source_mask, width, height, size_scale, config)?;
    for (mask_px, gate_px) in source_mask.iter_mut().zip(feature_gate.iter()) {
        *mask_px *= *gate_px;
    }

    // Extract channels once so we can blur without alterations mid-way.
    let mut channels = [
        vec![0.0; pixel_count],
        vec![0.0; pixel_count],
        vec![0.0; pixel_count],
    ];

    for i in 0..pixel_count {
        let idx = i * 3;
        channels[0][i] = linear[idx];
        channels[1][i] = linear[idx + 1];
        channels[2][i] = linear[idx + 2];
    }

    let channel_amounts = [config.red_amount, config.green_amount, config.blue_amount];
    let channel_sigmas = [config.red_sigma, config.green_sigma, config.blue_sigma];

    let mut halo_energy = vec![0.0; pixel_count];
    let sigma_base = config.sigma.max(0.0);

    const HALO_GAIN: f32 = 8.0; // stronger halo energy for clear visibility
    for channel in 0..3 {
        let strength = (base_strength * channel_amounts[channel]).max(0.0);
        if strength <= 1e-6 {
            continue;
        }

        let sigma_px = compute_channel_sigma_px(
            sigma_base,
            channel_sigmas[channel],
            width,
            height,
        );

        if sigma_px <= 1e-6 {
            continue;
        }

        let blurred = gaussian_blur_gray(&channels[channel], width, height, sigma_px)?;

        for i in 0..pixel_count {
            let halo = (blurred[i] - channels[channel][i]).max(0.0);
            halo_energy[i] += halo * strength * HALO_GAIN;
        }
    }

    // ========================================================================
    // SDF-DRIVEN HALATION SYSTEM
    // ========================================================================
    // This system uses a Signed Distance Field (SDF) to drive both energy distribution
    // and color gradients, creating a physically-inspired halation effect.
    //
    // Film Physics Rationale:
    // - Halation occurs when light passes through film emulsion layers and reflects
    //   off the camera's inner surfaces, then re-exposes the film from behind.
    // - Red/orange halos appear because the reflected light has lost high-frequency
    //   components (blue/green) by the time it reaches the red-sensitive layer.
    // - The effect is most visible on the dark side of high-contrast edges.
    //
    // Algorithm Overview:
    // 1. Build SDF from bright source edges (measures distance into dark regions)
    // 2. Calculate two-stage energy decay: Gaussian rim + exponential tail
    // 3. Apply distance-based color gradient: yellow/orange near edge → red outward
    // 4. Accumulate colored halo energy per-channel
    // 5. Soft blur to create gentle glow, then screen-blend into image
    // ========================================================================
    
    // Step 1: Build signed distance field from bright source edges
    // The SDF measures how far each pixel is from the nearest edge of a bright source,
    // but ONLY counts distance outward (into dark regions), not inward.
    // This ensures halos only appear outside bright areas, not inside them.
    let sdf = build_simple_outward_sdf(&source_mask, width, height)?;
    
    // Step 2: Define distance thresholds for two-stage decay
    // d1: Yellow rim width - visible band for bright yellow at edge
    //      Wide enough to be clearly visible (not sub-pixel), but still tight relative to red
    // d2: Global diffusion reach - the maximum distance halation can extend (red glow)
    //      This is controlled by sigma (base radius) + global_diffusion (extended tail)
    //      The red tail extends much further than the yellow zone
    let d1 = utils::clamp(
        config.sigma * 0.25 * size_scale * config.spread.max(0.2),
        3.0 * size_scale,
        6.0 * size_scale,
    );  // Visible yellow zone (wider than before)
    let d2 = utils::clamp(
        config.sigma * size_scale * (1.6 + config.global_diffusion * 1.1) * config.spread.max(0.2),
        d1 + 1.5 * size_scale,
        72.0 * size_scale,
    );
    let rim_soft = utils::clamp(config.smoothness, 0.0, 1.5);
    
    // Step 3: Define decay curve parameters
    // r1: Gaussian falloff radius for the bright yellow rim
    //      Width shrinks as smoothness increases, keeping the yellow root tight while
    //      letting blur carry it outward.
    // lambda_tail: Exponential decay scale for the long red tail (wider, gentle fade)
    //      Larger lambda_tail = longer fade-out for the red glow extending outward
    let rim_width_scale = (0.38 - rim_soft * 0.12).max(0.18);
    let r1 = (d1 * rim_width_scale).max(0.85 * size_scale);
    // Make the long red tail extend further with spread. Use a slightly
    // super-linear scale so the visual reach clearly increases.
    let lambda_tail = (((d2 - d1) * 0.5) * config.spread.max(0.2).powf(1.1))
        .max(1.2 * size_scale);

    // Normalize energy so wider spread does not just look darker; keep it gentle.
    let energy_norm = 1.0 / (config.spread.max(0.2)).powf(0.5);
    
    // Step 4: Accumulate rim and tail energy independently so we can blur
    // them with different radii before applying color. A tight blur preserves
    // the yellow lip at the edge, while a broad blur builds the deep red tail.
    let mut rim_buffer = vec![0.0; pixel_count];
    let mut tail_buffer = vec![0.0; pixel_count];
    
    // Step 5: For each pixel, calculate halation energy and color based on distance
    for i in 0..pixel_count {
        // Skip pixels inside bright sources (halation only appears outside)
        if source_mask[i] > 0.5 { continue; }
        
        // Get distance from nearest bright edge (in pixels)
        let dist = sdf[i];
        
        // Skip if too close to edge (to avoid aliasing) or beyond max reach
        if dist <= 1e-3 || dist > d2 { continue; }
        
        // TWO SEPARATE HALOS APPROACH (run twice and overlap):
        // Rim: Gaussian decay - create YELLOW halo near edge
        // Tail: Exponential decay - create RED halo extending far
        // Apply them separately with their colors, then they'll naturally blend
        
        let rim_energy = (-(dist / r1).powi(2)).exp() * 2.4 * energy_norm;
        let tail_energy = (-(dist / lambda_tail)).exp() * 1.1 * energy_norm;
        
        let vis_mod = darkside_vis[i] * base_strength * 1.4;
        let rim_mod = rim_energy * vis_mod;
        let tail_mod = tail_energy * vis_mod;
        
        if rim_mod > 1e-6 {
            rim_buffer[i] += rim_mod;
        }

        if tail_mod > 1e-6 {
            tail_buffer[i] += tail_mod;
        }
    }

    // Step 6: Blur rim and tail separately so their colors stay distinct.
    // Rim: tight blur preserves a yellow fringe hugging the edge. `smoothness`
    //      widens this blur to soften the yellow band when desired.
    // Tail: wide blur builds the broad red plume farther out.
    let sigma_rim = (d1 * (0.5 + rim_soft * 1.25)).max(0.9 * size_scale);
    let rim_blurred = gaussian_blur_gray(&rim_buffer, width, height, sigma_rim)?;

    // Broaden the tail blur with spread so energy carries farther outward.
    let sigma_tail = compute_channel_sigma_px(
        config.sigma.max(0.8),
        (0.9 + config.global_diffusion.max(0.0) * 0.8) * (0.9 + 0.6 * config.spread.max(0.2)),
        width,
        height,
    ).max(0.75 * size_scale);
    let tail_blurred = gaussian_blur_gray(&tail_buffer, width, height, sigma_tail)?;

    // Step 7: Apply colour after blur so rim and tail retain their unique hues.
    let mut halo_r = vec![0.0; pixel_count];
    let mut halo_g = vec![0.0; pixel_count];
    let mut halo_b = vec![0.0; pixel_count];

    // Strong yellow fringe: plenty of green with a bit of blue to keep it warm.
    let rim_r = 1.05 * tint[0];
    let rim_g = 2.0 * tint[1];
    let rim_b = 0.35 * tint[2];

    // Deep red tail: mostly red with a trace of green to avoid muddy brown.
    let tail_r = 1.0 * tint[0];
    let tail_g = 0.18 * tint[1].max(0.12);
    let tail_b = 0.04 * tint[2];

    for i in 0..pixel_count {
        let rim = rim_blurred[i];
        if rim > 1e-6 {
            halo_r[i] += rim * rim_r;
            halo_g[i] += rim * rim_g;
            halo_b[i] += rim * rim_b;
        }

        let tail = tail_blurred[i];
        if tail > 1e-6 {
            halo_r[i] += tail * tail_r;
            halo_g[i] += tail * tail_g;
            halo_b[i] += tail * tail_b;
        }
    }

    // Step 8: Screen blend halation into linear image
    // Screen blend adds light without clipping, which is physically correct for
    // light accumulation in film. This is why we work in linear color space.
    for i in 0..pixel_count {
        let idx = i * 3;
        linear[idx]     = utils::clamp(color::blend_screen(linear[idx],     halo_r[i]), 0.0, 1.0);
        linear[idx + 1] = utils::clamp(color::blend_screen(linear[idx + 1], halo_g[i]), 0.0, 1.0);
        linear[idx + 2] = utils::clamp(color::blend_screen(linear[idx + 2], halo_b[i]), 0.0, 1.0);
    }

    // Convert back to sRGB
    let mut output = vec![0u8; image_rgba.len()];
    for i in 0..pixel_count {
        let src_idx = i * 3;
        let dst_idx = i * 4;
        let rgb = utils::linear_to_srgb_vec([
            linear[src_idx],
            linear[src_idx + 1],
            linear[src_idx + 2],
        ]);
        output[dst_idx] = (rgb[0] * 255.0).round() as u8;
        output[dst_idx + 1] = (rgb[1] * 255.0).round() as u8;
        output[dst_idx + 2] = (rgb[2] * 255.0).round() as u8;
        output[dst_idx + 3] = image_rgba[dst_idx + 3];
    }

    Ok(output)
}

// Internal utility: apply halation starting from linear RGB (not cumulative)
// This function is used by batch processing (grid view) to apply halation to
// pre-converted linear images, avoiding redundant sRGB→linear conversions.
// The halation algorithm is identical to apply_halation() - see that function
// for detailed documentation of the SDF-driven system.
fn apply_halation_to_linear(
    base_linear: &[f32],
    width: usize,
    height: usize,
    config: &HalationConfig,
    film_strength: f32,
) -> Result<Vec<f32>, JsValue> {
    let base_strength = (config.amount * config.impact * film_strength).max(0.0);
    if base_strength <= 1e-6 {
        return Ok(base_linear.to_vec());
    }

    let pixel_count = width * height;
    let mut linear = base_linear.to_vec();
    let size_scale = halation_resolution_scale(width, height);

    // Build masks and tint (see apply_halation() for detailed explanations)
    let luminance = compute_luminance(&linear);
    let mut source_mask = build_halation_mask(&luminance, config.source_limiter, config.background_gain);
    let local_mean = local_mean_gray(&luminance, width, height, 2);
    let darkside_vis = build_darkside_visibility(&local_mean, config.background_gain);
    let tint = resolve_halation_tint(config);

    let feature_gate = build_small_feature_gate(&source_mask, width, height, size_scale, config)?;
    for (mask_px, gate_px) in source_mask.iter_mut().zip(feature_gate.iter()) {
        *mask_px *= *gate_px;
    }

    // SDF-driven halation composition (same algorithm as apply_halation())
    // See apply_halation() for comprehensive documentation of this system.
    let sdf = build_simple_outward_sdf(&source_mask, width, height)?;
    // Visible yellow zone, matching apply_halation() - extreme bright yellow at edge
    let d1 = utils::clamp(
        config.sigma * 0.25 * size_scale * config.spread.max(0.2),
        3.0 * size_scale,
        6.0 * size_scale,
    );  // Visible yellow zone (wider)
    let d2 = utils::clamp(
        config.sigma * size_scale * (1.6 + config.global_diffusion * 1.1) * config.spread.max(0.2),
        d1 + 1.5 * size_scale,
        72.0 * size_scale,
    );
    let rim_soft = utils::clamp(config.smoothness, 0.0, 1.5);
    let rim_width_scale = (0.38 - rim_soft * 0.12).max(0.18);
    let r1 = (d1 * rim_width_scale).max(0.85 * size_scale);
    let lambda_tail = (((d2 - d1) * 0.5) * config.spread.max(0.2).powf(1.1))
        .max(1.2 * size_scale);  // Longer red tail with slower decay
    let energy_norm = 1.0 / (config.spread.max(0.2)).powf(0.85);
    let mut rim_buffer = vec![0.0; pixel_count];
    let mut tail_buffer = vec![0.0; pixel_count];
    for i in 0..pixel_count {
        if source_mask[i] > 0.5 { continue; }
        let dist = sdf[i];
        if dist <= 1e-3 || dist > d2 { continue; }
        
        // Two separate halos approach (same as apply_halation())
        let rim_energy = (-(dist / r1).powi(2)).exp() * 2.4 * energy_norm;
        let tail_energy = (-(dist / lambda_tail)).exp() * 1.1 * energy_norm;
        
        let vis_mod = darkside_vis[i] * base_strength * 1.4;
        let rim_mod = rim_energy * vis_mod;
        let tail_mod = tail_energy * vis_mod;
        
        if rim_mod > 1e-6 {
            rim_buffer[i] += rim_mod;
        }
        
        if tail_mod > 1e-6 {
            tail_buffer[i] += tail_mod;
        }
    }
    let sigma_rim = (d1 * (0.5 + rim_soft * 1.25)).max(0.9 * size_scale);
    let rim_blurred = gaussian_blur_gray(&rim_buffer, width, height, sigma_rim)?;

    let sigma_tail = compute_channel_sigma_px(
        config.sigma.max(0.8),
        (0.9 + config.global_diffusion.max(0.0) * 0.8) * (0.9 + 0.6 * config.spread.max(0.2)),
        width,
        height,
    ).max(0.75 * size_scale);
    let tail_blurred = gaussian_blur_gray(&tail_buffer, width, height, sigma_tail)?;

    let mut halo_r = vec![0.0; pixel_count];
    let mut halo_g = vec![0.0; pixel_count];
    let mut halo_b = vec![0.0; pixel_count];

    let rim_r = 1.05 * tint[0];
    let rim_g = 2.0 * tint[1];
    let rim_b = 0.35 * tint[2];

    let tail_r = 1.0 * tint[0];
    let tail_g = 0.18 * tint[1].max(0.12);
    let tail_b = 0.04 * tint[2];

    for i in 0..pixel_count {
        let rim = rim_blurred[i];
        if rim > 1e-6 {
            halo_r[i] += rim * rim_r;
            halo_g[i] += rim * rim_g;
            halo_b[i] += rim * rim_b;
        }

        let tail = tail_blurred[i];
        if tail > 1e-6 {
            halo_r[i] += tail * tail_r;
            halo_g[i] += tail * tail_g;
            halo_b[i] += tail * tail_b;
        }
    }

    for i in 0..pixel_count {
        let idx = i * 3;
        linear[idx]     = utils::clamp(color::blend_screen(linear[idx],     halo_r[i]), 0.0, 1.0);
        linear[idx + 1] = utils::clamp(color::blend_screen(linear[idx + 1], halo_g[i]), 0.0, 1.0);
        linear[idx + 2] = utils::clamp(color::blend_screen(linear[idx + 2], halo_b[i]), 0.0, 1.0);
    }

    Ok(linear)
}

// Batch comparison API: apply multiple halation configs and tile the results.
#[wasm_bindgen]
pub fn apply_halation_batch(
    image_rgba: &[u8],
    width: usize,
    height: usize,
    configs_json: &str,
    layout_cols: usize,
    film_strength: f32,
) -> Result<Vec<u8>, JsValue> {
    let configs: Vec<HalationConfig> = serde_json::from_str(configs_json)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse configs: {}", e)))?;
    if configs.is_empty() {
        return Ok(image_rgba.to_vec());
    }

    let pixel_count = width * height;
    // Precompute linear once
    let mut base_linear = vec![0.0; pixel_count * 3];
    for i in 0..pixel_count {
        let src_idx = i * 4;
        let r = image_rgba[src_idx] as f32 / 255.0;
        let g = image_rgba[src_idx + 1] as f32 / 255.0;
        let b = image_rgba[src_idx + 2] as f32 / 255.0;
        base_linear[i * 3] = utils::srgb_to_linear(r);
        base_linear[i * 3 + 1] = utils::srgb_to_linear(g);
        base_linear[i * 3 + 2] = utils::srgb_to_linear(b);
    }

    let cols = layout_cols.max(1);
    let rows = (configs.len() + cols - 1) / cols;
    let out_w = width * cols;
    let out_h = height * rows;
    let mut out = vec![0u8; out_w * out_h * 4];

    for (idx_cfg, cfg) in configs.iter().enumerate() {
        let result_linear = apply_halation_to_linear(&base_linear, width, height, cfg, film_strength)?;
        // Convert back to sRGB RGBA
        let mut tile = vec![0u8; image_rgba.len()];
        for i in 0..pixel_count {
            let src = i * 3;
            let dst = i * 4;
            let rgb = utils::linear_to_srgb_vec([result_linear[src], result_linear[src + 1], result_linear[src + 2]]);
            tile[dst] = (rgb[0] * 255.0).round() as u8;
            tile[dst + 1] = (rgb[1] * 255.0).round() as u8;
            tile[dst + 2] = (rgb[2] * 255.0).round() as u8;
            tile[dst + 3] = 255;
        }

        // Tiling position
        let col = idx_cfg % cols;
        let row = idx_cfg / cols;
        let x_off = col * width;
        let y_off = row * height;
        for y in 0..height {
            let dst_row = (y_off + y) * out_w;
            let src_row = y * width;
            for x in 0..width {
                let dst_idx = (dst_row + x_off + x) * 4;
                let src_idx = (src_row + x) * 4;
                out[dst_idx..dst_idx + 4].copy_from_slice(&tile[src_idx..src_idx + 4]);
            }
        }
    }

    Ok(out)
}
// Determine how strongly halation radii should scale based on the image dimensions.
// The presets were tuned for ~2048px images, so we remap sizes to keep the halation
// footprint proportional when assets are smaller or larger than that baseline.
fn halation_resolution_scale(width: usize, height: usize) -> f32 {
    let max_dim = width.max(height) as f32;
    if max_dim <= 0.0 {
        return 1.0;
    }

    // Images below ~700px should still show some halation, but reduced compared to large files.
    // Very large frames (>8K) do not need to scale endlessly, so cap the upper bound.
    let reference = 2048.0;
    let min_scale = 0.35;
    let max_scale = 4.0;
    let scale = max_dim / reference;
    utils::clamp(scale, min_scale, max_scale)
}

// Build a gating map that fades out tiny highlight features before we seed halation.
// We blur the bright-source mask to estimate local coverage; very small highlights
// fall below the soft threshold and end up with weights near zero.
fn build_small_feature_gate(
    source_mask: &[f32],
    width: usize,
    height: usize,
    size_scale: f32,
    config: &HalationConfig,
) -> Result<Vec<f32>, JsValue> {
    let strength = utils::clamp(config.micro_gate_strength, 0.0, 1.0);
    if strength <= 1e-4 {
        return Ok(vec![1.0; source_mask.len()]);
    }

    let sigma = (3.2 * size_scale).max(1.25);
    let coverage = gaussian_blur_gray(source_mask, width, height, sigma)?;
    let mut gate = vec![0.0; coverage.len()];

    let bias = utils::clamp(config.micro_gate_bias, -1.0, 1.0);
    let bias_scale = 1.0 + bias * 0.85;
    let base_low = 0.05 * (size_scale * 0.6 + 0.7);
    let base_high = 0.22 * (size_scale * 0.5 + 0.9);
    let mut low = (base_low * bias_scale).max(1e-4);
    let mut high = (base_high * (1.0 + bias * 0.65)).max(low + 1e-3);

    // Keep thresholds sensible when bias pushes them toward extremes
    if high <= low {
        high = low + 1e-3;
    }
    low = low.max(1e-4);

    let exponent = utils::lerp(1.0, 3.8, strength);

    for (i, &cov) in coverage.iter().enumerate() {
        let clamped = utils::clamp(cov, 0.0, 1.0);
        let base_weight = utils::smoothstep(low, high, clamped).powf(exponent);
        gate[i] = 1.0 - strength * (1.0 - base_weight);
    }

    Ok(gate)
}

// Compute the final blur sigma (in pixels) for a color channel, normalizing for image size.
// The resolution scale keeps the halo width proportional so that identical settings behave
// similarly on thumbnails and full-resolution images.
//
// Algorithm:
// 1. Multiply base_sigma by channel_sigma (per-channel modulation)
// 2. Multiply by the resolution scale factor derived from the image size
//
// Returns: Sigma in pixels, suitable for Gaussian blur operations.
fn compute_channel_sigma_px(
    base_sigma: f32,
    channel_sigma: f32,
    width: usize,
    height: usize,
) -> f32 {
    let sigma = base_sigma.max(0.0) * channel_sigma.max(0.0);
    if sigma <= 0.0 {
        return 0.0;
    }
    let normalised = sigma * halation_resolution_scale(width, height);
    normalised.max(0.001)  // Minimum sigma to avoid division by zero
}

// Build a soft threshold mask identifying bright source areas where halation originates.
// This mask is used to define "source edges" - the boundaries between bright highlights
// and darker backgrounds, which is where halation halos appear.
//
// Parameters:
//   source_limiter: Lower threshold for source brightness (0.0 = all bright areas,
//                   1.0 = only very bright). Higher values restrict halation to
//                   brighter sources only.
//   background_gain: Unused here, but kept for API compatibility.
//
// Returns: Soft mask [0..1] where 1.0 = bright source pixels, 0.0 = dark areas.
//
// Note: We only gate by SOURCE brightness, not target pixel brightness. Gating
//       by target luminance would cause highlight discoloration (red highlights),
//       which is incorrect. Halation should only affect dark areas NEAR bright sources.
fn build_halation_mask(
    luminance: &[f32],
    source_limiter: f32,
    _background_gain: f32,
) -> Vec<f32> {
    // Source-based mask: select only bright sources via soft threshold.
    // Do NOT gate by target pixel luminance; that causes highlight discoloration.
    let mut mask = vec![0.0; luminance.len()];
    let start = utils::clamp(source_limiter, 0.0, 1.0);
    let end = (start + 0.12).min(1.0);  // 12% transition band for soft threshold

    for (i, &lum) in luminance.iter().enumerate() {
        // Smoothstep creates a soft falloff for natural masking
        mask[i] = utils::smoothstep(start, end.max(start + 1e-3), lum);
    }

    mask
}

// Compute a local darkness map by averaging luminance in a small neighborhood around each pixel.
// This is used to detect "dark backgrounds" where halation is more visible.
//
// Implementation: Simple separable box blur (horizontal then vertical passes).
// This is faster than Gaussian for small radii and avoids edge-case panics in WASM.
// The radius is small (typically 2 pixels), so performance is acceptable.
//
// Used by: build_darkside_visibility() to bias halation toward darker backgrounds,
//          matching real film behavior where halos are most visible on dark backgrounds.
fn local_mean_gray(input: &[f32], width: usize, height: usize, radius: usize) -> Vec<f32> {
    // Simpler, safe separable box blur using direct summation per pixel.
    // Radius is small (2 by default), so this is acceptable and avoids
    // edge-case indexing errors that can cause panics in WASM.
    let mut temp = vec![0.0; input.len()];
    let mut output = vec![0.0; input.len()];

    // Horizontal pass
    for y in 0..height {
        for x in 0..width {
            let left = x.saturating_sub(radius);
            let right = (x + radius).min(width - 1);
            let mut sum = 0.0;
            let mut count = 0;
            for ix in left..=right {
                sum += input[y * width + ix];
                count += 1;
            }
            temp[y * width + x] = if count > 0 { sum / count as f32 } else { input[y * width + x] };
        }
    }

    // Vertical pass
    for y in 0..height {
        for x in 0..width {
            let top = y.saturating_sub(radius);
            let bottom = (y + radius).min(height - 1);
            let mut sum = 0.0;
            let mut count = 0;
            for iy in top..=bottom {
                sum += temp[iy * width + x];
                count += 1;
            }
            output[y * width + x] = if count > 0 { sum / count as f32 } else { temp[y * width + x] };
        }
    }

    output
}

// Build a visibility map that biases halation toward darker backgrounds.
// Real film halation is most visible on dark backgrounds because the red/orange
// glow contrasts strongly against dark areas, but is less noticeable on bright areas.
//
// This function uses a power curve: (1.0 - local_mean)^k
// - Dark areas (low local_mean) → high visibility (approaching 1.0)
// - Bright areas (high local_mean) → low visibility (approaching 0.0)
//
// Parameters:
//   background_gain: Controls the steepness of the curve (0.0 = softer bias,
//                    1.0 = stronger bias toward dark backgrounds).
//                    Higher values make halation ONLY appear on very dark areas.
//
// Returns: Visibility map [0..1] where 1.0 = fully visible halation, 0.0 = suppressed.
fn build_darkside_visibility(local_mean: &[f32], background_gain: f32) -> Vec<f32> {
    let mut vis = vec![0.0; local_mean.len()];
    // Power exponent: higher background_gain = steeper falloff (more selective)
    let k = utils::lerp(1.2, 2.2, utils::clamp(background_gain, 0.0, 1.0));
    for i in 0..local_mean.len() {
        // Invert luminance (dark = high) and raise to power for curve shaping
        vis[i] = (1.0 - local_mean[i]).powf(k);
    }
    vis
}

// Resolve the base color tint for halation, incorporating user controls.
// This tint is applied uniformly across the halo, then modulated by distance-based
// color gradients (orange→red) in the main halation loop.
//
// The tint system maintains absolute weights (not normalized) to preserve the
// orange/red warmth. Normalization would dilute the color into grey.
//
// Processing steps:
// 1. Start with config tint or warm default [R=1.0, G=0.6, B=0.25] (orange bias)
// 2. Apply hue_shift: shifts color toward red (positive) or yellow (negative)
// 3. Apply blue_compensation: reduces blue component to avoid grey desaturation
// 4. Final red bias: ensures strong warmth matches film halation characteristics
//
// Returns: [R, G, B] multipliers that will be applied to halo energy.
fn resolve_halation_tint(config: &HalationConfig) -> [f32; 3] {
    // Start from provided tint (or warm default), but keep absolute weights
    // (do not normalize) so orange bias isn't diluted into grey.
    let mut tint = if config.tint.len() >= 3 {
        [config.tint[0], config.tint[1], config.tint[2]]
    } else {
        // Default warm orange tint: high red, moderate green, low blue
        [1.0, 0.6, 0.25]
    };

    // Hue shift controls: positive = more red, negative = more yellow/orange
    // Scales the shift by 0.25 to keep adjustments subtle
    let hue_shift = utils::clamp(config.hue_shift, -1.0, 1.0) * 0.25;
    tint[0] *= 1.0 + hue_shift;           // Red boosted with positive shift
    tint[1] *= 1.0 - hue_shift * 0.3;     // Green reduced slightly
    tint[2] *= 1.0 - hue_shift * 0.8;     // Blue reduced more strongly

    // Blue compensation: reduces blue component to avoid desaturation into grey
    // Higher compensation = more saturated orange/red, less blue contamination
    let blue_comp = utils::clamp(config.blue_compensation, 0.0, 1.0);
    tint[2] *= 1.0 - 0.7 * blue_comp;

    // Final red bias multipliers to ensure strong warmth
    // These boost red, moderate green, and suppress blue to match film halation
    let r = utils::clamp(tint[0] * 1.3, 0.0, 2.5);
    let g = utils::clamp(tint[1] * 0.8, 0.0, 2.0);
    let b = utils::clamp(tint[2] * 0.6, 0.0, 1.5);
    [r, g, b]
}

// Apply bloom effect (soft glow around bright areas)
// (Removed apply_bloom)

// Apply vignette effect (radial darkening around edges)
// (Removed apply_vignette)

// Apply fade effect (toe compression for vintage look)
// (Removed apply_fade)

// Helper functions

fn build_highlight_mask(linear: &[f32], width: usize, height: usize, softness: f32) -> Vec<f32> {
    let mut mask = vec![0.0; width * height];
    for i in 0..(width * height) {
        let luminance = utils::luminance([linear[i * 3], linear[i * 3 + 1], linear[i * 3 + 2]]);
        mask[i] = utils::smoothstep(0.7 - softness * 0.5, 0.9, luminance);
    }
    mask
}

fn build_shadow_mask(luminance: &[f32]) -> Vec<f32> {
    let mut mask = vec![0.0; luminance.len()];
    for i in 0..luminance.len() {
        mask[i] = utils::smoothstep(0.15, 0.3, luminance[i]);
    }
    mask
}

fn compute_luminance(linear: &[f32]) -> Vec<f32> {
    let length = linear.len() / 3;
    let mut luminance = vec![0.0; length];
    for i in 0..length {
        luminance[i] = utils::luminance([linear[i * 3], linear[i * 3 + 1], linear[i * 3 + 2]]);
    }
    luminance
}

fn gaussian_blur_gray(input: &[f32], width: usize, height: usize, sigma: f32) -> Result<Vec<f32>, JsValue> {
    let radius = ((sigma * 3.0).ceil() as usize).max(1);
    let kernel = build_gaussian_kernel(radius, sigma);
    let mut temp = vec![0.0; input.len()];
    let mut output = vec![0.0; input.len()];

    // Horizontal pass
    for y in 0..height {
        for x in 0..width {
            let mut accum = 0.0;
            let mut weight = 0.0;
            for k in -(radius as i32)..=(radius as i32) {
                let ix = utils::clamp_int(x as i32 + k, 0, width as i32 - 1) as usize;
                let kernel_idx = (k + radius as i32) as usize;
                let w = if kernel_idx < kernel.len() { kernel[kernel_idx] } else { 0.0 };
                accum += input[y * width + ix] * w;
                weight += w;
            }
            temp[y * width + x] = accum / (weight + 1e-6);
        }
    }

    // Vertical pass
    for x in 0..width {
        for y in 0..height {
            let mut accum = 0.0;
            let mut weight = 0.0;
            for k in -(radius as i32)..=(radius as i32) {
                let iy = utils::clamp_int(y as i32 + k, 0, height as i32 - 1) as usize;
                let kernel_idx = (k + radius as i32) as usize;
                let w = if kernel_idx < kernel.len() { kernel[kernel_idx] } else { 0.0 };
                accum += temp[iy * width + x] * w;
                weight += w;
            }
            output[y * width + x] = accum / (weight + 1e-6);
        }
    }

    Ok(output)
}

fn build_gaussian_kernel(radius: usize, sigma: f32) -> Vec<f32> {
    let kernel_size = radius * 2 + 1;
    let mut kernel = vec![0.0; kernel_size];
    let sigma_sq = sigma * sigma;
    let mut sum = 0.0;

    for i in 0..kernel_size {
        let x = i as i32 - radius as i32;
        let value = (-(x * x) as f32 / (2.0 * sigma_sq)).exp();
        kernel[i] = value;
        sum += value;
    }

    // Normalize
    for i in 0..kernel_size {
        kernel[i] /= sum;
    }

    kernel
}

// Build a Signed Distance Field (SDF) that measures distance outward from bright source edges.
// This SDF is the foundation of the halation system - it tells us how far each pixel is
// from the nearest bright edge, which drives both energy decay and color gradients.
//
// Algorithm:
// 1. Blur the source mask to create soft edges (avoids aliasing)
// 2. Detect edges using gradient magnitude (Sobel-like operator)
// 3. Seed edge pixels only OUTSIDE bright sources (source_mask < 0.5)
//    This ensures halation appears in dark regions, not inside bright areas
// 4. Compute Chamfer distance transform: fast approximation of Euclidean distance
//    - Forward pass: propagate distances from edges left-to-right, top-to-bottom
//    - Backward pass: refine distances right-to-left, bottom-to-top
//    - Uses 4-connected neighbors (1.0 weight) and diagonals (√2 ≈ 1.4142 weight)
//
// Returns: Distance field where each pixel value is the distance (in pixels) from
//          the nearest bright edge. Values are 0.0 at edges, increasing outward.
//
// Performance: Chamfer distance is O(n) vs O(n log n) for exact Euclidean distance,
//              and is visually indistinguishable for halation purposes.
fn build_simple_outward_sdf(source_mask: &[f32], width: usize, height: usize) -> Result<Vec<f32>, JsValue> {
    // Step 1: Blur the source mask to create soft edges
    // This prevents aliasing when detecting edges and makes the SDF smoother
    let blurred = gaussian_blur_gray(source_mask, width, height, 1.2)?;
    
    // Step 2: Detect edges using gradient magnitude (Sobel-like operator)
    // We compute horizontal (gx) and vertical (gy) gradients, then take magnitude
    let mut edge = vec![0.0; width*height];
    for y in 1..(height-1) {
        for x in 1..(width-1) {
            let idx = y*width + x;
            // Horizontal gradient (difference between right and left neighbors)
            let gx = blurred[idx+1] - blurred[idx-1];
            // Vertical gradient (difference between bottom and top neighbors)
            let gy = blurred[idx+width] - blurred[idx-width];
            // Gradient magnitude indicates edge strength
            let mag = (gx*gx + gy*gy).sqrt();
            // Seed edge pixels ONLY outside bright sources (halation appears in dark areas)
            // Threshold 0.02 filters out weak gradients (noise)
            if source_mask[idx] < 0.5 && mag > 0.02 {
                edge[idx] = 1.0;
            }
        }
    }
    
    // Step 3: Initialize distance field
    // All pixels start at "infinity" (1e6), except edge pixels which start at 0.0
    let mut d = vec![1e6f32; width*height];
    for i in 0..d.len() {
        if edge[i] > 0.5 {
            d[i] = 0.0;  // Edge pixels have zero distance
        }
    }
    
    // Step 4: Forward pass - propagate distances from top-left to bottom-right
    // This pass considers neighbors: left, top, top-left diagonal, top-right diagonal
    // Distance is minimum of current value or neighbor's distance + connection cost
    for y in 0..height {
        for x in 0..width {
            let idx = y*width + x;
            let mut v = d[idx];
            if v == 0.0 { continue; }  // Skip edge pixels (already at 0)
            // Horizontal neighbor (cost = 1.0 pixel)
            if x > 0 { v = v.min(d[idx-1] + 1.0); }
            // Vertical neighbor (cost = 1.0 pixel)
            if y > 0 { v = v.min(d[idx-width] + 1.0); }
            // Diagonal neighbors (cost = √2 ≈ 1.4142 pixels for Euclidean accuracy)
            if x > 0 && y > 0 { v = v.min(d[idx-width-1] + 1.4142); }
            if x+1 < width && y > 0 { v = v.min(d[idx-width+1] + 1.4142); }
            d[idx] = v;
        }
    }
    
    // Step 5: Backward pass - refine distances from bottom-right to top-left
    // This pass considers: right, bottom, bottom-right diagonal, bottom-left diagonal
    // Together with forward pass, this gives accurate distance estimates in all directions
    for y in (0..height).rev() {
        for x in (0..width).rev() {
            let idx = y*width + x;
            let mut v = d[idx];
            // Horizontal neighbor (cost = 1.0 pixel)
            if x+1 < width { v = v.min(d[idx+1] + 1.0); }
            // Vertical neighbor (cost = 1.0 pixel)
            if y+1 < height { v = v.min(d[idx+width] + 1.0); }
            // Diagonal neighbors (cost = √2 ≈ 1.4142 pixels)
            if x+1 < width && y+1 < height { v = v.min(d[idx+width+1] + 1.4142); }
            if x > 0 && y+1 < height { v = v.min(d[idx+width-1] + 1.4142); }
            d[idx] = v;
        }
    }
    
    Ok(d)
}
