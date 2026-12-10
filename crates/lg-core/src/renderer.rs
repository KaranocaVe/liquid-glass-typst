//! Full 1:1 liquid-glass-studio optical compositing pipeline.
//! Supports single-shape fast symmetric path (with optional filterless PDF vector G² clipPath)
//! and arbitrary N-shape `smin` liquid fusion groups.

use std::f32::consts::PI;

use crate::backdrop::{sample_bilinear_rgb, Backdrop, BackdropSource};
use crate::blur::{blur_exact_gaussian, blur_fast_3pass};
use crate::color::ColorLuts;
use crate::geometry::{
    build_exact_svg_clip_path, build_rectangle_contour, build_smooth_corners,
    continuous_rounded_rect_sdf, double_phase, rectangle_contour_phase, safe_asin, smin,
    smin_blend_weight, smoothstep, vec2_to_angle,
};
use crate::params::{EdgeMode, GlassParams, ShapeKind, ShapeSpec};
use crate::png_fast::{base64_encode, encode_rgba_stored_png};

const N_R: f32 = 0.98;
const N_G: f32 = 1.00;
const N_B: f32 = 1.02;

struct PreparedShape {
    spec: ShapeSpec,
    /// Center in physical bottom-up pixels
    cx_px: f32,
    cy_px: f32,
    /// Normalized dimensions (divided by canvas height `hf`)
    hw_norm: f32,
    hh_norm: f32,
    rad_norm: f32,
    corner_h: [f32; 4],
    corner_v: [f32; 4],
    contour: Vec<[f32; 4]>,
    circle_r_logical: f32,
}

impl PreparedShape {
    fn new(spec: &ShapeSpec, hf: f32, dpr: f32) -> Self {
        let inv_hf = 1.0 / hf;
        let cx_px = spec.cx * dpr;
        let cy_px = hf - spec.cy * dpr; // convert top-down logical Y to bottom-up physical Y
        let clamped_r = spec.radius.min(spec.width * 0.5).min(spec.height * 0.5).max(0.0);
        let (corner_h, corner_v) = if spec.kind == ShapeKind::Rect {
            build_smooth_corners(spec.width, spec.height, clamped_r, spec.smoothing)
        } else {
            ([0.0; 4], [0.0; 4])
        };
        let contour = if spec.kind == ShapeKind::Rect {
            build_rectangle_contour(spec.width, spec.height, clamped_r, spec.smoothing)
        } else {
            Vec::new()
        };
        let circle_r_logical = spec.width.min(spec.height) * 0.5;
        Self {
            spec: *spec,
            cx_px,
            cy_px,
            hw_norm: spec.width * 0.5 * dpr * inv_hf,
            hh_norm: spec.height * 0.5 * dpr * inv_hf,
            rad_norm: clamped_r * dpr * inv_hf,
            corner_h,
            corner_v,
            contour,
            circle_r_logical,
        }
    }

    #[inline(always)]
    fn eval_sdf(&self, px_norm: f32, py_norm: f32, inv_hf: f32) -> f32 {
        let lx = px_norm - self.cx_px * inv_hf;
        let ly = py_norm - self.cy_px * inv_hf;
        match self.spec.kind {
            ShapeKind::Circle => lx.hypot(ly) - self.hw_norm.min(self.hh_norm),
            ShapeKind::Rect => {
                let ax = lx.abs();
                let ay = ly.abs();
                let box_d = (ax - self.hw_norm).max(ay - self.hh_norm);
                if box_d > self.rad_norm * 2.5 + 0.08 {
                    let ox = (ax - self.hw_norm + self.rad_norm).max(0.0);
                    let oy = (ay - self.hh_norm + self.rad_norm).max(0.0);
                    return ox.hypot(oy) - self.rad_norm;
                }
                continuous_rounded_rect_sdf(
                    lx,
                    ly,
                    self.hw_norm,
                    self.hh_norm,
                    self.rad_norm,
                    self.corner_h,
                    self.corner_v,
                )
            }
        }
    }

    #[inline(always)]
    fn eval_phase(&self, fx: f32, fy: f32, dpr: f32) -> ([f32; 2], f32) {
        let lx = (fx - self.cx_px) / dpr;
        let ly = (fy - self.cy_px) / dpr;
        match self.spec.kind {
            ShapeKind::Circle => (
                double_phase(lx, ly, lx * lx + ly * ly),
                2.0 / (PI * self.circle_r_logical.max(1.0)),
            ),
            ShapeKind::Rect => (
                rectangle_contour_phase(lx, ly, &self.contour),
                self.contour.first().map_or(0.01, |c| c[3]),
            ),
        }
    }
}

