use crate::{air::*, color::*, draw::*, flight::*, island::*, math::*, sky::*};

fn balloon(g: &mut Canvas, cam: &Camera, at: V, k: f32, t: f32, kind: usize) {
    let z = at.z - cam.eye.z;
    if !(12.0..192.0).contains(&z) {
        return;
    }
    let b = cam.project(at + v(1.6 * sin(t * 0.28), 0.62 * cos(t * 0.84), 0.));
    let r = cam.factor(at.z) * k;
    if b.x < -r || b.x > WIDTH as f32 + r || b.y < -r * 1.9 {
        return;
    }
    if b.y + r * 2.3 + 2. < g.top as f32 || b.y - r * 1.10 > (g.top + ROWS as i32 + 2) as f32 {
        return;
    }
    let color = [SCARLET, YELLOW, BLUE][kind % 3];
    let basket = b.offset(0., 1.90 * r);
    g.line(basket, b.offset(-0.33 * r, 1.17 * r), ROCK);
    g.line(basket, b.offset(0.33 * r, 1.17 * r), ROCK);
    g.rect(
        round(basket.x - r * 0.17),
        round(basket.y - r * 0.08),
        round(r * 0.34).max(1),
        round(r * 0.28).max(1),
        METAL + 1,
    );
    for j in 0..5 {
        let (a, h) = [
            (0.12, -1.05),
            (0.69, -0.82),
            (0.96, -0.39),
            (1., 0.11),
            (0.79, 0.68),
            (0.225, 1.39),
        ][j];
        let (c, k) = [
            (0.69, -0.82),
            (0.96, -0.39),
            (1., 0.11),
            (0.79, 0.68),
            (0.225, 1.39),
        ][j];
        let mut u = -1.;
        for n in 0..7 {
            let next = sin((n + 1) as f32 * PI / 7. - PI * 0.5);
            let ink = if n % 2 == 1 { IVORY } else { color };
            let i = [0, 1, 3, 4, 5, 5, 4][n] + [1, 2, 1, 0, 0][j];
            g.quad(
                b.offset(u * a * r, h * r),
                b.offset(next * a * r, h * r),
                b.offset(next * c * r, k * r),
                b.offset(u * c * r, k * r),
                ink + i,
            );
            u = next;
        }
    }
}
fn gulls(g: &mut Canvas, cam: &Camera, t: f32) {
    if cam.hy - 8. < g.top as f32 || cam.hy - 56. > (g.top + ROWS as i32) as f32 {
        return;
    }
    for i in 0..7 {
        let f = i as f32;
        let x = 566. - (t * 9.8 + f * 12. + 160.) % 650. - cam.eye.x * 1.2;
        let y = cam.hy - 35. - sin(f * 1.25) * 6. + f * 1.4 + 4. * sin(t * 0.74 + f);
        let size = 3. + 2.9 * rand(i + 453);
        let wing = size * (sin(t * 5.2 + f * 1.87) * 0.56 - 0.28);
        for s in [-1., 1.] {
            let a = p(x, y);
            let b = a.offset(s * size * 0.48, wing * 0.8 - 1.25);
            let c = a.offset(s * size, wing);
            g.line(a, b, METAL + 1);
            g.line(b, c, METAL + 2);
            g.line(b.offset(0., -1.), c.offset(0., -1.), PAPER);
        }
    }
}
fn title_islands(g: &mut Canvas, cam: &Camera, t: f32) {
    for (n, (x, z, r, h, kind)) in [
        (-77., 142., 21., 12., 2),
        (3., 132., 12., 7., 0),
        (88., 117., 14., 10., 0),
        (-24., 73., 12., 6., 2),
        (54., 70., 11., 5., 4),
        (-1., 44., 8., 3.3, 1),
        (-28., 37., 10., 4., 0),
        (22., 27., 7.1, 3.5, 0),
    ]
    .iter()
    .copied()
    .enumerate()
    {
        draw_island(
            g,
            cam,
            Island {
                at: v(x, 0., z),
                size: r,
                height: h,
                seed: 105 + n as u32 * 43,
                kind,
            },
            t,
        );
    }
    sailboat(g, cam, v(11. - (t * 0.26) % 64., 0., 32.), 1.01, t);
    sailboat(g, cam, v(-13. + (t * 0.34) % 50., 0., 57.), 0.89, t);
    balloon(g, cam, v(-9., 27., 71.), 2.84, t, 0);
    balloon(g, cam, v(-1., 24., 94.), 1.92, t, 1);
}
fn archipelago(g: &mut Canvas, cam: &Camera, t: f32) {
    // Fixed distance horizon and a constant number of scenery sections.
    for i in (0..=7).rev() {
        for side in 0..2 {
            let s = 1. - 2. * side as f32;
            let n = floor((cam.eye.z - 14. * side as f32) / 38.) + i;
            let z = 38. * n as f32 + 14. * side as f32;
            let id = hash((n as u32).wrapping_mul(101).wrapping_add(114 + side * 39)) & 0x00ffffff;
            let size = 7.9 + rand(id) * 9.;
            let kind = if rand(id + 34) > 0.28 {
                (hash(id + 72) % 5) as u8
            } else {
                0
            };
            let at = v(
                s * (17.7 + size + rand(id + 94) * 12.),
                0.,
                z + rand(id + 200) * 9.,
            );
            let h = 3.8 + rand(id + 285) * 8.;
            draw_island(
                g,
                cam,
                Island {
                    at,
                    size,
                    height: h,
                    seed: id,
                    kind,
                },
                t,
            );
            let outer = v(s * (53. + 22. * rand(id + 743)), 0., z + 19.);
            draw_island(
                g,
                cam,
                Island {
                    at: outer,
                    size: 15. + rand(id + 288) * 13.,
                    height: 9. + 12. * rand(id + 219),
                    seed: id + 90,
                    kind: if kind == 1 { 2 } else { 0 },
                },
                t,
            );
            if id % 4 == 0 {
                let tr = v(
                    s * (19. + rand(id + 501) * 8.),
                    24. + rand(id + 19) * 8.,
                    z + 16.,
                );
                balloon(g, cam, tr, 2.2 + rand(id + 2) * 1.60, t, id as usize % 3)
            }
            if id % 5 >= 3 {
                sailboat(
                    g,
                    cam,
                    v(s * (12. + rand(id + 45) * 7.) + sin(t * 0.23), 0., z + 19.),
                    0.67 + rand(id + 275) * 0.59,
                    t,
                )
            }
        }
    }
}
fn polar(center: P, r: f32, a: f32) -> P {
    center.offset(cos(a) * r, sin(a) * r)
}
fn diamond(g: &mut Canvas, c: P, r: f32, ink: Ink) {
    g.quad(
        c.offset(0., -r),
        c.offset(r, 0.),
        c.offset(0., r),
        c.offset(-r, 0.),
        ink,
    );
}
fn gate(g: &mut Canvas, cam: &Camera, at: V, radius: f32, t: f32, level: u32, can_score: bool) {
    let dist = at.z - cam.eye.z;
    if dist < 1.10 {
        return;
    }
    let center = cam.project(at);
    let r = cam.factor(at.z) * radius;
    let far = level > 0;
    let ink = if far {
        FAR
    } else if can_score {
        LOCK
    } else {
        RING
    };
    let thickness = if far {
        1.2
    } else {
        (r * 0.113).clamp(2.2, 21.)
    };
    let outer = r + thickness;
    if center.y + outer * 1.5 < g.top as f32
        || center.y - outer * 1.5 > (g.top + ROWS as i32) as f32
    {
        return;
    }
    if center.x + outer * 1.3 < 0.
        || center.x - outer * 1.3 > WIDTH as f32
        || center.y + outer * 1.3 < 0.
        || center.y - outer * 1.3 > HEIGHT as f32
    {
        return;
    }
    let back = cam.project(at + Z * 0.55);
    let rb = cam.factor(at.z + 0.55) * radius;
    let count = if r < 25. {
        24
    } else if r < 65. {
        40
    } else {
        64
    };
    let d = TAU / count as f32;
    let phase = t * 0.51;
    if !far {
        // Extruded inner wall of the ring. The colored rim is in front.
        for i in 0..count {
            let a = i as f32 * d;
            let b = a + d;
            g.quad(
                polar(center, r, a),
                polar(center, r, b),
                polar(back, rb, b),
                polar(back, rb, a),
                ink + 1 + (i % 3 == 1) as u8,
            );
        }
    }
    for i in 0..count {
        let a = i as f32 * d;
        let b = a + d;
        let aa = polar(center, r, a);
        let ab = polar(center, r, b);
        let ac = polar(center, outer, b);
        let ad = polar(center, outer, a);
        let bright = (i * 8 / count) % 2 == 0;
        let c = if far {
            ink + 3 + bright as u8 * 3
        } else {
            ink + 4 + bright as u8
        };
        g.quad(aa, ab, ac, ad, c);
        if !far {
            g.line(aa, ab, ink + 7);
            g.line(ad, ac, ink);
            if ((i as f32 * 8. / count as f32 - phase) % 1.).abs() < 0.18 {
                g.quad(aa, ab, ab.mix(ac, 0.80), aa.mix(ad, 0.80), WHITE);
            }
        }
    }
    if far {
        return;
    }
    for n in 0..4 {
        let a = n as f32 * PI * 0.5;
        let w = (3.7 / r).clamp(0.075, 0.2);
        let k = polar(center, outer + thickness * 0.75, a);
        g.quad(
            polar(center, r - 0.65, a - w),
            polar(center, r - 0.65, a + w),
            polar(center, outer + thickness * 0.50, a + w * 0.76),
            polar(center, outer + thickness * 0.50, a - w * 0.76),
            ink + 1,
        );
        g.tri(
            polar(center, outer, a - w),
            polar(center, outer, a + w),
            k,
            WHITE,
        );
        let f = polar(center, r + thickness * 0.42, a + phase);
        g.spark(
            round(f.x),
            round(f.y),
            (thickness as i32 / 2 + 1).min(5),
            WHITE,
        );
    }
}
fn flight_path(g: &mut Canvas, cam: &Camera, f: &Flight, at: V, player: V) {
    let center = cam.project(at);
    let aim = cam.project(v(player.x, player.y, at.z));
    let err = f.error();
    let radius = f.radius();
    let perfect = err <= radius * 0.42;
    let c = if perfect {
        WHITE
    } else if err <= radius {
        MINT
    } else {
        GOLD
    };
    let size = if perfect { 4.2 } else { 3.45 };
    if (center.x - aim.x).abs() + (center.y - aim.y).abs() > 14. {
        for i in 1..8 {
            let k = i as f32 / 8.;
            let b = aim.mix(center, k);
            g.dot(round(b.x), round(b.y), PAPER);
        }
    }
    if center.x < 10.
        || center.x > WIDTH as f32 - 10.
        || center.y < 24.
        || center.y > HEIGHT as f32 - 22.
    {
        let d = p(center.x.clamp(10., 470.), center.y.clamp(32., 238.));
        let s = sqrt(sq(center.x - d.x) + sq(center.y - d.y)).max(0.01);
        let x = (center.x - d.x) * 7. / s;
        let y = (center.y - d.y) * 7. / s;
        g.tri(
            d.offset(x, y),
            d.offset(-y - x * 0.6, x - y * 0.6),
            d.offset(y - x * 0.6, -x - y * 0.6),
            GOLD,
        );
    }
    diamond(g, center, size + 1., if perfect { TEAL } else { INK });
    diamond(g, center, size, c);
    if perfect {
        g.spark(round(center.x), round(center.y), 6, WHITE)
    }
    let x = round(aim.x);
    let y = round(aim.y);
    for s in [-1, 1] {
        let b = x + s * 7;
        g.linei(b, y + 1, b + s * 6, y + 1, INK);
        g.linei(b, y, b + s * 6, y, WHITE);
        g.linei(b, y, b - s * 2, y + 2, WHITE);
    }
    if !perfect {
        g.dot(x, y, WHITE);
        g.dot(x, y + 1, INK);
    }
}
fn vapor(g: &mut Canvas, cam: &Camera, m: Basis, f: &Flight, title: bool) {
    for side in [-1., 1.] {
        let a = m.pt(v(2.22 * side, 0.16, -0.16));
        let mut prev = cam.project(a);
        for j in 1..=13 {
            let q = j as f32 / 13.;
            let trail = if title {
                a - m.z * (2.55 * q) + v(-0.24 * q, q * q * 0.045, 0.)
            } else {
                a - Z * (q * 5.05) - v(f.vx, f.vy, 0.) * (q * 0.18) + Y * (q * q * 0.21)
            };
            let next = cam.project(trail);
            let ink = if f.turbo > 0.52 {
                FLASH + 6 - (q * 5.) as u8
            } else {
                TRAIL + 4 - (q * 4.) as u8
            };
            if j < 10 || j % 2 == 0 {
                g.line(prev, next, ink);
                if !title && f.turbo > 0.45 {
                    g.line(prev.offset(0., 1.), next.offset(0., 1.), ink - 1)
                }
            }
            prev = next;
        }
    }
}
fn speedlines(g: &mut Canvas, f: &Flight, accel: f32) {
    if accel < 0.1 {
        return;
    }
    for i in 0..32 {
        let time = fract(f.time * (1.25 + rand(24 + i)) + rand(86 + i));
        let x = (if i % 2 == 0 { 1. } else { -1. }) * (145. + rand(i + 61) * 92.);
        let y = signed(i + 2356) * 112. + 12.;
        let a = p(240. + x * time, 112. + y * time);
        let b = a.offset(x * 0.096 * accel, y * 0.096 * accel);
        if time > 0.52 {
            g.line(a, b, TRAIL + 3)
        }
    }
}
fn effects(g: &mut Canvas, f: &Flight, anchor: P) {
    if f.fx <= 0. {
        return;
    }
    if f.last == MISS {
        if f.fx > 0.57 {
            for x in 0..6 {
                g.rect(x, 0, 1, HEIGHT, SCARLET + 4 - x as u8 / 2);
                g.rect(WIDTH - x - 1, 0, 1, HEIGHT, SCARLET + 4 - x as u8 / 2);
            }
        }
        return;
    }
    let life = 1. - f.fx;
    for j in 0..30 {
        let a = j as f32 * 2.4 + f.done as f32;
        let dx = (16. + life * (82. + 70. * rand(85 + j))) * cos(a);
        let dy = (14. + life * (60. + 84. * rand(j * 4))) * sin(a) - life * 39.;
        let pos = anchor.offset(dx, dy);
        let col = if j % 3 == 0 {
            MINT
        } else if j % 2 == 0 {
            WHITE
        } else {
            GOLD
        };
        if j % 6 == 0 {
            g.spark(round(pos.x), round(pos.y), round(3. * f.fx), col)
        } else {
            g.line(pos, pos.offset(dx * f.fx * 0.089, dy * f.fx * 0.089), col);
        }
    }
}

