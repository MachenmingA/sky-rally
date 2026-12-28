//! Isometric combat renderer. World-space offsets are projected to the water
//! plane. The original triangle mesh is rotated into the same camera frame.
use crate::{
    air::Air,
    arsenal::{ARC, BLADE, GUN, ICE, ROCKET, WING},
    battle::*,
    coast::*,
    color::*,
    draw::*,
    forge,
    math::*,
};

#[path = "breakup.rs"]
mod breakup;

#[inline]
fn xy(v: Pt) -> P {
    p(240. + v.x, ORIGIN + v.y * ISO)
}
#[inline]
fn view(b: &Battle, v: Pt) -> P {
    xy(v + b.screen)
}
#[inline]
fn near(g: &Canvas, c: P, r: f32) -> bool {
    c.x + r >= 0.
        && c.x - r <= WIDTH as f32
        && c.y + r >= g.top as f32
        && c.y - r < (g.top + ROWS as i32) as f32
}
#[inline]
fn pos(a: P) -> (i32, i32) {
    (round(a.x), round(a.y))
}
fn disk(g: &mut Canvas, a: P, r: i32, c: Ink) {
    g.disc(round(a.x), round(a.y), r, c);
}
fn poly(g: &mut Canvas, a: P, u: P, w: P, d: P, c: Ink) {
    g.quad(a, u, w, d, c)
}
pub fn loop_line(g: &mut Canvas, c: P, r: f32, h: f32, n: usize, color: Ink) {
    if !near(g, c, r + 2.) {
        return;
    }
    let mut last = c.offset(r, 0.);
    for i in 1..=n {
        let a = TAU * i as f32 / n as f32;
        let q = c.offset(cos(a) * r, sin(a) * h);
        g.line(last, q, color);
        last = q;
    }
}
fn tracer(g: &mut Canvas, from: P, to: P, size: f32, edge: Ink, mid: Ink) {
    let u = pt(to.y - from.y, from.x - to.x).unit() * size;
    poly(
        g,
        from.offset(-u.x, -u.y),
        from.offset(u.x, u.y),
        to.offset(u.x, u.y),
        to.offset(-u.x, -u.y),
        edge,
    );
    g.line(from, to, mid);
}
fn jet(g: &mut Canvas, a: P, d: Pt, k: f32, ink: Ink, tip: Ink) {
    let q = d.unit();
    let side = q.side();
    let base = |x: f32, y: f32| a.offset((x * side.x + y * q.x) * k, (x * side.y + y * q.y) * k);
    g.tri(base(-1.8, 0.), base(1.8, 0.), base(0., -10.), ink);
    g.tri(base(-1., 1.), base(1., 1.), base(0., -7.), tip);
    g.line(a, base(0., -4.), WHITE);
}
fn shadow(g: &mut Canvas, c: P, d: Pt, r: f32) {
    let s = d.side();
    let pt = |x: f32, y: f32| {
        c.offset(
            (s.x * x + d.x * y) * r + 4.,
            (s.y * x + d.y * y) * r * ISO + 11.,
        )
    };
    g.tri(pt(-1., -0.48), pt(0., 0.66), pt(1., -0.48), DEEP + 1);
    g.tri(pt(-0.36, -0.94), pt(0., 0.22), pt(0.36, -0.94), DEEP + 1);
}
fn enemy(g: &mut Canvas, e: &Foe, t: f32, b: &Battle) {
    let c = view(b, e.at);
    let heavy = matches!(e.kind, TANK | ELITE);
    let d = e.delta;
    let k = match e.kind {
        ELITE => 1.74,
        TANK => 1.39,
        BLIMP => 1.16,
        ACE => 0.91,
        _ => 0.92,
    };
    if !near(g, c, 36. * k) {
        return;
    }
    shadow(g, c, d, 10. * k);
    let side = d.side();
    let pt = |x: f32, y: f32, z: f32| {
        c.offset(
            (side.x * x + d.x * y) * k,
            ((side.y * x + d.y * y) * ISO - z) * k,
        )
    };
    let base = match e.kind {
        ACE => HAZARD,
        BLIMP => BLUE,
        ELITE => HAZARD,
        TANK => METAL,
        _ => PURPLE,
    };
    let trim = match e.kind {
        ACE => GOLD,
        BLIMP => VIOLET,
        ELITE => GOLD,
        TANK => ORANGE,
        _ => PINK,
    };
    let mat = |v: Ink| {
        if e.flash >= 3 {
            WHITE
        } else if e.freeze > 0 {
            GLOW + 2 + v / 2
        } else {
            base + v
        }
    };
    let thrust = 0.69 + 0.25 * sin(t * 36. + e.seed as f32);
    for sign in [-1., 1.] {
        let s = |x: f32, y: f32, z: f32| pt(sign * x, y, z);
        jet(g, s(3., -5., 1.), d, k * thrust, HAZARD + 3, ORANGE);
        match e.kind {
            // Long swept wings and split red tail distinguish fast aces.
            ACE => {
                g.tri(s(1., 12., 1.), s(8., -13., 1.), s(2., -7., 0.), mat(1));
                g.tri(s(2., 7., 1.), s(7., -11., 1.), s(3., -4., 3.), mat(5));
                g.line(s(2., 4., 2.), s(7., -11., 1.), trim);
                g.tri(s(4., -6., 2.), s(11., -10., 1.), s(9., -5., 2.), mat(3));
                g.line(s(5., -8., 1.), s(6., -15., 1.), HAZARD + 5);
            }
            // Round beam emitters sit outboard of the fuselage.
            BLIMP => {
                let a = s(7., -1., 2.);
                g.quad(
                    s(0., 6., 0.),
                    s(10., 1., 2.),
                    s(7., -6., 0.),
                    s(2., -8., 0.),
                    mat(1),
                );
                disk(g, a.offset(0., 1.), 5, INK);
                disk(g, a, 4, mat(4));
                disk(g, a, 3, mat(1));
                disk(g, a, 2, if e.reload < 22 { CORAL } else { trim });
                disk(g, a.offset(-1., -1.), 1, WHITE);
                g.line(s(6., 5., 0.), s(9., 6., 0.), mat(6));
                g.line(s(6., -5., 0.), s(9., -5., 0.), mat(5));
            }
            TANK | ELITE => {
                let a = s(1., 8., 0.);
                let wing = s(10., 4., 2.);
                let tail = s(9., -7., 0.);
                g.quad(a, wing, tail, s(0., -7., 1.), INK);
                g.quad(
                    s(2., 7., 1.),
                    s(9., 3., 3.),
                    s(8., -6., 1.),
                    s(2., -5., 2.),
                    mat(3),
                );
                g.tri(a, s(9., 3., 3.), s(3., 1., 5.), mat(5));
                g.line(s(2., 6., 1.), s(8., 3., 3.), trim);
                g.line(s(3., 1., 4.), s(7., -5., 1.), mat(1));
                g.quad(
                    s(6., 7., 2.),
                    s(8., 7., 2.),
                    s(9., -6., 1.),
                    s(5., -6., 1.),
                    mat(1),
                );
                g.line(s(6., 7., 2.), s(6., -5., 1.), mat(6));
                for n in 0..3 {
                    let k = n as f32 * 2.;
                    g.line(s(7., k - 5., 2.), s(8., k - 5., 2.), trim);
                }
                let a = s(7., 6., 2.);
                disk(g, a, 2, INK);
                disk(g, a, 1, if e.reload <= 22 { CORAL } else { trim });
            }
            _ => {
                let nose = s(0., 8., 1.);
                let tip = s(11., -5., 1.);
                let end = s(7., -9., 0.);
                let root = s(0., -5., 0.);
                g.quad(nose, tip, end, root, mat(0));
                g.tri(
                    nose,
                    s(9., -4., 2.),
                    s(3., -1., 3.),
                    mat(if sign > 0. { 4 } else { 5 }),
                );
                g.tri(nose, s(3., -1., 3.), root, mat(2));
                g.line(s(2., 5., 1.), s(9., -3., 1.), mat(6));
                g.tri(s(6., -3., 2.), s(10., -4., 2.), s(7., -7., 1.), mat(4));
                g.line(s(10., -4., 1.), s(8., -6., 1.), trim);
            }
        }
    }
    g.quad(
        pt(0., 10., 1.),
        pt(3., 0., 2.),
        pt(0., -7., 3.),
        pt(-3., 0., 2.),
        mat(1),
    );
    g.tri(pt(0., 9., 2.), pt(0., -4., 4.), pt(-3., 0., 2.), mat(6));
    disk(g, pt(0., 1., 3.), if heavy { 4 } else { 3 }, INK);
    disk(
        g,
        pt(0., 1., 3.),
        if heavy { 3 } else { 2 },
        if e.freeze > 0 { CYAN } else { trim },
    );
    disk(g, pt(0., 1., 3.), 1, if e.flash > 0 { RED } else { PAPER });
    if e.kind == ELITE {
        let (x, y) = pos(c);
        for s in [-1., 1.] {
            let q = pt(9. * s, -3., 2.);
            g.tri(q, pt(11. * s, 9., 1.), pt(6. * s, 1., 3.), GOLD);
            g.line(q, pt(11. * s, 9., 1.), PAPER);
            disk(g, pt(5. * s, 4., 3.), 3, HAZARD + 2);
            disk(g, pt(5. * s, 4., 3.), 1, GOLD);
        }
        g.rect(x - 17, y - 24, 34, 5, INK);
        g.rect(
            x - 16,
            y - 23,
            round(32. * e.hp as f32 / e.full_hp.max(1) as f32),
            3,
            GOLD,
        );
        g.linei(x - 4, y - 28, x, y - 25, GOLD);
        g.linei(x, y - 25, x + 4, y - 28, GOLD);
    }
    if matches!(e.kind, TANK | BLIMP | ELITE) && e.reload < 20 && e.freeze == 0 {
        let q = pt(0., 10., 1.);
        let (x, y) = pos(q);
        g.spark(x, y, 4, RED);
        g.spark(x, y, 2, WHITE);
    }
}
fn boss(g: &mut Canvas, e: &Foe, b: &Battle) {
    let c = view(b, e.at);
    if !near(g, c, 141.) {
        return;
    }
    let t = b.time();
    let d = (O - e.at).unit();
    let u = d.side();
    let pt = |x: f32, y: f32, z: f32| c.offset(x * u.x + y * d.x, (x * u.y + y * d.y) * ISO - z);
    let hue = if b.long() && b.final_area() {
        GOLD
    } else {
        [GOLD, PINK, CYAN][b.phase()]
    };
    let base = [PURPLE, HAZARD, BLUE][b.phase()];
    let light = if e.flash >= 3 { IVORY + 7 } else { base + 6 };
    shadow(g, c, d, 53.);
    if b.long() && (b.area >= 3 || b.final_area()) {
        let final_boss = b.final_area();
        let r = if final_boss { 69. } else { 59. };
        let n = if final_boss {
            8
        } else if b.area >= 6 {
            6
        } else {
            4
        };
        for j in 0..n {
            let a =
                t * (if e.hp < b.boss_hp / 2 { -1.8 } else { -0.81 }) + TAU * j as f32 / n as f32;
            let orbit = |a: f32, r: f32| c.offset(cos(a) * r, sin(a) * r * ISO);
            let q = orbit(a, r);
            g.quad(
                orbit(a - 0.19, r - 4.),
                q,
                orbit(a + 0.19, r - 4.),
                orbit(a, r - 8.),
                if final_boss { HAZARD + 4 } else { base + 5 },
            );
            g.line(q, orbit(a + 0.19, r - 4.), hue);
            g.line(q, orbit(a - 0.19, r - 4.), PAPER);
            if final_boss {
                let tip = orbit(a, r + 4.);
                disk(g, tip, 4, INK);
                disk(g, tip, 2, if e.reload < 10 { CORAL } else { GOLD });
                g.line(orbit(a, r - 10.), orbit(a, r - 18.), HAZARD + 6);
            }
        }
    }
    if b.phase() == 2 {
        for (r, col) in [(47., PURPLE + 3), (45., GLOW + 3), (33., GLOW + 1)] {
            loop_line(g, c, r, r * ISO, 36, col);
        }
        for j in 0..6 {
            let a = e.volley as f32 * 0.27 + j as f32 * TAU / 6.;
            let on = |a: f32, r: f32| c.offset(r * cos(a), r * ISO * sin(a));
            let q = on(a, 43.);
            poly(
                g,
                on(a - 0.2, 35.),
                on(a, 54.),
                on(a + 0.16, 43.),
                on(a + 0.12, 35.),
                PURPLE + 5,
            );
            g.line(q, on(a, 54.), CYAN);
            disk(g, q, 5, INK);
            disk(g, q, 3, if e.reload <= 10 { CORAL } else { CYAN });
            disk(g, q, 1, WHITE);
        }
    }
    for s in [-1., 1.] {
        let q = |x, y, z| pt(x * s, y, z);
        if b.phase() == 1 {
            let nose = q(33., 32., 4.);
            g.quad(nose, q(21., 0., 5.), q(34., -39., 6.), q(46., -6., 3.), INK);
            g.tri(nose, q(32., -33., 7.), q(23., 0., 6.), HAZARD + 5);
            g.tri(nose, q(32., -33., 7.), q(43., -5., 5.), HAZARD + 3);
            g.line(q(33., 28., 5.), q(33., -26., 7.), HAZARD + 7);
            g.line(q(33., 22., 5.), q(33., 11., 6.), WHITE);
            g.tri(
                q(33., -27., 4.),
                q(58., -38., 3.),
                q(44., -8., 4.),
                HAZARD + 4,
            );
            disk(g, q(32., 18., 6.), 6, METAL);
            disk(
                g,
                q(32., 18., 6.),
                4,
                if e.reload < 18 { GOLD } else { CORAL },
            );
            jet(
                g,
                q(34., -29., 3.),
                d,
                2.3 + 0.7 * sin(36. * t),
                ORANGE,
                GOLD,
            );
        }
        for j in 0..3 {
            let a = q(10. + j as f32 * 8., -23. + j as f32 * 1.5, 1.);
            jet(g, a, d, 1.7 + 0.7 * sin(t * 33. + j as f32), base + 3, hue);
        }
        let nose = q(0., 28., 1.);
        let wing = q(54., -11., 1.);
        let tip = q(49., -21., 3.);
        let tail = q(0., -25., 4.);
        poly(g, nose, wing, tip, tail, INK);
        g.tri(
            nose,
            wing,
            q(19., -2., 6.),
            if e.flash >= 4 { base + 6 } else { base + 2 },
        );
        g.tri(q(19., -2., 6.), wing, tip, base + 4);
        g.tri(q(19., -2., 6.), tip, tail, base + 1);
        g.tri(nose, q(19., -2., 6.), tail, base + 3);
        g.line(nose, wing, light);
        g.line(wing, tip, hue);
        g.tri(q(39., -5., 4.), q(50., -12., 4.), q(45., -15., 6.), hue);
        g.tri(
            q(29., -12., 5.),
            q(39., -5., 4.),
            q(45., -15., 6.),
            base + 5,
        );
        for j in 0..4 {
            let a = j as f32 * 4.;
            let z = q(17. + a, -12. - a * 0.26, 5.);
            let stop = q(18. + a, -17. - a * 0.26, 5.);
            g.line(z, stop, INK);
            g.line(
                z.offset(1., 0.),
                stop.offset(1., 0.),
                if j == 0 { hue } else { base + 4 },
            );
        }
        g.line(q(19., 9., 5.), q(50., -10., 4.), base + 1);
        g.line(q(18., 10., 5.), q(48., -8., 4.), light);
        g.line(q(15., -13., 5.), q(6., -22., 5.), base + 6);
        for j in 0..3 {
            disk(g, q(31. + j as f32 * 4., -1. - j as f32 * 2., 5.), 1, hue);
        }
        if e.hp * 2 < b.boss_hp {
            // Buckled plates and sparks in phase two; bound smoke to the
            // hull so the red attack lanes remain readable.
            let crack = [
                q(30., -5., 6.),
                q(27., -7., 5.),
                q(25., -5., 5.),
                q(21., -10., 7.),
            ];
            for w in crack.windows(2) {
                g.line(w[0], w[1], INK);
            }
            for j in 0..4 {
                let f = fract(t * 1.42 + j as f32 * 0.25 + s * 0.2);
                let at = q(27. + f * 4., -11. - 18. * f, 6. + f * 6.);
                disk(
                    g,
                    at,
                    2 + round(f * 2.),
                    if f < 0.35 { SCARLET + 1 } else { METAL + 1 },
                );
                if f < 0.5 {
                    disk(g, at, 2, if f < 0.28 { GOLD } else { ORANGE });
                }
            }
        }
        // Armored weapons nacelles with spinning turbine blades.
        for (x, y, r) in [(23., 0., 10), (39., -10., 6)] {
            let a = q(x, y, 6.);
            disk(g, a.offset(0., 3.), r + 2, INK);
            disk(g, a, r + 1, light);
            disk(g, a, r, METAL);
            for k in 0..6 {
                let angle = t * 4. * s + k as f32 * TAU / 6.;
                let ray = |off: f32| {
                    a.offset(
                        cos(angle + off) * (r - 1) as f32,
                        sin(angle + off) * (r - 1) as f32,
                    )
                };
                g.tri(a, ray(0.), ray(0.51), base + 4);
            }
            disk(g, a, 3, hue);
            disk(g, a, 1, WHITE);
        }
        g.quad(
            q(9., 23., 3.),
            q(13., 22., 3.),
            q(14., 5., 4.),
            q(8., 6., 6.),
            METAL + 1,
        );
        g.line(q(11., 21., 4.), q(11., 6., 4.), METAL + 5);
        if e.reload < 20 {
            disk(g, q(11., 22., 4.), 4, RED);
            disk(g, q(11., 22., 4.), 2, WHITE)
        }
    }
    g.quad(
        pt(0., 32., 1.),
        pt(14., 0., 7.),
        pt(0., -29., 7.),
        pt(-14., 0., 7.),
        METAL + 1,
    );
    g.tri(
        pt(0., 32., 1.),
        pt(0., -22., 10.),
        pt(-13., 0., 7.),
        base + 5,
    );
    g.tri(
        pt(0., 29., 2.),
        pt(0., -13., 11.),
        pt(10., -1., 8.),
        base + 3,
    );
    let core = pt(0., 0., 8.);
    let angry = e.hp * 2 < b.boss_hp;
    let rim = if angry { ORANGE } else { hue };
    for j in 0..8 {
        let start = t * if angry { -1.82 } else { -0.84 } + j as f32 * PI * 0.25;
        let q = |r: f32, a: f32| core.offset(r * cos(a), r * sin(a) * 0.89);
        let end = start + 0.59;
        g.quad(
            q(14., start),
            q(17., start),
            q(17., end),
            q(14., end),
            base + 2,
        );
        g.line(
            q(17., start),
            q(17., end),
            if e.reload <= 12 { PAPER } else { rim },
        );
        disk(g, q(16., start), 1, INK);
    }
    for (r, col) in [
        (14, INK),
        (12, hue),
        (10, base + 1),
        (8, base + 4),
        (5, rim),
        (3, if e.flash >= 2 { WHITE } else { PAPER }),
    ] {
        disk(g, core, r, col)
    }
    for k in 0..3 {
        let a = t * 2. + k as f32 * TAU / 3.;
        disk(g, core.offset(cos(a) * 12., sin(a) * 12.), 2, PAPER);
    }
    // Three distinct telegraphs: a radial fan, two outboard cannons,
    // and a rotating six-way lane. Their angles are the projectile angles.
    if e.reload <= 21 {
        let progress = 1. - e.reload as f32 / 21.;
        let mut aim = |from: Pt, dir: Pt| {
            let length = 17. + progress * 42.;
            let segments = 4;
            for j in 0..segments {
                let u = j as f32 / segments as f32;
                let c0 = view(b, from + dir * (length * u));
                let c1 = view(b, from + dir * (length * (u + 0.14)));
                g.line(c0, c1, if j == 0 || e.reload < 6 { PAPER } else { CORAL });
            }
            let (x, y) = pos(view(b, from));
            g.spark(x, y, round(2. + progress * 3.), CORAL);
            g.spark(x, y, 1, PAPER);
        };
        match b.phase() {
            2 => {
                for k in 0..6 {
                    let v = circle(k as f32 * TAU / 6. + e.volley as f32 * 0.27);
                    aim(e.at + v * 24., v);
                }
            }
            1 => {
                for s in [-1., 1.] {
                    let src = e.at + d.side() * (s * 33.);
                    for j in -1..=1 {
                        aim(src, (O - src).unit().rot(j as f32 * 0.47 + s * 0.11));
                    }
                }
            }
            _ if e.volley % 3 == 0 => {
                let n = if e.hp < b.boss_hp / 2 { 13 } else { 11 };
                for j in 0..n {
                    let v = circle(TAU * j as f32 / n as f32 + e.volley as f32 * 0.23);
                    aim(e.at + v * 13., v);
                }
            }
            _ => {
                for s in [-1., 1.] {
                    aim(e.at + d.side() * (s * 18.), d.rot(s * 0.24));
                }
            }
        }
        if b.long() && b.threat() >= 4 && e.volley % 3 == 1 {
            for j in -1..=1 {
                aim(e.at + d * 24., d.rot(j as f32 * 0.29));
            }
        }
    }
}
fn gem(g: &mut Canvas, q: &Gem, t: f32, b: &Battle) {
    let at = view(b, q.at);
    if !near(g, at, 18.) {
        return;
    }
    let a = at.offset(0., 1.6 * sin(t * 4. + q.age as f32 * 0.077));
    if q.pulled {
        let d = q.at.unit();
        let tail = a.offset(d.x * 9., d.y * ISO * 9.);
        g.line(tail, a, GLOW + 3);
        g.line(tail.mix(a, 0.5), a, CYAN);
    }
    let (x, y) = pos(a);
    let c = match q.kind {
        REPAIR_ORB => MINT,
        MAGNET_ORB => PINK,
        NANO => GOLD,
        _ => {
            if q.value > 1 {
                GOLD
            } else {
                CYAN
            }
        }
    };
    let r = if q.kind > 1 {
        5
    } else if q.value > 1 {
        3
    } else {
        2
    };
    g.oval(x + 1, y + 4, r, 1, DEEP + 1);
    if q.kind != GOLD_ORB {
        g.disc(x, y, r + 1, INK);
        g.disc(x, y, r, c);
        g.disc(x, y, r - 1, NAVY);
        match q.kind {
            REPAIR_ORB => {
                g.rect(x - 1, y - 3, 3, 7, c);
                g.rect(x - 3, y - 1, 7, 3, c);
            }
            MAGNET_ORB => {
                g.linei(x - 2, y - 2, x - 2, y + 2, c);
                g.linei(x - 2, y + 2, x + 2, y + 2, c);
                g.linei(x + 2, y + 2, x + 2, y - 2, c);
            }
            _ => g.spark(x, y, 3, GOLD),
        }
    } else {
        for j in -r..=r {
            let k = r - j.abs();
            g.span(x - k - 1, x + k + 2, y + j, INK);
            g.span(x - k, x + k + 1, y + j, c);
        }
        g.dot(x - 1, y - 1, WHITE);
        g.dot(x, y, WHITE);
    }
}
fn shots(g: &mut Canvas, b: &Battle) {
    for q in &b.shots {
        if q.time == 0 {
            continue;
        }
        let a = view(b, q.at);
        if !near(g, a, 44.) {
            continue;
        }
        let dir = pt(q.v.x, q.v.y * ISO);
        let tail = |len: f32| a.offset(-dir.x * len, -dir.y * len);
        if q.kind == MISSILE {
            let hunt = b.build.path[ROCKET] == 2;
            let wing = dir.side();
            let v = |x: f32, y: f32| tail(y).offset(wing.x * x, wing.y * x);
            let f = 0.54 + 0.44 * sin(b.time() * 40. + q.target as f32);
            g.tri(v(-2.1, 7.), v(2.1, 7.), v(0., 22. + 7. * f), SCARLET + 3);
            g.tri(v(-1.3, 6.), v(1.3, 6.), v(0., 16. + 4. * f), GOLD);
            for sign in [-1., 1.] {
                g.tri(
                    v(1.4 * sign, 4.),
                    v(4.5 * sign, 9.),
                    v(1.4 * sign, 8.),
                    ORANGE,
                );
            }
            for j in 0..3 {
                let offset = 30. + j as f32 * 5.;
                disk(
                    g,
                    v(sin(b.time() * 30. + offset) * 1.1, offset),
                    1,
                    HAZARD + 2,
                );
            }
            tracer(
                g,
                tail(21.),
                tail(6.),
                1.1,
                HAZARD + 2,
                if hunt { PINK } else { ORANGE },
            );
            tracer(
                g,
                tail(13.),
                tail(5.),
                1.7,
                if hunt { VIOLET } else { ORANGE },
                if hunt { WHITE } else { GOLD },
            );
            tracer(g, tail(6.), a, 2.65, INK, WHITE);
            tracer(g, tail(6.), a, 1.65, SCARLET + 5, PAPER);
            if hunt {
                g.line(v(-3., 9.), v(0., 4.), VIOLET);
                g.line(v(3., 9.), v(0., 4.), VIOLET);
            }
            disk(g, a, 1, GOLD);
        } else {
            let glow = match q.kind {
                SCOUT | DRONE => MINT,
                PETAL => PINK,
                REFLECT => CYAN,
                _ => GOLD,
            };
            let piercing = q.kind == NORMAL && b.build.path[GUN] == 2;
            let length = if piercing {
                19.
            } else if q.kind == NORMAL {
                13.
            } else {
                9.
            };
            let border = if q.kind == NORMAL {
                SCARLET + 2
            } else if q.kind == PETAL {
                PURPLE + 3
            } else {
                GLOW + 1
            };
            tracer(g, tail(length + 2.), a, 1.55, border, glow);
            tracer(
                g,
                tail(length),
                a,
                1.02,
                if q.kind != NORMAL { GLOW + 2 } else { ORANGE },
                glow,
            );
            if piercing {
                let n = dir.side();
                let flank = |s: f32| tail(8.).offset(2.1 * n.x * s, 2.1 * n.y * s);
                g.tri(flank(-1.), flank(1.), a, GOLD);
                g.line(tail(16.), a, PAPER);
            }
            g.line(tail(5.), a, WHITE);
            disk(g, a, 1, WHITE);
        }
    }
    for arc in &b.arcs {
        if arc.ttl == 0 {
            continue;
        }
        let (a, end) = (view(b, arc.a), view(b, arc.b));
        if a.y.max(end.y) + 32. < g.top as f32
            || a.y.min(end.y) - 32. > (g.top + ROWS as i32) as f32
        {
            continue;
        }
        if arc.color == 7 {
            let v = pt(a.y - end.y, end.x - a.x).unit();
            for side in [-1., 1.] {
                let shift = (10 - arc.ttl) as f32 * 0.57 * side;
                let off = |f: f32| a.mix(end, f).offset(v.x * shift, v.y * shift);
                for n in 0..5 {
                    let f = fract(b.time() * 2.4 + 0.2 * n as f32);
                    g.line(
                        off(f),
                        off((f + 0.085).min(1.)),
                        if arc.ttl >= 5 { GOLD } else { ORANGE },
                    );
                }
            }
            tracer(g, a, end, arc.ttl as f32 * 0.48, ORANGE, GOLD);
            if arc.ttl > 3 {
                tracer(g, a, end, 1.2, GOLD, WHITE);
            }
            continue;
        }
        let length = sqrt((arc.a - arc.b).len2());
        let n = (length / 9.) as u32 + 2;
        let mut prev = a;
        let edge = if arc.color >= 5 {
            PINK
        } else if arc.color == 3 || b.build.path[ARC] == 2 {
            VIOLET
        } else {
            GLOW + 4
        };
        for i in 1..=n {
            let seed = b.ticks / 2 + i * 77 + ((arc.a.y.abs() * 100.) as u32) % 991;
            if i % 4 == 1 && arc.ttl >= 5 && i < n {
                let q = prev.offset(signed(seed + 7) * 9., signed(seed + 13) * 7.);
                g.line(prev, q, edge);
                g.line(
                    q,
                    q.offset(signed(seed + 19) * 7., signed(seed + 31) * 5.),
                    CYAN,
                );
            }
            let amp = if i == n { 0. } else { 4.1 };
            let q = a
                .mix(end, i as f32 / n as f32)
                .offset(amp * signed(seed), amp * signed(seed + 1));
            if arc.ttl >= 3 {
                tracer(g, prev, q, 2., GLOW + 2, edge);
            }
            g.line(prev, q, if arc.ttl > 4 { WHITE } else { CYAN });
            prev = q;
        }
        let (x, y) = pos(end);
        if arc.ttl > 3 {
            forge::fx(
                g,
                forge::CHAIN,
                x,
                y,
                9 - arc.ttl,
                if arc.color == 5 { 34 } else { 24 },
            );
        }
        g.spark(x, y, 3, CYAN);
        g.spark(x, y, 2, WHITE);
    }
}
fn bursts(g: &mut Canvas, b: &Battle) {
    for e in &b.sparks {
        if e.duration <= e.age {
            continue;
        }
        let f = e.age as f32 / e.duration as f32;
        let a = view(b, e.at);
        let r = e.scale as f32;
        let rad = r * (f * (2. - f));
        let extent = if e.kind == K_CRIT {
            42.
        } else {
            (rad * 1.32 + 28.).max(55.)
        };
        if !near(g, a, extent) {
            continue;
        }
        let (x, y) = pos(a);
        match e.kind {
            K_FROST | K_PULSE | K_LIGHT | K_HEAL | K_LOOT => {
                let col = match e.kind {
                    K_HEAL => MINT,
                    K_FROST => CYAN,
                    K_PULSE => GOLD,
                    K_LIGHT => VIOLET,
                    _ => CYAN,
                };
                match e.kind {
                    K_HEAL | K_LOOT => forge::fx(g, forge::REPAIR, x, y, e.age, 66),
                    K_LIGHT => forge::fx(g, forge::CHAIN, x, y, e.age, 52),
                    K_FROST => {
                        forge::fx(g, forge::ICE, x, y, e.age, if r >= 90. { 82 } else { 42 })
                    }
                    _ => forge::fx(g, forge::PULSE, x, y, e.age, 84),
                }
                loop_line(g, a, rad, rad * ISO, 44, col);
                if f < 0.64 {
                    loop_line(g, a, rad * 0.81, rad * ISO * 0.81, 32, WHITE)
                }
                for j in 0..11 {
                    let u = circle(j as f32 * 2.4 + f * 0.52);
                    let at = a.offset(u.x * rad, u.y * rad * ISO);
                    let (i, j) = pos(at);
                    if e.kind == K_FROST && r > 72. && f > 0.14 {
                        let crystal = b.build.path[ICE] != 2;
                        let branch = if crystal { u } else { u.rot(1.1) };
                        let q = |x: f32, y: f32| {
                            let p = branch * x + branch.side() * y;
                            at.offset(p.x, p.y * ISO)
                        };
                        let h = (1. - f) * 12. + 1.;
                        g.tri(
                            q(-h, 0.),
                            q(1., 3.),
                            q(h, 0.),
                            if crystal { CYAN } else { VIOLET },
                        );
                        g.tri(q(-h, 0.), q(1., -2.), q(h, 0.), GLOW + 2);
                        g.line(q(0., 0.), q(h, 0.), PAPER);
                    } else {
                        g.spark(i, j, round(4. * (1. - f)), col);
                    }
                }
            }
            K_LINK => {
                let c = crate::arsenal::hue(e.scale as usize);
                for i in 0..4 {
                    let s = circle(i as f32 * PI * 0.5 + f * 1.5);
                    let q = a.offset(s.x * (13. + f * 9.), s.y * (13. + f * 9.) * ISO);
                    disk(g, q, if f < 0.6 { 2 } else { 1 }, c);
                    if f < 0.5 {
                        disk(g, q, 1, PAPER);
                    }
                }
            }
            K_SLICE => {
                forge::fx(g, forge::BLADE, x, y, e.age, 64);
                for i in 0..5 {
                    let angle = (i as f32 + f * 4.) * TAU / 5.;
                    let s = |n: f32| a.offset(cos(n) * rad, sin(n) * rad * ISO);
                    tracer(g, s(angle), s(angle + 0.83), 1.8, PINK, WHITE);
                }
            }
            K_HIT => {
                forge::fx(g, forge::HIT, x, y, e.age, 26);
                let mag = round(r * (1. - f));
                g.spark(x, y, mag, ORANGE);
                g.spark(x, y, mag * 2 / 3, WHITE);
                g.disc(x, y, if f < 0.4 { 2 } else { 1 }, WHITE);
            }
            K_CRIT => {
                let yy = y - 8 - round(f * (2. - f) * 20.);
                if f < 0.33 {
                    g.spark(x, y, round((1. - f * 3.) * 14.), GOLD);
                    g.spark(x, y, round((1. - f * 3.) * 10.), WHITE);
                }
                let sz = if f < 0.29 { 2 } else { 1 };
                let left = x - 3 * sz * (e.scale.max(1).ilog10() as i32 + 1);
                g.number(left + 1, yy + 1, e.scale as u32, 1, sz, INK);
                g.number(left, yy, e.scale as u32, 1, sz, GOLD);
                g.letter(
                    left - 6 * sz,
                    yy,
                    b'!',
                    sz,
                    if f < 0.25 { WHITE } else { ORANGE },
                );
            }
            _ => {
                let large = e.kind == K_BIG;
                let side = if large {
                    if r > 70. {
                        100
                    } else {
                        (r as i32 + 18).min(64)
                    }
                } else {
                    if r > 20. {
                        52
                    } else {
                        38
                    }
                };
                forge::fx(g, forge::BURST, x, y, e.age, side);
                // Layer physical shards over the baked flash. Keep the
                // biggest flashes local and clear the core before the smoke.
                for j in 0..if large { 12 } else { 8 } {
                    let k = e.seed as u32 + j * 2135;
                    let u = circle(rand(k) * TAU);
                    let v = rad * (0.65 + 0.60 * rand(k + 33));
                    let q = a.offset(u.x * v, u.y * v * ISO + f * f * 4.);
                    let end = q.offset(-u.x * 8. * (1. - f), -u.y * 7. * (1. - f));
                    let color = if f < 0.26 {
                        PAPER
                    } else if f < 0.64 {
                        GOLD
                    } else {
                        ORANGE
                    };
                    g.line(end, q, color);
                    if j % 3 == 1 && f < 0.67 {
                        g.line(end.offset(-1., 1.), q.offset(-1., 1.), SCARLET + 4);
                    }
                    if j % 4 == 0 && f > 0.48 {
                        disk(g, q, 1, METAL + 4)
                    }
                }
                // Leave room for the drawn smoke curls and fragments. A
                // cluster of small kills should not become a wall of white.
                if f < 0.4 {
                    let mag = (r.min(26.) * 0.45 + 1.) * (0.36 + 0.64 * sin(PI * f * 1.53));
                    let s = round(mag * if large { 0.83 } else { 0.59 }).max(1);
                    g.disc(x, y, s + 2, SCARLET + 3);
                    g.disc(x, y - 1, s, ORANGE);
                    g.disc(x, y - 1, (s * 2 / 3).max(1), GOLD);
                    if f < 0.23 {
                        g.disc(x, y - 1, s / 2, WHITE);
                        g.spark(x, y, s + 5, WHITE);
                    }
                    if f < 0.095 {
                        g.disc(x, y, s + 1, WHITE);
                        let v = round((r * 0.60 + 7.) * (1. - f * 5.));
                        g.span(x - v - 3, x + v + 3, y, WHITE);
                        g.linei(x + v / 2, y - v / 2, x - v / 2, y + v / 2, PAPER);
                    }
                }
            }
        }
    }
}
fn blades(g: &mut Canvas, b: &Battle) {
    let xy = |q| view(b, q);
    for i in 0..b.blade_count() {
        let a = b.blade(i);
        let c = xy(a);
        if !near(g, c, 55.) {
            continue;
        }
        let spin = if i >= 4 { 1. } else { -1. };
        for j in 1..=4 {
            let d = xy(a.rot(spin * j as f32 * 0.105));
            let e = xy(a.rot(spin * (j - 1) as f32 * 0.105));
            tracer(
                g,
                d,
                e,
                1.8,
                PURPLE + 3,
                if j == 1 { PINK } else { PURPLE + 6 },
            );
        }
        let axis = a.unit();
        let q = |x: f32, y: f32| xy(a + axis * x + axis.side() * y);
        g.quad(q(-1., -12.), q(7., -2.), q(5., 7.), q(-5., 13.), INK);
        let mirror = b.build.path[BLADE] == 2;
        g.quad(
            q(0., -11.),
            q(6., -2.),
            q(4., 6.),
            q(-4., 11.),
            if mirror { CYAN } else { PINK },
        );
        g.tri(q(0., -11.), q(1., 2.), q(-4., 11.), IVORY + 7);
        g.line(q(-4., 10.), q(5., 0.), PAPER);
        g.line(q(5., -2.), q(4., 5.), if mirror { MINT } else { VIOLET });
        disk(g, c, 2, INK);
        disk(g, c, 1, GOLD);
    }
}
fn friendly(g: &mut Canvas, air: &mut Air, b: &Battle) {
    let xy = |q| view(b, q);
    let time = b.time();
    let dir = b.heading;
    if near(g, xy(O), 58.) {
        let q = |x: f32, y: f32| xy(dir * y + dir.side() * x + pt(9., 24.));
        g.quad(q(-24., 4.), q(24., 4.), q(22., -2.), q(-22., -2.), DEPTH);
        g.quad(q(-4., 12.), q(4., 12.), q(2., -16.), q(-2., -16.), DEPTH);
        g.quad(q(-8., -12.), q(8., -12.), q(6., -16.), q(-6., -16.), DEPTH);
    }
    // The screen Y axis is opposite world Z. A right-handed orthogonal
    // frame keeps the fuselage and wings perpendicular at diagonal headings.
    let u = v(-dir.y, 0., -dir.x);
    let z = v(dir.x, 0., -dir.y);
    let bank = b.bank * 0.65;
    let world_x = u * cos(bank) - Y * sin(bank);
    let world_y = Y * cos(bank) + u * sin(bank);
    let elev = sqrt(1. - ISO * ISO);
    let view = |q: V| v(q.x, q.y * elev + q.z * ISO, q.z * elev - q.y * ISO);
    let m = Basis {
        p: v(0., 0., 0.),
        x: view(world_x),
        y: view(world_y),
        z: view(z),
    };
    let cam = Camera {
        eye: v(0., 0., -26.),
        cx: 240. + b.recoil.x + b.screen.x,
        hy: ORIGIN + (b.recoil.y + b.screen.y) * ISO,
        f: 288.,
    };
    let fly = sqrt(b.speed.len2()) / 120.;
    if fly > 0.18 {
        // Fine contrails follow bank rather than the glass HUD. They also
        // make input direction visible when the sea has few nearby islands.
        for s in [-1., 1.] {
            let tip = cam.project(m.pt(v(s * 2.14, 0.12, -0.24)));
            let mut last = tip;
            for j in 1..=5 {
                let f = j as f32 * 0.2;
                let r = dir.rot(-bank * 2.1 * f);
                let a = tip.offset(-r.x * fly * f * 29., -r.y * ISO * fly * f * 29.);
                g.line(last, a, if j < 3 { TRAIL + 2 } else { REEF + 6 - j as u8 });
                last = a;
            }
        }
    }
    if near(g, xy(O), 66.) {
        if b.hp * 3 <= b.max_hp && b.hp > 0 {
            for j in 0..6 {
                let f = fract(time * 2.1 + j as f32 / 6.);
                let q = xy(dir * (-16. - f * 34.) + dir.side() * (sin(time * 6. + f * 7.) * 2.5));
                disk(
                    g,
                    q.offset(0., -6. * f),
                    1 + round(f * 2.2),
                    if f <= 0.3 { ORANGE } else { METAL + 2 },
                );
            }
        }
        if b.frenzy > 0 {
            for s in [-1., 1.] {
                let v = pt(dir.x, dir.y * ISO);
                let w = v.side();
                let a = xy(O + w * (s * 18.) - dir * 1.);
                let len = 22. + 7. * sin(time * 32.);
                let tail = a.offset(-v.x * len, -v.y * len);
                tracer(g, tail, a, 2.3, ORANGE, GOLD);
                g.line(a, tail.mix(a, 0.35), WHITE);
                let c = xy(O + w * (s * 27.));
                g.spark(round(c.x), round(c.y), 3, GOLD);
            }
        }
        for s in [-1., 1.] {
            let root = cam.project(m.pt(v(s * 1.13, -0.12, -0.12)));
            jet(
                g,
                root,
                pt(dir.x, dir.y * ISO),
                0.94 + fly * 1.13 + 0.14 * cos(time * 29.),
                GLOW + 4,
                CYAN,
            );
        }
        let center = xy(O);
        if b.shield > 0 && (b.shield > 18 || b.shield % 6 > 2) {
            loop_line(
                g,
                center,
                29.,
                25.,
                32,
                if b.flash > 0 { RED } else { CYAN },
            );
            for j in 0..3 {
                let a = time * 2.4 + TAU * j as f32 / 3.;
                let q = |k: f32| center.offset(cos(a + k) * 29., sin(a + k) * 25.);
                g.line(q(0.), q(0.18), WHITE);
            }
        }
        let at = |x: f32, y: f32, z: f32| cam.project(m.pt(v(x, y, z)));
        for side in [-1., 1.] {
            g.quad(
                at(0., 0., 0.54),
                at(side * 2.35, 0.2, 0.4),
                at(side * 2.26, 0.15, -0.33),
                at(0., 0., -0.38),
                INK,
            );
            g.quad(
                at(0., 0.05, -1.),
                at(side * 0.9, 0.16, -1.19),
                at(side * 0.8, 0.13, -1.67),
                at(0., 0.12, -1.74),
                INK,
            );
        }
        g.quad(
            at(-0.29, 0.08, 1.44),
            at(0.29, 0.08, 1.44),
            at(0.24, 0.03, -1.41),
            at(-0.24, 0.03, -1.41),
            INK,
        );
        air.draw(g, &cam, m, time);
        // Leading-edge highlights, canopy sheen and a strobing navigation light.
        for side in [-1., 1.] {
            g.line(
                at(side * 0.52, 0.10, 0.32),
                at(side * 1.92, 0.18, 0.22),
                IVORY + 6,
            );
            g.line(
                at(side * 1.83, 0.19, -0.28),
                at(side * 2.1, 0.21, -0.18),
                SCARLET + 1,
            );
            let tip = at(2.16 * side, 0.21, 0.05);
            if sin(time * 6.6 + side) > 0.73 {
                g.spark(
                    round(tip.x),
                    round(tip.y),
                    2,
                    if side > 0. { CYAN } else { PAPER },
                );
            }
        }
        g.line(at(-0.10, 0.5, 0.03), at(-0.10, 0.39, 0.23), GLASS + 7);
    }
    for j in 0..b.drones() {
        let pos = b.satellite(j);
        let a = xy(pos);
        if !near(g, a, 12.) {
            continue;
        }
        let d = pos.unit();
        let q = |x, y| xy(pos + d * x + d.side() * y);
        g.line(q(-5., 0.), q(-11., 0.), GLOW + 3);
        g.quad(q(8., 0.), q(-4., 7.), q(-7., 0.), q(-4., -7.), INK);
        g.tri(q(7., 0.), q(-4., 6.), q(-1., 0.), IVORY + 7);
        g.tri(q(7., 0.), q(-4., -6.), q(-1., 0.), METAL + 6);
        if b.build.path[WING] == 2 {
            for s in [-1., 1.] {
                g.tri(q(4., s * 3.), q(-6., s * 9.), q(-4., s * 3.), BLUE + 6);
                g.line(q(4., s * 3.), q(-6., s * 9.), PAPER);
            }
        }
        g.line(q(-4., -5.), q(-5., -1.), MINT);
        g.line(q(4., 0.), q(-3., 0.), GLOW + 3);
        disk(g, a, 2, GLOW + 3);
        disk(g, a, 1, MINT);
        disk(g, q(-5., 0.), 2, AQUA);
    }
}
fn air_raid(g: &mut Canvas, b: &Battle) {
    let strike = b.strike;
    if strike.timer == 0 {
        return;
    }
    let active = !strike.tracking();
    let col = if active { CORAL } else { GOLD };
    let fade = strike.timer as f32 / strike.span as f32;
    let r = strike.radius();
    for j in 0..strike.count() {
        let c = view(b, strike.center(j));
        // The diving tracer can intersect a strip far above its target.
        if !near(g, c, r + 11.)
            && !(strike.timer <= 10
                && near(g, c.offset(0., -(strike.timer as f32) * 12. - 14.5), 19.))
        {
            continue;
        }
        let q = |a: f32, k: f32| c.offset(cos(a) * k, sin(a) * k * ISO);
        // Show progress with a broken outer rim. Gold tracks the player,
        // while fixed marks and a red centre cross indicate a locked site.
        let theta = if active { 0. } else { fade * 2.75 };
        for i in 0..16 {
            let a = theta + TAU * i as f32 / 16.;
            let highlighted = (i as f32) < fade * 16.;
            let leading = q(a, r + 3.);
            let trailing = q(a + 0.215, r + 3.);
            tracer(
                g,
                leading,
                trailing,
                1.4,
                INK,
                if highlighted { col } else { HAZARD + 2 },
            );
        }
        if active {
            for s in [-1., 1.] {
                let e = if strike.timer < 20 { 8. } else { 5. };
                tracer(
                    g,
                    c.offset(-e, e * s),
                    c.offset(e, -e * s),
                    1.35,
                    INK,
                    CORAL,
                );
            }
        }
        if active && strike.timer < 21 {
            let (x, y) = pos(c);
            for i in -6..=6 {
                let half = round(r * sqrt(1. - sq(i as f32 / 7.)));
                let row = y + round(r * ISO * i as f32 / 7.);
                if row >= g.top && row < g.top + ROWS as i32 {
                    for dx in (-half..=half).step_by(5) {
                        g.dot(x + dx, row, HAZARD + 5);
                    }
                }
            }
        }
        loop_line(g, c, r + 1., (r + 1.) * ISO, 30, INK);
        loop_line(g, c, r, r * ISO, 30, col);
        loop_line(
            g,
            c,
            r * fade,
            r * fade * ISO,
            20,
            if active { PINK } else { PAPER },
        );
        for n in 0..4 {
            let a = theta + n as f32 * PI * 0.5;
            g.tri(q(a, r - 6.), q(a - 0.16, r + 7.), q(a + 0.16, r + 7.), INK);
            g.tri(q(a, r - 4.), q(a - 0.11, r + 5.), q(a + 0.11, r + 5.), col);
            g.line(q(a, r), q(a, r + 5.), WHITE);
        }
        if strike.timer <= 10 {
            let top = c.offset(0., -(strike.timer as f32) * 12.);
            g.tri(
                top.offset(-3.8, -2.),
                top.offset(3.8, -2.),
                top.offset(0., -27.),
                HAZARD + 2,
            );
            tracer(g, top.offset(0., -29.), top, 2.6, CORAL, WHITE);
            disk(g, top, 4, INK);
            disk(g, top, 3, ORANGE);
            disk(g, top, 2, WHITE);
        }
    }
}

