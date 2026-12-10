// Example 01: Flagship 16:9 Editorial Presentation Slide (Apple Liquid Glass HIG)
// - Content Layer: Full-bleed WebP architectural photograph + bare crisp typography & math in the open sky.
// - Functional Layer: Floating top navigation pill, circular share button, optical dome loupe,
//   and floating bottom Keynote transport dock + separated `+` action button.

#import "@local/liquidglass:0.1.0": glass-canvas, liquid-glass, presets // x-release-please-version

#set document(title: "Liquid Glass for Typst — Editorial Slide Showcase")
#set page(width: 640pt, height: 360pt, margin: 0pt)
#set text(
  font: ("Inter Display", "Inter", "Helvetica Neue", "Libertinus Serif"),
  fill: rgb("#0b1324"),
)

// Tier 1: Page-level WebP backdrop decoded ONCE via plugin.transition
#show: glass-canvas(
  background: read("assets/valencia-blue.webp", encoding: none),
  fit: "cover",
  ppi: 144,
)

// --- CONTENT LAYER (Bare vector typography & equation cleanly in the open upper sky) ---
#place(top + left, dx: 40pt, dy: 58pt, stack(
  dir: ttb,
  spacing: 6pt,
  text(size: 7.4pt, weight: "semibold", tracking: 0.16em, fill: rgb("#1e3a5f"))[
    OPTICAL MATERIALS · TYPST 0.15
  ],
  text(size: 29pt, weight: "bold", tracking: -0.03em, fill: rgb("#09111f"))[
    Liquid Glass
  ],
  text(size: 9.4pt, fill: rgb("#1e293b"))[
    Snell refraction, chromatic dispersion & #math.equation(alt: "G squared")[$G^2$] curvature — pure Rust WASM.
  ],
  pad(top: 2pt, text(size: 10.6pt, fill: rgb("#0f172a"))[
    #math.equation(alt: "Snell's Law and refraction displacement")[
      $n_1 sin theta_i = n_2 sin theta_t, quad Delta bold(x) prop -nabla d dot tan(theta_t - theta_i)$
    ]
  ]),
))

// --- FUNCTIONAL LAYER: Top Floating Navigation Pill + Circular Action Button ---
#place(top + left, dx: 40pt, dy: 18pt, liquid-glass(
  preset: presets.control,
  radius: 100%,
  inset: (x: 16pt, y: 6.5pt),
  blur: 1,
  ref-thickness: 14.0,
  ref-distance: 0.042,
  dispersion: 10.0,
  tint: rgb(255, 255, 255, 10%),
  dark-edge-factor: 28%,
)[
  #set text(size: 8.3pt, fill: rgb("#0f172a"))
  #grid(
    columns: (auto, auto, auto, auto),
    column-gutter: 14pt,
    align: horizon,
    text(weight: "bold")[Optics],
    text(fill: rgb("#334155"))[Geometry],
    text(fill: rgb("#334155"))[Fusion],
    text(fill: rgb("#334155"))[PDF/UA],
  )
])

#place(top + right, dx: -40pt, dy: 18pt, liquid-glass(
  preset: presets.control,
  shape: "circle",
  width: 28pt,
  height: 28pt,
  inset: 0pt,
  blur: 1,
  ref-thickness: 14.0,
  ref-distance: 0.042,
  dispersion: 10.0,
  tint: rgb(255, 255, 255, 10%),
  dark-edge-factor: 26%,
)[
  #align(center + horizon, text(size: 10.5pt, weight: "semibold", fill: white)[↗])
])

// --- FUNCTIONAL LAYER: Floating Circular Crystal Loupe over the Architectural Glass Dome Ribs ---
#place(top + right, dx: -176pt, dy: 174pt, liquid-glass(
  shape: "circle",
  width: 58pt,
  height: 58pt,
  inset: 0pt,
  blur: 1,
  ref-thickness: 20.0,
  ref-distance: 0.052,
  ref-factor: 1.48,
  dispersion: 12.0,
  tint: rgb(255, 255, 255, 0%),
  glare-angle: -30deg,
  glare-factor: 95%,
  dark-edge-factor: 45%,
  shadow-expand: 18.0,
  shadow-factor: 16%,
  shadow-offset: (0pt, 6pt),
)[])

// --- FUNCTIONAL LAYER: Floating Bottom Slide Transport Dock + Separated Circular Action Button ---
#place(bottom + center, dy: -18pt, stack(
  dir: ltr,
  spacing: 12pt,
  liquid-glass(
    preset: presets.control,
    width: 222pt,
    height: 38pt,
    radius: 100%,
    inset: 0pt,
    blur: 2,
    ref-thickness: 16.0,
    ref-distance: 0.046,
    ref-factor: 1.44,
    dispersion: 11.0,
    tint: rgb(255, 255, 255, 8%),
    glare-factor: 92%,
    dark-edge-factor: 38%,
    shadow-expand: 16.0,
    shadow-factor: 16%,
    shadow-offset: (0pt, 6pt),
  )[
    #align(center + horizon)[
      #set text(size: 8.8pt, weight: "semibold", fill: rgb("#082f49"))
      #grid(
        columns: (auto, auto, auto),
        column-gutter: 18pt,
        align: horizon,
        [◀],
        [03 / 12  ·  Refraction],
        [▶],
      )
    ]
  ],
  liquid-glass(
    preset: presets.control,
    shape: "circle",
    width: 38pt,
    height: 38pt,
    inset: 0pt,
    blur: 2,
    ref-thickness: 16.0,
    ref-distance: 0.046,
    ref-factor: 1.44,
    dispersion: 11.0,
    tint: rgb(255, 255, 255, 8%),
    glare-factor: 92%,
    dark-edge-factor: 38%,
    shadow-expand: 16.0,
    shadow-factor: 16%,
    shadow-offset: (0pt, 6pt),
  )[
    #align(center + horizon, text(size: 13pt, weight: "medium", fill: rgb("#082f49"))[+])
  ],
))
