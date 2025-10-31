# Halation Effect Implementation Guide

## Overview

The halation effect simulates light that reflects off the film base layer during exposure, creating a characteristic glow and haze around bright areas. This implementation is based on Dehancer's sophisticated multi-scale diffusion approach and offers fine-grained control over the effect characteristics.

## Physics

In analog film:
1. **Direct Exposure**: Light hits the film emulsion and creates the primary image
2. **Halation**: Some light passes through the emulsion and reflects off the film base layer back into the emulsion
3. **Result**: A glow/haze around bright areas, especially visible in highlights

Different film stocks have different halation characteristics due to varying base reflectivity and anti-halation layer designs.

## Parameter Reference

### Core Parameters

#### `amount` (0.0 - 1.0)
Overall strength multiplier. Works with `impact` and `film_strength` to determine final intensity.
- **0.0**: No halation
- **0.5**: Moderate halation
- **1.0**: Maximum halation strength

#### `impact` (0.0 - 1.0)
Controls the overall opacity/visibility of the halation effect, independent of `amount`.
- **Low (0.3)**: Subtle, delicate glow
- **Medium (0.6-0.7)**: Balanced presence
- **High (0.9+)**: Prominent, obvious glow

#### `sigma` (Local Diffusion)
Controls the small-scale glow size (emulsion layer scatter).
- **Values**: Typically 1.5-2.5
- **Low (1.0)**: Tight, sharp glows around highlights
- **High (3.0+)**: Softer, more diffuse glow

### Frequency Separation

#### `global_diffusion` (0.0 - 1.5)
Multiplier for large-scale haze (base layer reflection). Creates a separate, broader glow.
- **0.0**: Only local glow, no large haze
- **0.5**: Moderate secondary haze (typical film)
- **1.0+**: Strong large-scale bloom effect

**How it works**: The algorithm applies two Gaussian blurs to the highlight source:
- **Local**: `sigma` for small-scale detail
- **Global**: `sigma * (1.0 + global_diffusion * 2.0)` for large-scale effect

#### `smoothness` (0.0 - 1.0)
Balances the contribution of local vs. global diffusion.
- **0.0**: Prefer local glow (sharp, defined halos)
- **0.5**: Balanced mixture
- **1.0**: Prefer global diffusion (soft, hazy effect)

### Threshold and Visibility

#### `source_limiter` (0.0 - 1.0)
Minimum brightness required for halation to occur. Controls which pixels generate the halo source.
- **0.0**: Even very dark pixels create halation
- **0.15**: Typical film - halation starts in upper mid-tones (RECOMMENDED)
- **0.3+**: Only bright highlights create halation

**Effect**: 
- Lower values = halation visible around dimmer light sources
- Higher values = halation only around very bright highlights

#### `background_gain` (0.0 - 1.0)
Controls where halation is visible based on surrounding brightness. Modulates visibility across tonal ranges.
- **0.0**: Halation mostly in shadows, fades in highlights
- **0.4**: Moderate fading toward highlights (TYPICAL)
- **1.0**: Halation visible equally across all tones

**Tonal response**:
- Shadows (0-30%): Gradually enabled
- Midtones (30-70%): Full visibility
- Highlights (70-100%): Fades based on gain value

### Color Control

#### `tint` ([R, G, B] normalized 0.0-1.0)
Base color of the halation glow in sRGB space.
- **[1.0, 0.9, 0.6]**: Warm yellowish (typical tungsten film)
- **[1.0, 0.5, 0.2]**: Very warm orange
- **[1.0, 1.0, 0.8]**: Near-white (some color stocks)

#### `hue_shift` (-1.0 to +1.0)
Shifts halation color between red and yellow/green tones.
- **-1.0**: Pure red tint
- **0.0**: Use base tint unchanged
- **+1.0**: Shift toward yellow/green

This simulates different film emulsions' color characteristics.

