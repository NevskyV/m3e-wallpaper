use crate::rng::Rng;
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
    ("clamshell", 1.0),
    ("clover4leaf", 1.0),
    ("clover8leaf", 1.0),
    ("cookie12", 2.0),
    ("cookie4", 2.0),
    ("cookie6", 2.0),
    ("cookie7", 2.0),
    ("cookie9", 2.0),
    ("diamond", 2.0),
    ("fan", 1.0),
    ("flower", 3.0),
    ("gem", 1.0),
    ("ghostish", 1.0),
    ("heart", 1.0),
    ("oval", 2.0),
    ("pentagon", 2.0),
    ("pill", 2.0),
    ("pixelcircle", 1.0),
    ("pixeltriangle", 1.0),
    ("puffy", 1.0),
    ("puffydiamond", 1.0),
    ("semicircle", 2.0),
    ("slanted", 1.0),
    ("softboom", 1.0),
    ("softburst", 1.0),
    ("square", 2.0),
    ("sunny", 1.0),
    ("triangle", 2.0),
    ("verysunny", 1.0),
];

pub const DECOR: &[&str] = &[
    "cookie4", "cookie6", "cookie7", "cookie9", "cookie12",
    "flower", "burst", "circle", "bun", "clover4leaf", "clover8leaf",
    "sunny", "verysunny", "softburst",
];
pub const SOFT4: &[&str] = &[
    "cookie4", "cookie6", "cookie7", "cookie9", "cookie12",
    "flower", "burst", "circle", "squircle", "softboom", "softburst",
];
pub const HERO: &[&str] = &[
    "cookie4", "cookie6", "cookie7", "cookie9", "cookie12",
    "flower", "burst", "squircle", "circle", "gem", "heart", "boom", "bun",
];
pub const INNER: &[&str] = &[
    "cookie4", "cookie6", "cookie7", "cookie9", "cookie12",
    "flower", "burst", "squircle", "circle", "ngon", "pill", "arch",
    "diamond", "pentagon", "triangle", "square", "oval",
];
pub const CONC: &[&str] = &[
    "cookie4", "cookie6", "cookie7", "cookie9", "cookie12",
    "flower", "burst", "squircle", "circle", "pentagon", "triangle", "square",
];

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

fn polar<F: Fn(f64) -> f64>(f: F, vertices: usize) -> Vec<Pt> {
    let mut pts = Vec::with_capacity(vertices);
    for i in 0..vertices {
        let t = TAU * i as f64 / vertices as f64;
        let r = f(t);
        pts.push((r * t.cos(), r * t.sin()));
    }
    normalize(pts, false)
}

fn polar_fixed<F: Fn(f64) -> f64>(f: F) -> Vec<Pt> {
    polar(f, N)
}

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

fn chaikin(mut pts: Vec<Pt>, iterations: usize) -> Vec<Pt> {
    for _ in 0..iterations {
        let n = pts.len();
        let mut new_pts = Vec::with_capacity(n * 2);
        for i in 0..n {
            let p = pts[i];
            let q = pts[(i + 1) % n];
            new_pts.push((0.75 * p.0 + 0.25 * q.0, 0.75 * p.1 + 0.25 * q.1));
            new_pts.push((0.25 * p.0 + 0.75 * q.0, 0.25 * p.1 + 0.75 * q.1));
        }
        pts = new_pts;
    }
    pts
}

pub fn circle(vertices: usize) -> Vec<Pt> {
    polar(|_t| 1.0, vertices)
}

pub fn flower(rng: &mut Rng) -> Vec<Pt> {
    let ns = [4.0f64, 5.0, 6.0, 7.0, 8.0];
    let n = ns[rng.index(ns.len())];
    let a = rng.uniform(0.18, 0.32);
    polar_fixed(move |t| 1.0 + a * (n * t).cos())
}

pub fn burst(rng: &mut Rng) -> Vec<Pt> {
    let n = rng.int(8, 12) as f64;
    let a = rng.uniform(0.06, 0.11);
    let p = rng.uniform(0.6, 0.85);
    polar_fixed(move |t| 1.0 + a * (1.0 - 2.0 * (n * t / 2.0).sin().abs().powf(p)))
}

