//! G² continuous-curvature rounded rectangle geometry, exact Euclidean SDF
//! (with the circular-arc antipodal cone bug fixed), adaptive contour sampling,
//! and exact analytic SVG clipPath generation.

use std::f32::consts::PI;
use std::fmt::Write;

use crate::params::{ShapeKind, ShapeSpec};

pub const MAX_CONTOUR_POINTS: usize = 128;

/// Unit-radius cubic Bézier transition parameters: `[b, c, d, extra_extent]`.
/// Control points: `P0=(0,0), P1=(2b,0), P2=(3b,0), P3=(3b+c, d)`.
/// Curvature starts at 0 (matching straight edge) and ends at 1 (matching unit circle).
pub fn transition(angle: f32) -> [f32; 4] {
    if angle < 1e-4 {
        return [0.0; 4];
    }
    let sine = angle.sin();
    let s2 = (angle * 0.5).sin();
    let d = 2.0 * s2 * s2;
    let c = d / angle.tan();
    let b = 3.0 * d * d / (2.0 * sine * sine * sine);
    [b, c, d, 3.0 * b + c - sine]
}

pub fn fit_transition(smoothing: f32, available: f32) -> [f32; 4] {
    let mut low = 0.0f32;
    let mut high = smoothing.clamp(0.0, 1.0) * PI * 0.25;
    if transition(high)[3] <= available {
        return transition(high);
    }
    for _ in 0..32 {
        let mid = 0.5 * (low + high);
        if transition(mid)[3] > available {
            high = mid;
        } else {
            low = mid;
        }
    }
    transition(low)
}

pub fn build_smooth_corners(w: f32, h: f32, radius: f32, smoothing: f32) -> ([f32; 4], [f32; 4]) {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    let horiz = fit_transition(
        smoothing,
        if r > 0.0 { (w * 0.5 / r - 1.0).max(0.0) } else { 0.0 },
    );
    let vert = fit_transition(
        smoothing,
        if r > 0.0 { (h * 0.5 / r - 1.0).max(0.0) } else { 0.0 },
    );
    (horiz, vert)
}

#[inline(always)]
pub fn transition_position(t: f32, k: [f32; 4]) -> [f32; 2] {
    let t2 = t * t;
    let t3 = t2 * t;
    [k[0] * (6.0 * t - 3.0 * t2) + k[1] * t3, k[2] * t3]
}

#[inline(always)]
pub fn transition_tangent(t: f32, k: [f32; 4]) -> [f32; 2] {
    let t2 = t * t;
    [6.0 * k[0] * (1.0 - t) + 3.0 * k[1] * t2, 3.0 * k[2] * t2]
}

