#[derive(Clone)]
pub struct Mask {
    pub w: usize,
    pub h: usize,
    pub d: Vec<u8>,
}

impl Mask {
    pub fn new(w: usize, h: usize) -> Mask {
        Mask { w, h, d: vec![0u8; w * h] }
    }

    fn span(&mut self, y: i64, xa: f64, xb: f64, v: u8) {
        if y < 0 || y >= self.h as i64 {
            return;
        }
        let mut i0 = (xa - 0.5).ceil() as i64;
        let mut i1 = (xb - 0.5).ceil() as i64 - 1;
        if i0 < 0 {
            i0 = 0;
        }
        if i1 >= self.w as i64 {
            i1 = self.w as i64 - 1;
        }
        if i1 < i0 {
            return;
        }
        let base = y as usize * self.w;
        let a = base + i0 as usize;
        let b = base + i1 as usize;
        self.d[a..=b].fill(v);
    }

    pub fn fill_polygon(&mut self, pts: &[(f64, f64)], v: u8) {
        let n = pts.len();
        if n < 3 {
            return;
        }
        let mut ymin = f64::MAX;
        let mut ymax = f64::MIN;
        for p in pts {
            if p.1 < ymin {
                ymin = p.1;
            }
            if p.1 > ymax {
                ymax = p.1;
            }
        }
        let y_start = ymin.floor().max(0.0) as i64;
        let y_end = ymax.ceil().min(self.h as f64 - 1.0) as i64;
        let mut xs: Vec<(f64, i32)> = Vec::new();
        let mut y = y_start;
        while y <= y_end {
            let yc = y as f64 + 0.5;
            xs.clear();
            for i in 0..n {
                let p = pts[i];
                let q = pts[(i + 1) % n];
                if p.1 <= yc && q.1 > yc {
                    xs.push((p.0 + (yc - p.1) * (q.0 - p.0) / (q.1 - p.1), 1));
                } else if q.1 <= yc && p.1 > yc {
                    xs.push((p.0 + (yc - p.1) * (q.0 - p.0) / (q.1 - p.1), -1));
                }
            }
            if xs.len() >= 2 {
                xs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                let mut wind = 0i32;
                let mut start = 0.0f64;
                for &(x, dir) in &xs {
                    let prev = wind;
                    wind += dir;
                    if prev == 0 && wind != 0 {
                        start = x;
                    } else if prev != 0 && wind == 0 {
                        self.span(y, start, x, v);
                    }
                }
            }
            y += 1;
        }
    }

    pub fn fill_disc(&mut self, cx: f64, cy: f64, r: f64, v: u8) {
        if r <= 0.0 {
            return;
        }
        let y0 = (cy - r).floor().max(0.0) as i64;
        let y1 = (cy + r).ceil().min(self.h as f64 - 1.0) as i64;
        let mut y = y0;
        while y <= y1 {
            let dy = y as f64 + 0.5 - cy;
            let d2 = r * r - dy * dy;
            if d2 >= 0.0 {
                let half = d2.sqrt();
                self.span(y, cx - half, cx + half, v);
            }
            y += 1;
        }
    }

    fn segment_quad(a: (f64, f64), b: (f64, f64), r: f64) -> Option<[(f64, f64); 4]> {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = dx.hypot(dy);
        if len < 1e-9 {
            return None;
        }
        let nx = -dy / len * r;
        let ny = dx / len * r;
        Some([
            (a.0 + nx, a.1 + ny),
            (b.0 + nx, b.1 + ny),
            (b.0 - nx, b.1 - ny),
            (a.0 - nx, a.1 - ny),
        ])
    }

    pub fn line_round(&mut self, a: (f64, f64), b: (f64, f64), width: f64, v: u8) {
        let r = width / 2.0;
        if let Some(q) = Mask::segment_quad(a, b, r) {
            self.fill_polygon(&q, v);
        }
        self.fill_disc(a.0, a.1, r, v);
        self.fill_disc(b.0, b.1, r, v);
    }

    pub fn stroke_closed(&mut self, pts: &[(f64, f64)], width: f64, v: u8) {
        let n = pts.len();
        let r = width / 2.0;
        for i in 0..n {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            if let Some(q) = Mask::segment_quad(a, b, r) {
                self.fill_polygon(&q, v);
            }
            self.fill_disc(a.0, a.1, r, v);
        }
    }

    pub fn multiply(&self, o: &Mask) -> Mask {
        let mut out = self.clone();
        for i in 0..out.d.len() {
            out.d[i] = ((self.d[i] as u32 * o.d[i] as u32 + 127) / 255) as u8;
        }
        out
    }

    pub fn apply_lut(&mut self, t: &[u8; 256]) {
        for p in self.d.iter_mut() {
            *p = t[*p as usize];
        }
    }

    pub fn ramp_table(lo: i32, hi: i32) -> [u8; 256] {
        let mut t = [0u8; 256];
        for v in 0..256i32 {
            t[v as usize] = if v <= lo {
                0
            } else if v >= hi {
                255
            } else {
                ((v - lo) * 255 / (hi - lo)) as u8
            };
        }
        t
    }

    pub fn blurred(&self, sigma: f64) -> Mask {
        let len = self.w * self.h;
        let mut buf = Vec::with_capacity(len);
        for &v in &self.d {
            buf.push(v as f32);
        }
        gaussian_blur_f32(&mut buf, self.w, self.h, sigma);
        let mut d = Vec::with_capacity(len);
        for &v in &buf {
            d.push((v + 0.5).clamp(0.0, 255.0) as u8);
        }
        Mask { w: self.w, h: self.h, d }
    }

