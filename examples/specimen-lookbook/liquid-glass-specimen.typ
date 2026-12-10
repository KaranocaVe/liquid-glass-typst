// =============================================================================
// Liquid Glass for Typst — Multi-Scene Specimen Lookbook (6 Exhibition Plates)
//
// Demonstrates the true physical & editorial domain of `@local/liquidglass:0.1.0`: // x-release-please-version
//   Plate 01 — Architectural Fine-Art Monograph Cover (Daylight Photography)
//   Plate 02 — Silicon Processor Die Shot Brief (Macro Microscopy + Optical Loupe)
//   Plate 03 — Cartographic Topographic Relief Atlas (Apple Maps Floating Chrome)
//   Plate 04 — 2D Vortex Turbulence Scientific Report (Continuous Field + Loupe)
//   Plate 05 — Editorial Magazine Spread (Pure Paper Copy + Scoped #glass-box)
//   Plate 06 — Kinetic Exhibition Poster (100% Vector + #glass-group Metaball)
//
// Build (2-Pass, 162 PPI = 2160×1215 Retina):
//   ./build.sh
// =============================================================================

#import "@local/liquidglass:0.1.0": glass-canvas, glass-box, liquid-glass, glass-group, glass-rect, glass-circle // x-release-please-version

#let W = 960pt
#let H = 540pt

#let font-sans = ("SF Pro Display", "PingFang SC", "Helvetica Neue")
#let font-mono = ("JetBrainsMono NF", "Menlo")

#set document(
  title: "Liquid Glass for Typst — Specimen Lookbook",
  author: "liquid-glass-typst",
)
#set page(width: W, height: H, margin: 0pt, fill: rgb("0B0F17"))
#set text(font: font-sans, size: 14pt, fill: white)
#set par(leading: 0.55em, spacing: 0pt, justify: false)

#show: glass-canvas(ppi: 162, loader: p => read(p, encoding: none))

// ─── Reusable Calibrated Glass Helpers ───────────────────────────────────────
#let pill-light(
  inset: (x: 16pt, y: 9pt),
  blur: 4,
  ref-thickness: 12.0,
  ref-distance: 0.044,
  dispersion: 9.0,
  tint: rgb(255, 255, 255, 22%),
  dark-edge-factor: 24%,
  shadow-factor: 14%,
  body,
) = liquid-glass(
  inset: inset,
  radius: 100%,
  blur: blur,
  ref-thickness: ref-thickness,
  ref-distance: ref-distance,
  ref-factor: 1.44,
  dispersion: dispersion,
  tint: tint,
  fresnel-range: 22.0,
  fresnel-factor: 30%,
  glare-angle: -38deg,
  glare-range: 22.0,
  glare-factor: 90%,
  dark-edge-width: 0.65,
  dark-edge-factor: dark-edge-factor,
  dark-edge-range: 46%,
  dark-edge-fade: 72%,
  shadow-expand: 10.0,
  shadow-factor: shadow-factor,
  shadow-offset: (0pt, 4pt),
  body,
)

#let pill-dark(
  inset: (x: 16pt, y: 9pt),
  blur: 4,
  ref-thickness: 12.0,
  ref-distance: 0.044,
  dispersion: 9.5,
  tint: rgb(12, 20, 34, 24%),
  dark-edge-factor: 24%,
  shadow-factor: 28%,
  body,
) = liquid-glass(
  inset: inset,
  radius: 100%,
  blur: blur,
  ref-thickness: ref-thickness,
  ref-distance: ref-distance,
  ref-factor: 1.45,
  dispersion: dispersion,
  tint: tint,
  fresnel-range: 22.0,
  fresnel-factor: 36%,
  glare-angle: -38deg,
  glare-range: 22.0,
  glare-factor: 92%,
  dark-edge-width: 0.65,
  dark-edge-factor: dark-edge-factor,
  dark-edge-range: 46%,
  dark-edge-fade: 72%,
  shadow-expand: 11.0,
  shadow-factor: shadow-factor,
  shadow-offset: (0pt, 4.5pt),
  body,
)

