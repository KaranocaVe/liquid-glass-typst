//! Perceptual color conversions: sRGB ↔ Linear RGB ↔ XYZ (D65) ↔ CIE Lab ↔ LCH.
//! Exact D65 matrices matching liquid-glass-studio/src/shaders/lib/color.glsl,
//! accelerated via 1D interpolated LUTs to eliminate powf() in wasmi hot loops.

pub struct ColorLuts {
    srgb_to_lin: [f32; 513],
    lin_to_srgb: [f32; 1025],
}

impl ColorLuts {
    pub fn new() -> Self {
        let mut srgb_to_lin = [0.0f32; 513];
        for i in 0..=512 {
            let a = i as f32 / 512.0;
            srgb_to_lin[i] = if a > 0.04045 {
                ((a + 0.055) / 1.055).powf(2.4)
            } else {
                a / 12.92
            };
        }
        let mut lin_to_srgb = [0.0f32; 1025];
        for i in 0..=1024 {
            let a = i as f32 / 1024.0;
            lin_to_srgb[i] = if a <= 0.0031308 {
                12.92 * a
            } else {
                1.055 * a.powf(0.41666666666) - 0.055
            };
        }
        Self { srgb_to_lin, lin_to_srgb }
    }

    #[inline(always)]
    pub fn uncompand(&self, a: f32) -> f32 {
        let x = a.clamp(0.0, 1.0) * 512.0;
        let idx = (x as usize).min(511);
        let frac = x - idx as f32;
        self.srgb_to_lin[idx] + (self.srgb_to_lin[idx + 1] - self.srgb_to_lin[idx]) * frac
    }

    #[inline(always)]
    pub fn compand(&self, a: f32) -> f32 {
        if a <= 0.0031308 {
            return 12.92 * a;
        }
        if a >= 1.0 {
            return 1.055 * a.powf(0.41666666666) - 0.055;
        }
        let x = a * 1024.0;
        let idx = (x as usize).min(1023);
        let frac = x - idx as f32;
        self.lin_to_srgb[idx] + (self.lin_to_srgb[idx + 1] - self.lin_to_srgb[idx]) * frac
    }

    #[inline(always)]
    pub fn srgb_to_lch(&self, srgb: [f32; 3]) -> [f32; 3] {
        let r = self.uncompand(srgb[0]);
        let g = self.uncompand(srgb[1]);
        let b = self.uncompand(srgb[2]);
        let x = (r * 0.4124 + g * 0.3576 + b * 0.1805) / 0.95045592705;
        let y = r * 0.2126 + g * 0.7152 + b * 0.0722;
        let z = (r * 0.0193 + g * 0.1192 + b * 0.9505) / 1.08905775076;
        let fx = if x > 0.00885645167 { x.cbrt() } else { 7.78703703704 * x + 0.13793103448 };
        let fy = if y > 0.00885645167 { y.cbrt() } else { 7.78703703704 * y + 0.13793103448 };
        let fz = if z > 0.00885645167 { z.cbrt() } else { 7.78703703704 * z + 0.13793103448 };
        let l = 116.0 * fy - 16.0;
        let a = 500.0 * (fx - fy);
        let bb = 200.0 * (fy - fz);
        [l, (a * a + bb * bb).sqrt(), bb.atan2(a) * 57.2957795131]
    }

    #[inline(always)]
    pub fn lch_to_srgb(&self, lch: [f32; 3]) -> [f32; 3] {
        let rad = lch[2] * 0.01745329251;
        let a = lch[1] * rad.cos();
        let bb = lch[1] * rad.sin();
        let w = (lch[0] + 16.0) / 116.0;
        let fx = w + a / 500.0;
        let fy = w;
        let fz = w - bb / 200.0;
        let x = 0.95045592705
            * if fx > 0.206897 { fx * fx * fx } else { 0.12841854934 * (fx - 0.137931034) };
        let y = if fy > 0.206897 { fy * fy * fy } else { 0.12841854934 * (fy - 0.137931034) };
        let z = 1.08905775076
            * if fz > 0.206897 { fz * fz * fz } else { 0.12841854934 * (fz - 0.137931034) };
        let r = x * 3.2406255 - y * 1.537208 - z * 0.4986286;
        let g = -x * 0.9689307 + y * 1.8757561 + z * 0.0415175;
        let b = x * 0.0557101 - y * 0.2040211 + z * 1.0569959;
        [self.compand(r), self.compand(g), self.compand(b)]
    }
}

impl Default for ColorLuts {
    fn default() -> Self {
        Self::new()
    }
}

/// Zero-dependency ICC v2/v4 RGB Matrix/TRC -> sRGB color space converter.
/// Handles wide-gamut profiles (Display P3, Adobe RGB, monitor profiles like DELL UP2516D)
/// embedded in PNG (`iCCP`), JPEG (`APP2`), and WebP (`ICCP`) backdrops.
pub struct IccToSrgb {
    /// 257-entry input TRC LUTs mapping encoded [0, 1] -> linear [0, 1] per channel (R, G, B).
    trc: [[f32; 257]; 3],
    /// Combined 3×3 matrix: source linear RGB -> D50 PCS XYZ -> D65 XYZ -> linear sRGB.
    mat: [[f32; 3]; 3],
}

