# Halation Effect - Visual Parameter Guide

## Quick Visual Reference

This guide shows what each parameter visually affects when adjusted.

---

## `amount` and `impact`

### Effect: Overall Strength

| Setting | Visual Result |
|---------|-------|
| `amount: 0.0` | No halation glow |
| `amount: 0.1` | Very subtle glow, almost imperceptible |
| `amount: 0.2` | Noticeable but gentle glow |
| `amount: 0.4` | Prominent, obvious glow |

**Combined Effect**:
- `amount * impact * film_strength = final_strength`
- Example: `amount: 0.2, impact: 0.5` = same as `amount: 0.1, impact: 1.0`

---

## `sigma` (Local Diffusion)

### Effect: Size of Small-Scale Glow

```
Low sigma (1.0):              Medium sigma (1.8):          High sigma (3.0):
+                             +                            +
| X X                         | X X X X                     | X X X X X X
| X H X                       | X H H X                     | X H H H X
| X X X                       | X X X X                     | X X X X X X
+                             +                            +
```

| Sigma | Visual | Use Case |
|-------|--------|----------|
| 0.8-1.2 | Sharp, tight halos around lights | Modern, controlled look |
| 1.5-2.0 | Balanced glow, medium spread | Typical film stock (RECOMMENDED) |
| 2.5-3.5 | Large, soft halos | Dreamy, vintage look |
| 4.0+ | Very diffuse, almost blurred glow | Heavy diffusion, stylized |

---

## `smoothness` (Local vs Global Blend)

### Effect: Glow Character

```
smoothness: 0.0              smoothness: 0.5              smoothness: 1.0
(Sharp local glow)          (Balanced)                   (Soft global haze)

      *                           * *                        * * * * *
     * H *                       * H H *                     * H H H *
      *                           * *                        * * * * *
      
(Tight dots around H)    (Both small and large)    (Large diffuse cloud)
```

| Value | Character | Feel |
|-------|-----------|------|
| 0.0 | Sharp, defined halos | Technical, precise |
| 0.3-0.4 | Mostly sharp with some haze | Realistic modern film |
| 0.5 | Balanced sharp and soft | Versatile |
| 0.7-0.8 | Mostly soft with some definition | Vintage, dreamy |
| 1.0 | Pure soft haze | Very romantic/stylized |

---

## `global_diffusion` (Large-Scale Haze Strength)

### Effect: Secondary Glow / Base Reflection

```
global_diffusion: 0.0        global_diffusion: 0.5        global_diffusion: 1.0
(No haze)                    (Moderate haze)              (Strong haze)

        *                           **                        * * *
       *H*                         *HH*                      *HHH*
        *                           **                        * * *
        
(Just local glow)    (Local + moderate haze)   (Local + strong haze)
```

| Value | Visual | Use Case |
|-------|--------|----------|
| 0.0 | Only local glow, sharp details | Modern digital clean look |
| 0.3 | Light secondary haze | Subtle vintage |
| 0.6 | Balanced haze | Typical film |
| 1.0+ | Strong hazing effect | Heavy vintage/expired film |

---

## `source_limiter` (Activation Threshold)

### Effect: Which Pixels Create Halation

```
source_limiter: 0.05         source_limiter: 0.15         source_limiter: 0.35
(Even dark areas glow)       (Mid-tone areas glow)        (Only bright areas glow)

Dark areas: glowing          Dark areas: no glow          Dark areas: no glow
Mid areas: glowing           Mid areas: glowing           Mid areas: no glow  
Bright areas: glowing        Bright areas: glowing        Bright areas: glowing
```

| Value | Activation | Use Case |
|-------|------------|----------|
| 0.0-0.08 | Very sensitivity, glow from dark areas | Extreme/artistic effect |
| 0.12-0.18 | Normal film sensitivity (TYPICAL) | Realistic film emulation |
| 0.20-0.30 | Only bright areas | Modern, controlled look |
| 0.35+ | Only highlights and specular lights | Minimal effect look |

**Real-world**: Different film stocks have different anti-halation layers:
- High value (0.25+) = Film with strong anti-halation layer
- Low value (0.12-0.15) = Film without anti-halation (more halation)

---

## `background_gain` (Visibility Modulation)

### Effect: Where Halation Appears (Tonal Distribution)

```
Tonal Range Visibility:

background_gain: 0.2        background_gain: 0.4         background_gain: 0.8
(Fades quickly)             (Moderate fade)              (Fades slowly)

Shadows:    ████ (50%)      Shadows:    ████ (50%)       Shadows:    ████ (50%)
Midtones:   ████ (100%)     Midtones:   ████ (100%)      Midtones:   ████ (100%)
Highlights: ██░░ (30%)      Highlights: ███░ (60%)       Highlights: ████ (80%)
```

| Value | Behavior | Use Case |
|-------|----------|----------|
| 0.0-0.2 | Halation strong in shadows, disappears in highlights | Stylized look |
| 0.3-0.5 | Gradual fade toward highlights (TYPICAL) | Realistic film |
| 0.6-0.8 | Halation maintains visibility through highlights | Aged/faded look |
| 1.0 | Uniform visibility across all tones | Special effect |

**Interpretation**:
- **Low (0.2)**: Halation is "defeated" by bright backgrounds
- **Medium (0.4)**: Halation visible but respects image hierarchy
- **High (0.8)**: Halation overpowers highlights (faded film look)

---

## `tint` (Base Color)

### Effect: Halation Color

