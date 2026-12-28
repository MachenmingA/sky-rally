//! Fixed-duration approaches, escalating enemy formations and aimed salvoes.
//! A route changes the pacing, never the number of allocated objects.
use super::*;

pub const QUICK: usize = 2;
pub const LEGS: [u32; 4] = [9, 12, 3, 6];
pub const ROUTES: [&str; 4] = ["风暴远征", "极限航程", "闪电快战", "巡航考验"];
pub const LENGTHS: [&str; 4] = ["约16分钟", "约23分钟", "约2分钟", "约11分钟"];
pub const EVENTS: [&str; 5] = ["突袭", "合围", "重装", "蜂群", "俯冲"];
pub const WATERS: [&str; 9] = [
    "碧潮海域",
    "赤霞浅湾",
    "极夜群岛",
    "翡翠暗礁",
    "流火海峡",
    "月影深湾",
    "浮冰水道",
    "暮光断崖",
    "风暴中心",
];
pub const ADMIRALS: [&str; 9] = [
    "铁翼巡洋舰",
    "双生轰炸机",
    "风暴之眼",
    "裂空猎手",
    "破晓双子",
    "漩涡要塞",
    "冰川巨舰",
    "燃星双翼",
    "风暴主宰",
];

#[derive(Clone, Copy, Default)]
pub struct Strike {
    pub at: Pt,
    pub dir: Pt,
    pub timer: u8,
    pub span: u8,
    pub layout: u8,
    pub predict: u8,
}

impl Strike {
    pub fn count(&self) -> usize {
        [1, 3, 5, 5][self.layout as usize]
    }

    pub fn center(&self, i: usize) -> Pt {
        match i {
            0 => self.at,
            1 => self.at + self.dir * 74.,
            2 => self.at - self.dir * 74.,
            _ => {
                self.at
                    + if self.layout == 2 {
                        self.dir * 148.
                    } else {
                        self.dir.side() * 74.
                    } * if i == 3 { 1. } else { -1. }
            }
        }
    }

    pub fn radius(&self) -> f32 {
        if self.layout == 0 {
            40.
        } else {
            31.
        }
    }
    pub fn tracking(&self) -> bool {
        self.predict > 0 && self.timer > self.predict
    }
    pub fn dangerous(&self) -> bool {
        (0..self.count()).any(|i| self.center(i).len2() < sq(self.radius()))
    }
}

impl Battle {
    pub fn long(&self) -> bool {
        self.route != QUICK
    }
    pub fn legs(&self) -> u32 {
        LEGS[self.route]
    }
    pub fn duration(&self) -> u32 {
        [92, 100, 30, 92][self.route] * 60
    }
    pub fn score_slot(&self) -> usize {
        self.route * 2 + self.hard as usize
    }
    pub fn final_area(&self) -> bool {
        self.area + 1 == self.legs()
    }
    pub fn region(&self) -> usize {
        if self.long() && self.final_area() {
            8
        } else if self.route == 1 && self.area < 12 {
            [0, 1, 2, 3, 4, 5, 6, 7, 2, 3, 4, 8][self.area as usize]
        } else {
            self.area as usize % 9
        }
    }
    pub fn event(&self) -> usize {
        let block = self.wave.min(self.duration() - 1) * 4 / self.duration();
        (self.area * 3 + block) as usize % 5
    }
    /// Map all three expeditions onto the same 0..9 threat curve.
    pub fn danger(&self) -> f32 {
        let part = self.wave.min(self.duration()) as f32 / self.duration() as f32;
        ((self.area as f32 + part) * 9. / self.legs() as f32).min(15.)
    }
    pub fn threat(&self) -> u32 {
        1 + self.danger() as u32
    }
    pub fn need(&self) -> u16 {
        if !self.long() {
            return self.build.need();
        }
        let n = (self.build.level - 1).min(70) as u32;
        let rate = [100, 145, 100, 70][self.route];
        (5 + (7 * n + n * n * 2 / 5) * rate / 100).min(1500) as u16
    }
    pub fn support(&self) -> u32 {
        self.duration()
            + if self.long() {
                (22 + self.threat()) * 60
            } else {
                420
            }
    }
    pub(super) fn hp_for(&self, kind: u8) -> i32 {
        let d = self.danger();
        let h = if self.hard {
            1.04 + 0.04 * d.min(8.)
        } else {
            1.
        };
        let health = match kind {
            BOSS => (3700. + d * 2400. + d * d * 640.) * if self.final_area() { 1.24 } else { 1. },
            ELITE => 295. + d * 196. + d * d * 30.,
            TANK => 68. + d * 53. + d * d * 4.1,
            BLIMP => 25. + d * 21. + d * d * 1.3,
            ACE => 17. + d * 15. + d * d * 0.85,
            _ => 8. + d * 6.5 + d * d * 0.54,
        };
        (health * h) as i32
    }

