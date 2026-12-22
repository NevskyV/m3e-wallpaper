use crate::rng::Rng;
use material_shapes::{MaterialShapes, RoundedPolygon};
use std::f64::consts::PI;

pub type Pt = (f64, f64);

pub const TAU: f64 = std::f64::consts::TAU;
pub const N: usize = 360;

const KINDS: [(&str, f64); 35] = [
    ("arch", 2.0),
    ("arrow", 1.0),
    ("boom", 1.0),
    ("bun", 1.0),
    ("burst", 2.0),
    ("circle", 3.0),
    ("clam_shell", 1.0),
    ("clover_4_leaf", 1.0),
    ("clover_8_leaf", 1.0),
    ("cookie_12_sided", 2.0),
    ("cookie_4_sided", 2.0),
    ("cookie_6_sided", 2.0),
    ("cookie_7_sided", 2.0),
    ("cookie_9_sided", 2.0),
    ("diamond", 2.0),
    ("fan", 1.0),
    ("flower", 3.0),
    ("gem", 1.0),
    ("ghostish", 1.0),
    ("heart", 1.0),
    ("oval", 2.0),
    ("pentagon", 2.0),
    ("pill", 2.0),
    ("pixel_circle", 1.0),
    ("pixel_triangle", 1.0),
    ("puffy", 1.0),
    ("puffy_diamond", 1.0),
    ("semi_circle", 2.0),
    ("slanted", 1.0),
    ("soft_boom", 1.0),
    ("soft_burst", 1.0),
    ("square", 2.0),
    ("sunny", 1.0),
    ("triangle", 2.0),
    ("very_sunny", 1.0),
];

// Public constants using the exact MaterialShapes names
pub const DECOR: &[&str] = &[
    "cookie_4_sided", "cookie_6_sided", "cookie_7_sided", "cookie_9_sided", "cookie_12_sided",
    "flower", "burst", "circle", "bun", "clover_4_leaf", "clover_8_leaf",
    "sunny", "very_sunny", "soft_burst",
];
pub const SOFT4: &[&str] = &[
    "cookie_4_sided", "cookie_6_sided", "cookie_7_sided", "cookie_9_sided", "cookie_12_sided",
    "flower", "burst", "circle", "squircle", "soft_boom", "soft_burst",
];
pub const HERO: &[&str] = &[
    "cookie_4_sided", "cookie_6_sided", "cookie_7_sided", "cookie_9_sided", "cookie_12_sided",
    "flower", "burst", "squircle", "circle", "gem", "heart", "boom", "bun",
];
pub const INNER: &[&str] = &[
    "cookie_4_sided", "cookie_6_sided", "cookie_7_sided", "cookie_9_sided", "cookie_12_sided",
    "flower", "burst", "squircle", "circle", "ngon", "pill", "arch",
    "diamond", "pentagon", "triangle", "square", "oval",
];
pub const CONC: &[&str] = &[
    "cookie_4_sided", "cookie_6_sided", "cookie_7_sided", "cookie_9_sided", "cookie_12_sided",
    "flower", "burst", "squircle", "circle", "pentagon", "triangle", "square",
];

pub fn smooth(vals: &[f64], w: usize) -> Vec<f64> {
    let n = vals.len() as i64;
    let wi = w as i64;
    let mut out = Vec::with_capacity(vals.len());
    for i in 0..n {
        let mut s = 0.0;
        for j in -wi..=wi {
            let idx = (((i + j) % n) + n) % n;
            s += vals[idx as usize];
        }
        out.push(s / (2 * w + 1) as f64);
    }
    out
}

fn extract_vertices(polygon: &RoundedPolygon) -> Vec<Pt> {
    let mut vertices = Vec::new();
    for cubic in &polygon.cubics {
        let ax0 = cubic.anchor_0_x() as f64;
        let ay0 = cubic.anchor_0_y() as f64;
        let cx0 = cubic.control_0_x() as f64;
        let cy0 = cubic.control_0_y() as f64;
        let cx1 = cubic.control_1_x() as f64;
        let cy1 = cubic.control_1_y() as f64;
        let ax1 = cubic.anchor_1_x() as f64;
        let ay1 = cubic.anchor_1_y() as f64;

        // Sample the cubic Bézier curve with multiple points for smooth edges
        // Use more segments for curves with significant curvature
        let segments = 8;
        for i in 0..=segments {
            let t = i as f64 / segments as f64;
            let (x, y) = cubic_bezier_point(
                (ax0, ay0), (cx0, cy0), (cx1, cy1), (ax1, ay1), t
            );
            vertices.push((x, y));
        }
    }
    vertices
}

/// Evaluate cubic Bézier curve at parameter t using De Casteljau's algorithm
fn cubic_bezier_point(
    p0: Pt, p1: Pt, p2: Pt, p3: Pt, t: f64
) -> Pt {
    let u = 1.0 - t;
    let uu = u * u;
    let uuu = uu * u;
    let tt = t * t;
    let ttt = tt * t;

    let x = uuu * p0.0
        + 3.0 * uu * t * p1.0
        + 3.0 * u * tt * p2.0
        + ttt * p3.0;
    let y = uuu * p0.1
        + 3.0 * uu * t * p1.1
        + 3.0 * u * tt * p2.1
        + ttt * p3.1;

    (x, y)
}

