// Example 05 (Tier 3): Zero-WASM pure-vector G² fallback (when no backdrop is declared)
// AND Typst 0.15 HTML export support (`--features html`, CSS backdrop-filter & SVG frame modes).
// Styled as compact floating navigation pills & circular control buttons per Apple Liquid Glass HIG.

#import "@local/liquid-glass:0.1.0": liquid-glass, presets

#set page(width: 460pt, height: 180pt, margin: 22pt, fill: rgb("#e2e8f0"))
#set text(font: ("PingFang SC", "Helvetica Neue", "Libertinus Serif"), size: 9.5pt, fill: rgb("#0f172a"))

#let nav-pill = liquid-glass(
  inset: (x: 18pt, y: 8pt),
  preset: presets.frosted,
  radius: 100%,
  tint: rgb(56, 189, 248, 22%),
  html-mode: "css",
)[
  #grid(
    columns: (auto, auto, auto),
    column-gutter: 16pt,
    align: horizon,
    text(weight: "bold")[Overview],
    text(fill: rgb("#334155"))[Optics],
    text(fill: rgb("#334155"))[API],
  )
]

#let action-btn = liquid-glass(
  shape: "circle",
  width: 34pt,
  height: 34pt,
  inset: 0pt,
  preset: presets.dark-ios27,
  radius: 100%,
  tint: rgb(139, 92, 246, 22%),
  html-mode: "image",
)[
  #align(center + horizon, text(size: 12pt, weight: "bold")[+])
]

#let badge-pill = liquid-glass(
  inset: (x: 14pt, y: 7pt),
  preset: presets.dark-ios27,
  radius: 100%,
  tint: rgb(139, 92, 246, 20%),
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
    #text(size: 12pt, weight: "bold")[Tier 3：无背景纯矢量 $G^2$ 控件降级 & HTML 导出]
    #v(4pt)
    #text(size: 8.8pt, fill: rgb("#475569"))[未声明 `glass-canvas` 时自动降级为原生 Typst `curve` 矢量路径；HTML 导出支持 CSS `backdrop-filter` 与 `html.frame`。]
    #v(18pt)
    #stack(dir: ltr, spacing: 14pt, nav-pill, action-btn, badge-pill)
  ]
}
