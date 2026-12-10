// Example 05 (Tier 3): Zero-WASM Pure-Vector G² Fallback & Typst 0.15 HTML Export
// When no `glass-canvas` or `glass-box` backdrop is declared, `liquid-glass` falls back to
// native Typst `curve` G² continuous-curvature geometry (zero WASM calls). Under `--features html`,
// controls emit native CSS `backdrop-filter` (`html-mode: "css"`) or `html.frame` SVG (`"image"`).

#import "@local/liquidglass:0.1.0": liquid-glass, presets // x-release-please-version

#set document(title: "Liquid Glass — Tier 3 Pure Vector & HTML Export")
#set page(width: 480pt, height: 184pt, margin: 22pt, fill: rgb("#f5f5f7"))
#set text(font: ("Inter Display", "Inter", "Helvetica Neue", "Libertinus Serif"), size: 9.2pt, fill: rgb("#0f172a"))

#let nav-pill = liquid-glass(
  inset: (x: 18pt, y: 8pt),
  preset: presets.frosted,
  radius: 100%,
  tint: rgb(56, 189, 248, 20%),
  html-mode: "css",
)[
  #grid(
    columns: (auto, auto, auto),
    column-gutter: 16pt,
    align: horizon,
    text(weight: "bold")[Overview],
    text(fill: rgb("#475569"))[Optics],
    text(fill: rgb("#475569"))[API],
  )
]

#let action-btn = liquid-glass(
  shape: "circle",
  width: 34pt,
  height: 34pt,
  inset: 0pt,
  preset: presets.dark-ios27,
  radius: 100%,
  tint: rgb(139, 92, 246, 20%),
  html-mode: "image",
)[
  #align(center + horizon, text(size: 12pt, weight: "semibold")[+])
]

#let badge-pill = liquid-glass(
  inset: (x: 14pt, y: 7.5pt),
  preset: presets.dark-ios27,
  radius: 100%,
  tint: rgb(139, 92, 246, 18%),
  html-mode: "image",
)[
  #text(weight: "semibold")[Pure Vector $G^2$ · Zero WASM]
]

#context if target() == "html" {
  html.elem("h3")[Tier 3: Liquid Glass Controls (CSS backdrop-filter + html.frame)]
  html.elem("div", attrs: (style: "display:flex;align-items:center;gap:14px;padding:24px;background:linear-gradient(135deg,#0ea5e9,#8b5cf6);border-radius:16px;"))[
    #nav-pill
    #action-btn
    #badge-pill
  ]
} else {
  align(center)[
    #text(size: 12pt, weight: "bold", tracking: -0.02em)[Tier 3: Pure-Vector $G^2$ Fallback & HTML Export]
    #v(4pt)
    #text(size: 8.4pt, fill: rgb("#64748b"))[
      Automatically renders pure native Typst `curve` geometry with zero WASM when no backdrop is active.
    ]
    #v(20pt)
    #stack(dir: ltr, spacing: 14pt, nav-pill, action-btn, badge-pill)
  ]
}
