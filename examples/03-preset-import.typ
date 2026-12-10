// Example 03: Optical Material & Preset Specimen (Compact Controls & Lenses)
// Displays each preset as compact Apple-style floating pills & circular buttons over
// a vivid photographic backdrop, with high-contrast metadata labels outside the glass.

#import "@local/liquid-glass:0.1.0": glass-canvas, liquid-glass, presets

#set page(width: 620pt, height: 350pt, margin: 22pt)
#set text(font: ("PingFang SC", "Helvetica Neue", "Libertinus Serif"), fill: white, size: 9.5pt)

#show: glass-canvas(
  background: read("assets/prism-facade.jpg", encoding: none),
  fit: "cover",
  ppi: 144,
)

#let studio-json = json("assets/studio-preset.json")

// Top floating title pill (compact chrome, no paragraph text)
#align(center, liquid-glass(
  radius: 100%,
  inset: (x: 18pt, y: 7pt),
  blur: 3,
  tint: rgb(255, 255, 255, 16%),
)[
  #text(size: 10.5pt, weight: "bold", fill: rgb("#0f172a"))[Presets & `liquid-glass-studio` JSON Specimen]
])

#v(24pt)

// Compact optical swatch: floating capsule pill + circular button + high-contrast caption pill (non-glass)
#let swatch(label, meta, desc, preset-arg) = {
  block(width: 100%)[
    #stack(
      dir: ltr,
      spacing: 12pt,
      liquid-glass(
        width: 196pt,
        height: 44pt,
        inset: (x: 16pt, y: 0pt),
        preset: preset-arg,
        radius: 100%,
      )[
        #align(horizon)[
          #grid(
            columns: (1fr, auto),
            align: horizon,
            text(size: 10.5pt, weight: "bold", fill: white)[#label],
            text(size: 8.2pt, fill: rgb(255, 255, 255, 92%))[#meta],
          )
        ]
      ],
      liquid-glass(
        shape: "circle",
        width: 44pt,
        height: 44pt,
        inset: 0pt,
        preset: preset-arg,
      )[
        #align(center + horizon, text(size: 12pt, weight: "bold", fill: white)[✦])
      ],
    )
    #v(7pt)
    #box(fill: rgb(15, 23, 42, 72%), inset: (x: 8pt, y: 3.5pt), radius: 5pt)[
      #text(size: 8.2pt, fill: rgb("#f8fafc"))[#desc]
    ]
  ]
}

#grid(
  columns: (1fr, 1fr),
  column-gutter: 24pt,
  row-gutter: 26pt,
  swatch("default / clear", "blur 1 · disp 10", [清透水滴：默认 `blur = 1`，强边缘折射与彩虹色散], presets.clear),
  swatch("presets.frosted", "blur 16 · tint 16%", [平衡磨砂：强反差背景上的悬浮导航条与控件], presets.frosted),
  swatch("presets.dark-ios27", "dark-edge 80%", [iOS 27 强轮廓暗边：高亮底色下保持清晰几何边界], presets.dark-ios27),
  swatch("studio-preset.json", "JSON v1 import", [直接消费 `liquid-glass-studio` 导出的 JSON 参数], studio-json),
)
