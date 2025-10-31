# Halation Effect - Quick Reference Card

## Parameter Quick Lookup

| Parameter | Range | Default | Effect |
|-----------|-------|---------|--------|
| `amount` | 0.0-1.0 | 0.25 | Overall scattering intensity |
| `sigma` | 0.8-3.0 | 2.0 | Emulsion diffusion size |
| `tint` | RGB [0-1] | [1.0, 0.7, 0.4] | Atmospheric color |
| `impact` | 0.0-1.0 | 0.8 | Effect strength |
| `source_limiter` | 0.0-1.0 | 0.25 | Brightness threshold |
| `background_gain` | 0.0-1.0 | 0.5 | Midtone sensitivity |
| `smoothness` | 0.0-1.0 | 0.4 | Local vs global diffusion |
| `global_diffusion` | 0.0-1.5 | 0.4 | Atmospheric haze |
| `hue_shift` | -1.0 to +1.0 | 0.2 | Warmth adjustment |
| `blue_compensation` | 0.0-1.0 | 0.2 | Cool tone response |

## Quick Tweaks

### Need more visible glow?
```
↑ amount (0.2 → 0.3)
↑ impact (0.6 → 0.9)
↓ source_limiter (0.2 → 0.1)
```

### Too strong/harsh?
```
↓ amount (0.2 → 0.1)
↓ impact (0.8 → 0.5)
↑ smoothness (0.4 → 0.7)
```

### Want larger glow?
```
↑ sigma (1.5 → 2.5)
↑ global_diffusion (0.5 → 1.0)
↑ smoothness (0.3 → 0.7)
```

### Want sharper glow?
```
↓ sigma (2.0 → 1.2)
↓ global_diffusion (0.8 → 0.2)
↓ smoothness (0.7 → 0.2)
```

### Make it warmer/more vintage?
```
↑ hue_shift (0.1 → 0.4)
Adjust tint toward [1.0, 0.4, 0.1]
↑ global_diffusion (0.5 → 1.0)
```

### Reduce halation in highlights?
```
↓ background_gain (0.5 → 0.2)
```

### Keep halation through highlights?
```
↑ background_gain (0.4 → 0.8)
```

## Preset Starting Points

### Subtle Film
```json
{
  "amount": 0.08,
  "sigma": 1.5,
  "tint": [1.0, 0.8, 0.5],
  "impact": 0.6,
  "source_limiter": 0.18,
  "background_gain": 0.3,
  "smoothness": 0.3,
  "global_diffusion": 0.3,
  "hue_shift": 0.05,
  "blue_compensation": 0.15
}
```

### Atmospheric (RECOMMENDED)
```json
{
  "amount": 0.25,
  "sigma": 2.0,
  "tint": [1.0, 0.7, 0.4],
  "impact": 0.8,
  "source_limiter": 0.25,
  "background_gain": 0.5,
  "smoothness": 0.4,
  "global_diffusion": 0.4,
  "hue_shift": 0.2,
  "blue_compensation": 0.2
}
```

### Dramatic Vintage
```json
{
  "amount": 0.25,
  "sigma": 2.3,
  "tint": [1.0, 0.4, 0.15],
  "impact": 0.9,
  "source_limiter": 0.12,
  "background_gain": 0.6,
  "smoothness": 0.7,
  "global_diffusion": 1.0,
  "hue_shift": 0.3,
  "blue_compensation": 0.3
}
```

### Heavy/Expired Film
```json
{
  "amount": 0.35,
  "sigma": 2.8,
  "tint": [1.0, 0.3, 0.05],
  "impact": 0.95,
  "source_limiter": 0.08,
  "background_gain": 0.8,
  "smoothness": 0.85,
  "global_diffusion": 1.3,
  "hue_shift": 0.5,
  "blue_compensation": 0.1
}
```

## Common Issues → Solutions

| Problem | Cause | Solution |
|---------|-------|----------|
| No effect visible | `amount` too low | Increase to 0.2-0.3 (effect is very subtle) |
| Effect too weak | `impact` too low | Increase to 0.7-0.9 |
| Effect too strong | `amount` too high | Reduce to 0.15-0.2 |
| No atmospheric quality | `sigma` too low | Increase to 2.0+ for more diffusion |
| Effect only in highlights | `source_limiter` too high | Decrease to 0.2-0.25 |
| Effect in shadows too | `source_limiter` too low | Increase to 0.3-0.35 |
| Too cool/warm | `hue_shift` wrong | Adjust -0.1 to +0.3 range |
| Unnatural look | `background_gain` wrong | Try 0.4-0.6 for balance |

## Algorithm Overview

**TRUE FILM PHYSICS: Emulsion Layer Scattering**

```
Input Image (sRGB)
    ↓
[1] Convert to Linear Space
    ↓
[2] Compute Luminance
    ↓
[3] Build FILM-PHYSICS Source (only 15% brightest + color-aware)
    ↓
[4] Apply EMULSION Diffusion (sigma × 0.125 - light through film layers)
    ↓
[5] Compute EMULSION SENSITIVITY (peak in midtones, fade in shadows/highlights)
    ↓
[6] Generate ATMOSPHERIC Color (max 0.12 intensity, magenta undertone)
    ↓
[7] Overlay Blend (contrast-preserving - 0.03x multiplier!)
    ↓
[8] Convert to sRGB
    ↓
Output Image (Natural film atmosphere)
```

**Key Physics:**
- ✅ **Emulsion Sensitivity Curve**: Peak response in midtones (0.2-0.6 luminance)
- ✅ **Spectral Response**: Red/orange light creates more halation (real film)
- ✅ **Layer Scattering**: Like light bleeding through film emulsion layers
- ✅ **Microscopic Intensity**: 0.03x multiplier (barely perceptible)
- ✅ **Contrast Preservation**: Overlay blending maintains original contrast

## Color Recommendations

| Look | Tint | Hue_Shift |
|------|------|-----------|
| Neutral | [1.0, 0.9, 0.7] | 0.0 |
| Warm Film | [1.0, 0.6, 0.3] | 0.1-0.2 |
| Golden | [1.0, 0.7, 0.2] | 0.3 |
| Deep Orange | [1.0, 0.4, 0.1] | 0.2 |
| Tungsten | [1.0, 0.5, 0.2] | 0.0 |

## Performance Notes

- Two Gaussian blurs per effect
- Blur radius ∝ image width
- Typical cost: ~2-3ms for 1080p image
- Linear color space computations
- All processing in WASM (fast enough for real-time)

## See Also

- `HALATION_GUIDE.md` - Complete documentation
- `HALATION_VISUAL_GUIDE.md` - Visual examples
- `HALATION_IMPROVEMENTS.md` - Technical details
