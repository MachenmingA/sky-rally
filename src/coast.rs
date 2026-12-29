//! Orthographic shoreline tiles. Each island is built in layers: reef,
//! shoreline, vertical cliffs, crown, trees, and a rotating beacon.
use crate::{battle::*, color::*, draw::*, math::*};
pub const REEF: Ink = 16;
pub const DEEP: Ink = 24;
pub const PURPLE: Ink = 32;
pub const HAZARD: Ink = 40;
pub const GLOW: Ink = 48;
pub const LIME: Ink = 56;
pub const ALT_PLANE: f32 = 62.;
pub const ALT_CLOUD: f32 = 28.;
pub const ALT_BOSS: f32 = 68.;
pub const CAM_DIST: f32 = 520.;
pub const CAM_ZOOM: f32 = 0.74;
pub const CAM_TILT: f32 = 0.56;
pub const CAM_PITCH: f32 = 0.66;
pub const CAM_ORIGIN_Y: f32 = 152.;

#[inline]
pub fn project(wx: f32, wy: f32, wz: f32) -> (P, f32) {
    let depth = (CAM_DIST - wy * CAM_TILT - (wz - ALT_PLANE) * 0.85).max(160.);
    let k = (CAM_DIST * CAM_ZOOM) / depth;
    (
        p(
            240. + wx * k,
            CAM_ORIGIN_Y + (wy * CAM_PITCH - (wz - ALT_PLANE) * 0.78) * k,
        ),
        k,
    )
}
pub fn shades(g: &mut Canvas, theme: usize) {
    if g.theme == theme + 3 {
        return;
    }
    palette(&mut g.bmp.pal, theme % 3);
    g.theme = theme + 3;
    let p = &mut g.bmp.pal;
    crate::forge::palette_into(p);
    let (a, b, c, d) = match theme {
        1 => (0x372451, 0x75466d, 0xad5977, 0xffaa70),
        2 => (0x06142f, 0x102455, 0x154178, 0x468fc9),
        3 => (0x052c43, 0x07605e, 0x148171, 0x78c9a4),
        4 => (0x451e3d, 0x72364d, 0xad563a, 0xffb761),
        5 => (0x100e36, 0x292765, 0x503987, 0x866cc1),
        6 => (0x123053, 0x1a546e, 0x2e8297, 0x98cfdf),
        7 => (0x341645, 0x54285d, 0x973c6a, 0xff9150),
        8 => (0x0a092b, 0x181744, 0x293671, 0x8756b8),
        _ => (0x0e3252, 0x096182, 0x128f9e, 0x73d9c3),
    };
    for (k, colors) in [
        (REEF, [b, c, d]),
        (DEEP, [a, b, c]),
        (PURPLE, [0x120f34, 0x493279, 0x998cee]),
        (HAZARD, [0x581348, 0xc22e74, 0xff8291]),
        (GLOW, [0x005376, 0x15cce1, 0xb6fff4]),
        (LIME, [0x154042, 0x4fb564, 0xedff70]),
    ] {
        for j in 0..8 {
            p[k as usize + j] = if j < 4 {
                mix(colors[0], colors[1], j as f32 * 0.25)
            } else {
                mix(colors[1], colors[2], (j - 4) as f32 / 3.)
            };
        }
    }
    // The ocean always stays lower in contrast than enemies, gems, and shots.
    for j in 0..32 {
        let v = j as f32 / 31.;
        p[SEA as usize + j] = if v < 0.71 {
            mix(a, b, v / 0.71)
        } else {
            mix(b, c, (v - 0.71) / 0.29)
        };
    }
    for i in LAND..PLANE {
        p[i as usize] = mix(p[i as usize], b, 0.29);
    }
    let ramp = [
        0x5ebdcc, 0x89d6cc, 0xb7e8d9, 0x072741, 0x112f46, 0x254763, 0x406485, 0x6589a0, 0x98aac0,
        0x123b45, 0x10534a, 0x177756, 0x3b9055, 0x67b65c, 0xb2d567, 0x412d40, 0x773036, 0xac4831,
        0xdc7142, 0xb79470, 0xf4d9a2,
    ];
    let shade = match theme {
        0 => 0.12,
        1 | 3 | 6 => 0.27,
        _ => 0.46,
    };
    crate::forge::landmark_palette(p, b, shade * 0.9);
    for (i, color) in ramp.iter().enumerate() {
        p[GLINT as usize + i] = mix(*color, b, shade);
    }
    p[SAND as usize] = mix(0xe3bf7b, b, shade);
    p[SAND as usize + 1] = mix(0xbd8959, b, shade);
    let trees = match theme {
        1 => [0x332349, 0x763653, 0x9b4252, 0xc76445, 0xe69057, 0xffbd71],
        2 => [0x101c3a, 0x183454, 0x1d5367, 0x317585, 0x51a495, 0x83dcb1],
        4 => [0x291f35, 0x4d2f3c, 0x65334b, 0x803d49, 0xa45350, 0xf28350],
        5 | 8 => [0x101638, 0x252e57, 0x364373, 0x455793, 0x5282a9, 0x78c1dd],
        6 => [0x153251, 0x276086, 0x5c8da1, 0x8dc2cf, 0xb1e0d8, 0xe2f2de],
        7 => [0x282046, 0x4c2a5a, 0x83385e, 0xbd5783, 0xda7f9c, 0xf5b785],
        _ => [0x123b45, 0x10534a, 0x177756, 0x3b9055, 0x67b65c, 0xb2d567],
    };
    for (i, c) in trees.iter().enumerate() {
        p[GRASS as usize + i] = mix(*c, b, shade * 0.6);
    }
    if theme == 6 {
        p[SAND as usize] = 0x7db9c7;
        p[SAND as usize + 1] = 0x5187a7;
    }
}
const GLINT: Ink = 132;
const SLATE: Ink = 136;
const GRASS: Ink = 141;
const BARK: Ink = 147;
const TILE: Ink = 148;
const STUCCO: Ink = 151;