pub fn pill(rng: &mut Rng) -> Vec<Pt> {
    let h = rng.uniform(0.8, 1.8);
    let mut pts = Vec::with_capacity(182);
    for i in 0..=90 {
        let a = -PI / 2.0 + PI * i as f64 / 90.0;
        pts.push((h + a.cos(), a.sin()));
    }
    for i in 0..=90 {
        let a = PI / 2.0 + PI * i as f64 / 90.0;
        pts.push((-h + a.cos(), a.sin()));
    }
    normalize(pts, false)
}

pub fn arch(rng: &mut Rng) -> Vec<Pt> {
    let mut pts: Vec<Pt> = (0..=30)
        .map(|i| {
            let a = PI * i as f64 / 30.0;
            (a.cos(), -a.sin())
        })
        .collect();
    let y = rng.uniform(0.9, 1.5);
    pts.push((-1.0, y));
    pts.push((1.0, y));
    normalize(chaikin(pts, 3), true)
}

pub fn diamond(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| (t.cos().abs() + t.sin().abs()).max(1e-9))
}

pub fn pentagon(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        let sides = 5.0;
        let seg = TAU / sides;
        (PI / sides).cos() / ((t % seg) - PI / sides).cos()
    })
}

pub fn triangle(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        let sides = 3.0;
        let seg = TAU / sides;
        (PI / sides).cos() / ((t % seg) - PI / sides).cos()
    })
}

pub fn square(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| (t.cos().abs().max(t.sin().abs())).max(1e-9))
}

pub fn oval(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        let rx = 1.0;
        let ry = 0.7;
        (rx * rx * ry * ry / (rx * rx * t.sin() * t.sin() + ry * ry * t.cos() * t.cos())).sqrt()
    })
}

pub fn semicircle(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| if t.sin() >= 0.0 { 1.0 } else { 0.0 })
}

pub fn clamshell(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        let r = (1.0 + 0.3 * (2.0 * t).cos()).max(0.0);
        if t.sin() >= 0.0 { r } else { 0.0 }
    })
}

pub fn clover4leaf(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| (2.0 * t).cos().abs().max(0.3))
}

pub fn clover8leaf(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| (4.0 * t).cos().abs().max(0.2))
}

pub fn cookie4(_rng: &mut Rng) -> Vec<Pt> {
    let a = 0.06;
    polar_fixed(move |t| 1.0 + a * (4.0 * t).cos())
}

pub fn cookie6(_rng: &mut Rng) -> Vec<Pt> {
    let a = 0.06;
    polar_fixed(move |t| 1.0 + a * (6.0 * t).cos())
}

pub fn cookie7(_rng: &mut Rng) -> Vec<Pt> {
    let a = 0.06;
    polar_fixed(move |t| 1.0 + a * (7.0 * t).cos())
}

pub fn cookie9(_rng: &mut Rng) -> Vec<Pt> {
    let a = 0.06;
    polar_fixed(move |t| 1.0 + a * (9.0 * t).cos())
}

pub fn cookie12(_rng: &mut Rng) -> Vec<Pt> {
    let a = 0.05;
    polar_fixed(move |t| 1.0 + a * (12.0 * t).cos())
}

pub fn fan(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        if t.sin() >= 0.0 { 1.0 } else { 0.2 + 0.8 * t.cos().abs() }
    })
}

pub fn gem(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        let r = (t.cos().abs() + t.sin().abs()).max(1e-9);
        0.5 + 0.5 * r
    })
}

pub fn ghostish(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| 1.0 + 0.15 * (3.0 * t).sin() * (1.0 - t.sin().abs()))
}

pub fn heart(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        let x = t.cos();
        let y = t.sin();
        (x * x + y * y - 0.5 * x * (x * x).sqrt()).max(0.0)
    })
}

pub fn pixelcircle(_rng: &mut Rng) -> Vec<Pt> {
    polar(|_t| 1.0, 16)
}

