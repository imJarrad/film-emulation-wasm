// Utility functions for the film emulation pipeline

// Set up panic hook for better error messages in WASM
pub fn set_panic_hook() {
    // When the `console_error_panic_hook` feature is enabled, we can call the
    // `set_panic_hook` function at least once during initialization, and then
    // we will get better error messages if our code ever panics.
    //
    // For more details see
    // https://github.com/rustwasm/console_error_panic_hook#readme
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

// Clamp a value between 0.0 and 1.0
pub fn clamp01(value: f32) -> f32 {
    if value < 0.0 {
        0.0
    } else if value > 1.0 {
        1.0
    } else {
        value
    }
}

// Clamp a value between min and max
pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

// Clamp an integer value between min and max
pub fn clamp_int(value: i32, min: i32, max: i32) -> i32 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

// Linear interpolation between two values
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

// Smoothstep interpolation (smooth 0-1 easing)
pub fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = clamp((value - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// Mix two values with a factor
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    lerp(a, b, t)
}

// Dot product of two 3D vectors
pub fn dot3(a: &[f32], b: &[f32]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// Standard luminance weights for sRGB
pub const LUMA_WEIGHTS: [f32; 3] = [0.2627, 0.6780, 0.0593];

// Compute luminance from RGB values
pub fn luminance(rgb: [f32; 3]) -> f32 {
    dot3(&rgb, &LUMA_WEIGHTS)
}

// sRGB to Linear conversion (component-wise)
pub fn srgb_to_linear(value: f32) -> f32 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

// Linear to sRGB conversion (component-wise)
pub fn linear_to_srgb(value: f32) -> f32 {
    if value <= 0.0031308 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    }
}

// Convert RGB array from sRGB to Linear
pub fn srgb_to_linear_vec(rgb: [f32; 3]) -> [f32; 3] {
    [
        srgb_to_linear(rgb[0]),
        srgb_to_linear(rgb[1]),
        srgb_to_linear(rgb[2])
    ]
}

// Convert RGB array from Linear to sRGB
pub fn linear_to_srgb_vec(rgb: [f32; 3]) -> [f32; 3] {
    [
        linear_to_srgb(rgb[0]),
        linear_to_srgb(rgb[1]),
        linear_to_srgb(rgb[2])
    ]
}

// Simple pseudo-random number generator (PCG-based)
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng { state: seed }
    }

    pub fn next_f32(&mut self) -> f32 {
        // Simple LCG for now - could be improved with proper PCG
        self.state = self.state.wrapping_mul(1103515245).wrapping_add(12345);
        (self.state % (1 << 31)) as f32 / (1 << 31) as f32
    }

    pub fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_mul(1103515245).wrapping_add(12345);
        self.state as u32
    }
}
