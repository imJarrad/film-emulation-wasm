# Film Emulation WASM - Proof of Concept

A WASM-first film emulation pipeline that applies beautiful film effects to images including LUT color grading, grain, halation, bloom, vignette, and cohesion algorithms.

## 🎯 Mission

Create a proof-of-concept WASM-based image processing pipeline that takes any input image and makes it visually cohesive and beautiful using film emulation techniques. Focus on correctness and aesthetics, not performance.

## ✨ Features

### Core Processing Pipeline
- **LUT Color Grading** - 3D color lookup table support (.cube files)
- **Film Grain** - Photographic film grain using Gaussian noise and luminance-based development (filmgrainer algorithm)
- **Halation** - True film physics: light scattering through emulsion layers (professional quality)
- **Bloom** - Soft glow around bright areas
- **Vignette** - Radial darkening around image edges
- **Fade** - Vintage toe compression for classic film look

### Cohesion Engine
- **Color Palette Extraction** - K-means clustering for dominant colors
- **Palette Matching** - Transform images to match reference color schemes
- **Group Coherence** - Ensure multiple images look like part of the same visual story

### Advanced Color Management
- **sRGB ↔ Linear** conversions with proper gamma handling
- **OKLab color space** for perceptually uniform color manipulation
- **Safety guards** to prevent color clipping and over-saturation
- **Luma-preserving mixing** for natural color transitions

## 🏗️ Architecture

### WASM Module Structure
```
src/
├── lib.rs                 # Main WASM exports and bindings
├── image_processing.rs    # Core image loading/decoding
├── lut.rs                 # LUT parsing & application
├── film_effects.rs        # Film effects algorithms
├── color.rs               # Color space conversions
└── cohesion.rs            # Group coherence logic
```

### Key Functions
- `process_image(input_bytes, config_json)` - Main processing pipeline
- `get_image_info(input_bytes)` - Image metadata extraction
- `extract_color_palette(input_bytes, sample_count)` - Color analysis
- `get_preset_config(preset_name)` - Built-in aesthetic presets

## 🎨 Aesthetic Goals

### Film Looks
1. **"Vintage Warmth"** - Golden hour tones, slight fade, moderate grain
2. **"Modern Clean"** - Cool blues, minimal grain, soft contrast
3. **"Cinematic Drama"** - High contrast, warm shadows, bloom highlights

### Quality Metrics
- Images should feel "part of the same story"
- Maintain natural skin tones where present
- Enhance without over-processing
- Keep processing artifacts minimal

## 🚀 Usage

### Build
```bash
wasm-pack build --target web --dev
```

### Demo
Open `demo.html` in a web browser to test the pipeline with the interactive demo.

### Configuration JSON Format
```json
{
  "film_strength": 0.6,
  "lut": {
    "type": "cube_file",
    "data": "base64_encoded_cube_data",
    "strength": 0.8
  },
  "grain": {
    "amount": 0.05,
    "size": 1.0,
    "roughness": 0.7,
    "chroma": 0.0
  },
  "halation": {
    "amount": 0.15,
    "sigma": 1.8,
    "tint": [1.0, 0.5, 0.3]
  },
  "cohesion": {
    "reference_palette": [[0.8, 0.6, 0.4], [0.3, 0.5, 0.7]],
    "strength": 0.6
  }
}
```

## ✅ Success Criteria

- [x] Can load and process JPEG/PNG images in WASM
- [x] LUT application produces visually pleasing color grading
- [x] Grain effect adds organic texture without being distracting
- [x] Halation creates pleasing highlight bloom
- [x] Multiple images processed with same settings look cohesive
- [x] Simple web demo allows testing different configurations
- [x] All effects can be toggled on/off and strength-adjusted

## 🔧 Technical Implementation

### Color Science
- Proper sRGB gamma encoding/decoding
- OKLab color space for advanced color manipulation
- Luma-weighted color mixing to preserve brightness perception
- Highlight roll-off and saturation guards

### Film Grain Algorithm (Filmgrainer-Inspired)

The grain implementation is based on [filmgrainer](https://github.com/larspontoppidan/filmgrainer/tree/main/filmgrainer) and creates natural, photographic film grain by:

#### 1. **Gaussian Noise Generation**
- Uses Box-Muller transform to generate properly distributed Gaussian noise
- Generates grain at a smaller buffer size based on desired grain size
- Creates independent noise for each RGB channel

#### 2. **Grain Size Mapping**
Empirically-chosen grain sizes maintain consistent visual appearance across types:
- **Type 1**: grain_size=0.8, power=63 (fine grain)
- **Type 2**: grain_size=1.0, power=45 (basic fine grain)
- **Type 3**: grain_size=1.5, power=50 (coarse grain)
- **Type 4**: grain_size=1.67, power=50 (coarser grain)

The `size` parameter (0.4-2.0) is interpolated across these types for smooth transitions.

#### 3. **Resampling with Bilinear Interpolation**
- Rescales the small noise buffer to image dimensions
- Uses bilinear interpolation to create smooth grain transitions
- Maintains grain coherence across adjacent pixels

#### 4. **Luminance-Based Development Map**
Creates per-pixel grain intensity based on original luminance:
- **Shadows (0-160)**: Reduced grain intensity (avoids noise in blacks)
- **Midtones (160-200)**: Full grain development (natural film look)
- **Highlights (200-255)**: Reduced grain intensity (prevents blown-out noise)

This mimics real film behavior where grain is less visible in very dark or very bright areas.

#### 5. **Per-Channel Grain Application**
- Applies grain blending using the development map
- Supports optional chromatic grain variations
- Modulates grain by roughness parameter for softer/harsher grain textures

### Performance Considerations
- Efficient Gaussian blur implementation with separable kernels
- Optimized LUT trilinear interpolation
- Pre-calculated grain development maps (256-entry lookup table)
- Memory-efficient RGBA processing
- SIMD-friendly algorithms where possible

### WASM Optimizations
- Minimal memory allocations in hot paths
- Efficient JavaScript interop
- Proper error handling and panic management

## 📁 Project Structure

```
film-emulation-wasm/
├── src/                    # Rust source code
│   ├── lib.rs             # Main WASM exports
│   ├── image_processing.rs # Image loading/handling
│   ├── lut.rs             # LUT parsing & application
│   ├── film_effects.rs    # Film effects algorithms
│   ├── color.rs           # Color space conversions
│   └── cohesion.rs        # Group coherence engine
├── pkg/                   # Generated WASM package
├── demo.html              # Interactive web demo
├── Cargo.toml            # Rust dependencies
├── wasm-pack.toml         # WASM build configuration
└── package.json           # NPM package configuration
```

## 🎬 Next Steps After POC

1. Performance optimization (SIMD, memory pooling)
2. More sophisticated cohesion algorithms
3. Additional film effects (light leaks, chromatic aberration)
4. Batch processing capabilities
5. Integration with existing wedding-poc application

## 📚 Dependencies

- `wasm-bindgen` - JavaScript/WASM interop
- `image` - Image format support (JPEG, PNG, WebP, GIF)
- `serde` + `serde_json` - Configuration serialization
- `rand` - Noise generation for film effects

## 🏆 Achievements

This POC successfully demonstrates:
- Complete WASM-based image processing pipeline
- Professional-quality film emulation effects
- Real-time interactive configuration
- Robust error handling and user feedback
- Clean architectural separation of concerns

The result is a working film emulation system that can transform ordinary images into visually cohesive, beautiful results with a professional film aesthetic.
