// Example 04 (Tier 2): Pure-Official-Typst 2-Pass Live Page Refraction
// - Content Layer: Publication-grade Typst monograph page with math, Fraunhofer spectral table,
//   vivid 6-band chromatic dispersion spectrum, and editorial body copy.
// - Functional Layer:
//   1. A pure-crystal circular magnifier loupe (`blur: 1, tint: 0%`) straddling the vivid
//      Fraunhofer spectrum bar & live typography so colors and glyphs curve visibly inside the lens.
//   2. A frosted floating iOS-style reader toolbar (`blur: 10, tint: 38%`) hovering cleanly over
//      scrolled paragraph text with legible labels and refracted edges.
//
// Pass 1: typst compile --input lg-pass=bg examples/04-two-pass-text.typ examples/.lg-bg/page-{p}.png --ppi 144
// Pass 2: typst compile --input lg-bg=".lg-bg/page-{p}.png" examples/04-two-pass-text.typ examples/04-two-pass-text.pdf

#import "@local/liquidglass:0.1.0": glass-canvas, liquid-glass, presets // x-release-please-version

#set document(title: "Liquid Glass — 2-Pass Live Page Refraction")
#set page(width: 480pt, height: 378pt, margin: (x: 26pt, top: 20pt, bottom: 16pt), fill: rgb("#fcfcfb"))
#set text(font: ("Libertinus Serif", "New Computer Modern", "Georgia"), size: 9.6pt, fill: rgb("#1c1917"))

#show: glass-canvas(
  ppi: 144,
  loader: path => read(path, encoding: none),
)

#let sans(body, ..args) = text(font: ("Inter Display", "Inter", "Helvetica Neue"), ..args)[#body]
#let mono(body, ..args) = text(font: ("JetBrainsMono NF", "Menlo", "DejaVu Sans Mono"), ..args)[#body]

// --- CONTENT LAYER: Editorial Header, Math, Spectral Table, Spectrum Band, Body Copy ---
#grid(
  columns: (1fr, auto),
  align: horizon,
  sans(size: 7.2pt, weight: "semibold", tracking: 0.14em, fill: rgb("#64748b"))[JOURNAL OF DIGITAL TYPOGRAPHY · § 2.4],
  mono(size: 7.2pt, fill: rgb("#94a3b8"))[2-PASS LIVE PAGE REFRACTION],
)
#v(4pt)
#line(length: 100%, stroke: 0.6pt + rgb("#e2e8f0"))
#v(9pt)

#sans(size: 16.5pt, weight: "bold", tracking: -0.02em, fill: rgb("#0f172a"))[
  Optical Refraction & Spectral Dispersion
]
#v(4pt)
#set par(leading: 0.58em, justify: true)
When a light ray crosses an interface between air ($n_1 approx 1.0$) and a curved crown-glass bevel ($n_2 approx 1.40$), its trajectory bends along the inward surface normal according to Snell's Law:

#v(1pt)
$ n_1 sin theta_i = n_2 sin theta_t, quad Delta bold(x) prop -nabla d(x, y) dot tan(theta_t - theta_i) $
#v(4pt)

// High-contrast Fraunhofer dispersion table
#table(
  columns: (1.08fr, 0.88fr, 0.92fr, 1.32fr),
  fill: (_, y) => if y == 0 { rgb("#0f172a") } else if calc.odd(y) { rgb("#f1f5f9") } else { white },
  stroke: (x, y) => if y == 0 { none } else { 0.5pt + rgb("#cbd5e1") },
  inset: (x: 8pt, y: 5pt),
  align: horizon,
  sans(size: 8pt, weight: "semibold", fill: white)[Fraunhofer Line],
  sans(size: 8pt, weight: "semibold", fill: white)[Wavelength],
  sans(size: 8pt, weight: "semibold", fill: white)[Index $n(lambda)$],
  sans(size: 8pt, weight: "semibold", fill: white)[Chromatic Fringe],
  [#box(width: 7pt, height: 7pt, radius: 2pt, fill: rgb("#ef4444")) #h(4pt) *C-line (Red)*],
  [$656.3 "nm"$],
  [$0.980 n$],
  [Outer warm rim],
  [#box(width: 7pt, height: 7pt, radius: 2pt, fill: rgb("#10b981")) #h(4pt) *d-line (Green)*],
  [$587.6 "nm"$],
  [$1.000 n$],
  [Reference ray],
  [#box(width: 7pt, height: 7pt, radius: 2pt, fill: rgb("#2563eb")) #h(4pt) *F-line (Blue)*],
  [$486.1 "nm"$],
  [$1.020 n$],
  [Inner cool rim],
)

#v(8pt)

// Vivid 6-band Fraunhofer optical spectrum bar with crisp vector wavelength labels
#let band(c, lbl) = rect(width: 100%, height: 18pt, fill: c, inset: 0pt)[
  #align(center + horizon, mono(size: 7pt, weight: "bold", fill: white)[#lbl])
]
#box(radius: 4pt, clip: true, width: 100%)[
  #grid(
    columns: (1fr, 1fr, 1fr, 1fr, 1fr, 1fr),
    gutter: 0pt,
    band(rgb("#dc2626"), "656 nm"),
    band(rgb("#ea580c"), "612 nm"),
    band(rgb("#16a34a"), "588 nm"),
    band(rgb("#0891b2"), "527 nm"),
    band(rgb("#2563eb"), "486 nm"),
    band(rgb("#7c3aed"), "431 nm"),
  )
]

