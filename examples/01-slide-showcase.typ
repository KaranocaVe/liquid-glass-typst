// Example 01: Editorial Presentation Slide following Apple Liquid Glass HIG:
// - Content Layer: full-bleed wallpaper + bare crisp vector typography & math directly on the canvas.
// - Functional Layer (Liquid Glass): compact floating navigation bar, circular controls,
//   callout chips, and bottom slide dock hovering *above* the content layer.

#import "@local/liquid-glass:0.1.0": glass-canvas, liquid-glass, glass-group, glass-rect, glass-circle, presets

#set page(width: 640pt, height: 360pt, margin: 0pt)
#set text(font: ("PingFang SC", "Helvetica Neue", "Libertinus Serif"), fill: rgb("#0f172a"))

// Tier 1: Page-level WebP backdrop decoded ONCE via plugin.transition
#show: glass-canvas(
  background: read("assets/aurora-waves.webp", encoding: none),
  fit: "cover",
  ppi: 144,
)

// --- CONTENT LAYER (direct typography & math on canvas, NEVER wrapped in big glass boxes) ---
#place(top + left, dx: 44pt, dy: 82pt, block(width: 440pt)[
  #text(size: 9pt, weight: "semibold", tracking: 0.12em, fill: rgb("#1e293b"))[OPTICAL MATERIALS · TYPST 0.15]
  #v(4pt)
  #text(size: 32pt, weight: "bold", fill: rgb("#0f172a"))[Liquid Glass Optics]
  #v(4pt)
  #text(size: 12pt, fill: rgb("#1e293b"))[
    折射、色散与 $G^2$ 连续曲率，悬浮于内容层之上的轻盈功能层。
  ]
  #v(14pt)
  #text(size: 13pt, fill: rgb("#0f172a"))[
    $ n_1 sin theta_i = n_2 sin theta_t, quad Delta x prop -nabla d(x, y) dot tan(theta_t - theta_i) $
  ]
])

// --- FUNCTIONAL LAYER: Floating Top Segmented Navigation Pill + Circular Action Button ---
#place(top + left, dx: 44pt, dy: 24pt, liquid-glass(
  radius: 100%,
  inset: (x: 16pt, y: 7pt),
  blur: 4,
  tint: rgb(255, 255, 255, 14%),
)[
  #set text(size: 8.8pt, fill: rgb("#0f172a"))
  #grid(
    columns: (auto, auto, auto, auto),
    column-gutter: 14pt,
    align: horizon,
    text(weight: "bold")[Optics],
    text(fill: rgb("#334155"))[Geometry],
    text(fill: rgb("#334155"))[Fusion],
    text(fill: rgb("#334155"))[PDF/UA],
  )
])

#place(top + right, dx: -44pt, dy: 24pt, liquid-glass(
  shape: "circle",
  width: 28pt,
  height: 28pt,
  inset: 0pt,
  blur: 3,
  tint: rgb(255, 255, 255, 14%),
)[
  #align(center + horizon, text(size: 11pt, weight: "bold", fill: rgb("#0f172a"))[↗])
])

// --- FUNCTIONAL LAYER: Compact Parameter Indicator Chips (short tokens, never paragraphs) ---
#place(bottom + left, dx: 44pt, dy: -76pt, stack(
  dir: ltr,
  spacing: 10pt,
  liquid-glass(radius: 100%, inset: (x: 13pt, y: 6pt), blur: 2, dispersion: 9)[
    #text(size: 8.6pt, weight: "semibold", fill: white)[$n = 1.40$]
  ],
  liquid-glass(radius: 100%, inset: (x: 13pt, y: 6pt), blur: 2, dispersion: 9)[
    #text(size: 8.6pt, weight: "semibold", fill: white)[$G^2$ Curvature]
  ],
  liquid-glass(radius: 100%, inset: (x: 13pt, y: 6pt), blur: 2, dispersion: 9)[
    #text(size: 8.6pt, weight: "semibold", fill: white)[CIE LCH Glare]
  ],
))

// --- FUNCTIONAL LAYER: Floating Bottom Toolbar Dock (fused pill + circular button via smin) ---
#place(bottom + center, dy: -16pt, glass-group(
  width: 256pt,
  height: 40pt,
  merge-rate: 0.032,
  blur: 4,
  dispersion: 8,
  tint: rgb(255, 255, 255, 10%),
  dark-edge-factor: 65%,
  shapes: (
    glass-rect(x: 102pt, y: 20pt, width: 184pt, height: 34pt, radius: 100%, inset: 0pt)[
      #set text(size: 8.8pt, weight: "semibold", fill: white)
      #grid(
        columns: (auto, auto, auto),
        column-gutter: 16pt,
        align: horizon,
        [◀],
        [03 / 12 · Refraction],
        [▶],
      )
    ],
    glass-circle(x: 224pt, y: 20pt, radius: 17pt, inset: 0pt)[
      #text(size: 11pt, weight: "bold", fill: white)[+]
    ],
  ),
))
