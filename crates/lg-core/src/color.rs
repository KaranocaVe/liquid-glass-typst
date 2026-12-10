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
        if a <= 0.0 {
            return 0.0;
        }
        if a >= 1.0 {
            return 1.0;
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