fn pine(g: &mut Canvas, x: i32, y: i32, r: i32, seed: u32) {
    let lit = (seed % 2) as u8;
    g.oval(x + 4, y + 1, r + 3, r / 2, GRASS);
    g.rect(x - 1, y - r, 2, r + 2, BARK);
    for j in 0..3 {
        let width = (r - 2 * j / 2).max(2);
        let h = y - j * (r - 1);
        let t = h - r - 1;
        g.tri(
            p((x - width - 1) as f32, h as f32),
            p(x as f32, t as f32),
            p((x + width + 1) as f32, h as f32),
            GRASS,
        );
        g.tri(
            p((x - width) as f32, (h - 1) as f32),
            p(x as f32, t as f32),
            p((x + width) as f32, (h - 1) as f32),
            GRASS + 1 + lit,
        );
        g.tri(
            p((x - width) as f32, (h - 2) as f32),
            p(x as f32, t as f32),
            p((x + 1) as f32, (h - 2) as f32),
            GRASS + 2 + lit + (j / 2) as u8,
        );
        g.span(x - width - 1, x - width + 2, h - 1, GRASS + 2 + lit);
        g.span(x + width - 2, x + width + 1, h - 1, GRASS + 1);
    }
    g.dot(x, y - 3 * r + 1, GRASS + 5);
}

fn house(g: &mut Canvas, x: i32, y: i32) {
    g.oval(x + 4, y, 10, 3, GRASS);
    g.rect(x - 7, y - 9, 14, 9, BARK);
    g.rect(x - 6, y - 8, 8, 7, STUCCO + 1);
    g.rect(x + 2, y - 8, 4, 7, STUCCO);
    g.rect(x - 4, y - 4, 2, 4, BARK);
    g.rect(x - 1, y - 5, 2, 2, SLATE + 1);
    g.rect(x + 4, y - 5, 1, 2, SLATE + 1);
    for j in 0..5 {
        g.span(x - 8 + j, x + 8 - j, y - 7 - j, TILE);
        g.span(x - 8 + j, x + j, y - 8 - j, TILE + 2);
        g.span(x + j, x + 8 - j, y - 8 - j, TILE + 1);
    }
    g.span(x - 5, x + 5, y - 12, STUCCO + 1);
    g.rect(x - 4, y - 14, 2, 4, SLATE + 2);
}

fn palm(g: &mut Canvas, x: i32, y: i32, dir: i32) {
    let h = y - 14;
    let xx = x + 5 * dir;
    g.linei(x, y, x + 2 * dir, y - 9, BARK);
    g.linei(xx, h, x + 2 * dir, y - 9, BARK);
    g.linei(xx - 1, h, x - 1, y, SLATE + 4);
    for s in [-1, 1] {
        for j in 0..3 {
            let w = [9, 7, 3][j] * s;
            let y1 = h + [4, -2, -6][j];
            let mid = xx + w * 2 / 3;
            let my = y1.min(h) - [2, 2, 1][j];
            let k = if s == 1 {
                GRASS + 1 + j as u8
            } else {
                GRASS + 2 + j as u8
            };
            g.tri(
                p(xx as f32, h as f32),
                p(mid as f32, my as f32),
                p((xx + w) as f32, y1 as f32),
                k,
            );
            g.linei(xx, h, mid, my, k + 1);
            g.linei(mid, my, xx + w, y1, k);
        }
    }
}

