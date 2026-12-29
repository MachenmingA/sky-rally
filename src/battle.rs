//! Free-flight arena. Positions live in an unbounded horizontal plane. The
//! scenery moves relative to the player, so the small fixed entity arrays do
//! not depend on how long a run lasts.
use crate::{arsenal::*, flight::*, math::*};
#[path = "links.rs"]
mod links;
#[path = "weapons.rs"]
mod weapons;
pub use links::*;
#[path = "expedition.rs"]
mod expedition;
pub use expedition::*;
pub const FOES: usize = 104;
pub const SHOTS: usize = 120;
pub const BULLETS: usize = 60;
pub const LOOT: usize = 100;
pub const BURSTS: usize = 56;
pub const BOLTS: usize = 24;
pub const BOSS: u8 = 5;
pub const ELITE: u8 = 6;
pub const DART: u8 = 1;
pub const BLIMP: u8 = 2;
pub const TANK: u8 = 3;
pub const ACE: u8 = 4;
pub const GOLD_ORB: u8 = 1;
pub const REPAIR_ORB: u8 = 2;
pub const MAGNET_ORB: u8 = 3;
pub const NANO: u8 = 4;
pub const TICK: f32 = 1. / 60.;
pub const ROUND_TIME: u32 = 30 * 60;
pub const BOT: u32 = 1 << 21;
pub const ISO: f32 = 0.76;
pub const NONE: u8 = 255;
pub const K_BOOM: u8 = 0;
pub const K_BIG: u8 = 1;
pub const K_FROST: u8 = 2;
pub const K_PULSE: u8 = 4;
pub const K_HEAL: u8 = 5;
pub const K_CRIT: u8 = 6;
pub const K_HIT: u8 = 7;
pub const K_REVIVE: u8 = 8;
pub const K_AWAKEN: u8 = 9;
pub const K_LEVEL: u8 = 10;
pub const K_LOOT: u8 = 11;
pub const K_LIGHT: u8 = 12;
pub const K_LINK: u8 = 13;
pub const K_SLICE: u8 = 14;
pub const K_SHATTER: u8 = 15;
pub const K_POD_LEFT: u8 = 16;
pub const K_POD_RIGHT: u8 = 17;
pub const K_POD_ALL: u8 = 18;
pub const NORMAL: u8 = 1;
pub const MISSILE: u8 = 2;
pub const SCOUT: u8 = 3;
pub const DRONE: u8 = 4;
pub const PETAL: u8 = 5;
pub const REFLECT: u8 = 6;