#let circle-btn(
  size: 40pt,
  dark: false,
  blur: 3,
  tint: auto,
  body,
) = liquid-glass(
  width: size,
  height: size,
  inset: 0pt,
  shape: "circle",
  radius: 100%,
  blur: blur,
  ref-thickness: 12.0,
  ref-distance: 0.046,
  ref-factor: 1.46,
  dispersion: 9.5,
  tint: if tint != auto { tint } else if dark { rgb(14, 22, 36, 20%) } else { rgb(255, 255, 255, 24%) },
  fresnel-range: 22.0,
  fresnel-factor: if dark { 38% } else { 30% },
  glare-angle: -40deg,
  glare-range: 22.0,
  glare-factor: 92%,
  dark-edge-width: 0.65,
  dark-edge-factor: if dark { 22% } else { 24% },
  dark-edge-range: 46%,
  dark-edge-fade: 72%,
  shadow-expand: 10.0,
  shadow-factor: if dark { 26% } else { 15% },
  shadow-offset: (0pt, 4pt),
  align(center + horizon, body),
)

#let optical-loupe(
  cx, cy, d,
  dark: false,
  tint: auto,
  body,
) = place(
  top + left,
  dx: cx - d * 0.5,
  dy: cy - d * 0.5,
  liquid-glass(
    width: d,
    height: d,
    inset: 0pt,
    shape: "circle",
    radius: 100%,
    blur: 0,
    ref-thickness: 20.0,
    ref-distance: 0.052,
    ref-factor: 1.50,
    dispersion: 10.5,
    tint: if tint != auto { tint } else if dark { rgb(180, 220, 255, 4%) } else { rgb(255, 255, 255, 5%) },
    fresnel-range: 28.0,
    fresnel-factor: if dark { 42% } else { 34% },
    glare-angle: -42deg,
    glare-range: 28.0,
    glare-factor: 96%,
    dark-edge-width: 0.72,
    dark-edge-factor: if dark { 24% } else { 30% },
    dark-edge-range: 48%,
    dark-edge-fade: 70%,
    shadow-expand: 12.0,
    shadow-factor: if dark { 32% } else { 18% },
    shadow-offset: (0pt, 5pt),
    align(center + horizon, body),
  ),
)

// =============================================================================
// PLATE 01 — Architectural Fine-Art Monograph Cover (Daylight Photography)
// =============================================================================
#page(width: W, height: H, margin: 0pt)[
  // Full-bleed golden-hour architectural photograph
  #place(top + left, pdf.artifact(image("assets/scene1_architecture.jpg", width: W, height: H, fit: "cover")))

  // Subtle top-left editorial scrim (barely perceptible, ensures effortless title legibility)
  #place(top + left, rect(
    width: 440pt, height: 270pt, stroke: none,
    fill: gradient.radial(rgb(14, 30, 56, 26%), rgb(14, 30, 56, 0%), center: (0%, 0%), radius: 100%),
  ))

  // Top-left floating Issue Capsule (refraction over golden-hour cerulean sky)
  #place(top + left, dx: 44pt, dy: 34pt, pill-dark(
    inset: (x: 15pt, y: 8pt),
    blur: 3,
    tint: rgb(255, 255, 255, 10%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #box(baseline: 0.6pt, circle(radius: 3pt, fill: rgb("F5C469")))
    #h(7pt)
    #text(fill: white, size: 10.5pt, weight: "semibold", font: font-mono, tracking: 1.0pt)[MONOGRAPH 04  ·  ARCHITECTURAL OPTICS]
  ])

  // Bare Giant Swiss Editorial Title directly on open cerulean sky (ZERO glass box behind title!)
  #place(top + left, dx: 44pt, dy: 88pt, block(width: 340pt)[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: white, size: 60pt, weight: "bold", tracking: -2.2pt)[LIGHT]
    #v(4pt)
    #text(fill: white, size: 60pt, weight: "bold", tracking: -2.2pt)[& MASS]
    #v(16pt)
    #text(fill: rgb(255, 255, 255, 86%), size: 13.5pt, weight: "medium")[Cantilevered Travertine Pavilion · Alpine Basin]
    #v(5pt)
    #text(fill: rgb(255, 255, 255, 62%), size: 10.5pt, font: font-mono, tracking: 0.8pt)[MONOLITH PRESS  ·  ZÜRICH / MILAN]
  ])

  // Bottom Floating Exhibition Plate Dock over rippling turquoise-gold lake water!
  #place(bottom + left, dx: 44pt, dy: -36pt, pill-dark(
    inset: (x: 20pt, y: 11pt),
    blur: 3,
    ref-thickness: 14.0,
    ref-distance: 0.048,
    dispersion: 10.0,
    tint: rgb(12, 24, 32, 18%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("F5C469"), size: 11pt, weight: "bold", font: font-mono)[PLATE 01 / 06]
    #h(12pt)
    #text(fill: rgb(255, 255, 255, 32%), size: 11pt)[|]
    #h(12pt)
    #text(fill: white, size: 11.5pt, weight: "medium")[45°59'N  9°15'E  ·  Golden Hour Lake Study]
    #h(12pt)
    #text(fill: rgb(255, 255, 255, 32%), size: 11pt)[|]
    #h(12pt)
    #text(fill: rgb("CFE7F5"), size: 10.5pt, font: font-mono)[f/4.0 · 1/320s · ISO 100]
  ])

  // Separate Floating Circular Glass Arrow Button over sunlit water & stones!
  #place(bottom + right, dx: -44pt, dy: -36pt, circle-btn(
    size: 44pt,
    dark: true,
    blur: 2,
    tint: rgb(16, 28, 34, 14%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: white, size: 18pt, weight: "medium")[→]
  ])
]