fn normalize(mut pts: Vec<Pt>, center: bool) -> Vec<Pt> {
    if center {
        let (mut minx, mut maxx, mut miny, mut maxy) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for &(x, y) in &pts {
            minx = minx.min(x);
            maxx = maxx.max(x);
            miny = miny.min(y);
            maxy = maxy.max(y);
        }
        let mx = (minx + maxx) / 2.0;
        let my = (miny + maxy) / 2.0;
        pts = pts.into_iter().map(|(x, y)| (x - mx, y - my)).collect();
    }
    let mut m = 0.0f64;
    for &(x, y) in &pts {
        m = m.max(x.hypot(y));
    }
    if m <= 0.0 {
        m = 1.0;
    }
    pts.into_iter().map(|(x, y)| (x / m, y / m)).collect()
}

fn polygon_vertices(polygon: &RoundedPolygon) -> Vec<Pt> {
    let vertices = extract_vertices(polygon);
    normalize(vertices, true)
}

fn get_shape(name: &str) -> &'static RoundedPolygon {
    match name {
        "circle" => MaterialShapes::circle(),
        "square" => MaterialShapes::square(),
        "slanted" => MaterialShapes::slanted(),
        "arch" => MaterialShapes::arch(),
        "fan" => MaterialShapes::fan(),
        "arrow" => MaterialShapes::arrow(),
        "semi_circle" => MaterialShapes::semi_circle(),
        "oval" => MaterialShapes::oval(),
        "pill" => MaterialShapes::pill(),
        "triangle" => MaterialShapes::triangle(),
        "diamond" => MaterialShapes::diamond(),
        "clam_shell" => MaterialShapes::clam_shell(),
        "pentagon" => MaterialShapes::pentagon(),
        "gem" => MaterialShapes::gem(),
        "sunny" => MaterialShapes::sunny(),
        "very_sunny" => MaterialShapes::very_sunny(),
        "cookie_4_sided" => MaterialShapes::cookie_4_sided(),
        "cookie_6_sided" => MaterialShapes::cookie_6_sided(),
        "cookie_7_sided" => MaterialShapes::cookie_7_sided(),
        "cookie_9_sided" => MaterialShapes::cookie_9_sided(),
        "cookie_12_sided" => MaterialShapes::cookie_12_sided(),
        "ghostish" => MaterialShapes::ghostish(),
        "clover_4_leaf" => MaterialShapes::clover_4_leaf(),
        "clover_8_leaf" => MaterialShapes::clover_8_leaf(),
        "burst" => MaterialShapes::burst(),
        "soft_burst" => MaterialShapes::soft_burst(),
        "boom" => MaterialShapes::boom(),
        "soft_boom" => MaterialShapes::soft_boom(),
        "flower" => MaterialShapes::flower(),
        "puffy" => MaterialShapes::puffy(),
        "puffy_diamond" => MaterialShapes::puffy_diamond(),
        "pixel_circle" => MaterialShapes::pixel_circle(),
        "pixel_triangle" => MaterialShapes::pixel_triangle(),
        "bun" => MaterialShapes::bun(),
        "heart" => MaterialShapes::heart(),
        _ => MaterialShapes::circle(),
    }
}

pub fn make_shape(rng: &mut Rng, kinds: Option<&[&str]>) -> (&'static str, Vec<Pt>) {
    let mut names: Vec<&'static str> = Vec::new();
    let mut weights: Vec<f64> = Vec::new();
    for &(k, w) in KINDS.iter() {
        let ok = match kinds {
            Some(list) => list.contains(&k),
            None => true,
        };
        if ok {
            names.push(k);
            weights.push(w);
        }
    }
    if names.is_empty() {
        return ("circle", polygon_vertices(MaterialShapes::circle()));
    }
    let i = rng.weighted(&weights);
    let kind = names[i];
    let polygon = get_shape(kind);
    (kind, polygon_vertices(polygon))
}

pub fn stadium(length: f64, thickness: f64) -> Vec<Pt> {
    let r = thickness / 2.0;
    let h = ((length - thickness) / 2.0).max(0.0);
    let seg = 18;
    let mut pts = Vec::with_capacity(2 * (seg + 1));
    for i in 0..=seg {
        let a = -PI / 2.0 + PI * i as f64 / seg as f64;
        pts.push((h + r * a.cos(), r * a.sin()));
    }
    for i in 0..=seg {
        let a = PI / 2.0 + PI * i as f64 / seg as f64;
        pts.push((-h + r * a.cos(), r * a.sin()));
    }
    pts
}

pub fn rounded_rect(x0: f64, y0: f64, x1: f64, y1: f64, r: f64) -> Vec<Pt> {
    let seg = 14;
    let mut pts = Vec::with_capacity(4 * (seg + 1));
    let corners = [
        (x1 - r, y0 + r, -90.0f64),
        (x1 - r, y1 - r, 0.0),
        (x0 + r, y1 - r, 90.0),
        (x0 + r, y0 + r, 180.0),
    ];
    for &(cx, cy, a0) in corners.iter() {
        for i in 0..=seg {
            let a = (a0 + 90.0 * i as f64 / seg as f64).to_radians();
            pts.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    pts
}