#[derive(Clone, Copy, Default, Debug)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
}
pub const fn pt(x: f32, y: f32) -> Pt {
    Pt { x, y }
}
pub const O: Pt = pt(0., 0.);
impl core::ops::Add for Pt {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        pt(self.x + b.x, self.y + b.y)
    }
}
impl core::ops::Sub for Pt {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        pt(self.x - b.x, self.y - b.y)
    }
}
impl core::ops::Mul<f32> for Pt {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        pt(self.x * b, self.y * b)
    }
}
impl Pt {
    #[inline]
    pub fn len2(self) -> f32 {
        sq(self.x) + sq(self.y)
    }
    #[inline]
    pub fn unit(self) -> Self {
        self * (1. / sqrt(self.len2().max(0.0001)))
    }
    #[inline]
    pub fn rot(self, a: f32) -> Self {
        let (x, y) = rot(self.x, self.y, a);
        pt(x, y)
    }
    #[inline]
    pub fn side(self) -> Self {
        pt(-self.y, self.x)
    }
    #[inline]
    pub fn dot(self, b: Self) -> f32 {
        self.x * b.x + self.y * b.y
    }
}
pub fn circle(a: f32) -> Pt {
    pt(cos(a), sin(a))
}
#[derive(Clone, Copy, Default)]
pub struct Foe {
    pub at: Pt,
    pub delta: Pt,
    pub hp: i32,
    pub full_hp: i32,
    pub ttl: u16,
    pub reload: u16,
    pub kind: u8,
    pub freeze: u8,
    pub flash: u8,
    pub blade_lock: u8,
    pub seed: u8,
    pub volley: u8,
}
impl Foe {
    #[inline]
    pub fn alive(self) -> bool {
        self.kind != 0 && self.hp > 0
    }
    #[inline]
    pub fn armored(self) -> bool {
        matches!(self.kind, BOSS | TANK | ELITE)
    }
    pub fn radius(&self) -> f32 {
        match self.kind {
            BOSS => 26.,
            ELITE => 16.,
            TANK => 11.,
            BLIMP | ACE => 9.,
            _ => 6.8,
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct Round {
    pub at: Pt,
    pub v: Pt,
    pub damage: u16,
    pub time: u8,
    pub kind: u8,
    pub extra: u8,
    pub target: u8,
    pub last: u8,
}
#[derive(Clone, Copy, Default)]
pub struct Pellet {
    pub at: Pt,
    pub v: Pt,
    pub ttl: u16,
}
#[derive(Clone, Copy, Default)]
pub struct Gem {
    pub at: Pt,
    pub value: u16,
    pub kind: u8,
    pub age: u16,
    pub pulled: bool,
}
#[derive(Clone, Copy, Default)]
pub struct Burst {
    pub at: Pt,
    pub kind: u8,
    pub age: u8,
    pub duration: u8,
    pub scale: u16,
    pub seed: u16,
}
#[derive(Clone, Copy, Default)]
pub struct Bolt {
    pub a: Pt,
    pub b: Pt,
    pub ttl: u8,
    pub color: u8,
}
// One boss at a time. This visual timeline never consumes combat RNG,
// slot capacity in the shared burst pool, or additional simulation ticks.
pub const BREAKUP_TIME: u8 = 74;
pub const CORE_DELAY: u8 = 16;
pub const POD_BREAK_TIME: u8 = 54;
#[derive(Clone, Copy, Default)]
pub struct Wreck {
    pub at: Pt,
    pub forward: Pt,
    pub phase: usize,
    pub life: u8,
}
#[derive(Clone, Copy, Default)]
pub struct PodWreck {
    pub at: Pt,
    pub side: Pt,
    pub forward: Pt,
    pub sign: i8,
    pub phase: u8,
    pub life: u8,
}

#[derive(Clone, Copy)]
pub struct Battle {
    pub loadout: usize,
    pub hard: bool,
    pub auto: bool,
    pub best: [u32; 8],
    pub route: usize,
    pub strike: Strike,
    pub next_strike: u32,
    pub still_ticks: u16,
    pub barrages: u16,
    pub dodges: u16,
    pub elites: u16,
    pub wounds: u16,
    pub nova_lock: u16,
    pub build: Build,
    pub ticks: u32,
    pub area: u32,
    pub wave: u32,
    pub bosses: u32,
    pub heat: u16,
    pub frenzy: u16,
    pub frenzies: u16,
    pub nova_count: u16,
    // Zero rotates, 1..=WEAPONS pins a payload. Preserve preferences on retry.
    pub pins: [u8; WEAPONS],
    pub plans: [u8; WEAPONS],
    pub planned_first: usize,
    pub priority: usize,
    pub relays: [Relay; WEAPONS],
    pub last_relay: [u8; 2],
    pub feedback: u8,
    pub evaded: u8,
    #[cfg(lab)]
    pub relay_events: [[u32; WEAPONS]; WEAPONS],
    pub sync: u8,
    pub sync_time: u8,
    pub speed: Pt,
    pub sky: Pt,
    pub heading: Pt,
    pub bank: f32,
    pub screen: Pt,
    pub recoil: Pt,
    pub hp: u16,
    pub max_hp: u16,
    pub shield: u16,
    pub flash: u8,
    pub combo: u16,
    pub high: u16,
    pub chain: u16,
    pub kills: u32,
    pub score: u32,
    pub xp: u16,
    pub energy: u16,
    pub pulse: u16,
    pub vacuum: u16,
    pub saved: u16,
    pub burst_power: f32,
    pub burst_dir: Pt,
    pub delay: u8,
    pub note: u8,
    pub note_time: u8,
    pub item: u8,
    pub boss_slot: u8,
    pub boss_hp: i32,
    pub boss_trail: i32,
    pub boss_parts: u8,
    pub part_hp: [i32; 2],
    pub parts_broken: u16,
    pub pod_wreck: [PodWreck; 2],
    pub boss_loot: bool,
    pub boss_soon: bool,
    pub wreck: Wreck,
    pub fog: u8,
    pub finish: u8,
    pub rng: u32,
    pub draft_rng: u32,
    pub cd: [u16; WEAPONS],
    pub echo_ice: u8,
    pub fired: [u16; WEAPONS],
    pub level_wait: u16,
    pub spawn: u16,
    pub made: u32,
    pub salvo: u32,
    pub stop: u16,
    pub enemies: [Foe; FOES],
    pub shots: [Round; SHOTS],
    pub enemy_shots: [Pellet; BULLETS],
    pub gems: [Gem; LOOT],
    pub sparks: [Burst; BURSTS],
    pub arcs: [Bolt; BOLTS],
    spark_pos: usize,
    arc_pos: usize,
    pub hit_count: u32,
    pub launch_count: u32,
    pub loot_count: u32,
    pub popped: u16,
    pub sound_events: u16,
    pub ticker: u8,
    pub volley_count: u16,
}
impl Battle {
    pub fn start(&mut self, seed: u32) {
        let (route, pins, priority) = (self.route, self.pins, self.priority);
        let (plans, planned_first) = (self.plans, self.planned_first);
        let (primary, hard, auto, best) = (self.loadout, self.hard, self.auto, self.best);
        // This structure contains only scalar values and fixed arrays of them.
        unsafe {
            core::ptr::write_bytes(self, 0, 1);
        }
        self.route = route;
        self.pins = pins;
        self.plans = plans;
        self.planned_first = planned_first;
        self.priority = priority;
        self.next_strike = 60 * 6;
        self.loadout = primary;
        self.hard = hard;
        self.auto = auto;
        self.best = best;
        self.rng = hash(seed);
        self.draft_rng = hash(seed ^ 0xca7538);
        self.build = Build::start(primary);
        self.max_hp = if hard { 6 } else { 8 };
        self.hp = self.max_hp;
        self.shield = 65;
        self.energy = 64;
        self.heading = pt(0., -1.);
        self.boss_slot = NONE;
        self.level_wait = 180;
        self.sky = pt(126., -32.);
        // A handful of enemies already in range makes the first second playful.
        for i in 0..11 {
            let a = -1.57 + (i as f32 - 5.) * 0.311;
            let r = if i == 5 {
                77.
            } else {
                114. + (i % 3) as f32 * 21.
            };
            self.spawn_at(circle(a) * r, DART);
        }
        for i in 0..7 {
            self.spawn_at(circle(i as f32 * 0.48) * 175., DART);
        }
        self.spawn = 12;
    }
    #[inline]
    pub fn phase(&self) -> usize {
        self.area as usize % 3
    }
    #[inline]
    pub fn boss(&self) -> bool {
        self.boss_slot != NONE
    }
    pub fn time(&self) -> f32 {
        self.ticks as f32 * TICK
    }
    pub fn hit_stop(&mut self, ticks: u16, strength: f32, dir: Pt) {
        if self.delay == 0 || strength > 2.9 {
            self.stop = self.stop.max(ticks);
            self.delay = if ticks > 1 { 27 } else { 18 };
            self.burst_power = strength;
            self.burst_dir = dir;
            self.screen = dir * strength;
        }
    }
    pub fn power(&self) -> f32 {
        1. + self.build.rank[POWER] as f32 * 0.30 + self.build.bonus as f32 * 0.12
    }
    fn next(&mut self) -> u32 {
        self.rng = hash(self.rng);
        self.rng
    }
    fn sound(&mut self, id: u8) {
        self.sound_events |= 1 << id;
    }
    pub fn message(&mut self, kind: u8, time: u8) {
        self.note = kind;
        self.note_time = time;
    }
    fn spark(&mut self, at: Pt, kind: u8, scale: u8, duration: u8) {
        self.burst(at, kind, scale as u16, duration);
    }
    fn burst(&mut self, at: Pt, kind: u8, scale: u16, duration: u8) {
        self.sparks[self.spark_pos] = Burst {
            at,
            kind,
            age: 0,
            duration,
            scale,
            seed: hash(self.ticks.wrapping_add(self.spark_pos as u32)) as u16,
        };
        self.spark_pos = (self.spark_pos + 1) % BURSTS;
    }
    fn lightning(&mut self, a: Pt, b: Pt, color: u8) {
        self.arcs[self.arc_pos] = Bolt {
            a,
            b,
            ttl: 9,
            color,
        };
        self.arc_pos = (self.arc_pos + 1) % BOLTS;
    }
    fn spawn_at(&mut self, at: Pt, kind: u8) -> bool {
        let id = self.next() as u8;
        let d = (self.area.min(16) as f32) * 0.94 + self.wave.min(ROUND_TIME) as f32 * 0.00036;
        let h = if self.hard { 1.35 } else { 1. };
        let hp = if self.long() {
            self.hp_for(kind)
        } else {
            match kind {
                BOSS => {
                    ((1150.
                        + self.area.min(16) as f32 * 1730.
                        + sq(self.area.min(9) as f32) * 400.)
                        * h) as i32
                }
                TANK => ((63. + d * 51.) * h) as i32,
                BLIMP => ((26. + d * 23.) * h) as i32,
                ACE => ((20. + d * 13.) * h) as i32,
                _ => ((9. + d * 7.0) * h) as i32,
            }
        };
        let Some(i) = self.enemies.iter().position(|q| q.kind == 0) else {
            return false;
        };
        self.enemies[i] = Foe {
            at,
            delta: (O - at).unit(),
            hp,
            full_hp: hp,
            kind,
            ttl: 0,
            reload: if kind == ELITE {
                40
            } else if kind == BOSS {
                if self.long() {
                    59
                } else {
                    98
                }
            } else {
                60 + id as u16 % 80
            },
            seed: id,
            ..Foe::default()
        };
        self.made = self.made.saturating_add(1);
        if kind == BOSS {
            self.boss_slot = i as u8;
            self.boss_hp = hp;
            self.boss_trail = hp;
            self.boss_parts = 0b11;
            let pod_hp = (hp * 30 / 100).max(120);
            self.part_hp = [pod_hp, pod_hp];
            self.pod_wreck = [PodWreck::default(); 2];
            self.sound(6);
        }
        true
    }
    fn spawn_wave(&mut self) {
        self.wave = self.wave.saturating_add(1);
        self.boss_soon = !self.boss() && self.wave >= self.duration() - 140;
        if self.wave >= self.duration() && !self.boss() {
            let enemy = pt(0., -215.);
            if self.spawn_at(enemy, BOSS) {
                self.spawn = 88;
                self.next_strike = self.next_strike.min(94);
                self.boss_soon = false;
            }
            return;
        }
        if self.long() {
            self.fleet();
            return;
        }
        self.spawn = self.spawn.saturating_sub(1);
        if self.spawn != 0 || self.boss_soon {
            return;
        }
        let a = (self.next() % 10000) as f32 * 0.0006283185;
        let v = if self.made % 3 == 0 {
            self.heading.rot((self.next() % 100) as f32 * 0.017 - 0.84)
        } else {
            circle(a)
        };
        let stage = self.area.min(7);
        let group = if self.boss() {
            4 + stage
        } else {
            6 + stage * 2 + self.wave / 870 + (self.next() % 4)
        };
        let live = self.enemies.iter().filter(|e| e.alive()).count();
        let gap = if self.boss() {
            46
        } else {
            (41 - (stage * 5 + self.wave.min(1700) / 155) as i32 - (self.hard as i32 * 5)).max(18)
                as u16
        };
        self.spawn = gap;
        for n in 0..group.min(FOES.saturating_sub(1 + live) as u32) {
            let s = self.next() % 100;
            let class = if n == 0 && self.wave >= 460 && s < 31 + stage * 3 {
                TANK
            } else if (n == 1 || n == 4 && self.hard) && self.wave > 240 && s < 56 {
                BLIMP
            } else if s < 14 + stage * 3 && self.wave > 135 {
                ACE
            } else {
                DART
            };
            let r = 1.0 + rand(self.rng) * 0.105;
            let spread = if self.wave / 480 % 2 == 0 {
                0.103
            } else {
                0.175
            };
            let dir = v.rot((n as f32 - (group - 1) as f32 * 0.5) * spread);
            let edge = (312. / dir.x.abs().max(0.01)).min(238. / dir.y.abs().max(0.01));
            self.spawn_at(dir * (edge * r), class);
        }
    }
    /// Move everything by the same amount. There is no large map or rebasing
    /// error between a bullet, its target, and a dropped pickup.
    fn steer(&mut self, input: &Input) -> Pt {
        let mut dir = pt(
            (input.key(RIGHT) as i32 - input.key(LEFT) as i32) as f32,
            (input.key(DOWN) as i32 - input.key(UP) as i32) as f32,
        );
        if dir.len2() > 0. {
            dir = dir.unit();
        } else if input.pointer {
            let target = pt(
                (input.mx as f32 - 240.) / crate::coast::CAM_ZOOM,
                (input.my as f32 - crate::coast::CAM_ORIGIN_Y)
                    / (crate::coast::CAM_PITCH * crate::coast::CAM_ZOOM),
            );
            if target.len2() > 20. {
                dir = target * (1. / sqrt(target.len2()).max(46.));
            }
        }
        if dir.len2() > 0.012 {
            let d = dir.unit();
            let a = self.heading.side().dot(d);
            let b = self.heading.dot(d);
            let spin = if b < 0. {
                if a < 0. {
                    -0.235
                } else {
                    0.235
                }
            } else {
                (a * 0.34).clamp(-0.235, 0.235)
            };
            self.heading = self.heading.rot(spin).unit();
            self.bank += (spin * 2.45 - self.bank) * 0.20;
        } else {
            self.bank *= 0.84;
        }
        self.speed =
            self.speed + (dir * (120. + 18. * self.build.rank[DASH] as f32) - self.speed) * 0.185;
        let shift = self.speed * TICK;
        self.sky = self.sky + shift + pt(0.067, -0.134);
        for s in [&mut self.sky.x, &mut self.sky.y] {
            if *s > 61440. {
                *s -= 122880.
            }
            if *s < -61440. {
                *s += 122880.
            }
        }
        shift
    }
    fn enemy_round(&mut self, at: Pt, dir: Pt, speed: f32) {
        let pace = if self.long() {
            1. + self.danger() * 0.047
        } else {
            1.
        };
        if let Some(p) = self.enemy_shots.iter_mut().find(|p| p.ttl == 0) {
            *p = Pellet {
                at,
                v: dir * (speed * TICK * pace),
                ttl: 370,
            }
        }
    }
    fn enemy_fire(&mut self, e: &mut Foe) {
        let aim = (O - e.at).unit();
        let lead = (O
            + self.speed * (0.28 * (sqrt(e.at.len2()) / 90.).min(1.2))
            - e.at)
            .unit();
        let target = if e.kind == ELITE
            || (self.hard || self.threat() >= 3) && matches!(e.kind, ACE | BLIMP)
        {
            lead
        } else {
            aim
        };
        if e.kind == ELITE {
            let n = if self.danger() >= 5. { 2 } else { 1 };
            for j in -n..=n {
                self.enemy_round(e.at, target.rot(j as f32 * 0.34), 86.);
            }
            e.reload = if self.hard { 52 } else { 72 };
        } else if e.kind == BOSS {
            let phase = self.phase();
            let parts = self.boss_parts;
            let n = if e.hp < self.boss_hp / 2 { 2 } else { 1 };
            if phase == 2 {
                // A rotating spiral with wide, clearly visible safe lanes.
                let twist = if parts == 0 { 0.41 } else { 0.27 };
                for j in 0..6 {
                    let d = circle(j as f32 * TAU / 6. + e.volley as f32 * twist);
                    self.enemy_round(e.at + d * 24., d, 70. + 11. * n as f32);
                }
                if parts == 0 && e.volley % 3 == 0 {
                    for j in 0..4 {
                        let d = circle(j as f32 * PI * 0.5 + e.volley as f32 * 0.35);
                        self.enemy_round(e.at + d * 14., d, 99.);
                    }
                }
            } else if phase == 1 {
                for s in [-1., 1.] {
                    let pod = if s < 0. { 0 } else { 1 };
                    if (parts & (1 << pod)) == 0 {
                        continue;
                    }
                    let from = e.at + aim.side() * (s * 33.);
                    for j in -1..=1 {
                        self.enemy_round(
                            from,
                            (O - from).unit().rot(j as f32 * 0.47 + s * 0.11),
                            78. + n as f32 * 8.,
                        );
                    }
                }
                if parts == 0 {
                    for j in [-0.45, -0.15, 0.15, 0.45] {
                        self.enemy_round(e.at + aim * 16., target.rot(j), 90. + n as f32 * 6.);
                    }
                } else if parts != 3 {
                    for j in [-0.14, 0.14] {
                        self.enemy_round(e.at + aim * 16., target.rot(j), 90. + n as f32 * 6.);
                    }
                }
            } else if e.volley % 3 == 0 {
                let amount = 9 + phase * 3 + n * 2;
                for j in 0..amount {
                    let a = TAU * j as f32 / amount as f32 + e.volley as f32 * 0.23;
                    self.enemy_round(e.at, circle(a), 64. + 10. * phase as f32)
                }
            } else {
                for wing in -1i32..=1 {
                    if wing == 0 && phase == 0 {
                        continue;
                    }
                    let pod = if wing < 0 { 0 } else { 1 };
                    if wing != 0 && (parts & (1 << pod)) == 0 {
                        continue;
                    }
                    self.enemy_round(
                        e.at + aim.side() * (wing as f32 * 18.),
                        target.rot(wing as f32 * 0.24),
                        95. + (phase * 9) as f32,
                    );
                    if phase == 2 {
                        self.enemy_round(e.at, aim.rot(wing as f32 * 0.42 + 0.12), 72.)
                    }
                }
                if parts != 3 {
                    for s in [-0.16, 0.16] {
                        self.enemy_round(e.at + aim * 14., target.rot(s), 101.);
                    }
                }
                if parts == 0 && e.volley % 2 == 0 {
                    for j in 0..6 {
                        let a = TAU * j as f32 / 6. - e.volley as f32 * 0.37;
                        self.enemy_round(e.at, circle(a), 74.);
                    }
                }
            }
            e.reload = if phase == 2 {
                if self.hard {
                    16
                } else {
                    23
                }
            } else if self.hard {
                36
            } else {
                48
            };
        } else {
            if e.kind == TANK {
                for s in [-0.21, 0.21] {
                    self.enemy_round(e.at, target.rot(s), 76.)
                }
            } else {
                let spd = 76. + self.phase() as f32 * 6. + if e.kind == ACE { 14. } else { 0. };
                self.enemy_round(e.at, target, spd);
            }
            e.reload = if self.hard { 84 } else { 116 };
        }
        if self.long() && e.kind == BOSS {
            let level = self.threat().min(10);
            if level >= 4 && e.volley % 3 == 1 {
                for j in -1..=1 {
                    self.enemy_round(e.at + aim * 24., aim.rot(j as f32 * 0.29), 102.);
                }
            }
            if (self.final_area() || level >= 7) && e.hp < self.boss_hp / 2 && e.volley % 3 == 0 {
                for j in 0..10 {
                    self.enemy_round(
                        e.at,
                        circle(j as f32 * TAU / 10. + e.volley as f32 * 0.19),
                        65.,
                    );
                }
            }
            e.reload = (e.reload * (36 - level as u16) / 36).max(14);
        }
        e.volley = e.volley.wrapping_add(1);
    }
    fn advance_enemies(&mut self, motion: Pt) {
        let scale = (1.
            + (if self.long() {
                self.danger() * 0.092
            } else {
                self.area as f32 * 0.092
            })
            .min(0.91))
            * if self.hard {
                if self.long() && self.danger() < 1.5 {
                    1.05
                } else {
                    1.20
                }
            } else {
                1.
            }
            * if self.build.rank[SLOW] > 0 { 0.70 } else { 1. }
            * if self.still_ticks > 75 { 1.32 } else { 1. };
        for i in 0..FOES {
            let mut e = self.enemies[i];
            if !e.alive() {
                continue;
            }
            e.ttl = e.ttl.wrapping_add(1);
            e.flash = e.flash.saturating_sub(1);
            e.freeze = e.freeze.saturating_sub(1);
            e.blade_lock = e.blade_lock.saturating_sub(1);
            e.at = e.at - motion;
            let d2 = e.at.len2();
            if d2 > sq(430.) && e.kind != BOSS {
                // Recycle distant pursuers ahead of a travelling plane.
                let u = self
                    .heading
                    .rot(signed(e.seed as u32 + e.ttl as u32) * 1.45);
                e.at = u * (318. / u.x.abs().max(0.01)).min(242. / u.y.abs().max(0.01));
            }
            let axis = (O - e.at).unit();
            let side = axis.side();
            let phase = self.ticks as f32 * 0.044 + e.seed as f32 * 3.11;
            let v = match e.kind {
                DART => axis * (42. + e.seed as f32 * 0.062) + side * (sin(phase) * 9.),
                BLIMP => axis * ((sqrt(d2) - 102.) * 1.25).clamp(-26., 42.) + side * 19.,
                ELITE => {
                    axis * ((sqrt(d2) - 86.) * 1.4).clamp(-45., 108.)
                        + side * (52. * sin(phase * 0.6))
                }
                TANK => axis * 30.,
                ACE => axis * 82. + side * (sin(phase * 1.75) * 42.),
                _ => {
                    axis * ((sqrt(d2) - 95.) * 2.7).clamp(-62., 168.)
                        + side
                            * match self.phase() {
                                1 => 61. * sin(e.ttl as f32 * 0.035),
                                2 => 45. + 16. * sin(phase * 0.87),
                                _ => 27. + 11. * sin(phase * 0.40),
                            }
                }
            };
            let mut speed = if e.kind == BOSS { 1. } else { scale };
            if e.freeze > 0 {
                speed *= if e.kind == BOSS { 0.70 } else { 0.045 };
            }
            // Neighbor repulsion keeps silhouettes legible without a spatial grid.
            let mut repel = O;
            if d2 < sq(245.) {
                for j in 0..FOES {
                    if j == i {
                        continue;
                    }
                    let other = &self.enemies[j];
                    if !other.alive() {
                        continue;
                    }
                    let diff = e.at - other.at;
                    if diff.x.abs() > 39. || diff.y.abs() > 39. {
                        continue;
                    }
                    let min = e.radius() + other.radius() + 1.8;
                    let n = diff.len2();
                    if n < min * min {
                        repel = repel + diff * ((min * min - n) / (min * min) * 2.1);
                    }
                }
            }
            let delta = (v + repel) * speed;
            if delta.len2() > 1. {
                e.delta = delta.unit();
            }
            e.at = e.at + delta * TICK;
            if matches!(e.kind, BLIMP | TANK | ACE | BOSS | ELITE)
                && (e.freeze == 0 || self.long() && (e.kind == BOSS || e.kind == ELITE))
                && d2 < sq(235.)
            {
                e.reload = e.reload.saturating_sub(1);
                if e.reload == 0 {
                    self.enemy_fire(&mut e);
                }
            }
            if e.at.len2() < sq(e.radius() + 5.5) && self.shield == 0 {
                if !matches!(e.kind, BOSS | ELITE) {
                    e.hp = 0;
                }
                e.at = e.at - axis * 17.;
                self.take_hit();
            }
            self.enemies[i] = e;
        }
        let slow = if self.build.rank[SLOW] != 0 { 0.5 } else { 1. };
        for i in 0..BULLETS {
            let p = &mut self.enemy_shots[i];
            if p.ttl == 0 {
                continue;
            }
            p.at = p.at + p.v * slow - motion;
            p.ttl -= 1;
            if p.at.len2() > sq(420.) {
                p.ttl = 0;
            } else if p.at.len2() < sq(9.) {
                p.ttl = 0;
                self.take_hit()
            }
        }
    }
    fn clear_pellets(&mut self, r: f32) {
        self.clear_cluster(O, r)
    }
    fn clear_cluster(&mut self, at: Pt, r: f32) {
        for p in &mut self.enemy_shots {
            if (p.at - at).len2() < r * r {
                p.ttl = 0;
            }
        }
    }
    fn take_hit(&mut self) {
        self.take_hit_dmg(1);
    }
    fn take_hit_dmg(&mut self, dmg: u16) {
        if self.shield != 0 || self.hp == 0 {
            return;
        }
        self.hp = self.hp.saturating_sub(dmg);
        self.wounds = self.wounds.saturating_add(1);
        self.shield = if self.hard { 64 } else { 80 } + self.build.rank[DASH] as u16 * 16;
        self.flash = 14;
        self.sound(3);
        self.hit_stop(2, 1.9, self.heading * (-1.));
        self.clear_pellets(64.);
        if self.hp == 0 && self.build.rank[PHOENIX] != 0 && !self.build.revived {
            self.build.revived = true;
            self.hp = self.max_hp;
            self.shield = 185;
            self.nova();
            self.spark(O, K_REVIVE, 56, 26);
            self.message(K_REVIVE, 93);
        }
    }
    pub fn nova(&mut self) {
        self.pulse = 37;
        self.nova_count = self.nova_count.saturating_add(1);
        self.shield = self.shield.max(if self.build.rank[REACTOR] > 0 {
            120
        } else {
            54
        });
        self.clear_pellets(520.);
        self.vacuum = 108;
        let base = (120. + 35. * self.area.min(10) as f32) * self.power();
        for q in &mut self.enemies {
            if q.alive() && q.at.x.abs() < 315. && q.at.y.abs() < 240. {
                q.hp -= base as i32;
                q.flash = 6;
                if q.kind == BOSS {
                    q.freeze = 18
                }
            }
        }
        self.spark(O, K_PULSE, 126, 31);
        self.sound(5);
        self.hit_stop(2, 2.55, pt(0., 1.));
    }
    pub fn activate(&mut self) {
        if self.energy >= 100 && self.pulse == 0 && self.nova_lock == 0 {
            self.nova_lock = if self.long() {
                if self.hard {
                    282
                } else {
                    191
                }
            } else {
                0
            };
            self.energy = 0;
            self.nova();
        }
    }
    fn target(&self, at: Pt, skip: &[u8], max: f32) -> Option<usize> {
        let mut d2 = max * max;
        let mut best = None;
        for (i, e) in self.enemies.iter().enumerate() {
            if !e.alive() || skip.contains(&(i as u8)) {
                continue;
            }
            let visible = sq(e.at.x / 175.) + sq(e.at.y / 128.);
            if visible > 1.0 && e.kind != BOSS {
                continue;
            }
            let cost = (e.at - at).len2();
            if cost < d2 {
                d2 = cost;
                best = Some(i)
            }
        }
        best
    }
    fn wear_boss_pods(&mut self, boss_idx: usize, dmg: i32) {
        if dmg <= 0 || self.boss_parts == 0 {
            return;
        }
        let e = self.enemies[boss_idx];
        if !e.alive() || e.kind != BOSS {
            return;
        }
        let d = (O - e.at).unit();
        let u = d.side();
        let pref = if self.speed.len2() > 1. {
            if self.speed.dot(u) < 0. {
                0
            } else {
                1
            }
        } else {
            (self.ticks as usize) & 1
        };
        if self.boss_parts == 0b11 {
            self.part_hp[pref] -= (dmg * 70 / 100).max(1);
            self.part_hp[pref ^ 1] -= (dmg * 30 / 100).max(1);
        } else {
            let pod = if self.boss_parts & 1 != 0 { 0 } else { 1 };
            self.part_hp[pod] -= (dmg * 85 / 100).max(1);
        }
        for pod in 0..2 {
            if (self.boss_parts & (1 << pod)) != 0 && self.part_hp[pod] <= 0 {
                self.break_boss_pod(boss_idx, pod);
            }
        }
    }
    fn break_boss_pod(&mut self, boss_idx: usize, pod: usize) {
        self.boss_parts &= !(1 << pod);
        self.parts_broken = self.parts_broken.saturating_add(1);
        let e = self.enemies[boss_idx];
        let d = (O - e.at).unit();
        let u = d.side();
        let sign = if pod == 0 { -1. } else { 1. };
        let pod_pos = e.at + u * (sign * 34.);
        self.pod_wreck[pod] = PodWreck {
            at: pod_pos,
            side: u,
            forward: d,
            sign: if pod == 0 { -1 } else { 1 },
            phase: self.phase() as u8,
            life: POD_BREAK_TIME,
        };
        self.burst(pod_pos, K_SHATTER, 72, 22);
        self.hit_stop(4, 3.8, (pod_pos - O).unit());
        self.sound(7);
        self.sound(12);
        self.clear_cluster(pod_pos, 72.);
        self.score += 500;
        self.energy = (self.energy + 8).min(100);
        let note = if self.boss_parts == 0 {
            K_POD_ALL
        } else if pod == 0 {
            K_POD_LEFT
        } else {
            K_POD_RIGHT
        };
        self.message(note, 90);
    }
    fn damage(&mut self, i: usize, damage: i32) {
        let crit = self.hit_count % 10 == 9;
        let e = &mut self.enemies[i];
        if !e.alive() {
            return;
        }
        let damage = if e.freeze != 0 && self.build.path[ICE] == 2 && self.build.rank[ICE] >= 6 {
            damage * 3 / 2
        } else {
            damage
        };
        e.hp -= if crit { damage * 2 } else { damage };
        if e.flash == 0 {
            e.flash = if e.kind == BOSS { 4 } else { 6 };
        }
        if e.kind != BOSS {
            e.at = e.at + e.at.unit() * if crit { 4.7 } else { 1.95 };
        }
        let at = e.at;
        if crit {
            self.burst(at, K_CRIT, (damage * 2).min(65535) as u16, 23);
            self.sound(12);
        } else {
            self.sound(11);
        }
        self.hit_count = self.hit_count.saturating_add(1);
    }
    fn blast(&mut self, at: Pt, r: f32, damage: i32) {
        for e in &mut self.enemies {
            if e.alive() && (e.at - at).len2() < sq(r + e.radius() * 0.4) {
                e.hp -= damage;
                e.flash = 5;
                if e.kind != BOSS {
                    e.at = e.at + (e.at - at).unit() * 4.4;
                }
            }
        }
    }
    fn launch(&mut self, at: Pt, dir: Pt, kind: u8, target: usize, dmg: u16, extra: u8) {
        // Dense late volleys may fill the pool. Recycle departing rounds
        // first and allow a missile to displace an old low-priority shard.
        let slot = self.shots.iter().position(|q| q.time == 0).or_else(|| {
            if kind == SCOUT {
                return None;
            }
            self.shots
                .iter()
                .position(|q| q.kind != MISSILE && q.at.len2() > sq(196.) && q.at.dot(q.v) > 0.)
                .or_else(|| {
                    if kind == MISSILE || kind == REFLECT {
                        self.shots
                            .iter()
                            .position(|q| matches!(q.kind, SCOUT | DRONE | PETAL) && q.time < 46)
                    } else {
                        None
                    }
                })
        });
        if let Some(slot) = slot {
            let q = &mut self.shots[slot];
            *q = Round {
                at,
                v: dir,
                kind,
                target: target as u8,
                damage: dmg,
                time: if kind == MISSILE { 80 } else { 55 },
                extra,
                last: NONE,
            };
            self.launch_count = self.launch_count.saturating_add(1)
        }
    }
    fn loop_weapons(&mut self, motion: Pt) {
        if self.echo_ice != 0 {
            self.echo_ice -= 1;
            if self.echo_ice == 0 {
                self.freeze_at(O, 158, 65, (36. * self.power()) as i32);
                self.sound(2);
            }
        }
        let mut nearest = None;
        for id in [GUN, ROCKET, ARC, WING, ICE] {
            let rank = self.build.rank[id];
            if rank == 0 {
                continue;
            }
            self.cd[id] = self.cd[id].saturating_sub(1);
            if self.cd[id] != 0 {
                continue;
            }
            let target = match nearest {
                Some(i) => i,
                None => match self.target(O, &[], 244.) {
                    Some(i) => {
                        nearest = Some(i);
                        i
                    }
                    None => break,
                },
            };
            let rate = (1. + self.build.rank[RAPID] as f32 * 0.25)
                * if self.frenzy > 0 { 1.6 } else { 1. };
            let base = match id {
                GUN => 9.,
                ROCKET => 42.,
                ARC => 19.,
                WING => 26. - 4. * rank.min(3) as f32,
                ICE if self.build.path[ICE] == 2 => 67.,
                _ => 180. - 28. * rank.min(3) as f32,
            };
            self.cd[id] = round(base / rate).max(5) as u16;
            self.fire(id, rank, target);
        }
        if self.build.rank[BLADE] != 0 {
            self.spin_blades();
            if self.relays[BLADE].wait == 0 && self.build.rank[BLADE] >= 2 {
                if let Some(i) = self.target(O, &[], 244.) {
                    let d = self.enemies[i].at.unit();
                    let mut source = self.blade(0);
                    for k in 1..self.blade_count() {
                        let at = self.blade(k);
                        if at.dot(d) > source.dot(d) {
                            source = at;
                        }
                    }
                    self.relay(BLADE, source);
                }
            }
        }
        for k in 0..SHOTS {
            let mut q = self.shots[k];
            if q.time == 0 {
                continue;
            }
            q.time -= 1;
            q.at = q.at - motion;
            let missile = q.kind == MISSILE;
            let homing = missile
                || q.kind == REFLECT
                || (q.kind == NORMAL && self.build.path[GUN] == 2 && self.build.rank[GUN] >= 5)
                || (q.kind == DRONE && self.build.path[WING] == 1 && self.build.rank[WING] >= 6);
            let hunter = missile && self.build.path[ROCKET] == 2 && self.build.rank[ROCKET] >= 5;
            if homing && !self.enemies[q.target as usize].alive() {
                q.target = self
                    .target(q.at, &[q.last], 255.)
                    .unwrap_or(q.target as usize) as u8;
            }
            if (homing || q.extra == 0 && q.last == NONE)
                && self.enemies[q.target as usize].alive()
                && q.target != q.last
            {
                let dest = (self.enemies[q.target as usize].at - q.at).unit();
                let turn = if hunter {
                    0.4
                } else if missile {
                    0.26
                } else if homing {
                    0.16
                } else {
                    0.073
                };
                q.v = (q.v * (1. - turn) + dest * turn).unit();
            }
            q.at = q.at
                + q.v
                    * if hunter {
                        5.7
                    } else if missile {
                        4.0
                    } else {
                        6.1
                    };
            if q.at.len2() > sq(352.) {
                q.time = 0;
            }
            for i in 0..FOES {
                let e = self.enemies[i];
                if !e.alive() || i == q.last as usize || (q.at - e.at).len2() > sq(e.radius() + 2.8)
                {
                    continue;
                }
                if missile {
                    self.detonate(&q, i);
                    self.relay(ROCKET, q.at);
                    q.time = 0;
                } else {
                    let boost = e.armored()
                        && ((q.kind == NORMAL && self.build.path[GUN] == 2)
                            || (q.kind == DRONE
                                && self.build.path[WING] == 2
                                && self.build.rank[WING] >= 6));
                    let dmg = q.damage as i32;
                    self.damage(i, if boost { dmg * 8 / 5 } else { dmg });
                    if q.kind == NORMAL {
                        self.relay(GUN, q.at);
                    }
                    if q.kind == NORMAL && self.build.finish[GUN] == 2 {
                        self.blast(q.at, 20., dmg / 2);
                        if k % 3 == 0 {
                            self.spark(q.at, K_BIG, 18, 12);
                        }
                    }
                    if q.extra == 0 {
                        q.time = 0;
                    } else {
                        q.last = i as u8;
                        q.extra -= 1;
                    }
                    if k % 3 == 0 {
                        self.spark(q.at, K_HIT, 5, 6);
                    }
                }
                break;
            }
            self.shots[k] = q;
        }
    }

    fn drop_gem(&mut self, at: Pt, kind: u8, value: u16) {
        if let Some(g) = self.gems.iter_mut().find(|g| g.kind == 0) {
            *g = Gem {
                at,
                kind,
                value,
                age: 0,
                pulled: false,
            }
        } else {
            // Merge the oldest pickup into the plane rather than spilling memory.
            let i = self
                .gems
                .iter()
                .enumerate()
                .max_by_key(|(_, g)| g.age)
                .unwrap()
                .0;
            self.absorb(self.gems[i]);
            self.gems[i] = Gem {
                at,
                kind,
                value,
                age: 0,
                pulled: false,
            };
        }
    }
    fn absorb(&mut self, g: Gem) {
        if self.loot_count % 5 == 0 {
            self.sound(13);
        }
        self.loot_count = self.loot_count.saturating_add(1);
        self.xp = self.xp.saturating_add(g.value);
        if g.kind == REPAIR_ORB && self.hp > 0 {
            self.hp = (self.hp
                + if self.long() && self.hard && self.danger() > 5. {
                    1
                } else {
                    2
                })
            .min(self.max_hp);
            self.spark(O, K_HEAL, 26, 24);
            self.sound(4);
        } else if g.kind == MAGNET_ORB {
            self.vacuum = 87;
            self.spark(O, K_LOOT, 56, 22);
        } else if g.kind == NANO {
            self.energy = (self.energy + 25).min(100);
        }
    }
    fn pickups(&mut self, motion: Pt) {
        let radius = 92. + self.build.rank[MAGNET] as f32 * 45.;
        for i in 0..LOOT {
            let g = &mut self.gems[i];
            if g.kind == 0 {
                continue;
            }
            g.at = g.at - motion;
            g.age = g.age.saturating_add(1);
            let n = g.at.len2();
            if self.vacuum > 0 || n < sq(radius) || g.age >= 195 || n > sq(295.) {
                g.pulled = true
            }
            if g.pulled && g.age > 6 {
                let speed = if self.vacuum > 0 {
                    11.
                } else {
                    6.3 + (g.age.min(90) as f32) * 0.024
                };
                if n < sq(13.) {
                    let saved = *g;
                    g.kind = 0;
                    self.absorb(saved);
                } else {
                    g.at = g.at - g.at.unit() * speed;
                }
            }
        }
    }
    fn harvest(&mut self) {
        let mut killed = 0;
        for i in 0..FOES {
            let e = self.enemies[i];
            if e.kind == 0 || e.hp > 0 {
                continue;
            }
            self.enemies[i].kind = 0;
            self.kills = self.kills.saturating_add(1);
            killed += 1;
            let boss = e.kind == BOSS;
            let value = match e.kind {
                ELITE => 9,
                BOSS => 7,
                TANK => 3,
                BLIMP => 2,
                _ => 1,
            };
            self.combo = self.combo.saturating_add(1);
            self.high = self.high.max(self.combo);
            self.chain = 151;
            let inc = if e.kind == ELITE {
                self.elites = self.elites.saturating_add(1);
                self.spark(e.at, K_LIGHT, 56, 28);
                self.hit_stop(2, 2.1, e.at.unit());
                self.sound(10);
                self.energy = 100;
                1250
            } else if boss {
                3000
            } else {
                (20 + self.combo.min(80) as u32) * value
            };
            self.score = self.score.saturating_add(inc);
            self.energy =
                (self.energy + (if self.build.rank[REACTOR] != 0 { 4 } else { 2 })).min(100);
            let luck = self.next() % 100;
            let kind = if self.hp < self.max_hp
                && (if self.hard {
                    self.kills
                        % (if self.long() {
                            if self.area == 0 {
                                190
                            } else {
                                360 + self.threat() * 85
                            }
                        } else {
                            177
                        })
                        == 0
                } else {
                    if self.long() {
                        self.kills % (125 + self.threat() * 28) == 0
                    } else {
                        self.kills % 140 == 0
                    }
                }) {
                REPAIR_ORB
            } else if luck == 8 || self.kills % 37 == 0 {
                MAGNET_ORB
            } else if luck == 13 {
                NANO
            } else {
                GOLD_ORB
            };
            if self.kills % 3 == 1 || kind != GOLD_ORB || boss || matches!(e.kind, TANK | ELITE) {
                self.drop_gem(e.at, kind, value as u16);
            }
            if e.kind == ELITE {
                self.drop_gem(e.at + pt(8., -6.), REPAIR_ORB, 6);
            }
            self.spark(
                e.at,
                if boss { K_BIG } else { K_BOOM },
                if boss {
                    78
                } else if e.kind == TANK {
                    26
                } else {
                    16
                },
                if boss { 48 } else { 20 },
            );
            if e.freeze > 0 && self.build.path[ICE] == 1 && self.build.rank[ICE] >= 6 {
                self.blast(e.at, 33., (32. * self.power()) as i32);
                self.spark(e.at, K_FROST, 32, 14);
            }
            if self.build.rank[BLOOM] > 0 {
                let rank = self.build.rank[BLOOM];
                self.blast(
                    e.at,
                    if rank > 1 { 35. } else { 26. },
                    (9. * rank as f32 * self.power()) as i32,
                );
                self.spark(e.at, K_BIG, if rank > 1 { 32 } else { 22 }, 15)
            }
            if self.kills % 8 == 0 && self.build.rank[STORM] != 0 {
                let target = self
                    .enemies
                    .iter()
                    .filter(|e| e.alive() && e.at.len2() < sq(165.))
                    .max_by_key(|e| e.hp);
                if let Some(at) = target.map(|e| e.at) {
                    self.lightning(at - pt(16., 320.), at, 5);
                    self.blast(at, 53., (88. * self.power()) as i32);
                    self.spark(at, K_LIGHT, 53, 24);
                }
            }
            if boss {
                self.bosses += 1;
                self.boss_slot = NONE;
                self.boss_parts = 0;
                self.part_hp = [0, 0];
                self.energy = 100;
                if self.hp > 0 {
                    self.heal(2);
                }
                if self.long() {
                    self.build.rerolls = (self.build.rerolls + 1).min(5);
                    self.strike = Strike::default();
                    self.next_strike = 9 * 60;
                    self.echo_ice = 0;
                    self.nova_lock = 0;
                }
                self.shield = self.shield.max(155);
                self.vacuum = 132;
                self.clear_pellets(500.);
                self.fog = 90;
                self.spawn = 50;
                self.wave = 0;
                // Consistent finale: clear leftovers without awarding phantom
                // kills. No projectiles remain suspended in the victory shot.
                for q in &mut self.shots {
                    q.time = 0;
                }
                for j in 0..FOES {
                    let smaller = self.enemies[j];
                    if smaller.alive() {
                        self.enemies[j].kind = 0;
                        self.spark(smaller.at, K_BOOM, 17, 22);
                        self.drop_gem(smaller.at, GOLD_ORB, 1);
                    }
                }
                self.wreck = Wreck {
                    at: e.at,
                    forward: (O - e.at).unit(),
                    phase: self.phase(),
                    life: BREAKUP_TIME,
                };
                self.sound(8);
                self.hit_stop(4, 3.6, (O - e.at).unit());
                if self.bosses == self.legs() {
                    self.finish = 80;
                } else {
                    self.area += 1;
                    self.boss_loot = true;
                }
            }
        }
        if killed > 0 {
            self.sound(7);
            if self.frenzy == 0 {
                self.heat = self.heat.saturating_add(killed);
                if self.heat >= 80 && self.finish == 0 {
                    self.heat = 0;
                    self.frenzy = 168;
                    self.frenzies = self.frenzies.saturating_add(1);
                    self.vacuum = 42;
                    self.sound(10);
                    self.spark(O, K_LIGHT, 65, 26);
                    self.hit_stop(1, 1.5, pt(0., -1.));
                }
            }
            self.popped = self.popped.saturating_add(killed);
            if killed >= 4 || self.popped >= 10 {
                if self.popped >= 10 {
                    self.ticker = 44;
                    self.volley_count = self.popped;
                    self.popped = 0;
                }
                self.hit_stop(1, 1.45, circle((self.ticks % 23) as f32 * 0.67));
            }
        }
    }
    fn heal(&mut self, amount: u16) {
        self.hp = (self.hp + amount).min(self.max_hp);
    }
    fn recommend(&self) -> usize {
        let mut best = 0;
        let mut weight = 0;
        for (i, &v) in self.build.cards.iter().enumerate() {
            let id = v as usize;
            let rank = self.build.next_rank(id);
            let priority = if self.build.rare && (BASE..LIMIT).contains(&id) {
                match id {
                    PHOENIX if self.hard && self.hp < 3 => 138,
                    CLONE | STORM => 133,
                    ECHO => 130,
                    _ => 125,
                }
            } else if self.long() && id == ARMOR && self.hard && self.hp <= 3 {
                115
            } else if id < WEAPONS && (rank == 4 || rank == 7) {
                106
            } else if self.build.catalyst(id) {
                104
            } else if id < WEAPONS && rank == 3 {
                101
            } else if id == PHOENIX && self.hard && self.hp < 3 {
                100
            } else if id == CLONE || id == STORM {
                99
            } else if id == ARC || id == ROCKET || id == GUN {
                83
            } else if id == FURY {
                58
            } else if id < WEAPONS {
                68
            } else if id == ARMOR && self.hp < 3 {
                94
            } else if matches!(id, RAPID | BLOOM | POWER) {
                64
            } else {
                33
            };
            if priority > weight {
                weight = priority;
                best = i;
            }
        }
        best
    }
    pub fn draft(&mut self, rare: bool) {
        self.build.offer(&mut self.draft_rng, rare, false);
        self.build.cursor = self.recommend();
        if !self.build.rare {
            if let Some(weapon) = self.priority_weapon() {
                let cards = &mut self.build.cards;
                if let Some(i) = cards.iter().position(|&v| v == weapon as u8) {
                    cards.swap(0, i);
                } else {
                    cards[0] = weapon as u8;
                }
                self.build.cursor = 0;
            }
        }
        self.sound(9);
    }
    pub fn reroll(&mut self) {
        if self.build.rerolls > 0 {
            self.build.offer(&mut self.draft_rng, self.build.rare, true);
            self.build.cursor = self.recommend();
        }
    }
    /// A fork belongs to this upgrade. Returning to the three offers is free.
    pub fn choose(&mut self, index: usize) -> bool {
        let pending = self.build.pending_id();
        let id = pending.unwrap_or(self.build.cards[index] as usize);
        let step = self.build.next_rank(id);
        if matches!(step, 4 | 7) {
            let plan = self.build.preferred_fork(id, self.plans[id]);
            let decision = if pending.is_some() {
                if index > 1 {
                    return false;
                }
                index
            } else if self.auto {
                plan.unwrap_or_else(|| {
                    (hash(self.draft_rng ^ (id as u32 * 71) ^ step as u32) & 1) as usize
                })
            } else {
                self.build.pending = index as u8 + 1;
                self.build.cursor = plan.unwrap_or(0);
                self.sound(9);
                return false;
            };
            if step == 4 {
                self.build.path[id] = decision as u8 + 1;
            } else {
                self.build.finish[id] = (self.build.path[id] - 1) * 2 + decision as u8 + 1;
            }
        }
        self.build.pending = 0;
        if self.build.catalyst(id) {
            self.sync = id as u8;
            self.sync_time = 119;
            self.energy = 100;
            self.hit_stop(2, 1.5, pt(0., 1.));
        }
        if id < LIMIT {
            self.build.rank[id] = (self.build.rank[id] + 1).min(cap(id))
        }
        match id {
            ARMOR => {
                self.max_hp += 2;
                self.heal(3);
            }
            MAGNET => {
                self.vacuum = 90;
            }
            CLONE => {
                self.build.rank[WING] = self.build.rank[WING].max(1);
            }
            PATCH => {
                self.hp = self.max_hp;
                self.clear_pellets(100.);
            }
            RELOAD => {
                self.energy = 100;
                self.shield = 120;
            }
            FURY => {
                self.build.bonus = self.build.bonus.saturating_add(1).min(60);
            }
            _ => {}
        }
        if id < WEAPONS {
            self.cd[id] = 0
        }
        self.level_wait = if self.long() {
            (300 + self.build.level.min(24) * 20).max(330)
        } else if self.auto {
            255
        } else {
            360
        };
        self.shield = self.shield.max(63);
        self.item = id as u8;
        let awake = id < WEAPONS && matches!(self.build.rank[id], 3 | 4 | 7);
        self.message(if awake { K_AWAKEN } else { K_LEVEL }, 88);
        self.spark(O, if awake { K_AWAKEN } else { K_LEVEL }, 46, 24);
        if awake {
            self.vacuum = 65;
            self.energy = 100;
        }
        self.sound(10);
        true
    }
    pub fn after_clear(&mut self) {
        self.area = self.legs();
        self.wave = 0;
        self.fog = 80;
        self.boss_loot = true;
        self.hp = self.max_hp;
        self.vacuum = 160;
        self.shield = 195;
        self.spawn = 35;
    }
    fn settle(&mut self) -> u8 {
        let slot = self.score_slot();
        self.best[slot] = self.best[slot].max(self.score);
        if self.hp == 0 {
            return LOST;
        }
        if self.finish > 0 {
            self.finish -= 1;
            return if self.finish == 0 { CLEAR } else { PLAY };
        }
        let need = self.need();
        if self.fog > 0 || self.boss_soon || self.boss() || self.stop != 0 {
            return PLAY;
        }
        if self.boss_loot {
            self.boss_loot = false;
            self.draft(true);
        } else if self.level_wait == 0 && self.xp >= need {
            self.xp -= need;
            self.build.level = self.build.level.saturating_add(1);
            self.draft(self.build.level % if self.long() { 8 } else { 5 } == 0);
        } else {
            return PLAY;
        }
        if self.auto {
            self.choose(self.build.cursor);
            PLAY
        } else {
            CHOICE
        }
    }
    pub fn tick(&mut self, input: &Input) -> u8 {
        if self.stop > 0 {
            self.stop -= 1;
            return PLAY;
        }
        self.delay = self.delay.saturating_sub(1);
        self.nova_lock = self.nova_lock.saturating_sub(1);
        self.sync_time = self.sync_time.saturating_sub(1);
        self.feedback = self.feedback.saturating_sub(1);
        self.evaded = self.evaded.saturating_sub(1);
        for t in &mut self.relays {
            t.wait = t.wait.saturating_sub(1);
        }
        self.frenzy = self.frenzy.saturating_sub(1);
        self.ticker = self.ticker.saturating_sub(1);
        self.recoil = self.recoil * 0.61;
        self.burst_power *= 0.732;
        self.screen = self.burst_dir * (self.burst_power * cos(self.ticks as f32 * 2.5));
        if self.ticks % 42 == 0 {
            self.popped = 0;
        }
        self.ticks = self.ticks.wrapping_add(1);
        self.note_time = self.note_time.saturating_sub(1);
        self.shield = self.shield.saturating_sub(1);
        self.flash = self.flash.saturating_sub(1);
        self.pulse = self.pulse.saturating_sub(1);
        self.vacuum = self.vacuum.saturating_sub(1);
        self.fog = self.fog.saturating_sub(1);
        self.level_wait = self.level_wait.saturating_sub(1);
        self.chain = self.chain.saturating_sub(1);
        if self.chain == 0 {
            self.combo = 0;
        }
        if self.ticks % 40 == 0 {
            self.energy = (self.energy + 1).min(100)
        }
        let shift = self.steer(input);
        if self.speed.len2() < 320. {
            self.still_ticks = self.still_ticks.saturating_add(1).min(600);
        } else {
            self.still_ticks = self.still_ticks.saturating_sub(3);
        }
        if self.wreck.life != 0 {
            self.wreck.life -= 1;
            self.wreck.at = self.wreck.at - shift;
            if self.wreck.life == BREAKUP_TIME - CORE_DELAY {
                self.sound(14);
            }
        }
        for w in &mut self.pod_wreck {
            if w.life != 0 {
                w.life -= 1;
                w.at = w.at - shift;
            }
        }
        for s in &mut self.sparks {
            if s.age < s.duration {
                s.age += 1;
                s.at = s.at - shift;
            }
        }
        for b in &mut self.arcs {
            if b.ttl != 0 {
                b.ttl -= 1;
                b.a = b.a - shift;
                b.b = b.b - shift;
            }
        }
        if self.finish == 0 {
            if self.fog == 0 {
                self.spawn_wave()
            }
            let boss_before = if self.boss() {
                self.enemies[self.boss_slot as usize].hp
            } else {
                0
            };
            self.advance_enemies(shift);
            self.strikes(shift);
            if input.key(BOOST)
                || (self.auto
                    && (self.boss()
                        || self
                            .enemies
                            .iter()
                            .filter(|q| q.alive() && q.at.len2() < sq(148.))
                            .count()
                            >= 18))
            {
                self.activate();
            }
            self.loop_weapons(shift);
            if self.boss() {
                if !self.hard
                    && self.wave >= self.support()
                    && (self.wave - self.support()) % 90 == 0
                {
                    // Rescue airstrike for defensive builds. Thriving builds
                    // normally finish the encounter before this point.
                    let slot = self.boss_slot as usize;
                    let center = self.enemies[slot].at;
                    for i in 0..3 {
                        self.lightning(center + pt(-72. + 72. * i as f32, -230.), center, 5);
                    }
                    self.spark(center, K_LIGHT, 68, 24);
                    self.damage(slot, self.boss_hp / 4);
                    self.sound(5);
                    self.energy = 100;
                    self.shield = self.shield.max(42);
                }
                let min_frames = if self.long() {
                    375 + 44 * self.threat() + 180 * self.final_area() as u32
                } else {
                    240
                };
                let foe = &mut self.enemies[self.boss_slot as usize];
                // Spread burst damage over a short interval. Every point is
                // credited, including a full-screen blast at first contact.
                self.salvo = self
                    .salvo
                    .saturating_add((boss_before - foe.hp).max(0) as u32);
                let limit = ((self.boss_hp as u32 + min_frames - 1) / min_frames).max(1);
                let apply = self.salvo.min(limit);
                foe.hp = boss_before - apply as i32;
                self.salvo -= apply;
                let trail = (self.boss_trail - foe.hp).max(0);
                self.boss_trail -= ((trail + 11) / 12).min(trail);
                let alive = foe.hp > 0;
                if !alive {
                    self.salvo = 0;
                } else if apply > 0 {
                    let slot = self.boss_slot as usize;
                    self.wear_boss_pods(slot, apply as i32);
                }
            }
            self.harvest();
        }
        self.pickups(shift);
        self.settle()
    }
}
