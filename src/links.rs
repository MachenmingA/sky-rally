//! A weapon supplies a trigger location and a payload. Each trigger draws
//! one eligible payload, optionally pinned by the player. Payloads never
//! dispatch another trigger, so even a cycle of pins has bounded cost.
use super::*;

pub const PAIRING: u8 = 8;
pub const PARTNERS: u32 = 1 << 27;
pub const SOURCE: u32 = 1 << 28;
pub const LINK_LEVEL: u8 = 2;
// Payload copy and combat logic share the same branch index. This keeps
// each addition linear in weapon count, independent of the other sources.
pub const MODS: [[&str; 2]; WEAPONS] = [
    ["环射增加四发", "追加穿甲光束"],
    ["扩大爆炸范围", "追击重甲目标"],
    ["多串联两架", "追加落雷"],
    ["扩大切割范围", "扩大拦截范围"],
    ["召唤四翼齐射", "追击远处强敌"],
    ["延长冻结时间", "缩短联动间隔"],
];
pub const TRIGGERS: [&str; WEAPONS] = [
    "弹丸命中",
    "导弹引爆",
    "电弧放电",
    "飞刃环绕",
    "僚机齐射",
    "冰环扩散",
];
pub const PAYLOADS: [&str; WEAPONS] = [
    "向四周发射穿甲弹",
    "在触发点追加爆炸",
    "电弧跳向周围敌机",
    "旋刃切割并拦截敌弹",
    "呼叫双翼交叉射击",
    "冰封并伤害周围敌机",
];

#[derive(Clone, Copy, Default)]
pub struct Relay {
    pub next: u8,
    pub wait: u8,
    pub total: u32,
}

impl Build {
    pub fn paired(&self, a: usize, b: usize) -> bool {
        a != b && self.rank[a] >= LINK_LEVEL && self.rank[b] >= LINK_LEVEL
    }
    pub fn pairs(&self) -> u32 {
        let n = self.rank[..WEAPONS]
            .iter()
            .filter(|&&r| r >= LINK_LEVEL)
            .count() as u32;
        n * n.saturating_sub(1) / 2
    }
    pub fn catalyst(&self, id: usize) -> bool {
        id < WEAPONS
            && self.rank[id] + 1 == LINK_LEVEL
            && self.rank[..WEAPONS].iter().any(|&r| r >= LINK_LEVEL)
    }
}

impl Battle {
    /// Pinned weapons come up in ordinary offers until both ends can fire.
    /// No paired table, no extra card cost, and reroll still means reroll.
    pub fn priority_weapon(&self) -> Option<usize> {
        for j in 0..WEAPONS {
            let src = (self.priority + j) % WEAPONS;
            let pin = self.pins[src];
            if pin == 0 {
                continue;
            }
            let dest = pin as usize - 1;
            if self.build.rank[src] < LINK_LEVEL {
                return Some(src);
            }
            if self.build.rank[dest] < LINK_LEVEL {
                return Some(dest);
            }
        }
        for j in 0..WEAPONS {
            let id = (self.planned_first + j) % WEAPONS;
            if self.plans[id] != 0 && self.build.rank[id] < cap(id) {
                return Some(id);
            }
        }
        None
    }
    pub fn partner(&self, src: usize) -> Option<usize> {
        let relay = &self.relays[src];
        if self.build.rank[src] < LINK_LEVEL {
            return None;
        }
        if self.pins[src] != 0 && self.build.paired(src, self.pins[src] as usize - 1) {
            return Some(self.pins[src] as usize - 1);
        }
        (0..WEAPONS)
            .map(|n| (relay.next as usize + n) % WEAPONS)
            .find(|&dest| self.build.paired(src, dest))
    }

    pub(super) fn relay(&mut self, src: usize, at: Pt) {
        if self.relays[src].wait > 0 {
            return;
        }
        let Some(id) = self.partner(src) else {
            return;
        };
        let path = self.build.path[id];
        let out = &mut self.relays[src];
        out.next = ((id + 1) % WEAPONS) as u8;
        out.wait = 86 - self.build.rank[src] * 5 - if id == ICE && path == 2 { 18 } else { 0 };
        if self.feedback == 0 {
            self.feedback = 35;
            self.last_relay = [src as u8, id as u8];
        }
        out.total = out.total.saturating_add(1);
        #[cfg(lab)]
        {
            self.relay_events[src][id] = self.relay_events[src][id].saturating_add(1);
        }
        let level = self.build.rank[id];
        let scale = self.power() * (0.74 + 0.12 * level as f32);
        let range = 38 + level * 3;
        self.spark(at, K_LINK, id as u8, 19);
        match id {
            GUN => {
                self.ring(
                    at,
                    6 + level as u32 + if path == 1 { 4 } else { 0 },
                    14. + level as f32 * 2.,
                    SCOUT,
                    0,
                );
                if path == 2 {
                    if let Some(i) = self.target(at, &[], 188.) {
                        self.rail(at, i, 47.);
                    }
                }
                self.blast(at, 23., (22. * scale) as i32);
            }
            ROCKET => {
                let center = if path == 2 {
                    self.enemies
                        .iter()
                        .filter(|e| e.alive() && e.armored() && (e.at - at).len2() < sq(182.))
                        .max_by_key(|e| e.hp)
                        .map(|e| e.at)
                        .unwrap_or(at)
                } else {
                    at
                };
                if (center - at).len2() > sq(12.) {
                    self.lightning(at, center, 7);
                }
                let radius = range + if path == 1 { 19 } else { 0 };
                self.blast(center, radius as f32, (80. * scale) as i32);
                self.spark(center, K_BIG, radius, 20);
                self.sound(1);
            }
            ARC => {
                let mut last = at;
                let mut skip = [NONE; 8];
                for j in 0..3 + level as usize / 2 + if path == 1 { 2 } else { 0 } {
                    let Some(i) = self.target(last, &skip, 172.) else {
                        break;
                    };
                    let next = self.enemies[i].at;
                    self.lightning(last, next, 5);
                    self.damage(i, (40. * scale) as i32);
                    if path == 2 && j == 0 {
                        self.lightning(next - pt(50., 189.), next, 5);
                        self.blast(next, 37., (58. * scale) as i32);
                    }
                    skip[j] = i as u8;
                    last = next;
                }
                self.sound(2);
            }
            BLADE => {
                let cut = range + if path == 1 { 22 } else { 0 };
                self.blast(at, cut as f32, (48. * scale) as i32);
                self.clear_cluster(at, range as f32 + if path == 2 { 45. } else { 0. });
                self.spark(at, K_SLICE, cut, 22);
            }
            WING => {
                let side = at.unit().side() * 46.;
                let center = if path == 2 {
                    self.enemies
                        .iter()
                        .filter(|e| e.alive() && e.at.len2() < sq(204.))
                        .max_by_key(|e| e.hp)
                        .map(|e| e.at)
                } else {
                    self.target(at, &[], 166.).map(|i| self.enemies[i].at)
                }
                .unwrap_or(at);
                for n in 0..if path == 1 { 4 } else { 2 } {
                    let sign = if n % 2 == 0 { -1. } else { 1. };
                    let start = at + side * sign - at.unit() * (if n < 2 { 54. } else { -54. });
                    self.lightning(start, center, 7);
                    self.spark(start, K_HIT, 10, 10);
                }
                self.blast(
                    center,
                    32.,
                    (if path == 1 { 125. } else { 94. } * scale) as i32,
                );
            }
            ICE => {
                self.freeze_at(at, range, 56 + level * 7, (33. * scale) as i32);
            }
            _ => {}
        }
    }
}
