#import "@local/liquid-glass:0.1.0": glass-canvas, liquid-glass, presets

#set page(width: 620pt, height: 380pt, margin: 22pt)
#set text(font: ("PingFang SC", "Helvetica Neue", "Libertinus Serif"), fill: rgb("#0f172a"), size: 9.5pt)

#show: glass-canvas(
  background: read("assets/prism-facade.jpg", encoding: none),
  fit: "cover",
  ppi: 144,
)

#let studio-json = json("assets/studio-preset.json")

#align(center, liquid-glass(
  preset: presets.frosted,
  radius: 100%,
  inset: (x: 18pt, y: 7pt),
)[
  #text(size: 11pt, weight: "bold")[内置预设 & `liquid-glass-studio` JSON Preset 直接导入对比]
])

#v(14pt)

#grid(
  columns: (1fr, 1fr),
  gutter: 18pt,
  liquid-glass(width: 100%, height: 126pt, inset: 15pt, preset: presets.clear, radius: 34%)[
    #text(size: 12pt, weight: "bold", fill: rgb("#0f172a"))[`presets.clear`]
    #v(4pt)
    #text(size: 9pt, fill: rgb("#0f172a"))[极低模糊（`blur = 1`）+ 强边缘折射与色散，接近清透光学透镜效果。]
  ],
  liquid-glass(width: 100%, height: 126pt, inset: 15pt, preset: presets.frosted, radius: 34%)[
    #text(size: 12pt, weight: "bold")[`presets.frosted`]
    #v(4pt)
    #text(size: 9pt)[平衡磨砂（`blur = 16`）+ 柔和浅色 tint，最适合承载正文与公式阅读。]
  ],
  liquid-glass(width: 100%, height: 126pt, inset: 15pt, preset: presets.dark-ios27, radius: 34%)[
    #text(size: 12pt, weight: "bold", fill: white)[`presets.dark-ios27`]
    #v(4pt)
    #text(size: 9pt, fill: rgb("#f8fafc"))[强化 iOS 27 轮廓倍角暗边（`dark-edge-factor = 80%`），高反差轮廓立体感强。]
  ],
  liquid-glass(width: 100%, height: 126pt, inset: 15pt, preset: studio-json, radius: 34%)[
    #text(size: 12pt, weight: "bold", fill: white)[`json("studio-preset.json")`]
    #v(4pt)
    #text(size: 9pt, fill: rgb("#f8fafc"))[直接读取 `liquid-glass-studio` 导出的 v1.0.0 JSON 文件（含旧版字段自动迁移）。]
  ],
)
