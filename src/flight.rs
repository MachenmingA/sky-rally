//! Fixed-step flight model. Distances here are local to the next gate.
//! No map is allocated, even for an unlimited flight.
use crate::draw::Camera;
use crate::math::*;
use crate::{
    arsenal::*,
    battle::{Battle, BOT, PAIRING, PARTNERS, SOURCE},
    evolution::{ATLAS, BOOK},
};
pub const DT: f32 = 1. / 120.;
pub const MENU: u8 = 0;
pub const PLAY: u8 = 1;
pub const PAUSED: u8 = 2;
pub const CLEAR: u8 = 3;
pub const LOST: u8 = 4;
pub const GUIDE: u8 = 5;
pub const LEFT: u32 = 1;
pub const RIGHT: u32 = 2;
pub const UP: u32 = 4;
pub const DOWN: u32 = 8;
pub const BOOST: u32 = 16;
pub const ACCEPT: u32 = 32;
pub const BACK: u32 = 64;
pub const PAUSE: u32 = 128;
pub const RETRY: u32 = 256;
pub const HELP: u32 = 512;
pub const HOME: u32 = 1024;
pub const NEXT: u32 = 2048;
pub const START: u32 = 4096;
pub const MISS: u8 = 1;
pub const HIT: u8 = 2;
pub const PERFECT: u8 = 3;
pub const REPAIR: u8 = 4;
pub const ENDLESS: usize = 3;
pub const COURSE_COUNT: usize = 4;
pub const VIEW: f32 = 9.1;
pub const RISE: f32 = 3.02;
pub const HORIZON: f32 = 94.;
pub const DISTANCE: f32 = 286.;
pub const START_Y: f32 = 12.;
pub const FULL_HEALTH: u32 = 3;
pub const REPAIR_COMBO: u32 = 5;

