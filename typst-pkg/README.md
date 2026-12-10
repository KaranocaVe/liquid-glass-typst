# `liquid-glass`

High-fidelity Apple Liquid Glass optical renderer for **Typst** — 100% self-contained pure WASM (`PNG`, `JPEG`, `WebP`, Typst gradients, and procedural backdrops), PDF vector $G^2$ corner clipping, multi-shape `smin` fusion, `liquid-glass-studio` JSON Preset import, and PDF/A-2b + PDF/UA-1 compliance.

## Quick Example

```typst
#import "@preview/liquid-glass:0.1.0": glass-canvas, liquid-glass, presets

#set page(width: 640pt, height: 360pt, margin: 0pt)
#show: glass-canvas(
  background: read("wallpaper.webp", encoding: none),
  fit: "cover",
  ppi: 144,
)

#place(center + horizon, liquid-glass(
  width: 340pt,
  inset: 18pt,
  preset: presets.frosted,
  radius: 32%,
)[
  = Liquid Glass in Typst
  Native vector text and math $n_1 sin theta_i = n_2 sin theta_t$ over refracted glass.
])
```

## Main Exports

- `glass-canvas(background, fit, ppi, loader)` — Page-level show-rule configuring the backdrop snapshot (`plugin.transition`) and optional 2-pass loader.
- `glass-box(width, height, radius, inset, background, fit, ppi, body)` — Scoped container backdrop for embedding glass cards inside ordinary pages.
- `liquid-glass(..optical-params, preset, ppi, edge, html-mode, body)` — Auto-sizing or fixed-size glass card/pill/lens with vector foreground.
- `glass-group(width, height, shapes, merge-rate, ..optical-params)` + `glass-rect` / `glass-circle` — Smooth polynomial union (`smin`) liquid fusion across multiple shapes.
- `presets` — Built-in styles (`clear`, `frosted`, `dark-ios27`, `subtle`); also accepts `json("liquid-glass-preset.json")` directly.

## Source & Reproducible WASM Build

Full Rust source, unit tests, and build scripts live at <https://github.com/KaranocaVe/liquid-glass-typst>.

## License

MIT
