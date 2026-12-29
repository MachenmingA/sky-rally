//! Staggered wing fires, a delayed core blast, then falling panels. Position
//! and elapsed time are sufficient to reconstruct the entire shot per strip.
use super::*;

fn ring(g: &mut Canvas, c: P, time: f32, radius: f32) {
    if !(0.0..1.0).contains(&time) {
        return;
    }
    let r = radius * time * (2. - time);
    let point = |a: f32, k: f32| c.offset(cos(a) * k, sin(a) * k * ISO);
    let color = if time < 0.27 {
        PAPER
    } else if time < 0.57 {
        GOLD
    } else {
        REEF + 5
    };
    // Discontinuous crests thin out towards the end, without alpha blending.
    let sweep = (1. - time * time) * TAU / 12.;
    for i in 0..12 {
        let a = TAU * i as f32 / 12. + 0.16 * time;
        let mut q = point(a, r);
        for n in 1..=5 {
            let z = point(a + sweep * n as f32 / 5., r);
            g.line(q, z, color);
            q = z;
        }
        if time < 0.5 {
            let a2 = a + sweep * 0.77;
            tracer(
                g,
                point(a, r - 3.),
                point(a2, r - 3.),
                1.7 - 2.4 * time,
                ORANGE,
                GOLD,
            );
        }
    }
}

pub(super) fn draw(g: &mut Canvas, b: &Battle) {
    let w = b.wreck;
    if w.life == 0 {
        return;
    }
    let (a, ak) = proj_at(b, w.at, ALT_BOSS);
    if !near(g, a, 210.) {
        return;
    }
    let (sea_a, _) = proj_at(b, w.at, 0.);
    let t = BREAKUP_TIME - w.life;
    let age = t as f32;
    let after = age - CORE_DELAY as f32;
    let color = [PURPLE, HAZARD, BLUE][w.phase];
    let u = w.forward.side();
    let at = |x: f32, y: f32, z: f32| {
        let q = w.at + u * x + w.forward * y;
        proj_at(b, q, (ALT_BOSS + z).max(0.)).0
    };
    ring(g, a, age / 39., 96. * ak);
    ring(g, sea_a, after / 52., 161. * ak);
    // Large silhouettes split along the two wings, roll and drop. Their
    // shapes and paint match the phase that was destroyed, even after a
    // change of sea palette.
    for s in [-1., 1.] {
        let k = age / 54.;
        let panel = at(
            s * (26. + 63. * k),
            -6. - 20. * k,
            4. + 78. * k - 110. * k * k,
        );
        if k < 1. && near(g, panel, 42.) {
            let dir = u.rot(s * age * 0.081);
            let q = |x: f32, y: f32| {
                let r = dir * (s * x) + dir.side() * (y * cos(0.12 * age));
                panel.offset(r.x * (1. - k * k), r.y * ISO * (1. - k * k))
            };
            g.quad(q(-18., -14.), q(23., -6.), q(18., 7.), q(-17., 14.), INK);
            g.tri(q(-16., -11.), q(23., -6.), q(17., 6.), color + 3);
            g.tri(q(-16., -11.), q(-15., 11.), q(17., 6.), color + 1);
            g.line(q(-14., 10.), q(19., 5.), color + 6);
            g.line(q(14., -6.), q(10., 7.), GOLD);
            g.line(q(-14., -8.), q(-15., 8.), ORANGE);
        }
        for j in 0..3 {
            let start = 3 + j * 5 + if s > 0. { 2 } else { 0 };
            if t < start {
                continue;
            }
            let elapsed = t - start;
            let off = elapsed as f32;
            let side = j as f32;
            let origin = at(
                s * (14. + 14. * side + off * 0.73),
                4. - side * 8.,
                4. + off * 0.58,
            );
            if !near(g, origin, 44.) {
                continue;
            }
            let (x, y) = pos(origin);
            forge::fx(g, forge::BURST, x, y, elapsed, 64 + j as i32 * 8);
            if elapsed < 5 {
                g.spark(
                    x,
                    y,
                    10 - elapsed as i32,
                    if elapsed < 2 { WHITE } else { GOLD },
                );
            }
        }
        if (54..69).contains(&t) {
            let q = at(s * 89., -26., -ALT_BOSS);
            let r = (age - 53.) * 1.25;
            loop_line(g, q, r, r * 0.4, 24, if t < 61 { PAPER } else { REEF + 6 });
            for j in 0..5 {
                let v = j as f32 - 2.;
                g.line(
                    q.offset(v * r * 0.35, -4.),
                    q.offset(v * r * 0.43, -(r * (18. - r) * 0.23).max(0.)),
                    REEF + 6,
                );
            }
        }
    }
    if after < 0. {
        return;
    }
    // The second impact shares its start tick with the lower-pitched boom.
    for j in 0..11 {
        let k = rand(987 + j);
        let f = after / (33. + 22. * k);
        if f >= 1. {
            continue;
        }
        let d = circle(2.4 * j as f32 + 0.23);
        let r = 9. + (22. + k * 25.) * f;
        let p = a.offset(d.x * r, d.y * r * ISO - 29. * f);
        let size = round((5. + k * 8.) * (1. - f * f));
        disk(g, p, size, 104);
        disk(g, p.offset(-1., -1.), size * 4 / 5, 103);
        if f < 0.42 {
            disk(
                g,
                p.offset(-1., 1.),
                size * 3 / 4,
                if f < 0.28 { 100 } else { 101 },
            );
            disk(
                g,
                p.offset(1., 2.),
                size / 2,
                if f < 0.23 { 98 } else { 99 },
            );
        }
    }
    let (x, y) = pos(a);
    forge::fx(g, forge::BURST, x, y, t - CORE_DELAY, 132);
    if after < 9. {
        let k = 1. - after / 9.;
        let r = round(74. * k);
        g.tri(
            a.offset(-r as f32, 0.),
            a.offset(4., -5. * k),
            a.offset(4., 5. * k),
            PAPER,
        );
        g.tri(
            a.offset(r as f32, 0.),
            a.offset(-4., -5. * k),
            a.offset(-4., 5. * k),
            PAPER,
        );
        g.spark(x, y, round(k * 34.), WHITE);
    }
    for j in 0..30 {
        let seed = 1499 + j * 23;
        let f = after / (28. + rand(seed + 7) * 30.);
        if f >= 1. {
            continue;
        }
        let d = circle(TAU * rand(seed));
        let r = (34. + rand(seed + 3) * 89.) * (2. - f) * f;
        let q = a.offset(d.x * r, d.y * r * ISO - 75. * f + 109. * f * f);
        let h = q.offset(-d.x * (1. - f) * 11., -d.y * (1. - f) * 9. + 3. - 7. * f);
        if j % 3 == 0 {
            let v = circle(0.28 * age + j as f32) * (5. - f * 4.);
            g.tri(q.offset(v.x, v.y), q.offset(-v.y, -v.x), h, color + 3);
            g.line(q, q.offset(v.x, v.y), GOLD);
        }
        g.line(
            h,
            q,
            if f < 0.26 {
                WHITE
            } else if f < 0.68 {
                GOLD
            } else {
                ORANGE
            },
        );
    }
}

