#import "@local/liquid-glass:0.1.0": glass-box, glass-group, glass-rect, glass-circle, liquid-glass, presets

#set page(width: 600pt, height: 320pt, margin: 18pt, fill: rgb("#0f172a"))
#set text(font: ("PingFang SC", "Helvetica Neue", "Libertinus Serif"), fill: rgb("#f8fafc"), size: 10pt)

#align(center, text(size: 13pt, weight: "bold")[多形状 `smin` 液态融合 + 局部容器 `glass-box`（JPEG 与原生渐变背景）])
#v(10pt)

#grid(
  columns: (1fr, 1fr),
  gutter: 16pt,
  // Left: glass-box with JPEG photo + 3-shape smin fusion
  [
    #glass-box(
      width: 100%,
      height: 226pt,
      radius: 12pt,
      background: read("assets/prism-facade.jpg", encoding: none),
      fit: "cover",
    )[
      #align(center + horizon, glass-group(
        width: 245pt,
        height: 170pt,
        merge-rate: 0.06,
        blur: 8,
        dispersion: 10,
        dark-edge-factor: 65%,
        shapes: (
          glass-circle(x: 78pt, y: 88pt, radius: 52pt)[
            #text(size: 13pt, weight: "bold", fill: white)[$s_"min"$]
          ],
          glass-rect(x: 158pt, y: 84pt, width: 136pt, height: 96pt, radius: 48%)[
            #text(size: 11pt, weight: "bold", fill: white)[Liquid Fusion]
          ],
          glass-circle(x: 196pt, y: 142pt, radius: 24pt)[
            #text(size: 8.5pt, weight: "bold", fill: white)[3×]
          ],
        ),
      ))
    ]
    #v(4pt)
    #align(center, text(size: 8.5pt, fill: rgb("#94a3b8"))[3 形状平滑并集融合（JPEG 背景 + `glass-box` 相对坐标自动对齐）])
  ],
  // Right: glass-box with native Typst gradient.linear backdrop
  [
    #glass-box(
      width: 100%,
      height: 226pt,
      radius: 12pt,
      background: gradient.linear(
        rgb("#0ea5e9"),
        rgb("#6366f1"),
        rgb("#ec4899"),
        rgb("#f59e0b"),
        angle: 35deg,
      ),
    )[
      #align(center + horizon, liquid-glass(
        width: 195pt,
        inset: 16pt,
        preset: presets.dark-ios27,
        radius: 36%,
        blur: 14,
        dispersion: 12,
      )[
        #set text(fill: white)
        #text(size: 12pt, weight: "bold")[Typst 原生渐变背景]
        #v(4pt)
        #text(size: 8.8pt)[直接传入 `gradient.linear(...)`，零外部图片，WASM 自动复现渐变与折射色散。]
      ])
    ]
    #v(4pt)
    #align(center, text(size: 8.5pt, fill: rgb("#94a3b8"))[零外部素材：直接消费 Typst 原生 `gradient.linear`])
  ],
)
