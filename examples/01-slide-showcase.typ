#import "@local/liquid-glass:0.1.0": glass-canvas, liquid-glass, presets

#set page(width: 640pt, height: 360pt, margin: 0pt)
#set text(font: ("PingFang SC", "Helvetica Neue", "Libertinus Serif"), fill: rgb("#0f172a"))

// Tier 1: Page-level WebP backdrop decoded ONCE via plugin.transition
#show: glass-canvas(
  background: read("assets/aurora-waves.webp", encoding: none),
  fit: "cover",
  ppi: 144,
)

// Top centered auto-sized pill
#place(top + center, dy: 20pt, liquid-glass(
  preset: presets.frosted,
  radius: 100%,
  inset: (x: 20pt, y: 8pt),
  blur: 12,
)[
  #text(size: 10pt, weight: "semibold")[Liquid Glass × Typst 0.15  ·  Pure WASM + PDF Vector Foreground]
])

// Left hero glass card
#place(top + left, dx: 32pt, dy: 76pt, liquid-glass(
  width: 356pt,
  height: 250pt,
  inset: 18pt,
  preset: presets.frosted,
  radius: 28%,
  dispersion: 8,
  dark-edge-factor: 58%,
)[
  #text(size: 20pt, weight: "bold")[液态玻璃排版引擎]
  #v(2pt)
  #text(size: 9.8pt, fill: rgb("#1e293b"))[单遍 `typst compile` 生成高兼容 PDF，所有文字与数学公式保持无限缩放矢量：]
  #v(8pt)
  $ theta_t = arcsin(1/n sin theta_i), quad "edgeFactor" = -tan(theta_t - theta_i) $
  #v(6pt)
  #set text(size: 9.2pt, fill: rgb("#1e293b"))
  - *精确 $G^2$ 连续圆角*：三次 Bézier 过渡曲线 + PDF 矢量裁切框
  - *CIE LCH 感知高光*：折射边缘彩虹色散与 iOS 27 轮廓暗边
  - *零依赖闭包运行*：支持 PNG / JPEG / WebP 与 `plugin.transition` 快照复用
])

// Right top card
#place(top + left, dx: 410pt, dy: 76pt, liquid-glass(
  width: 198pt,
  height: 114pt,
  inset: 14pt,
  preset: presets.dark-ios27,
  radius: 42%,
  blur: 10,
)[
  #text(size: 8.5pt, weight: "semibold", fill: rgb("#334155"))[边缘锐度策略]
  #v(-2pt)
  #text(size: 19pt, weight: "bold")[PDF 矢量裁切]
  #v(-1pt)
  #par(leading: 0.5em, text(size: 8.4pt, fill: rgb("#1e293b"))[
    144 PPI 光学光栅 + 矢量 $G^2$ 路径 \ 兼顾速度与印刷级边缘清晰度
  ])
])

// Right bottom card
#place(top + left, dx: 410pt, dy: 212pt, liquid-glass(
  width: 198pt,
  height: 114pt,
  inset: 14pt,
  preset: presets.subtle,
  radius: 42%,
  blur: 22,
)[
  #text(size: 8.5pt, weight: "semibold", fill: rgb("#334155"))[发行合规标准]
  #v(-2pt)
  #text(size: 18pt, weight: "bold")[PDF/A & UA-1]
  #v(-1pt)
  #par(leading: 0.5em, text(size: 8.4pt, fill: rgb("#1e293b"))[
    外缘渐隐透明投影无缝融入背景 \ 文字、公式、链接 100% 矢量保留
  ])
])