fn coast_rock(g: &mut Canvas, wx: f32, wy: f32, r: i32, key: u32, t: f32) {
    let (base, kb) = project(wx, wy, 0.);
    let rf = r as f32;
    let cliff_h = if r > 27 { 18. + (key % 10) as f32 } else { 11. };
    let (hi, kt) = project(wx, wy, cliff_h);
    let top = g.top;
    let low = g.top + ROWS as i32;
    if base.x + rf * kb * 1.9 < 0.
        || base.x - rf * kb * 1.9 > WIDTH as f32
        || base.y + rf * kb * 1.4 + 28. < top as f32
        || hi.y - rf * kt * 1.4 - 62. > low as f32
    {
        return;
    }
    let h = rf * 0.66;
    let theme = g.theme - 3;
    let wave = t * 1.75 + (key % 53) as f32;
    let mut ring_w = [pt(0., 0.); 20];
    let mut ring = [p(0., 0.); 20];
    let mut crown = [p(0., 0.); 20];
    for j in 0..20 {
        let a = TAU * (j as f32 + 0.15) / 20.;
        let f = 0.82 + rand(key + j as u32) * 0.23;
        let ox = cos(a) * rf * f;
        let oy = sin(a) * h * f;
        ring_w[j] = pt(wx + ox, wy + oy);
        ring[j] = project(wx + ox, wy + oy, 0.).0;
        crown[j] = project(wx + ox * 0.88, wy + oy * 0.88, cliff_h).0;
    }
    // Ground-level island shadow on the surrounding deep water.
    let (shc, _) = project(wx + 12., wy + 13., 0.);
    for j in 0..20 {
        let a = project(wx + 12. + (ring_w[j].x - wx) * 1.18, wy + 13. + (ring_w[j].y - wy) * 1.18, 0.).0;
        let b = project(
            wx + 12. + (ring_w[(j + 1) % 20].x - wx) * 1.18,
            wy + 13. + (ring_w[(j + 1) % 20].y - wy) * 1.18,
            0.,
        )
        .0;
        g.tri(shc, a, b, DEEP + 1);
    }
    for (mul, c) in [
        (1.61, REEF),
        (1.49, REEF + 1),
        (1.28, REEF + 3),
        (1.18, REEF + 4),
        (1.105, SAND),
        (1., SAND + 1),
    ] {
        for j in 0..20 {
            let a = base.mix(ring[j], mul);
            let b = base.mix(ring[(j + 1) % 20], mul);
            g.tri(base, a, b, c);
            if mul > 1.35 && (j + key as usize) % 3 == 0 {
                g.line(a, b, c + 1);
            }
            if mul == 1.18 && j % 5 != 0 {
                let amt = 0.019 * sin(wave + j as f32);
                g.line(
                    base.mix(a, 1. + amt),
                    base.mix(b, 1. + amt),
                    if j % 4 == 1 { GLINT + 1 } else { REEF + 7 },
                );
            }
            if mul == 1.105 && (j % 4 != 0) {
                g.line(a, b, GLINT + 1);
            }
        }
    }
    // Extruded 3D rock cliff walls around all camera-facing edges.
    for j in 0..20 {
        let j2 = (j + 1) % 20;
        let dy = ring_w[j].y - wy + ring_w[j2].y - wy;
        if dy < -h * 0.25 {
            continue;
        }
        let a = base.mix(ring[j], 0.92);
        let b = base.mix(ring[j2], 0.92);
        let h1 = crown[j];
        let h2 = crown[j2];
        let lit = if ring_w[j].x < wx { 2u8 } else { 0u8 };
        let k = SLATE + lit + ((j / 6) as u8).min(1);
        g.quad(a, b, h2, h1, k);
        g.tri(a, h1, h2, k + 1);
        g.line(a, b, SLATE);
        g.line(a, h1, k);
        g.line(a.mix(h1, 0.25), a.mix(h1, 0.89), k + 1);
        let u = a.mix(b, 0.65);
        let ut = h1.mix(h2, 0.65);
        g.line(u.mix(ut, 0.12), u.mix(ut, 0.72), k);
        g.line(a.mix(h1, 0.82), b.mix(h2, 0.82), GRASS);
        g.line(a.mix(h1, 0.90), b.mix(h2, 0.90), GRASS + 1);
    }
    for j in 0..20 {
        let a = crown[j];
        let b = crown[(j + 1) % 20];
        g.tri(hi, a, b, GRASS + 3);
        g.line(a, b, if j < 8 { GRASS + 4 } else { GRASS + 2 });
        if j % 2 == 0 {
            let q = a.mix(hi, 0.25);
            g.span(round(q.x) - 3, round(q.x) + 4, round(q.y), GRASS + 4);
        }
    }
    let sx = round(hi.x);
    let sy = round(hi.y);
    let count = if r > 30 { 11 } else { 4 };
    for j in 0..count {
        let seed = key + 41 * j;
        let xx = signed(seed) * rf * 0.66;
        let yy = (j as f32 / count as f32 - 0.5) * h * 0.94;
        if xx.abs() < 9. && r > 30 || xx.abs() + yy.abs() * 1.8 > rf * 0.9 {
            continue;
        }
        let (tx, tk) = project(wx + xx, wy + yy, cliff_h);
        if (j % 5 == 1 || r < 27) && matches!(theme, 0 | 1 | 3) {
            palm(g, round(tx.x), round(tx.y), if xx < 0. { -1 } else { 1 });
        } else {
            let sz = round((4. + (seed % 3) as f32) * tk / CAM_ZOOM).max(2);
            pine(g, round(tx.x), round(tx.y), sz, seed);
        }
    }
    if r >= 32 {
        if key % 2 == 1 && !matches!(theme, 6 | 8) {
            house(g, sx - 3, sy + 3);
            if r >= 41 {
                let (h2, _) = project(wx + 12., wy - 5., cliff_h);
                house(g, round(h2.x), round(h2.y));
            }
        } else {
            shoreline(g, sx, sy + 1, theme, t, key);
        }
    }
    if r >= 37 && !matches!(theme, 4 | 6 | 8) {
        let (pier, _) = project(wx - rf * 0.58, wy + h * 0.72, 0.);
        let (px, py) = (round(pier.x), round(pier.y));
        for k in 0..13 {
            let u = px - k;
            let v = py + k;
            g.span(u - 3, u + 5, v, if k % 3 == 0 { BARK } else { SLATE + 3 });
            if k % 4 == 0 {
                g.rect(u - 3, v - 3, 2, 5, BARK);
                g.rect(u + 3, v - 3, 2, 5, BARK);
                g.dot(u - 3, v - 3, STUCCO + 1);
                g.dot(u + 3, v - 3, STUCCO + 1);
            }
        }
    }
    for i in 0..7 {
        let u = signed(key + 17 * i) * rf * 1.56;
        let v = signed(key + 41 * i + 7) * h * 1.4;
        if u.abs() + 2. * v.abs() < rf * 1.3 {
            continue;
        }
        let (rp, rk) = project(wx + u, wy + v, 0.);
        let w = round((2. + (i % 3) as f32) * rk / CAM_ZOOM).max(2);
        let (ox, oy) = (round(rp.x), round(rp.y));
        g.oval(ox + 1, oy + 1, w + 2, 2, REEF + 4);
        g.oval(ox, oy, w, 2, SLATE + 1);
        g.span(ox - w, ox + 1, oy - 1, SLATE + 4);
        g.span(ox - w - 2, ox + w - 2, oy + 2, REEF + 7);
    }
}
// Distant landmarks use the same immutable grid and time as the water.
// None of these animations consumes combat random numbers.
fn shoreline(g: &mut Canvas, x: i32, y: i32, id: usize, t: f32, seed: u32) {
    let phase = t + (seed % 37) as f32;
    let on = p(x as f32, y as f32);
    if id == 0 || id == 2 {
        let lens = if id == 0 {
            on.offset(0., -30.)
        } else {
            on.offset(-3., -17.)
        };
        let d = cos(phase * 1.4);
        if d > 0.35 {
            let tip = lens.offset(d * 38., 8. + 6. * sin(phase * 1.4));
            g.tri(lens, tip.offset(0., -2.), tip.offset(0., 2.), SLATE + 2);
        }
    }
    if id == 4 {
        for i in 0..6 {
            let k = fract(phase * 0.22 + i as f32 / 6.);
            let a = on.offset(k * 21. + sin(k * 7.) * 4., -28. - k * 25.);
            let r = 2 + round(k * 5.);
            g.oval(
                round(a.x),
                round(a.y),
                r,
                r - 1,
                if k > 0.6 { SLATE + 1 } else { SLATE },
            );
        }
    }
    crate::forge::landmark(g, id, x, y);
    match id {
        0 => {
            let lit = sin(phase * 2.6);
            if lit > 0.68 {
                g.spark(x - 2, y - 31, 3, PAPER);
            }
        }
        1 => {
            let hub = on.offset(0., -22.);
            for j in 0..4 {
                let a = phase * 1.44 + j as f32 * PI * 0.5;
                let u = |r: f32, w: f32| {
                    hub.offset(cos(a) * r - sin(a) * w, (sin(a) * r + cos(a) * w) * 0.91)
                };
                g.quad(u(6., 0.), u(20., 0.), u(20., 4.), u(7., 2.), SLATE);
                g.quad(u(6., 0.), u(19., 0.), u(19., 3.), u(7., 2.), STUCCO + 1);
                for n in [9., 13., 17.] {
                    g.line(u(n, 0.), u(n, 3.), STUCCO);
                }
                g.line(hub, u(20., 0.), BARK);
            }
            g.disc(x, y - 22, 3, BARK);
            g.disc(x, y - 22, 2, STUCCO);
            g.dot(x - 1, y - 23, PAPER);
        }
        2 => {
            let a = on.offset(13., -31.);
            let v = |k: f32| a.offset(k * cos(phase), k * 0.33 * sin(phase));
            g.tri(v(-10.), v(10.), a.offset(0., 4.), SLATE + 3);
            g.line(v(-10.), v(10.), GLINT);
            if cos(phase) > 0.82 {
                g.spark(x + 13, y - 31, 2, GLINT + 1);
            }
        }
        3 => {
            for i in 0..3 {
                let xx = x + 9 + i * 4;
                g.span(xx, xx + 3, y + 1, STUCCO);
                g.dot(xx, y + 1, TILE + 2);
            }
        }
        4 => {
            for j in 0..7 {
                let k = fract(phase * 0.52 + j as f32 / 7.);
                let a = on.offset(k * signed(110 + j) * 21., -27. - 39. * k * (1. - k));
                g.dot(
                    round(a.x),
                    round(a.y),
                    if k < 0.32 { STUCCO + 1 } else { TILE + 2 },
                );
            }
        }
        5 | 8 => {
            let h = if id == 5 { 12 } else { 22 };
            let pulse = sin(phase * 2.);
            g.oval(
                x,
                y - h,
                2,
                3,
                if pulse > 0. { REEF + 7 } else { SLATE + 4 },
            );
            if pulse > 0.65 {
                g.spark(x, y - h, 3, GLINT + 2);
            }
            for j in 0..8 {
                let a = phase * 0.7 + j as f32 * PI / 4.;
                let r = if id == 8 { 22. } else { 16. };
                let q = on.offset(r * cos(a), -17. + 7. * sin(a));
                g.dot(round(q.x), round(q.y), REEF + 7);
            }
        }
        6 => {
            if sin(phase * 1.6) > 0.73 {
                g.spark(x + 1, y - 32, 2, GLINT + 2);
            }
        }
        _ => {
            for s in [-1, 1] {
                g.rect(x + 14 * s, y - 6, 2, 3, STUCCO + 1);
            }
        }
    }
}