// =============================================================================
// PLATE 02 — Silicon Architecture Brief (Die Shot Macro + Optical Loupe)
// =============================================================================
#page(width: W, height: H, margin: 0pt)[
  // Full-bleed polarized dark-field silicon die macro photograph
  #place(top + left, pdf.artifact(image("assets/scene2_silicon_die.jpg", width: W, height: H, fit: "cover")))

  // Bare Editorial Architecture Header in the dark quiet upper-left silicon margin
  #place(top + left, dx: 42pt, dy: 38pt, block(width: 318pt)[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("7CC4FF"), size: 10pt, weight: "bold", font: font-mono, tracking: 1.5pt)[SILICON ARCHITECTURE BRIEF · 3 NM GAA]
    #v(12pt)
    #text(fill: white, size: 46pt, weight: "bold", tracking: -1.8pt)[UNIFIED]
    #v(2pt)
    #text(fill: white, size: 46pt, weight: "bold", tracking: -1.8pt)[FABRIC]
    #v(14pt)
    #set par(leading: 0.55em)
    #text(fill: rgb("BCC8D8"), size: 12.5pt)[Symmetric SRAM cache arrays & 512-bit coherent interconnect under polarized dark-field microscopy.]
  ])

  // Subtle vector optical target reticle & leader line on Layer 0 (before loupe!)
  #let lcx = 626pt
  #let lcy = 186pt
  #place(top + left, dx: lcx + 66pt, dy: lcy - 44pt, line(
    start: (0pt, 0pt), end: (48pt, -34pt),
    stroke: (paint: rgb(124, 196, 255, 78%), thickness: 1.2pt),
  ))
  #place(top + left, dx: lcx + 114pt, dy: lcy - 78pt, line(
    start: (0pt, 0pt), end: (24pt, 0pt),
    stroke: (paint: rgb(124, 196, 255, 78%), thickness: 1.2pt),
  ))

  // TRUE OPTICAL DIE-INSPECTION LOUPE (blur: 0, strong refraction over dense gold/blue SRAM grid!)
  #optical-loupe(lcx, lcy, 134pt, dark: true, tint: rgb(140, 200, 255, 4%))[
    // Whisper-thin technical crosshair inside the flat center of the crystal lens
    #box(width: 24pt, height: 24pt)[
      #place(center + horizon, line(end: (20pt, 0pt), stroke: 0.8pt + rgb(255, 255, 255, 55%)))
      #place(center + horizon, line(end: (0pt, 20pt), stroke: 0.8pt + rgb(255, 255, 255, 55%)))
      #place(center + horizon, circle(radius: 3pt, fill: none, stroke: 1.1pt + rgb("7CC4FF")))
    ]
  ]

  // Floating Callout Chip anchored to the optical loupe leader
  #place(top + left, dx: lcx + 136pt, dy: lcy - 95pt, pill-dark(
    inset: (x: 13pt, y: 7.5pt),
    blur: 4,
    tint: rgb(10, 18, 34, 38%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("7CC4FF"), size: 9.5pt, weight: "bold", font: font-mono)[SRAM · L2/SLC]
    #v(3pt)
    #text(fill: white, size: 11pt, weight: "semibold")[0.019 μm² Bitcell]
  ])

  // Bottom Floating 3-Metric Hardware Telemetry Strip over dense lower circuit fabric
  #let spec-pill(val, lbl, accent) = pill-dark(
    inset: (x: 16pt, y: 10pt),
    blur: 4,
    ref-thickness: 13.0,
    ref-distance: 0.046,
    tint: rgb(10, 16, 30, 34%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: accent, size: 17pt, weight: "bold", tracking: -0.5pt, val)
    #h(9pt)
    #text(fill: rgb("D0DAE8"), size: 10.5pt, weight: "medium", lbl)
  ]

  #place(bottom + left, dx: 42pt, dy: -34pt, spec-pill("64 MB", "System Cache", rgb("61B8FF")))
  #place(bottom + left, dx: 224pt, dy: -34pt, spec-pill("546 GB/s", "Memory BW", rgb("F5BC56")))
  #place(bottom + left, dx: 424pt, dy: -34pt, spec-pill("28B", "Transistors", rgb("6FE3D6")))

  #place(bottom + right, dx: -42pt, dy: -34pt, pill-dark(
    inset: (x: 15pt, y: 10pt),
    blur: 4,
    tint: rgb(10, 16, 30, 34%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("9AA8BC"), size: 10.5pt, font: font-mono)[DIE MACRO  ·  ]
    #text(fill: white, size: 10.5pt, weight: "bold", font: font-mono)[02 / 06]
  ])
]

