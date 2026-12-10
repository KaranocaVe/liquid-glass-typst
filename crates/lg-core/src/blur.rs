//! O(1)/px Kovesi 3-pass sliding box blur approximating Gaussian (sigma = radius / 3)
//! with automatic 2× downsampling for large radii, plus an exact separable Gaussian option.

fn box_blur_h(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: usize) {
    if r == 0 {
        dst.copy_from_slice(src);
        return;
    }
    let inv = 1.0 / (2 * r + 1) as f32;
    for y in 0..h {
        let row = y * w;
        let first = row * 3;
        let mut ar = src[first] * (r + 1) as f32;
        let mut ag = src[first + 1] * (r + 1) as f32;
        let mut ab = src[first + 2] * (r + 1) as f32;
        for j in 1..=r {
            let idx = (row + j.min(w - 1)) * 3;
            ar += src[idx];
            ag += src[idx + 1];
            ab += src[idx + 2];
        }
        for x in 0..w {
            if x > 0 {
                let ri = (row + (x + r).min(w - 1)) * 3;
                let li = if x > r { (row + x - r - 1) * 3 } else { first };
                ar += src[ri] - src[li];
                ag += src[ri + 1] - src[li + 1];
                ab += src[ri + 2] - src[li + 2];
            }
            let di = (row + x) * 3;
            dst[di] = ar * inv;
            dst[di + 1] = ag * inv;
            dst[di + 2] = ab * inv;
        }
    }
}

fn box_blur_v(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: usize) {
    if r == 0 {
        dst.copy_from_slice(src);
        return;
    }
    let inv = 1.0 / (2 * r + 1) as f32;
    for x in 0..w {
        let first = x * 3;
        let mut ar = src[first] * (r + 1) as f32;
        let mut ag = src[first + 1] * (r + 1) as f32;
        let mut ab = src[first + 2] * (r + 1) as f32;
        for j in 1..=r {
            let idx = (j.min(h - 1) * w + x) * 3;
            ar += src[idx];
            ag += src[idx + 1];
            ab += src[idx + 2];
        }
        for y in 0..h {
            if y > 0 {
                let ri = ((y + r).min(h - 1) * w + x) * 3;
                let li = if y > r { ((y - r - 1) * w + x) * 3 } else { first };
                ar += src[ri] - src[li];
                ag += src[ri + 1] - src[li + 1];
                ab += src[ri + 2] - src[li + 2];
            }
            let di = (y * w + x) * 3;
            dst[di] = ar * inv;
            dst[di + 1] = ag * inv;
            dst[di + 2] = ab * inv;
        }
    }
}

pub fn blur_fast_3pass(src: &[f32], w: usize, h: usize, blur_radius: u32) -> (Vec<f32>, usize, usize) {
    if blur_radius <= 1 {
        return (src.to_vec(), w, h);
    }
    // For small radii (2..=8), separable exact Gaussian is fast (< 17 taps) and avoids
    // 3-pass box quantization jumps (where blur=2 and blur=3 otherwise collapse identically).
    if blur_radius <= 8 {
        return blur_exact_gaussian(src, w, h, blur_radius);
    }
    let sigma = blur_radius as f32 / 3.0;
    let ds = if blur_radius > 24 && w >= 64 && h >= 64 { 2 } else { 1 };
    let (mut cur, bw, bh, eff_sigma) = if ds == 2 {
        let nw = (w + 1) / 2;
        let nh = (h + 1) / 2;
        let mut down = vec![0.0f32; nw * nh * 3];
        for y in 0..nh {
            let y0 = (y * 2).min(h - 1);
            let y1 = (y * 2 + 1).min(h - 1);
            for x in 0..nw {
                let x0 = (x * 2).min(w - 1);
                let x1 = (x * 2 + 1).min(w - 1);
                let i00 = (y0 * w + x0) * 3;
                let i10 = (y0 * w + x1) * 3;
                let i01 = (y1 * w + x0) * 3;
                let i11 = (y1 * w + x1) * 3;
                let di = (y * nw + x) * 3;
                for c in 0..3 {
                    down[di + c] = 0.25 * (src[i00 + c] + src[i10 + c] + src[i01 + c] + src[i11 + c]);
                }
            }
        }
        (down, nw, nh, sigma * 0.5)
    } else {
        (src.to_vec(), w, h, sigma)
    };

    let w_ideal = ((12.0 * eff_sigma * eff_sigma / 3.0) + 1.0).sqrt();
    let mut wl = w_ideal.floor() as usize;
    if wl % 2 == 0 && wl > 0 {
        wl -= 1;
    }
    let wu = wl + 2;
    let m_ideal = (12.0 * eff_sigma * eff_sigma - 3.0 * (wl * wl) as f32 - 12.0 * wl as f32 - 9.0)
        / (-4.0 * wl as f32 - 4.0);
    let m = m_ideal.round().clamp(0.0, 3.0) as usize;

    let mut tmp = vec![0.0f32; bw * bh * 3];
    for pass in 0..3 {
        let r = (if pass < m { wl } else { wu }) / 2;
        box_blur_h(&cur, &mut tmp, bw, bh, r);
        box_blur_v(&tmp, &mut cur, bw, bh, r);
    }
    (cur, bw, bh)
}

pub fn blur_exact_gaussian(
    src: &[f32],
    w: usize,
    h: usize,
    blur_radius: u32,
) -> (Vec<f32>, usize, usize) {
    if blur_radius <= 1 {
        return (src.to_vec(), w, h);
    }
    let r = blur_radius as usize;
    let sigma = (blur_radius as f32 / 3.0).max(0.001);
    let mut weights = vec![0.0f32; r + 1];
    let mut sum = 0.0f32;
    for i in 0..=r {
        let x = i as f32;
        let g = (-0.5 * (x * x) / (sigma * sigma)).exp();
        weights[i] = g;
        sum += if i == 0 { g } else { 2.0 * g };
    }
    for wv in &mut weights {
        *wv /= sum;
    }

    let mut tmp = vec![0.0f32; w * h * 3];
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let mut ar = src[(row + x) * 3] * weights[0];
            let mut ag = src[(row + x) * 3 + 1] * weights[0];
            let mut ab = src[(row + x) * 3 + 2] * weights[0];
            for i in 1..=r {
                let wt = weights[i];
                let il = (row + x.saturating_sub(i)) * 3;
                let ir = (row + (x + i).min(w - 1)) * 3;
                ar += (src[il] + src[ir]) * wt;
                ag += (src[il + 1] + src[ir + 1]) * wt;
                ab += (src[il + 2] + src[ir + 2]) * wt;
            }
            let di = (row + x) * 3;
            tmp[di] = ar;
            tmp[di + 1] = ag;
            tmp[di + 2] = ab;
        }
    }

    let mut dst = vec![0.0f32; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let mut ar = tmp[(y * w + x) * 3] * weights[0];
            let mut ag = tmp[(y * w + x) * 3 + 1] * weights[0];
            let mut ab = tmp[(y * w + x) * 3 + 2] * weights[0];
            for i in 1..=r {
                let wt = weights[i];
                let il = (y.saturating_sub(i) * w + x) * 3;
                let ir = ((y + i).min(h - 1) * w + x) * 3;
                ar += (tmp[il] + tmp[ir]) * wt;
                ag += (tmp[il + 1] + tmp[ir + 1]) * wt;
                ab += (tmp[il + 2] + tmp[ir + 2]) * wt;
            }
            let di = (y * w + x) * 3;
            dst[di] = ar;
            dst[di + 1] = ag;
            dst[di + 2] = ab;
        }
    }
    (dst, w, h)
}