// Sun flecks are broken into short dashes. A few deeper silhouettes below
// the independently scrolling wavelets give the ocean a sense of depth.
fn swells(g: &mut Canvas, t: f32, dx: i32, dy: i32, theme: usize) {
    let k0 = (g.top + dy - 105).div_euclid(157);
    let k1 = (g.top + ROWS as i32 + dy + 105).div_euclid(157);
    for row in k0..=k1 {
        for j in (dx - 102).div_euclid(208)..=(dx + WIDTH + 102).div_euclid(208) {
            let k = hash(
                (row as u32)
                    .wrapping_mul(199)
                    .wrapping_add((j as u32).wrapping_mul(1553)),
            ) & 0x0fff_ffff;
            let x = j * 208 - dx + (k % 137) as i32;
            let y = row * 157 - dy + (k / 53 % 97) as i32;
            let a = t * 0.65 + (k % 39) as f32;
            if k % 4 == 1 {
                let c = p((x + round(cos(a) * 11.)) as f32, y as f32);
                let up = |x: f32, y: f32| c.offset(x + y * 0.25, y - x * 0.11);
                for s in [-1., 1.] {
                    g.tri(
                        up(-9., 0.),
                        up(6., 0.),
                        up(8., s * (11. + sin(a) * 3.)),
                        SEA + 6,
                    );
                }
                g.oval(round(c.x), round(c.y), 7, 3, SEA + 4);
                g.line(c, up(22., cos(a) * 4.), SEA + 4);
            }
            let stretch = if matches!(theme, 1 | 3 | 6) { 55 } else { 34 };
            for n in 0..stretch {
                let s = hash(k + n * 97);
                let age = fract(a * 0.46 + rand(s));
                let h = signed(s.wrapping_add(4)) * 46.;
                let px = x + round(
                    signed(s.wrapping_add(3)) * (26. - h.abs() * 0.23) + sin(a + h) * 3. + h * 0.36,
                );
                let py = y + round(h);
                let size = round((1. - (2. * age - 1.).abs()) * (2. + rand(s) * 5.));
                if size == 0 {
                    continue;
                }
                g.span(
                    px - size,
                    px + size,
                    py,
                    if age > 0.35 && age < 0.57 {
                        REEF + 3
                    } else {
                        SEA + 23
                    },
                );
                if size > 4 {
                    g.span(
                        px - 1,
                        px + 2,
                        py,
                        if theme == 1 { STUCCO } else { REEF + 6 },
                    );
                }
            }
        }
    }
}
fn island(g: &mut Canvas, wx: f32, wy: f32, r: i32, key: u32, t: f32) {
    coast_rock(g, wx, wy, r, key, t);
}