/// Convenience wrapper for a single glass shape (supports both VectorClip and Raster modes).
pub fn render_card(params: &GlassParams, shape: &ShapeSpec, backdrop: Option<&Backdrop>) -> Vec<u8> {
    render_group(params, &[*shape], backdrop)
}

/// Renders one or more shapes (fused via `smin` when `shapes.len() > 1`) into either:
/// - Stored-block RGBA PNG (`EdgeMode::Raster` or `shapes.len() > 1`), or
/// - Filterless PDF-compatible vector G² clipPath SVG (`EdgeMode::VectorClip` and `shapes.len() == 1`).
pub fn render_group(
    p: &GlassParams,
    shapes: &[ShapeSpec],
    backdrop: Option<&Backdrop>,
) -> Vec<u8> {
    assert!(!shapes.is_empty(), "render_group requires at least one shape");

    let w = p.canvas_w as usize;
    let h = p.canvas_h as usize;
    let wf = w as f32;
    let hf = h as f32;
    let dpr = p.dpr;
    let res1x_x = wf / dpr;
    let res1x_y = hf / dpr;
    let inv_hf = 1.0 / hf;

    let use_page_roi = p.page_w > 0.0 && p.page_h > 0.0 && p.roi_w > 0.0 && p.roi_h > 0.0;
    let aspect = if use_page_roi { p.page_w / p.page_h } else { wf / hf };
    let clip_vector_svg = p.edge_mode == EdgeMode::VectorClip && shapes.len() == 1;

    let prepared: Vec<PreparedShape> = shapes.iter().map(|s| PreparedShape::new(s, hf, dpr)).collect();
    let n_shapes = prepared.len();

    // 1. Precompute per-shape SDFs and merged `smin` field ONCE (eliminates 9x redundant GPU SDF calls!)
    let mut shape_sdfs: Vec<Vec<f32>> = vec![vec![0.0f32; w * h]; n_shapes];
    let mut merged_buf = vec![0.0f32; w * h];

    let can_mirror = n_shapes == 1
        && (prepared[0].cx_px - wf * 0.5).abs() < 0.05
        && (prepared[0].cy_px - hf * 0.5).abs() < 0.05;

    if can_mirror {
        // 4-quadrant mirror symmetry cuts SDF compute by another 4x!
        let s0 = &prepared[0];
        let half_w = (w + 1) / 2;
        let half_h = (h + 1) / 2;
        let sdf0 = &mut shape_sdfs[0];
        for y in 0..half_h {
            let py_norm = (y as f32 + 0.5) * inv_hf;
            let my = h - 1 - y;
            for x in 0..half_w {
                let px_norm = (x as f32 + 0.5) * inv_hf;
                let d = s0.eval_sdf(px_norm, py_norm, inv_hf);
                let mx = w - 1 - x;
                sdf0[y * w + x] = d;
                sdf0[y * w + mx] = d;
                sdf0[my * w + x] = d;
                sdf0[my * w + mx] = d;
                merged_buf[y * w + x] = d;
                merged_buf[y * w + mx] = d;
                merged_buf[my * w + x] = d;
                merged_buf[my * w + mx] = d;
            }
        }
    } else {
        for y in 0..h {
            let py_norm = (y as f32 + 0.5) * inv_hf;
            let row = y * w;
            for x in 0..w {
                let px_norm = (x as f32 + 0.5) * inv_hf;
                let d0 = prepared[0].eval_sdf(px_norm, py_norm, inv_hf);
                shape_sdfs[0][row + x] = d0;
                let mut acc = d0;
                for k in 1..n_shapes {
                    let dk = prepared[k].eval_sdf(px_norm, py_norm, inv_hf);
                    shape_sdfs[k][row + x] = dk;
                    acc = smin(acc, dk, p.merge_rate);
                }
                merged_buf[row + x] = acc;
            }
        }
    }

    // 2. Sample backdrop into ROI bg_buf
    let fallback_bg = Backdrop { source: BackdropSource::Grid };
    let bd = backdrop.unwrap_or(&fallback_bg);
    let mut bg_buf = vec![0.0f32; w * h * 3];

    // Shadow offset: +shadow_dx moves shadow right, +shadow_dy moves shadow down (Typst Y-down).
    // In bottom-up pixel coords, shifting shadow down means sampling SDF shifted UP (+y).
    let shadow_shift_x = (p.shadow_dx * dpr).round() as isize;
    let shadow_shift_y = (-p.shadow_dy * dpr).round() as isize;
    let shadow_k = -1.0 / p.shadow_expand * res1x_y;
    let shadow_scale = 0.6 * p.shadow_factor;

    for y in 0..h {
        let v_uv = (y as f32 + 0.5) / hf;
        let row = y * w;
        let sy = (y as isize - shadow_shift_y).clamp(0, (h - 1) as isize) as usize;
        let (v_page, py_1x) = if use_page_roi {
            let y_top_pt = p.roi_y + p.roi_h - (y as f32 + 0.5) / hf * p.roi_h;
            (1.0 - y_top_pt / p.page_h, p.page_h - y_top_pt)
        } else {
            (v_uv, (y as f32 + 0.5) / dpr)
        };
        for x in 0..w {
            let u_uv = (x as f32 + 0.5) / wf;
            let (u_page, px_1x) = if use_page_roi {
                let x_pt = p.roi_x + (x as f32 + 0.5) / wf * p.roi_w;
                (x_pt / p.page_w, x_pt)
            } else {
                (u_uv, (x as f32 + 0.5) / dpr)
            };
            let mut rgb = bd.sample(u_page, v_page, px_1x, py_1x, aspect);
            if !p.transparent_exterior && !clip_vector_svg {
                let sx = (x as isize - shadow_shift_x).clamp(0, (w - 1) as isize) as usize;
                let sm = merged_buf[sy * w + sx];
                let sh = (shadow_k * sm.abs()).exp() * shadow_scale;
                rgb[0] -= sh;
                rgb[1] -= sh;
                rgb[2] -= sh;
            }
            let di = (row + x) * 3;
            bg_buf[di] = rgb[0];
            bg_buf[di + 1] = rgb[1];
            bg_buf[di + 2] = rgb[2];
        }
    }

    // 3. Blur pass (O(1) 3-pass sliding box by default, exact Gaussian optional)
    let (blur_buf, bw, bh) = if p.exact_gaussian {
        blur_exact_gaussian(&bg_buf, w, h, p.blur_radius)
    } else {
        blur_fast_3pass(&bg_buf, w, h, p.blur_radius)
    };

    // 4. Main optical pass (1:1 STEP == 9)
    let luts = ColorLuts::new();
    let mut out_rgba = vec![0u8; w * h * 4];
    let mut shadow_rgba = if clip_vector_svg { vec![0u8; w * h * 4] } else { Vec::new() };

    let glare_rad = p.glare_angle_deg * PI / 180.0;
    let glare_dir_x = (2.0 * glare_rad).cos();
    let glare_dir_y = -(2.0 * glare_rad).sin();
    let edge_softness = p.dark_edge_softness.max(0.5 / dpr);
    let dark_edge_band = p.dark_edge_width + edge_softness + 2.0 / dpr;
    let dark_edge_active = p.dark_edge_width > 0.0 && p.dark_edge_factor > 0.0;
    let aspect_scale_x = hf / (res1x_x * dpr);
    let tint = p.tint;

    let fresnel_coeff = res1x_y / 1500.0 * (500.0 / p.fresnel_range).powi(2);
    let glare_coeff = res1x_y / 1500.0 * (500.0 / p.glare_range).powi(2);
    let fresnel_base_rgb = [
        1.0 * (1.0 - tint[3] * 0.5) + tint[0] * tint[3] * 0.5,
        1.0 * (1.0 - tint[3] * 0.5) + tint[1] * tint[3] * 0.5,
        1.0 * (1.0 - tint[3] * 0.5) + tint[2] * tint[3] * 0.5,
    ];
    let fresnel_base_lch = luts.srgb_to_lch(fresnel_base_rgb);

    // Extend opaque optical pixels slightly past merged=0 in VectorClip mode so the vector
    // clipPath slices cleanly through opaque glass with zero halo or fringing.
    let glass_cutoff = if clip_vector_svg { 0.02 } else { 0.005 };
    let taper_px = (12.0 * dpr).max(8.0);

    for y in 0..h {
        let dst_y = h - 1 - y; // PNG is top-down
        let v_uv = (y as f32 + 0.5) / hf;
        let row = y * w;
        let ym1 = y.saturating_sub(1);
        let yp1 = (y + 1).min(h - 1);
        let sy = (y as isize - shadow_shift_y).clamp(0, (h - 1) as isize) as usize;
        let edge_y = y.min(h - 1 - y);

        for x in 0..w {
            let merged = merged_buf[row + x];
            let oi = (dst_y * w + x) * 4;
            let edge_px = edge_y.min(x.min(w - 1 - x)) as f32;
            let border_taper = if p.transparent_exterior || clip_vector_svg {
                smoothstep(0.0, taper_px, edge_px)
            } else {
                1.0
            };

            if clip_vector_svg {
                let sx = (x as isize - shadow_shift_x).clamp(0, (w - 1) as isize) as usize;
                let sm = merged_buf[sy * w + sx];
                let sh = ((shadow_k * sm.abs()).exp() * shadow_scale * border_taper).clamp(0.0, 1.0);
                shadow_rgba[oi + 3] = (sh * 255.0 + 0.5) as u8;
            }

            // Fast path 1: exterior
            if merged >= glass_cutoff {
                if p.transparent_exterior && !clip_vector_svg {
                    let sx = (x as isize - shadow_shift_x).clamp(0, (w - 1) as isize) as usize;
                    let sm = merged_buf[sy * w + sx];
                    let sh = ((shadow_k * sm.abs()).exp() * shadow_scale * border_taper).clamp(0.0, 1.0);
                    out_rgba[oi + 3] = (sh * 255.0 + 0.5) as u8;
                } else if !clip_vector_svg {
                    let bi = (row + x) * 3;
                    out_rgba[oi] = (bg_buf[bi].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    out_rgba[oi + 1] = (bg_buf[bi + 1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    out_rgba[oi + 2] = (bg_buf[bi + 2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    out_rgba[oi + 3] = 255;
                }
                continue;
            }

            let u_uv = (x as f32 + 0.5) / wf;
            let xm1 = x.saturating_sub(1);
            let xp1 = (x + 1).min(w - 1);
            let nmerged = -(merged * res1x_y);

            // Fast path 2: deep interior (outside bevel & dark-edge rim)
            if nmerged >= p.ref_thickness && nmerged >= dark_edge_band {
                let mut col = if bw == w && bh == h {
                    let bi = (row + x) * 3;
                    [blur_buf[bi], blur_buf[bi + 1], blur_buf[bi + 2]]
                } else {
                    sample_bilinear_rgb(&blur_buf, bw, bh, u_uv, v_uv)
                };
                let tm = tint[3] * 0.8;
                col[0] = col[0] * (1.0 - tm) + tint[0] * tm;
                col[1] = col[1] * (1.0 - tm) + tint[1] * tm;
                col[2] = col[2] * (1.0 - tm) + tint[2] * tm;
                out_rgba[oi] = (col[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                out_rgba[oi + 1] = (col[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                out_rgba[oi + 2] = (col[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                out_rgba[oi + 3] = 255;
                continue;
            }

            // Full optical rim path
            let gx = 0.5 * (merged_buf[row + xp1] - merged_buf[row + xm1]);
            let gy = 0.5 * (merged_buf[yp1 * w + x] - merged_buf[ym1 * w + x]);
            let sdf_grad = gx.hypot(gy).max(1e-6);
            let inside_dist = (-merged / (sdf_grad * dpr)).max(0.0);

            // iOS 27 contour-based dark edges (supports N-shape smooth-union phase folding!)
            let mut dark_edge_opacity = 0.0f32;
            if dark_edge_active && (merged.abs() / (sdf_grad * dpr)) < dark_edge_band {
                let fx = x as f32 + 0.5;
                let fy = y as f32 + 0.5;

                let (mut arc_phase, mut arc_rate) = prepared[0].eval_phase(fx, fy, dpr);
                let mut g_acc_x = 0.5 * (shape_sdfs[0][row + xp1] - shape_sdfs[0][row + xm1]);
                let mut g_acc_y = 0.5 * (shape_sdfs[0][yp1 * w + x] - shape_sdfs[0][ym1 * w + x]);
                let mut ref_len = g_acc_x.hypot(g_acc_y);
                let mut d_acc = shape_sdfs[0][row + x];

                for k in 1..n_shapes {
                    let dk = shape_sdfs[k][row + x];
                    let w_prev = smin_blend_weight(d_acc, dk, p.merge_rate);
                    let w_new = 1.0 - w_prev;
                    if w_new > 1e-4 {
                        let (pk, rk) = prepared[k].eval_phase(fx, fy, dpr);
                        arc_phase[0] = arc_phase[0] * w_prev + pk[0] * w_new;
                        arc_phase[1] = arc_phase[1] * w_prev + pk[1] * w_new;
                        arc_rate = arc_rate * w_prev + rk * w_new;

                        let gkx = 0.5 * (shape_sdfs[k][row + xp1] - shape_sdfs[k][row + xm1]);
                        let gky = 0.5 * (shape_sdfs[k][yp1 * w + x] - shape_sdfs[k][ym1 * w + x]);
                        g_acc_x = g_acc_x * w_prev + gkx * w_new;
                        g_acc_y = g_acc_y * w_prev + gky * w_new;
                        ref_len = ref_len * w_prev + gkx.hypot(gky) * w_new;
                    }
                    d_acc = smin(d_acc, dk, p.merge_rate);
                }

                let phys = double_phase(g_acc_x, g_acc_y, ref_len * ref_len);
                let lm = p.dark_edge_lighting;
                let phx = arc_phase[0] * (1.0 - lm) + phys[0] * lm;
                let phy = arc_phase[1] * (1.0 - lm) + phys[1] * lm;
                let sig = phx * glare_dir_x + phy * glare_dir_y;
                let progress = sig.clamp(-1.0, 1.0).acos() / PI;
                let cov = p.dark_edge_range;
                let fade = cov * p.dark_edge_fade;
                let aa = (arc_rate / dpr).max(1e-5);
                let rim_shade = if cov >= 1e-5 {
                    1.0 - smoothstep((cov - fade.max(aa)).max(0.0), cov.max(1e-5), progress)
                } else {
                    0.0
                };
                if p.dark_edge_width >= 1e-4 {
                    dark_edge_opacity = p.dark_edge_factor
                        * rim_shade
                        * (1.0
                            - smoothstep(
                                (p.dark_edge_width - edge_softness).max(0.0),
                                p.dark_edge_width + edge_softness,
                                inside_dist,
                            ));
                }
            }

            // Snell refraction & chromatic dispersion
            let x_r_ratio = 1.0 - nmerged / p.ref_thickness;
            let theta_i = safe_asin(x_r_ratio * x_r_ratio);
            let theta_t = safe_asin((1.0 / p.ref_factor) * theta_i.sin());
            let mut edge_factor = -(theta_t - theta_i).tan();
            if nmerged >= p.ref_thickness {
                edge_factor = 0.0;
            }

            let mut out_rgb = if edge_factor <= 0.0 {
                let mut col = if bw == w && bh == h {
                    let bi = (row + x) * 3;
                    [blur_buf[bi], blur_buf[bi + 1], blur_buf[bi + 2]]
                } else {
                    sample_bilinear_rgb(&blur_buf, bw, bh, u_uv, v_uv)
                };
                let tm = tint[3] * 0.8;
                col[0] = col[0] * (1.0 - tm) + tint[0] * tm;
                col[1] = col[1] * (1.0 - tm) + tint[1] * tm;
                col[2] = col[2] * (1.0 - tm) + tint[2] * tm;
                col
            } else {
                let edge_h = nmerged / p.ref_thickness;
                let nx = gx * 1414.213562;
                let ny = gy * 1414.213562;
                let normal_len = nx.hypot(ny);

                let off_x = -nx * edge_factor * p.ref_distance * dpr * aspect_scale_x;
                let off_y = -ny * edge_factor * p.ref_distance * dpr;
                let mix_rate = if p.blur_edge { 1.0 } else { edge_h };
                let f = p.ref_dispersion;
                let sr = 1.0 - (N_R - 1.0) * f;
                let sg = 1.0 - (N_G - 1.0) * f;
                let sb = 1.0 - (N_B - 1.0) * f;

                let bg_r = sample_bilinear_rgb(&bg_buf, w, h, u_uv + off_x * sr, v_uv + off_y * sr)[0];
                let bg_g = sample_bilinear_rgb(&bg_buf, w, h, u_uv + off_x * sg, v_uv + off_y * sg)[1];
                let bg_b = sample_bilinear_rgb(&bg_buf, w, h, u_uv + off_x * sb, v_uv + off_y * sb)[2];
                let bl_r = sample_bilinear_rgb(&blur_buf, bw, bh, u_uv + off_x * sr, v_uv + off_y * sr)[0];
                let bl_g = sample_bilinear_rgb(&blur_buf, bw, bh, u_uv + off_x * sg, v_uv + off_y * sg)[1];
                let bl_b = sample_bilinear_rgb(&blur_buf, bw, bh, u_uv + off_x * sb, v_uv + off_y * sb)[2];

                let disp_rgb = [
                    bg_r * (1.0 - mix_rate) + bl_r * mix_rate,
                    bg_g * (1.0 - mix_rate) + bl_g * mix_rate,
                    bg_b * (1.0 - mix_rate) + bl_b * mix_rate,
                ];
                let tm = tint[3] * 0.8;
                let mut col = [
                    disp_rgb[0] * (1.0 - tm) + tint[0] * tm,
                    disp_rgb[1] * (1.0 - tm) + tint[1] * tm,
                    disp_rgb[2] * (1.0 - tm) + tint[2] * tm,
                ];

                // CIE LCH Fresnel
                let fresnel_base = 1.0 + merged * fresnel_coeff + p.fresnel_hardness;
                let fresnel_factor = if fresnel_base > 0.0 { fresnel_base.powi(5).min(1.0) } else { 0.0 };
                let fw = fresnel_factor * p.fresnel_factor * 0.7 * normal_len;
                if fw > 1e-4 {
                    let mut flch = fresnel_base_lch;
                    flch[0] = (flch[0] + 20.0 * fresnel_factor * p.fresnel_factor).clamp(0.0, 100.0);
                    let frgb = luts.lch_to_srgb(flch);
                    col[0] = col[0] * (1.0 - fw) + frgb[0] * fw;
                    col[1] = col[1] * (1.0 - fw) + frgb[1] * fw;
                    col[2] = col[2] * (1.0 - fw) + frgb[2] * fw;
                }

                // CIE LCH Dual-lobe Directional Glare
                let glare_base = 1.0 + merged * glare_coeff + p.glare_hardness;
                let glare_geo = if glare_base > 0.0 { glare_base.powi(5).min(1.0) } else { 0.0 };
                if glare_geo > 1e-4 && p.glare_factor > 1e-4 {
                    let (nnx, nny) = if normal_len > 1e-8 {
                        (nx / normal_len, ny / normal_len)
                    } else {
                        (0.0, 0.0)
                    };
                    let ga = (vec2_to_angle(nnx, nny) - PI * 0.25 + glare_rad) * 2.0;
                    let farside = (ga > PI * 1.5 && ga < PI * 3.5) || ga < -PI * 0.5;
                    let side_f = if farside { 1.2 * p.glare_opposite } else { 1.2 };
                    let ga_raw = (0.5 + ga.sin() * 0.5) * side_f * p.glare_factor;
                    let ga_f = if ga_raw > 0.0 {
                        ga_raw.powf(0.1 + p.glare_convergence * 2.0).min(1.0)
                    } else {
                        0.0
                    };
                    let gw = ga_f * glare_geo * normal_len;
                    if gw > 1e-4 {
                        let gmix = [
                            disp_rgb[0] * (1.0 - tint[3] * 0.5) + tint[0] * tint[3] * 0.5,
                            disp_rgb[1] * (1.0 - tint[3] * 0.5) + tint[1] * tint[3] * 0.5,
                            disp_rgb[2] * (1.0 - tint[3] * 0.5) + tint[2] * tint[3] * 0.5,
                        ];
                        let mut glch = luts.srgb_to_lch(gmix);
                        glch[0] = (glch[0] + 150.0 * ga_f * glare_geo).clamp(0.0, 120.0);
                        glch[1] += 30.0 * ga_f * glare_geo;
                        let grgb = luts.lch_to_srgb(glch);
                        col[0] = col[0] * (1.0 - gw) + grgb[0] * gw;
                        col[1] = col[1] * (1.0 - gw) + grgb[1] * gw;
                        col[2] = col[2] * (1.0 - gw) + grgb[2] * gw;
                    }
                }
                col
            };

            let keep = 1.0 - dark_edge_opacity;
            out_rgb[0] *= keep;
            out_rgb[1] *= keep;
            out_rgb[2] *= keep;

            if clip_vector_svg {
                out_rgba[oi] = (out_rgb[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                out_rgba[oi + 1] = (out_rgb[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                out_rgba[oi + 2] = (out_rgb[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                out_rgba[oi + 3] = 255;
            } else {
                let out_t = smoothstep(-0.001, 0.001, merged);
                if p.transparent_exterior {
                    let sx = (x as isize - shadow_shift_x).clamp(0, (w - 1) as isize) as usize;
                    let sm = merged_buf[sy * w + sx];
                    let sh =
                        ((shadow_k * sm.abs()).exp() * shadow_scale * border_taper).clamp(0.0, 1.0);
                    let a = (1.0 - out_t) + out_t * sh;
                    let inv_a = if a > 1e-6 { (1.0 - out_t) / a } else { 0.0 };
                    out_rgba[oi] = ((out_rgb[0] * inv_a).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    out_rgba[oi + 1] = ((out_rgb[1] * inv_a).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    out_rgba[oi + 2] = ((out_rgb[2] * inv_a).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    out_rgba[oi + 3] = (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                } else {
                    let bi = (row + x) * 3;
                    let r = out_rgb[0] * (1.0 - out_t) + bg_buf[bi] * out_t;
                    let g = out_rgb[1] * (1.0 - out_t) + bg_buf[bi + 1] * out_t;
                    let b = out_rgb[2] * (1.0 - out_t) + bg_buf[bi + 2] * out_t;
                    out_rgba[oi] = (r.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    out_rgba[oi + 1] = (g.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    out_rgba[oi + 2] = (b.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    out_rgba[oi + 3] = 255;
                }
            }
        }
    }

    if clip_vector_svg {
        let glass_png = encode_rgba_stored_png(p.canvas_w, p.canvas_h, &out_rgba);
        let shadow_png = encode_rgba_stored_png(p.canvas_w, p.canvas_h, &shadow_rgba);
        let glass_b64 = base64_encode(&glass_png);
        let shadow_b64 = base64_encode(&shadow_png);
        let path_d = build_exact_svg_clip_path(&shapes[0], dpr);
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs><clipPath id="c"><path d="{path_d}"/></clipPath></defs><image xlink:href="data:image/png;base64,{shadow_b64}" x="0" y="0" width="{w}" height="{h}" preserveAspectRatio="none"/><image xlink:href="data:image/png;base64,{glass_b64}" x="0" y="0" width="{w}" height="{h}" preserveAspectRatio="none" clip-path="url(#c)"/></svg>"#
        );
        svg.into_bytes()
    } else {
        encode_rgba_stored_png(p.canvas_w, p.canvas_h, &out_rgba)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FitMode;

    #[test]
    fn test_render_single_and_smin_group_and_vector_clip() {
        let mut p = GlassParams::default();
        p.canvas_w = 160;
        p.canvas_h = 100;
        p.dpr = 1.0;
        p.edge_mode = EdgeMode::VectorClip;

        let rect = ShapeSpec {
            kind: ShapeKind::Rect,
            cx: 80.0,
            cy: 50.0,
            width: 100.0,
            height: 60.0,
            radius: 18.0,
            smoothing: 1.0,
        };
        let svg_bytes = render_card(&p, &rect, None);
        let svg_str = std::str::from_utf8(&svg_bytes).expect("vector clip must emit UTF-8 SVG");
        assert!(svg_str.contains("<clipPath id=\"c\">"));
        assert!(svg_str.contains("data:image/png;base64,"));

        // Multi-shape smin group forces raster PNG output
        let circle = ShapeSpec {
            kind: ShapeKind::Circle,
            cx: 45.0,
            cy: 50.0,
            width: 50.0,
            height: 50.0,
            radius: 25.0,
            smoothing: 1.0,
        };
        let png_bytes = render_group(&p, &[circle, rect], None);
        assert!(png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    }

    #[test]
    fn test_webp_backdrop_decode_if_asset_present() {
        let path = "/Users/karanocave/Code/liquid-glass-studio/src/assets/bg-tahoe-light.webp";
        if let Ok(bytes) = std::fs::read(path) {
            let bd = Backdrop::from_image_bytes(&bytes, FitMode::Cover).expect("WebP decode");
            let rgb = bd.sample(0.5, 0.5, 100.0, 100.0, 1.0);
            assert!(rgb[0] >= 0.0 && rgb[0] <= 1.0);
        }
    }
}
