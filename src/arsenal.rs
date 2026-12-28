//! A run starts with one of three weapons. All picks have a mechanical effect.
//! Slot IDs are also used for drawing the pixel icons and build summary.
use crate::{color::*, math::hash};
pub const GUN: usize = 0;
pub const ROCKET: usize = 1;
pub const ARC: usize = 2;
pub const BLADE: usize = 3;
pub const WING: usize = 4;
pub const ICE: usize = 5;
pub const RAPID: usize = 6;
pub const POWER: usize = 7;
pub const MAGNET: usize = 8;
pub const ARMOR: usize = 9;
pub const BLOOM: usize = 10;
pub const DASH: usize = 11;
pub const BASE: usize = 12;
pub const ECHO: usize = 12;
pub const STORM: usize = 13;
pub const REACTOR: usize = 14;
pub const CLONE: usize = 15;
pub const SLOW: usize = 16;
pub const PHOENIX: usize = 17;
pub const LIMIT: usize = 18;
pub const PATCH: usize = 18;
pub const FURY: usize = 19;
pub const RELOAD: usize = 20;
pub const CARD_COUNT: usize = 21;
pub const CHOICE: u8 = 6;
pub const SWAP: u32 = 1 << 14;
pub const ONE: u32 = 1 << 15;
pub const TWO: u32 = 1 << 16;
pub const THREE: u32 = 1 << 17;
pub const ROLL: u32 = 1 << 18;
pub const LEVEL: u32 = 1 << 19;
pub const SOUND: u32 = 1 << 20;
pub const CARDS: [u32; 3] = [ONE, TWO, THREE];
pub const ULT_NAMES: [&str; 6] = [
    "烈日弹幕",
    "流星雨",
    "雷暴网络",
    "绞刃风轮",
    "蜂鸟编队",
    "绝对零度",
];
pub const WEAPONS: usize = 6;
pub const SHORT: [&str; 6] = ["机炮", "导弹", "电弧", "飞刃", "僚机", "寒冰"];
pub const NAMES: [&str; CARD_COUNT] = [
    "双翼机炮",
    "蜂群导弹",
    "连锁电弧",
    "环轨飞刃",
    "护航僚机",
    "寒冰脉冲",
    "超频弹匣",
    "重型弹头",
    "强力磁铁",
    "装甲涂层",
    "连环引爆",
    "风暴引擎",
    "双重火力",
    "天雷信标",
    "永动核心",
    "镜像机群",
    "时间泡沫",
    "浴火重生",
    "紧急维修",
    "火力增幅",
    "充能补给",
];
pub const SIGNS: [&str; 3] = ["高速连射 / 贯穿", "追踪轰炸 / 范围", "自动跳跃 / 连锁"];
pub const BOSSES: [&str; 3] = ["铁翼巡洋舰", "双生轰炸机", "风暴之眼"];
pub const ZONES: [&str; 3] = ["碧潮海域", "赤霞浅湾", "极夜群岛"];
pub fn cap(id: usize) -> u8 {
    if id < WEAPONS {
        7
    } else if id < BASE {
        2
    } else {
        1
    }
}
pub fn label(id: usize, rank: u8) -> &'static str {
    if id < WEAPONS && rank >= 3 {
        ULT_NAMES[id]
    } else {
        NAMES[id]
    }
}
pub fn hue(id: usize) -> Ink {
    match id {
        GUN | POWER | PHOENIX | RELOAD => GOLD,
        ROCKET | BLOOM | FURY => ORANGE,
        WING | ARMOR | PATCH => MINT,
        BLADE | MAGNET | CLONE => PINK,
        ARC | ICE | RAPID | SLOW => CYAN,
        _ => VIOLET,
    }
}
pub fn effect(id: usize, rank: u8) -> (&'static str, &'static str) {
    match (id, rank) {
        (GUN, 1) => ("双管自动追射", "锁定最近目标"),
        (GUN, 2) => ("三管齐射", "子弹额外穿透一次"),
        (GUN, _) => ("五向穿透弹幕", "扫穿整排敌机"),
        (ROCKET, 1) => ("双发追踪导弹", "命中后范围爆炸"),
        (ROCKET, 2) => ("齐射三枚导弹", "爆炸半径增大"),
        (ROCKET, _) => ("六枚导弹齐射", "覆盖大片敌群"),
        (ARC, 1) => ("闪电瞬间命中", "最多串联三架"),
        (ARC, 2) => ("闪电伤害提升", "最多串联五架"),
        (ARC, _) => ("双重闪电链", "最多命中十架"),
        (BLADE, 1) => ("两枚飞刃绕机", "切割近身敌机"),
        (BLADE, 2) => ("四枚高速飞刃", "旋转范围扩大"),
        (BLADE, _) => ("内外双层飞刃", "同时拦截敌弹"),
        (WING, 1) => ("召唤一架僚机", "独立瞄准开火"),
        (WING, 2) => ("双僚机交叉射击", "射速提高"),
        (WING, _) => ("四架僚机护航", "子弹获得穿透"),
        (ICE, 1) => ("定期冰封近敌", "造成范围伤害"),
        (ICE, 2) => ("扩大冰封范围", "缩短冷却时间"),
        (ICE, _) => ("大范围冻结", "同时清除敌弹"),
        (RAPID, _) => ("自动武器射速", "+25%  可叠加"),
        (POWER, _) => ("所有武器伤害", "+30%  可叠加"),
        (MAGNET, _) => ("拾取半径 +45", "立即吸取全场"),
        (ARMOR, _) => ("生命上限 +2", "立即回复三格"),
        (BLOOM, 1) => ("击毁时爆炸", "炸伤附近敌机"),
        (BLOOM, _) => ("爆炸半径增大", "爆炸伤害翻倍"),
        (DASH, _) => ("移速提高 15%", "受击无敌更久"),
        (ECHO, _) => ("每两轮开火", "额外齐射一轮"),
        (STORM, _) => ("每击落八架", "天雷轰炸附近强敌"),
        (REACTOR, _) => ("击落充能翻倍", "释放后两秒护盾"),
        (CLONE, _) => ("立即获得僚机", "额外复制两架"),
        (SLOW, _) => ("敌弹减速一半", "小怪减速 30%"),
        (PHOENIX, _) => ("致命伤时复活", "满血并引爆全屏"),
        (PATCH, _) => ("立即恢复满血", "清除附近敌弹"),
        (FURY, _) => ("全武器伤害", "+12%  可叠加"),
        _ => ("立即充满脉冲", "并获得两秒护盾"),
    }
}
#[derive(Clone, Copy, Default)]
pub struct Build {
    pub rank: [u8; LIMIT],
    pub path: [u8; WEAPONS],
    pub finish: [u8; WEAPONS],
    // One plus the original offer slot while a two-way decision is open.
    pub pending: u8,
    pub cards: [u8; 3],
    pub cursor: usize,
    pub rerolls: u8,
    pub rare: bool,
    pub level: u16,
    pub bonus: u16,
    pub revived: bool,
}
impl Build {
    pub fn start(primary: usize) -> Self {
        let mut b = Self {
            level: 1,
            rerolls: 3,
            ..Self::default()
        };
        b.rank[primary] = 1;
        b
    }
    pub fn next_rank(&self, id: usize) -> u8 {
        if id < LIMIT {
            self.rank[id] + 1
        } else {
            1
        }
    }
    pub fn need(&self) -> u16 {
        let n = (self.level - 1) as u32;
        (4 + n * 4 + n * n / 5).min(105) as u16
    }
    pub fn available(&self, rare: bool) -> u32 {
        let mut mask = 0;
        for i in if rare { BASE..LIMIT } else { 0..BASE } {
            if self.rank[i] < cap(i) {
                mask |= 1 << i
            }
        }
        mask
    }
    /// Distinct, legal offers. Bias one slot toward a present weapon so the
    /// player can actually finish an evolution. A reroll prefers unseen cards.
    pub fn offer(&mut self, seed: &mut u32, rare: bool, reroll: bool) {
        self.cursor = 0;
        self.pending = 0;
        self.rare = rare && self.available(true) != 0;
        let mut pool = self.available(self.rare);
        let mut unseen = pool;
        if reroll {
            for &i in &self.cards {
                unseen &= !(1 << i)
            }
            self.rerolls -= 1;
        }
        let mut active = 0u32;
        let weapon_mask = (1u32 << WEAPONS) - 1;
        for i in 0..WEAPONS {
            if self.rank[i] != 0 {
                active |= 1 << i
            }
        }
        let mut fallback = (1 << PATCH) | (1 << FURY) | (1 << RELOAD);
        for slot in 0..3 {
            let mut valid = if unseen != 0 { unseen } else { pool };
            if valid == 0 && self.rare {
                // Fill an incomplete rare offer from legal regular upgrades
                // before falling back to consumables. Exclude earlier picks.
                valid = self.available(false);
                for &prior in &self.cards[..slot] {
                    valid &= !(1 << prior);
                }
            }
            if valid == 0 {
                valid = fallback;
            }
            if !self.rare {
                let want = match slot {
                    0 => active,
                    1 if active.count_ones() < 3 || (*seed & 3) == 0 => weapon_mask & !active,
                    1 => active,
                    _ => ((1u32 << BASE) - 1) & !weapon_mask,
                };
                if valid & want != 0 {
                    valid &= want;
                }
            }
            *seed = hash(*seed);
            let n = *seed % valid.count_ones();
            for _ in 0..n {
                valid &= valid - 1
            }
            let id = valid.trailing_zeros();
            self.cards[slot] = id as u8;
            pool &= !(1 << id);
            unseen &= !(1 << id);
            fallback &= !(1 << id);
        }
    }
    pub fn count(&self) -> usize {
        self.rank.iter().filter(|&&k| k > 0).count()
    }
}