// =============================================================================
// PLATE 03 — Cartographic Topographic Relief Atlas (Apple Maps Floating Chrome)
// =============================================================================
#page(width: W, height: H, margin: 0pt)[
  // Full-bleed Swiss/Apple hillshaded topographic relief & bathymetry contours
  #place(top + left, pdf.artifact(image("assets/scene3_topo_map.png", width: W, height: H, fit: "cover")))

  // Layer 0 Cartographic Vector Annotations: Ridge trail + Summit pin (direct on map!)
  #place(top + left, curve(
    stroke: (paint: rgb("D94E2A"), thickness: 2.0pt, dash: (5pt, 4pt), cap: "round"),
    curve.move((342pt, 356pt)),
    curve.cubic((415pt, 342pt), (474pt, 316pt), (518pt, 294pt)),
    curve.cubic((548pt, 278pt), (572pt, 266pt), (591pt, 250pt)),
  ))
  // Summit triangle marker at (591, 250)
  #place(top + left, dx: 584pt, dy: 243pt, polygon(
    fill: rgb("D94E2A"), stroke: 1.5pt + white,
    (7pt, 0pt), (14pt, 12pt), (0pt, 12pt),
  ))
  #place(top + left, dx: 604pt, dy: 238pt, block[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("1D242C"), size: 11pt, weight: "bold", tracking: 0.5pt)[CALDERA PEAK]
    #v(3pt)
    #text(fill: rgb("4B5563"), size: 9.5pt, font: font-mono, weight: "semibold")[▲ 3,776 m]
  ])

  // Subtle sea-basin cartographic label on Layer 0
  #place(top + left, dx: 318pt, dy: 126pt, text(
    fill: rgb(215, 240, 252, 72%), size: 11pt, style: "italic", tracking: 2.2pt, weight: "medium",
  )[NORTHERN BASIN])

  // ── LAYER 1: Authentic Apple Maps iOS 26 Floating Liquid Glass Controls! ──
  // Top-left Search & Coordinates Pill refracting NW alpine contours & bay edge (adaptive light frost)
  #place(top + left, dx: 34pt, dy: 30pt, pill-light(
    inset: (x: 17pt, y: 11pt),
    blur: 6,
    ref-thickness: 13.0,
    ref-distance: 0.046,
    tint: rgb(255, 255, 255, 48%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #box(baseline: 0.4pt, circle(radius: 4.2pt, fill: none, stroke: 1.6pt + rgb("141B24")))
    #h(9pt)
    #text(fill: rgb("121820"), size: 12.5pt, weight: "semibold")[Caldera Ridge Atlas]
    #h(12pt)
    #text(fill: rgb(18, 24, 32, 28%), size: 11pt)[|]
    #h(12pt)
    #text(fill: rgb("283444"), size: 10.5pt, font: font-mono, weight: "semibold")[35°21'N  138°43'E]
  ])

  // Top-right Vertical Map Tool Stack (3 separate circular Liquid Glass controls!)
  #place(top + right, dx: -34pt, dy: 30pt, circle-btn(size: 40pt, dark: false, blur: 3, tint: rgb(255, 255, 255, 28%))[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("171E28"), size: 18pt, weight: "medium")[+]
  ])
  #place(top + right, dx: -34pt, dy: 80pt, circle-btn(size: 40pt, dark: false, blur: 3, tint: rgb(255, 255, 255, 28%))[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("171E28"), size: 18pt, weight: "medium")[−]
  ])
  #place(top + right, dx: -34pt, dy: 130pt, circle-btn(size: 40pt, dark: false, blur: 3, tint: rgb(255, 255, 255, 28%))[
    #box(width: 24pt, height: 24pt)[
      #place(top + center, dy: 2pt, polygon(fill: rgb("D94E2A"), (3.5pt, 0pt), (7pt, 8pt), (0pt, 8pt)))
      #place(bottom + center, dy: -2pt, text(fill: rgb("171E28"), size: 9pt, weight: "bold", font: font-mono)[N])
    ]
  ])

  // Bottom-left Floating Hypsometric Elevation Legend Pill over marine bathymetry contours
  #place(bottom + left, dx: 34pt, dy: -32pt, pill-dark(
    inset: (x: 16pt, y: 10pt),
    blur: 4,
    ref-thickness: 13.0,
    ref-distance: 0.046,
    tint: rgb(14, 42, 68, 22%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("D4ECFA"), size: 10pt, font: font-mono)[−400 m]
    #h(9pt)
    #box(baseline: 0.6pt, rect(
      width: 112pt, height: 7pt, radius: 3.5pt, stroke: 0.5pt + rgb(255, 255, 255, 35%),
      fill: gradient.linear(
        rgb("104876"), rgb("4CA6C0"), rgb("ACCDA0"), rgb("E0BE92"), rgb("F8FAFC"),
      ),
    ))
    #h(9pt)
    #text(fill: white, size: 10pt, weight: "semibold", font: font-mono)[3,776 m]
    #h(10pt)
    #text(fill: rgb(255, 255, 255, 35%), size: 10pt)[|]
    #h(10pt)
    #text(fill: rgb("D4ECFA"), size: 9.5pt, font: font-mono)[1 : 50,000]
  ])

  // Bottom-right Scale & Plate Capsule over SE marine bathymetry
  #place(bottom + right, dx: -34pt, dy: -32pt, pill-dark(
    inset: (x: 15pt, y: 10pt),
    blur: 4,
    tint: rgb(14, 42, 68, 22%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #box(baseline: 1.2pt, rect(width: 34pt, height: 2pt, fill: white))
    #h(7pt)
    #text(fill: white, size: 10pt, font: font-mono)[5 km]
    #h(10pt)
    #text(fill: rgb(255, 255, 255, 35%), size: 10pt)[|]
    #h(10pt)
    #text(fill: white, size: 10pt, weight: "bold", font: font-mono)[03 / 06]
  ])
]