pub fn pixeltriangle(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        let sides = 3.0;
        let seg = TAU / sides;
        (PI / sides).cos() / ((t % seg) - PI / sides).cos()
    })
}

pub fn puffy(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| 1.0 + 0.12 * (5.0 * t).sin() * (1.0 - 0.5 * t.cos().abs()))
}

pub fn puffydiamond(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        let base = (t.cos().abs() + t.sin().abs()).max(1e-9);
        base * (1.0 + 0.1 * (4.0 * t).sin())
    })
}

pub fn slanted(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        let c = t.cos();
        let s = t.sin();
        (c.abs().powf(4.0) + s.abs().powf(4.0)).powf(0.25) * (1.0 + 0.15 * (c * s).signum())
    })
}

pub fn softboom(_rng: &mut Rng) -> Vec<Pt> {
    let n = 8.0;
    let a = 0.05;
    polar_fixed(move |t| 1.0 + a * (1.0 - 2.0 * (n * t / 2.0).sin().abs().powf(1.5)))
}

pub fn softburst(_rng: &mut Rng) -> Vec<Pt> {
    let n = 10.0;
    let a = 0.08;
    polar_fixed(move |t| 1.0 + a * (1.0 - 2.0 * (n * t / 2.0).sin().abs().powf(1.2)))
}

pub fn sunny(_rng: &mut Rng) -> Vec<Pt> {
    let rays = 12.0;
    let a = 0.3;
    polar_fixed(move |t| 1.0 + a * (rays * t).cos().abs())
}

pub fn verysunny(_rng: &mut Rng) -> Vec<Pt> {
    let rays = 24.0;
    let a = 0.4;
    polar_fixed(move |t| 1.0 + a * (rays * t).cos().abs())
}

pub fn boom(_rng: &mut Rng) -> Vec<Pt> {
    let n = 12.0;
    let a = 0.15;
    polar_fixed(move |t| 1.0 + a * (1.0 - 2.0 * (n * t / 2.0).sin().abs().powf(0.5)))
}

pub fn bun(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        let y = t.sin();
        0.7 + 0.3 * y.abs() + 0.15 * (3.0 * t).cos()
    })
}

pub fn arrow(_rng: &mut Rng) -> Vec<Pt> {
    polar_fixed(|t| {
        let c = t.cos();
        let s = t.sin();
        if c >= 0.0 { 1.0 - 0.5 * s.abs() } else { 0.3 }
    })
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
        return ("circle", circle(64));
    }
    let i = rng.weighted(&weights);
    let kind = names[i];
    let pts = match kind {
        "arch" => arch(rng),
        "arrow" => arrow(rng),
        "boom" => boom(rng),
        "bun" => bun(rng),
        "burst" => burst(rng),
        "circle" => circle(64),
        "clamshell" => clamshell(rng),
        "clover4leaf" => clover4leaf(rng),
        "clover8leaf" => clover8leaf(rng),
        "cookie12" => cookie12(rng),
        "cookie4" => cookie4(rng),
        "cookie6" => cookie6(rng),
        "cookie7" => cookie7(rng),
        "cookie9" => cookie9(rng),
        "diamond" => diamond(rng),
        "fan" => fan(rng),
        "flower" => flower(rng),
        "gem" => gem(rng),
        "ghostish" => ghostish(rng),
        "heart" => heart(rng),
        "oval" => oval(rng),
        "pentagon" => pentagon(rng),
        "pill" => pill(rng),
        "pixelcircle" => pixelcircle(rng),
        "pixeltriangle" => pixeltriangle(rng),
        "puffy" => puffy(rng),
        "puffydiamond" => puffydiamond(rng),
        "semicircle" => semicircle(rng),
        "slanted" => slanted(rng),
        "softboom" => softboom(rng),
        "softburst" => softburst(rng),
        "square" => square(rng),
        "sunny" => sunny(rng),
        "triangle" => triangle(rng),
        "verysunny" => verysunny(rng),
        _ => circle(64),
    };
    (kind, pts)
}