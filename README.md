# Liquid Glass for Typst

High-fidelity Apple Liquid Glass optical renderer for **Typst** — 100% self-contained in a pure Rust WASM plugin (`~529 KB`), zero external CLI required, with print-ready **PDF/A-2b & PDF/UA-1** compatibility.

Ported from the exact optical model of [`liquid-glass-studio`](https://github.com/iyinchao/liquid-glass-studio) (including a fix for the 45° medial-axis circular-arc antipodal SDF sign-flip bug).

![Liquid Glass Editorial Slide Showcase](docs/previews/01-slide-showcase.png)

## Previews (Compiled directly by Typst 0.15.1)

![Polynomial smin Morphing Controls](docs/previews/02-smin-blob.png)

| Optical Preset & Studio JSON Specimen | 2-Pass Live Typst Content Refraction |
| :---: | :---: |
| ![Presets](docs/previews/03-preset-import.png) | ![2-Pass Text Refraction](docs/previews/04-two-pass-text.png) |

> **Design Note (Apple Liquid Glass HIG)**: Liquid Glass belongs on the **floating functional/navigation layer** — compact navigation pills, morphing `smin` toolbars, circular action buttons, and optical inspection lenses hovering *above* the content layer. Keep body paragraphs, equations, and tables directly in the content layer rather than wrapping large blocks of text inside glass containers.

## Features

- **1:1 Liquid Glass Optics**: $G^2$ continuous-curvature corners (cubic Bézier transition curves), exact Euclidean SDF, polynomial smooth union (`smin`) multi-shape fusion, Snell's Law bevel refraction, 3-channel RGB chromatic dispersion, CIE LCH Fresnel & dual-lobe directional glare, iOS 27 contour-based dark edges, and seamless border-tapered drop shadows.
- **PDF Vector Crispness + Fast `wasmi` Execution**:
  - **Single-shape default (`edge: "vector"`)**: Renders optical refraction at 144 PPI (default, configurable via `ppi` or `--input lg-ppi=300`) and wraps it in a **filterless** PDF vector $G^2$ `<clipPath>` — razor-sharp edges at arbitrary zoom at 1/4 the pixel cost.
  - **Multi-shape fusion (`#glass-group`)**: Automatic smooth anti-aliased RGBA PNG output with far-field SDF culling.
  - **`wasmi` optimizations**: `plugin.transition` single-decode backdrop snapshots (`PNG`, `JPEG`, `WebP` with automatic ICC v2/v4 wide-gamut → sRGB conversion, plus Typst `gradient.linear`/`gradient.radial`, solid colors, and procedural patterns), cached SDF grids + 4-quadrant mirror symmetry, exact separable Gaussian (`blur ≤ 8`) + $O(1)/\text{px}$ 3-pass Kovesi sliding box blur (`blur > 8`), CIE LCH LUTs, and 0-zlib Stored-Block PNG output (re-compressed natively by Typst's `krilla`).
- **Three-Tier Backdrop Architecture**:
  1. **Tier 1 (Single-pass, zero extra steps)**: Page-wide `#show: glass-canvas(...)` or scoped `#glass-box(...)` over images, Typst gradients, solid fills, or procedural patterns.
  2. **Tier 2 (Pure official Typst 2-Pass)**: Refract **arbitrary Typst paragraphs, math, tables, and vector diagrams** behind floating glass using `--input lg-pass=bg` and `--input lg-bg=...` (no third-party CLI).
  3. **Tier 3 (No-backdrop & HTML)**: Pure-Typst native `curve` $G^2$ vector fallback (zero WASM), plus Typst 0.15 `--features html` support (`html-mode: "image" | "css"`).
- **Direct `liquid-glass-studio` Preset Import**: Pass `json("liquid-glass-preset.json")` directly to `preset:` (including legacy v1 migrations).
- **Standards-Compliant**: Decorative glass layers are marked with `pdf.artifact(...)`, keeping foreground text, links, and equations 100% vector and passing `typst compile --pdf-standard a-2b,ua-1`.

## Quick Start

### Install Locally (`@local/liquid-glass:0.1.0`)

```bash
git clone https://github.com/KaranocaVe/liquid-glass-typst.git
cd liquid-glass-typst
./scripts/install-local.sh
```

*(Requires Typst >= 0.13; tested on Typst 0.15.1. To rebuild the WASM binary from source, run `./scripts/build-wasm.sh` with `rustup target add wasm32-unknown-unknown`.)*

### Basic Usage (Single-Pass)

```typst
#import "@local/liquid-glass:0.1.0": glass-canvas, liquid-glass, presets

#set page(width: 640pt, height: 360pt, margin: 0pt)
#show: glass-canvas(
  background: read("assets/valencia-blue.webp", encoding: none),
  fit: "cover",
  ppi: 144, // override for print with: typst compile --input lg-ppi=300
)

// Content layer: crisp bare vector title & math directly on the open sky
#place(top + left, dx: 40pt, dy: 58pt)[
  = Liquid Glass
  $ n_1 sin theta_i = n_2 sin theta_t $
]

// Functional layer: compact floating Liquid Glass navigation pill
#place(bottom + center, dy: -18pt, liquid-glass(
  preset: presets.control,
  radius: 100%,
  inset: (x: 18pt, y: 7pt),
)[
  ◀   03 / 12 · Refraction   ▶
])
```

### Morphing Floating Toolbar (`#glass-group` + `smin`)

```typst
#import "@local/liquid-glass:0.1.0": glass-box, glass-group, glass-rect, glass-circle

#glass-box(width: 296pt, height: 256pt, radius: 15pt, background: read("assets/burano-canal.jpg", encoding: none))[
  #place(bottom + center, dy: -22pt, glass-group(
    width: 248pt, height: 48pt, merge-rate: 0.038, blur: 2, dispersion: 12,
    tint: rgb(15, 23, 42, 18%),
    shapes: (
      glass-rect(x: 92pt, y: 24pt, width: 174pt, height: 38pt, radius: 100%, inset: 0pt)[Photos · Albums · Map],
      glass-circle(x: 208pt, y: 24pt, radius: 19pt, inset: 0pt)[+],
    ),
  ))
]
```

### Importing a `liquid-glass-studio` JSON Preset

```typst
#let my-preset = json("liquid-glass-preset.json")
#liquid-glass(preset: my-preset)[Styled directly from Liquid Glass Studio]
```

### 2-Pass Arbitrary Page Backdrop Refraction

In your document, pass a lexical `loader` closure to `glass-canvas`:

```typst
#show: glass-canvas(ppi: 144, loader: p => read(p, encoding: none))
```

Then compile with two standard `typst` commands:

```bash
typst compile --input lg-pass=bg doc.typ ".lg-bg/page-{p}.png" --ppi 144
typst compile --input lg-bg=".lg-bg/page-{p}.png" doc.typ doc.pdf
```

## Project Structure

- `crates/lg-core/` — Pure-Rust optical engine (`geometry`, `color`, `blur`, `backdrop`, `renderer`, `png_fast`) with unit tests (`cargo test`).
- `crates/lg-wasm/` — Thin `wasm-minimal-protocol` plugin compiled to `wasm32-unknown-unknown`.
- `typst-pkg/` — Self-contained Typst package (`typst.toml`, `src/*.typ`, `assets/liquid-glass.wasm`).
- `examples/` — 5 runnable examples covering slides, `smin` fusion, presets, 2-pass live content refraction, and pure-vector/HTML export ([photography credits](examples/assets/CREDITS.md)).

## License

Code is licensed under [MIT](LICENSE). Example photographs in `examples/assets/` are openly licensed from Wikimedia Commons (CC0 / Public Domain / CC BY); see [`examples/assets/CREDITS.md`](examples/assets/CREDITS.md).