// =============================================================================
// PLATE 04 — 2D Spectral Turbulence Scientific Report (Continuous Field + Loupe)
// =============================================================================
#page(width: W, height: H, margin: 0pt)[
  // Full-bleed mathematically computed Lamb-Oseen multi-vortex vorticity & streamline field
  #place(top + left, pdf.artifact(image("assets/scene4_turbulence.png", width: W, height: H, fit: "cover")))

  // Subtle scientific coordinate frame markings along top & left margins (Layer 0)
  #for (i, lbl) in ("−1.5", "−1.0", "−0.5", "0.0", "+0.5", "+1.0", "+1.5").enumerate() {
    let xx = 96pt + i * 128pt
    place(top + left, dx: xx, dy: 0pt, line(end: (0pt, 7pt), stroke: 0.9pt + rgb(255, 255, 255, 45%)))
    place(top + left, dx: xx - 16pt, dy: 10pt, box(width: 32pt, align(center, text(
      fill: rgb(255, 255, 255, 58%), size: 8pt, font: font-mono, lbl,
    ))))
  }

  // Hero Vortex Shear Loupe positioned at the high-contrast coral-to-indigo vortex dipole boundary!
  #let vcx = 562pt
  #let vcy = 256pt
  // Crisp scientific leader line on Layer 0 extending to upper-right callout
  #place(top + left, dx: vcx + 58pt, dy: vcy - 44pt, line(
    start: (0pt, 0pt), end: (44pt, -34pt),
    stroke: (paint: rgb(255, 255, 255, 78%), thickness: 1.1pt),
  ))
  #place(top + left, dx: vcx + 102pt, dy: vcy - 78pt, line(
    start: (0pt, 0pt), end: (22pt, 0pt),
    stroke: (paint: rgb(255, 255, 255, 78%), thickness: 1.1pt),
  ))

  #optical-loupe(vcx, vcy, 128pt, dark: true, tint: rgb(255, 255, 255, 4%))[
    #box(width: 18pt, height: 18pt)[
      #place(center + horizon, circle(radius: 2.5pt, fill: white))
      #place(center + horizon, circle(radius: 7.5pt, fill: none, stroke: 0.9pt + rgb(255, 255, 255, 65%)))
    ]
  ]

  // Floating Vortex Inspection Telemetry Chip
  #place(top + left, dx: vcx + 122pt, dy: vcy - 96pt, pill-dark(
    inset: (x: 13pt, y: 8pt),
    blur: 4,
    tint: rgb(8, 16, 36, 32%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("F5C469"), size: 9.5pt, weight: "bold", font: font-mono)[DIPOLE SHEAR CORE]
    #v(3pt)
    #text(fill: white, size: 11pt, weight: "semibold", font: font-mono)[ω = +18.4 s⁻¹]
  ])

  // Top-left Floating Scientific Experiment Header Pill
  #place(top + left, dx: 36pt, dy: 34pt, pill-dark(
    inset: (x: 16pt, y: 10pt),
    blur: 4,
    ref-thickness: 13.0,
    ref-distance: 0.046,
    tint: rgb(8, 18, 42, 24%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #box(baseline: 0.5pt, circle(radius: 3.4pt, fill: rgb("16C2B2")))
    #h(8pt)
    #text(fill: white, size: 11.5pt, weight: "bold", font: font-mono)[CFD-07 · 2D VORTEX STREET]
    #h(10pt)
    #text(fill: rgb(255, 255, 255, 32%), size: 11pt)[|]
    #h(10pt)
    #text(fill: rgb("BDE8FF"), size: 10.5pt, font: font-mono)[Re = 4.2 × 10⁴]
  ])

  // Bottom-left Compact Solver Telemetry Pill
  #place(bottom + left, dx: 36pt, dy: -32pt, pill-dark(
    inset: (x: 15pt, y: 10pt),
    blur: 4,
    tint: rgb(8, 18, 42, 24%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("BDE8FF"), size: 10pt, font: font-mono)[E#sub[k] = 1.48 J/kg   ·   Δt = 2.0 ms   ·   ψ Iso-Streamlines]
  ])

  // Bottom-right Floating Spectral Colorbar HUD Dock
  #place(bottom + right, dx: -36pt, dy: -32pt, pill-dark(
    inset: (x: 16pt, y: 10pt),
    blur: 4,
    ref-thickness: 13.0,
    ref-distance: 0.046,
    tint: rgb(8, 18, 42, 24%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("BDE8FF"), size: 10pt, font: font-mono)[−18]
    #h(8pt)
    #box(baseline: 0.6pt, rect(
      width: 116pt, height: 7pt, radius: 3.5pt, stroke: 0.5pt + rgb(255, 255, 255, 35%),
      fill: gradient.linear(
        rgb("070C22"), rgb("0C76A8"), rgb("16C2B2"), rgb("F2BA36"), rgb("EA563E"), rgb("FFE0B2"),
      ),
    ))
    #h(8pt)
    #text(fill: white, size: 10pt, weight: "semibold", font: font-mono)[+18 s⁻¹]
    #h(10pt)
    #text(fill: rgb(255, 255, 255, 32%), size: 10pt)[|]
    #h(10pt)
    #text(fill: white, size: 10pt, weight: "bold", font: font-mono)[04 / 06]
  ])
]

