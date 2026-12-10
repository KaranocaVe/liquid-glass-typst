// Example 03: Controlled 2×2 Optical Material & Preset Specimen Board
// Renders four presets (including a direct `liquid-glass-studio` JSON export) over the
// exact same high-contrast photographic crop inside clean gallery specimen cards.

#import "@local/liquidglass:0.1.0": glass-box, liquid-glass, presets // x-release-please-version

#set document(title: "Liquid Glass — Optical Preset Specimen")
#set page(width: 640pt, height: 442pt, margin: 18pt, fill: rgb("#f5f5f7"))
#set text(font: ("Inter Display", "Inter", "Helvetica Neue", "Libertinus Serif"), fill: rgb("#0f172a"), size: 9pt)

#let backdrop-bytes = read("assets/burano-canal.jpg", encoding: none)
#let studio-json = json("assets/studio-preset.json")

// Clean gallery header
#grid(
  columns: (1fr, auto),
  align: bottom,
  [
    #text(size: 13.5pt, weight: "bold", tracking: -0.02em)[Optical Preset Specimen]
  ],
  [
    #text(
      font: ("JetBrainsMono NF", "Menlo", "DejaVu Sans Mono"),
      size: 7.6pt,
      fill: rgb("#64748b"),
    )[IDENTICAL BACKDROP · 144 PPI · JSON IMPORT]
  ],
)
#v(6pt)
#line(length: 100%, stroke: 0.6pt + rgb("#e2e8f0"))
#v(12pt)

// Specimen card: photographic `glass-box` window on top + crisp Swiss metadata footer below (zero text boxes over photos)
#let specimen(title, params, desc, preset-arg, pill-label, ink: white) = {
  block(
    width: 100%,
    breakable: false,
    fill: white,
    radius: 13pt,
    stroke: 0.6pt + rgb("#e2e8f0"),
    inset: 9pt,
  )[
    #glass-box(
      width: 100%,
      height: 100pt,
      radius: 9pt,
      background: backdrop-bytes,
      fit: "cover",
    )[
      #align(center + horizon, stack(
        dir: ltr,
        spacing: 11pt,
        liquid-glass(
          width: 168pt,
          height: 40pt,
          radius: 100%,
          inset: 0pt,
          preset: preset-arg,
        )[
          #align(center + horizon, text(size: 9.4pt, weight: "semibold", fill: ink)[#pill-label])
        ],
        liquid-glass(
          shape: "circle",
          width: 40pt,
          height: 40pt,
          inset: 0pt,
          preset: preset-arg,
        )[
          #align(center + horizon, text(size: 11.5pt, weight: "bold", fill: ink)[✦])
        ],
      ))
    ]
    #v(7pt)
    #grid(
      columns: (1fr, auto),
      align: horizon,
      text(font: ("JetBrainsMono NF", "Menlo", "DejaVu Sans Mono"), size: 8.4pt, weight: "bold", fill: rgb("#0f172a"))[#title],
      box(fill: rgb("#f1f5f9"), radius: 4pt, inset: (x: 6pt, y: 2.5pt))[
        #text(font: ("JetBrainsMono NF", "Menlo", "DejaVu Sans Mono"), size: 6.9pt, fill: rgb("#475569"))[#params]
      ],
    )
    #v(3pt)
    #text(size: 7.5pt, fill: rgb("#64748b"))[#desc]
  ]
}

#grid(
  columns: (1fr, 1fr),
  column-gutter: 14pt,
  row-gutter: 14pt,
  specimen(
    "presets.clear",
    "blur 1 · disp 10 · tint 0%",
    "Crystal-clear refraction with vivid edge lensing and chromatic fringes.",
    presets.clear,
    "Clear Lens",
  ),
  specimen(
    "presets.control",
    "blur 2 · bevel 12 · rim 22%",
    "Proportionally scaled optics built for compact floating HIG controls.",
    presets.control,
    "Control Pill",
  ),
  specimen(
    "presets.frosted",
    "blur 16 · tint 16%",
    "Balanced optical frost for crisp legibility over high-detail imagery.",
    presets.frosted,
    "Frosted Glass",
  ),
  specimen(
    "studio-preset.json",
    "json() · blur 6 · disp 14",
    "Direct import of an exported liquid-glass-studio JSON preset file.",
    studio-json,
    "Studio JSON",
  ),
)