```
                Red           Green         Blue
Warm film:    [1.0,         0.5,          0.2]   → Orange/warm glow
Neutral:      [1.0,         0.9,          0.7]   → Cream/warm white
Cool film:    [1.0,         1.0,          0.9]   → Near-white glow
Very warm:    [1.0,         0.3,          0.1]   → Deep orange
```

| Tint | Color | Film Emulation |
|------|-------|-----------------|
| [1.0, 0.9, 0.7] | Warm cream | Contemporary color film |
| [1.0, 0.7, 0.3] | Golden | Tungsten/interior lighting |
| [1.0, 0.5, 0.1] | Orange | Expired or intense warming |
| [1.0, 1.0, 0.9] | Nearly white | Clean color stock |

---

## `hue_shift` (Color Modulation)

### Effect: Red ← → Yellow Shift

```
hue_shift: -1.0    hue_shift: -0.5    hue_shift: 0.0    hue_shift: +0.5    hue_shift: +1.0
(Red)              (Reddish)          (Base tint)       (Yellowish)        (Yellow)

Deep red           Red-orange         Original color    Orange-yellow      Golden yellow
  ███               ███                  ███               ███               ███
```

| Value | Result | Use Case |
|-------|--------|----------|
| -0.5 to -1.0 | Shifts red | Tungsten-heavy, warm night |
| -0.2 to 0.2 | Near base tint | Neutral, default |
| +0.3 to +0.8 | Shifts yellow | Sunny day, afternoon light |
| +1.0 | Extreme yellow | Sunset/golden hour effect |

---

## `blue_compensation` (Cool Background Handling)

### Effect: How Blue Light is Handled

```
Image scenario: Blue sky with highlights

blue_compensation: 0.0       blue_compensation: 0.5       blue_compensation: 1.0
(Standard treatment)         (Moderate adjustment)        (Strong compensation)

Sky: Glow has full blue      Sky: Glow reduced blue       Sky: Glow very blue-reduced
Warm: Full warm glow         Warm: Full warm glow         Warm: Full warm glow
```

| Value | Effect | Reason |
|-------|--------|--------|
| 0.0 | No special handling, all colors equal | Neutral approach |
| 0.2-0.3 | Slight blue reduction (TYPICAL) | Matches real film behavior |
| 0.5 | Moderate blue suppression | Film is less responsive to blue |
| 1.0 | Strong blue component reduction | Extreme vintage look |

**Why it exists**: Real film often shows less halation from blue light sources due to:
- Dye-layer absorption
- Spectral sensitivity of film
- Anti-halation layer effectiveness (often more effective for blue)

---

## Practical Parameter Combinations

### Configuration: Bright Sunlit Scene

Want: Golden halos around sun reflections, visible but not overwhelming

```json
{
  "amount": 0.15,           // Moderate strength
  "impact": 0.8,            // Good presence
  "sigma": 2.0,             // Medium glow size
  "smoothness": 0.5,        // Balanced
  "global_diffusion": 0.7,  // Some haze
  "source_limiter": 0.15,   // Typical threshold
  "background_gain": 0.4,   // Normal fade
  "tint": [1.0, 0.7, 0.3],  // Warm golden
  "hue_shift": 0.2,         // Toward yellow
  "blue_compensation": 0.25 // Slight blue handling
}
```

**Result**: Golden glow around sun/reflections, fades toward corners, warm but not overwhelming

---

### Configuration: Nighttime/Cool Scene

Want: Subtle romantic glow without overpowering dim light

```json
{
  "amount": 0.08,           // Subtle
  "impact": 0.6,            // Gentle
  "sigma": 1.5,             // Small glow
  "smoothness": 0.3,        // Mostly sharp
  "global_diffusion": 0.3,  // Minimal haze
  "source_limiter": 0.25,   // Only bright sources
  "background_gain": 0.2,   // Fades quickly
  "tint": [1.0, 1.0, 0.9],  // Nearly white
  "hue_shift": -0.1,        // Slight warmth
  "blue_compensation": 0.4  // Handle cool tones
}
```

**Result**: Subtle, romantic glow that doesn't overwhelm dark scenes

---

### Configuration: Expired Film Look

Want: Heavy vintage effect, yellowed, lots of hazing

```json
{
  "amount": 0.35,           // Strong
  "impact": 0.95,           // Very visible
  "sigma": 2.5,             // Large glow
  "smoothness": 0.8,        // Lots of haze
  "global_diffusion": 1.2,  // Heavy secondary glow
  "source_limiter": 0.10,   // Very sensitive
  "background_gain": 0.8,   // Halation through highlights
  "tint": [1.0, 0.4, 0.1],  // Deep orange
  "hue_shift": 0.5,         // Toward yellow
  "blue_compensation": 0.1  // Minimal blue handling
}
```

**Result**: Heavy yellowed glow, strong haze, vintage/expired feel

---

## Troubleshooting Visual Issues

### "Halation doesn't show up"
- Increase `impact` (make it more visible)
- Increase `amount` (make it stronger)
- Decrease `source_limiter` (activate on dimmer pixels)
- Check your `tint` isn't black/dark

### "Halation is too sharp/scratchy"
- Increase `sigma` (larger glow)
- Increase `smoothness` (prefer global haze)
- Increase `global_diffusion` (add haze component)

### "Halation looks unnatural/weird"
- Check `background_gain` - may be too extreme
- Reduce `hue_shift` magnitude (keep closer to 0)
- Ensure `source_limiter` is reasonable (0.12-0.25 range)

### "Effect is subtle even at high values"
- Try a different `tint` color (brighter, more saturated)
- Increase `smoothness` for more visible effect
- Make sure image has bright areas (>70% luminance)