// =============================================================================
// PLATE 05 — Editorial Magazine Spread (Pure Paper Copy + Scoped #glass-box)
// =============================================================================
#page(width: W, height: H, margin: 0pt, fill: rgb("F6F5F0"))[
  // ── Left Editorial Column: 100% Pure Ink on Archival Paper (ZERO Liquid Glass!) ──
  #place(top + left, dx: 46pt, dy: 42pt, block(width: 288pt)[
    #set text(top-edge: "bounds", bottom-edge: "bounds", fill: rgb("181C22"))
    #text(fill: rgb("0E6BA8"), size: 9.5pt, weight: "bold", font: font-mono, tracking: 1.5pt)[PLATE 05 / 06  ·  EDITORIAL SPREAD]
    #v(12pt)
    #line(end: (288pt, 0pt), stroke: 0.8pt + rgb("D5D8DE"))
    #v(18pt)
    #text(size: 36pt, weight: "bold", tracking: -1.3pt)[Polychrome]
    #v(3pt)
    #text(size: 36pt, weight: "bold", tracking: -1.3pt)[Waterfront]
    #v(12pt)
    #text(fill: rgb("5F6978"), size: 13pt, style: "italic")[Burano Island · Venetian Lagoon]
    #v(24pt)
    #set par(leading: 0.72em)
    #text(fill: rgb("2C323B"), size: 11pt)[
      Long-form editorial copy belongs on quiet, high-contrast paper — never inside translucent glass boxes. By isolating prose on matte stock and reserving optical glass strictly for controls hovering above rich photographic media, both layers gain clarity.
    ]
    #v(14pt)
    #text(fill: rgb("2C323B"), size: 11pt)[
      On the adjacent plate, cobalt plaster, magenta stucco, and emerald canal ripples pass directly beneath the floating caption bar — giving Snell’s-law dispersion real chromatic structure to bend.
    ]
  ])

  // Bottom-left quiet print colophon
  #place(bottom + left, dx: 46pt, dy: -42pt, block(width: 288pt)[
    #line(end: (288pt, 0pt), stroke: 0.7pt + rgb("D5D8DE"))
    #v(10pt)
    #set text(top-edge: "bounds", bottom-edge: "bounds", font: font-mono, size: 8.8pt, fill: rgb("76808E"))
    #text[OPTICS   SCOPED #raw("#glass-box") + 2-PASS]
    #v(4pt)
    #text[PALETTE  COBALT · MAGENTA · OCHRE · TEAL]
  ])

  // ── Right Full-Height Feature Photograph inside #glass-box ──
  #place(top + left, dx: 372pt, dy: 34pt, glass-box(
    width: 544pt,
    height: 472pt,
    radius: 16pt,
    background: read("assets/scene5_burano.jpg", encoding: none),
    fit: "cover",
  )[
    // Top-left floating circular focal-length badge over vivid magenta/terracotta roofline!
    #place(top + left, dx: 20pt, dy: 116pt, circle-btn(
      size: 44pt, dark: true, blur: 3, tint: rgb(16, 20, 28, 22%),
    )[
      #set text(top-edge: "bounds", bottom-edge: "bounds")
      #text(fill: white, size: 10.5pt, weight: "bold", font: font-mono)[45mm]
    ])

    // Bottom floating Dark-Glass Caption & Swatch Bar directly over canal water & boat reflections!
    #place(bottom + center, dy: -18pt, pill-dark(
      inset: (x: 18pt, y: 11pt),
      blur: 5,
      ref-thickness: 14.0,
      ref-distance: 0.048,
      dispersion: 10.0,
      tint: rgb(14, 22, 28, 34%),
    )[
      #set text(top-edge: "bounds", bottom-edge: "bounds")
      #text(fill: white, size: 11pt, weight: "bold", tracking: 0.4pt)[BURANO CANAL]
      #h(10pt)
      #text(fill: rgb(255, 255, 255, 32%), size: 11pt)[|]
      #h(10pt)
      #text(fill: rgb("D6E4EE"), size: 10pt, font: font-mono)[45°29'N  12°25'E]
      #h(16pt)
      #box(baseline: 0.8pt, circle(radius: 4.5pt, fill: rgb("114E96"), stroke: 0.9pt + white))
      #h(5pt)
      #box(baseline: 0.8pt, circle(radius: 4.5pt, fill: rgb("D36B9E"), stroke: 0.9pt + white))
      #h(5pt)
      #box(baseline: 0.8pt, circle(radius: 4.5pt, fill: rgb("D69224"), stroke: 0.9pt + white))
      #h(5pt)
      #box(baseline: 0.8pt, circle(radius: 4.5pt, fill: rgb("2293B8"), stroke: 0.9pt + white))
    ])
  ])
]

