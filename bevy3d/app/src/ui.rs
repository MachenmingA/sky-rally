use std::path::Path;

use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};
use sim_core::arsenal::{
    CARDS, CHOICE, hue as card_hue, LEVEL, LIMIT, NAMES, ROLL, SHORT, SIGNS, SOUND, SWAP, WEAPONS,
};
use sim_core::battle::{
    ADMIRALS, BOT, EVENTS, K_AWAKEN, K_LEVEL, K_POD_ALL, K_POD_LEFT, K_POD_RIGHT, K_REVIVE,
    LENGTHS, MODS, PAIRING, PARTNERS, PAYLOADS, ROUTES, SOURCE, TRIGGERS, WATERS,
};
use sim_core::color;
use sim_core::evolution::{ATLAS, BOOK, PLAN, ROUTE, TRACKS as PAGES, TREE};
use sim_core::flight::{
    BACK, BOOST, CLEAR, GUIDE, HELP, HOME, LOST, MENU, NEXT, PAUSE, PAUSED, PLAY, RETRY, START,
    TRACKS as CLASSIC_TRACKS,
};

use crate::input::PendingActions;
use crate::world3d::{CameraStyle, SimResource};

#[derive(Resource, Clone)]
pub struct UiFont(pub Handle<Font>);

pub fn load_ui_font(mut fonts: ResMut<Assets<Font>>) -> UiFont {
    let candidates = [
        r"C:\Windows\Fonts\Dengb.ttf",
        r"C:\Windows\Fonts\Deng.ttf",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\msyhbd.ttc",
        r"C:\Windows\Fonts\NotoSansSC-VF.ttf",
    ];
    for p in candidates {
        if Path::new(p).exists() {
            if let Ok(bytes) = std::fs::read(p) {
                let handle = fonts.add(Font::from_bytes(bytes));
                info!("loaded UI font: {p}");
                return UiFont(handle);
            }
        }
    }
    warn!("no Windows CJK font found, falling back to default font");
    UiFont(Handle::default())
}

fn ink_color(ink: color::Ink) -> Color {
    match ink {
        color::GOLD => Color::srgb(1.0, 0.83, 0.30),
        color::ORANGE => Color::srgb(1.0, 0.52, 0.20),
        color::MINT => Color::srgb(0.38, 1.0, 0.78),
        color::PINK => Color::srgb(1.0, 0.44, 0.70),
        color::CYAN => Color::srgb(0.36, 0.92, 1.0),
        color::CORAL => Color::srgb(1.0, 0.32, 0.42),
        color::VIOLET => Color::srgb(0.75, 0.64, 1.0),
        _ => Color::srgb(0.96, 0.95, 0.90),
    }
}

#[derive(Resource)]
pub struct HudEntities {
    pub hud: Entity,
    pub modal: Entity,
    pub hp_text: Entity,
    pub hp_bar: Entity,
    pub xp_bar: Entity,
    pub level_text: Entity,
    pub score_text: Entity,
    pub zone_text: Entity,
    pub wave_text: Entity,
    pub boss_panel: Entity,
    pub boss_name: Entity,
    pub boss_hp_bar: Entity,
    pub boss_pod_l: Entity,
    pub boss_pod_r: Entity,
    pub energy_text: Entity,
    pub energy_bar: Entity,
    pub weapons_text: Entity,
    pub auto_text: Entity,
    pub toast_panel: Entity,
    pub toast_text: Entity,
    pub mode_badge: Entity,
    pub link_btn: Entity,
}

#[derive(Resource, Default, PartialEq, Eq, Clone)]
pub struct UiSignature {
    mode: u8,
    classic: bool,
    course: usize,
    loadout: usize,
    route: usize,
    hard: bool,
    auto: bool,
    sound: bool,
    page: usize,
    before: u8,
    cards: [u8; 3],
    cursor: usize,
    pending: u8,
    rerolls: u8,
    rare: bool,
    pins: [u8; WEAPONS],
    plans: [u8; WEAPONS],
    ranks: [u8; WEAPONS],
    pairs: u32,
    low_chase: bool,
    hp: u16,
    score: u32,
    kills: u32,
    bosses: u32,
}

