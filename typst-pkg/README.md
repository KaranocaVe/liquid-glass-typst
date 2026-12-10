# `liquid-glass`

High-fidelity Apple Liquid Glass optical renderer for **Typst** — 100% self-contained pure WASM (`PNG`, `JPEG`, `WebP`, Typst gradients, and procedural backdrops), PDF vector $G^2$ corner clipping, multi-shape `smin` fusion, `liquid-glass-studio` JSON Preset import, and PDF/A-2b + PDF/UA-1 compliance.

## Quick Example

Following Apple's Liquid Glass design hierarchy, keep body content directly on the content layer and use `liquid-glass` for compact floating navigation pills, toolbars, badges, and controls hovering above it:

```typst
#import "@preview/liquid-glass:0.1.0": glass-canvas, liquid-glass

#set page(width: 640pt, height: 360pt, margin: 0pt)
#show: glass-canvas(
  background: read("wallpaper.webp", encoding: none),
  fit: "cover",
  ppi: 144,
)

#place(top + left, dx: 44pt, dy: 90pt)[
  = Liquid Glass in Typst
  $ n_1 sin theta_i = n_2 sin theta_t $
]

#place(bottom + center, dy: -20pt, liquid-glass(
  radius: 100%,
  inset: (x: 18pt, y: 7pt),
)[
  ◀   03 / 12 · Refraction   ▶
])
```

## Main Exports

- `glass-canvas(background, fit, ppi, loader)` — Page-level show-rule configuring the backdrop snapshot (`plugin.transition`) and optional 2-pass loader.
- `glass-box(width, height, radius, inset, background, fit, ppi, body)` — Scoped container backdrop for embedding glass cards inside ordinary pages.
- `liquid-glass(..optical-params, preset, ppi, edge, html-mode, body)` — Auto-sizing or fixed-size glass card/pill/lens with vector foreground.
- `glass-group(width, height, shapes, merge-rate, ..optical-params)` + `glass-rect` / `glass-circle` — Smooth polynomial union (`smin`) liquid fusion across multiple shapes.
- `presets` — Built-in styles (`clear`, `control`, `frosted`, `dark-ios27`, `subtle`); also accepts `json("liquid-glass-preset.json")` directly.

## Source & Reproducible WASM Build

Full Rust source, unit tests, and build scripts live at <https://github.com/KaranocaVe/liquid-glass-typst>.

## License

MIT