impl IccToSrgb {
    /// Parse an ICC v2/v4 Matrix/TRC RGB profile. Returns `None` if unsupported, invalid,
    /// or already equivalent to standard sRGB (so callers pay zero pixel-conversion cost).
    pub fn from_bytes(icc: &[u8]) -> Option<Self> {
        if icc.len() < 132 || &icc[16..20] != b"RGB " || &icc[20..24] != b"XYZ " {
            return None;
        }
        let tag_count = u32::from_be_bytes(icc[128..132].try_into().ok()?) as usize;
        let max_tags = tag_count.min(256);
        if icc.len() < 132 + max_tags * 12 {
            return None;
        }

        let mut r_xyz: Option<[f32; 3]> = None;
        let mut g_xyz: Option<[f32; 3]> = None;
        let mut b_xyz: Option<[f32; 3]> = None;
        let mut r_trc: Option<&[u8]> = None;
        let mut g_trc: Option<&[u8]> = None;
        let mut b_trc: Option<&[u8]> = None;

        for i in 0..max_tags {
            let base = 132 + i * 12;
            let sig = &icc[base..base + 4];
            let off = u32::from_be_bytes(icc[base + 4..base + 8].try_into().ok()?) as usize;
            let sz = u32::from_be_bytes(icc[base + 8..base + 12].try_into().ok()?) as usize;
            let end = off.checked_add(sz)?;
            if end > icc.len() {
                continue;
            }
            let data = &icc[off..end];
            match sig {
                b"rXYZ" => r_xyz = parse_icc_xyz(data),
                b"gXYZ" => g_xyz = parse_icc_xyz(data),
                b"bXYZ" => b_xyz = parse_icc_xyz(data),
                b"rTRC" => r_trc = Some(data),
                b"gTRC" => g_trc = Some(data),
                b"bTRC" => b_trc = Some(data),
                _ => {}
            }
        }

        let (rx, gx, bx) = (r_xyz?, g_xyz?, b_xyz?);
        let trc = [
            parse_icc_trc_lut(r_trc?)?,
            parse_icc_trc_lut(g_trc?)?,
            parse_icc_trc_lut(b_trc?)?,
        ];

        // Bradford D50 -> D65 chromatic adaptation matrix
        const D50_TO_D65: [[f32; 3]; 3] = [
            [0.9555766, -0.0230393, 0.0631636],
            [-0.0282895, 1.0099416, 0.0210077],
            [0.0122982, -0.0204830, 1.3299098],
        ];
        // D65 XYZ -> linear sRGB
        const XYZ65_TO_SRGB: [[f32; 3]; 3] = [
            [3.2404542, -1.5371385, -0.4985314],
            [-0.9692660, 1.8760108, 0.0415560],
            [0.0556434, -0.2040259, 1.0572252],
        ];
        // Columns are rXYZ, gXYZ, bXYZ (already adapted to D50 PCS)
        let src_to_d50 = [
            [rx[0], gx[0], bx[0]],
            [rx[1], gx[1], bx[1]],
            [rx[2], gx[2], bx[2]],
        ];
        let d50_to_srgb = mat3_mul(XYZ65_TO_SRGB, D50_TO_D65);
        let mat = mat3_mul(d50_to_srgb, src_to_d50);

        // Fast-path: skip conversion if the profile is already effectively sRGB
        let mut is_identity = true;
        for r in 0..3 {
            for c in 0..3 {
                let expected = if r == c { 1.0 } else { 0.0 };
                if (mat[r][c] - expected).abs() > 0.004 {
                    is_identity = false;
                }
            }
        }
        if is_identity {
            let luts = ColorLuts::new();
            let mut trc_matches_srgb = true;
            for &idx in &[32usize, 64, 128, 192, 224] {
                let srgb_lin = luts.uncompand(idx as f32 / 256.0);
                for ch in 0..3 {
                    if (trc[ch][idx] - srgb_lin).abs() > 0.004 {
                        trc_matches_srgb = false;
                    }
                }
            }
            if trc_matches_srgb {
                return None;
            }
        }

        Some(Self { trc, mat })
    }

    /// Convert an interleaved `f32` RGB buffer (values in `[0, 1]`) in-place to sRGB.
    pub fn convert_rgb_in_place(&self, rgb: &mut [f32]) {
        let luts = ColorLuts::new();
        let m = self.mat;
        for px in rgb.chunks_exact_mut(3) {
            let lr = lookup_trc(&self.trc[0], px[0]);
            let lg = lookup_trc(&self.trc[1], px[1]);
            let lb = lookup_trc(&self.trc[2], px[2]);
            let sr = (m[0][0] * lr + m[0][1] * lg + m[0][2] * lb).clamp(0.0, 1.0);
            let sg = (m[1][0] * lr + m[1][1] * lg + m[1][2] * lb).clamp(0.0, 1.0);
            let sb = (m[2][0] * lr + m[2][1] * lg + m[2][2] * lb).clamp(0.0, 1.0);
            px[0] = luts.compand(sr).clamp(0.0, 1.0);
            px[1] = luts.compand(sg).clamp(0.0, 1.0);
            px[2] = luts.compand(sb).clamp(0.0, 1.0);
        }
    }
}