    pub(super) fn fleet(&mut self) {
        let d = self.danger();
        let level = d as u32;
        let event = self.event();
        let chief = self.boss();
        let n = self.wave;
        let t = self.duration() / 4;
        let live = self.enemies.iter().filter(|q| q.alive()).count();
        if !chief && !self.boss_soon && (n == t || n == 3 * t || n == 2 * t && level >= 4) {
            let a = self.heading.rot(signed(self.next()) * 0.75);
            self.spawn_at(a * 191., ELITE);
            if level >= 7 && n == 3 * t {
                self.spawn_at(a * (-191.), ELITE);
            }
        }
        self.spawn = self.spawn.saturating_sub(1);
        if self.spawn != 0 || self.boss_soon {
            return;
        }
        let mut group = if chief {
            4 + level / 2
        } else {
            6 + (level * 3 / 4) + self.next() % 4 + if event == 3 { 4 } else { 0 }
        };
        // Leave room for an elite pair and a boss even during dense swarms.
        group = group.min(FOES.saturating_sub(4 + live) as u32);
        self.spawn = if chief {
            49
        } else {
            (41 - level.min(10) * 2 - self.hard as u32 * 3 - (event == 4) as u32 * 3).max(18) as u16
        };
        let mut v = circle((self.next() % 10000) as f32 * 0.0006283185);
        if self.made % 3 == 0 || event == 4 {
            v = self.heading.rot(signed(self.next()) * 0.82);
        }
        for j in 0..group {
            let s = self.next() % 100;
            let kind = if !chief
                && (self.area != 0 || n > 650)
                && j == 0
                && (event == 2 || s < 24 + level * 4)
            {
                TANK
            } else if (self.area != 0 || n > 290)
                && (j == 1 || j == 4 && (event == 2 || self.hard))
                && s < 62
            {
                BLIMP
            } else if (self.area != 0 || n > 170)
                && s < if event == 4 { 54 } else { 12 + level * 2 }
            {
                ACE
            } else {
                DART
            };
            let k = j as f32 - (group - 1) as f32 * 0.5;
            let dir = match event {
                1 => v.rot(k * 0.12) * if j % 2 == 0 { 1. } else { -1. },
                3 => v.rot(j as f32 * TAU / group as f32),
                4 => v.rot(k * 0.081),
                _ => v.rot(k * 0.134),
            };
            let edge = (255. / dir.x.abs().max(0.01)).min(191. / dir.y.abs().max(0.01));
            self.spawn_at(dir * (edge * (1. + rand(self.rng) * 0.085)), kind);
        }
    }

    // The marker stays fixed in the world, including through camera shake.
    // Its outline, center and detonation all use Strike::center and radius.
    pub(super) fn strikes(&mut self, shift: Pt) {
        if self.fog != 0 || self.finish != 0 {
            return;
        }
        if self.strike.timer != 0 {
            if self.strike.tracking() {
                self.strike.at = self.speed * (self.strike.predict as f32 * TICK);
            } else {
                self.strike.at = self.strike.at - shift;
            }
            self.strike.timer -= 1;
            if self.strike.timer == 0 {
                self.barrages = self.barrages.saturating_add(1);
                let strike = self.strike;
                for i in 0..strike.count() {
                    let at = strike.center(i);
                    self.spark(at, K_BIG, strike.radius() as u8, 22);
                    self.lightning(at - pt(22., 255.), at, 5);
                }
                self.sound(1);
                if strike.dangerous() {
                    self.take_hit();
                } else {
                    self.dodges = self.dodges.saturating_add(1);
                    self.evaded = 48;
                    self.energy = (self.energy + 8).min(100);
                    self.score = self.score.saturating_add(250);
                }
            }
            return;
        }
        self.next_strike = self.next_strike.saturating_sub(1);
        if self.next_strike > 0 || self.boss_soon {
            return;
        }
        let d = self.threat().min(10);
        let chief = self.boss();
        let hard = self.hard as u32;
        let span = (103 - 3 * d - 6 * hard - 5 * chief as u32) as u8;
        let mut layout = match d {
            1 | 2 => 0,
            3 | 4 => 1,
            _ => 2 + (self.next() & 1) as u8,
        };
        if chief && d >= 3 {
            layout = 3;
        }
        // The second half targets a projected position. Change heading after
        // the reticle turns red to evade. The last frames never retarget.
        let predict = if d >= 4 && (self.hard || self.barrages % 2 == 0) {
            (57 - d - 4 * hard) as u8
        } else {
            0
        };
        self.strike = Strike {
            at: self.speed * (predict as f32 * TICK),
            dir: circle((self.next() % 100) as f32 * 0.0314),
            timer: span,
            span,
            layout,
            predict,
        };
        self.next_strike = if chief {
            236 - 7 * d - 26 * hard
        } else {
            802 - 48 * d - 108 * hard
        };
        self.sound(6);
    }
}
