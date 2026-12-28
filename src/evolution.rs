//! The same descriptions drive the flight manual, choice cards and loadout.
//! A fork is stored only once per weapon. Zero means that it is still open.
use crate::arsenal::*;

pub const ATLAS: u8 = 7;
pub const BOOK: u32 = 1 << 22;
pub const ROUTE: u32 = 1 << 23;
pub const PLAN: u32 = 1 << 29;
pub const TRACKS: [u32; WEAPONS] = [ONE, TWO, THREE, 1 << 24, 1 << 25, 1 << 26];

#[derive(Clone, Copy)]
pub struct Route {
    pub name: &'static str,
    pub steps: [&'static str; 3],
    pub ends: [(&'static str, &'static str); 2],
}

const fn route(
    name: &'static str,
    steps: [&'static str; 3],
    first: (&'static str, &'static str),
    second: (&'static str, &'static str),
) -> Route {
    Route {
        name,
        steps,
        ends: [first, second],
    }
}

pub const TREE: [[Route; 2]; WEAPONS] = [
    [
        route(
            "散射",
            ["七向扇形扫射", "额外贯穿两次", "增至九向齐射"],
            ("日冕风暴", "每四轮环射十六弹"),
            ("爆燃弹幕", "命中引发小爆炸"),
        ),
        route(
            "穿甲",
            ["收束弹道克制重甲", "全弹持续追踪", "每三轮伤害翻倍"],
            ("贯日长矛", "每四轮发射贯穿光束"),
            ("鹰眼狙击", "猎杀最强敌人并增伤"),
        ),
    ],
    [
        route(
            "集束",
            ["爆炸半径增加十六", "额外发射一枚", "命中迸射三枚碎片"],
            ("连环焰火", "每三轮加射环形弹幕"),
            ("引力奇点", "爆炸吸拢周围敌机"),
        ),
        route(
            "猎杀",
            ["优先轰炸重甲并增伤", "导弹提速并加速转弯", "每三轮伤害翻倍"],
            ("斩首行动", "四成血以下重敌三倍伤"),
            ("天罚标记", "命中重甲引来落雷"),
        ),
    ],
    [
        route(
            "漫流",
            ["最多串联十四架", "扩大跳跃范围", "每三跳引爆电球"],
            ("万雷天引", "最多串联二十架"),
            ("电荷回收", "每四跳补充脉冲"),
        ),
        route(
            "聚雷",
            ["追加落雷打击强敌", "落雷追加范围伤害", "落雷短暂麻痹小怪"],
            ("九霄雷劫", "强敌承受三重落雷"),
            ("离子屏障", "落雷消除周围敌弹"),
        ),
    ],
    [
        route(
            "远轨",
            ["外环扩展到八十", "双环旋转加快", "扩大飞刃命中范围"],
            ("三重星环", "增加四枚外轨飞刃"),
            ("弧光飞轮", "周期射出八枚飞刃"),
        ),
        route(
            "守卫",
            ["双环收紧并加速", "扩大敌弹拦截范围", "拦截敌弹补充脉冲"],
            ("镜面反制", "反射被拦截的敌弹"),
            ("守护领域", "定期清弹并获得护盾"),
        ),
    ],
    [
        route(
            "蜂巢",
            ["六架僚机护航", "增至八架僚机", "僚机弹持续追踪"],
            ("蜂王空袭", "每三轮追加两枚导弹"),
            ("交叉火网", "每架僚机向两侧加射"),
        ),
        route(
            "游猎",
            ["扩大轨道并加速", "僚机弹额外贯穿", "对重甲敌机额外增伤"],
            ("星轨射线", "双僚机周期发射光束"),
            ("寒潮突袭", "僚机周期释放冰环"),
        ),
    ],
    [
        route(
            "霜域",
            ["冰环扩大到两百", "冻结延长一秒", "冰冻敌机击破时碎裂"],
            ("极地风暴", "追加四处远程冰爆"),
            ("冰川回声", "每轮追加延时冰环"),
        ),
        route(
            "冷却",
            ["脉冲间隔缩短三成", "冰环伤害提升一半", "冰冻敌机受伤增加"],
            ("液氮核心", "每轮冰环补充脉冲"),
            ("霜冻漩涡", "聚拢冰环内的敌机"),
        ),
    ],
];

impl Build {
    pub fn preferred_fork(&self, id: usize, planned: u8) -> Option<usize> {
        if planned == 0 {
            return None;
        }
        let branch = (planned - 1) / 2 + 1;
        match self.rank[id] {
            3 => Some(branch as usize - 1),
            6 if self.path[id] == branch => Some((planned as usize - 1) % 2),
            _ => None,
        }
    }

    pub fn pending_id(&self) -> Option<usize> {
        if self.pending == 0 {
            None
        } else {
            Some(self.cards[self.pending as usize - 1] as usize)
        }
    }

    pub fn branch(&self, id: usize) -> &'static Route {
        &TREE[id][self.path[id].saturating_sub(1) as usize]
    }

    pub fn title(&self, id: usize) -> &'static str {
        if id < WEAPONS && self.finish[id] != 0 {
            self.branch(id).ends[(self.finish[id] as usize - 1) % 2].0
        } else if id < WEAPONS && self.path[id] != 0 {
            self.branch(id).name
        } else {
            label(id, if id < LIMIT { self.rank[id] } else { 1 })
        }
    }

    pub fn upgrade_text(&self, id: usize) -> (&'static str, &'static str) {
        let next = self.next_rank(id);
        match next {
            4 => (TREE[id][0].name, TREE[id][1].name),
            5 | 6 => (self.branch(id).steps[next as usize - 4], "武器基础伤害提升"),
            7 => (self.branch(id).ends[0].0, self.branch(id).ends[1].0),
            _ => effect(id, next),
        }
    }
}
