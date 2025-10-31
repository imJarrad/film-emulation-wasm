// Core image processing functionality for the film emulation pipeline

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use wasm_bindgen::prelude::*;

// Import the console.log macro
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

// Load an image from bytes and return a DynamicImage
pub fn load_image_from_bytes(bytes: &[u8]) -> Result<DynamicImage, JsValue> {
    console_log!("Loading image from {} bytes", bytes.len());
    let format = image::guess_format(bytes)
        .map_err(|e| JsValue::from_str(&format!("Failed to guess image format: {}", e)))?;
    console_log!("Detected image format: {:?}", format);

    let img = image::load_from_memory_with_format(bytes, format)
        .map_err(|e| JsValue::from_str(&format!("Failed to decode image: {}", e)))?;

    Ok(img)
}

// Convert a DynamicImage to RGBA8 byte array
pub fn image_to_rgba(img: &DynamicImage) -> Vec<u8> {
    let rgba_img = img.to_rgba8();
    rgba_img.into_raw()
}

// Convert RGBA8 byte array back to DynamicImage
pub fn rgba_to_image(rgba_data: &[u8], width: usize, height: usize) -> DynamicImage {
    let rgba_img = RgbaImage::from_raw(width as u32, height as u32, rgba_data.to_vec())
        .expect("Failed to create RGBA image from data");
    DynamicImage::ImageRgba8(rgba_img)
}

// Save image to bytes in specified format
pub fn save_image_to_bytes(img: &DynamicImage, format: ImageFormat) -> Result<Vec<u8>, JsValue> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    img.write_to(&mut buffer, format)
        .map_err(|e| JsValue::from_str(&format!("Failed to encode image: {}", e)))?;
    Ok(buffer.into_inner())
}

// Scale image down for faster processing (nearest neighbor for speed)
pub fn scale_down_image(img: &DynamicImage, scale_factor: f32) -> DynamicImage {
    let new_width = (img.width() as f32 * scale_factor) as u32;
    let new_height = (img.height() as f32 * scale_factor) as u32;

    if scale_factor >= 1.0 {
        return img.clone();
    }

    console_log!("Scaling image down from {}x{} to {}x{} (factor: {})",
                img.width(), img.height(), new_width, new_height, scale_factor);

    img.resize(new_width, new_height, image::imageops::FilterType::Nearest)
}

// Scale image back up to original size (Lanczos3 for quality)
pub fn scale_up_image(scaled_img: &DynamicImage, target_width: u32, target_height: u32) -> DynamicImage {
    if scaled_img.width() == target_width && scaled_img.height() == target_height {
        return scaled_img.clone();
    }

    console_log!("Scaling image back up from {}x{} to {}x{}",
                scaled_img.width(), scaled_img.height(), target_width, target_height);

    scaled_img.resize(target_width, target_height, image::imageops::FilterType::Lanczos3)
}

// Determine optimal scale factor based on image size and performance requirements
pub fn get_optimal_scale_factor(width: u32, height: u32) -> f32 {
    let pixel_count = width as u64 * height as u64;

    // For very large images, scale down significantly
    if pixel_count > 2_000_000 { // > 2M pixels
        0.5 // 50% scale = 25% of pixels
    } else if pixel_count > 1_000_000 { // > 1M pixels
        0.7 // 70% scale = 49% of pixels
    } else if pixel_count > 500_000 { // > 500K pixels
        0.8 // 80% scale = 64% of pixels
    } else {
        1.0 // No scaling needed
    }
}

// Get image dimensions from RGBA data
pub fn get_image_dimensions(rgba_data: &[u8]) -> Result<(usize, usize), JsValue> {
    if rgba_data.len() % 4 != 0 {
        return Err(JsValue::from_str("Invalid RGBA data length"));
    }

    let pixel_count = rgba_data.len() / 4;
    let width = (pixel_count as f64).sqrt() as usize;

    if width * width != pixel_count {
        return Err(JsValue::from_str("Image must be square or provide explicit dimensions"));
    }

    Ok((width, width))
}

// Create a test pattern image for debugging
pub fn create_test_pattern(width: u32, height: u32) -> DynamicImage {
    let mut img = RgbaImage::new(width, height);

    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let r = (x % 256) as u8;
        let g = (y % 256) as u8;
        let b = ((x + y) % 256) as u8;
        *pixel = Rgba([r, g, b, 255]);
    }

    DynamicImage::ImageRgba8(img)
}