/// Adaptive closed perimeter polyline in local logical coordinates (up to 128 vertices).
/// Each entry stores `[x, y, unwrapped_perimeter_fraction, 1.0 / quarter_length]`.
pub fn build_rectangle_contour(w: f32, h: f32, radius: f32, smoothing: f32) -> Vec<[f32; 4]> {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    let hw = w * 0.5;
    let hh = h * 0.5;
    let mut raw: Vec<[f32; 2]> = Vec::with_capacity(200);
    if r == 0.0 {
        raw.push([hw, 0.0]);
        raw.push([hw, hh]);
        raw.push([0.0, hh]);
    } else {
        let (top, side) = build_smooth_corners(w, h, r, smoothing);
        raw.push([hw, 0.0]);
        raw.push([hw, (hh - r * (1.0 + side[3])).max(0.0)]);
        if side[2] > 0.0 {
            for i in 1..=64 {
                let [x, y] = transition_position(i as f32 / 64.0, side);
                raw.push([hw - r * y, hh - r * (1.0 + side[3]) + r * x]);
            }
        }
        let from = if side[2] > 0.0 { side[2].atan2(side[1]) } else { 0.0 };
        let to = PI * 0.5 - if top[2] > 0.0 { top[2].atan2(top[1]) } else { 0.0 };
        for i in 0..=64 {
            let angle = from + (to - from) * (i as f32 / 64.0);
            raw.push([hw - r + r * angle.cos(), hh - r + r * angle.sin()]);
        }
        if top[2] > 0.0 {
            for i in (0..=63).rev() {
                let [x, y] = transition_position(i as f32 / 64.0, top);
                raw.push([hw - r * (1.0 + top[3]) + r * x, hh - r * y]);
            }
        }
        raw.push([0.0, hh]);
    }

    let mut samples: Vec<(f32, f32, f32)> = vec![(hw, 0.0, 0.0)];
    for [x, y] in raw {
        let prev = *samples.last().unwrap();
        let dist = (x - prev.0).hypot(y - prev.1);
        if dist > 1e-6 {
            samples.push((x, y, prev.2 + dist));
        }
    }
    let quarter_len = samples.last().unwrap().2.max(1e-6);

    #[derive(Clone, Copy)]
    struct Piece {
        a: usize,
        b: usize,
        split: usize,
        error: f32,
    }
    let fit = |a: usize, b: usize| -> Piece {
        let start = samples[a];
        let end = samples[b];
        let mut error = 0.0f32;
        let mut split = a;
        let denom = (end.2 - start.2).max(1e-12);
        for i in (a + 1)..b {
            let p = samples[i];
            let t = (p.2 - start.2) / denom;
            let dev = (p.0 - start.0 - (end.0 - start.0) * t)
                .hypot(p.1 - start.1 - (end.1 - start.1) * t);
            if dev > error {
                error = dev;
                split = i;
            }
        }
        Piece { a, b, split, error }
    };

    let mut pieces = vec![fit(0, samples.len() - 1)];
    while pieces.len() < MAX_CONTOUR_POINTS / 4 {
        let mut worst: Option<usize> = None;
        for (i, p) in pieces.iter().enumerate() {
            if p.error > 0.1 && worst.map_or(true, |wi| p.error > pieces[wi].error) {
                worst = Some(i);
            }
        }
        let Some(wi) = worst else { break };
        let p = pieces[wi];
        pieces.splice(wi..=wi, [fit(p.a, p.split), fit(p.split, p.b)]);
    }

    let mut quarter: Vec<(f32, f32, f32)> = pieces.iter().map(|p| samples[p.a]).collect();
    quarter.push(*samples.last().unwrap());
    let seg_count = quarter.len() - 1;
    let mut points = Vec::with_capacity(seg_count * 4);
    let mut push = |x: f32, y: f32, len: f32| {
        points.push([x, y, len / (4.0 * quarter_len), 1.0 / quarter_len]);
    };
    for i in 0..seg_count {
        let p = quarter[i];
        push(p.0, p.1, p.2);
    }
    for i in (1..=seg_count).rev() {
        let p = quarter[i];
        push(-p.0, p.1, 2.0 * quarter_len - p.2);
    }
    for i in 0..seg_count {
        let p = quarter[i];
        push(-p.0, -p.1, 2.0 * quarter_len + p.2);
    }
    for i in (1..=seg_count).rev() {
        let p = quarter[i];
        push(p.0, -p.1, 4.0 * quarter_len - p.2);
    }
    points
}

#[inline(always)]
fn transition_distance(p: [f32; 2], k: [f32; 4]) -> [f32; 2] {
    let end = [3.0 * k[0] + k[1], k[2]];
    let mut low = 0.0f32;
    let mut high = 1.0f32;
    let mut t = 0.0f32;
    let mut best = 1e30f32;
    let mut previous = [0.0f32, 0.0f32];

    for i in 0..8 {
        let from = i as f32 * 0.125;
        let next_pt = transition_position(from + 0.125, k);
        let edge = [next_pt[0] - previous[0], next_pt[1] - previous[1]];
        let denom = (edge[0] * edge[0] + edge[1] * edge[1]).max(1e-12);
        let along =
            (((p[0] - previous[0]) * edge[0] + (p[1] - previous[1]) * edge[1]) / denom)
                .clamp(0.0, 1.0);
        let dx = p[0] - (previous[0] + edge[0] * along);
        let dy = p[1] - (previous[1] + edge[1] * along);
        let dist = dx * dx + dy * dy;
        if dist < best {
            best = dist;
            t = from + along * 0.125;
            low = (from - 0.125).max(0.0);
            high = (from + 0.25).min(1.0);
        }
        previous = next_pt;
    }

    for _ in 0..10 {
        let tp = transition_position(t, k);
        let offset = [tp[0] - p[0], tp[1] - p[1]];
        let tan = transition_tangent(t, k);
        let f = offset[0] * tan[0] + offset[1] * tan[1];
        if f > 0.0 {
            high = t;
        } else {
            low = t;
        }
        let second = [-6.0 * k[0] + 6.0 * k[1] * t, 6.0 * k[2] * t];
        let deriv =
            (tan[0] * tan[0] + tan[1] * tan[1]) + (offset[0] * second[0] + offset[1] * second[1]);
        let mut next = t - f / deriv.max(1e-8);
        if (next - t).abs() < 5e-7 {
            break;
        }
        if next <= low || next >= high || deriv <= 0.0 {
            next = 0.5 * (low + high);
        }
        t = next;
    }

    let tp = transition_position(t, k);
    let offset = [p[0] - tp[0], p[1] - tp[1]];
    let tan = transition_tangent(t, k);
    let mut res = [
        offset[0] * offset[0] + offset[1] * offset[1],
        offset[0] * tan[1] - offset[1] * tan[0],
    ];
    let p_d2 = p[0] * p[0] + p[1] * p[1];
    if p_d2 < res[0] {
        res = [p_d2, -p[1]];
    }
    let eo = [p[0] - end[0], p[1] - end[1]];
    let eo_d2 = eo[0] * eo[0] + eo[1] * eo[1];
    if eo_d2 < res[0] {
        res = [eo_d2, eo[0] * k[2] - eo[1] * k[1]];
    }
    res
}

