// Color space conversions and utilities for the film emulation pipeline

use crate::utils;

// Convert sRGB color to OKLab color space
// OKLab provides perceptually uniform color space that's great for color manipulation
pub fn srgb_to_oklab(r: f32, g: f32, b: f32) -> [f32; 3] {
    let lrgb = utils::srgb_to_linear_vec([r, g, b]);

    // LMS transformation matrix (sRGB to LMS)
    let lms = [
        0.4122214708 * lrgb[0] + 0.5363325363 * lrgb[1] + 0.0514459929 * lrgb[2],
        0.2119034982 * lrgb[0] + 0.6806995451 * lrgb[1] + 0.1073969566 * lrgb[2],
        0.0883024619 * lrgb[0] + 0.2817188376 * lrgb[1] + 0.6299787005 * lrgb[2]
    ];

    // Apply cube root with epsilon for numerical stability
    const EPSILON: f32 = 1e-10;
    let lms_cbrt = [
        lms[0].abs().max(EPSILON).cbrt().copysign(lms[0]),
        lms[1].abs().max(EPSILON).cbrt().copysign(lms[1]),
        lms[2].abs().max(EPSILON).cbrt().copysign(lms[2])
    ];

    // OKLab transformation matrix (LMS to OKLab)
    [
        0.2104542553 * lms_cbrt[0] + 0.7936177850 * lms_cbrt[1] - 0.0040720468 * lms_cbrt[2],
        1.9779984951 * lms_cbrt[0] - 2.4285922050 * lms_cbrt[1] + 0.4505937099 * lms_cbrt[2],
        0.0259040371 * lms_cbrt[0] + 0.7827717662 * lms_cbrt[1] - 0.8086757660 * lms_cbrt[2]
    ]
}

// Convert OKLab color back to sRGB
pub fn oklab_to_srgb(l: f32, a: f32, b: f32) -> [f32; 3] {
    // OKLab to LMS
    let lms_cbrt = [
        l + 0.3963377774 * a + 0.2158037573 * b,
        l - 0.1055613458 * a - 0.0638541728 * b,
        l - 0.0894841775 * a - 1.2914855480 * b
    ];

    // Apply cube with epsilon
    const EPSILON: f32 = 1e-10;
    let lms = [
        lms_cbrt[0].abs().max(EPSILON).powi(3).copysign(lms_cbrt[0]),
        lms_cbrt[1].abs().max(EPSILON).powi(3).copysign(lms_cbrt[1]),
        lms_cbrt[2].abs().max(EPSILON).powi(3).copysign(lms_cbrt[2])
    ];

    // LMS to linear sRGB transformation matrix (inverse)
    let lrgb = [
        4.0767416621 * lms[0] - 3.3077115913 * lms[1] + 0.2309699292 * lms[2],
        -1.2684380046 * lms[0] + 2.6097574011 * lms[1] - 0.3413193965 * lms[2],
        -0.0041960863 * lms[0] - 0.7034186147 * lms[1] + 1.7076147010 * lms[2]
    ];

    // Linear sRGB to sRGB
    utils::linear_to_srgb_vec(lrgb)
}

// Apply soft knee compression for highlight roll-off
pub fn soft_knee_compression(value: f32, knee_start: f32, knee_strength: f32) -> f32 {
    if value <= knee_start {
        value
    } else {
        let t = (value - knee_start) * knee_strength;
        knee_start + (1.0 - (-t).exp()) / knee_strength
    }
}

// Apply safety guards to prevent color clipping and over-saturation
pub fn apply_safety_guards(r: f32, g: f32, b: f32) -> [f32; 3] {
    // Soft highlight roll-off above ~0.9
    const KNEE_START: f32 = 0.90;
    const KNEE_STRENGTH: f32 = 6.0;

    let rolled_off = [
        soft_knee_compression(r, KNEE_START, KNEE_STRENGTH),
        soft_knee_compression(g, KNEE_START, KNEE_STRENGTH),
        soft_knee_compression(b, KNEE_START, KNEE_STRENGTH)
    ];

    // Saturation guard in OKLab
    let oklab = srgb_to_oklab(rolled_off[0], rolled_off[1], rolled_off[2]);
    let c = (oklab[1] * oklab[1] + oklab[2] * oklab[2]).sqrt();
    const C_MAX: f32 = 0.13;

    if c > C_MAX {
        let k = C_MAX + (1.0 - (-(c - C_MAX) * 8.0).exp()) / 8.0;
        let scaled_a = oklab[1] * k / c;
        let scaled_b = oklab[2] * k / c;
        let final_rgb = oklab_to_srgb(oklab[0], scaled_a, scaled_b);
        [
            utils::clamp01(final_rgb[0]),
            utils::clamp01(final_rgb[1]),
            utils::clamp01(final_rgb[2])
        ]
    } else {
        [
            utils::clamp01(rolled_off[0]),
            utils::clamp01(rolled_off[1]),
            utils::clamp01(rolled_off[2])
        ]
    }
}

// Blend modes for film effects

// Screen blend mode (used for bloom and halation)
pub fn blend_screen(base: f32, blend: f32) -> f32 {
    1.0 - (1.0 - utils::clamp01(base)) * (1.0 - utils::clamp01(blend))
}

// Soft light blend mode (used for light leaks)
pub fn blend_soft_light(base: f32, blend: f32) -> f32 {
    let b = utils::clamp01(blend);
    if b < 0.5 {
        base - (1.0 - 2.0 * b) * base * (1.0 - base)
    } else {
        base + (2.0 * b - 1.0) * (base.sqrt() - base)
    }
}

// Overlay blend mode
pub fn blend_overlay(base: f32, blend: f32) -> f32 {
    let b = utils::clamp01(base);
    let bl = utils::clamp01(blend);
    if b < 0.5 {
        2.0 * b * bl
    } else {
        1.0 - 2.0 * (1.0 - b) * (1.0 - bl)
    }
}

// Convert RGB to grayscale using standard luminance weights
pub fn rgb_to_grayscale(r: f32, g: f32, b: f32) -> f32 {
    utils::luminance([r, g, b])
}
