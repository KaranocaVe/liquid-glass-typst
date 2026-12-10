// Example 04 (Tier 2): Pure-official-Typst 2-Pass Real Page Refraction
// Follows Apple Liquid Glass HIG strictly:
// - Content Layer: clean, readable academic typography, equations, and data table.
// - Functional Layer: floating top section pill, circular optical loupe peeking over
//   table gridlines, and a bottom floating reader toolbar hovering above scrolling body text!
//
// Pass 1: typst compile --input lg-pass=bg examples/04-two-pass-text.typ examples/.lg-bg/page-{p}.png --ppi 144
// Pass 2: typst compile --input lg-bg=".lg-bg/page-{p}.png" examples/04-two-pass-text.typ examples/04-two-pass-text.pdf

#import "@local/liquid-glass:0.1.0": glass-canvas, liquid-glass, presets

#set page(width: 440pt, height: 356pt, margin: (top: 52pt, bottom: 18pt, x: 24pt), fill: rgb("#fafaf9"))
#set text(font: ("PingFang SC", "Helvetica Neue", "Libertinus Serif"), size: 9.8pt, fill: rgb("#1c1917"))

#show: glass-canvas(
  ppi: 144,
  loader: path => read(path, encoding: none),
)

// --- CONTENT LAYER: Real Typst typography, math, table, and scrolling lower content ---
= Optical Refraction in Digital Publishing

When a light ray crosses an interface between air ($n_1 approx 1.0$) and curved glass ($n_2 approx 1.4$), its angle bends according to Snell's Law:

$ n_1 sin theta_i = n_2 sin theta_t, quad Delta x prop -nabla d(x, y) dot tan(theta_t - theta_i) $

#v(4pt)
#table(
  columns: (1fr, 1fr, 1fr),
  fill: (_, y) => if y == 0 { rgb("#0284c7") } else if calc.odd(y) { rgb("#e0f2fe") } else { white },
  stroke: 0.6pt + rgb("#bae6fd"),
  inset: 6pt,
  text(fill: white, weight: "bold")[Channel],
  text(fill: white, weight: "bold")[Refractive Index],
  text(fill: white, weight: "bold")[Dispersion Shift],
  [Red ($R$)], [$0.98 n$], [Outer warm fringe],
  [Green ($G$)], [$1.00 n$], [Reference ray],
  [Blue ($B$)], [$1.02 n$], [Inner cool fringe],
)

#v(5pt)
In Apple's Liquid Glass hierarchy, the content layer stays solid, crisp, and legible while compact floating navigation bars, page controls, and optical markers hover above it—subtly refracting lines of text, rules, and color bands as content scrolls beneath the functional chrome layer.

#v(4pt)
#rect(width: 100%, height: 22pt, radius: 5pt, fill: gradient.linear(rgb("#0284c7"), rgb("#6366f1"), rgb("#ec4899")), inset: (x: 10pt, y: 5pt))[
  #text(size: 8.6pt, fill: white, weight: "semibold")[Figure 2.4 · Spectral dispersion profile across $n_R = 0.98n, n_G = 1.00n, n_B = 1.02n$]
]

// --- FUNCTIONAL LAYER (2-Pass refracting live Typst page content underneath!) ---

// 1. Top floating section/header bar pill (`presets.control`: scaled bevel, clean light glass)
#place(
  top + center,
  dy: -36pt,
  liquid-glass(
    preset: presets.control,
    radius: 100%,
    inset: (x: 16pt, y: 5.5pt),
  )[
    #text(size: 8.4pt, weight: "semibold", fill: rgb("#0f172a"))[§ 2.4 Optical Refraction  ·  2-Pass Live Page Layer]
  ],
)

// 2. Small floating circular optical loupe peeking over the corner of the table (stronger clear lensing)
#place(
  top + right,
  dx: -10pt,
  dy: 112pt,
  liquid-glass(
    preset: presets.control,
    shape: "circle",
    width: 54pt,
    height: 54pt,
    inset: 0pt,
    blur: 1,
    ref-thickness: 14.0,
    ref-distance: 0.04,
    dispersion: 10.0,
    tint: rgb(255, 255, 255, 6%),
  )[
    #align(center + horizon, text(size: 9pt, weight: "bold", fill: rgb("#0f172a"))[$n = 1.4$])
  ],
)

// 3. Bottom floating reader toolbar dock + separated circular jump button
#place(
  bottom + center,
  dy: 4pt,
  stack(
    dir: ltr,
    spacing: 10pt,
    liquid-glass(
      preset: presets.control,
      width: 174pt,
      height: 30pt,
      radius: 100%,
      inset: 0pt,
      blur: 4,
      ref-thickness: 10.0,
      ref-distance: 0.03,
      dispersion: 9.0,
      tint: rgb(255, 255, 255, 26%),
    )[
      #align(center + horizon)[
        #set text(size: 8.4pt, weight: "semibold", fill: rgb("#0f172a"))
        #grid(columns: (auto, auto, auto, auto), column-gutter: 13pt, [TOC], [Aa], [p. 14 / 42], [Search])
      ]
    ],
    liquid-glass(
      preset: presets.control,
      shape: "circle",
      width: 30pt,
      height: 30pt,
      inset: 0pt,
      blur: 4,
      ref-thickness: 10.0,
      ref-distance: 0.03,
      dispersion: 9.0,
      tint: rgb(255, 255, 255, 26%),
    )[
      #align(center + horizon, text(size: 9.5pt, weight: "bold", fill: rgb("#0f172a"))[↗])
    ],
  ),
)
