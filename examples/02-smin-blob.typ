// Example 02: Floating Liquid Glass Controls & smin Morphing Toolbars inside `glass-box`
// Demonstrates Apple's signature morphing toolbar + FAB fusion over JPEG photography (left)
// and floating media/playback controls over a zero-asset Typst native linear gradient (right).

#import "@local/liquid-glass:0.1.0": glass-box, glass-group, glass-rect, glass-circle, liquid-glass, presets

#set page(width: 600pt, height: 310pt, margin: 18pt, fill: rgb("#0f172a"))
#set text(font: ("PingFang SC", "Helvetica Neue", "Libertinus Serif"), fill: rgb("#f8fafc"), size: 10pt)

#align(center, text(size: 12.5pt, weight: "bold")[悬浮功能层：`smin` 工具栏融合与原生渐变控件（`glass-box`）])
#v(10pt)

#grid(
  columns: (1fr, 1fr),
  gutter: 16pt,
  // Left: Morphing Tab Bar + Floating Action Button over JPEG photography
  [
    #glass-box(
      width: 100%,
      height: 222pt,
      radius: 14pt,
      background: read("assets/prism-facade.jpg", encoding: none),
      fit: "cover",
    )[
      // Content layer title directly on photo (top-left, crisp bare text)
      #place(top + left, dx: 16pt, dy: 14pt)[
        #text(size: 8pt, weight: "semibold", tracking: 0.1em, fill: rgb("#0f172a"))[GALLERY]
        #v(-3pt)
        #text(size: 16pt, weight: "bold", fill: rgb("#0f172a"))[Prism Facade]
      ]
      // Top-right compact floating counter pill
      #place(top + right, dx: -14pt, dy: 14pt, liquid-glass(
        radius: 100%,
        inset: (x: 11pt, y: 5pt),
        blur: 1,
        dispersion: 9,
      )[
        #text(size: 8.2pt, weight: "semibold", fill: rgb("#0f172a"))[1 / 8]
      ])
      // Bottom floating morphing tab bar fused with circular action button via smin
      #place(bottom + center, dy: -16pt, glass-group(
        width: 236pt,
        height: 44pt,
        merge-rate: 0.036,
        blur: 2,
        dispersion: 10,
        dark-edge-factor: 65%,
        shapes: (
          glass-rect(x: 92pt, y: 22pt, width: 168pt, height: 36pt, radius: 100%, inset: 0pt)[
            #set text(size: 8.6pt, weight: "semibold", fill: white)
            #grid(columns: (auto, auto, auto), column-gutter: 14pt, [Photos], [Albums], [Map])
          ],
          glass-circle(x: 204pt, y: 22pt, radius: 18pt, inset: 0pt)[
            #text(size: 12pt, weight: "bold", fill: white)[+]
          ],
        ),
      ))
    ]
    #v(5pt)
    #align(center, text(size: 8.4pt, fill: rgb("#94a3b8"))[底部悬浮导航胶囊 + `smin` 融合操作按钮（清透 `blur = 2`）])
  ],
  // Right: Floating media playback controls + volume pill over Typst native linear gradient
  [
    #glass-box(
      width: 100%,
      height: 222pt,
      radius: 14pt,
      background: gradient.linear(
        rgb("#0284c7"),
        rgb("#6366f1"),
        rgb("#ec4899"),
        rgb("#f59e0b"),
        angle: 35deg,
      ),
    )[
      // Content layer: album/track typography bare on gradient
      #place(top + left, dx: 18pt, dy: 18pt)[
        #text(size: 8pt, weight: "semibold", tracking: 0.1em, fill: rgb(255, 255, 255, 82%))[NOW PLAYING]
        #v(-2pt)
        #text(size: 17pt, weight: "bold", fill: white)[Refraction Suite]
        #v(-2pt)
        #text(size: 9pt, fill: rgb(255, 255, 255, 85%))[Typst Native Gradient · Zero External Assets]
      ]
      // Floating compact playback control cluster (separated crisp vector-clipped controls)
      #place(bottom + center, dy: -22pt, stack(
        dir: ltr,
        spacing: 12pt,
        liquid-glass(
          preset: presets.control,
          shape: "circle",
          width: 36pt,
          height: 36pt,
          inset: 0pt,
          blur: 3,
          dispersion: 10,
          tint: rgb(255, 255, 255, 16%),
        )[
          #align(center + horizon, text(size: 9.5pt, weight: "bold", fill: white)[◀◀])
        ],
        liquid-glass(
          preset: presets.control,
          width: 82pt,
          height: 36pt,
          radius: 100%,
          inset: 0pt,
          blur: 3,
          dispersion: 10,
          tint: rgb(255, 255, 255, 18%),
        )[
          #align(center + horizon, text(size: 10.5pt, weight: "bold", fill: white)[▶  Play])
        ],
        liquid-glass(
          preset: presets.control,
          shape: "circle",
          width: 36pt,
          height: 36pt,
          inset: 0pt,
          blur: 3,
          dispersion: 10,
          tint: rgb(255, 255, 255, 16%),
        )[
          #align(center + horizon, text(size: 9.5pt, weight: "bold", fill: white)[▶▶])
        ],
      ))
    ]
    #v(5pt)
    #align(center, text(size: 8.4pt, fill: rgb("#94a3b8"))[零图片素材：Typst 原生 `gradient.linear` 上的悬浮媒体控制条])
  ],
)
