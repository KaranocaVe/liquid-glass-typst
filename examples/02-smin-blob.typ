// Example 02: Gallery Diptych — Polynomial `smin` Smooth-Union Morphing Controls (`#glass-group`)
// Showcases two distinct Liquid Glass material regimes inside scoped `glass-box` frames:
// - Left: Crystal-clear `smin` tab bar seamlessly fused with a circular `+` FAB over colorful Burano facades.
// - Right: Soft frosted `smin` media button fused with an info capsule over backlit apple blossoms.

#import "@local/liquidglass:0.1.0": glass-box, glass-group, glass-rect, glass-circle, liquid-glass, presets // x-release-please-version

#set document(title: "Liquid Glass — Polynomial smin Morphing Controls")
#set page(width: 640pt, height: 332pt, margin: (x: 18pt, top: 18pt, bottom: 16pt), fill: rgb("#0b0f17"))
#set text(font: ("Inter Display", "Inter", "Helvetica Neue", "Libertinus Serif"), fill: rgb("#f8fafc"), size: 9pt)

#grid(
  columns: (1fr, 1fr),
  gutter: 16pt,
  // --- LEFT: Crystal-Clear `smin` Morphing Tab Bar + FAB over Burano Canal ---
  [
    #glass-box(
      width: 100%,
      height: 256pt,
      radius: 15pt,
      background: read("assets/burano-canal.jpg", encoding: none),
      fit: "cover",
    )[
      // Bare editorial kicker directly on bright sky
      #place(top + left, dx: 16pt, dy: 14pt)[
        #text(size: 7.4pt, weight: "semibold", tracking: 0.14em, fill: rgb("#1e293b"))[BURANO · VENICE]
      ]
      // Top-right crisp counter pill
      #place(top + right, dx: -14pt, dy: 12pt, liquid-glass(
        preset: presets.control,
        radius: 100%,
        inset: (x: 10pt, y: 4.5pt),
        blur: 1,
        dispersion: 10,
        tint: rgb(255, 255, 255, 10%),
      )[
        #text(size: 7.8pt, weight: "semibold", fill: rgb("#0f172a"))[1 / 8]
      ])
      // Bottom morphing tab bar smoothly fused into circular `+` FAB via polynomial `smin`
      #place(bottom + center, dy: -22pt, glass-group(
        width: 248pt,
        height: 48pt,
        merge-rate: 0.038,
        blur: 2,
        ref-thickness: 18.0,
        ref-distance: 0.050,
        ref-factor: 1.46,
        dispersion: 12.0,
        tint: rgb(15, 23, 42, 18%),
        glare-angle: -30deg,
        glare-factor: 95%,
        dark-edge-factor: 58%,
        shadow-expand: 18.0,
        shadow-factor: 18%,
        shadow-offset: (0pt, 6pt),
        shapes: (
          glass-rect(x: 92pt, y: 24pt, width: 174pt, height: 38pt, radius: 100%, inset: 0pt)[
            #set text(size: 8.6pt, weight: "semibold", fill: white)
            #grid(columns: (auto, auto, auto), column-gutter: 15pt, [Photos], [Albums], [Map])
          ],
          glass-circle(x: 208pt, y: 24pt, radius: 19pt, inset: 0pt)[
            #text(size: 13pt, weight: "medium", fill: white)[+]
          ],
        ),
      ))
    ]
    #v(9pt)
    #grid(
      columns: (1fr, auto),
      align: horizon,
      text(size: 9pt, weight: "semibold", fill: rgb("#f1f5f9"))[Clear `smin` Toolbar + FAB],
      text(font: ("JetBrainsMono NF", "Menlo", "DejaVu Sans Mono"), size: 7.4pt, fill: rgb("#94a3b8"))[blur 2 · merge 0.038 · disp 12],
    )
  ],
  // --- RIGHT: Frosted Botanical `smin` Media Control Fusion over Apple Blossoms ---
  [
    #glass-box(
      width: 100%,
      height: 256pt,
      radius: 15pt,
      background: read("assets/apple-blossoms.jpg", encoding: none),
      fit: "cover",
    )[
      // Bare minimal editorial kicker directly over soft bokeh
      #place(top + left, dx: 16pt, dy: 14pt)[
        #text(size: 7.4pt, weight: "semibold", tracking: 0.14em, fill: rgb(255, 255, 255, 92%))[SPRING MACRO · PD]
      ]
      // Top-right crisp camera metadata pill
      #place(top + right, dx: -14pt, dy: 12pt, liquid-glass(
        preset: presets.control,
        radius: 100%,
        inset: (x: 10pt, y: 4.5pt),
        blur: 6,
        dispersion: 8,
        tint: rgb(15, 23, 42, 18%),
      )[
        #text(size: 7.8pt, weight: "semibold", fill: white)[f/1.8]
      ])
      // Mirrored morphing media pill: circular play button fused with status capsule via `smin`
      #place(bottom + center, dy: -22pt, glass-group(
        width: 248pt,
        height: 48pt,
        merge-rate: 0.040,
        blur: 10,
        ref-thickness: 18.0,
        ref-distance: 0.048,
        ref-factor: 1.42,
        dispersion: 9.0,
        tint: rgb(255, 255, 255, 14%),
        glare-angle: -35deg,
        glare-factor: 90%,
        dark-edge-factor: 42%,
        shadow-expand: 18.0,
        shadow-factor: 18%,
        shadow-offset: (0pt, 6pt),
        shapes: (
          glass-circle(x: 40pt, y: 24pt, radius: 19pt, inset: 0pt)[
            #text(size: 10.5pt, weight: "bold", fill: white)[▶]
          ],
          glass-rect(x: 156pt, y: 24pt, width: 174pt, height: 38pt, radius: 100%, inset: 0pt)[
            #set text(size: 8.5pt, weight: "semibold", fill: white)
            #grid(columns: (auto, auto, auto), column-gutter: 11pt, [Blossom], text(fill: rgb(255, 255, 255, 78%))[·], [01:24])
          ],
        ),
      ))
    ]
    #v(9pt)
    #grid(
      columns: (1fr, auto),
      align: horizon,
      text(size: 9pt, weight: "semibold", fill: rgb("#f1f5f9"))[Frosted `smin` Media Capsule],
      text(font: ("JetBrainsMono NF", "Menlo", "DejaVu Sans Mono"), size: 7.4pt, fill: rgb("#94a3b8"))[blur 10 · merge 0.040 · tint 14%],
    )
  ],
)