// =============================================================================
// PLATE 06 — Kinetic Exhibition Poster (100% Pure Native Vector + #glass-group!)
// =============================================================================
#page(width: W, height: H, margin: 0pt, fill: rgb("F2F4F8"))[
  // ── LAYER 0: Pure Typst Vector Swiss Kinetic Poster (ZERO External Images!) ──
  // Subtle Swiss exhibition gridlines
  #for i in range(1, 8) {
    place(top + left, dx: i * 120pt, dy: 0pt, line(end: (0pt, H), stroke: 0.6pt + rgb("DDE2EC")))
  }
  #for j in range(1, 5) {
    place(top + left, dx: 0pt, dy: j * 108pt, line(end: (W, 0pt), stroke: 0.6pt + rgb("DDE2EC")))
  }

  // Sweeping vivid diagonal chromatic spectrum ribbons crossing directly behind OPTICS & metaball!
  #place(top + left, polygon(fill: rgb("0052FF"), (210pt, 0pt), (305pt, 0pt), (125pt, H), (30pt, H)))
  #place(top + left, polygon(fill: rgb("00C2D4"), (320pt, 0pt), (402pt, 0pt), (222pt, H), (140pt, H)))
  #place(top + left, polygon(fill: rgb("FF4B36"), (565pt, 0pt), (668pt, 0pt), (488pt, H), (385pt, H)))
  #place(top + left, polygon(fill: rgb("FFB800"), (682pt, 0pt), (748pt, 0pt), (568pt, H), (502pt, H)))
  #place(top + left, polygon(fill: rgb("6C38FF"), (764pt, 0pt), (842pt, 0pt), (662pt, H), (584pt, H)))

  // Top Swiss exhibition header marginalia
  #place(top + left, dx: 44pt, dy: 30pt, text(
    fill: rgb("181E28"), size: 10pt, weight: "bold", font: font-mono, tracking: 1.4pt,
  )[KUNSTHALLE TYPST  ·  OPTICAL SPECIMEN])
  #place(top + right, dx: -44pt, dy: 30pt, text(
    fill: rgb("181E28"), size: 10pt, weight: "semibold", font: font-mono, tracking: 1.0pt,
  )[IOR 1.52  ·  DISPERSION 13.0  ·  SMIN 0.055])

  // Giant ultra-bold Swiss display typography directly across the chromatic ribbons!
  #place(center + horizon, dy: -8pt, text(
    fill: rgb("0D1118"),
    size: 174pt,
    weight: "black",
    tracking: -6.5pt,
  )[OPTICS])

  // Secondary kinetic technical stripe below giant type
  #place(center + horizon, dy: 96pt, text(
    fill: rgb("181E28"),
    size: 13pt,
    weight: "bold",
    font: font-mono,
    tracking: 5.5pt,
  )[SNELL REFRACTION  ·  METABALL LIQUID FUSION  ·  PURE WASM])

  // ── LAYER 1: Sculptural #glass-group Liquid Metaball Hero (blur: 0, dispersion: 13!) ──
  // Three overlapping clear optical shapes smoothly fused with polynomial `smin` union,
  // bending the giant black vector letters and primary chromatic ribbons into rainbow caustics!
  #place(top + left, dx: 210pt, dy: 120pt, glass-group(
    width: 540pt,
    height: 280pt,
    merge-rate: 0.055,
    blur: 0,
    ref-thickness: 24.0,
    ref-distance: 0.058,
    ref-factor: 1.52,
    dispersion: 13.0,
    tint: rgb(255, 255, 255, 4%),
    fresnel-range: 30.0,
    fresnel-factor: 28%,
    glare-angle: -38deg,
    glare-range: 30.0,
    glare-factor: 95%,
    dark-edge-width: 0.9,
    dark-edge-factor: 40%,
    dark-edge-range: 55%,
    dark-edge-fade: 70%,
    shadow-expand: 18.0,
    shadow-factor: 18%,
    shadow-offset: (0pt, 8pt),
    shapes: (
      glass-circle(x: 122pt, y: 152pt, radius: 72pt)[],
      glass-rect(x: 274pt, y: 128pt, width: 196pt, height: 118pt, radius: 100%)[],
      glass-circle(x: 422pt, y: 148pt, radius: 66pt)[],
    ),
  ))

  // Bottom exhibition colophon + floating edition pill
  #place(bottom + left, dx: 44pt, dy: -30pt, text(
    fill: rgb("181E28"), size: 10pt, weight: "semibold", font: font-mono, tracking: 0.8pt,
  )[100% PURE TYPST VECTOR SUBSTRATE  ·  \@LOCAL/LIQUID-GLASS:0.1.0])

  // Straddling the sweeping violet & gold diagonal bands at bottom-right so even the edition pill refracts vivid chroma!
  #place(bottom + left, dx: 598pt, dy: -22pt, pill-light(
    inset: (x: 16pt, y: 8.5pt),
    blur: 4,
    ref-thickness: 12.0,
    ref-distance: 0.046,
    dispersion: 10.0,
    tint: rgb(255, 255, 255, 42%),
  )[
    #set text(top-edge: "bounds", bottom-edge: "bounds")
    #text(fill: rgb("10151E"), size: 10pt, weight: "bold", font: font-mono)[EDITION 01  ·  06 / 06]
  ])
]