fn txt(font: &Handle<Font>, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(s),
        TextFont {
            font: FontSource::Handle(font.clone()),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

fn txt_center(font: &Handle<Font>, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(s),
        TextLayout::justify(Justify::Center),
        TextFont {
            font: FontSource::Handle(font.clone()),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

fn spawn_action_btn(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    label: impl Into<String>,
    sub: Option<String>,
    action: u32,
    bg: Color,
    border: Color,
    text_color: Color,
    width: Val,
    height: Val,
    font_size: f32,
) -> Entity {
    parent
        .spawn((
            Node {
                width,
                height,
                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::px(8.0, 8.0, 8.0, 8.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(3.0),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
        ))
        .observe(move |_: On<PointerClick>, mut q: ResMut<PendingActions>| {
            q.0.push(action);
        })
        .with_children(|b| {
            b.spawn(txt_center(font, label, font_size, text_color));
            if let Some(sub_s) = sub {
                b.spawn(txt_center(font, sub_s, (font_size - 4.0).max(11.0), Color::srgb(0.76, 0.86, 0.94)));
            }
        })
        .id()
}

pub fn setup_ui(mut commands: Commands, fonts: ResMut<Assets<Font>>) {
    let ui_font = load_ui_font(fonts);
    let font = ui_font.0.clone();
    commands.insert_resource(ui_font);
    commands.insert_resource(UiSignature {
        mode: 255,
        ..default()
    });

    let mut hud_ent = Entity::PLACEHOLDER;
    let mut modal_ent = Entity::PLACEHOLDER;
    let mut hp_text = Entity::PLACEHOLDER;
    let mut hp_bar = Entity::PLACEHOLDER;
    let mut xp_bar = Entity::PLACEHOLDER;
    let mut level_text = Entity::PLACEHOLDER;
    let mut score_text = Entity::PLACEHOLDER;
    let mut zone_text = Entity::PLACEHOLDER;
    let mut wave_text = Entity::PLACEHOLDER;
    let mut boss_panel = Entity::PLACEHOLDER;
    let mut boss_name = Entity::PLACEHOLDER;
    let mut boss_hp_bar = Entity::PLACEHOLDER;
    let mut boss_pod_l = Entity::PLACEHOLDER;
    let mut boss_pod_r = Entity::PLACEHOLDER;
    let mut energy_text = Entity::PLACEHOLDER;
    let mut energy_bar = Entity::PLACEHOLDER;
    let mut weapons_text = Entity::PLACEHOLDER;
    let mut auto_text = Entity::PLACEHOLDER;
    let mut toast_panel = Entity::PLACEHOLDER;
    let mut toast_text = Entity::PLACEHOLDER;
    let mut mode_badge = Entity::PLACEHOLDER;
    let mut link_btn = Entity::PLACEHOLDER;

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            // Persistent lightweight HUD container (shown during PLAY)
            hud_ent = root
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        position_type: PositionType::Absolute,
                        padding: UiRect::all(Val::Px(14.0)),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        display: Display::None,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|hud| {
                    hud.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::FlexStart,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|top| {
                        top.spawn((
                            Node {
                                width: Val::Px(280.0),
                                padding: UiRect::all(Val::Px(10.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::px(10.0, 10.0, 10.0, 10.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(5.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.04, 0.08, 0.16, 0.78)),
                            BorderColor::all(Color::srgba(0.32, 0.68, 0.88, 0.65)),
                        ))
                        .with_children(|p| {
                            hp_text = p.spawn(txt(&font, "耐久 8/8", 15.0, Color::srgb(0.98, 0.96, 0.90))).id();
                            p.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(9.0),
                                    border_radius: BorderRadius::px(4.0, 4.0, 4.0, 4.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.16, 0.20, 0.28, 0.9)),
                            ))
                            .with_children(|bg| {
                                hp_bar = bg
                                    .spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Percent(100.0),
                                            border_radius: BorderRadius::px(4.0, 4.0, 4.0, 4.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(0.96, 0.30, 0.36)),
                                    ))
                                    .id();
                            });
                            level_text = p.spawn(txt(&font, "Lv.1   经验", 12.0, Color::srgb(0.62, 0.90, 1.0))).id();
                            p.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(6.0),
                                    border_radius: BorderRadius::px(3.0, 3.0, 3.0, 3.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.12, 0.18, 0.28, 0.9)),
                            ))
                            .with_children(|bg| {
                                xp_bar = bg
                                    .spawn((
                                        Node {
                                            width: Val::Percent(0.0),
                                            height: Val::Percent(100.0),
                                            border_radius: BorderRadius::px(3.0, 3.0, 3.0, 3.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(0.28, 0.92, 0.98)),
                                    ))
                                    .id();
                            });
                            score_text = p.spawn(txt(&font, "得分 0   击落 0", 13.0, Color::srgb(1.0, 0.86, 0.38))).id();
                            weapons_text = p.spawn(txt(&font, "机炮 Lv1", 12.0, Color::srgb(0.84, 0.92, 0.98))).id();
                        });

                        top.spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(8.0),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|center| {
                            center
                                .spawn((
                                    Node {
                                        min_width: Val::Px(260.0),
                                        padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::px(10.0, 10.0, 10.0, 10.0),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::Center,
                                        row_gap: Val::Px(3.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.04, 0.08, 0.16, 0.76)),
                                    BorderColor::all(Color::srgba(0.45, 0.75, 0.92, 0.65)),
                                ))
                                .with_children(|z| {
                                    zone_text = z.spawn(txt(&font, "碧潮海域", 16.0, Color::srgb(1.0, 0.96, 0.88))).id();
                                    wave_text = z.spawn(txt(&font, "00:22   突袭", 13.0, Color::srgb(0.56, 0.90, 1.0))).id();
                                });

                            boss_panel = center
                                .spawn((
                                    Node {
                                        width: Val::Px(360.0),
                                        padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                        border: UiRect::all(Val::Px(2.0)),
                                        border_radius: BorderRadius::px(10.0, 10.0, 10.0, 10.0),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::Center,
                                        row_gap: Val::Px(5.0),
                                        display: Display::None,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.14, 0.04, 0.08, 0.86)),
                                    BorderColor::all(Color::srgb(1.0, 0.42, 0.36)),
                                ))
                                .with_children(|bp| {
                                    boss_name = bp.spawn(txt(&font, "铁翼巡洋舰", 16.0, Color::srgb(1.0, 0.86, 0.36))).id();
                                    bp.spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Px(10.0),
                                            border_radius: BorderRadius::px(5.0, 5.0, 5.0, 5.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.18, 0.08, 0.12, 0.95)),
                                    ))
                                    .with_children(|bg| {
                                        boss_hp_bar = bg
                                            .spawn((
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    height: Val::Percent(100.0),
                                                    border_radius: BorderRadius::px(5.0, 5.0, 5.0, 5.0),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgb(1.0, 0.28, 0.34)),
                                            ))
                                            .id();
                                    });
                                    bp.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        column_gap: Val::Px(20.0),
                                        ..default()
                                    })
                                    .with_children(|pods| {
                                        boss_pod_l = pods.spawn(txt(&font, "左翼舱: 完好", 12.0, Color::srgb(0.45, 1.0, 0.72))).id();
                                        boss_pod_r = pods.spawn(txt(&font, "右翼舱: 完好", 12.0, Color::srgb(0.45, 1.0, 0.72))).id();
                                    });
                                })
                                .id();

                            toast_panel = center
                                .spawn((
                                    Node {
                                        padding: UiRect::axes(Val::Px(16.0), Val::Px(6.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::px(8.0, 8.0, 8.0, 8.0),
                                        display: Display::None,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.06, 0.08, 0.18, 0.88)),
                                    BorderColor::all(Color::srgb(1.0, 0.84, 0.32)),
                                ))
                                .with_children(|tp| {
                                    toast_text = tp.spawn(txt(&font, "", 15.0, Color::srgb(1.0, 0.88, 0.38))).id();
                                })
                                .id();
                        });

                        top.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::FlexEnd,
                            row_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|tr| {
                            tr.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::px(8.0, 8.0, 8.0, 8.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.04, 0.08, 0.16, 0.76)),
                                BorderColor::all(Color::srgba(0.32, 0.68, 0.88, 0.6)),
                            ))
                            .with_children(|mb| {
                                mode_badge = mb.spawn(txt(&font, "闪电快战 · 标准模式", 13.0, Color::srgb(0.92, 0.96, 1.0))).id();
                            });
                            spawn_action_btn(
                                tr,
                                &font,
                                "暂停 [P]",
                                None,
                                PAUSE,
                                Color::srgba(0.06, 0.12, 0.22, 0.82),
                                Color::srgba(0.38, 0.72, 0.92, 0.7),
                                Color::srgb(0.94, 0.97, 1.0),
                                Val::Px(88.0),
                                Val::Px(32.0),
                                13.0,
                            );
                        });
                    });

                    hud.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::FlexEnd,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|bot| {
                        bot.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(10.0),
                            align_items: AlignItems::FlexEnd,
                            ..default()
                        })
                        .with_children(|bl| {
                            bl.spawn((
                                Node {
                                    width: Val::Px(220.0),
                                    padding: UiRect::all(Val::Px(9.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::px(9.0, 9.0, 9.0, 9.0),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(4.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.04, 0.08, 0.16, 0.78)),
                                BorderColor::all(Color::srgba(0.36, 0.90, 0.98, 0.65)),
                            ))
                            .observe(|_: On<PointerClick>, mut q: ResMut<PendingActions>| {
                                q.0.push(BOOST);
                            })
                            .with_children(|ep| {
                                energy_text = ep.spawn(txt(&font, "脉冲 64% [空格/右键]", 13.0, Color::srgb(0.45, 0.94, 1.0))).id();
                                ep.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(8.0),
                                        border_radius: BorderRadius::px(4.0, 4.0, 4.0, 4.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.14, 0.20, 0.30, 0.9)),
                                ))
                                .with_children(|bg| {
                                    energy_bar = bg
                                        .spawn((
                                            Node {
                                                width: Val::Percent(64.0),
                                                height: Val::Percent(100.0),
                                                border_radius: BorderRadius::px(4.0, 4.0, 4.0, 4.0),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb(0.28, 0.92, 1.0)),
                                        ))
                                        .id();
                                });
                            });
                            link_btn = spawn_action_btn(
                                bl,
                                &font,
                                "联动 [C]",
                                None,
                                PARTNERS,
                                Color::srgba(0.06, 0.12, 0.22, 0.78),
                                Color::srgba(0.55, 0.85, 0.95, 0.65),
                                Color::srgb(0.86, 0.96, 1.0),
                                Val::Px(86.0),
                                Val::Px(42.0),
                                13.0,
                            );
                        });

                        bot.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::px(9.0, 9.0, 9.0, 9.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.04, 0.08, 0.16, 0.78)),
                            BorderColor::all(Color::srgba(0.38, 0.72, 0.92, 0.65)),
                        ))
                        .observe(|_: On<PointerClick>, mut q: ResMut<PendingActions>| {
                            q.0.push(BOT);
                        })
                        .with_children(|ab| {
                            auto_text = ab.spawn(txt(&font, "自动进化 [T]: 关  |  视角 [F2]", 13.0, Color::srgb(0.92, 0.96, 1.0))).id();
                        });
                    });
                })
                .id();

            modal_ent = root
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        position_type: PositionType::Absolute,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
        });

    commands.insert_resource(HudEntities {
        hud: hud_ent,
        modal: modal_ent,
        hp_text,
        hp_bar,
        xp_bar,
        level_text,
        score_text,
        zone_text,
        wave_text,
        boss_panel,
        boss_name,
        boss_hp_bar,
        boss_pod_l,
        boss_pod_r,
        energy_text,
        energy_bar,
        weapons_text,
        auto_text,
        toast_panel,
        toast_text,
        mode_badge,
        link_btn,
    });
}

