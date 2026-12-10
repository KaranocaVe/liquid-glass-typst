//! Backdrop sources: PNG/JPEG/WebP image decoding, procedural test patterns
//! (grid/bars/half matching liquid-glass-studio), solid colors, and linear/radial gradients.

use std::f32::consts::PI;
use std::io::Cursor;

use crate::color::IccToSrgb;
use crate::params::BinReader;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitMode {
    Cover = 0,
    Contain = 1,
    Stretch = 2,
}

impl FitMode {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Contain,
            2 => Self::Stretch,
            _ => Self::Cover,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GradientStop {
    pub offset: f32,
    pub rgb: [f32; 3],
}

#[derive(Clone)]
pub enum BackdropSource {
    Image {
        width: u32,
        height: u32,
        /// Bottom-up RGB f32 in 0..1
        rgb: Vec<f32>,
        fit: FitMode,
    },
    Grid,
    Bars,
    Half,
    Solid([f32; 3]),
    LinearGradient {
        angle_deg: f32,
        stops: Vec<GradientStop>,
    },
    RadialGradient {
        cx: f32,
        cy: f32,
        radius: f32,
        stops: Vec<GradientStop>,
    },
}

#[derive(Clone)]
pub struct Backdrop {
    pub source: BackdropSource,
}

impl Backdrop {
    pub fn from_image_bytes(bytes: &[u8], fit: FitMode) -> Result<Self, String> {
        let (width, height, rgb) = decode_image_bottom_up(bytes)?;
        Ok(Self {
            source: BackdropSource::Image { width, height, rgb, fit },
        })
    }

    /// Decode a procedural/solid/gradient backdrop config packet from Typst:
    /// - tag 0 = Grid, 1 = Bars, 2 = Half
    /// - tag 3 = Solid: f32 r, g, b
    /// - tag 4 = LinearGradient: f32 angle_deg, u8 count, count × (f32 offset, f32 r, g, b)
    /// - tag 5 = RadialGradient: f32 cx, f32 cy, f32 radius, u8 count, count × (f32 offset, f32 r, g, b)
    pub fn from_procedural_bytes(bytes: &[u8]) -> Result<Self, String> {
        let mut r = BinReader::new(bytes);
        let tag = r.read_u8()?;
        let source = match tag {
            0 => BackdropSource::Grid,
            1 => BackdropSource::Bars,
            2 => BackdropSource::Half,
            3 => BackdropSource::Solid([r.read_f32()?, r.read_f32()?, r.read_f32()?]),
            4 => {
                let angle_deg = r.read_f32()?;
                let n = r.read_u8()? as usize;
                let mut stops = Vec::with_capacity(n);
                for _ in 0..n {
                    stops.push(GradientStop {
                        offset: r.read_f32()?,
                        rgb: [r.read_f32()?, r.read_f32()?, r.read_f32()?],
                    });
                }
                BackdropSource::LinearGradient { angle_deg, stops }
            }
            5 => {
                let cx = r.read_f32()?;
                let cy = r.read_f32()?;
                let radius = r.read_f32()?.max(1e-4);
                let n = r.read_u8()? as usize;
                let mut stops = Vec::with_capacity(n);
                for _ in 0..n {
                    stops.push(GradientStop {
                        offset: r.read_f32()?,
                        rgb: [r.read_f32()?, r.read_f32()?, r.read_f32()?],
                    });
                }
                BackdropSource::RadialGradient { cx, cy, radius, stops }
            }
            _ => return Err(format!("unknown procedural backdrop tag: {tag}")),
        };
        Ok(Self { source })
    }