/// Exact Euclidean SDF for a G² continuous-curvature rounded rectangle.
/// Includes the strict first-quadrant arc-cone check fixing the 45° medial-axis antipodal bug.
#[inline(always)]
pub fn continuous_rounded_rect_sdf(
    px_in: f32,
    py_in: f32,
    hw_in: f32,
    hh_in: f32,
    radius: f32,
    top: [f32; 4],
    side: [f32; 4],
) -> f32 {
    let mut px = px_in.abs();
    let mut py = py_in.abs();
    if radius < 1e-7 {
        let dx = px - hw_in;
        let dy = py - hh_in;
        return dx.max(dy).min(0.0) + dx.max(0.0).hypot(dy.max(0.0));
    }

    let inv_r = 1.0 / radius;
    px *= inv_r;
    py *= inv_r;
    let hw = hw_in * inv_r;
    let hh = hh_in * inv_r;

    let start_x = (hw - 1.0 - top[3]).max(0.0);
    let start_y = (hh - 1.0 - side[3]).max(0.0);

    let top_ox = px - px.clamp(0.0, start_x);
    let top_oy = py - hh;
    let mut nearest = [top_ox * top_ox + top_oy * top_oy, top_oy];

    let side_ox = px - hw;
    let side_oy = py - py.clamp(0.0, start_y);
    let side_d2 = side_ox * side_ox + side_oy * side_oy;
    if side_d2 < nearest[0] {
        nearest = [side_d2, side_ox];
    }

    let rad_x = px - (hw - 1.0);
    let rad_y = py - (hh - 1.0);
    let side_n = if side[2] > 0.0 {
        let l = side[1].hypot(side[2]);
        [side[1] / l, side[2] / l]
    } else {
        [1.0, 0.0]
    };
    let top_n = if top[2] > 0.0 {
        let l = top[2].hypot(top[1]);
        [top[2] / l, top[1] / l]
    } else {
        [0.0, 1.0]
    };

    // Strict first-quadrant cone check prevents antipodal projection along the 45° medial axis
    // when smoothing == 1.0 (where side_n == top_n == (sqrt(2)/2, sqrt(2)/2)).
    let in_arc_cone = rad_x >= 0.0
        && rad_y >= 0.0
        && (side_n[0] * rad_y - side_n[1] * rad_x) > 0.0
        && (rad_x * top_n[1] - rad_y * top_n[0]) > 0.0;
    let cp = if in_arc_cone && (rad_x * rad_x + rad_y * rad_y) >= 1e-12 {
        let rad_len = rad_x.hypot(rad_y);
        [rad_x / rad_len, rad_y / rad_len]
    } else if (rad_x * side_n[0] + rad_y * side_n[1]) >= (rad_x * top_n[0] + rad_y * top_n[1]) {
        side_n
    } else {
        top_n
    };

    let cox = rad_x - cp[0];
    let coy = rad_y - cp[1];
    let cd2 = cox * cox + coy * coy;
    if cd2 < nearest[0] {
        nearest = [cd2, cox * cp[0] + coy * cp[1]];
    }

    if top[2] > 0.0 {
        let qx = px - start_x;
        let qy = hh - py;
        let ex = 3.0 * top[0] + top[1];
        let ey = top[2];
        let bx = (-qx).max(qx - ex).max(0.0);
        let by = (-qy).max(qy - ey).max(0.0);
        if bx * bx + by * by < nearest[0] {
            let cand = transition_distance([qx, qy], top);
            if cand[0] < nearest[0] {
                nearest = cand;
            }
        }
    }
    if side[2] > 0.0 {
        let qx = py - start_y;
        let qy = hw - px;
        let ex = 3.0 * side[0] + side[1];
        let ey = side[2];
        let bx = (-qx).max(qx - ex).max(0.0);
        let by = (-qy).max(qy - ey).max(0.0);
        if bx * bx + by * by < nearest[0] {
            let cand = transition_distance([qx, qy], side);
            if cand[0] < nearest[0] {
                nearest = cand;
            }
        }
    }

    let sign = if nearest[1] < 0.0 { -1.0 } else { 1.0 };
    nearest[0].max(0.0).sqrt() * sign * radius
}