pub fn update_hud(
    sim: Res<SimResource>,
    cam_style: Res<CameraStyle>,
    he: Res<HudEntities>,
    mut q_node: Query<&mut Node>,
    mut q_bg: Query<&mut BackgroundColor>,
    mut q_text: Query<&mut Text>,
    mut q_tc: Query<&mut TextColor>,
) {
    let f = &sim.0;
    let b = &f.combat;
    let show = f.mode == PLAY || f.mode == CHOICE;
    if let Ok(mut n) = q_node.get_mut(he.hud) {
        n.display = if show { Display::Flex } else { Display::None };
    }
    if !show {
        return;
    }

    if f.classic {
        if let Ok(mut t) = q_text.get_mut(he.hp_text) {
            t.0 = format!("护盾 {}/3", f.shield);
        }
        if let Ok(mut n) = q_node.get_mut(he.hp_bar) {
            n.width = Val::Percent((f.shield as f32 / 3.0 * 100.0).clamp(0.0, 100.0));
        }
        if let Ok(mut t) = q_text.get_mut(he.level_text) {
            t.0 = format!("穿环 {}/{}", f.hits, f.track().len);
        }
        if let Ok(mut n) = q_node.get_mut(he.xp_bar) {
            let pct = if f.track().len > 0 {
                (f.done as f32 / f.track().len as f32 * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            };
            n.width = Val::Percent(pct);
        }
        if let Ok(mut t) = q_text.get_mut(he.score_text) {
            t.0 = format!("得分 {}   连击 {}   完美 {}", f.score, f.streak, f.stars);
        }
        if let Ok(mut t) = q_text.get_mut(he.weapons_text) {
            t.0 = "经典 3D 穿环模式  |  Tab 返回空战".to_string();
        }
        if let Ok(mut t) = q_text.get_mut(he.zone_text) {
            t.0 = f.track().name.to_string();
        }
        if let Ok(mut t) = q_text.get_mut(he.wave_text) {
            t.0 = format!("速度 {:.0}   误差 {:.1}", f.speed, f.error());
        }
        if let Ok(mut n) = q_node.get_mut(he.boss_panel) {
            n.display = Display::None;
        }
        if let Ok(mut t) = q_text.get_mut(he.energy_text) {
            t.0 = format!("加速燃料 {:.0}% [空格]", f.fuel * 100.0);
        }
        if let Ok(mut n) = q_node.get_mut(he.energy_bar) {
            n.width = Val::Percent((f.fuel * 100.0).clamp(0.0, 100.0));
        }
        if let Ok(mut bg) = q_bg.get_mut(he.energy_bar) {
            bg.0 = Color::srgb(1.0, 0.78, 0.25);
        }
        if let Ok(mut t) = q_text.get_mut(he.mode_badge) {
            t.0 = "经典穿环 · 3D".to_string();
        }
        if let Ok(mut n) = q_node.get_mut(he.toast_panel) {
            n.display = Display::None;
        }
        if let Ok(mut t) = q_text.get_mut(he.auto_text) {
            t.0 = "WASD/方向键 飞行  |  F11 全屏".to_string();
        }
        if let Ok(mut n) = q_node.get_mut(he.link_btn) {
            n.display = Display::None;
        }
        return;
    }
    if let Ok(mut n) = q_node.get_mut(he.link_btn) {
        n.display = Display::Flex;
    }

    let hp_pct = (b.hp as f32 / b.max_hp.max(1) as f32 * 100.0).clamp(0.0, 100.0);
    if let Ok(mut t) = q_text.get_mut(he.hp_text) {
        t.0 = format!("耐久 {}/{}", b.hp, b.max_hp);
    }
    if let Ok(mut n) = q_node.get_mut(he.hp_bar) {
        n.width = Val::Percent(hp_pct);
    }
    let need = b.need().max(1);
    if let Ok(mut t) = q_text.get_mut(he.level_text) {
        t.0 = format!("Lv.{}   经验 {}/{}", b.build.level, b.xp.min(need), need);
    }
    if let Ok(mut n) = q_node.get_mut(he.xp_bar) {
        n.width = Val::Percent((b.xp as f32 / need as f32 * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut t) = q_text.get_mut(he.score_text) {
        t.0 = format!("得分 {}   击落 {}   连击 {}", b.score, b.kills, b.combo);
    }
    if let Ok(mut t) = q_text.get_mut(he.weapons_text) {
        let mut s = String::new();
        for i in 0..WEAPONS {
            let r = b.build.rank[i];
            if r > 0 {
                if !s.is_empty() {
                    s.push_str("  ");
                }
                s.push_str(&format!("{}:{}", SHORT[i], r));
            }
        }
        t.0 = s;
    }
    let region = b.region().min(8);
    if let Ok(mut t) = q_text.get_mut(he.zone_text) {
        t.0 = format!("{}  ({}/{})", WATERS[region], b.area + 1, b.legs());
    }
    if let Ok(mut t) = q_text.get_mut(he.wave_text) {
        if b.boss() {
            t.0 = "首领战进行中".to_string();
        } else {
            let remain = b.duration().saturating_sub(b.wave) / 60;
            t.0 = format!(
                "{:02}:{:02}   {}   威胁 {}",
                remain / 60,
                remain % 60,
                EVENTS[b.event().min(4)],
                b.threat()
            );
        }
    }

    if let Ok(mut bp) = q_node.get_mut(he.boss_panel) {
        if b.boss() && b.boss_slot != sim_core::battle::NONE {
            bp.display = Display::Flex;
            let e = b.enemies[b.boss_slot as usize];
            if let Ok(mut bn) = q_text.get_mut(he.boss_name) {
                bn.0 = format!("{}  ({}/{})", ADMIRALS[region], e.hp.max(0), b.boss_hp.max(1));
            }
            if let Ok(mut bh) = q_node.get_mut(he.boss_hp_bar) {
                bh.width = Val::Percent((e.hp.max(0) as f32 / b.boss_hp.max(1) as f32 * 100.0).clamp(0.0, 100.0));
            }
            let l_on = (b.boss_parts & 1) != 0;
            let r_on = (b.boss_parts & 2) != 0;
            if let Ok(mut t) = q_text.get_mut(he.boss_pod_l) {
                t.0 = if l_on { "左翼舱: 完好".into() } else { "左翼舱: 已摧毁".into() };
            }
            if let Ok(mut c) = q_tc.get_mut(he.boss_pod_l) {
                c.0 = if l_on { Color::srgb(0.45, 1.0, 0.72) } else { Color::srgb(1.0, 0.36, 0.40) };
            }
            if let Ok(mut t) = q_text.get_mut(he.boss_pod_r) {
                t.0 = if r_on { "右翼舱: 完好".into() } else { "右翼舱: 已摧毁".into() };
            }
            if let Ok(mut c) = q_tc.get_mut(he.boss_pod_r) {
                c.0 = if r_on { Color::srgb(0.45, 1.0, 0.72) } else { Color::srgb(1.0, 0.36, 0.40) };
            }
        } else {
            bp.display = Display::None;
        }
    }

    if let Ok(mut t) = q_text.get_mut(he.energy_text) {
        t.0 = if b.energy >= 100 {
            "脉冲已就绪 [空格/右键]".to_string()
        } else {
            format!("脉冲充能 {}% [空格/右键]", b.energy)
        };
    }
    if let Ok(mut n) = q_node.get_mut(he.energy_bar) {
        n.width = Val::Percent((b.energy as f32).clamp(0.0, 100.0));
    }
    if let Ok(mut bg) = q_bg.get_mut(he.energy_bar) {
        bg.0 = if b.energy >= 100 {
            Color::srgb(1.0, 0.86, 0.25)
        } else {
            Color::srgb(0.28, 0.92, 1.0)
        };
    }
    if let Ok(mut t) = q_text.get_mut(he.mode_badge) {
        t.0 = format!(
            "{} · {}",
            ROUTES[b.route.min(3)],
            if b.hard { "王牌模式" } else { "标准模式" }
        );
    }
    if let Ok(mut t) = q_text.get_mut(he.auto_text) {
        t.0 = format!(
            "自动进化 [T]: {}  |  视角 [F2]: {}",
            if b.auto { "开" } else { "关" },
            if cam_style.low_chase { "追尾" } else { "俯视" }
        );
    }

    let toast = if b.frenzy > 0 {
        Some("火力全开！全武器强化")
    } else if b.evaded > 0 {
        Some("成功闪避轰炸  +250 分  +12% 脉冲")
    } else if b.sync_time > 0 {
        Some("武器联动已激活")
    } else if b.note_time > 0 {
        match b.note {
            K_POD_LEFT => Some("左翼破甲！核心过载  +500"),
            K_POD_RIGHT => Some("右翼破甲！核心过载  +500"),
            K_POD_ALL => Some("双翼全毁！核心全面暴露"),
            K_REVIVE => Some("浴火重生！满血复飞"),
            K_AWAKEN => Some("武器觉醒 / 终式突破！"),
            K_LEVEL => Some("装备强化完成"),
            _ => None,
        }
    } else {
        None
    };
    if let Ok(mut tp) = q_node.get_mut(he.toast_panel) {
        if let Some(msg) = toast {
            tp.display = Display::Flex;
            if let Ok(mut tt) = q_text.get_mut(he.toast_text) {
                tt.0 = msg.to_string();
            }
        } else {
            tp.display = Display::None;
        }
    }
}

pub fn rebuild_modals(
    mut commands: Commands,
    sim: Res<SimResource>,
    cam_style: Res<CameraStyle>,
    font_res: Res<UiFont>,
    he: Res<HudEntities>,
    mut sig: ResMut<UiSignature>,
    q_children: Query<&Children>,
) {
    let f = &sim.0;
    let b = &f.combat;
    let mut ranks = [0u8; WEAPONS];
    ranks.copy_from_slice(&b.build.rank[..WEAPONS]);
    let next_sig = UiSignature {
        mode: f.mode,
        classic: f.classic,
        course: f.course,
        loadout: b.loadout,
        route: b.route,
        hard: b.hard,
        auto: b.auto,
        sound: f.sound,
        page: f.page,
        before: f.before,
        cards: b.build.cards,
        cursor: b.build.cursor,
        pending: b.build.pending,
        rerolls: b.build.rerolls,
        rare: b.build.rare,
        pins: b.pins,
        plans: b.plans,
        ranks,
        pairs: b.build.pairs(),
        low_chase: cam_style.low_chase,
        hp: if matches!(f.mode, CLEAR | LOST) { b.hp } else { 0 },
        score: if matches!(f.mode, CLEAR | LOST | MENU) {
            if f.classic { f.score } else { b.score }
        } else { 0 },
        kills: if matches!(f.mode, CLEAR | LOST) { b.kills } else { 0 },
        bosses: if matches!(f.mode, CLEAR | LOST) { b.bosses } else { 0 },
    };
    if *sig == next_sig {
        return;
    }
    *sig = next_sig;

    let modal_entity = he.modal;
    if let Ok(ch) = q_children.get(modal_entity) {
        for c in ch.iter() {
            commands.entity(c).despawn();
        }
    }

    let font = font_res.0.clone();
    commands.entity(modal_entity).with_children(|parent| match f.mode {
        PLAY => {}
        MENU => {
            parent
                .spawn((
                    Node {
                        width: Val::Px(780.0),
                        padding: UiRect::all(Val::Px(24.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::px(16.0, 16.0, 16.0, 16.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(14.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.07, 0.16, 0.80)),
                    BorderColor::all(Color::srgba(0.38, 0.78, 0.96, 0.72)),
                ))
                .with_children(|panel| {
                    panel.spawn(txt(&font, "逐风  ·  SKY RALLY 3D", 38.0, Color::srgb(1.0, 0.96, 0.86)));
                    panel.spawn(txt(
                        &font,
                        "Bevy 0.20 硬件 3D 渲染版   |   复用原版 120Hz 确定性战斗核心",
                        14.0,
                        Color::srgb(0.58, 0.88, 1.0),
                    ));

                    if f.classic {
                        let c = f.track();
                        panel.spawn(txt(
                            &font,
                            format!("经典 3D 穿环航线：{}（{} 环）", c.name, if c.len == 0 { "无尽".into() } else { c.len.to_string() }),
                            20.0,
                            Color::srgb(1.0, 0.86, 0.36),
                        ));
                        panel.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(12.0),
                            ..default()
                        })
                        .with_children(|row| {
                            for (i, tr) in CLASSIC_TRACKS.iter().enumerate() {
                                let sel = f.course == i;
                                spawn_action_btn(
                                    row,
                                    &font,
                                    tr.name,
                                    Some(if tr.len == 0 { "无尽远航".into() } else { format!("{} 环", tr.len) }),
                                    if i < 3 { CARDS[i] } else { sim_core::flight::RIGHT },
                                    if sel { Color::srgba(0.16, 0.36, 0.56, 0.92) } else { Color::srgba(0.06, 0.12, 0.24, 0.84) },
                                    if sel { Color::srgb(1.0, 0.84, 0.32) } else { Color::srgba(0.32, 0.56, 0.78, 0.6) },
                                    Color::srgb(0.96, 0.96, 0.92),
                                    Val::Px(155.0),
                                    Val::Px(64.0),
                                    16.0,
                                );
                            }
                        });
                    } else {
                        // 3 starter weapons
                        panel.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(14.0),
                            ..default()
                        })
                        .with_children(|row| {
                            for i in 0..3 {
                                let sel = b.loadout == i;
                                let accent = ink_color(card_hue(i));
                                spawn_action_btn(
                                    row,
                                    &font,
                                    format!("[{}]  {}", i + 1, NAMES[i]),
                                    Some(SIGNS[i].to_string()),
                                    CARDS[i],
                                    if sel { Color::srgba(0.14, 0.26, 0.44, 0.94) } else { Color::srgba(0.06, 0.10, 0.20, 0.82) },
                                    if sel { accent } else { Color::srgba(0.28, 0.48, 0.66, 0.55) },
                                    if sel { accent } else { Color::srgb(0.92, 0.95, 0.98) },
                                    Val::Px(220.0),
                                    Val::Px(74.0),
                                    17.0,
                                );
                            }
                        });

                        // Route + Difficulty + Start
                        panel.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(14.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_action_btn(
                                row,
                                &font,
                                "开始出击  [空格]",
                                Some(format!("最高分 {}", b.best[b.score_slot()])),
                                START,
                                Color::srgba(0.84, 0.22, 0.20, 0.95),
                                Color::srgb(1.0, 0.82, 0.34),
                                Color::srgb(1.0, 0.98, 0.92),
                                Val::Px(250.0),
                                Val::Px(64.0),
                                20.0,
                            );
                            spawn_action_btn(
                                row,
                                &font,
                                format!("航线 [Q]: {}", ROUTES[b.route.min(3)]),
                                Some(LENGTHS[b.route.min(3)].to_string()),
                                ROUTE,
                                Color::srgba(0.08, 0.18, 0.32, 0.88),
                                Color::srgba(0.42, 0.78, 0.96, 0.75),
                                Color::srgb(0.96, 0.97, 1.0),
                                Val::Px(220.0),
                                Val::Px(64.0),
                                16.0,
                            );
                            spawn_action_btn(
                                row,
                                &font,
                                format!("难度 [V]: {}", if b.hard { "王牌模式" } else { "标准模式" }),
                                Some(if b.hard { "高烈度弹幕挑战".into() } else { "耐久耗尽结束".into() }),
                                LEVEL,
                                if b.hard { Color::srgba(0.46, 0.10, 0.18, 0.90) } else { Color::srgba(0.08, 0.24, 0.28, 0.90) },
                                if b.hard { Color::srgb(1.0, 0.38, 0.44) } else { Color::srgb(0.38, 0.96, 0.78) },
                                Color::srgb(0.98, 0.96, 0.92),
                                Val::Px(210.0),
                                Val::Px(64.0),
                                16.0,
                            );
                        });
                    }

                    if f.classic {
                        spawn_action_btn(
                            panel,
                            &font,
                            "起飞穿环  [空格]",
                            None,
                            START,
                            Color::srgba(0.84, 0.22, 0.20, 0.95),
                            Color::srgb(1.0, 0.82, 0.34),
                            Color::srgb(1.0, 0.98, 0.92),
                            Val::Px(250.0),
                            Val::Px(54.0),
                            19.0,
                        );
                    }

                    // Bottom utility row
                    panel.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(10.0),
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|util| {
                        spawn_action_btn(util, &font, format!("图鉴 [G]"), None, BOOK, Color::srgba(0.08, 0.14, 0.24, 0.85), Color::srgba(0.36, 0.64, 0.88, 0.6), Color::WHITE, Val::Px(106.0), Val::Px(36.0), 13.0);
                        spawn_action_btn(util, &font, format!("联动 [C]"), None, PARTNERS, Color::srgba(0.08, 0.14, 0.24, 0.85), Color::srgba(0.36, 0.64, 0.88, 0.6), Color::WHITE, Val::Px(106.0), Val::Px(36.0), 13.0);
                        spawn_action_btn(util, &font, format!("自动 [T]: {}", if b.auto { "开" } else { "关" }), None, BOT, Color::srgba(0.08, 0.14, 0.24, 0.85), Color::srgba(0.36, 0.64, 0.88, 0.6), Color::WHITE, Val::Px(118.0), Val::Px(36.0), 13.0);
                        spawn_action_btn(util, &font, format!("模式 [Tab]"), None, SWAP, Color::srgba(0.08, 0.14, 0.24, 0.85), Color::srgba(0.36, 0.64, 0.88, 0.6), Color::WHITE, Val::Px(116.0), Val::Px(36.0), 13.0);
                        spawn_action_btn(util, &font, format!("音效 [M]: {}", if f.sound { "开" } else { "关" }), None, SOUND, Color::srgba(0.08, 0.14, 0.24, 0.85), Color::srgba(0.36, 0.64, 0.88, 0.6), Color::WHITE, Val::Px(118.0), Val::Px(36.0), 13.0);
                        spawn_action_btn(util, &font, "手册 [H]", None, HELP, Color::srgba(0.08, 0.14, 0.24, 0.85), Color::srgba(0.36, 0.64, 0.88, 0.6), Color::WHITE, Val::Px(104.0), Val::Px(36.0), 13.0);
                    });

                    panel.spawn(txt(
                        &font,
                        "WASD/方向键 或 左键拖动飞行   |   空格/右键 脉冲   |   F2 切换追尾/俯视视角   |   F11 全屏",
                        12.0,
                        Color::srgb(0.66, 0.80, 0.90),
                    ));
                });
        }
        CHOICE => {
            parent
                .spawn((
                    Node {
                        width: Val::Px(780.0),
                        padding: UiRect::all(Val::Px(22.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::px(14.0, 14.0, 14.0, 14.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(14.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.07, 0.16, 0.88)),
                    BorderColor::all(if b.build.rare { Color::srgb(0.78, 0.56, 1.0) } else { Color::srgb(1.0, 0.84, 0.34) }),
                ))
                .with_children(|p| {
                    let fork = b.build.pending > 0;
                    p.spawn(txt(
                        &font,
                        if fork {
                            "选择进化分支 / 终式".to_string()
                        } else if b.build.rare {
                            "稀有强化  ·  选择一项".to_string()
                        } else {
                            format!("战机升级  Lv.{}  ·  选择一项", b.build.level)
                        },
                        26.0,
                        Color::srgb(1.0, 0.90, 0.42),
                    ));

                    p.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(16.0),
                        ..default()
                    })
                    .with_children(|row| {
                        if fork {
                            let id = b.build.pending_id().unwrap_or(0);
                            let step = b.build.next_rank(id);
                            for idx in 0..2 {
                                let (title, desc) = if step == 4 {
                                    (TREE[id][idx].name, TREE[id][idx].steps[0])
                                } else {
                                    b.build.branch(id).ends[idx]
                                };
                                let sel = b.build.cursor == idx;
                                spawn_action_btn(
                                    row,
                                    &font,
                                    format!("[{}]  {}", idx + 1, title),
                                    Some(desc.to_string()),
                                    CARDS[idx],
                                    if sel { Color::srgba(0.18, 0.28, 0.48, 0.95) } else { Color::srgba(0.07, 0.12, 0.22, 0.88) },
                                    if sel { Color::srgb(1.0, 0.84, 0.32) } else { ink_color(card_hue(id)) },
                                    ink_color(card_hue(id)),
                                    Val::Px(320.0),
                                    Val::Px(130.0),
                                    20.0,
                                );
                            }
                        } else {
                            for idx in 0..3 {
                                let id = b.build.cards[idx] as usize;
                                let next = b.build.next_rank(id);
                                let (d1, d2) = b.build.upgrade_text(id);
                                let accent = ink_color(card_hue(id));
                                let sel = b.build.cursor == idx;
                                let tag = if id < LIMIT {
                                    format!("Lv.{} → Lv.{}", b.build.rank[id], next)
                                } else {
                                    "即时补给".to_string()
                                };
                                spawn_action_btn(
                                    row,
                                    &font,
                                    format!("[{}]  {}", idx + 1, NAMES[id.min(NAMES.len() - 1)]),
                                    Some(format!("{tag}\n{d1}\n{d2}")),
                                    CARDS[idx],
                                    if sel { Color::srgba(0.16, 0.26, 0.46, 0.95) } else { Color::srgba(0.06, 0.11, 0.22, 0.90) },
                                    if sel { Color::srgb(1.0, 0.84, 0.32) } else { accent },
                                    accent,
                                    Val::Px(228.0),
                                    Val::Px(148.0),
                                    18.0,
                                );
                            }
                        }
                    });

                    p.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|foot| {
                        let rlabel = if fork {
                            "返回三选一 [F]".to_string()
                        } else {
                            format!("换一批 [F] (剩 {})", b.build.rerolls)
                        };
                        spawn_action_btn(foot, &font, rlabel, None, ROLL, Color::srgba(0.12, 0.20, 0.34, 0.9), Color::srgba(0.45, 0.78, 0.96, 0.7), Color::WHITE, Val::Px(180.0), Val::Px(38.0), 14.0);
                        spawn_action_btn(foot, &font, "自动进化 [T]", None, BOT, Color::srgba(0.12, 0.20, 0.34, 0.9), Color::srgba(0.45, 0.78, 0.96, 0.7), Color::WHITE, Val::Px(140.0), Val::Px(38.0), 14.0);
                        spawn_action_btn(foot, &font, "进化图鉴 [G]", None, BOOK, Color::srgba(0.12, 0.20, 0.34, 0.9), Color::srgba(0.45, 0.78, 0.96, 0.7), Color::WHITE, Val::Px(140.0), Val::Px(38.0), 14.0);
                    });
                });
        }
        ATLAS => {
            let page = f.page.min(WEAPONS - 1);
            let planned = b.plans[page];
            parent
                .spawn((
                    Node {
                        width: Val::Px(820.0),
                        padding: UiRect::all(Val::Px(20.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::px(14.0, 14.0, 14.0, 14.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.07, 0.16, 0.92)),
                    BorderColor::all(ink_color(card_hue(page))),
                ))
                .with_children(|p| {
                    p.spawn(txt(&font, format!("武器进化图鉴  ·  {}", NAMES[page]), 24.0, ink_color(card_hue(page))));
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(8.0), ..default() })
                        .with_children(|tabs| {
                            for i in 0..WEAPONS {
                                let sel = i == page;
                                spawn_action_btn(
                                    tabs, &font, SHORT[i], None, PAGES[i],
                                    if sel { Color::srgba(0.18, 0.30, 0.50, 0.95) } else { Color::srgba(0.06, 0.11, 0.20, 0.85) },
                                    if sel { ink_color(card_hue(i)) } else { Color::srgba(0.30, 0.48, 0.68, 0.6) },
                                    if sel { Color::WHITE } else { Color::srgb(0.75, 0.85, 0.92) },
                                    Val::Px(112.0), Val::Px(36.0), 14.0,
                                );
                            }
                        });
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(16.0), ..default() })
                        .with_children(|cols| {
                            for br in 0..2 {
                                let r = &TREE[page][br];
                                cols.spawn((
                                    Node {
                                        width: Val::Px(365.0),
                                        padding: UiRect::all(Val::Px(12.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::px(10.0, 10.0, 10.0, 10.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(8.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.06, 0.12, 0.22, 0.88)),
                                    BorderColor::all(Color::srgba(0.36, 0.64, 0.88, 0.55)),
                                ))
                                .with_children(|col| {
                                    col.spawn(txt(&font, format!("分支{}：{}", br + 1, r.name), 17.0, Color::srgb(1.0, 0.88, 0.42)));
                                    for st in &r.steps {
                                        col.spawn(txt(&font, format!("· {st}"), 13.0, Color::srgb(0.84, 0.91, 0.96)));
                                    }
                                    for e_idx in 0..2 {
                                        let code = (1 + br * 2 + e_idx) as u8;
                                        let active = planned == code;
                                        spawn_action_btn(
                                            col, &font,
                                            format!("{}{}", if active { "★ " } else { "" }, r.ends[e_idx].0),
                                            Some(r.ends[e_idx].1.to_string()),
                                            PLAN | code as u32,
                                            if active { Color::srgba(0.32, 0.24, 0.08, 0.95) } else { Color::srgba(0.08, 0.15, 0.28, 0.9) },
                                            if active { Color::srgb(1.0, 0.84, 0.30) } else { Color::srgba(0.34, 0.58, 0.82, 0.6) },
                                            if active { Color::srgb(1.0, 0.88, 0.36) } else { Color::WHITE },
                                            Val::Percent(100.0), Val::Px(56.0), 15.0,
                                        );
                                    }
                                });
                            }
                        });
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(12.0), ..default() })
                        .with_children(|foot| {
                            spawn_action_btn(foot, &font, "循环预选 [F]", None, ROLL, Color::srgba(0.10, 0.18, 0.32, 0.9), Color::srgba(0.42, 0.72, 0.92, 0.65), Color::WHITE, Val::Px(150.0), Val::Px(36.0), 13.0);
                            spawn_action_btn(foot, &font, "清除预选 [R]", None, RETRY, Color::srgba(0.10, 0.18, 0.32, 0.9), Color::srgba(0.42, 0.72, 0.92, 0.65), Color::WHITE, Val::Px(150.0), Val::Px(36.0), 13.0);
                            spawn_action_btn(foot, &font, "武器联动 [C]", None, PARTNERS, Color::srgba(0.10, 0.18, 0.32, 0.9), Color::srgba(0.42, 0.72, 0.92, 0.65), Color::WHITE, Val::Px(150.0), Val::Px(36.0), 13.0);
                            spawn_action_btn(foot, &font, "返回 [Esc]", None, BACK, Color::srgba(0.24, 0.12, 0.18, 0.9), Color::srgb(1.0, 0.56, 0.56), Color::WHITE, Val::Px(130.0), Val::Px(36.0), 13.0);
                        });
                });
        }
        PAIRING => {
            let src = f.page.min(WEAPONS - 1);
            let pin = b.pins[src];
            parent
                .spawn((
                    Node {
                        width: Val::Px(820.0),
                        padding: UiRect::all(Val::Px(20.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::px(14.0, 14.0, 14.0, 14.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.07, 0.16, 0.92)),
                    BorderColor::all(Color::srgb(0.38, 0.96, 0.78)),
                ))
                .with_children(|p| {
                    p.spawn(txt(&font, format!("自由联动设置  ·  {}（{}）  累计触发 {} 次", NAMES[src], TRIGGERS[src], b.relays[src].total), 21.0, Color::srgb(0.45, 1.0, 0.80)));
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(8.0), ..default() })
                        .with_children(|tabs| {
                            for i in 0..WEAPONS {
                                let sel = i == src;
                                spawn_action_btn(
                                    tabs, &font, SHORT[i], None, SOURCE | i as u32,
                                    if sel { Color::srgba(0.16, 0.34, 0.44, 0.95) } else { Color::srgba(0.06, 0.11, 0.20, 0.85) },
                                    if sel { ink_color(card_hue(i)) } else { Color::srgba(0.30, 0.48, 0.68, 0.6) },
                                    Color::WHITE, Val::Px(112.0), Val::Px(34.0), 14.0,
                                );
                            }
                        });
                    for i in 0..WEAPONS {
                        let is_self = i == src;
                        let is_pin = pin == i as u8 + 1;
                        let label = if is_self {
                            format!("[{}] {} — 当前触发武器", i + 1, SHORT[i])
                        } else {
                            format!(
                                "[{}] {} — {}   ({})   {}",
                                i + 1,
                                SHORT[i],
                                PAYLOADS[i],
                                MODS[i][0],
                                if is_pin { "★ 已指定" } else { "点击指定" }
                            )
                        };
                        spawn_action_btn(
                            p, &font, label, None, PAGES[i],
                            if is_pin { Color::srgba(0.14, 0.32, 0.26, 0.95) } else { Color::srgba(0.06, 0.11, 0.22, 0.85) },
                            if is_pin { Color::srgb(0.45, 1.0, 0.72) } else { Color::srgba(0.28, 0.48, 0.66, 0.5) },
                            if is_self { Color::srgb(0.55, 0.62, 0.70) } else { Color::WHITE },
                            Val::Percent(96.0), Val::Px(36.0), 14.0,
                        );
                    }
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(12.0), ..default() })
                        .with_children(|foot| {
                            spawn_action_btn(foot, &font, "恢复轮换 [F]", None, ROLL, Color::srgba(0.10, 0.18, 0.32, 0.9), Color::srgba(0.42, 0.72, 0.92, 0.65), Color::WHITE, Val::Px(140.0), Val::Px(36.0), 13.0);
                            spawn_action_btn(foot, &font, "全部重置 [R]", None, RETRY, Color::srgba(0.10, 0.18, 0.32, 0.9), Color::srgba(0.42, 0.72, 0.92, 0.65), Color::WHITE, Val::Px(140.0), Val::Px(36.0), 13.0);
                            spawn_action_btn(foot, &font, "图鉴 [G]", None, BOOK, Color::srgba(0.10, 0.18, 0.32, 0.9), Color::srgba(0.42, 0.72, 0.92, 0.65), Color::WHITE, Val::Px(120.0), Val::Px(36.0), 13.0);
                            spawn_action_btn(foot, &font, "返回 [Esc]", None, BACK, Color::srgba(0.24, 0.12, 0.18, 0.9), Color::srgb(1.0, 0.56, 0.56), Color::WHITE, Val::Px(120.0), Val::Px(36.0), 13.0);
                        });
                });
        }
        PAUSED => {
            parent
                .spawn((
                    Node {
                        width: Val::Px(420.0),
                        padding: UiRect::all(Val::Px(24.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::px(14.0, 14.0, 14.0, 14.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.08, 0.18, 0.90)),
                    BorderColor::all(Color::srgba(0.42, 0.78, 0.96, 0.75)),
                ))
                .with_children(|p| {
                    p.spawn(txt(&font, "已暂停", 28.0, Color::srgb(1.0, 0.92, 0.45)));
                    spawn_action_btn(p, &font, "继续飞行  [P / 空格]", None, PAUSE, Color::srgba(0.16, 0.34, 0.56, 0.95), Color::srgb(0.45, 0.88, 1.0), Color::WHITE, Val::Px(280.0), Val::Px(44.0), 16.0);
                    spawn_action_btn(p, &font, "重新开始  [R]", None, RETRY, Color::srgba(0.12, 0.20, 0.34, 0.9), Color::srgba(0.42, 0.72, 0.92, 0.65), Color::WHITE, Val::Px(280.0), Val::Px(40.0), 15.0);
                    spawn_action_btn(p, &font, "返回主菜单  [Esc]", None, HOME, Color::srgba(0.28, 0.12, 0.16, 0.9), Color::srgb(1.0, 0.46, 0.48), Color::WHITE, Val::Px(280.0), Val::Px(40.0), 15.0);
                });
        }
        CLEAR | LOST => {
            let win = f.mode == CLEAR;
            parent
                .spawn((
                    Node {
                        width: Val::Px(480.0),
                        padding: UiRect::all(Val::Px(26.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::px(14.0, 14.0, 14.0, 14.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.08, 0.18, 0.92)),
                    BorderColor::all(if win { Color::srgb(1.0, 0.84, 0.30) } else { Color::srgb(1.0, 0.34, 0.40) }),
                ))
                .with_children(|p| {
                    p.spawn(txt(
                        &font,
                        if win { "航线通关！" } else { "战机坠毁" },
                        32.0,
                        if win { Color::srgb(1.0, 0.88, 0.34) } else { Color::srgb(1.0, 0.38, 0.42) },
                    ));
                    p.spawn(txt(
                        &font,
                        if f.classic {
                            format!("得分 {}   命中 {}/{}   完美 {}", f.score, f.hits, f.track().len, f.stars)
                        } else {
                            format!("得分 {}   击落 {}   首领 {}", b.score, b.kills, b.bosses)
                        },
                        17.0,
                        Color::srgb(0.92, 0.96, 1.0),
                    ));
                    if win {
                        spawn_action_btn(p, &font, "保留配装进入无尽 [空格]", None, NEXT, Color::srgba(0.84, 0.24, 0.20, 0.95), Color::srgb(1.0, 0.84, 0.30), Color::WHITE, Val::Px(300.0), Val::Px(46.0), 16.0);
                    }
                    spawn_action_btn(p, &font, "再来一局 [R]", None, RETRY, Color::srgba(0.14, 0.28, 0.48, 0.92), Color::srgb(0.42, 0.84, 1.0), Color::WHITE, Val::Px(300.0), Val::Px(42.0), 15.0);
                    spawn_action_btn(p, &font, "返回主菜单 [Esc]", None, HOME, Color::srgba(0.10, 0.16, 0.28, 0.9), Color::srgba(0.38, 0.62, 0.84, 0.6), Color::WHITE, Val::Px(300.0), Val::Px(40.0), 15.0);
                });
        }
        GUIDE => {
            parent
                .spawn((
                    Node {
                        width: Val::Px(640.0),
                        padding: UiRect::all(Val::Px(24.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::px(14.0, 14.0, 14.0, 14.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexStart,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.07, 0.16, 0.94)),
                    BorderColor::all(Color::srgb(0.45, 0.82, 0.98)),
                ))
                .with_children(|p| {
                    p.spawn(txt(&font, "飞行手册  ·  3D 版操作说明", 24.0, Color::srgb(1.0, 0.88, 0.36)));
                    for line in [
                        "· WASD / 方向键 / 按住左键拖动：操控战机高速机动并自动开火",
                        "· 空格 / 鼠标右键：释放全屏脉冲清弹、吸取经验并获得无敌",
                        "· Q 切换航线   |   V 切换标准模式 / 王牌模式（挂机将触发加速空袭）",
                        "· G 打开进化图鉴（6 武器 × 2 分支 × 2 终式 = 24 终式）",
                        "· C 设置自由联动（任意两武器升至 2 级即可互相触发追加攻击）",
                        "· T 开关自动进化   |   F2 切换战术俯视 / 戏剧追尾 3D 镜头",
                        "· Tab 切换经典 3D 穿环模式   |   M 开关音效   |   F11 无边框全屏",
                    ] {
                        p.spawn(txt(&font, line, 14.0, Color::srgb(0.88, 0.94, 0.98)));
                    }
                    spawn_action_btn(p, &font, "关闭手册 [Esc / H]", None, BACK, Color::srgba(0.16, 0.30, 0.50, 0.92), Color::srgb(0.45, 0.84, 1.0), Color::WHITE, Val::Px(220.0), Val::Px(40.0), 15.0);
                });
        }
        _ => {}
    });
}
