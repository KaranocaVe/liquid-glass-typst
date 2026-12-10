//! Optical & layout parameter types and compact little-endian binary decoders.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeMode {
    /// Anti-aliased RGBA PNG (supports both single shapes and smin multi-shape fusion).
    Raster = 0,
    /// Filterless SVG wrapping stored PNG + exact analytic PDF vector G² clipPath (single rect/circle).
    VectorClip = 1,
}

impl EdgeMode {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::VectorClip,
            _ => Self::Raster,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    Rect = 0,
    Circle = 1,
}

/// Single shape inside a multi-shape `smin` liquid fusion group.
/// Coordinates are in logical units (`pt`), relative to the ROI origin, Y-down (Typst coords).
#[derive(Clone, Copy, Debug)]
pub struct ShapeSpec {
    pub kind: ShapeKind,
    /// Center X in logical `pt`, relative to ROI left edge.
    pub cx: f32,
    /// Center Y in logical `pt`, relative to ROI top edge (Y-down).
    pub cy: f32,
    /// Full width (for Rect) or diameter (for Circle) in logical `pt`.
    pub width: f32,
    /// Full height (for Rect) or diameter (for Circle) in logical `pt`.
    pub height: f32,
    /// Corner radius in logical `pt` (clamped to min(w,h)/2; ignored for Circle).
    pub radius: f32,
    /// G² corner smoothing in `0.0..=1.0`.
    pub smoothing: f32,
}

#[derive(Clone, Debug)]
pub struct GlassParams {
    // Physical pixel output dimensions
    pub canvas_w: u32,
    pub canvas_h: u32,
    /// Pixels per logical `pt` (`ppi / 72.0`).
    pub dpr: f32,

    // Page/container-relative ROI in logical `pt` (Y-down).
    // If `page_w > 0 && page_h > 0`, backdrop is sampled at page UVs so cards align seamlessly.
    pub page_w: f32,
    pub page_h: f32,
    pub roi_x: f32,
    pub roi_y: f32,
    pub roi_w: f32,
    pub roi_h: f32,

    // Optical material parameters (1:1 aligned with liquid-glass-studio)
    pub merge_rate: f32,            // smin k (0..0.3)
    pub blur_radius: u32,           // 0..200
    pub blur_edge: bool,
    pub ref_thickness: f32,         // 1..80
    pub ref_distance: f32,          // 0..0.2
    pub ref_factor: f32,            // 1..4 (IOR)
    pub ref_dispersion: f32,        // 0..50
    pub tint: [f32; 4],             // r, g, b, a in 0..1

    // Fresnel reflection
    pub fresnel_range: f32,         // 0..100
    pub fresnel_hardness: f32,      // 0..1
    pub fresnel_factor: f32,        // 0..1

    // Directional glare
    pub glare_angle_deg: f32,       // -180..180
    pub glare_range: f32,           // 0..100
    pub glare_hardness: f32,        // 0..1
    pub glare_convergence: f32,     // 0..1
    pub glare_opposite: f32,        // 0..1
    pub glare_factor: f32,          // 0..1.2

    // iOS 27 contour-based dark edges
    pub dark_edge_width: f32,       // 0..10
    pub dark_edge_factor: f32,      // 0..1
    pub dark_edge_softness: f32,    // 0..5
    pub dark_edge_fade: f32,        // 0..1
    pub dark_edge_range: f32,       // 0..1
    pub dark_edge_lighting: f32,    // 0..1

    // Drop shadow
    pub shadow_expand: f32,         // 2..100
    pub shadow_factor: f32,         // 0..1
    pub shadow_dx: f32,             // logical pt (+right)
    pub shadow_dy: f32,             // logical pt (+down in Typst coords)

    // Output controls
    pub transparent_exterior: bool, // true = alpha shadow outside glass; false = bake backdrop
    pub edge_mode: EdgeMode,
    pub exact_gaussian: bool,
}

impl Default for GlassParams {
    fn default() -> Self {
        Self {
            canvas_w: 400,
            canvas_h: 240,
            dpr: 2.0,
            page_w: 0.0,
            page_h: 0.0,
            roi_x: 0.0,
            roi_y: 0.0,
            roi_w: 0.0,
            roi_h: 0.0,
            merge_rate: 0.05,
            blur_radius: 12,
            blur_edge: true,
            ref_thickness: 20.0,
            ref_distance: 0.05,
            ref_factor: 1.4,
            ref_dispersion: 7.0,
            tint: [1.0, 1.0, 1.0, 0.0],
            fresnel_range: 30.0,
            fresnel_hardness: 0.2,
            fresnel_factor: 0.2,
            glare_angle_deg: 0.0,
            glare_range: 30.0,
            glare_hardness: 0.2,
            glare_convergence: 0.5,
            glare_opposite: 0.8,
            glare_factor: 0.9,
            dark_edge_width: 1.0,
            dark_edge_factor: 0.6,
            dark_edge_softness: 0.0,
            dark_edge_fade: 0.67,
            dark_edge_range: 0.75,
            dark_edge_lighting: 0.25,
            shadow_expand: 25.0,
            shadow_factor: 0.15,
            shadow_dx: 0.0,
            shadow_dy: 10.0,
            transparent_exterior: true,
            edge_mode: EdgeMode::VectorClip,
            exact_gaussian: false,
        }
    }
}

