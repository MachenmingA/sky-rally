use crate::{color::*, draw::*, math::*};
include!("aero.rs");

pub struct Air {
    pts: [P; VERTICES],
    colors: [Ink; FACES],
    prepared: bool,
    top: i32,
    bottom: i32,
}
#[inline]
fn decode(k: usize) -> f32 {
    DATA[k] as i8 as f32
}
#[inline]
fn index(k: usize) -> usize {
    u16::from_le_bytes([DATA[k], DATA[k + 1]]) as usize
}
impl Air {
    pub fn start_frame(&mut self) {
        self.prepared = false;
    }
    fn transform(&mut self, cam: &Camera, m: Basis, t: f32) {
        let light = v(0.45, 0.84, -0.31).norm();
        let local = v(m.x.dot(light), m.y.dot(light), m.z.dot(light)).norm();
        let mut top = HEIGHT;
        let mut bottom = 0;
        let ang = t * 47.;
        for (i, pt) in self.pts.iter_mut().enumerate() {
            let j = i * 3;
            let mut u = v(decode(j), decode(j + 1), decode(j + 2)) * (1. / 48.);
            if i >= PROP {
                let (x, y) = rot(u.x, u.y + 0.01, ang);
                u.x = x;
                u.y = y - 0.01;
            }
            *pt = cam.project(m.pt(u));
            top = top.min(floor(pt.y));
            bottom = bottom.max(round(pt.y) + 1);
        }
        for (i, c) in self.colors.iter_mut().enumerate() {
            let k = 3 * VERTICES + i * 10;
            let n = v(decode(k + 7), decode(k + 8), decode(k + 9));
            let d = n.dot(local) * (1. / 120.);
            let mut value = (d * 4.1 + 3.15).clamp(0., 7.);
            if DATA[k + 6] == 2 {
                value = (value - 0.65).max(0.);
                if d > 0.88 {
                    value = 7.;
                }
            }
            *c = PLANE + 8 * DATA[k + 6] + value as u8;
        }
        self.prepared = true;
        self.top = top;
        self.bottom = bottom;
    }
    pub fn draw(&mut self, g: &mut Canvas, cam: &Camera, m: Basis, t: f32) {
        if !self.prepared {
            self.transform(cam, m, t);
        }
        if self.top - 4 > g.top + ROWS as i32 || self.bottom + 4 < g.top {
            return;
        }
        let mut y = self.top.max(g.top);
        while y < self.bottom.min(g.top + ROWS as i32) {
            g.clear_band(y);
            for (i, c) in self.colors.iter().enumerate() {
                let k = 3 * VERTICES + i * 10;
                let a = self.pts[index(k)];
                let b = self.pts[index(k + 2)];
                let d = self.pts[index(k + 4)];
                g.face(a, b, d, *c);
            }
            y += STRIP as i32;
        }
        // Navigation lights at the wing tips.
        for s in [-1., 1.] {
            let point = cam.project(m.pt(v(s * 2.29, 0.201, 0.08)));
            let x = round(point.x);
            let y = round(point.y);
            let col = if s < 0. { RED } else { MINT };
            g.span(x - 1, x + 2, y, col);
            if fract(t * 0.95) < 0.11 {
                g.spark(x, y, 2, WHITE)
            }
        }
    }
}