pub(super) fn draw_pods(g: &mut Canvas, b: &Battle) {
    for w in &b.pod_wreck {
        if w.life == 0 {
            continue;
        }
        let origin = view(b, w.at);
        if !near(g, origin, 138.) {
            continue;
        }
        let t = POD_BREAK_TIME - w.life;
        let age = t as f32;
        let f = age / POD_BREAK_TIME as f32;
        let splash_f = 0.68;
        let s = w.sign as f32;
        let base = [PURPLE, HAZARD, BLUE][w.phase as usize % 3];
        let world_at = |out: f32, back: f32| w.at + w.side * (s * out) + w.forward * back;
        if f < splash_f {
            let k = f / splash_f;
            let wx = world_at(52. * k, -16. * k);
            // Parabolic plunge from boss deck altitude (68) to ocean surface (0).
            let wz = (ALT_BOSS + 18. * k - (ALT_BOSS + 18.) * k * k).max(0.);
            let (pod, pk) = proj_at(b, wx, wz);
            let (sh, shk) = proj_at(b, wx, 0.);
            if near(g, sh, 20.) {
                disk(g, sh, round((5. + 3. * k) * shk).max(2), DEEP + 1);
            }
            if near(g, pod, 40.) {
                let dir = w.side.rot(s * age * 0.19);
                let q = |x: f32, y: f32| {
                    let r = dir * x + dir.side() * (y * cos(0.16 * age));
                    let scale = (1. - 0.25 * k) * pk;
                    pod.offset(r.x * scale, r.y * ISO * scale)
                };
                // Smoke and flame trail behind the tumbling armored pod.
                for j in 0..4 {
                    let tr = j as f32 * 0.08;
                    let kt = (k - tr).max(0.);
                    let wkt = world_at(52. * kt, -16. * kt);
                    let zkt = (ALT_BOSS + 18. * kt - (ALT_BOSS + 18.) * kt * kt).max(0.);
                    let smoke = proj_at(b, wkt, zkt).0;
                    let r = (3 + j) as f32 * pk;
                    disk(
                        g,
                        smoke,
                        round(r).max(1),
                        if j < 2 {
                            if j == 0 { GOLD } else { ORANGE }
                        } else {
                            METAL + 1
                        },
                    );
                }
                g.quad(q(-10., -7.), q(10., -6.), q(9., 7.), q(-9., 8.), INK);
                g.tri(q(-8., -5.), q(9., -4.), q(7., 5.), METAL + 4);
                g.tri(q(-8., -5.), q(-7., 6.), q(7., 5.), base + 3);
                g.line(q(-7., 5.), q(8., 4.), base + 6);
                disk(g, pod, 2, if t % 6 < 3 { WHITE } else { CORAL });
            }
        } else {
            let sf = (f - splash_f) / (1. - splash_f);
            let impact = proj_at(b, world_at(52., -16.), 0.).0;
            if near(g, impact, 46.) {
                ring(g, impact, sf, 30.);
                let r = 6. + sf * 18.;
                loop_line(
                    g,
                    impact,
                    r,
                    r * 0.42,
                    18,
                    if sf < 0.45 { PAPER } else { REEF + 6 },
                );
                for j in 0..4 {
                    let v = j as f32 - 1.5;
                    let h = (1. - sf) * 14.;
                    g.line(
                        impact.offset(v * 5., -1.),
                        impact.offset(v * 6.5, -h),
                        REEF + 6,
                    );
                }
            }
        }
    }
}
