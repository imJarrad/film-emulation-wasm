// LUT (Look-Up Table) processing for color grading
// Migrated and enhanced from lut-worker-poc

use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};

use crate::utils;
use crate::color;

// LUT configuration
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LutConfig {
    #[serde(rename = "type")]
    pub config_type: String, // "cube_file" or "hald_image"
    pub data: String, // base64 encoded data
    pub strength: f32,
}

// LUT data structure for 3D color lookup tables
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LutData {
    pub size: usize,
    pub data: Vec<f32>,
    pub domain_min: [f32; 3],
    pub domain_max: [f32; 3],
}

impl LutData {
    pub fn new(size: usize, data: Vec<f32>, domain_min: Vec<f32>, domain_max: Vec<f32>) -> LutData {
        LutData {
            size,
            data,
            domain_min: [domain_min[0], domain_min[1], domain_min[2]],
            domain_max: [domain_max[0], domain_max[1], domain_max[2]],
        }
    }
}

// Parse a .cube LUT file and return LutData
pub fn parse_cube_data(cube_text: &str) -> Result<LutData, JsValue> {
    let lines: Vec<&str> = cube_text.lines().collect();
    let mut size: Option<usize> = None;
    let mut values: Vec<f32> = Vec::new();
    let mut domain_min = [0.0, 0.0, 0.0];
    let mut domain_max = [1.0, 1.0, 1.0];

    for line in lines {
        let line = line.trim();

        // Skip empty lines and comments
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let upper_line = line.to_uppercase();

        // Parse LUT_3D_SIZE
        if upper_line.starts_with("LUT_3D_SIZE") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                size = parts[1].parse().ok();
                if let Some(s) = size {
                    if s >= 2 {
                        // Valid LUT size
                    } else {
                        return Err(JsValue::from_str("Invalid LUT size"));
                    }
                } else {
                    return Err(JsValue::from_str("Failed to parse LUT size"));
                }
            }
            continue;
        }

        // Parse DOMAIN_MIN
        if upper_line.starts_with("DOMAIN_MIN") {
            let parts: Vec<f32> = line.split_whitespace()
                .skip(1)
                .filter_map(|s| s.parse().ok())
                .collect();
            if parts.len() >= 3 {
                domain_min = [parts[0], parts[1], parts[2]];
            }
            continue;
        }

        // Parse DOMAIN_MAX
        if upper_line.starts_with("DOMAIN_MAX") {
            let parts: Vec<f32> = line.split_whitespace()
                .skip(1)
                .filter_map(|s| s.parse().ok())
                .collect();
            if parts.len() >= 3 {
                domain_max = [parts[0], parts[1], parts[2]];
            }
            continue;
        }

        // Parse RGB values
        let rgb_parts: Vec<f32> = line.split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();

        if rgb_parts.len() >= 3 {
            let r = utils::clamp01(rgb_parts[0]);
            let g = utils::clamp01(rgb_parts[1]);
            let b = utils::clamp01(rgb_parts[2]);
            values.push(r);
            values.push(g);
            values.push(b);
        }
    }

    let size = size.ok_or_else(|| JsValue::from_str("LUT_3D_SIZE not found"))?;
    let expected = size * size * size * 3;

    if values.len() != expected {
        return Err(JsValue::from_str(&format!(
            "LUT data mismatch: expected {}, got {}",
            expected, values.len()
        )));
    }

    // Normalize values (handle both 0-1 and 0-255 ranges)
    let max_value = values.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
    let normalize_factor = if max_value > 1.5 { 255.0 } else { 1.0 };

    let mut normalized_data = vec![0.0; values.len()];
    for i in 0..values.len() {
        normalized_data[i] = utils::clamp01(values[i] / normalize_factor);
    }

    // Reorganize from BGR to RGB order (common in .cube files)
    let mut data = vec![0.0; values.len()];
    for b in 0..size {
        for g in 0..size {
            for r in 0..size {
                let src_idx = ((b * size + g) * size + r) * 3;
                let dst_idx = ((r * size + g) * size + b) * 3;
                data[dst_idx] = normalized_data[src_idx];
                data[dst_idx + 1] = normalized_data[src_idx + 1];
                data[dst_idx + 2] = normalized_data[src_idx + 2];
            }
        }
    }

    Ok(LutData::new(size, data, domain_min.to_vec(), domain_max.to_vec()))
}

