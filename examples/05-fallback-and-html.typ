// Tier 3: Zero-WASM pure-vector G² fallback (when no backdrop is declared)
// AND Typst 0.15 HTML export support (`--features html`, both CSS backdrop-filter & SVG frame modes).

#import "@local/liquid-glass:0.1.0": liquid-glass, presets

#set page(width: 460pt, height: 210pt, margin: 20pt, fill: rgb("#e2e8f0"))
#set text(font: ("PingFang SC", "Helvetica Neue", "Libertinus Serif"), size: 10pt, fill: rgb("#0f172a"))

#let card-a = liquid-glass(
  width: 200pt,
  inset: 14pt,
  preset: presets.frosted,
  radius: 36%,
  tint: rgb(56, 189, 248, 22%),
  html-mode: "css",
)[
  *纯矢量 $G^2$ 连续圆角（零 WASM）*
  #v(4pt)
  未声明 `glass-canvas` 时自动用 Typst 原生 `curve` 渲染；HTML 导出下自动切换为 CSS `backdrop-filter`。
]

#let card-b = liquid-glass(
  width: 200pt,
  inset: 14pt,
  preset: presets.dark-ios27,
  radius: 42%,
  tint: rgb(139, 92, 246, 20%),
  html-mode: "image",
)[
  *精确三次 Bézier 过渡曲线*
  #v(4pt)
  PDF 中 100% 纯矢量路径 + 渐变高光描边，HTML 导出走 `html.frame` 保持跨浏览器完全一致。
]

#context if target() == "html" {
  html.elem("h2")[Tier 3: Liquid Glass HTML Export (CSS backdrop-filter + html.frame)]
  html.elem("div", attrs: (style: "display:flex;gap:16px;padding:24px;background:linear-gradient(135deg,#0ea5e9,#8b5cf6);border-radius:16px;"))[
    #card-a
    #card-b
  ]
} else {
  align(center, text(size: 12pt, weight: "bold")[Tier 3：无背景纯矢量 $G^2$ 降级模式 & HTML 导出模式])
  v(12pt)
  grid(columns: (1fr, 1fr), gutter: 16pt, card-a, card-b)
}
