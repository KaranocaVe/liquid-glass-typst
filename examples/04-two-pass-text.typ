// Tier 2: Pure-official-Typst 2-Pass mode for refracting ARBITRARY Typst content (text, math, tables)!
//
// Pass 1 (capture real page backdrop with glass hidden, preserving exact layout):
//   typst compile --input lg-pass=bg examples/04-two-pass-text.typ examples/.lg-bg/page-{p}.png --ppi 144
// Pass 2 (composite refracted glass over the real captured page + sharp vector foreground):
//   typst compile --input lg-bg=".lg-bg/page-{p}.png" examples/04-two-pass-text.typ examples/04-two-pass-text.pdf

#import "@local/liquid-glass:0.1.0": glass-canvas, liquid-glass, presets

#set page(width: 440pt, height: 340pt, margin: 24pt, fill: rgb("#fafaf9"))
#set text(font: ("PingFang SC", "Helvetica Neue", "Libertinus Serif"), size: 10pt, fill: rgb("#1c1917"))

// Pass lexical `read` closure so the package can load Pass-1 PNGs relative to this document!
#show: glass-canvas(
  ppi: 144,
  loader: path => read(path, encoding: none),
)

// Rich native Typst background content: heading, dense typography, math, colored table!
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

#v(4pt)
Even complex Typst paragraphs, mathematical formulas, and styled tables behind the floating lens below are refracted and dispersed directly inside the compiled PDF.

// Floating Liquid Glass lens placed directly OVER the native Typst text & table!
#place(
  top + left,
  dx: 78pt,
  dy: 96pt,
  liquid-glass(
    width: 240pt,
    height: 112pt,
    inset: 14pt,
    preset: presets.clear,
    radius: 40%,
    blur: 4,
    dispersion: 11,
    tint: rgb(255, 255, 255, 10%),
    dark-edge-factor: 65%,
  )[
    #align(center + horizon)[
      #text(size: 13pt, weight: "bold", fill: rgb("#0f172a"))[2-Pass Real Page Refraction]
      #v(3pt)
      #text(size: 8.8pt, fill: rgb("#334155"))[底层正文、公式与表格均被真实折射与色散]
    ]
  ],
)