#[derive(Clone, Copy)]
pub struct Course {
    pub name: &'static str,
    pub len: u32,
    pub step: f32,
    pub speed: f32,
    pub radius: f32,
    pub theme: usize,
}
pub const TRACKS: [Course; 4] = [
    Course {
        name: "晴空海湾",
        len: 18,
        step: 36.,
        speed: 18.,
        radius: 4.25,
        theme: 0,
    },
    Course {
        name: "落日航线",
        len: 24,
        step: 34.,
        speed: 20.,
        radius: 3.75,
        theme: 1,
    },
    Course {
        name: "星夜群岛",
        len: 30,
        step: 32.,
        speed: 22.,
        radius: 3.48,
        theme: 2,
    },
    Course {
        name: "无尽远航",
        len: 0,
        step: 34.,
        speed: 19.,
        radius: 3.90,
        theme: 0,
    },
];
#[derive(Clone, Copy, Default)]
pub struct Record {
    pub score: u32,
    pub badge: u32,
}
#[derive(Default)]
pub struct Input {
    pub held: u32,
    pub pointer: bool,
    pub mx: i32,
    pub my: i32,
}
impl Input {
    #[inline]
    pub fn key(&self, key: u32) -> bool {
        self.held & key != 0
    }
    #[cfg(not(lab))]
    pub fn reset(&mut self) {
        self.held = 0;
        self.pointer = false;
    }
}
#[derive(Clone, Copy)]
pub struct Flight {
    pub classic: bool,
    pub combat: Battle,
    pub suspended: bool,
    pub sound: bool,
    pub step: u64,
    pub mode: u8,
    pub before: u8,
    pub page: usize,
    pub course: usize,
    pub seed: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub bank: f32,
    pub pitch: f32,
    pub distance: f32,
    pub travel: f32,
    pub speed: f32,
    pub turbo: f32,
    pub fuel: f32,
    pub done: u32,
    pub hits: u32,
    pub stars: u32,
    pub streak: u32,
    pub best_streak: u32,
    pub score: u32,
    pub best: [Record; COURSE_COUNT],
    pub new_record: bool,
    pub shield: u32,
    pub last: u8,
    pub reward: u32,
    pub time: f32,
    pub fx: f32,
    pub ticks: u32,
    pub mouse_over: u8,
}
impl Flight {
    #[inline]
    pub fn track(&self) -> Course {
        TRACKS[self.course]
    }
    pub fn theme(&self) -> usize {
        if self.course == ENDLESS && self.mode != MENU && self.mode != GUIDE {
            (self.done as usize / 24) % 3
        } else {
            self.track().theme
        }
    }
    pub fn reset(&mut self) {
        self.x = 0.;
        self.y = START_Y;
        self.vx = 0.;
        self.vy = 0.;
        self.bank = 0.;
        self.pitch = 0.;
        self.distance = self.track().step * 1.21;
        self.travel = 0.;
        self.speed = self.track().speed;
        self.turbo = 0.;
        self.fuel = 1.;
        self.done = 0;
        self.hits = 0;
        self.stars = 0;
        self.streak = 0;
        self.best_streak = 0;
        self.score = 0;
        self.shield = FULL_HEALTH;
        self.last = 0;
        self.reward = 0;
        self.time = 0.;
        self.fx = 0.;
        self.ticks = 0;
        self.new_record = false;
    }
    pub fn start(&mut self) {
        if self.course == ENDLESS && self.mode == MENU {
            self.seed = hash(self.seed.wrapping_add(self.step as u32))
        }
        self.reset();
        self.mode = PLAY;
    }
    pub fn action(&mut self, k: u32) {
        let mode = self.mode;
        if k == SOUND {
            self.sound = !self.sound;
            if self.sound {
                self.combat.sound_events |= 1 << 9;
            }
            return;
        }
        if mode == MENU && k == SWAP {
            self.classic = !self.classic;
            self.mouse_over = 0;
            self.reset();
            return;
        }
        if mode == GUIDE {
            if k & (BACK | HELP | ACCEPT | BOOST | PAUSE | HOME) != 0 {
                self.mode = self.before
            }
            return;
        }
        if k == HELP && (mode == MENU || mode == PAUSED) {
            self.before = mode;
            self.mode = GUIDE;
            return;
        }
        if !self.classic {
            self.combat_action(k);
            return;
        }
        if k == HOME || (k == BACK && matches!(mode, PAUSED | CLEAR | LOST)) {
            self.reset();
            self.mode = MENU;
            return;
        }
        match mode {
            MENU => {
                if k & (LEFT | RIGHT | UP | DOWN) != 0 {
                    let d = if k & (LEFT | UP) != 0 {
                        COURSE_COUNT - 1
                    } else {
                        1
                    };
                    self.course = (self.course + d) % COURSE_COUNT;
                    self.reset();
                } else if k & (START | ACCEPT | BOOST) != 0 {
                    self.start()
                }
            }
            PLAY => {
                if k == RETRY {
                    self.start()
                } else if k & (BACK | PAUSE) != 0 {
                    self.mode = PAUSED
                }
            }
            PAUSED => {
                if k == RETRY {
                    self.start()
                } else if k & (PAUSE | ACCEPT | BOOST) != 0 {
                    self.mode = PLAY
                }
            }
            CLEAR | LOST => {
                if mode == CLEAR && k & (NEXT | RIGHT) != 0 {
                    self.course = (self.course + 1) % COURSE_COUNT;
                    self.mode = MENU;
                    self.start()
                } else if k & (ACCEPT | RETRY | BOOST) != 0 {
                    self.start()
                }
            }
            _ => {}
        }
    }
    #[inline]
    pub fn challenge(&self) -> f32 {
        if self.course == ENDLESS {
            (self.done as f32 / 85.).min(1.)
        } else {
            0.
        }
    }
    #[inline]
    pub fn radius(&self) -> f32 {
        self.track().radius - 0.59 * self.challenge()
    }
    /// The first gate of every route is directly ahead and can be flown hands free.
    pub fn gate(&self, offset: u32) -> V {
        self.point(
            self.done.wrapping_add(offset),
            self.distance + self.track().step * offset as f32,
        )
    }
    pub fn point(&self, n: u32, z: f32) -> V {
        if n == 0 {
            return v(0., START_Y, z);
        }
        let phase = (n % 16384) as f32;
        let (x, y) = match self.course {
            0 => {
                let x = [
                    0., 4., 8., 6., 0., -6., -9., -6., 1., 8., 10., 5., -3., -10., -8., -1., 6., 0.,
                ];
                let y = [
                    0., 1., 2., 0., -2.5, -4., -1., 3., 4., 2., -2., -4., -2., 2., 5., 3., 0., 0.,
                ];
                (x[n as usize % 18], y[n as usize % 18])
            }
            1 => (
                9.4 * sin(phase * 0.78) + 2.3 * sin(phase * 1.46),
                4.9 * sin(phase * 1.13) + 0.7 * sin(phase * 0.64),
            ),
            2 => (
                8.3 * sin(phase * 1.05) + 2.4 * sin(phase * 1.93),
                4.4 * sin(phase * 1.41) + 1.35 * sin(phase * 0.81),
            ),
            _ => {
                // Smooth, bounded neighboring differences independent of play time.
                let d = ((n as f32) / 85.).min(1.);
                let a = |k: u32| signed(hash(self.seed ^ k));
                let radius = 8. + d * 1.66;
                let xx = sin(phase * 0.763 + a(n / 24) * 0.51) * radius + 1.27 * a(n + 300);
                let yy = sin(phase * 1.027 + 1.17) * 4.6 + 1.19 * a(n + 100);
                (xx, yy)
            }
        };
        v(x, START_Y + y, z)
    }
    pub fn error(&self) -> f32 {
        let g = self.gate(0);
        sqrt(sq(g.x - self.x) + sq(g.y - self.y))
    }
    pub fn camera(&self) -> Camera {
        let t = self.time;
        let shake = if self.last == MISS {
            self.fx * self.fx
        } else {
            0.
        };
        Camera {
            eye: v(
                self.x * 0.785 + 0.062 * shake * sin(t * 74.),
                self.y
                    + RISE
                    + ((START_Y - self.y) * 0.117).min(0.20)
                    + sin(t * 2.4) * 0.033
                    + 0.06 * shake * sin(t * 95.),
                self.travel,
            ),
            f: DISTANCE - self.turbo * 23.,
            hy: HORIZON + self.turbo * 5.,
            cx: 240.,
        }
    }
    #[inline]
    pub fn award(&self) -> u32 {
        if self.mode != CLEAR {
            0
        } else if self.hits == self.track().len && self.stars * 2 >= self.hits {
            3
        } else if self.hits * 10 >= self.track().len * 9 {
            2
        } else {
            1
        }
    }
    fn finish(&mut self, mode: u8) {
        self.mode = mode;
        let old = self.best[self.course];
        self.new_record = self.score > old.score;
        self.best[self.course] = Record {
            score: old.score.max(self.score),
            badge: old.badge.max(self.award()),
        };
    }
    fn cross(&mut self, err: f32) {
        let r = self.radius();
        self.done += 1;
        self.reward = 0;
        if err <= r {
            self.hits += 1;
            self.streak += 1;
            self.best_streak = self.best_streak.max(self.streak);
            self.reward = 100 + 10 * (self.streak - 1).min(9);
            self.last = HIT;
            if err <= r * 0.42 {
                self.stars += 1;
                self.last = PERFECT;
                self.reward += 60;
                self.fuel = (self.fuel + 0.26).min(1.)
            } else {
                self.fuel = (self.fuel + 0.13).min(1.)
            }
            if self.turbo > 0.54 {
                self.reward += 40;
            }
            if self.streak % REPAIR_COMBO == 0 && self.shield < FULL_HEALTH {
                self.shield += 1;
                self.last = REPAIR;
            }
            self.score = self.score.saturating_add(self.reward);
        } else {
            self.shield -= 1;
            self.streak = 0;
            self.last = MISS;
        }
        self.fx = 1.;
        if self.shield == 0 {
            self.finish(LOST)
        } else if self.track().len != 0 && self.done >= self.track().len {
            self.finish(CLEAR)
        }
    }
    pub fn tick(&mut self, input: &Input) {
        if matches!(self.mode, PAUSED | GUIDE | ATLAS | PAIRING) {
            return;
        }
        self.step = self.step.wrapping_add(1);
        if self.mode == MENU {
            self.time = (self.step % 491520) as f32 * DT;
            return;
        }
        if self.mode != PLAY {
            return;
        }
        self.ticks = self.ticks.wrapping_add(1);
        self.time = self.ticks as f32 * DT;
        if !self.classic {
            if self.ticks % 2 == 0 {
                self.mode = self.combat.tick(input);
                self.suspended = self.mode == CHOICE;
            }
            return;
        }
        self.fx = (self.fx - DT * 1.15).max(0.);
        let forced = input.key(BOOST) && self.fuel > 0.;
        let aim = if forced { 1. } else { 0. };
        self.turbo += (aim - self.turbo) * DT * 6.75;
        if forced {
            self.fuel = (self.fuel - DT * 0.33).max(0.);
        } else if !input.key(BOOST) {
            self.fuel = (self.fuel + DT * 0.065).min(1.)
        }
        let speed = self.track().speed + 4.4 * self.challenge();
        self.speed = speed * (1. + self.turbo * 0.50);
        let mut dx = (input.key(RIGHT) as i32 - input.key(LEFT) as i32) as f32;
        let mut dy = (input.key(UP) as i32 - input.key(DOWN) as i32) as f32;
        if input.pointer && dx == 0. && dy == 0. {
            // Use the same perspective as the visible reticle at the gate plane.
            let cam = self.camera();
            let z = self.travel + VIEW + self.distance;
            let aim = cam.project(v(self.x, self.y, z));
            let scale = cam.factor(z);
            dx = (((input.mx as f32 - aim.x) / scale - self.vx * 0.064) * 0.68).clamp(-1., 1.);
            dy = (((aim.y - input.my as f32) / scale - self.vy * 0.064) * 0.82).clamp(-1., 1.);
            if dx.abs() < 0.075 {
                dx = 0.
            }
            if dy.abs() < 0.075 {
                dy = 0.
            }
        }
        let old = v(self.x, self.y, 0.);
        let agility = 1. + self.turbo * 0.18;
        self.vx += (dx * 11.5 * agility - self.vx) * DT * if dx == 0. { 14. } else { 9. };
        self.vy += (dy * 8.65 * agility - self.vy) * DT * if dy == 0. { 14. } else { 9. };
        self.x = (self.x + self.vx * DT).clamp(-15., 15.);
        self.y = (self.y + self.vy * DT).clamp(4.1, 20.35);
        if self.x.abs() >= 15. {
            self.vx = 0.
        }
        if self.y <= 4.1 || self.y >= 20.35 {
            self.vy = 0.
        }
        self.bank += (self.vx * 0.053 - self.bank) * DT * 8.;
        self.pitch += (self.vy * 0.026 - self.pitch) * DT * 7.;
        let dz = self.speed * DT;
        self.distance -= dz;
        self.travel = (self.travel + dz) % 61440.;
        if self.distance <= 0. {
            let q = self.gate(0);
            let at = old.mix(
                v(self.x, self.y, 0.),
                (1. + self.distance / dz).clamp(0., 1.),
            );
            let error = sqrt(sq(q.x - at.x) + sq(q.y - at.y));
            self.cross(error);
            self.distance += self.track().step;
        }
    }
}
impl Flight {
    fn launch_battle(&mut self) {
        self.seed = hash(self.seed.wrapping_add(self.step as u32));
        self.reset();
        self.combat.start(self.seed);
        self.mode = PLAY;
        self.suspended = false;
    }
    fn combat_action(&mut self, k: u32) {
        if self.mode == PAIRING {
            if k & SOURCE != 0 {
                self.page = (k & !SOURCE) as usize % WEAPONS;
            } else if k & (BACK | PARTNERS | ACCEPT | PAUSE | BOOST) != 0 {
                self.mode = self.before;
            } else if k == BOOK {
                self.mode = ATLAS;
            } else if k == LEFT || k == UP {
                self.page = (self.page + WEAPONS - 1) % WEAPONS;
            } else if k == RIGHT || k == DOWN {
                self.page = (self.page + 1) % WEAPONS;
            } else if k == RETRY {
                self.combat.pins = [0; WEAPONS];
            } else {
                let src = self.page;
                let pin = &mut self.combat.pins[src];
                if k == ROLL {
                    *pin = 0;
                } else if let Some(i) = crate::evolution::TRACKS.iter().position(|&v| v == k) {
                    if i != src {
                        self.combat.priority = src;
                        *pin = if *pin == i as u8 + 1 { 0 } else { i as u8 + 1 };
                    }
                }
            }
            self.mouse_over = 0;
            return;
        }
        if self.mode == ATLAS && k == PARTNERS {
            self.mode = PAIRING;
            self.mouse_over = 0;
            return;
        }
        if self.mode == ATLAS {
            let selected = &mut self.combat.plans[self.page];
            if k == ROLL || k == RETRY || k & crate::evolution::PLAN != 0 {
                let pick = if k == ROLL {
                    (*selected + 1) % 5
                } else if k == RETRY {
                    0
                } else {
                    (k & 7).min(4) as u8
                };
                *selected = if *selected == pick { 0 } else { pick };
                if *selected != 0 {
                    self.combat.planned_first = self.page;
                }
                self.combat.sound_events |= 1 << 9;
            } else if k & (BACK | BOOK | ACCEPT | PAUSE | BOOST) != 0 {
                self.mode = self.before;
            } else if k == LEFT || k == UP {
                self.page = (self.page + WEAPONS - 1) % WEAPONS;
            } else if k == RIGHT || k == DOWN {
                self.page = (self.page + 1) % WEAPONS;
            } else if let Some(i) = crate::evolution::TRACKS.iter().position(|&v| v == k) {
                self.page = i;
            }
            self.mouse_over = 0;
            return;
        }
        if k == BOOK || k == PARTNERS {
            self.before = self.mode;
            let b = &self.combat;
            self.page = if self.mode == CHOICE {
                b.build
                    .pending_id()
                    .unwrap_or(b.build.cards[b.build.cursor] as usize)
            } else {
                b.loadout
            };
            if self.page >= WEAPONS {
                self.page = b.loadout;
            }
            self.mode = if k == BOOK { ATLAS } else { PAIRING };
            self.mouse_over = 0;
            return;
        }
        if k == HOME || k == BACK && matches!(self.mode, PAUSED | LOST | CLEAR) {
            self.mode = MENU;
            self.suspended = false;
            self.reset();
            return;
        }
        let b = &mut self.combat;
        if k == BOT {
            b.auto = !b.auto;
            if b.auto && self.mode == CHOICE {
                b.choose(b.build.cursor);
                self.suspended = false;
                self.mode = PLAY;
            }
            if self.suspended && b.auto && self.mode == PAUSED {
                b.choose(b.build.cursor);
                self.suspended = false;
            }
            return;
        }
        match self.mode {
            MENU => {
                if k == crate::evolution::ROUTE {
                    b.route = (b.route + 1) % crate::battle::LEGS.len();
                } else if k == LEVEL || k == UP || k == DOWN {
                    b.hard = !b.hard;
                } else if k == LEFT {
                    b.loadout = (b.loadout + 2) % 3;
                } else if k == RIGHT {
                    b.loadout = (b.loadout + 1) % 3;
                } else if let Some(i) = CARDS.iter().position(|&q| q == k) {
                    b.loadout = i;
                } else if k & (BOOST | ACCEPT | START) != 0 {
                    self.launch_battle();
                }
            }
            PLAY => {
                if k == RETRY {
                    self.launch_battle();
                } else if k & (PAUSE | BACK) != 0 {
                    self.suspended = false;
                    self.mode = PAUSED;
                } else if k == BOOST {
                    b.activate();
                }
            }
            CHOICE => {
                self.mouse_over = 0;
                let fork = b.build.pending > 0;
                let count = if fork { 2 } else { 3 };
                if fork && (k == ROLL || k == BACK) {
                    b.build.cursor = b.build.pending as usize - 1;
                    b.build.pending = 0;
                } else if k == ROLL {
                    b.reroll();
                } else if k == LEFT || k == UP {
                    b.build.cursor = (b.build.cursor + count - 1) % count
                } else if k == RIGHT || k == DOWN {
                    b.build.cursor = (b.build.cursor + 1) % count
                } else if k == PAUSE || k == BACK {
                    self.suspended = true;
                    self.mode = PAUSED;
                } else if k == ACCEPT || k == BOOST || CARDS.contains(&k) {
                    let pick = CARDS.iter().position(|&q| q == k).unwrap_or(b.build.cursor);
                    if b.choose(pick) {
                        self.suspended = false;
                        self.mode = PLAY;
                    }
                }
            }
            PAUSED => {
                if k == RETRY {
                    self.launch_battle();
                } else if k & (PAUSE | ACCEPT | BOOST) != 0 {
                    self.mode = if self.suspended { CHOICE } else { PLAY }
                }
            }
            CLEAR | LOST => {
                if self.mode == CLEAR && k & (NEXT | ACCEPT | BOOST) != 0 {
                    b.after_clear();
                    self.mode = PLAY;
                } else if k & (ACCEPT | RETRY | BOOST) != 0 {
                    self.launch_battle();
                }
            }
            _ => {}
        }
    }
}
