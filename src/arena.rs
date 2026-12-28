//! Isometric combat renderer. World-space offsets are projected to the water
//! plane. The original triangle mesh is rotated into the same camera frame.
use crate::{air::Air, battle::*, coast::*, color::*, draw::*, math::*};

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
        let (a, b, u, v) = (
            s(0., 7., 0.),
            s(11., -5., 0.),
            s(8., -8., 0.),
            s(0., -5., 0.),
        );
        poly(g, a, b, u, v, mat(0));
        g.tri(
            a,
            s(10., -4., 1.),
            s(3., -3., 3.),
            mat(if sign > 0. { 4 } else { 5 }),
        );
        g.tri(a, s(3., -3., 3.), v, mat(3));
        g.line(
            s(2., 5., 1.),
            s(9., -3., 1.),
            if e.freeze > 0 { CYAN } else { base + 6 },
        );
        g.line(s(10., -4., 1.), s(8., -6., 1.), trim);
        if heavy || e.kind == BLIMP {
            poly(
                g,
                s(5., 5., 2.),
                s(8., 4., 1.),
                s(8., -5., 1.),
                s(4., -6., 2.),
                METAL,
            );
            g.line(s(6., 4., 2.), s(6., -5., 2.), trim);
            g.line(s(7., 4., 1.), s(7., -5., 1.), METAL + 4);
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
    if !near(g, c, 96.) {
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
    for (r, col) in [
        (14, INK),
        (12, hue),
        (10, base + 1),
        (8, base + 4),
        (5, hue),
        (3, WHITE),
    ] {
        disk(g, core, r, col)
    }
    for k in 0..3 {
        let a = t * 2. + k as f32 * TAU / 3.;
        disk(g, core.offset(cos(a) * 12., sin(a) * 12.), 2, PAPER);
    }
    if e.reload < 21 {
        let to = xy(O);
        for n in 0..12 {
            let r = n as f32 / 12.;
            g.line(
                c.mix(to, r),
                c.mix(to, r + 0.032),
                if n % 2 == 0 { RED } else { GOLD },
            )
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
        if !near(g, a, 30.) {
            continue;
        }
        let dir = pt(q.v.x, q.v.y * ISO);
        let tail = |len: f32| a.offset(-dir.x * len, -dir.y * len);
        if q.kind == MISSILE {
            tracer(g, tail(22.), tail(6.), 1.2, HAZARD + 2, ORANGE);
            tracer(g, tail(13.), tail(5.), 1.7, ORANGE, GOLD);
            tracer(g, tail(6.), a, 2.65, INK, WHITE);
            tracer(g, tail(6.), a, 1.65, SCARLET + 5, PAPER);
            disk(g, a, 1, GOLD);
        } else {
            let glow = match q.kind {
                SCOUT | DRONE => MINT,
                PETAL => PINK,
                REFLECT => CYAN,
                _ => GOLD,
            };
            tracer(
                g,
                tail(11.),
                a,
                1.45,
                if q.kind != NORMAL { GLOW + 2 } else { ORANGE },
                glow,
            );
            g.line(tail(5.), a, WHITE);
            disk(g, a, 1, WHITE);
        }
    }
    for arc in &b.arcs {
        if arc.ttl == 0 {
            continue;
        }
        let (a, end) = (view(b, arc.a), view(b, arc.b));
        if a.y.max(end.y) + 7. < g.top as f32 || a.y.min(end.y) - 7. > (g.top + ROWS as i32) as f32
        {
            continue;
        }
        if arc.color == 7 {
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
        } else if arc.color == 3 {
            VIOLET
        } else {
            GLOW + 4
        };
        for i in 1..=n {
            let seed = b.ticks / 2 + i * 77;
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
        g.spark(x, y, 5, CYAN);
        g.spark(x, y, 3, WHITE);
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
            rad * 1.32 + 28.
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
                loop_line(g, a, rad, rad * ISO, 34, col);
                if f < 0.64 {
                    loop_line(g, a, rad * 0.81, rad * ISO * 0.81, 32, WHITE)
                }
                for j in 0..11 {
                    let u = circle(j as f32 * 2.4 + f * 0.52);
                    let at = a.offset(u.x * rad, u.y * rad * ISO);
                    let (i, j) = pos(at);
                    g.spark(i, j, round(4. * (1. - f)), col);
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
                for i in 0..5 {
                    let angle = (i as f32 + f * 4.) * TAU / 5.;
                    let s = |n: f32| a.offset(cos(n) * rad, sin(n) * rad * ISO);
                    tracer(g, s(angle), s(angle + 0.83), 1.8, PINK, WHITE);
                }
            }
            K_HIT => {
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
                // Hot core on the impact frame. A cooled smoke layer rises
                // underneath the shock front, while each shard slows down.
                if f > 0.11 && f < 0.77 {
                    for j in 0..5 {
                        let u = circle(e.seed as f32 * 0.14 + j as f32 * 2.4);
                        let s = round(r.min(30.) * (0.08 + 0.18 * sin((f - 0.11) * 4.7)));
                        let at = a.offset(u.x * rad * 0.47, u.y * rad * 0.39 - 9. * f);
                        disk(g, at, s, if f < 0.28 { SCARLET + 2 } else { DEEP + 1 });
                        disk(
                            g,
                            at.offset(-1., -1.),
                            (s - 2).max(0),
                            if f < 0.4 { ORANGE } else { DEEP + 4 },
                        );
                    }
                }
                if f < 0.64 && (large || f < 0.3) {
                    loop_line(
                        g,
                        a,
                        rad,
                        rad * 0.78,
                        22,
                        if f < 0.24 { WHITE } else { ORANGE },
                    );
                    if f < 0.20 {
                        loop_line(g, a, rad + 1., rad * 0.78 + 1., 22, GOLD)
                    }
                }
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
                if f < 0.64 {
                    let mag = (r.min(26.) * 0.45 + 1.) * (0.36 + 0.64 * sin(PI * f * 1.53));
                    let s = round(mag).max(1);
                    g.disc(x, y, s + 2, SCARLET + 3);
                    g.disc(x, y - 1, s, ORANGE);
                    g.disc(x, y - 1, (s * 2 / 3).max(1), GOLD);
                    if f < 0.4 {
                        g.disc(x, y - 1, s / 2, WHITE);
                        g.spark(x, y, s + 5, WHITE);
                    }
                    if f < 0.15 {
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
        if !near(g, c, 26.) {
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
        g.quad(q(0., -11.), q(6., -2.), q(4., 6.), q(-4., 11.), PINK);
        g.tri(q(0., -11.), q(1., 2.), q(-4., 11.), IVORY + 7);
        g.line(q(-4., 10.), q(5., 0.), PAPER);
        disk(g, c, 2, INK);
        disk(g, c, 1, GOLD);
    }
}
fn friendly(g: &mut Canvas, air: &mut Air, b: &Battle) {
    let xy = |q| view(b, q);
    let time = b.time();
    let dir = b.heading;
    if near(g, xy(O), 52.) {
        shadow(g, xy(O), dir, 24.)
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
    if near(g, xy(O), 53.) {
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
        air.draw(g, &cam, m, time);
        // Small, consistent hit core. Only this disc can be damaged.
        let (cx, cy) = pos(center);
        g.disc(cx, cy, 3, INK);
        g.disc(cx, cy, 2, if b.flash > 0 { RED } else { MINT });
        g.dot(cx, cy, WHITE);
    }
    for j in 0..b.drones() {
        let pos = b.satellite(j);
        let a = xy(pos);
        if !near(g, a, 12.) {
            continue;
        }
        let d = pos.unit();
        let q = |x, y| xy(pos + d * x + d.side() * y);
        g.quad(q(8., 0.), q(-4., 7.), q(-7., 0.), q(-4., -7.), INK);
        g.tri(q(7., 0.), q(-4., 6.), q(-1., 0.), IVORY + 7);
        g.tri(q(7., 0.), q(-4., -6.), q(-1., 0.), METAL + 6);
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
            let a = n as f32 * PI * 0.5;
            g.tri(q(a, r - 4.), q(a - 0.11, r + 5.), q(a + 0.11, r + 5.), col);
            g.line(q(a, r), q(a, r + 5.), WHITE);
        }
        if strike.timer <= 10 {
            let top = c.offset(0., -(strike.timer as f32) * 12.);
            tracer(g, top.offset(0., -29.), top, 2.6, CORAL, WHITE);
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
        if !near(g, a, 9.) {
            continue;
        }
        g.line(a, view(b, q.at - q.v * 5.), PINK);
        disk(g, a, 5, HAZARD + 1);
        disk(g, a, 4, CORAL);
        disk(g, a, 2, PAPER);
    }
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