pub fn draw(g: &mut Canvas, air: &mut Air, f: &Flight) {
    let menu = f.mode == MENU
        || (matches!(
            f.mode,
            GUIDE | crate::evolution::ATLAS | crate::battle::PAIRING
        ) && f.before == MENU);
    if !f.classic && !menu {
        crate::arena::draw(g, air, &f.combat);
        return;
    }
    let t = f.time;
    g.set_theme(if f.classic { f.theme() } else { 0 });
    if menu {
        let cam = Camera {
            eye: v(sin(t * 0.23) * 1.37, 12.2 + sin(t * 0.57) * 0.2, 0.),
            f: 282.,
            hy: 132.,
            cx: 240.,
        };
        let sun = sky(g, &cam, t, true);
        ocean(g, &cam, t, sun);
        title_islands(g, &cam, t);
        gulls(g, &cam, t);
        let view = Camera {
            eye: v(0., 2.48, -6.68),
            f: 389.,
            hy: -20.,
            cx: 332.,
        };
        let m = Basis::new(
            v(0., sin(t * 1.7) * 0.076, 0.),
            2.49 + 0.075 * sin(t * 0.88),
            0.10,
            0.13 + 0.194 * cos(t * 0.80),
            1.,
        );
        vapor(g, &view, m, f, true);
        air.draw(g, &view, m, t);
        return;
    }
    let player = v(f.x, f.y, f.travel + VIEW);
    let cam = f.camera();
    let sun = sky(g, &cam, t, false);
    ocean(g, &cam, t, sun);
    archipelago(g, &cam, t);
    gulls(g, &cam, t);
    let gate_point = |offset: u32| f.gate(offset) + Z * player.z;
    for offset in (0..3).rev() {
        if f.track().len != 0 && f.done + offset >= f.track().len {
            continue;
        }
        gate(
            g,
            &cam,
            gate_point(offset),
            f.radius(),
            t,
            offset,
            f.error() <= f.radius(),
        );
    }
    if f.mode == PLAY || f.mode == PAUSED || f.mode == GUIDE {
        flight_path(g, &cam, f, gate_point(0), player);
    }
    speedlines(g, f, f.turbo);
    let m = Basis::new(
        player,
        f.vx * 0.023,
        f.pitch + 0.013 * sin(t * 3.7),
        f.bank + 0.014 * sin(t * 2.),
        1.,
    );
    vapor(g, &cam, m, f, false);
    air.draw(g, &cam, m, t);
    // The camera trails the plane. The last hoop slides past it after scoring.
    let past = f.track().step - f.distance;
    if f.done > 0 && past < VIEW - 1.1 {
        let center = f.point(f.done - 1, player.z - past);
        gate(g, &cam, center, f.radius(), t, 0, f.last != MISS);
    }
    effects(g, f, cam.project(player));
}