// Mid-altitude volumetric cloud deck floating below the combat plane.
// Sea shadows ride far underneath on wz=0 while soft low-contrast puffs sit at ALT_CLOUD.
fn clouds(g: &mut Canvas, t: f32, ox: f32, oy: f32) {
    let cw = 360.;
    let ch = 300.;
    let drift_x = ox * 1.15 - t * 14.;
    let drift_y = oy * 1.15 - t * 6.;
    let row0 = ((drift_y - 500.) / ch) as i32 - 1;
    let row1 = ((drift_y + 340.) / ch) as i32 + 1;
    let col0 = ((drift_x - 520.) / cw) as i32 - 1;
    let col1 = ((drift_x + 520.) / cw) as i32 + 1;
    let top = g.top;
    let low = g.top + ROWS as i32;
    for row in row0..=row1 {
        for col in col0..=col1 {
            let k = hash((row as u32).wrapping_mul(3571) ^ (col as u32).wrapping_mul(919) ^ 19231);
            if k % 5 < 2 {
                continue;
            }
            let wx = col as f32 * cw - drift_x + ((k % 150) as f32 - 75.);
            let wy = row as f32 * ch - drift_y + (((k >> 8) % 130) as f32 - 65.);
            if wy < -480. || wy > 330. || wx.abs() > 540. {
                continue;
            }
            let (sh, shk) = project(wx + 32., wy + 28., 0.);
            let (cp, cpk) = project(wx, wy, ALT_CLOUD);
            if cp.y + 70. < top as f32 || cp.y - 70. > low as f32 {
                if sh.y + 50. < top as f32 || sh.y - 50. > low as f32 {
                    continue;
                }
            }
            // Ground shadow cast across ocean and reefs below.
            for j in 0..3 {
                let s = (j as f32 - 1.) * 24.;
                let rx = round((28. - j as f32 * 2.) * shk);
                let ry = round((12. - j as f32) * shk);
                g.oval(round(sh.x + s * shk), round(sh.y + (j % 2) as f32 * 5. * shk), rx.max(4), ry.max(2), DEEP + 1);
            }
            // Soft low-contrast cloud volume so enemy bullets stay dominant.
            for j in 0..4 {
                let oxp = [-26., 0., 25., 9.][j];
                let oyp = [5., -4., 6., -9.][j];
                let rx = round([26., 34., 24., 20.][j] * cpk).max(6);
                let ry = round([10., 13., 9., 8.][j] * cpk).max(3);
                let px = round(cp.x + oxp * cpk);
                let py = round(cp.y + oyp * cpk);
                g.oval(px, py + 3, rx, ry, SEA + 20);
                g.oval(px, py, rx - 1, ry - 1, SEA + 25);
                g.oval(px - 2, py - 2, (rx * 2 / 3).max(3), (ry * 2 / 3).max(2), REEF + 3);
            }
        }
    }
}
// Weather stays underneath all targets and bullets. Two scrolling depths
// use the sea palette so snow and rain cannot be mistaken for pickups.
fn weather(g: &mut Canvas, theme: usize, t: f32, dx: i32, dy: i32) {
    let count = match theme {
        2 | 5 => 24,
        4 => 32,
        6 => 61,
        8 => 57,
        _ => return,
    };
    let (vx, vy) = match theme {
        4 => (-11., -18.),
        6 => (-18., 25.),
        8 => (-94., 173.),
        _ => (6., -7.),
    };
    let top = g.top;
    for i in 0..count {
        let k = i * 131 + 374;
        let far = i % 3 != 0;
        let z = if far { 0.64 } else { 1.07 };
        let y = round(fract(rand(k) + (t * vy - dy as f32) * z / 304.) * 304.) - 16;
        // A near rain stroke reaches nine rows down and its splash two more.
        if y + 11 < top || y - 1 >= top + ROWS as i32 {
            continue;
        }
        let sway = if theme == 8 {
            0.
        } else {
            5. * sin(t * 1.37 + rand(k + 1) * TAU)
        };
        let x = round(fract(rand(k + 2) + (t * vx - dx as f32) * z / 508.) * 508. + sway) - 14;
        let lit = sin(t * 2.2 + rand(k + 3) * TAU);
        match theme {
            8 => {
                let len = if far { 4 } else { 9 };
                g.linei(
                    x,
                    y,
                    x - len / 2,
                    y + len,
                    if far { SEA + 21 } else { REEF + 1 },
                );
                if lit > 0.63 {
                    g.span(x - 5, x + 1, y + len + 2, REEF + 2);
                    g.dot(x - 2, y + len + 1, REEF + 4);
                }
            }
            6 => {
                if far {
                    g.dot(x, y, REEF + 3);
                } else if lit > 0.7 {
                    g.spark(x, y, 1, GLINT);
                } else {
                    g.span(x, x + 2, y, REEF + 6);
                }
            }
            4 => {
                if !far {
                    g.linei(x + 1, y + 3, x, y, REEF + 1);
                }
                g.dot(x, y, if lit > 0.4 { REEF + 6 } else { REEF + 3 });
            }
            _ => {
                if lit > 0.75 {
                    g.spark(x, y, 1, REEF + 5);
                } else if lit > 0.05 {
                    g.dot(x, y, REEF + 3);
                }
            }
        }
    }
}

