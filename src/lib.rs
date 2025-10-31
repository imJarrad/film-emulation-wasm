// Film Emulation WASM Pipeline
// Proof-of-concept for WASM-based image processing with film emulation techniques

mod utils;
mod image_processing;
mod lut;
mod film_effects;
mod color;

use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};

// WASM module for film emulation pipeline

// Import the `console.log` macro
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

// Macro for console.log
macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

// Import configuration types from modules
pub use film_effects::{GrainConfig, HalationConfig};

pub use lut::{LutConfig, LutData};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FilmConfig {
    // LUT configuration
    pub lut: Option<LutConfig>,

    // Film effects configuration
    pub grain: Option<film_effects::GrainConfig>,
    pub halation: Option<film_effects::HalationConfig>,

    // Overall film strength (0.0 to 1.0)
    pub film_strength: f32,
}

// Image information structure - returns JSON string instead of complex struct
// to avoid WASM binding issues with String types

// Main processing function - the core of the film emulation pipeline
#[wasm_bindgen]
pub fn process_image(input_bytes: &[u8], config_json: &str) -> Result<Vec<u8>, JsValue> {
    console_log!("Starting film emulation processing...");
    console_log!("Input bytes length: {}", input_bytes.len());

    // Parse configuration
    let config: FilmConfig = serde_json::from_str(config_json)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse config: {}", e)))?;

    console_log!("Configuration parsed successfully");
    console_log!("Film strength: {}", config.film_strength);

    // Load and decode the input image
    let img = image_processing::load_image_from_bytes(input_bytes)?;
    console_log!("Image loaded: {}x{}", img.width(), img.height());

    // Determine optimal scaling for performance
    let original_width = img.width();
    let original_height = img.height();
    let mut scale_factor = image_processing::get_optimal_scale_factor(original_width, original_height);
    // Important: to avoid aliasing/tiling artifacts, always apply grain at
    // native resolution. Disable performance scaling when grain is enabled.
    if config.grain.is_some() {
        scale_factor = 1.0;
    }

    let processing_img = if scale_factor < 1.0 {
        image_processing::scale_down_image(&img, scale_factor)
    } else {
        img
    };

    let width = processing_img.width() as usize;
    let height = processing_img.height() as usize;

    console_log!("Processing at scale factor: {} ({}x{} -> {}x{})",
                scale_factor, original_width, original_height, width, height);
    let original_pixels = original_width as u64 * original_height as u64;
    let processing_pixels = width as u64 * height as u64;
    let reduction_percent = 100 - ((processing_pixels * 100) / original_pixels);
    console_log!("Pixel count: {} -> {} ({}% reduction)",
                original_pixels, processing_pixels, reduction_percent);

    // Convert to RGBA buffer for processing
    let rgba_data = image_processing::image_to_rgba(&processing_img);
    console_log!("Converted to RGBA buffer: {} bytes", rgba_data.len());

    // Apply LUT if configured
    let processed_data = if let Some(lut_config) = &config.lut {
        let lut_data = lut::parse_cube_data(&lut_config.data)?;
        lut::apply_lut(&rgba_data, width, height, &lut_data, lut_config.strength)?
    } else {
        rgba_data
    };

    // Apply film effects
    let mut final_data = processed_data;
    console_log!("Starting film effects application...");

    if let Some(grain_config) = &config.grain {
        console_log!("Applying grain effect...");
        final_data = film_effects::apply_grain(
            &final_data,
            width,
            height,
            grain_config,
            config.film_strength
        )?;
        console_log!("Grain effect applied successfully");
    }

    if let Some(halation_config) = &config.halation {
        console_log!("Applying halation effect...");
        final_data = film_effects::apply_halation(
            &final_data,
            width,
            height,
            halation_config,
            config.film_strength
        )?;
        console_log!("Halation effect applied successfully");
    }

    // (Removed bloom, vignette, fade, and cohesion effects)

    console_log!("All film effects applied successfully");
    console_log!("Final data size: {} bytes", final_data.len());

    // Convert RGBA data back to image
    let processed_img = image_processing::rgba_to_image(&final_data, width, height);

    // Scale back up to original size if we scaled down
    let final_img = if scale_factor < 1.0 {
        image_processing::scale_up_image(&processed_img, original_width, original_height)
    } else {
        processed_img
    };

    console_log!("Film emulation processing complete!");

    // Encode as PNG
    let encoded_data = image_processing::save_image_to_bytes(&final_img, image::ImageFormat::Png)?;
    console_log!("Image encoded as PNG: {} bytes", encoded_data.len());

    Ok(encoded_data)
}

// Provide a hardcoded default configuration matching the current working demo defaults.
// The LUT data field is left empty and should be filled by the caller with the
// contents of `amy-lut.cube` before invoking `process_image`.
#[wasm_bindgen]
pub fn get_default_config() -> String {
    let config = FilmConfig {
        lut: Some(LutConfig {
            config_type: "cube_file".to_string(),
            data: "".to_string(),
            strength: 0.8,
        }),
        grain: Some(GrainConfig {
            amount: 0.08,
            size: 1.0,
            roughness: 0.7,
            chroma: 0.0,
        }),
        halation: Some(HalationConfig {
            // Legacy/aggregate controls derived from per-channel values
            amount: (1.02 + 1.0 + 0.98) / 3.0,
            sigma: (2.1 + 2.0 + 1.9) / 3.0,
            spread: 2.50,

            tint: vec![1.0, 1.0, 1.0],
            source_limiter: 0.60,
            background_gain: 0.00,
            smoothness: 0.65,
            global_diffusion: 2.50,
            hue_shift: -1.00,
            blue_compensation: 0.20,
            impact: 0.20,

            // Per-channel film physics
            red_amount: 1.02,
            green_amount: 1.0,
            blue_amount: 0.98,
            red_sigma: 2.1,
            green_sigma: 2.0,
            blue_sigma: 1.9,
            micro_gate_strength: 0.00,
            micro_gate_bias: -0.60,
            emulsion_layers: 3,
            layer1_diffusion: 0.3,
            layer2_diffusion: 0.7,
            layer3_diffusion: 1.2,
            inter_layer_coupling: 0.10,
            spectral_mode: false,
            red_response_boost: 1.05,
            green_response_boost: 1.0,
            blue_response_boost: 0.98,
            film_stock_type: "".to_string(),
        }),
        film_strength: 1.0,
    };

    serde_json::to_string(&config).unwrap_or_else(|_| "{}".to_string())
}

// (Removed unused exports: get_image_info, extract_color_palette, get_preset_config, halation_batch)