// Apply LUT to RGBA image data
pub fn apply_lut(image_rgba: &[u8], width: usize, height: usize, lut: &LutData, strength: f32) -> Result<Vec<u8>, JsValue> {
    let clamped_strength = utils::clamp01(strength);

    let mut output = vec![0u8; image_rgba.len()];

    for y in 0..height {
        for x in 0..width {
            let src_idx = (y * width + x) * 4;

            let sr = image_rgba[src_idx] as f32 / 255.0;
            let sg = image_rgba[src_idx + 1] as f32 / 255.0;
            let sb = image_rgba[src_idx + 2] as f32 / 255.0;

            let range_r = lut.domain_max[0] - lut.domain_min[0];
            let range_g = lut.domain_max[1] - lut.domain_min[1];
            let range_b = lut.domain_max[2] - lut.domain_min[2];

            let mapped_r = if range_r.abs() < 1e-5 { sr } else {
                utils::clamp01((sr - lut.domain_min[0]) / range_r)
            };
            let mapped_g = if range_g.abs() < 1e-5 { sg } else {
                utils::clamp01((sg - lut.domain_min[1]) / range_g)
            };
            let mapped_b = if range_b.abs() < 1e-5 { sb } else {
                utils::clamp01((sb - lut.domain_min[2]) / range_b)
            };

            let graded = sample_trilinear(&lut.data, lut.size, mapped_r, mapped_g, mapped_b);

            let base_linear = utils::srgb_to_linear_vec([sr, sg, sb]);
            let graded_linear = utils::srgb_to_linear_vec(graded);

            let mixed = mix_linear_with_luma_preserve(base_linear, graded_linear, clamped_strength);

            let out_srgb = utils::linear_to_srgb_vec(mixed);
            let guarded = color::apply_safety_guards(out_srgb[0], out_srgb[1], out_srgb[2]);

            output[src_idx] = (guarded[0] * 255.0).round() as u8;
            output[src_idx + 1] = (guarded[1] * 255.0).round() as u8;
            output[src_idx + 2] = (guarded[2] * 255.0).round() as u8;
            output[src_idx + 3] = image_rgba[src_idx + 3];
        }
    }

    Ok(output)
}

// Trilinear interpolation for 3D LUT sampling
fn sample_trilinear(lut_data: &[f32], size: usize, r: f32, g: f32, b: f32) -> [f32; 3] {
    let max_index = size as f32 - 1.0;

    let rf = r * max_index;
    let gf = g * max_index;
    let bf = b * max_index;

    let r0 = rf.floor() as usize;
    let g0 = gf.floor() as usize;
    let b0 = bf.floor() as usize;

    let r1 = (r0 + 1).min(size - 1);
    let g1 = (g0 + 1).min(size - 1);
    let b1 = (b0 + 1).min(size - 1);

    let fr = rf - r0 as f32;
    let fg = gf - g0 as f32;
    let fb = bf - b0 as f32;

    let idx = |ri: usize, gi: usize, bi: usize| ((ri * size + gi) * size + bi) * 3;

    let c000 = idx(r0, g0, b0);
    let c001 = idx(r0, g0, b1);
    let c010 = idx(r0, g1, b0);
    let c011 = idx(r0, g1, b1);
    let c100 = idx(r1, g0, b0);
    let c101 = idx(r1, g0, b1);
    let c110 = idx(r1, g1, b0);
    let c111 = idx(r1, g1, b1);

    // Interpolate red channel
    let r00 = utils::mix(lut_data[c000], lut_data[c001], fb);
    let r01 = utils::mix(lut_data[c010], lut_data[c011], fb);
    let r10 = utils::mix(lut_data[c100], lut_data[c101], fb);
    let r11 = utils::mix(lut_data[c110], lut_data[c111], fb);

    let r0_mix = utils::mix(r00, r01, fg);
    let r1_mix = utils::mix(r10, r11, fg);
    let r_final = utils::mix(r0_mix, r1_mix, fr);

    // Interpolate green channel
    let g00 = utils::mix(lut_data[c000 + 1], lut_data[c001 + 1], fb);
    let g01 = utils::mix(lut_data[c010 + 1], lut_data[c011 + 1], fb);
    let g10 = utils::mix(lut_data[c100 + 1], lut_data[c101 + 1], fb);
    let g11 = utils::mix(lut_data[c110 + 1], lut_data[c111 + 1], fb);

    let g0_mix = utils::mix(g00, g01, fg);
    let g1_mix = utils::mix(g10, g11, fg);
    let g_final = utils::mix(g0_mix, g1_mix, fr);

    // Interpolate blue channel
    let b00 = utils::mix(lut_data[c000 + 2], lut_data[c001 + 2], fb);
    let b01 = utils::mix(lut_data[c010 + 2], lut_data[c011 + 2], fb);
    let b10 = utils::mix(lut_data[c100 + 2], lut_data[c101 + 2], fb);
    let b11 = utils::mix(lut_data[c110 + 2], lut_data[c111 + 2], fb);

    let b0_mix = utils::mix(b00, b01, fg);
    let b1_mix = utils::mix(b10, b11, fg);
    let b_final = utils::mix(b0_mix, b1_mix, fr);

    [r_final, g_final, b_final]
}

// Mix linear colors while preserving luminance characteristics
fn mix_linear_with_luma_preserve(base_linear: [f32; 3], graded_linear: [f32; 3], strength: f32) -> [f32; 3] {
    const EPSILON: f32 = 1e-6;

    if strength <= EPSILON {
        return base_linear;
    }

    let blended = [
        utils::mix(base_linear[0], graded_linear[0], strength),
        utils::mix(base_linear[1], graded_linear[1], strength),
        utils::mix(base_linear[2], graded_linear[2], strength)
    ];

    let base_y = utils::luminance(base_linear);
    let blended_y = utils::luminance(blended);

    if blended_y <= EPSILON {
        return blended;
    }

    let luma_scale = utils::clamp(base_y / blended_y, 0.6, 1.4);

    [
        utils::clamp01(blended[0] * luma_scale),
        utils::clamp01(blended[1] * luma_scale),
        utils::clamp01(blended[2] * luma_scale)
    ]
}