    /// Sample RGB at page-normalized bottom-up `(u, v)` and logical `(px_1x, py_1x)`.
    #[inline(always)]
    pub fn sample(
        &self,
        u_in: f32,
        v_in: f32,
        px_1x: f32,
        py_1x: f32,
        canvas_aspect: f32,
    ) -> [f32; 3] {
        match &self.source {
            BackdropSource::Image { width, height, rgb, fit } => {
                let tex_aspect = *width as f32 / *height as f32;
                let (u, v) = match fit {
                    FitMode::Stretch => (u_in, v_in),
                    FitMode::Cover => {
                        if canvas_aspect > tex_aspect {
                            let scale = tex_aspect / canvas_aspect;
                            (u_in, v_in * scale + 0.5 - 0.5 * scale)
                        } else {
                            let scale = canvas_aspect / tex_aspect;
                            (u_in * scale + 0.5 - 0.5 * scale, v_in)
                        }
                    }
                    FitMode::Contain => {
                        if canvas_aspect > tex_aspect {
                            let scale = canvas_aspect / tex_aspect;
                            let u = u_in * scale + 0.5 - 0.5 * scale;
                            if !(0.0..=1.0).contains(&u) {
                                return [1.0, 1.0, 1.0];
                            }
                            (u, v_in)
                        } else {
                            let scale = tex_aspect / canvas_aspect;
                            let v = v_in * scale + 0.5 - 0.5 * scale;
                            if !(0.0..=1.0).contains(&v) {
                                return [1.0, 1.0, 1.0];
                            }
                            (u_in, v)
                        }
                    }
                };
                sample_bilinear_rgb(rgb, *width as usize, *height as usize, u, v)
            }
            BackdropSource::Grid => {
                let v = 1.0 - chessboard(px_1x, py_1x, 20.0, 2) * 0.25;
                [v, v, v]
            }
            BackdropSource::Bars => {
                if u_in < 0.5 && v_in > 0.5 {
                    let v = chessboard(px_1x, py_1x, 10.0, 0);
                    [v, v, v]
                } else if u_in > 0.5 && v_in < 0.5 {
                    let v = chessboard(px_1x, py_1x, 10.0, 1);
                    [v, v, v]
                } else if u_in < 0.5 && v_in < 0.5 {
                    [0.0, 0.0, 0.0]
                } else {
                    [1.0, 1.0, 1.0]
                }
            }
            BackdropSource::Half => {
                let v = if v_in > 0.5 { 0.9 } else { 0.3 };
                [v, v, v]
            }
            BackdropSource::Solid(c) => *c,
            BackdropSource::LinearGradient { angle_deg, stops } => {
                // Exact Typst bounding-box linear gradient projection in aspect-corrected coordinates:
                // 0deg = left->right, 90deg = top->bottom.
                let rad = angle_deg * PI / 180.0;
                let dx = rad.cos();
                let dy = rad.sin();
                let x = (u_in - 0.5) * canvas_aspect;
                let y = (1.0 - v_in) - 0.5;
                let proj = x * dx + y * dy;
                let max_proj = 0.5 * (canvas_aspect * dx.abs() + dy.abs()).max(1e-5);
                let t = (0.5 + proj / (2.0 * max_proj)).clamp(0.0, 1.0);
                eval_stops(stops, t)
            }
            BackdropSource::RadialGradient { cx, cy, radius, stops } => {
                let dx = u_in - *cx;
                let dy = (1.0 - v_in) - *cy;
                let t = (dx.hypot(dy) / *radius).clamp(0.0, 1.0);
                eval_stops(stops, t)
            }
        }
    }
}

#[inline(always)]
fn eval_stops(stops: &[GradientStop], t: f32) -> [f32; 3] {
    if stops.is_empty() {
        return [1.0, 1.0, 1.0];
    }
    if t <= stops[0].offset || stops.len() == 1 {
        return stops[0].rgb;
    }
    for w in stops.windows(2) {
        let a = w[0];
        let b = w[1];
        if t <= b.offset {
            let span = (b.offset - a.offset).max(1e-6);
            let f = ((t - a.offset) / span).clamp(0.0, 1.0);
            return [
                a.rgb[0] + (b.rgb[0] - a.rgb[0]) * f,
                a.rgb[1] + (b.rgb[1] - a.rgb[1]) * f,
                a.rgb[2] + (b.rgb[2] - a.rgb[2]) * f,
            ];
        }
    }
    stops.last().unwrap().rgb
}

#[inline(always)]
fn chessboard(x: f32, y: f32, size: f32, mode: u8) -> f32 {
    let m4 = size * 4.0;
    let m2 = size * 2.0;
    let y_bars = if (y * 2.0).rem_euclid(m4) >= m2 { 1.0 } else { 0.0 };
    let x_bars = if (x * 2.0).rem_euclid(m4) >= m2 { 1.0 } else { 0.0 };
    match mode {
        0 => y_bars,
        1 => x_bars,
        _ => (y_bars - x_bars).abs(),
    }
}

#[inline(always)]
pub fn sample_bilinear_rgb(buf: &[f32], w: usize, h: usize, u: f32, v: f32) -> [f32; 3] {
    let fx = (u.clamp(0.0, 1.0) * (w as f32) - 0.5).clamp(0.0, (w - 1) as f32);
    let fy = (v.clamp(0.0, 1.0) * (h as f32) - 0.5).clamp(0.0, (h - 1) as f32);
    let x0 = fx as usize;
    let y0 = fy as usize;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let i00 = (y0 * w + x0) * 3;
    let i10 = (y0 * w + x1) * 3;
    let i01 = (y1 * w + x0) * 3;
    let i11 = (y1 * w + x1) * 3;
    let w00 = (1.0 - tx) * (1.0 - ty);
    let w10 = tx * (1.0 - ty);
    let w01 = (1.0 - tx) * ty;
    let w11 = tx * ty;
    [
        buf[i00] * w00 + buf[i10] * w10 + buf[i01] * w01 + buf[i11] * w11,
        buf[i00 + 1] * w00 + buf[i10 + 1] * w10 + buf[i01 + 1] * w01 + buf[i11 + 1] * w11,
        buf[i00 + 2] * w00 + buf[i10 + 2] * w10 + buf[i01 + 2] * w01 + buf[i11 + 2] * w11,
    ]
}

fn decode_image_bottom_up(bytes: &[u8]) -> Result<(u32, u32, Vec<f32>), String> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        let mut decoder = png::Decoder::new(bytes);
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().map_err(|e| format!("png info: {e}"))?;
        let icc = reader.info().icc_profile.as_deref().map(|b| b.to_vec());
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).map_err(|e| format!("png frame: {e}"))?;
        let w = info.width as usize;
        let h = info.height as usize;
        let src = &buf[..info.buffer_size()];
        let mut rgb = vec![0.0f32; w * h * 3];
        match info.color_type {
            png::ColorType::Rgb => {
                for y in 0..h {
                    let dy = h - 1 - y;
                    for x in 0..w {
                        let si = (y * w + x) * 3;
                        let di = (dy * w + x) * 3;
                        rgb[di] = src[si] as f32 * (1.0 / 255.0);
                        rgb[di + 1] = src[si + 1] as f32 * (1.0 / 255.0);
                        rgb[di + 2] = src[si + 2] as f32 * (1.0 / 255.0);
                    }
                }
            }
            png::ColorType::Rgba => {
                // Composite semi-transparent PNG pixels over white (standard Typst page backdrop)
                for y in 0..h {
                    let dy = h - 1 - y;
                    for x in 0..w {
                        let si = (y * w + x) * 4;
                        let di = (dy * w + x) * 3;
                        let a = src[si + 3] as f32 * (1.0 / 255.0);
                        let inv_a = 1.0 - a;
                        rgb[di] = src[si] as f32 * (1.0 / 255.0) * a + inv_a;
                        rgb[di + 1] = src[si + 1] as f32 * (1.0 / 255.0) * a + inv_a;
                        rgb[di + 2] = src[si + 2] as f32 * (1.0 / 255.0) * a + inv_a;
                    }
                }
            }
            png::ColorType::Grayscale => {
                for y in 0..h {
                    let dy = h - 1 - y;
                    for x in 0..w {
                        let v = src[y * w + x] as f32 * (1.0 / 255.0);
                        let di = (dy * w + x) * 3;
                        rgb[di] = v;
                        rgb[di + 1] = v;
                        rgb[di + 2] = v;
                    }
                }
            }
            png::ColorType::GrayscaleAlpha => {
                for y in 0..h {
                    let dy = h - 1 - y;
                    for x in 0..w {
                        let si = (y * w + x) * 2;
                        let v = src[si] as f32 * (1.0 / 255.0);
                        let a = src[si + 1] as f32 * (1.0 / 255.0);
                        let c = v * a + (1.0 - a);
                        let di = (dy * w + x) * 3;
                        rgb[di] = c;
                        rgb[di + 1] = c;
                        rgb[di + 2] = c;
                    }
                }
            }
            other => return Err(format!("unsupported png color type: {other:?}")),
        }
        if let Some(icc_bytes) = icc {
            if let Some(conv) = IccToSrgb::from_bytes(&icc_bytes) {
                conv.convert_rgb_in_place(&mut rgb);
            }
        }
        Ok((info.width, info.height, rgb))
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        let mut decoder = zune_jpeg::JpegDecoder::new(bytes);
        let pixels = decoder.decode().map_err(|e| format!("jpeg decode: {e:?}"))?;
        let icc = decoder.icc_profile();
        let info = decoder.info().ok_or("jpeg missing header info")?;
        let w = info.width as usize;
        let h = info.height as usize;
        let comps = (pixels.len() / (w * h)).max(1);
        let mut rgb = vec![0.0f32; w * h * 3];
        for y in 0..h {
            let dy = h - 1 - y;
            for x in 0..w {
                let si = (y * w + x) * comps;
                let di = (dy * w + x) * 3;
                if comps >= 3 {
                    rgb[di] = pixels[si] as f32 * (1.0 / 255.0);
                    rgb[di + 1] = pixels[si + 1] as f32 * (1.0 / 255.0);
                    rgb[di + 2] = pixels[si + 2] as f32 * (1.0 / 255.0);
                } else {
                    let v = pixels[si] as f32 * (1.0 / 255.0);
                    rgb[di] = v;
                    rgb[di + 1] = v;
                    rgb[di + 2] = v;
                }
            }
        }
        if let Some(icc_bytes) = icc {
            if let Some(conv) = IccToSrgb::from_bytes(&icc_bytes) {
                conv.convert_rgb_in_place(&mut rgb);
            }
        }
        Ok((info.width as u32, info.height as u32, rgb))
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        let mut decoder =
            image_webp::WebPDecoder::new(Cursor::new(bytes)).map_err(|e| format!("webp: {e}"))?;
        let (width, height) = decoder.dimensions();
        let has_alpha = decoder.has_alpha();
        let icc = decoder.icc_profile().ok().flatten();
        let out_size = decoder.output_buffer_size().ok_or("webp size overflow")?;
        let mut raw = vec![0u8; out_size];
        decoder.read_image(&mut raw).map_err(|e| format!("webp read: {e}"))?;
        let w = width as usize;
        let h = height as usize;
        let mut rgb = vec![0.0f32; w * h * 3];
        if has_alpha {
            for y in 0..h {
                let dy = h - 1 - y;
                for x in 0..w {
                    let si = (y * w + x) * 4;
                    let di = (dy * w + x) * 3;
                    let a = raw[si + 3] as f32 * (1.0 / 255.0);
                    let inv_a = 1.0 - a;
                    rgb[di] = raw[si] as f32 * (1.0 / 255.0) * a + inv_a;
                    rgb[di + 1] = raw[si + 1] as f32 * (1.0 / 255.0) * a + inv_a;
                    rgb[di + 2] = raw[si + 2] as f32 * (1.0 / 255.0) * a + inv_a;
                }
            }
        } else {
            for y in 0..h {
                let dy = h - 1 - y;
                for x in 0..w {
                    let si = (y * w + x) * 3;
                    let di = (dy * w + x) * 3;
                    rgb[di] = raw[si] as f32 * (1.0 / 255.0);
                    rgb[di + 1] = raw[si + 1] as f32 * (1.0 / 255.0);
                    rgb[di + 2] = raw[si + 2] as f32 * (1.0 / 255.0);
                }
            }
        }
        if let Some(icc_bytes) = icc {
            if let Some(conv) = IccToSrgb::from_bytes(&icc_bytes) {
                conv.convert_rgb_in_place(&mut rgb);
            }
        }
        Ok((width, height, rgb))
    } else {
        Err("unsupported image format (expected PNG, JPEG, or WebP)".into())
    }
}
