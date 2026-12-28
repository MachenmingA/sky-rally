//! No heap, textures, or second screen. World groups draw back to front.
//! Only the aircraft has intersecting parts. Its depth is kept in short strips.
use crate::{color::*, math::*};
// World coordinates and hit regions retain the same scale on both builds.
// Geometry and the depth test operate on physical pixels.
#[cfg(hd)]
pub const SS: usize = 2;
#[cfg(not(hd))]
pub const SS: usize = 1;
pub const RW: usize = W * SS;
pub const W: usize = 480;
pub const H: usize = 270;
pub const WIDTH: i32 = W as i32;
pub const HEIGHT: i32 = H as i32;
pub const CX: i32 = WIDTH / 2;
#[cfg(full_depth)]
pub const STRIP: usize = H;
#[cfg(not(full_depth))]
pub const STRIP: usize = 5;
#[cfg(rows45)]
pub const ROWS: usize = 45;
#[cfg(rows90)]
pub const ROWS: usize = 90;
#[cfg(rows54)]
pub const ROWS: usize = 54;
#[cfg(rows30)]
pub const ROWS: usize = 30;
#[cfg(rows18)]
pub const ROWS: usize = 18;
#[cfg(rows15)]
pub const ROWS: usize = 15;
#[cfg(not(any(rows45, rows90, rows54, rows30, rows18, rows15)))]
pub const ROWS: usize = H;

#[repr(C)]
pub struct Bitmap {
    pub size: u32,
    pub width: i32,
    pub height: i32,
    pub planes: u16,
    pub bits: u16,
    pub compression: u32,
    pub bytes: u32,
    pub xpm: i32,
    pub ypm: i32,
    pub used: u32,
    pub important: u32,
    pub pal: [u32; 256],
}
pub struct Canvas {
    pub bmp: Bitmap,
    pub px: [u8; RW * ROWS * SS],
    pub top: i32,
    depth: [u16; RW * STRIP * SS],
    band: i32,
    pub theme: usize,
}