#v(7pt)

In Apple's Liquid Glass architecture, the editorial content layer remains crisp, vector-sharp, and unobstructed, while compact floating navigation bars and optical inspection lenses hover above it—physically refracting typography, rules, and spectral bands as the reader scrolls beneath the chrome layer. Because the glass pass runs purely inside Typst's built-in 2-pass pipeline, every equation, table rule, and diagram on the page bends with full chromatic dispersion without leaving the official compiler.

// --- FUNCTIONAL LAYER (2-Pass Live Page Content Refraction!) ---

// 1. Pure Crystal Circular Optical Loupe straddling the vivid 6-band spectrum bar + table bottom + serif text
//    so spectral bands and typographic glyphs visibly curve & split with chromatic dispersion inside the crystal lens!
#place(
  top + right,
  dx: -24pt,
  dy: 209pt,
  liquid-glass(
    shape: "circle",
    width: 68pt,
    height: 68pt,
    inset: 0pt,
    blur: 1,
    ref-thickness: 22.0,
    ref-distance: 0.055,
    ref-factor: 1.52,
    dispersion: 14.0,
    tint: rgb(255, 255, 255, 0%),
    glare-angle: -30deg,
    glare-factor: 95%,
    dark-edge-width: 1.0,
    dark-edge-factor: 46%,
    shadow-expand: 20.0,
    shadow-factor: 18%,
    shadow-offset: (0pt, 7pt),
  )[],
)

// 2. Floating Bottom Frosted Reader Toolbar + Action Button hovering over scrolling body text
//    (Balanced Apple HIG frost: blur 10 + 38% white veil keeps labels 100% legible while rims refract text underneath)
#place(
  bottom + center,
  dy: -6pt,
  stack(
    dir: ltr,
    spacing: 10pt,
    liquid-glass(
      preset: presets.control,
      width: 214pt,
      height: 34pt,
      radius: 100%,
      inset: 0pt,
      blur: 10,
      ref-thickness: 14.0,
      ref-distance: 0.042,
      ref-factor: 1.44,
      dispersion: 11.0,
      tint: rgb(255, 255, 255, 38%),
      glare-factor: 92%,
      dark-edge-factor: 34%,
      shadow-expand: 14.0,
      shadow-factor: 14%,
      shadow-offset: (0pt, 5pt),
    )[
      #align(center + horizon)[
        #sans(size: 8.4pt, weight: "semibold", fill: rgb("#0f172a"))[
          #grid(
            columns: (auto, auto, auto, auto),
            column-gutter: 14pt,
            align: horizon,
            [Contents],
            [Aa],
            text(fill: rgb("#475569"))[14 / 42],
            [Search],
          )
        ]
      ]
    ],
    liquid-glass(
      preset: presets.control,
      shape: "circle",
      width: 34pt,
      height: 34pt,
      inset: 0pt,
      blur: 10,
      ref-thickness: 14.0,
      ref-distance: 0.042,
      ref-factor: 1.44,
      dispersion: 11.0,
      tint: rgb(255, 255, 255, 38%),
      glare-factor: 92%,
      dark-edge-factor: 34%,
      shadow-expand: 14.0,
      shadow-factor: 14%,
      shadow-offset: (0pt, 5pt),
    )[
      #align(center + horizon, sans(size: 10pt, weight: "semibold", fill: rgb("#0f172a"))[↗])
    ],
  ),
)