#[inline(always)]
fn lookup_trc(lut: &[f32; 257], v: f32) -> f32 {
    let x = v.clamp(0.0, 1.0) * 256.0;
    let idx = (x as usize).min(255);
    let frac = x - idx as f32;
    lut[idx] + (lut[idx + 1] - lut[idx]) * frac
}

fn mat3_mul(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut out = [[0.0f32; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    out
}

fn read_s15fixed16(bytes: &[u8]) -> f32 {
    let raw = i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    raw as f32 / 65536.0
}

fn parse_icc_xyz(data: &[u8]) -> Option<[f32; 3]> {
    if data.len() < 20 || &data[0..4] != b"XYZ " {
        return None;
    }
    Some([
        read_s15fixed16(&data[8..12]),
        read_s15fixed16(&data[12..16]),
        read_s15fixed16(&data[16..20]),
    ])
}

fn parse_icc_trc_lut(data: &[u8]) -> Option<[f32; 257]> {
    if data.len() < 12 {
        return None;
    }
    let mut lut = [0.0f32; 257];
    match &data[0..4] {
        b"curv" => {
            let count = u32::from_be_bytes(data[8..12].try_into().ok()?) as usize;
            if count == 0 {
                for i in 0..=256 {
                    lut[i] = i as f32 / 256.0;
                }
                Some(lut)
            } else if count == 1 {
                if data.len() < 14 {
                    return None;
                }
                let gamma = u16::from_be_bytes([data[12], data[13]]) as f32 / 256.0;
                for i in 0..=256 {
                    lut[i] = (i as f32 / 256.0).powf(gamma);
                }
                Some(lut)
            } else {
                let need = 12usize.checked_add(count.checked_mul(2)?)?;
                if data.len() < need {
                    return None;
                }
                let max_idx = (count - 1) as f32;
                for i in 0..=256 {
                    let pos = (i as f32 / 256.0) * max_idx;
                    let i0 = (pos as usize).min(count - 1);
                    let i1 = (i0 + 1).min(count - 1);
                    let frac = pos - i0 as f32;
                    let v0 = u16::from_be_bytes([data[12 + i0 * 2], data[13 + i0 * 2]]) as f32
                        / 65535.0;
                    let v1 = u16::from_be_bytes([data[12 + i1 * 2], data[13 + i1 * 2]]) as f32
                        / 65535.0;
                    lut[i] = v0 + (v1 - v0) * frac;
                }
                Some(lut)
            }
        }
        b"para" => {
            let func_type = u16::from_be_bytes([data[8], data[9]]);
            let param_count: usize = match func_type {
                0 => 1,
                1 => 3,
                2 => 4,
                3 => 5,
                4 => 7,
                _ => return None,
            };
            if data.len() < 12 + param_count * 4 {
                return None;
            }
            let mut p = [0.0f32; 7];
            for k in 0..param_count {
                p[k] = read_s15fixed16(&data[12 + k * 4..16 + k * 4]);
            }
            let (g, a, b, c, d, e, f) = (p[0], p[1], p[2], p[3], p[4], p[5], p[6]);
            for i in 0..=256 {
                let x = i as f32 / 256.0;
                let y = match func_type {
                    0 => x.powf(g),
                    1 => {
                        if a != 0.0 && x >= -b / a {
                            (a * x + b).max(0.0).powf(g)
                        } else {
                            0.0
                        }
                    }
                    2 => {
                        if a != 0.0 && x >= -b / a {
                            (a * x + b).max(0.0).powf(g) + c
                        } else {
                            c
                        }
                    }
                    3 => {
                        if x >= d {
                            (a * x + b).max(0.0).powf(g)
                        } else {
                            c * x
                        }
                    }
                    4 => {
                        if x >= d {
                            (a * x + b).max(0.0).powf(g) + e
                        } else {
                            c * x + f
                        }
                    }
                    _ => x,
                };
                lut[i] = y.clamp(0.0, 1.0);
            }
            Some(lut)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_srgb_lch_roundtrip_accuracy() {
        let luts = ColorLuts::new();
        let mut max_err = 0.0f32;
        for r in (0..=255).step_by(17) {
            for g in (0..=255).step_by(17) {
                for b in (0..=255).step_by(17) {
                    let srgb = [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0];
                    let back = luts.lch_to_srgb(luts.srgb_to_lch(srgb));
                    for c in 0..3 {
                        max_err = max_err.max((back[c] - srgb[c]).abs() * 255.0);
                    }
                }
            }
        }
        assert!(max_err < 0.8, "LCH LUT roundtrip max error too high: {max_err}/255");
    }
}
