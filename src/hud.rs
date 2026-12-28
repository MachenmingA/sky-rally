use crate::{color::*, draw::*, flight::*, math::*, typeface::*};
pub const FULLSCREEN: u32 = 8192;
const SLOPE: f32 = 0.215;

pub fn action_at(f: &Flight, x: i32, y: i32) -> u32 {
    if !(0..WIDTH).contains(&x) || !(0..HEIGHT).contains(&y) {
        return 0;
    }
    let inside = |a, b, w, h| x >= a && x < a + w && y >= b && y < b + h;
    if !f.classic {
        return crate::battle_ui::action_at(f, x, y);
    }
    if f.mode == MENU && inside(294, 240, 186, 30) {
        return crate::arsenal::SWAP;
    }
    match f.mode {
        MENU => {
            if inside(17, 148, 82, 44) {
                LEFT
            } else if inside(99, 148, 82, 44) {
                RIGHT
            } else if inside(14, 192, 168, 42) {
                START
            } else if inside(116, 241, 71, 29) {
                HELP
            } else if inside(188, 241, 89, 29) {
                FULLSCREEN
            } else {
                0
            }
        }
        PLAY => {
            if inside(445, 3, 32, 28) {
                PAUSE
            } else {
                0
            }
        }
        PAUSED => {
            if inside(134, 117, 212, 32) {
                PAUSE
            } else if inside(134, 152, 102, 27) {
                RETRY
            } else if inside(242, 152, 104, 27) {
                HOME
            } else if inside(166, 182, 148, 23) {
                HELP
            } else {
                0
            }
        }
        GUIDE => {
            if inside(122, 207, 236, 33) {
                BACK
            } else {
                0
            }
        }
        CLEAR | LOST => {
            if inside(123, 175, 111, 33) {
                RETRY
            } else if inside(241, 175, 115, 33) {
                if f.mode == CLEAR {
                    NEXT
                } else {
                    HOME
                }
            } else if inside(167, 211, 148, 21) {
                HOME
            } else {
                0
            }
        }
        _ => 0,
    }
}
pub(crate) fn hover(f: &Flight, k: u32) -> bool {
    f.mouse_over == k.trailing_zeros() as u8 + 1
}
pub fn cursor(f: &mut Flight, x: i32, y: i32) {
    let key = action_at(f, x, y);
    if !f.classic && f.mode == crate::arsenal::CHOICE {
        if let Some(i) = crate::arsenal::CARDS
            .iter()
            .position(|&action| action == key)
        {
            f.combat.build.cursor = i;
        }
    }
    f.mouse_over = if key == 0 {
        0
    } else {
        key.trailing_zeros() as u8 + 1
    };
}
pub(crate) fn arrow(g: &mut Canvas, x: i32, y: i32, s: i32, c: Ink) {
    for dy in -5i32..=5 {
        let xx = x + (2 - dy.abs()) * s;
        g.span(xx - 1, xx + 2, y + dy, c);
    }
}
pub(crate) fn key(g: &mut Canvas, x: i32, y: i32, s: &str, c: Ink) {
    let w = length(s) + 6;
    g.rect(x, y, w, 12, c);
    g.text(x + 3, y, s, INK);
}
fn heart(g: &mut Canvas, x: i32, y: i32, full: bool) {
    let c = if full { RED } else { TEAL };
    for (j, row) in [
        0b0110110u8,
        0b1111111,
        0b1111111,
        0b0111110,
        0b0011100,
        0b0001000,
    ]
    .iter()
    .enumerate()
    {
        for i in 0..7 {
            if row & (64 >> i) != 0 {
                g.rect(x + i * 2, y + j as i32 * 2, 2, 2, c);
            }
        }
    }
    if full {
        g.rect(x + 2, y + 2, 3, 2, PAPER);
        g.rect(x + 6, y + 10, 2, 2, SCARLET + 3)
    }
}
fn star(g: &mut Canvas, x: i32, y: i32, r: f32, c: Ink) {
    let a = p(x as f32, y as f32);
    for i in 0..5 {
        let u = TAU * i as f32 / 5. - PI * 0.5;
        let next = u + TAU / 5.;
        let b = a.offset(cos(u) * r, sin(u) * r);
        let d = a.offset(cos(next) * r, sin(next) * r);
        let mid = u + PI / 5.;
        g.quad(
            a,
            b,
            a.offset(cos(mid) * r * 0.45, sin(mid) * r * 0.45),
            d,
            c,
        );
    }
}
pub(crate) fn button(
    g: &mut Canvas,
    f: &Flight,
    k: u32,
    x: i32,
    y: i32,
    w: i32,
    label: &str,
    primary: bool,
) {
    let active = primary || hover(f, k);
    let c = if active {
        if primary && hover(f, k) {
            PAPER
        } else {
            GOLD
        }
    } else {
        TEAL
    };
    g.panel(x - 1, y + 3, w, 25, SLOPE, INK);
    g.panel(x, y, w, 25, SLOPE, c);
    g.span(x + 5, x + w + 5, y, if active { WHITE } else { DIM });
    g.centered(
        x + w / 2 + 2,
        y + 7,
        label,
        if active { INK } else { WHITE },
    );
}
pub(crate) fn darken(g: &mut Canvas) {
    let mut map = [0; 256];
    for (v, c) in map.iter_mut().zip(g.bmp.pal.iter()) {
        let luma = ((c >> 16 & 255) * 6 + (c >> 8 & 255) * 11 + (c & 255) * 3) / 20;
        *v = SHADE + (luma >> 5) as u8;
    }
    for pix in &mut g.px {
        *pix = map[*pix as usize]
    }
}
fn menu(g: &mut Canvas, f: &Flight) {
    if g.top <= 110 {
        g.logo(12, 25);
        // Flying stripes and a narrow nameplate.
        g.panel(34, 95, 122, 14, SLOPE, INK);
        for j in 0..3 {
            g.panel(
                14 + j * 6,
                95,
                4,
                14,
                SLOPE,
                [SCARLET + 5, ORANGE, GOLD][j as usize],
            );
        }
        g.spaced(49, 99, "SKY RALLY", 6, WHITE);
        g.panel(159, 95, 11, 14, SLOPE, GOLD);
        g.panel(173, 95, 4, 14, SLOPE, WHITE);
    }
    if g.top + ROWS as i32 <= 151 {
        return;
    }

    let i = f.course;
    g.panel(19, 153, 153, 34, SLOPE, INK);
    g.panel(22, 155, 147, 28, SLOPE, NAVY);
    g.panel(44, 155, 33, 28, SLOPE, TEAL);
    let wave = round(sin(f.time * 3.1));
    arrow(
        g,
        36 - wave,
        169,
        -1,
        if hover(f, LEFT) { GOLD } else { WHITE },
    );
    arrow(
        g,
        158 + wave,
        169,
        1,
        if hover(f, RIGHT) { GOLD } else { WHITE },
    );
    g.number(52, 162, (i + 1) as u32, 2, 2, GOLD);
    g.text(87, 163, TRACKS[i].name, WHITE);
    for n in 0..COURSE_COUNT {
        g.panel(
            25 + n as i32 * 37,
            184,
            34,
            3,
            SLOPE,
            if n == i { AQUA } else { TEAL },
        );
    }

    let col = if hover(f, START) { PAPER } else { GOLD };
    g.panel(14, 198, 155, 35, SLOPE, INK);
    g.panel(15, 196, 155, 33, SLOPE, ORANGE);
    g.panel(16, 194, 155, 32, SLOPE, col);
    g.span(23, 178, 194, WHITE);
    for j in -6i32..=6 {
        g.span(32, 44 - j.abs() * 2, 210 + j, INK);
    }
    key(g, 56, 204, "SPACE", NAVY);
    g.text(59, 204, "SPACE", WHITE);
    g.text(97, 204, "空格起飞", INK);
    let r = f.best[f.course];
    if r.score > 0 {
        g.panel(334, 213, 153, 22, SLOPE, INK);
        g.text(347, 218, "本次最高", DIM);
        g.number(408, 220, r.score, 6, 1, GOLD);
        for n in 0..r.badge {
            star(g, 455 - n as i32 * 15, 204, 7.5, GOLD);
        }
    }
    g.panel(-8, 243, 270, 27, SLOPE, INK);
    g.panel(263, 243, 4, 27, SLOPE, GOLD);
    key(g, 16, 250, "< >", PAPER);
    g.text(47, 250, "切换航线", WHITE);
    key(g, 117, 250, "H", if hover(f, HELP) { GOLD } else { PAPER });
    g.text(134, 250, "玩法", WHITE);
    key(
        g,
        186,
        250,
        "F11",
        if hover(f, FULLSCREEN) { GOLD } else { PAPER },
    );
    g.text(215, 250, "全屏", WHITE);
}
fn gauge(g: &mut Canvas, f: &Flight) {
    if g.top > 66 && g.top + ROWS as i32 <= 243 {
        return;
    }
    if g.top <= 52 {
        g.panel(-6, 8, 147, 22, SLOPE, INK);
        for j in 0..3 {
            heart(g, 9 + j * 18, 13, f.shield > j as u32)
        }
        g.disc(76, 18, 6, GOLD);
        g.disc(76, 18, 4, INK);
        g.dot(80, 15, WHITE);
        if f.course != ENDLESS {
            g.number(89, 15, f.done, 2, 1, WHITE);
            g.text(106, 13, "/", DIM);
            g.number(116, 15, f.track().len, 2, 1, DIM);
        } else {
            g.number(89, 15, f.hits, 4, 1, WHITE)
        }
        // Flight progress is distinct from the boost gauge.
        if f.course != ENDLESS {
            let q = f.done as f32 + (1. - f.distance / f.track().step).clamp(0., 1.);
            let x = round(144. * q / f.track().len as f32);
            g.span(0, x, 30, GOLD);
            g.span(0, x, 31, GOLD);
        }
        if f.streak >= 2 {
            g.panel(-6, 34, 64, 17, SLOPE, NAVY);
            g.text(9, 37, "连击", PAPER);
            g.text(37, 37, "X", GOLD);
            g.number(45, 39, f.streak, 1, 1, GOLD);
        }

        g.panel(346, 8, 98, 22, SLOPE, INK);
        g.number(362, 12, f.score, 6, 2, WHITE);
        g.panel(
            447,
            8,
            35,
            22,
            SLOPE,
            if hover(f, PAUSE) { TEAL } else { INK },
        );
        for i in [459, 465] {
            g.rect(i, 14, 3, 10, WHITE)
        }
    }
    if g.top + ROWS as i32 > 242 {
        g.panel(-5, 243, 115, 21, SLOPE, INK);
        let color = if f.turbo > 0.3 { GOLD } else { MINT };
        for j in 0..2 {
            arrow(g, 10 + j * 6, 253, 1, color)
        }
        for j in 0..12 {
            let x = 26 + 6 * j;
            g.panel(
                x,
                249,
                4,
                9,
                SLOPE,
                if f.fuel * 12. >= j as f32 + 0.5 {
                    color
                } else {
                    TEAL
                },
            );
        }
        if f.time < 5.5 && f.mode == PLAY {
            g.panel(120, 243, 233, 21, SLOPE, INK);
            if f.time < 3.15 {
                g.text(132, 248, "方向键 / WASD", WHITE);
                g.text(227, 248, "光环变绿即可通过", MINT);
            } else {
                g.text(135, 248, "按住空格加速", PAPER);
                g.text(233, 248, "连续穿环恢复耐久", MINT);
            }
        } else if f.turbo > 0.4 {
            g.panel(116, 243, 59, 21, SLOPE, NAVY);
            g.spaced(125, 250, "BOOST", 3, GOLD);
        }
    }
    if f.fx > 0.07 && f.mode == PLAY && g.top <= 64 {
        let label = match f.last {
            PERFECT => "完美",
            REPAIR => "耐久恢复",
            MISS => "漏环",
            _ => "穿过",
        };
        let x = if f.last == MISS {
            240
        } else {
            if f.last == REPAIR {
                209
            } else {
                214
            }
        };
        let y = 36 - round((1. - f.fx) * 11.);
        let c = match f.last {
            MISS => RED,
            PERFECT => GOLD,
            _ => MINT,
        };
        let w = if f.last == MISS {
            76
        } else if f.last == REPAIR {
            176
        } else {
            132
        };
        g.panel(CX - w / 2 - 3, y - 3, w, 29, SLOPE, NAVY);
        g.big(x, y, label, c);
        if f.last != MISS {
            let b = if f.last == REPAIR { 265 } else { 250 };
            g.letter(b, y + 7, b'+', 2, INK);
            g.letter(b, y + 5, b'+', 2, WHITE);
            g.number(b + 13, y + 7, f.reward, 3, 2, INK);
            g.number(b + 13, y + 5, f.reward, 3, 2, WHITE);
        }
    }
}
pub(crate) fn overlay(g: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    g.rect(x - 3, y + 4, w + 6, h + 2, 0);
    g.rect(x - 2, y - 2, w + 4, h + 4, TEAL);
    g.rect(x, y, w, h, INK);
    g.rect(x, y, w, 3, GOLD);
    g.rect(x, y + h - 1, w, 1, TEAL);
    for i in 0..3 {
        g.panel(x + w - 36 + i * 8, y + 9, 5, 9, SLOPE, TEAL);
    }
}
fn guide(g: &mut Canvas) {
    overlay(g, 71, 24, 338, 222);
    g.big(240, 39, "飞行手册", PAPER);
    for (j, (a, b)) in [
        ("WASD / 方向键", "控制飞机的左右和升降"),
        ("鼠标左键", "按住让准星跟随指针"),
        ("空格", "按住加速   穿环补充能量"),
        ("白色准星", "对准金环   变绿即可通过"),
        ("连续穿环", "漏环扣一颗心   连过五环恢复一颗"),
        ("P / R", "暂停或继续   重新起飞"),
    ]
    .iter()
    .enumerate()
    {
        let y = 78 + 21 * j as i32;
        g.text(86, y, a, if j == 3 { MINT } else { GOLD });
        g.text(181, y, b, WHITE);
    }
    g.centered(240, 215, "ESC   返回", MINT);
}
fn paused(g: &mut Canvas, f: &Flight) {
    overlay(g, 115, 59, 250, 152);
    g.spaced(206, 71, "PAUSED", 7, AQUA);
    g.big(240, 85, "暂停飞行", PAPER);
    button(g, f, PAUSE, 136, 119, 204, "P   继续飞行", true);
    button(g, f, RETRY, 136, 153, 95, "R   重来", false);
    button(g, f, HOME, 245, 153, 95, "ESC  菜单", false);
    g.centered(
        240,
        187,
        "H   飞行手册",
        if hover(f, HELP) { GOLD } else { DIM },
    );
}
fn result(g: &mut Canvas, f: &Flight) {
    let won = f.mode == CLEAR;
    overlay(g, 103, 38, 274, 197);
    g.big(
        240,
        52,
        if won { "航线通关" } else { "飞行结束" },
        if won { GOLD } else { PAPER },
    );
    if won {
        for j in 0..3 {
            star(
                g,
                213 + 27 * j,
                91 - (j % 2) * 3,
                11.,
                if (j as u32) < f.award() { GOLD } else { TEAL },
            );
        }
    } else {
        g.centered(240, 84, f.track().name, AQUA);
    }
    g.rect(122, 105, 236, 1, TEAL);
    g.text(128, 116, "得分", DIM);
    g.number(127, 133, f.score, 6, 2, GOLD);
    g.text(220, 116, "穿环", DIM);
    g.number(220, 133, f.hits, 2, 2, WHITE);
    g.text(269, 116, "完美", DIM);
    g.number(269, 133, f.stars, 2, 2, MINT);
    g.text(317, 116, "连击", DIM);
    g.number(318, 133, f.best_streak, 2, 2, WHITE);
    if f.new_record {
        g.centered(240, 155, "本次新纪录", GOLD);
    }
    button(g, f, RETRY, 125, 178, 104, "R  再来一局", !won);
    if won {
        button(g, f, NEXT, 243, 178, 108, "下一航线  >", true)
    } else {
        button(g, f, HOME, 243, 178, 108, "ESC  菜单", false)
    }
    g.centered(240, 214, "ESC  返回菜单", DIM);
}
pub fn draw(g: &mut Canvas, f: &Flight) {
    if !f.classic {
        crate::battle_ui::draw(g, f);
        return;
    }
    match f.mode {
        MENU => {
            menu(g, f);
            g.panel(346, 243, 140, 27, SLOPE, INK);
            key(g, 359, 250, "TAB", GOLD);
            g.text(393, 250, "切换空战", WHITE);
        }
        PLAY => gauge(g, f),
        _ => {
            darken(g);
            match f.mode {
                PAUSED => paused(g, f),
                GUIDE => guide(g),
                _ => result(g, f),
            }
        }
    }
}