pub fn draw(g: &mut Canvas, air: &mut Air, b: &Battle) {
    sea(g, b);
    let t = b.time();
    for q in &b.gems {
        if q.kind != 0 {
            gem(g, q, t, b);
        }
    }
    for e in &b.enemies {
        if e.alive() && e.kind != BOSS {
            enemy(g, e, t, b);
        }
    }
    if b.boss() {
        boss(g, &b.enemies[b.boss_slot as usize], b);
    }
    shots(g, b);
    blades(g, b);
    bursts(g, b);
    breakup::draw(g, b);
    if b.pulse > 0 {
        let r = (37. - b.pulse as f32) * 9.;
        loop_line(g, xy(O), r, r * ISO, 56, GOLD);
        loop_line(g, xy(O), r * 0.986, r * ISO * 0.986, 56, WHITE);
    }
    air_raid(g, b);
    friendly(g, air, b);
    for q in &b.enemy_shots {
        if q.ttl == 0 {
            continue;
        }
        let a = view(b, q.at);
        if !near(g, a, 18.) {
            continue;
        }
        let v = pt(q.v.x, q.v.y * ISO).unit();
        let back = a.offset(-v.x * 11., -v.y * 11.);
        tracer(g, back, a, 1.8, HAZARD + 2, PINK);
        disk(g, a, 6, INK);
        disk(g, a, 5, HAZARD + 3);
        disk(g, a, 4, CORAL);
        disk(g, a.offset(-0.6, -0.7), 3, PINK);
        disk(g, a, 2, PAPER);
        disk(g, a.offset(-1., -1.), 1, WHITE);
    }
    // Keep the actual hit point legible even under a bullet or a satellite.
    let (cx, cy) = pos(view(b, O));
    g.disc(cx, cy, 4, INK);
    g.disc(cx, cy, 3, if b.shield > 0 { CYAN } else { PAPER });
    g.disc(cx, cy, 2, INK);
    g.disc(cx, cy, 1, if b.flash > 0 { RED } else { MINT });
    g.dot(cx, cy, WHITE);

    if b.flash > 6 {
        for i in 0..3 {
            g.rect(i, 0, 1, HEIGHT, RED);
            g.rect(WIDTH - 1 - i, 0, 1, HEIGHT, RED);
        }
    } else if b.frenzy > 0 {
        for i in 0..13 {
            let dx = if i % 2 == 0 { 1 } else { -1 };
            let y = round(fract(rand(3256 + i) + t * 0.76) * 270.);
            let x = if dx == 1 { 0 } else { 479 };
            let u = round(rand(123 + i) * 11.) + 3;
            g.linei(x, y, x + dx * u, y - u, GOLD);
            g.linei(x, y + 1, x + dx * (u / 2), y - u / 2 + 1, ORANGE);
        }
    }
}