fn boat(g: &mut Canvas, x: i32, y: i32) {
    let a = p(x as f32, y as f32);
    for j in 0..7 {
        let z = j as f32 * 0.12;
        let head = a.offset(-15. * z, 6. + 13. * z);
        if j % 3 != 1 {
            g.line(head, head.offset(-2., 1.), REEF + 6);
        }
        let crest = a.offset(3. - 8. * z, 3. + 15. * z);
        g.line(
            crest,
            crest.offset(-3., 2.),
            if j % 2 == 0 { REEF + 5 } else { REEF + 3 },
        );
    }
    g.line(a.offset(-6., 3.), a.offset(-14., 12.), REEF + 6);
    g.line(a.offset(1., 3.), a.offset(-6., 12.), REEF + 6);
    g.oval(x, y + 2, 9, 3, REEF + 2);
    g.oval(x, y, 8, 3, ROCK);
    g.linei(x - 7, y - 1, x + 7, y - 1, SAND + 1);
    g.linei(x, y - 14, x, y, ROCK);
    g.tri(
        a.offset(0., -14.),
        a.offset(-6., -2.),
        a.offset(-1., -2.),
        IVORY + 5,
    );
    g.tri(
        a.offset(1., -12.),
        a.offset(7., -2.),
        a.offset(1., -2.),
        SCARLET + 5,
    );
}
pub fn sea(g: &mut Canvas, b: &Battle) {
    let theme = if b.long() { b.region() } else { b.phase() };
    shades(g, theme);
    let t = b.time();
    let offset = b.sky - b.screen * 1.19;
    let dx = round(offset.x * 0.84);
    let dy = round(offset.y * 0.84 * ISO);
    let y0 = g.top;
    let y1 = g.top + ROWS as i32;
    // Perspective-compressed ocean bands: distant horizon rows darken softly
    // and wavelets widen naturally toward the foreground.
    for y in y0..y1 {
        let u = ((y as f32 + 44.) / 314.).clamp(0.14, 1.25);
        let dist = 230. / u;
        let h = dist * 0.72 + dy as f32;
        let horizon = (1. - ((y as f32) / 56.).min(1.)) * 5.;
        let c = round((11. - horizon).max(2.) + 3.8 * sin(h * 0.036) + 1.6 * sin(h * 0.11 + t * 0.55))
            .clamp(1, 22);
        g.span(0, WIDTH, y, SEA + c as u8);
        let span_w = (270. * (0.58 + u * 0.55)) as i32;
        let x = round(sin(h * 0.05 + t * 0.42) * 14. + sin(h * 0.029) * 28.) - dx;
        for k in x.div_euclid(span_w) - 2..=x.div_euclid(span_w) + 2 {
            let v = x - k * span_w;
            g.span(v - 12, v + 40, y, SEA + (c + 2) as u8);
            g.span(v + 56, v + 88, y, SEA + (c + 1) as u8);
        }
    }
    swells(
        g,
        t,
        round(offset.x * 0.52),
        round(offset.y * 0.52 * ISO),
        theme,
    );
    // Perspective-projected sea sparkles drifting across the water plane.
    for n in (y0 + dy - 5).div_euclid(7)..=(y1 + dy + 5).div_euclid(7) {
        let k = hash(n as u32) & 0x00ffffff;
        for j in (dx - 35).div_euclid(58)..=(WIDTH + dx + 35).div_euclid(58) {
            let id = hash(k.wrapping_add(j as u32)) & 0x00ffffff;
            let sy = n * 7 - dy + (id % 6) as i32;
            let u = ((sy as f32 + 44.) / 314.).clamp(0.25, 1.15);
            let x = j * 58 + (id % 52) as i32 - dx + round(sin(t * 1.2 + (id % 81) as f32) * 3.);
            let len = round(((id / 31 % 14) as f32 + 2.) * u).max(2);
            if id % 3 == 1 {
                g.span(x - 2, x + len + 2, sy - 1, SEA + 14);
                let v = if sin(t * 1.2 + (id % 19) as f32) > 0.3 {
                    REEF + 3
                } else {
                    SEA + 22
                };
                g.span(x + 4, x + 6 + len / 3, sy + 1, v);
                if id % 15 == 1 {
                    g.span(x - 2, x + 1, sy + 2, REEF + 4);
                }
            }
            let wave = if id % 5 == 0 {
                REEF + 2
            } else {
                SEA + 18 + ((id >> 6) % 7) as u8
            };
            g.span(x, x + len, sy, wave);
            if id % 24 == 0 && sin(t * 3. + (id & 255) as f32) > 0.22 {
                g.spark(x + len / 2, sy, if u > 0.7 { 2 } else { 1 }, REEF + 6);
            }
        }
    }
    weather(g, theme, t, dx, dy);
    let ox = offset.x * 0.92;
    let oy = offset.y * 0.92;
    let row0 = ((oy - 540.) / 265.) as i32 - 1;
    let row1 = ((oy + 360.) / 265.) as i32 + 1;
    let col0 = ((ox - 540.) / 320.) as i32 - 1;
    let col1 = ((ox + 540.) / 320.) as i32 + 1;
    for row in row0..=row1 {
        for col in col0..=col1 {
            let k = hash((row as u32).wrapping_mul(7919) ^ (col as u32).wrapping_mul(47) ^ 70399)
                & 0x00ffffff;
            let wx = col as f32 * 320. - ox + ((k % 96) as f32 - 48.);
            let wy = row as f32 * 265. - oy + (((k >> 9) % 88) as f32 - 44.);
            if wy < -480. || wy > 330. || wx.abs() > 510. {
                continue;
            }
            island(g, wx, wy, 32 + (k % 24) as i32, k, t);
            if k % 4 != 1 {
                island(g, wx + 76., wy + 40., 13 + (k % 10) as i32, k + 77, t);
            }
            if k % 3 == 0 && !matches!(theme, 4 | 8) {
                let (bp, _) = project(wx + 132., wy - 28. + 5. * sin(t * 0.8), 0.);
                if bp.y > -24. && bp.y < HEIGHT as f32 + 24. {
                    boat(g, round(bp.x), round(bp.y));
                }
            }
        }
    }
    clouds(g, t, ox, oy);
}
