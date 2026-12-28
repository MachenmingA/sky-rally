use crate::{arsenal::*, battle::*, coast::*, color::*, draw::*, flight::*, hud::*, math::*};
pub fn action_at(f: &Flight, x: i32, y: i32) -> u32 {
    let inside = |a, b, w, h| x >= a && x < a + w && y >= b && y < b + h;
    let b = &f.combat;
    match f.mode {
        MENU => {
            for i in 0..3 {
                if inside(18 + i * 54, 126, 54, 44) {
                    return CARDS[i as usize];
                }
            }
            if inside(15, 187, 173, 43) {
                START
            } else if inside(0, 238, 91, 32) {
                LEVEL
            } else if inside(91, 238, 88, 32) {
                BOT
            } else if inside(179, 238, 64, 32) {
                HELP
            } else if inside(243, 238, 97, 32) {
                SWAP
            } else if inside(340, 238, 66, 32) {
                SOUND
            } else if inside(406, 238, 74, 32) {
                FULLSCREEN
            } else {
                0
            }
        }
        CHOICE => {
            for i in 0..3 {
                if inside(18 + i * 151, 49, 141, 165) {
                    return CARDS[i as usize];
                }
            }
            if inside(285, 222, 156, 31) && b.build.rerolls > 0 {
                ROLL
            } else if inside(32, 222, 117, 32) {
                BOT
            } else {
                0
            }
        }
        PLAY => {
            if inside(444, 0, 36, 33) {
                PAUSE
            } else if inside(0, 236, 115, 34) {
                BOOST
            } else if inside(391, 237, 89, 33) {
                BOT
            } else {
                0
            }
        }
        PAUSED => {
            if inside(85, 171, 154, 34) {
                PAUSE
            } else if inside(245, 171, 151, 34) {
                RETRY
            } else if inside(73, 212, 94, 26) {
                HOME
            } else if inside(174, 212, 67, 26) {
                HELP
            } else if inside(242, 212, 97, 26) {
                BOT
            } else if inside(341, 212, 68, 26) {
                SOUND
            } else {
                0
            }
        }
        CLEAR | LOST => {
            if inside(83, 176, 153, 37) {
                RETRY
            } else if inside(240, 176, 159, 37) {
                if f.mode == CLEAR {
                    NEXT
                } else {
                    HOME
                }
            } else if inside(152, 216, 170, 30) {
                HOME
            } else {
                0
            }
        }
        GUIDE => {
            if inside(145, 213, 190, 35) {
                BACK
            } else {
                0
            }
        }
        _ => 0,
    }
}
fn hex(g: &mut Canvas, x: i32, y: i32, r: i32, c: Ink) {
    let n = (r * 86) / 100;
    for j in (-r).max(g.top - y)..=r.min(g.top + ROWS as i32 - 1 - y) {
        let w = if j.abs() * 2 <= r {
            n
        } else {
            (r - j.abs()) * 173 / 100
        };
        g.span(x - w, x + w + 1, y + j, c);
    }
}
fn shape(g: &mut Canvas, x: i32, y: i32, s: i32, rows: &[u16], ink: Ink, hi: Ink) {
    if g.top > y + 7 * s || g.top + ROWS as i32 <= y - 7 * s {
        return;
    }
    for (i, row) in rows.iter().enumerate() {
        for j in 0..13 {
            if row & (1 << (12 - j)) != 0 {
                let c = if i <= 3 && j > 5 { hi } else { ink };
                g.rect(
                    x + (j - 6) * s - s / 2,
                    y + (i as i32 - 6) * s - s / 2,
                    s,
                    s,
                    c,
                );
            }
        }
    }
}
pub fn icon(g: &mut Canvas, x: i32, y: i32, k: usize, s: i32, c: Ink) {
    let rows = match k {
        GUN => [
            0x008, 0x01c, 0x03c, 0x278, 0x670, 0xe60, 0xccc, 0x19c, 0x339, 0x732, 0x664, 0x4c0,
            0x080,
        ],
        ROCKET => [
            0x01f, 0x03f, 0x079, 0x0f9, 0x1fe, 0x7fe, 0xffc, 0x1f8, 0x378, 0x638, 0xcd0, 0x980,
            0x1000,
        ],
        ARC => [
            0x01c, 0x038, 0x078, 0x0f0, 0x1e0, 0x3fe, 0x7fc, 0x038, 0x070, 0x0e0, 0x0c0, 0x180,
            0x100,
        ],
        BLADE => [
            0x1e0, 0x3f8, 0x31e, 0x407, 0xc03, 0xc41, 0xeee, 0x1046, 0x1806, 0x1c04, 0xf18, 0x3f0,
            0x1e0,
        ],
        WING => [
            0x040, 0x0e0, 0x0e0, 0x0e0, 0x1f0, 0x3f8, 0xffe, 0x1fff, 0xce6, 0x040, 0x0e0, 0x1f0,
            0x110,
        ],
        ICE => [
            0x040, 0x248, 0x150, 0x444, 0xe4e, 0x3f8, 0x0e0, 0x3f8, 0xe4e, 0x444, 0x150, 0x248,
            0x040,
        ],
        RAPID => [
            0x004, 0x00c, 0x19c, 0x39c, 0x73c, 0xe78, 0xcf0, 0x9e0, 0x3c0, 0x780, 0xf00, 0x600,
            0x400,
        ],
        POWER => [
            0x040, 0x0e0, 0x1f0, 0x3f8, 0x77c, 0xe4e, 0x040, 0x0e0, 0x1f0, 0x3f8, 0x71c, 0x608,
            0x000,
        ],
        MAGNET => [
            0x70e, 0x70e, 0x000, 0x70e, 0x70e, 0x70e, 0x70e, 0x70e, 0x71e, 0x3fc, 0x1f8, 0x0f0,
            0x000,
        ],
        ARMOR => [
            0x040, 0x1f0, 0x7fc, 0xf4e, 0xf4e, 0x74e, 0x74e, 0x74c, 0x358, 0x370, 0x1e0, 0x0c0,
            0x040,
        ],
        BLOOM => [
            0x040, 0x444, 0x6cc, 0x378, 0x1f0, 0xffe, 0x7fc, 0x1f0, 0x378, 0x6cc, 0x444, 0x040,
            0x000,
        ],
        DASH => [
            0x000, 0x021, 0x067, 0x0ce, 0x19c, 0x338, 0x670, 0xcf0, 0x9e0, 0x3c0, 0x180, 0x000,
            0x000,
        ],
        ECHO => [
            0x000, 0x220, 0x330, 0x198, 0x0cc, 0x066, 0x033, 0x066, 0x0cc, 0x198, 0x330, 0x220,
            0x000,
        ],
        STORM => [
            0x000, 0x1e0, 0x3f8, 0x7fc, 0xffe, 0xffe, 0x000, 0x1c0, 0x380, 0x7f0, 0x0e0, 0x180,
            0x100,
        ],
        REACTOR => [
            0x040, 0x0e0, 0x150, 0x248, 0x444, 0x8e2, 0x11f1, 0x8e2, 0x444, 0x248, 0x150, 0x0e0,
            0x040,
        ],
        CLONE => [
            0x000, 0x208, 0x71c, 0x71c, 0x1fff, 0x71c, 0x208, 0x040, 0x0e0, 0x0e0, 0x3f8, 0x0e0,
            0x040,
        ],
        SLOW => [
            0x7fc, 0x7fc, 0x204, 0x30c, 0x198, 0x0f0, 0x060, 0x0f0, 0x198, 0x30c, 0x204, 0x7fc,
            0x7fc,
        ],
        PHOENIX => [
            0x1001, 0x1803, 0x1c07, 0x1e0f, 0x0f5e, 0x7fc, 0x3f8, 0x1f0, 0x0e0, 0x0e0, 0x1f0,
            0x040, 0x000,
        ],
        PATCH => [
            0, 0x0e0, 0x0e0, 0x0e0, 0x0e0, 0xffe, 0xffe, 0xffe, 0x0e0, 0x0e0, 0x0e0, 0x0e0, 0,
        ],
        _ => [
            0x040, 0x0e0, 0x0e0, 0x1f0, 0x1fff, 0xffe, 0x7fc, 0x3f8, 0x3f8, 0x77c, 0x63c, 0x408, 0,
        ],
    };
    shape(g, x, y, s, &rows, c, WHITE);
}
pub fn tab(g: &mut Canvas, x: i32, y: i32, code: &str, s: &str, col: Ink) {
    key(g, x, y, code, col);
    g.text(x + code.len() as i32 * 6 + 10, y, s, WHITE);
}
fn menu(g: &mut Canvas, f: &Flight) {
    let b = &f.combat;
    if g.top < 110 {
        g.logo(12, 17);
        g.panel(18, 87, 147, 16, 0.25, INK);
        g.panel(15, 87, 4, 16, 0.25, GOLD);
        g.spaced(27, 91, "SKY RALLY", 3, WHITE);
        g.text(109, 89, "风暴空战", GOLD);
    }
    if g.top + ROWS as i32 <= 109 {
        return;
    }
    g.panel(17, 111, 112, 14, 0.22, NAVY);
    g.text(25, 112, "选择初始武器", PAPER);
    for i in 0..3 {
        let x = 19 + i as i32 * 54;
        let active = b.loadout == i;
        let c = if active {
            hue(i)
        } else if hover(f, CARDS[i]) {
            WHITE
        } else {
            TEAL
        };
        g.panel(x - 1, 129, 49, 38, 0.16, INK);
        g.panel(x, 127, 49, 37, 0.16, c);
        g.panel(x + 2, 129, 45, 33, 0.16, if active { NAVY } else { INK });
        g.number(
            x + 7,
            132,
            i as u32 + 1,
            1,
            1,
            if active { WHITE } else { DIM },
        );
        icon(g, x + 29, 145, i, 2, if active { c } else { DIM });
        if active {
            g.rect(x + 2, 161, 45, 3, c)
        }
    }
    g.panel(15, 168, 165, 18, 0.18, INK);
    g.text(23, 171, NAMES[b.loadout], hue(b.loadout));
    g.text(79, 171, SIGNS[b.loadout], WHITE);
    g.panel(13, 195, 166, 34, 0.22, INK);
    g.panel(14, 193, 166, 32, 0.22, ORANGE);
    g.panel(
        15,
        190,
        166,
        32,
        0.22,
        if hover(f, START) { PAPER } else { GOLD },
    );
    for j in -6i32..=6 {
        g.span(32, 44 - j.abs() * 2, 206 + j, INK);
    }
    key(g, 52, 200, "SPACE", INK);
    g.text(55, 200, "SPACE", WHITE);
    g.text(102, 200, "开始割草", INK);
    let best = b.best[b.hard as usize];
    if best > 0 {
        g.panel(335, 211, 154, 20, 0.23, INK);
        g.text(346, 215, "最高分", DIM);
        g.number(397, 217, best, 7, 1, GOLD);
    }
    g.rect(0, 240, WIDTH, 30, INK);
    g.rect(0, 240, WIDTH, 1, TEAL);
    tab(
        g,
        8,
        249,
        "V",
        if b.hard {
            "挑战模式"
        } else {
            "解压模式"
        },
        if b.hard { RED } else { MINT },
    );
    tab(
        g,
        91,
        249,
        "T",
        if b.auto {
            "自动进化"
        } else {
            "手选进化"
        },
        if b.auto { MINT } else { GOLD },
    );
    tab(g, 188, 249, "H", "玩法", PAPER);
    tab(g, 253, 249, "TAB", "穿环模式", PAPER);
    tab(
        g,
        345,
        249,
        "M",
        if f.sound { "音效开" } else { "音效关" },
        if f.sound { MINT } else { DIM },
    );
    tab(g, 412, 249, "F11", "全屏", PAPER);
}
fn bar(g: &mut Canvas, x: i32, y: i32, w: i32, h: i32, frac: f32, col: Ink) {
    let size = round(w as f32 * frac.clamp(0., 1.));
    g.rect(x, y, w, h, TEAL);
    if size > 0 {
        g.rect(x, y, size, h, col);
        if h > 3 {
            g.span(x, x + size, y, WHITE)
        }
    }
}
fn top(g: &mut Canvas, f: &Flight) {
    let b = &f.combat;
    g.panel(-6, 5, 126, 24, 0.17, INK);
    let count = b.max_hp as i32;
    let w = 100 / count;
    for n in 0..count {
        let c = if n < b.hp as i32 {
            if b.flash > 0 {
                GOLD
            } else {
                RED
            }
        } else {
            TEAL
        };
        g.panel(9 + n * w, 10, w - 1, 6, 0.20, c);
    }
    g.text(10, 17, "LV", MINT);
    g.number(24, 19, b.build.level as u32, 2, 1, WHITE);
    let xp_left = 28 + 6 * ((b.build.level.max(10).ilog10() + 1) as i32);
    bar(
        g,
        xp_left,
        20,
        106 - xp_left,
        4,
        b.xp as f32 / b.build.need() as f32,
        CYAN,
    );
    g.panel(345, 5, 93, 24, 0.19, INK);
    if b.score < 10_000_000 {
        g.number(355, 10, b.score, 7, 2, WHITE);
    } else {
        g.number(363, 13, b.score, 8, 1, WHITE);
    }
    g.panel(
        442,
        5,
        40,
        24,
        0.19,
        if hover(f, PAUSE) { TEAL } else { INK },
    );
    for x in [456, 463] {
        g.rect(x, 11, 3, 11, WHITE);
    }
    if b.boss() {
        let q = &b.enemies[b.boss_slot as usize];
        g.panel(134, 5, 194, 27, 0.17, INK);
        g.spaced(146, 11, "BOSS", 2, PINK);
        g.centered(247, 8, BOSSES[b.phase()], WHITE);
        bar(
            g,
            145,
            22,
            174,
            5,
            q.hp as f32 / b.boss_hp.max(1) as f32,
            CORAL,
        );
        let start = round(174. * q.hp as f32 / b.boss_hp as f32);
        let end = round(174. * b.boss_trail as f32 / b.boss_hp as f32);
        g.rect(145 + start, 22, end - start, 5, GOLD);
        if end > start {
            g.rect(145 + start, 22, 1, 5, WHITE);
        }
    } else {
        g.panel(150, 5, 162, 22, 0.17, INK);
        for n in 0..3 {
            let x = 164 + n * 9;
            hex(
                g,
                x,
                16,
                4,
                if n < (b.bosses.min(3)) as i32 {
                    MINT
                } else if n == b.phase() as i32 {
                    GOLD
                } else {
                    TEAL
                },
            );
        }
        g.text(196, 10, ZONES[b.phase()], PAPER);
        g.number(
            269,
            12,
            (ROUND_TIME.saturating_sub(b.wave) + 59) / 60,
            2,
            1,
            GOLD,
        );
        g.text(285, 10, "S", DIM);
        bar(g, 153, 26, 155, 2, b.wave as f32 / ROUND_TIME as f32, GOLD);
    }
    if b.combo > 4 {
        g.panel(-6, 33, 79, 17, 0.21, NAVY);
        g.text(7, 36, "连击", DIM);
        g.text(35, 36, "X", GOLD);
        g.number(43, 38, b.combo as u32, 1, 1, GOLD);
        g.span(0, round(75. * b.chain as f32 / 151.), 50, GOLD)
    }
    g.panel(384, 33, 102, 17, 0.2, NAVY);
    let wide = b.kills >= 1_000_000;
    if !wide {
        g.text(394, 36, "击落", DIM);
    }
    g.number(if wide { 401 } else { 428 }, 38, b.kills, 4, 1, WHITE);
    if b.frenzy > 0 {
        let x = if b.frenzy > 160 {
            395 + (b.frenzy - 160) as i32 * 2
        } else {
            395
        };
        g.panel(x - 3, 54, 96, 19, 0.19, ORANGE);
        g.text(x + 7, 58, "火力全开", INK);
        g.span(
            x - 3,
            x - 3 + round(87. * b.frenzy as f32 / 168.),
            72,
            WHITE,
        );
    } else if b.ticker > 0 {
        let left = if b.ticker > 39 {
            386 + (b.ticker - 39) as i32 * 4
        } else {
            386
        };
        g.panel(left, 54, 100, 19, 0.2, GOLD);
        g.text(left + 8, 58, "连爆", INK);
        g.text(left + 40, 58, "X", INK);
        g.number(left + 51, 57, b.volley_count as u32, 2, 2, INK);
    }
    if b.frenzy == 0 {
        bar(g, 390, 49, 90, 2, b.heat as f32 / 80., ORANGE);
    }
}
fn bottom(g: &mut Canvas, f: &Flight) {
    let b = &f.combat;
    g.panel(-8, 240, 118, 25, 0.2, INK);
    let full = b.energy >= 100;
    let c = if full { GOLD } else { CYAN };
    g.text(
        9,
        243,
        if full {
            "空格  全屏脉冲"
        } else {
            "脉冲充能"
        },
        c,
    );
    if !full {
        g.number(74, 245, b.energy as u32, 2, 1, PAPER);
    }
    bar(g, 9, 257, 90, 4, b.energy as f32 / 100., c);
    g.panel(388, 241, 98, 24, 0.2, INK);
    tab(
        g,
        396,
        247,
        "T",
        if b.auto {
            "自动进化"
        } else {
            "手选进化"
        },
        if b.auto { MINT } else { GOLD },
    );
    if b.ticks < 150 {
        g.panel(121, 241, 252, 24, 0.17, INK);
        g.centered(246, 247, "WASD / 拖动飞行    自动瞄准开火", PAPER);
    } else {
        let mut n = 0;
        for i in 0..6 {
            let rank = b.build.rank[i];
            if rank == 0 {
                continue;
            }
            let x = 156 + n * 29;
            hex(g, x, 251, 15, if rank == 3 { GOLD } else { TEAL });
            hex(g, x, 251, 13, INK);
            icon(g, x, 250, i, 1, hue(i));
            for j in 0..rank as i32 {
                g.rect(x - 2 * rank as i32 + 4 * j, 259, 3, 2, hue(i));
            }
            n += 1;
        }
    }
}
fn gauge(g: &mut Canvas, f: &Flight) {
    let b = &f.combat;
    if g.top < 78 {
        top(g, f);
    }
    if g.top + ROWS as i32 >= 235 {
        bottom(g, f);
    }
    if g.top <= 66 {
        if b.boss() && !b.hard && b.wave >= ROUND_TIME + 420 {
            g.panel(169, 36, 140, 22, 0.2, INK);
            g.centered(240, 41, "支援轰炸抵达", GOLD);
        } else if b.finish > 0 || b.fog > 0 {
            g.panel(151, 37, 174, 23, 0.23, INK);
            g.centered(
                240,
                43,
                if b.finish > 0 {
                    "终极首领已击破"
                } else {
                    "首领击破   进入新海域"
                },
                GOLD,
            );
        } else if b.boss_soon {
            g.panel(169, 36, 140, 22, 0.2, INK);
            g.centered(240, 41, "首领即将抵达", PINK);
        } else if b.sync_time > 0 {
            let i = b.sync as usize;
            g.panel(162, 35, 150, 23, 0.20, INK);
            g.text(175, 40, "联动", WHITE);
            g.centered(259, 40, LINKS[i], LINK_COLORS[i]);
            icon(g, 214, 46, i * 2 + 1, 1, LINK_COLORS[i]);
        } else if b.note_time > 0 {
            let id = b.item as usize;
            g.panel(163, 35, 151, 21, 0.21, INK);
            if b.note == K_REVIVE {
                g.centered(240, 40, "满血复飞   进化保留", MINT);
            } else {
                let advanced = b.note == K_AWAKEN;
                g.text(
                    175,
                    40,
                    if advanced { "觉醒" } else { "强化" },
                    if advanced { GOLD } else { DIM },
                );
                g.centered(260, 40, label(id, if advanced { 3 } else { 1 }), hue(id));
            }
        }
    }
}
fn card(g: &mut Canvas, b: &Battle, idx: usize, focus: bool) {
    let id = b.build.cards[idx] as usize;
    let step = b.build.next_rank(id);
    let awaken = id < 6 && step == 3;
    let link = b.build.catalyst(id);
    let rare = b.build.rare && id < LIMIT;
    let x = 18 + 151 * idx as i32;
    let y = if focus { 49 } else { 54 };
    if y >= g.top + ROWS as i32 || y + 166 < g.top {
        return;
    }
    let c = if awaken {
        GOLD
    } else if rare {
        VIOLET
    } else {
        hue(id)
    };
    let edge = if focus { PAPER } else { c };
    let cx = x + 70;
    g.rect(x - 1, y + 4, 143, 160, 0);
    g.rect(x, y, 141, 160, edge);
    g.rect(x + 2, y + 2, 137, 156, if focus { NAVY } else { INK });
    g.rect(x + 3, y + 3, 135, 69, if rare { PURPLE + 1 } else { INK });
    g.rect(x + 7, y + 7, 18, 16, if focus { PAPER } else { c });
    g.number(x + 11, y + 8, idx as u32 + 1, 1, 2, INK);
    if link {
        g.text(x + 101, y + 9, "联动", GOLD);
    } else if rare {
        g.text(x + 101, y + 9, "稀有", VIOLET);
    } else if awaken {
        g.text(x + 101, y + 9, "觉醒", GOLD);
    } else if step == 1 {
        g.text(x + 101, y + 9, if id >= LIMIT { "补给" } else { "新装" }, c);
    } else {
        g.text(x + 101, y + 9, "升级", c);
    }
    for j in 0..10 {
        let p = rand(id as u32 * 398 + j * 29);
        let x = cx + round(signed(idx as u32 * 17 + j + 14) * 57.);
        let y = y + 29 + round(p * 39.);
        if j % 3 == 1 {
            g.spark(x, y, 1, if j == 1 { c } else { TEAL })
        } else {
            g.dot(x, y, DIM)
        }
    }
    hex(g, cx, y + 40, 28, c);
    hex(g, cx, y + 40, 26, INK);
    hex(g, cx, y + 40, 22, if rare { PURPLE + 2 } else { NAVY });
    icon(g, cx, y + 40, id, 2, c);
    if awaken {
        g.spark(cx - 18, y + 25, 4, WHITE);
        g.spark(cx + 16, y + 57, 3, GOLD);
    }
    let title = label(id, step);
    g.centered(cx, y + 79, title, if awaken { GOLD } else { PAPER });
    let dots = if id >= LIMIT { 1 } else { cap(id) } as i32;
    for j in 0..dots {
        let color = if j < step as i32 { c } else { TEAL };
        g.rect(cx - dots * 8 + j * 16 + 2, y + 96, 12, 3, color);
    }
    let (line1, line2) = effect(id, step);
    g.centered(cx, y + 106, line1, WHITE);
    g.centered(cx, y + 122, line2, WHITE);
    let footer = if id < 6 && step < 3 {
        ULT_NAMES[id]
    } else if id < 6 {
        "终极形态"
    } else if rare {
        "全局生效"
    } else if id >= LIMIT {
        "立即生效"
    } else {
        "被动强化"
    };
    g.rect(x + 3, y + 138, 135, 19, if focus { c } else { TEAL });
    if link {
        g.centered(cx, y + 142, LINKS[id / 2], if focus { INK } else { GOLD });
    } else if id < 6 && step < 3 {
        g.centered(cx - 40, y + 142, "最终", if focus { INK } else { DIM });
        g.centered(cx + 16, y + 142, footer, if focus { INK } else { WHITE });
    } else {
        g.centered(cx, y + 142, footer, if focus { INK } else { WHITE });
    }
    if focus {
        for (sx, sy) in [(x, y), (x + 140, y), (x, y + 159), (x + 140, y + 159)] {
            g.spark(sx, sy, 3, WHITE);
        }
    }
}
fn draft(g: &mut Canvas, f: &Flight) {
    let b = &f.combat;
    let color = if b.build.rare { VIOLET } else { GOLD };
    g.big(
        240,
        11,
        if b.build.rare {
            "稀有海克斯"
        } else {
            "选择进化"
        },
        color,
    );
    g.spaced(31, 17, "LEVEL", 2, DIM);
    g.number(77, 13, b.build.level as u32, 2, 2, WHITE);
    g.text(361, 15, "已暂停战斗", MINT);
    let focus = b.build.cursor;
    for i in 0..3 {
        card(g, b, i, i == focus);
    }
    g.panel(
        36,
        225,
        98,
        23,
        0.18,
        if hover(f, BOT) { TEAL } else { INK },
    );
    tab(g, 45, 231, "T", "自动进化", MINT);
    g.centered(218, 231, "1 / 2 / 3  选择", WHITE);
    let can = b.build.rerolls > 0;
    g.panel(
        300,
        225,
        141,
        23,
        0.18,
        if hover(f, ROLL) { TEAL } else { INK },
    );
    tab(g, 313, 231, "F", "换一批", if can { GOLD } else { DIM });
    g.text(382, 231, "剩余", DIM);
    g.number(
        416,
        233,
        b.build.rerolls as u32,
        1,
        1,
        if can { GOLD } else { DIM },
    );
}
fn build_row(g: &mut Canvas, b: &Battle, y: i32) {
    let count = b.build.count() as i32;
    let gap = if count <= 11 { 24 } else { 17 };
    let mut x = CX - (count - 1) * gap / 2;
    for (i, &lv) in b.build.rank.iter().enumerate() {
        if lv == 0 {
            continue;
        }
        let col = hue(i);
        hex(
            g,
            x,
            y,
            if count <= 11 { 12 } else { 9 },
            if lv == 3 { GOLD } else { TEAL },
        );
        hex(g, x, y, if count <= 11 { 11 } else { 8 }, INK);
        icon(g, x, y, i, 1, col);
        for j in 0..lv as i32 {
            g.rect(x - 2 * lv as i32 + j * 4, y + 12, 3, 2, col);
        }
        x += gap;
    }
}
fn stats(g: &mut Canvas, b: &Battle, y: i32) {
    for (j, (name, n, c)) in [
        ("击落", b.kills, GOLD),
        ("最高连击", b.high as u32, CYAN),
        ("等级", b.build.level as u32, MINT),
        ("首领", b.bosses, VIOLET),
    ]
    .iter()
    .enumerate()
    {
        let x = 105 + j as i32 * 75;
        g.text(x, y, name, DIM);
        if *n < 100000 {
            g.number(x, y + 17, *n, 2, 2, *c);
        } else {
            g.number(x, y + 20, *n, 6, 1, *c);
        }
    }
}
fn pause(g: &mut Canvas, f: &Flight) {
    let b = &f.combat;
    overlay(g, 53, 8, 374, 254);
    g.big(240, 18, "暂停飞行", PAPER);
    stats(g, b, 54);
    build_row(g, b, 104);
    g.centered(CX, 124, "两件武器都到二级可联动", DIM);
    for i in 0..3 {
        let x = 71 + i as i32 * 115;
        let tint = if b.build.linked(i) {
            LINK_COLORS[i]
        } else {
            DIM
        };
        g.rect(x, 140, 108, 28, if b.build.linked(i) { TEAL } else { NAVY });
        g.text(
            x + 19,
            141,
            SHORT[i * 2],
            if b.build.rank[i * 2] >= 2 {
                MINT
            } else {
                PAPER
            },
        );
        g.text(x + 50, 141, "+", tint);
        g.text(
            x + 62,
            141,
            SHORT[i * 2 + 1],
            if b.build.rank[i * 2 + 1] >= 2 {
                MINT
            } else {
                PAPER
            },
        );
        g.centered(x + 54, 155, LINKS[i], tint);
    }
    button(g, f, PAUSE, 85, 174, 144, "P   继续战斗", true);
    button(g, f, RETRY, 248, 174, 144, "R   重新起飞", false);
    tab(g, 82, 217, "ESC", "菜单", PAPER);
    tab(g, 174, 217, "H", "玩法", PAPER);
    tab(
        g,
        242,
        217,
        "T",
        if b.auto {
            "自动进化"
        } else {
            "手选进化"
        },
        GOLD,
    );
    tab(
        g,
        338,
        217,
        "M",
        if f.sound { "音效开" } else { "音效关" },
        MINT,
    );
    g.centered(
        CX,
        239,
        if b.hard {
            "挑战模式   耐久耗尽结束"
        } else {
            "解压模式   原地复飞保留进化"
        },
        if b.hard { PINK } else { MINT },
    );
}
fn debrief(g: &mut Canvas, f: &Flight) {
    let b = &f.combat;
    let won = f.mode == CLEAR;
    overlay(g, 66, 25, 348, 222);
    g.big(
        240,
        38,
        if won { "海域全清" } else { "挑战结束" },
        if won { GOLD } else { PAPER },
    );
    g.text(168, 70, "总分", PAPER);
    g.number(212, 69, b.score, 7, 2, GOLD);
    stats(g, b, 94);
    build_row(g, b, 150);
    button(g, f, RETRY, 87, 180, 145, "R   再来一局", !won);
    if won {
        button(g, f, NEXT, 245, 180, 145, "空格  无尽模式", true);
    } else {
        button(g, f, HOME, 245, 180, 145, "ESC   回菜单", false);
    }
    g.centered(
        CX,
        222,
        if won {
            "ESC  回菜单   无尽保留进化"
        } else {
            "空格  重试"
        },
        DIM,
    );
}
fn guide(g: &mut Canvas) {
    overlay(g, 51, 14, 378, 239);
    g.big(CX, 26, "空战手册", PAPER);
    for (i, (left, right)) in [
        ("WASD / 方向键", "自由飞行   自动瞄准和射击"),
        ("鼠标左键", "按住向指针飞   松开悬停"),
        ("空格 / 右键", "能量满时释放脉冲   清弹并吸取经验"),
        ("1 / 2 / 3", "选武器或强化   武器三级自动觉醒"),
        ("F / T", "换一批卡牌   切换手选或自动进化"),
        ("解压模式", "原地满血复飞   保留本局所有进化"),
        ("P / R / M", "暂停   重开   切换音效"),
        ("火力全开", "击落八十架   提速并强化弹幕"),
    ]
    .iter()
    .enumerate()
    {
        let y = 65 + i as i32 * 19;
        g.text(66, y, left, if i == 5 { MINT } else { GOLD });
        g.text(174, y, right, WHITE);
    }
    g.centered(CX, 225, "击破三位首领后可进入无尽    ESC 返回", MINT);
}
pub fn draw(g: &mut Canvas, f: &Flight) {
    match f.mode {
        MENU => menu(g, f),
        PLAY => gauge(g, f),
        _ => {
            darken(g);
            match f.mode {
                CHOICE => draft(g, f),
                PAUSED => pause(g, f),
                GUIDE => guide(g),
                _ => debrief(g, f),
            }
        }
    }
}