#[inline(always)]
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b * (1.0 - h) + a * h - k * h * (1.0 - h)
}

#[inline(always)]
pub fn smin_blend_weight(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        if a <= b { 1.0 } else { 0.0 }
    } else {
        (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0)
    }
}

#[inline(always)]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline(always)]
pub fn safe_asin(x: f32) -> f32 {
    x.clamp(-1.0, 1.0).asin()
}

#[inline(always)]
pub fn rectangle_contour_phase(px: f32, py: f32, contour: &[[f32; 4]]) -> [f32; 2] {
    let n = contour.len();
    let mut best_dist = 1e30f32;
    let mut frac = 0.0f32;
    for i in 0..n {
        let a = contour[i];
        let next = if i + 1 == n { 0 } else { i + 1 };
        let b = contour[next];
        let ex = b[0] - a[0];
        let ey = b[1] - a[1];
        let t = (((px - a[0]) * ex + (py - a[1]) * ey) / (ex * ex + ey * ey).max(1e-6))
            .clamp(0.0, 1.0);
        let ox = px - (a[0] + ex * t);
        let oy = py - (a[1] + ey * t);
        let d2 = ox * ox + oy * oy;
        if d2 < best_dist {
            best_dist = d2;
            let bz = b[2] + if next == 0 { 1.0 } else { 0.0 };
            frac = a[2] + (bz - a[2]) * t;
        }
    }
    let phase = 4.0 * PI * frac;
    [phase.cos(), phase.sin()]
}

#[inline(always)]
pub fn double_phase(vx: f32, vy: f32, denom: f32) -> [f32; 2] {
    let d = denom.max(1e-12);
    [(vx * vx - vy * vy) / d, (2.0 * vx * vy) / d]
}

#[inline(always)]
pub fn vec2_to_angle(vx: f32, vy: f32) -> f32 {
    if vx * vx + vy * vy < 1e-12 {
        return 0.0;
    }
    let mut a = vy.atan2(vx);
    if a < 0.0 {
        a += 2.0 * PI;
    }
    a
}