/// Binary reader helper for compact little-endian Typst↔WASM buffers.
pub struct BinReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> BinReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub fn read_u8(&mut self) -> Result<u8, String> {
        if self.pos + 1 > self.buf.len() {
            return Err(format!("unexpected EOF at {} reading u8", self.pos));
        }
        let v = self.buf[self.pos];
        self.pos += 1;
        Ok(v)
    }

    pub fn read_u32(&mut self) -> Result<u32, String> {
        if self.pos + 4 > self.buf.len() {
            return Err(format!("unexpected EOF at {} reading u32", self.pos));
        }
        let v = u32::from_le_bytes(self.buf[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }

    pub fn read_f32(&mut self) -> Result<f32, String> {
        if self.pos + 4 > self.buf.len() {
            return Err(format!("unexpected EOF at {} reading f32", self.pos));
        }
        let v = f32::from_le_bytes(self.buf[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }
}

impl GlassParams {
    /// Decode common 144-byte header:
    /// 35 × 4-byte scalars/floats (140 bytes) + 4 × 1-byte flags (4 bytes) = 144 bytes.
    pub fn decode(r: &mut BinReader<'_>) -> Result<Self, String> {
        let canvas_w = r.read_u32()?.clamp(1, 8192);
        let canvas_h = r.read_u32()?.clamp(1, 8192);
        let dpr = r.read_f32()?.max(0.1);
        let page_w = r.read_f32()?;
        let page_h = r.read_f32()?;
        let roi_x = r.read_f32()?;
        let roi_y = r.read_f32()?;
        let roi_w = r.read_f32()?;
        let roi_h = r.read_f32()?;

        let merge_rate = r.read_f32()?.max(0.0);
        let blur_radius = r.read_u32()?.min(200);
        let ref_thickness = r.read_f32()?.max(0.001);
        let ref_distance = r.read_f32()?.max(0.0);
        let ref_factor = r.read_f32()?.max(1.0);
        let ref_dispersion = r.read_f32()?.max(0.0);

        let tint = [
            r.read_f32()?.clamp(0.0, 1.0),
            r.read_f32()?.clamp(0.0, 1.0),
            r.read_f32()?.clamp(0.0, 1.0),
            r.read_f32()?.clamp(0.0, 1.0),
        ];

        let fresnel_range = r.read_f32()?.max(0.001);
        let fresnel_hardness = r.read_f32()?;
        let fresnel_factor = r.read_f32()?.max(0.0);

        let glare_angle_deg = r.read_f32()?;
        let glare_range = r.read_f32()?.max(0.001);
        let glare_hardness = r.read_f32()?;
        let glare_convergence = r.read_f32()?.max(0.0);
        let glare_opposite = r.read_f32()?.max(0.0);
        let glare_factor = r.read_f32()?.max(0.0);

        let dark_edge_width = r.read_f32()?.max(0.0);
        let dark_edge_factor = r.read_f32()?.clamp(0.0, 1.0);
        let dark_edge_softness = r.read_f32()?.max(0.0);
        let dark_edge_fade = r.read_f32()?.clamp(0.0, 1.0);
        let dark_edge_range = r.read_f32()?.clamp(0.0, 1.0);
        let dark_edge_lighting = r.read_f32()?.clamp(0.0, 1.0);

        let shadow_expand = r.read_f32()?.max(0.1);
        let shadow_factor = r.read_f32()?.clamp(0.0, 1.0);
        let shadow_dx = r.read_f32()?;
        let shadow_dy = r.read_f32()?;

        let blur_edge = r.read_u8()? != 0;
        let transparent_exterior = r.read_u8()? != 0;
        let edge_mode = EdgeMode::from_u8(r.read_u8()?);
        let exact_gaussian = r.read_u8()? != 0;

        Ok(Self {
            canvas_w,
            canvas_h,
            dpr,
            page_w,
            page_h,
            roi_x,
            roi_y,
            roi_w,
            roi_h,
            merge_rate,
            blur_radius,
            blur_edge,
            ref_thickness,
            ref_distance,
            ref_factor,
            ref_dispersion,
            tint,
            fresnel_range,
            fresnel_hardness,
            fresnel_factor,
            glare_angle_deg,
            glare_range,
            glare_hardness,
            glare_convergence,
            glare_opposite,
            glare_factor,
            dark_edge_width,
            dark_edge_factor,
            dark_edge_softness,
            dark_edge_fade,
            dark_edge_range,
            dark_edge_lighting,
            shadow_expand,
            shadow_factor,
            shadow_dx,
            shadow_dy,
            transparent_exterior,
            edge_mode,
            exact_gaussian,
        })
    }
}

impl ShapeSpec {
    /// Decode one 25-byte shape record: u8 kind + 6 × f32.
    pub fn decode(r: &mut BinReader<'_>) -> Result<Self, String> {
        let kind = match r.read_u8()? {
            1 => ShapeKind::Circle,
            _ => ShapeKind::Rect,
        };
        let cx = r.read_f32()?;
        let cy = r.read_f32()?;
        let width = r.read_f32()?.max(0.1);
        let height = r.read_f32()?.max(0.1);
        let radius = r.read_f32()?.max(0.0);
        let smoothing = r.read_f32()?.clamp(0.0, 1.0);
        Ok(Self { kind, cx, cy, width, height, radius, smoothing })
    }
}