#[derive(Clone, Copy)]
pub struct P {
    pub x: f32,
    pub y: f32,
    pub q: f32,
}
#[inline]
pub const fn p(x: f32, y: f32) -> P {
    P { x, y, q: 0. }
}
impl P {
    #[inline]
    pub fn offset(self, dx: f32, dy: f32) -> P {
        P {
            x: self.x + dx,
            y: self.y + dy,
            q: self.q,
        }
    }
    #[inline]
    pub fn mix(self, b: P, t: f32) -> P {
        P {
            x: lerp(self.x, b.x, t),
            y: lerp(self.y, b.y, t),
            q: lerp(self.q, b.q, t),
        }
    }
}
#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: V,
    pub f: f32,
    pub hy: f32,
    pub cx: f32,
}
impl Camera {
    #[inline]
    pub fn project(&self, w: V) -> P {
        let a = w - self.eye;
        let z = a.z.max(0.25);
        let s = self.f / z;
        P {
            x: self.cx + a.x * s,
            y: self.hy - a.y * s,
            q: 245760. / z,
        }
    }
    #[inline]
    pub fn factor(&self, z: f32) -> f32 {
        self.f / (z - self.eye.z).max(0.25)
    }
}
impl Canvas {
    pub fn init(&mut self) {
        self.bmp.size = 40;
        self.bmp.width = RW as i32;
        self.bmp.height = -((ROWS * SS) as i32);
        self.bmp.planes = 1;
        self.bmp.bits = 8;
        self.bmp.used = 256;
        self.theme = 255;
    }
    pub fn set_theme(&mut self, theme: usize) {
        if self.theme != theme {
            palette(&mut self.bmp.pal, theme);
            self.theme = theme;
        }
    }
    #[inline]
    pub fn dot(&mut self, x: i32, y: i32, c: Ink) {
        let y = y - self.top;
        if (x as u32) < W as u32 && (y as u32) < ROWS as u32 {
            for dy in 0..SS {
                let i = (y as usize * SS + dy) * RW + x as usize * SS;
                self.px[i..i + SS].fill(c)
            }
        }
    }
    /// Horizontal runs include the first pixel and exclude the end.
    #[inline]
    pub fn span(&mut self, x: i32, x2: i32, y: i32, c: Ink) {
        let y = y - self.top;
        if (y as u32) >= ROWS as u32 {
            return;
        }
        let l = x.max(0);
        let r = x2.min(WIDTH);
        if r > l {
            for dy in 0..SS {
                let i = (y as usize * SS + dy) * RW;
                self.px[i + l as usize * SS..i + r as usize * SS].fill(c);
            }
        }
    }
    pub fn fine_span(&mut self, x0: i32, x1: i32, y: i32, c: Ink) {
        let row = y - self.top * SS as i32;
        if row < 0 || row >= (ROWS * SS) as i32 {
            return;
        }
        let (l, r) = (x0.max(0), x1.min(RW as i32));
        if l < r {
            let start = row as usize * RW;
            self.px[start + l as usize..start + r as usize].fill(c);
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        for j in y.max(self.top)..(y + h).min(self.top + ROWS as i32) {
            self.span(x, x + w, j, c)
        }
    }
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, slope: f32, c: Ink) {
        for j in (self.top - y).max(0)..h.min(self.top + ROWS as i32 - y) {
            let a = round((h - j) as f32 * slope);
            self.span(x + a, x + a + w, y + j, c);
        }
    }
    pub fn disc(&mut self, x: i32, y: i32, r: i32, c: Ink) {
        for j in (-r).max(-y)..=r.min(HEIGHT - 1 - y) {
            let n = sqrt((r * r - j * j) as f32) as i32;
            self.span(x - n, x + n + 1, y + j, c);
        }
    }
    pub fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, c: Ink) {
        let rr = ry.max(1) as f32;
        for j in (-ry).max(-y)..=ry.min(HEIGHT - 1 - y) {
            let n = round(sqrt((1. - sq(j as f32 / rr)).max(0.)) * rx as f32);
            self.span(x - n, x + n + 1, y + j, c);
        }
    }
    pub fn spark(&mut self, x: i32, y: i32, r: i32, c: Ink) {
        self.span(x - r, x + r + 1, y, c);
        for j in 1..=r {
            let a = r / (j * 3);
            self.span(x - a, x + a + 1, y - j, c);
            self.span(x - a, x + a + 1, y + j, c);
        }
    }
    pub fn line(&mut self, a: P, b: P, c: Ink) {
        if a.y.max(b.y) < self.top as f32 - 1.
            || a.y.min(b.y) > (self.top + ROWS as i32) as f32 + 1.
        {
            return;
        }
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let mut t0 = 0f32;
        let mut t1 = 1f32;
        for (x, d, max) in [
            (a.x, dx, WIDTH as f32 - 0.5),
            (a.y, dy, HEIGHT as f32 - 0.5),
        ] {
            if d.abs() < 0.00001 {
                if x < -0.5 || x > max {
                    return;
                }
            } else {
                let u = (-0.5 - x) / d;
                let v = (max - x) / d;
                t0 = t0.max(u.min(v));
                t1 = t1.min(u.max(v));
            }
        }
        if t1 < t0 {
            return;
        }
        let n = (dx.abs().max(dy.abs()) * SS as f32 * (t1 - t0)) as i32 + 1;
        let mut x = a.x + dx * t0;
        let mut y = a.y + dy * t0;
        let step = (t1 - t0) / (n as f32);
        for _ in 0..=n {
            let cx = round(x * SS as f32);
            let cy = round(y * SS as f32);
            for j in 0..SS as i32 {
                self.fine_span(cx, cx + SS as i32, cy + j, c);
            }
            x += dx * step;
            y += dy * step;
        }
    }
    #[inline]
    pub fn linei(&mut self, x: i32, y: i32, x2: i32, y2: i32, c: Ink) {
        self.line(p(x as f32, y as f32), p(x2 as f32, y2 as f32), c)
    }
    #[inline]
    pub fn tri(&mut self, a: P, b: P, c: P, ink: Ink) {
        self.raster::<false>(a, b, c, ink);
    }
    #[inline]
    pub fn quad(&mut self, a: P, b: P, c: P, d: P, ink: Ink) {
        self.tri(a, b, c, ink);
        self.tri(a, c, d, ink)
    }
    pub fn clear_band(&mut self, top: i32) {
        self.band = top;
        self.depth.fill(0);
    }
    #[inline]
    pub fn face(&mut self, a: P, b: P, c: P, ink: Ink) {
        let y = self.band as f32;
        if a.y.max(b.y).max(c.y) < y || a.y.min(b.y).min(c.y) >= y + STRIP as f32 {
            return;
        }
        self.raster::<true>(a, b, c, ink);
    }
    /// Scanline triangles with a top-left fill rule and reciprocal depth.
    #[inline(never)]
    fn raster<const DEPTH: bool>(&mut self, mut a: P, mut b: P, mut c: P, ink: Ink) {
        if a.y > b.y {
            core::mem::swap(&mut a, &mut b)
        }
        if b.y > c.y {
            core::mem::swap(&mut b, &mut c)
        }
        if a.y > b.y {
            core::mem::swap(&mut a, &mut b)
        }
        let (lower, upper) = if DEPTH {
            (
                self.band.max(self.top),
                (self.band + STRIP as i32).min(self.top + ROWS as i32),
            )
        } else {
            (self.top, self.top + ROWS as i32)
        };
        let lower = lower * SS as i32;
        let upper = upper * SS as i32;
        for point in [&mut a, &mut b, &mut c] {
            point.x *= SS as f32;
            point.y *= SS as f32;
        }
        let top = round(a.y).max(lower);
        let bottom = round(c.y).min(upper);
        if bottom <= top || a.x.max(b.x).max(c.x) <= 0. || a.x.min(b.x).min(c.x) >= RW as f32 {
            return;
        }
        let slope = (c.x - a.x) / (c.y - a.y);
        let dq = (c.q - a.q) / (c.y - a.y);
        let area = b.x - a.x - slope * (b.y - a.y);
        if area.abs() < 0.00001 {
            return;
        }
        let qx = (b.q - a.q - dq * (b.y - a.y)) / area;
        let middle = round(b.y).clamp(top, bottom);
        for (from, to, u, v) in [(top, middle, a, b), (middle, bottom, b, c)] {
            if to <= from {
                continue;
            }
            let s = (v.x - u.x) / (v.y - u.y);
            for yi in from..to {
                let yy = yi as f32 + 0.5;
                let aa = a.x + slope * (yy - a.y);
                let bb = u.x + s * (yy - u.y);
                let x0 = round(aa.min(bb)).max(0);
                let x1 = round(aa.max(bb)).min(RW as i32);
                if x0 >= x1 {
                    continue;
                }
                let row = (yi - self.top * SS as i32) as usize * RW;
                let sl = &mut self.px[row + x0 as usize..row + x1 as usize];
                if DEPTH {
                    let j = (yi - self.band * SS as i32) as usize * RW;
                    let zs = &mut self.depth[j + x0 as usize..j + x1 as usize];
                    let mut depth = a.q + dq * (yy - a.y) + qx * (x0 as f32 + 0.5 - aa);
                    for (z, px) in zs.iter_mut().zip(sl.iter_mut()) {
                        let iz = depth as u16;
                        if iz >= *z {
                            *z = iz;
                            *px = ink
                        }
                        depth += qx;
                    }
                } else {
                    sl.fill(ink)
                }
            }
        }
    }
}
