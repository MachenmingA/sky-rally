use crate::{color::*, draw::*, math::*};
#[derive(Clone, Copy)]
pub struct Island {
    pub at: V,
    pub size: f32,
    pub height: f32,
    pub seed: u32,
    pub kind: u8,
}

fn cone(g: &mut Canvas, cam: &Camera, at: V, base: f32, top: f32, h: f32, c: Ink, s: Ink, l: Ink) {
    let p = cam.project(at);
    let end = cam.project(at + Y * h);
    let k = cam.factor(at.z);
    let (rb, rt) = (base * k, top * k);
    let down = (p.y - cam.hy) * base / (at.z - cam.eye.z);
    let up = (end.y - cam.hy) * top / (at.z - cam.eye.z);
    let aa = p.offset(-rb, 0.);
    let ab = p.offset(-rb * 0.42, down * 0.9);
    let ac = p.offset(rb * 0.48, down * 0.87);
    let ad = p.offset(rb, 0.);
    let ba = end.offset(-rt, 0.);
    let bb = end.offset(-rt * 0.42, up * 0.9);
    let bc = end.offset(rt * 0.48, up * 0.87);
    let bd = end.offset(rt, 0.);
    g.quad(aa, ab, bb, ba, s);
    g.quad(ab, ac, bc, bb, c);
    g.quad(ac, ad, bd, bc, l);
    if up > 0. {
        g.oval(round(end.x), round(end.y), round(rt), round(up), l)
    }
}
fn pine(g: &mut Canvas, cam: &Camera, p0: V, h: f32, l: Ink) {
    let base = cam.project(p0);
    let f = cam.factor(p0.z) * h;
    let tip = base.offset(0., -f);
    g.line(base, base.offset(0., -f * 0.31), ROCK + l);
    for j in 0..2 {
        let z = j as f32;
        let b = base.offset(0., -(0.11 + 0.28 * z) * f);
        let t = tip.offset(0., (1. - z) * f * 0.27);
        let r = f * (0.26 - 0.07 * z);
        g.tri(b.offset(-r, 0.), b.offset(-r * 0.21, 0.02 * f), t, LEAF + l);
        g.tri(
            b.offset(-r * 0.26, 0.02 * f),
            b.offset(r, 0.),
            t,
            LEAF + 1 + l + j,
        );
    }
}
fn lighthouse(g: &mut Canvas, cam: &Camera, base: V, k: f32, t: f32, l: Ink) {
    let color = if l >= 24 { SAND + l } else { IVORY + 7 };
    let stripe = if l >= 24 { SAND + 1 + l } else { SCARLET + 5 };
    let mut at = base;
    cone(
        g,
        cam,
        at,
        1.33 * k,
        1.14 * k,
        0.42 * k,
        ROCK + l,
        ROCK + l,
        ROCK + 2 + l,
    );
    at = at + Y * (k * 0.42);
    for j in 0..4 {
        let r = 1.02 - j as f32 * 0.088;
        let c = if j % 2 == 0 { color } else { stripe };
        cone(
            g,
            cam,
            at,
            k * r,
            k * (r - 0.088),
            k * 1.47,
            c - 2,
            c - 4,
            c,
        );
        let a = cam.project(at + Y * k * 0.48 - Z * (r * k));
        let h = cam.factor(at.z) * k;
        g.rect(
            round(a.x - h * 0.15),
            round(a.y - h * 0.35),
            round(h * 0.22).max(1),
            round(h * 0.47).max(1),
            ROCK + l,
        );
        at = at + Y * (k * 1.47);
    }
    cone(
        g,
        cam,
        at,
        k * 0.92,
        k * 1.03,
        k * 0.26,
        METAL + 1,
        METAL,
        METAL + 4,
    );
    at = at + Y * (k * 0.26);
    cone(
        g,
        cam,
        at,
        k * 0.63,
        k * 0.63,
        k * 1.05,
        YELLOW + 5,
        ORANGE,
        IVORY + 7,
    );
    let b = cam.project(at);
    let u = cam.factor(at.z) * k;
    for n in [-1., 0., 1.] {
        g.line(
            b.offset(n * u * 0.64, 0.),
            b.offset(n * u * 0.64, -u),
            METAL + 2,
        );
    }
    at = at + Y * (k * 1.05);
    cone(
        g,
        cam,
        at,
        k * 1.,
        k * 0.14,
        k * 0.71,
        SCARLET + 4,
        SCARLET + 1,
        SCARLET + 6,
    );
    let tip = cam.project(at + Y * (k * 1.39));
    g.line(tip, tip.offset(0., 0.74 * u), INK);
    if cos(t * 2.6) > 0.48 {
        g.spark(
            round(b.x + sin(t * 2.6) * u),
            round(b.y - u * 0.54),
            round(u * 0.74).max(2),
            WHITE,
        );
    }
}
fn windmill(g: &mut Canvas, cam: &Camera, base: V, h: f32, t: f32) {
    cone(
        g,
        cam,
        base,
        h * 0.066,
        h * 0.029,
        h,
        IVORY + 5,
        IVORY + 2,
        WHITE,
    );
    let center = cam.project(base + Y * h);
    let r = h * cam.factor(base.z) * 0.67;
    for j in 0..3 {
        let a = t + TAU * j as f32 / 3.;
        let tip = center.offset(cos(a) * r, sin(a) * r);
        let m = center.mix(tip, 0.27);
        let side = m.offset(-sin(a) * r * 0.105, cos(a) * r * 0.105);
        g.tri(center, center.mix(tip, 0.985), side, IVORY + 6);
        g.tri(
            side,
            tip,
            side.mix(tip, 0.83)
                .offset(-sin(a) * r * 0.024, cos(a) * r * 0.024),
            SCARLET + 6,
        );
        g.line(center, tip, WHITE);
    }
    g.disc(
        round(center.x),
        round(center.y),
        round(r * 0.084).max(1),
        METAL + 4,
    );
}
fn hut(g: &mut Canvas, cam: &Camera, base: V, w: f32) {
    let b = cam.project(base);
    let q = w * cam.factor(base.z);
    g.quad(
        b.offset(-q, 0.),
        b.offset(q, 0.),
        b.offset(q, -q * 0.84),
        b.offset(-q, -q * 0.84),
        IVORY + 6,
    );
    g.quad(
        b.offset(-q * 1.20, -q * 0.73),
        b.offset(q * 1.21, -q * 0.73),
        b.offset(q * 0.75, -q * 1.24),
        b.offset(-q * 0.75, -q * 1.24),
        SCARLET + 4,
    );
    g.tri(
        b.offset(-q * 1.18, -q * 0.76),
        b.offset(-q * 0.20, -q * 0.76),
        b.offset(-q * 0.73, -q * 1.22),
        SCARLET + 2,
    );
    g.rect(
        round(b.x - q * 0.66),
        round(b.y - q * 0.53),
        round(q * 0.34).max(1),
        round(q * 0.53).max(1),
        ROCK,
    );
    g.rect(
        round(b.x + q * 0.33),
        round(b.y - q * 0.53),
        round(q * 0.36).max(1),
        round(q * 0.32).max(1),
        GLASS + 3,
    );
}
pub fn draw_island(g: &mut Canvas, cam: &Camera, is: Island, t: f32) {
    let d = is.at.z - cam.eye.z;
    let r = is.size;
    let h = is.height;
    let seed = is.seed;
    if d < r * 0.74 + 1. || d > 300. {
        return;
    }
    let center = cam.project(is.at);
    let f = cam.factor(is.at.z);
    if center.x + r * f * 1.9 < 0. || center.x - r * f * 1.9 > WIDTH as f32 {
        return;
    }
    let l = if d > 177. {
        36
    } else if d > 121. {
        24
    } else if d > 74. {
        12
    } else {
        0
    };
    let highest = (h + 16. * (r * 0.101).clamp(0.47, 1.56) - cam.eye.y).max(0.);
    if cam.hy - highest * cam.f / (d - r * 0.91).max(0.5) > (g.top + ROWS as i32 + 3) as f32 {
        return;
    }
    if cam.hy + cam.eye.y * cam.f / (d - r * 1.15).max(0.5) < (g.top - 6) as f32 {
        return;
    }
    let detail = d < 156.;
    let mut lower = [p(0., 0.); 16];
    let mut middle = lower;
    let mut tops = lower;
    let mut tips = lower;
    let mut beach = lower;
    // A broken octagonal basalt shelf with a strip of white sand below.
    for j in 0..16 {
        let a = j as f32 * TAU / 16.;
        let k = seed + 47 * j as u32;
        let dir = v(cos(a), 0., sin(a) * 0.70) * (r * (0.91 + rand(k) * 0.18));
        let edge = is.at + dir;
        let height = h * (0.88 + rand(k + 99) * 0.18);
        beach[j] = cam.project(is.at + dir * (1.04 + rand(k + 27) * 0.14));
        lower[j] = cam.project(edge + Y * 0.34);
        middle[j] = cam.project(is.at + dir * (0.80 + rand(k + 3) * 0.12) + Y * (height * 0.61));
        tops[j] = cam.project(is.at + dir * (0.78 + rand(k + 9) * 0.08) + Y * (height - 0.39));
        tips[j] = cam.project(is.at + dir * 0.70 + Y * height);
    }
    let ry = round((center.y - cam.hy) * r / d * 0.94);
    let rx = round(r * f * 1.46);
    g.oval(
        round(center.x),
        round(center.y),
        rx,
        ry.max(1),
        FOAM + 1 + l,
    );
    g.oval(
        round(center.x),
        round(center.y),
        round(r * f * 1.24),
        round(ry as f32 * 0.85),
        FOAM + 2 + l,
    );
    for k in 0..14 {
        let h0 = seed + k * 37;
        let xx = round(center.x + signed(h0) * rx as f32 * 1.13);
        let yy = round(center.y + signed(h0 + 1) * ry as f32);
        g.span(xx - round(f), xx + round(f * 0.9), yy, FOAM + l);
    }
    for j in (0..8).chain((8..16).rev()) {
        let j2 = (j + 1) % 16;
        let k = rand(seed + j as u32 * 11);
        let shade = ((j as f32 - 8.) * 0.19 + k * 1.42).clamp(0., 2.) as u8;
        g.tri(beach[j], beach[j2], center, SAND + l);
        g.quad(beach[j], beach[j2], lower[j2], lower[j], SAND + l);
        g.line(beach[j], beach[j2], FOAM + l);
        g.tri(lower[j], lower[j2], middle[j2], ROCK + shade + l);
        g.tri(
            lower[j],
            middle[j2],
            middle[j],
            ROCK + l + (shade + 1).min(2),
        );
        g.tri(middle[j], middle[j2], tops[j], ROCK + l + shade);
        g.tri(
            tops[j],
            middle[j2],
            tops[j2],
            ROCK + l + ((k * 3.) as u8).min(2),
        );
        g.quad(
            tops[j],
            tops[j2],
            tips[j2],
            tips[j],
            LEAF + 1 + l + (shade % 2),
        );
    }
    let crown = is.at + Y * h;
    let ctr = cam.project(crown);
    for j in 0..16 {
        g.tri(
            ctr,
            tips[j],
            tips[(j + 1) % 16],
            LEAF + 2 + l + (j > 10) as u8,
        );
    }
    // Back and front rows are emitted separately to keep the skyline clean.
    for pass in 0..2 {
        for j in 0..10 {
            let a = seed + 431 + j * 73 + pass * 150;
            let x = signed(a) * 0.65;
            let z = (1. - pass as f32 * 2.) * (0.11 + rand(a + 1) * 0.3);
            if x * x + z * z > 0.44 || (pass == 1 && x.abs() < 0.34 && is.kind != 0) {
                continue;
            }
            let at = crown + v(x * r, -0.12, z * r * 0.70);
            pine(
                g,
                cam,
                at,
                (0.8 + 1.2 * rand(a + 2)) * (r * 0.15).min(2.15),
                l,
            );
        }
        if pass == 0 {
            let scale = (r * 0.093).clamp(0.35, 1.52);
            match is.kind {
                1 => {
                    lighthouse(g, cam, crown - X * (r * 0.088), scale, t, l);
                    if detail {
                        hut(
                            g,
                            cam,
                            crown + X * (r * 0.23) - Z * (r * 0.16),
                            scale * 1.26,
                        );
                    }
                }
                2 | 3 => {
                    windmill(g, cam, crown - X * (r * 0.29), scale * 7., t * 0.76);
                    windmill(g, cam, crown + X * (r * 0.14), scale * 8.6, t * 0.76 + 1.27);
                }
                4 => {
                    if detail {
                        for j in 0..3 {
                            hut(
                                g,
                                cam,
                                crown
                                    + v(
                                        (j as f32 - 1.) * r * 0.25,
                                        0.,
                                        signed(seed + j) * r * 0.16,
                                    ),
                                scale * 1.20,
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
pub fn sailboat(g: &mut Canvas, cam: &Camera, at: V, s: f32, t: f32) {
    if at.z < cam.eye.z + 8. || at.z > cam.eye.z + 145. {
        return;
    }
    let a = cam.project(at);
    let k = cam.factor(at.z) * s;
    if a.x < -k * 2. || a.x > WIDTH as f32 + 2. * k || a.y - 4. * k > HEIGHT as f32 {
        return;
    }
    g.oval(
        round(a.x),
        round(a.y),
        round(k * 1.91),
        round(k * 0.125),
        FOAM + 1,
    );
    g.line(a.offset(-2. * k, 0.), a.offset(2.2 * k, 0.), WAVE + 3);
    let foot = a.offset(0., -k * 0.39);
    let mast = foot.offset(sin(t * 1.8 + s) * k * 0.26, -k * 3.3);
    g.line(foot, mast, INK);
    g.quad(
        foot.offset(-1.40 * k, 0.),
        foot.offset(1.36 * k, 0.),
        a.offset(k * 0.98, 0.),
        a.offset(-0.87 * k, 0.),
        METAL + 1,
    );
    g.line(
        foot.offset(-1.34 * k, 0.),
        foot.offset(k * 1.37, 0.),
        SCARLET + 6,
    );
    g.tri(
        mast,
        foot.offset(-0.075 * k, -0.16 * k),
        foot.offset(-1.24 * k, -0.26 * k),
        WHITE,
    );
    g.tri(
        mast.mix(foot, 0.20),
        foot.offset(1.19 * k, -0.22 * k),
        foot.offset(0.12 * k, -0.17 * k),
        YELLOW + 5,
    );
}