    pub fn blurred_fast(&self, sigma: f64) -> Mask {
        if sigma < 8.0 || self.w < 64 || self.h < 64 {
            return self.blurred(sigma);
        }
        let scale = 4;
        let sw = self.w.div_ceil(scale);
        let sh = self.h.div_ceil(scale);
        let mut small = Vec::with_capacity(sw * sh);
        for y in 0..sh {
            let src_y = (y * scale).min(self.h - 1);
            for x in 0..sw {
                let src_x = (x * scale).min(self.w - 1);
                small.push(self.d[src_y * self.w + src_x] as f32);
            }
        }
        let ssigma = sigma / scale as f64;
        gaussian_blur_f32(&mut small, sw, sh, ssigma);
        let mut d = Vec::with_capacity(self.w * self.h);
        for y in 0..self.h {
            let sy = (y as f32 / scale as f32).min(sh as f32 - 1.0);
            let sy0 = sy.floor() as usize;
            let sy1 = (sy0 + 1).min(sh - 1);
            let fy = sy - sy0 as f32;
            for x in 0..self.w {
                let sx = (x as f32 / scale as f32).min(sw as f32 - 1.0);
                let sx0 = sx.floor() as usize;
                let sx1 = (sx0 + 1).min(sw - 1);
                let fx = sx - sx0 as f32;
                let v00 = small[sy0 * sw + sx0];
                let v01 = small[sy0 * sw + sx1];
                let v10 = small[sy1 * sw + sx0];
                let v11 = small[sy1 * sw + sx1];
                let v0 = v00 + (v01 - v00) * fx;
                let v1 = v10 + (v11 - v10) * fx;
                let v = v0 + (v1 - v0) * fy;
                d.push((v + 0.5).clamp(0.0, 255.0) as u8);
            }
        }
        Mask { w: self.w, h: self.h, d }
    }
}

// ────────────────── IIR Recursive Gaussian (Young & van Vliet) ──────────────
// O(1) per pixel regardless of sigma. Massive win for large sigma at high res.

struct IirCoeffs {
    a0: f32, a1: f32, a2: f32, a3: f32,
    b1: f32, b2: f32,
}

fn iir_coeffs(sigma: f64) -> IirCoeffs {
    let s = sigma as f32;
    if s <= 0.5 {
        return IirCoeffs { a0: 1.0, a1: 0.0, a2: 0.0, a3: 0.0, b1: 0.0, b2: 0.0 };
    }
    let q = if s < 2.5 {
        3.97156 - 4.14554 * s.sqrt() + 2.14231 * s - 0.43273 * s * s.sqrt() + 0.03443 * s * s
    } else {
        0.98711 * s - 0.96330
    };
    let q2 = q * q;
    let q3 = q2 * q;

    let b1 = -4.0 * q;
    let b2 = 6.0 * q2;
    let b3 = -4.0 * q3;
    let b4 = q3 * q;

    let a0 = 1.0 - b1 - b2 - b3 - b4;
    let a1 = b1 + 2.0 * b2 + 3.0 * b3 + 4.0 * b4;
    let a2 = -(b2 + 3.0 * b3 + 6.0 * b4);
    let a3 = b3 + 4.0 * b4;

    let scale = 1.0 / (a0 + a1 + a2 + a3);

    IirCoeffs {
        a0: a0 * scale,
        a1: a1 * scale,
        a2: a2 * scale,
        a3: a3 * scale,
        b1: -b1,
        b2: -b2,
    }
}

fn iir_horizontal_pass(buf: &mut [f32], w: usize, h: usize, c: &IirCoeffs) {
    let a0 = c.a0;
    let a1 = c.a1;
    let a2 = c.a2;
    let a3 = c.a3;
    let b1 = c.b1;
    let b2 = c.b2;

    for y in 0..h {
        let row = &mut buf[y * w..(y + 1) * w];
        let mut y1 = 0.0f32;
        let mut y2 = 0.0f32;
        let mut x1 = 0.0f32;
        let mut x2 = 0.0f32;
        let mut x3 = 0.0f32;
        for &x0 in row.iter() {
            let out = a0 * x0 + a1 * x1 + a2 * x2 + a3 * x3 + b1 * y1 + b2 * y2;
            x3 = x2;
            x2 = x1;
            x1 = x0;
            y2 = y1;
            y1 = out;
        }
        row.fill(y1);
        y1 = 0.0;
        y2 = 0.0;
        x1 = 0.0;
        x2 = 0.0;
        x3 = 0.0;
        for &x0 in row.iter().rev() {
            let out = a0 * x0 + a1 * x1 + a2 * x2 + a3 * x3 + b1 * y1 + b2 * y2;
            x3 = x2;
            x2 = x1;
            x1 = x0;
            y2 = y1;
            y1 = out;
        }
        row.fill(y1);
    }
}

fn iir_vertical_pass(buf: &mut [f32], w: usize, h: usize, c: &IirCoeffs) {
    let mut tmp = vec![0f32; w * h];
    for (y, row) in buf.chunks_exact(w).enumerate() {
        for (x, &val) in row.iter().enumerate() {
            tmp[x * h + y] = val;
        }
    }
    iir_horizontal_pass(&mut tmp, h, w, c);
    for (y, row) in buf.chunks_exact_mut(w).enumerate() {
        for (x, val) in row.iter_mut().enumerate() {
            *val = tmp[x * h + y];
        }
    }
}

#[allow(clippy::unused_self, clippy::unnecessary_wraps, clippy::needless_pass_by_value, unused)]
fn gaussian_blur_f32(buf: &mut Vec<f32>, w: usize, h: usize, sigma: f64) {
    if w == 0 || h == 0 || sigma <= 0.0 {
        return;
    }
    let c = iir_coeffs(sigma);
    iir_horizontal_pass(buf, w, h, &c);
    iir_vertical_pass(buf, w, h, &c);
}