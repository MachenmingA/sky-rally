use crate::{color::*, draw::*, math::*};

fn cloud(g: &mut Canvas, x: i32, y: i32, w: i32, h: i32, id: u32) {
    if x + w < 0
        || x - w > WIDTH
        || y + h < 0
        || y - h > HEIGHT
        || y + 5 < g.top
        || y - h * 2 >= g.top + ROWS as i32
    {
        return;
    }
    // Several offset cloud banks, trailing wisps and sunlit rims.
    let a = id * 243;
    for pass in 0..3 {
        let cc = [CLOUD + 3, CLOUD + 2, CLOUD + 1][pass];
        let v = [0, 3, 7][pass];
        for k in 0..8 {
            let f = (k as f32 - 3.5) / 3.7;
            let xx = x + round(f * w as f32 * 0.89) - v;
            let rx = round(w as f32 * (0.15 + rand(a + k) * 0.18));
            let ry = round(h as f32 * (0.60 + 0.53 * rand(a + k + 15)) * (1. - f * f * 0.86));
            let yy = y - round(ry as f32 * 0.23);
            if pass == 2 && h < 10 {
                continue;
            }
            let dy = (v * h) / 12;
            for j in (-ry).max(-yy - dy)..=(ry.min(y - yy - dy - pass as i32)) {
                let n = round(rx as f32 * sqrt((1. - sq(j as f32 / ry.max(1) as f32)).max(0.)));
                g.span(xx - n, xx + n + 1, yy + j + dy, cc);
            }
        }
    }
    for k in 0..9 {
        let xx = x + round(signed(a + 60 + k) * w as f32);
        let yy = y + round(4. * rand(a + 90 + k));
        let len = round(w as f32 * (0.09 + rand(a + 30 + k) * 0.45));
        g.span(
            xx - len,
            xx + len + 1,
            yy,
            if k % 2 == 0 { CLOUD + 2 } else { CLOUD + 3 },
        );
    }
}
fn ridge(x: f32, k: u32) -> f32 {
    let j = floor(x) as u32;
    lerp(
        rand(j.wrapping_add(k)),
        rand(j.wrapping_add(k + 1)),
        fract(x),
    )
}
pub fn sky(g: &mut Canvas, cam: &Camera, t: f32, title: bool) -> i32 {
    let hy = round(cam.hy);
    let theme = g.theme;
    let sun_x = if theme == 1 { 341 } else { 376 } - round(cam.eye.x * 0.54);
    let sun_y = hy - if title { 72 } else { 52 };
    if g.top >= hy + 5 {
        return sun_x;
    }
    let radius = if theme == 1 {
        23
    } else if theme == 2 {
        14
    } else {
        17
    };
    for y in g.top..hy.min(g.top + ROWS as i32) {
        let f = 47. * y as f32 / hy as f32;
        g.span(0, WIDTH, y, SKY + (f as u8).min(47));
    }
    if theme == 2 && g.top <= round(hy as f32 * 0.83) + 1 {
        for k in 0..109 {
            let x = round(rand(k * 347) * WIDTH as f32 - cam.eye.x * 0.21);
            let y = round(rand(k * 347 + 2) * hy as f32 * 0.83);
            let n = sin(t * 1.7 + k as f32 * 2.);
            if n > 0.98 {
                g.spark(x, y, 1, WHITE)
            } else {
                g.dot(x, y, if n > 0.1 { CLOUD + 3 } else { CLOUD + 1 });
            }
        }
    }
    // Atmospheric disk. The last few colors are mixed only once per row band.
    for y in (sun_y - radius * 3).max(g.top)..(sun_y + radius * 3).min(hy).min(g.top + ROWS as i32)
    {
        for x in (sun_x - radius * 3).max(0)..(sun_x + radius * 3).min(WIDTH) {
            let d2 = (x - sun_x) * (x - sun_x) + (y - sun_y) * (y - sun_y);
            if d2 > radius * radius * 9 {
                continue;
            }
            if d2 <= radius * radius {
                g.dot(x, y, SUN + 7);
                continue;
            }
            let v = if d2 < radius * radius * 5 / 4 {
                3
            } else if d2 < radius * radius * 2 {
                2
            } else if d2 < radius * radius * 4 {
                1
            } else {
                0
            };
            let dy = match (x & 1, y & 1) {
                (0, 0) => 0,
                (1, 1) => 1,
                (1, 0) => 2,
                _ => 3,
            };
            if v > dy {
                g.dot(x, y, if theme == 2 { SUN + 1 } else { SKY + 43 })
            }
        }
    }
    let drift = (t * 1.8) % 760.;
    for (j, &(base, d, w, h)) in [
        (-20, 51, 65, 21),
        (115, 22, 58, 12),
        (244, 18, 40, 8),
        (289, 55, 50, 12),
        (465, 34, 69, 27),
        (513, 77, 45, 10),
        (655, 49, 81, 17),
        (65, 90, 34, 6),
    ]
    .iter()
    .enumerate()
    {
        let cx = (base as f32 + drift - cam.eye.x * 0.88 + 900.) % 760. - 140.;
        let yy = hy - d + if title { 0 } else { 4 };
        cloud(g, round(cx), yy, w, h, j as u32 + 91);
    }
    // Distant cliffs in three parallax layers, with water channels left open.
    if g.top + ROWS as i32 <= hy - 38 {
        return sun_x;
    }
    for k in 0..3 {
        let base = (k + 23 + theme as u32 * 3) * 178;
        for x in 0..WIDTH {
            let dx = x as f32 + cam.eye.x * (0.56 + 0.40 * k as f32) + 60.;
            let f = dx / (45. + k as f32 * 6.);
            let fall = (((x - CX) as f32 / 230.).abs() * 0.8).min(0.70);
            let h = (ridge(f, base) * 20.
                + ridge(f * 3.72, base + 150) * 7.
                + ridge(f * 9., base + 91) * 3.
                - 10.
                - k as f32 * 4.
                + fall * 11.)
                * (1. - k as f32 * 0.10);
            let n = round(h).max(0);
            for y in hy - n..hy {
                g.dot(x, y, MOUNT + k as u8);
            }
        }
    }
    sun_x
}
pub fn ocean(g: &mut Canvas, cam: &Camera, t: f32, sun: i32) {
    let hy = round(cam.hy);
    if g.top + ROWS as i32 <= hy {
        return;
    }
    for y in hy.max(g.top)..g.top + ROWS as i32 {
        let k = (y - hy) as f32 / (HEIGHT - hy) as f32;
        let f = if k < 0.24 {
            k * 41.
        } else {
            10. + (k - 0.24) * 27.
        };
        g.span(0, WIDTH, y, SEA + (f as u8).min(31));
        let seed = (y * 157) as u32;
        let band = 13. + k * 65.;
        for j in 0..4 {
            let phase = rand(seed + j) * 245. + t * (0.41 + rand(seed + 55) * 0.69);
            let dx = signed(seed + 25 + j * 3) * band + sin(phase) * 5.;
            let x = sun + round(dx);
            let len = round(
                (1. + rand(seed + 13 + j) * 10. + k * 18.)
                    * (1.15 - dx.abs() / (band + 6.))
                    * (1. + sin(phase * 2.)),
            );
            if len > 0 && rand(seed + j + 58) > k * 0.8 {
                let c = if j < 2 {
                    WAVE + 2
                } else if dx.abs() < band * 0.51 {
                    SUN + 5
                } else {
                    WAVE + 3
                };
                g.span(x - len, x + len, y, c);
            }
        }
    }
    // Short patches of foam on a horizontal 3D plane. Geometry slides past the camera.
    let near = (g.top + ROWS as i32 + 5 - hy).max(1) as f32;
    let far = (g.top - hy - 5).max(1) as f32;
    let a = floor(cam.f * cam.eye.y * 0.8 / near).max(0);
    let b = round(cam.f * (cam.eye.y + 1.) * 0.8 / far) + 3;
    for row in (a - 2).max(0)..b.min(108) {
        let line = floor(cam.eye.z * 0.8) + row;
        let seed = (line as u32).wrapping_mul(533);
        let depth = (line as f32 + rand(seed)) * 1.25 - cam.eye.z;
        if depth <= 1. {
            continue;
        }
        let scale = cam.f / depth;
        let y = cam.hy + cam.eye.y * scale;
        if y > (g.top + ROWS as i32) as f32 + 5. || y + scale + 4. < g.top as f32 {
            continue;
        }
        for j in 0..8u32 {
            let h = seed.wrapping_add(j * 7);
            let u = rand(h.wrapping_add(1)) * 180. - 90.;
            let xx = cam.cx + (u - cam.eye.x + sin(t * 0.65 + u * 6.) * 0.42) * scale;
            let dx = round((0.16 + rand(h.wrapping_add(2)) * 1.31) * scale);
            let yy = round(y + rand(h.wrapping_add(3)) * 0.53 * scale);
            let x = round(xx);
            let c = if j % 4 == 0 {
                WAVE + 1
            } else if j % 4 == 1 {
                WAVE + 2
            } else {
                SEA + ((yy - hy).max(0) as f32 * 30. / (HEIGHT - hy) as f32 + 3.).min(31.) as u8
            };
            g.span(x - dx, x + dx, yy, c);
            if j == 0 {
                g.span(x + dx / 2, x + dx + dx / 3, yy + 2, WAVE + 3);
            }
        }
    }
}