/// Generates an exact analytic SVG `<path d="...">` (lines + arcs + cubic Béziers)
/// in top-down SVG pixel coordinates `(w_px, h_px)` for a single Rect or Circle shape.
pub fn build_exact_svg_clip_path(shape: &ShapeSpec, dpr: f32) -> String {
    let cx = shape.cx * dpr;
    let cy = shape.cy * dpr;
    if shape.kind == ShapeKind::Circle {
        let r = shape.width.min(shape.height) * 0.5 * dpr;
        return format!(
            "M {:.3} {:.3} A {:.3} {:.3} 0 1 0 {:.3} {:.3} A {:.3} {:.3} 0 1 0 {:.3} {:.3} Z",
            cx + r, cy, r, r, cx - r, cy, r, r, cx + r, cy
        );
    }

    let w = shape.width * dpr;
    let h = shape.height * dpr;
    let r = (shape.radius * dpr).min(w * 0.5).min(h * 0.5).max(0.0);
    let hw = w * 0.5;
    let hh = h * 0.5;
    if r < 1e-4 {
        return format!(
            "M {:.3} {:.3} h {:.3} v {:.3} h {:.3} Z",
            cx - hw, cy - hh, w, h, -w
        );
    }

    let (top, side) = build_smooth_corners(w, h, r, shape.smoothing);
    let pt = |sx: f32, sy: f32, lx: f32, ly: f32| -> (f32, f32) { (cx + sx * lx, cy - sy * ly) };
    let side_pt = |sx: f32, sy: f32, u: f32, v: f32| {
        pt(sx, sy, hw - r * v, hh - r * (1.0 + side[3]) + r * u)
    };
    let top_pt = |sx: f32, sy: f32, u: f32, v: f32| {
        pt(sx, sy, hw - r * (1.0 + top[3]) + r * u, hh - r * v)
    };

    let from_ang = if side[2] > 0.0 { side[2].atan2(side[1]) } else { 0.0 };
    let to_ang = PI * 0.5 - if top[2] > 0.0 { top[2].atan2(top[1]) } else { 0.0 };
    let arc_from =
        |sx: f32, sy: f32| pt(sx, sy, hw - r + r * from_ang.cos(), hh - r + r * from_ang.sin());
    let arc_to =
        |sx: f32, sy: f32| pt(sx, sy, hw - r + r * to_ang.cos(), hh - r + r * to_ang.sin());

    let mut d = String::with_capacity(512);
    let p_start = top_pt(-1.0, 1.0, 0.0, 0.0);
    let _ = write!(d, "M {:.3} {:.3}", p_start.0, p_start.1);

    // Top -> TR
    let tr_t0 = top_pt(1.0, 1.0, 0.0, 0.0);
    let _ = write!(d, " L {:.3} {:.3}", tr_t0.0, tr_t0.1);
    if top[2] > 0.0 {
        let c1 = top_pt(1.0, 1.0, 2.0 * top[0], 0.0);
        let c2 = top_pt(1.0, 1.0, 3.0 * top[0], 0.0);
        let p3 = top_pt(1.0, 1.0, 3.0 * top[0] + top[1], top[2]);
        let _ = write!(d, " C {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}", c1.0, c1.1, c2.0, c2.1, p3.0, p3.1);
    }
    let tr_af = arc_from(1.0, 1.0);
    let _ = write!(d, " A {:.3} {:.3} 0 0 1 {:.3} {:.3}", r, r, tr_af.0, tr_af.1);
    if side[2] > 0.0 {
        let c1 = side_pt(1.0, 1.0, 3.0 * side[0], 0.0);
        let c2 = side_pt(1.0, 1.0, 2.0 * side[0], 0.0);
        let p0 = side_pt(1.0, 1.0, 0.0, 0.0);
        let _ = write!(d, " C {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}", c1.0, c1.1, c2.0, c2.1, p0.0, p0.1);
    }

    // Right -> BR
    let br_s0 = side_pt(1.0, -1.0, 0.0, 0.0);
    let _ = write!(d, " L {:.3} {:.3}", br_s0.0, br_s0.1);
    if side[2] > 0.0 {
        let c1 = side_pt(1.0, -1.0, 2.0 * side[0], 0.0);
        let c2 = side_pt(1.0, -1.0, 3.0 * side[0], 0.0);
        let p3 = side_pt(1.0, -1.0, 3.0 * side[0] + side[1], side[2]);
        let _ = write!(d, " C {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}", c1.0, c1.1, c2.0, c2.1, p3.0, p3.1);
    }
    let br_at = arc_to(1.0, -1.0);
    let _ = write!(d, " A {:.3} {:.3} 0 0 1 {:.3} {:.3}", r, r, br_at.0, br_at.1);
    if top[2] > 0.0 {
        let c1 = top_pt(1.0, -1.0, 3.0 * top[0], 0.0);
        let c2 = top_pt(1.0, -1.0, 2.0 * top[0], 0.0);
        let p0 = top_pt(1.0, -1.0, 0.0, 0.0);
        let _ = write!(d, " C {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}", c1.0, c1.1, c2.0, c2.1, p0.0, p0.1);
    }

    // Bottom -> BL
    let bl_t0 = top_pt(-1.0, -1.0, 0.0, 0.0);
    let _ = write!(d, " L {:.3} {:.3}", bl_t0.0, bl_t0.1);
    if top[2] > 0.0 {
        let c1 = top_pt(-1.0, -1.0, 2.0 * top[0], 0.0);
        let c2 = top_pt(-1.0, -1.0, 3.0 * top[0], 0.0);
        let p3 = top_pt(-1.0, -1.0, 3.0 * top[0] + top[1], top[2]);
        let _ = write!(d, " C {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}", c1.0, c1.1, c2.0, c2.1, p3.0, p3.1);
    }
    let bl_af = arc_from(-1.0, -1.0);
    let _ = write!(d, " A {:.3} {:.3} 0 0 1 {:.3} {:.3}", r, r, bl_af.0, bl_af.1);
    if side[2] > 0.0 {
        let c1 = side_pt(-1.0, -1.0, 3.0 * side[0], 0.0);
        let c2 = side_pt(-1.0, -1.0, 2.0 * side[0], 0.0);
        let p0 = side_pt(-1.0, -1.0, 0.0, 0.0);
        let _ = write!(d, " C {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}", c1.0, c1.1, c2.0, c2.1, p0.0, p0.1);
    }

    // Left -> TL
    let tl_s0 = side_pt(-1.0, 1.0, 0.0, 0.0);
    let _ = write!(d, " L {:.3} {:.3}", tl_s0.0, tl_s0.1);
    if side[2] > 0.0 {
        let c1 = side_pt(-1.0, 1.0, 2.0 * side[0], 0.0);
        let c2 = side_pt(-1.0, 1.0, 3.0 * side[0], 0.0);
        let p3 = side_pt(-1.0, 1.0, 3.0 * side[0] + side[1], side[2]);
        let _ = write!(d, " C {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}", c1.0, c1.1, c2.0, c2.1, p3.0, p3.1);
    }
    let tl_at = arc_to(-1.0, 1.0);
    let _ = write!(d, " A {:.3} {:.3} 0 0 1 {:.3} {:.3}", r, r, tl_at.0, tl_at.1);
    if top[2] > 0.0 {
        let c1 = top_pt(-1.0, 1.0, 3.0 * top[0], 0.0);
        let c2 = top_pt(-1.0, 1.0, 2.0 * top[0], 0.0);
        let p0 = top_pt(-1.0, 1.0, 0.0, 0.0);
        let _ = write!(d, " C {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}", c1.0, c1.1, c2.0, c2.1, p0.0, p0.1);
    }

    d.push_str(" Z");
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_interior_sign_flip_on_medial_axis() {
        // Regression test for the 45° medial-axis antipodal circle bug across aspect ratios & smoothings
        for &(w, h, r, s) in &[
            (356.0, 250.0, 35.0, 1.0),
            (200.0, 200.0, 50.0, 1.0),
            (300.0, 100.0, 25.0, 1.0),
            (300.0, 100.0, 40.0, 0.5),
            (180.0, 120.0, 30.0, 0.0),
        ] {
            let (top, side) = build_smooth_corners(w, h, r, s);
            let hw = w * 0.5;
            let hh = h * 0.5;
            // Sample densely inside the rectangle (strictly inside by 1.0 unit), including exact 45° diagonals
            for iy in 0..((hh as usize).saturating_sub(1)) {
                let y = iy as f32;
                let diag_x = (hw - hh + y).clamp(0.0, hw - 1.0);
                for &x in &[0.0, diag_x, diag_x - 0.5, diag_x + 0.5, (hw - r).max(0.0)] {
                    if x < hw - 1.0 && y < hh - 1.0 && (x < hw - r || y < hh - r) {
                        let d = continuous_rounded_rect_sdf(x, y, hw, hh, r, top, side);
                        assert!(
                            d < -0.1,
                            "interior sign flip at ({x},{y}) for ({w}x{h} r={r} s={s}): d={d}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn test_contour_closed_and_bounded() {
        let pts = build_rectangle_contour(200.0, 120.0, 30.0, 1.0);
        assert!(pts.len() >= 8 && pts.len() <= MAX_CONTOUR_POINTS);
        assert!((pts[0][2] - 0.0).abs() < 1e-6);
        assert!(pts.last().unwrap()[2] < 1.0);
    }
}
