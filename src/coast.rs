//! Orthographic shoreline tiles. Each island is built in layers: reef,
//! shoreline, vertical cliffs, crown, trees, and a rotating beacon.
use crate::{battle::*, color::*, draw::*, math::*};
pub const REEF: Ink = 16;
pub const DEEP: Ink = 24;
pub const PURPLE: Ink = 32;
pub const HAZARD: Ink = 40;
pub const GLOW: Ink = 48;
pub const LIME: Ink = 56;
pub fn shades(g: &mut Canvas, theme: usize) {
    if g.theme == theme + 3 {
        return;
    }
    palette(&mut g.bmp.pal, theme % 3);
    g.theme = theme + 3;
    let p = &mut g.bmp.pal;
    let (a, b, c, d) = match theme {
        1 => (0x372451, 0x75466d, 0xad5977, 0xffaa70),
        2 => (0x06142f, 0x102455, 0x154178, 0x468fc9),
        3 => (0x052c43, 0x07605e, 0x148171, 0x78c9a4),
        4 => (0x451e3d, 0x72364d, 0xad563a, 0xffb761),
        5 => (0x100e36, 0x292765, 0x503987, 0x866cc1),
        6 => (0x123053, 0x1a546e, 0x2e8297, 0x98cfdf),
        7 => (0x341645, 0x54285d, 0x973c6a, 0xff9150),
        8 => (0x0a092b, 0x181744, 0x293671, 0x8756b8),
        _ => (0x063552, 0x095976, 0x128698, 0x56c4b2),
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
}
fn crown(g: &mut Canvas, x: i32, y: i32, r: i32, k: u32) {
    g.oval(x + 4, y + 2, r + 1, r / 2, LEAF);
    let tilt = round(signed(k + 19) * 2.);
    for n in 0..2 {
        let w = r - n * 2;
        let h = y - n * (r - 1);
        let b = p(x as f32, h as f32);
        let point = b.offset(tilt as f32, -(r as f32 * 1.6));
        g.tri(
            b.offset(-w as f32, -1.),
            point,
            b.offset(2., 1.),
            LEAF + 1 + n as u8,
        );
        g.tri(
            b.offset(0., 1.),
            point,
            b.offset(w as f32, -1.),
            LEAF + 2 + n as u8,
        );
    }
}
fn beacon(g: &mut Canvas, x: i32, y: i32, t: f32) {
    g.oval(x + 5, y + 1, 9, 3, LEAF);
    g.oval(x, y, 7, 4, ROCK);
    for j in 0..4 {
        let c = if j % 2 == 0 { IVORY + 4 } else { SCARLET + 3 };
        let w = 5 - j / 2;
        g.rect(x - w, y - j * 5 - 5, w * 2, 5, c);
        g.rect(x - w, y - j * 5 - 5, 2, 5, c + 2);
        g.rect(x + w - 2, y - j * 5 - 5, 2, 5, c - 2);
    }
    g.oval(x, y - 20, 6, 2, METAL + 2);
    g.rect(x - 3, y - 25, 6, 5, YELLOW + 5);
    g.rect(x - 1, y - 25, 2, 5, WHITE);
    g.oval(x, y - 25, 5, 2, SCARLET + 4);
    g.disc(x, y - 27, 2, SCARLET + 6);
    if sin(t * 2.2) > 0.6 {
        g.spark(x + round(cos(t * 2.2) * 4.), y - 23, 4, WHITE)
    }
}
fn island(g: &mut Canvas, x: i32, y: i32, r: i32, key: u32, t: f32) {
    let top = g.top;
    let low = g.top + ROWS as i32;
    if x < -r * 2 || x > WIDTH + r * 2 || y + 2 * r < top || y - r * 2 - 44 > low {
        return;
    }
    let h = r * 2 / 5;
    let rise = r / 5 + 2;
    let ctr = p(x as f32, y as f32);
    let cy = ctr.offset(0., -rise as f32);
    g.oval(x, y + 4, r * 3 / 2, h * 2 + 2, REEF + 1);
    g.oval(x + 1, y + 1, r * 4 / 3, h * 2 - 3, REEF + 3);
    g.oval(x + 3, y, r + r / 5, h * 3 / 2, REEF + 5);
    // The same vertices project to the top and bottom of the rock.
    let mut rim = [p(0., 0.); 12];
    for k in 0..12 {
        let a = k as f32 * TAU / 12.;
        let v = r as f32 * (0.85 + 0.23 * rand(key + k));
        rim[k as usize] = ctr.offset(v * cos(a), v * 0.516 * sin(a));
    }
    for i in 0..12 {
        let a = rim[i];
        let b = rim[(i + 1) % 12];
        let large = |q: P, mag: f32| ctr.mix(q, mag);
        g.tri(ctr, large(a, 1.13), large(b, 1.13), SAND);
        g.line(large(a, 1.13), large(b, 1.13), FOAM);
        let f = 1.22 + 0.031 * sin(t * 1.6 + i as f32);
        if i % 3 != 2 {
            g.line(large(a, f), large(b, f), REEF + 7);
        }
    }
    for i in 0..6 {
        let a = rim[i];
        let b = rim[i + 1];
        let low = ctr.mix(a, 0.91);
        let mid = ctr.mix(b, 0.91);
        let u = cy.mix(a.offset(0., -rise as f32), 0.89);
        let v = cy.mix(b.offset(0., -rise as f32), 0.89);
        g.tri(low, mid, u, ROCK + (i % 2) as u8);
        g.tri(u, mid, v, ROCK + 1 + (i > 3) as u8);
        g.line(low, mid, SAND + 1);
    }
    for i in 0..12 {
        let a = cy.mix(rim[i].offset(0., -rise as f32), 0.9);
        let b = cy.mix(rim[(i + 1) % 12].offset(0., -rise as f32), 0.9);
        g.tri(cy, a, b, LEAF + 2);
        g.line(a, b, LEAF + 3);
    }
    for j in 0..9 {
        let seed = key + 31 * j;
        let ox = round(r as f32 * signed(seed) * 0.66);
        let oy = round(r as f32 * (j as f32 - 4.) * 0.056);
        if ox.abs() < 10 && key % 3 == 0 {
            continue;
        }
        crown(g, x + ox, y + oy - rise, (r / 8 + 1).clamp(3, 7), seed);
    }
    if key % 3 == 0 && r > 28 {
        beacon(g, x, y - rise, t)
    }
    for k in 0..8 {
        let dx = round(signed(key + k * 3 + 3) * (r * 2) as f32);
        let dy = round(signed(key + k * 8 + 97) * (h * 2) as f32);
        if dx.abs() + dy.abs() * 2 < r * 5 / 3 {
            continue;
        }
        let u = x + dx;
        let v = y + dy;
        let w = (k % 4) as i32 + 2;
        g.oval(u, v + 1, w + 2, 2, REEF + 5);
        g.oval(u, v, w, 2, ROCK);
        g.oval(u - 1, v - 1, w - 1, 1, ROCK + 2);
    }
}
fn boat(g: &mut Canvas, x: i32, y: i32) {
    let a = p(x as f32, y as f32);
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
    // Long bands of darker water move under the plane. Smaller waves drift
    // independently in world space. All patches are regenerated from a tile ID.
    for y in y0..y1 {
        let h = (y + dy) as f32;
        let c = round(11. + 4. * sin(h * 0.024) + 1.8 * sin(h * 0.081 + t * 0.51));
        g.span(0, WIDTH, y, SEA + c as u8);
        let x = round(sin(h * 0.046 + t * 0.4) * 11. + sin(h * 0.029) * 31.) - dx;
        for k in x.div_euclid(270) - 2..=x.div_euclid(270) + 1 {
            let u = x - k * 270;
            g.span(u - 12, u + 44, y, SEA + (c + 2) as u8);
            g.span(u + 61, u + 97, y, SEA + (c + 1) as u8);
        }
    }
    for n in (y0 + dy - 5).div_euclid(6)..=(y1 + dy + 5).div_euclid(6) {
        let k = hash(n as u32) & 0x00ffffff;
        for j in (dx - 35).div_euclid(53)..=(WIDTH + dx + 35).div_euclid(53) {
            let id = hash(k.wrapping_add(j as u32)) & 0x00ffffff;
            let x = j * 53 + (id % 52) as i32 - dx + round(sin(t * 1.2 + (id % 81) as f32) * 3.);
            let y = n * 6 - dy + (id % 7) as i32;
            let len = (id / 31 % 14) as i32 + 2;
            let wave = if id % 5 == 0 {
                REEF + 2
            } else {
                SEA + 18 + ((id >> 6) % 7) as u8
            };
            g.span(x, x + len, y, wave);
            if id % 3 == 0 {
                g.span(x - 5, x + len - 6, y + 2, SEA + 18);
            }
            if id % 24 == 0 && sin(t * 3. + (id & 255) as f32) > 0.22 {
                g.spark(x + len / 2, y, 2, REEF + 6);
            }
        }
    }
    for row in (dy + y0 - 122).div_euclid(202)..=(dy + y1 + 150).div_euclid(202) {
        for col in (dx - 167).div_euclid(286)..=(dx + WIDTH + 167).div_euclid(286) {
            let k = hash((row as u32).wrapping_mul(7919) ^ (col as u32).wrapping_mul(47) ^ 70399)
                & 0x00ffffff;
            let x = col * 286 - dx + (k % 82) as i32 + 43;
            let y = row * 202 - dy + ((k >> 9) % 82) as i32 + 3;
            island(g, x, y, 32 + (k % 24) as i32, k, t);
            if k % 4 != 1 {
                island(g, x + 64, y + 31, 13 + (k % 10) as i32, k + 77, t);
            }
            if k % 3 == 0 {
                boat(g, x + 126, y - 28 + round(4. * sin(t * 0.8)));
            }
        }
    }
}