#### `blue_compensation` (0.0 - 1.0)
Handles halation on cool (blue/cyan) backgrounds differently.
- **0.0**: No special handling
- **0.3**: Moderate blue background handling (TYPICAL)
- **1.0**: Strong blue suppression

**Purpose**: Some film stocks show less halation or different color when reflecting blue light.

## Typical Configurations

### Subtle/Realistic Halation
```json
{
  "amount": 0.12,
  "sigma": 1.6,
  "impact": 0.7,
  "tint": [1.0, 0.7, 0.4],
  "source_limiter": 0.15,
  "background_gain": 0.35,
  "smoothness": 0.4,
  "global_diffusion": 0.5,
  "hue_shift": 0.1,
  "blue_compensation": 0.2
}
```

### Dramatic Vintage
```json
{
  "amount": 0.25,
  "sigma": 2.2,
  "impact": 0.9,
  "tint": [1.0, 0.4, 0.2],
  "source_limiter": 0.12,
  "background_gain": 0.6,
  "smoothness": 0.7,
  "global_diffusion": 1.0,
  "hue_shift": 0.2,
  "blue_compensation": 0.3
}
```

### Minimal Modern
```json
{
  "amount": 0.05,
  "sigma": 1.2,
  "impact": 0.5,
  "tint": [1.0, 0.9, 0.7],
  "source_limiter": 0.25,
  "background_gain": 0.2,
  "smoothness": 0.2,
  "global_diffusion": 0.2,
  "hue_shift": 0.0,
  "blue_compensation": 0.1
}
```

## Tuning Guide

### Goal: More Visible Glow
1. Increase `amount` and `impact`
2. Decrease `source_limiter` to include dimmer highlights
3. Increase `sigma` for larger glow size

### Goal: Warmer/More Cinematic
1. Adjust `tint` toward orange/red
2. Use positive `hue_shift` (toward yellow)
3. Increase `global_diffusion` for softer haze

### Goal: Only Around Bright Specular Lights
1. Increase `source_limiter` (0.25+)
2. Reduce `background_gain` (below 0.3)
3. Decrease `smoothness` (below 0.3) for sharp glows
4. Reduce `global_diffusion` (below 0.3)

### Goal: Soft, Dreamy Effect
1. Keep `amount` high (0.2-0.3)
2. Increase `sigma` (2.0+)
3. Increase `smoothness` (0.7+)
4. Increase `global_diffusion` (0.8+)

## Technical Notes

### Performance Considerations
- The effect performs two Gaussian blurs on the source mask
- Blur radius scales with image width, so large images are proportionally more expensive
- The algorithm runs in linear color space for correct blending

### Color Space
- Input: sRGB (web standard)
- Processing: Linear (physically accurate)
- Output: sRGB
- This ensures colors blend correctly and don't shift unexpectedly

### Blending Mode
- Uses "Screen" blend mode for the halation glow
- This preserves highlights naturally while brightening midtones/shadows
- Alternative modes (Add, Soft Light) could be explored for different aesthetics

## Common Issues and Solutions

### Halation Doesn't Appear
- Check `source_limiter` - if too high (>0.25), only the brightest pixels generate halation
- Increase `amount` and `impact`
- Ensure image has bright areas (>70% luminance)
- Decrease `background_gain` if you want halation visible in shadows

### Halation Looks Dull/Muddy
- Increase `sigma` for larger, softer glows
- Increase `global_diffusion` for haze component
- Check the `tint` color - ensure it's bright enough
- Try increasing `hue_shift` for more vibrant yellow/orange

### Halation Only Around Tiny Lights
- This is correct behavior! Increase `smoothness` or `global_diffusion` for larger halos
- Or decrease `source_limiter` to include broader highlights

### Effect Too Prominent/Uncontrollable
- Reduce `impact` (0.3-0.5 for subtle effect)
- Increase `background_gain` to limit where halation appears
- Reduce `global_diffusion` to remove large-scale haze
