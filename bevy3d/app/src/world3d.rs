use std::f32::consts::TAU;

use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::GlobalAmbientLight;
use bevy::math::Affine2;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use sim_core::battle::{
    ACE, BLIMP, BOLTS, BOSS, BREAKUP_TIME, BULLETS, BURSTS, CORE_DELAY, DART, DRONE, ELITE, FOES,
    GOLD_ORB, K_AWAKEN, K_BIG, K_FROST, K_LEVEL, K_LIGHT, K_LINK, K_PULSE, K_SHATTER, LOOT,
    MAGNET_ORB, MISSILE, NANO, NONE, PETAL, POD_BREAK_TIME, Pt, REFLECT, REPAIR_ORB, SHOTS, TANK,
};
use sim_core::coast::sea_theme_rgb;
use sim_core::flight::{Flight, MENU, PLAY};
use sim_core::math::{cos, floor, hash, rand, sin};

use crate::audio::AudioEngine;
use crate::input::{CaptureMode, SimInput};
use crate::models::GameAssets;

pub const WORLD_SCALE: f32 = 0.20;
pub const ALT_CLOUD: f32 = 6.6;
pub const ALT_PLANE: f32 = 14.0;
pub const ALT_BOSS: f32 = 15.2;

const MAX_STRIKES: usize = 5;
const MAX_BLADES: usize = 12;
const MAX_DRONES: usize = 10;
const ISLAND_GRID: usize = 25;
const CLOUD_COUNT: usize = 18;
const CLASSIC_GATES: usize = 8;

fn hex_color(c: u32) -> Color {
    Color::srgb_u8(((c >> 16) & 255) as u8, ((c >> 8) & 255) as u8, (c & 255) as u8)
}

#[inline]
fn to_world(p: Pt, y: f32) -> Vec3 {
    Vec3::new(p.x * WORLD_SCALE, y, p.y * WORLD_SCALE)
}

#[derive(Resource)]
pub struct SimResource(pub Flight);

impl Default for SimResource {
    fn default() -> Self {
        Self(sim_core::new_flight())
    }
}

#[derive(Resource, Default)]
pub struct CameraStyle {
    pub low_chase: bool,
}

#[derive(Resource)]
pub struct ActiveTheme(pub usize);

impl Default for ActiveTheme {
    fn default() -> Self {
        Self(usize::MAX)
    }
}

#[derive(Resource)]
pub struct WorldEntities {
    pub cam: Entity,
    pub sun: Entity,
    pub ocean: Entity,
    pub player: Entity,
    pub prop: Entity,
    pub thruster: Entity,
    pub shield: Entity,
    pub hitbox: Entity,
    pub trails: [Entity; 2],
    pub enemies: [Entity; FOES],
    pub crowns: [Entity; FOES],
    pub hp_bg: [Entity; FOES],
    pub hp_fg: [Entity; FOES],
    pub boss: Entity,
    pub boss_core: Entity,
    pub boss_pods_intact: [Entity; 2],
    pub boss_pods_broken: [Entity; 2],
    pub boss_wreck: Entity,
    pub boss_splash: Entity,
    pub pod_wreck: [Entity; 2],
    pub pod_splash: [Entity; 2],
    pub shots: [Entity; SHOTS],
    pub bullets: [Entity; BULLETS],
    pub loot: [Entity; LOOT],
    pub bursts: [Entity; BURSTS],
    pub bolts: [Entity; BOLTS],
    pub blades: [Entity; MAX_BLADES],
    pub drones: [Entity; MAX_DRONES],
    pub strike_sky: [Entity; MAX_STRIKES],
    pub strike_sea: [Entity; MAX_STRIKES],
    pub strike_beam: [Entity; MAX_STRIKES],
    pub strike_bomb: [Entity; MAX_STRIKES],
    pub islands: [Entity; ISLAND_GRID],
    pub beacons: [Entity; ISLAND_GRID],
    pub clouds: [Entity; CLOUD_COUNT],
    pub gates: [Entity; CLASSIC_GATES],
}

pub fn setup_world(mut commands: Commands, assets: Res<GameAssets>) {
    let t = sea_theme_rgb(0);
    commands.insert_resource(ClearColor(hex_color(t.sky)));
    commands.insert_resource(GlobalAmbientLight {
        color: hex_color(t.ambient_color),
        brightness: t.ambient_brightness,
        affects_lightmapped_meshes: true,
    });

    let cam = commands
        .spawn((
            Camera3d::default(),
            Hdr,
            Tonemapping::TonyMcMapface,
            Bloom {
                intensity: 0.24,
                low_frequency_boost: 0.45,
                high_pass_frequency: 0.85,
                ..Bloom::NATURAL
            },
            DistanceFog {
                color: hex_color(t.fog),
                directional_light_color: hex_color(t.sun_color).with_alpha(0.32),
                directional_light_exponent: 18.0,
                falloff: FogFalloff::Linear {
                    start: 88.0,
                    end: 245.0,
                },
            },
            Projection::Perspective(PerspectiveProjection {
                fov: 52.0f32.to_radians(),
                near: 0.5,
                far: 450.0,
                ..default()
            }),
            Transform::from_xyz(0.0, 38.0, 48.0).looking_at(Vec3::new(0.0, 10.5, -12.0), Vec3::Y),
        ))
        .id();

    let sun = commands
        .spawn((
            DirectionalLight {
                color: hex_color(t.sun_color),
                illuminance: t.sun_intensity,
                shadow_maps_enabled: true,
                ..default()
            },
            Transform::from_xyz(42.0, 78.0, 26.0).looking_at(Vec3::ZERO, Vec3::Y),
        ))
        .id();

    let ocean = commands
        .spawn((
            Mesh3d(assets.ocean_plane.clone()),
            MeshMaterial3d(assets.ocean_mat.clone()),
            Transform::from_xyz(0.0, 0.0, -40.0),
        ))
        .id();

    let mut prop = Entity::PLACEHOLDER;
    let mut thruster = Entity::PLACEHOLDER;
    let mut hitbox = Entity::PLACEHOLDER;
    let mut shield = Entity::PLACEHOLDER;
    let mut trails = [Entity::PLACEHOLDER; 2];

    let player = commands
        .spawn((
            Mesh3d(assets.player_mesh.clone()),
            MeshMaterial3d(assets.vertex_mat.clone()),
            Transform::from_xyz(0.0, ALT_PLANE, 0.0).with_scale(Vec3::splat(1.15)),
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(assets.canopy_mesh.clone()),
                MeshMaterial3d(assets.canopy_mat.clone()),
                Transform::from_xyz(0.0, 0.42, -0.15).with_scale(Vec3::new(0.95, 0.72, 1.55)),
            ));
            thruster = p
                .spawn((
                    Mesh3d(assets.thruster_mesh.clone()),
                    MeshMaterial3d(assets.thruster_mat.clone()),
                    Transform::from_xyz(0.0, 0.06, 2.38)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ))
                .id();
            prop = p
                .spawn((
                    Mesh3d(assets.prop_mesh.clone()),
                    MeshMaterial3d(assets.prop_mat.clone()),
                    Transform::from_xyz(0.0, 0.05, -2.56)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ))
                .id();
            hitbox = p
                .spawn((
                    Mesh3d(assets.unit_sphere.clone()),
                    MeshMaterial3d(assets.core_hitbox_mat.clone()),
                    Transform::from_xyz(0.0, 0.62, -0.05).with_scale(Vec3::splat(0.24)),
                ))
                .id();
            shield = p
                .spawn((
                    Mesh3d(assets.unit_sphere.clone()),
                    MeshMaterial3d(assets.shield_mat.clone()),
                    Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(3.45)),
                    Visibility::Hidden,
                ))
                .id();
            for s in 0..2 {
                let sign = if s == 0 { -1.0 } else { 1.0 };
                trails[s] = p
                    .spawn((
                        Mesh3d(assets.unit_cube.clone()),
                        MeshMaterial3d(assets.trail_mat.clone()),
                        Transform::from_xyz(sign * 2.95, 0.14, 3.6)
                            .with_scale(Vec3::new(0.10, 0.04, 5.4)),
                    ))
                    .id();
            }
        })
        .id();

    let enemies = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.dart_mesh.clone()),
                MeshMaterial3d(assets.vertex_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let crowns = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.ring_torus.clone()),
                MeshMaterial3d(assets.gold_crown_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let hp_bg = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.hp_bar_mesh.clone()),
                MeshMaterial3d(assets.hp_bg_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let hp_fg = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.hp_bar_mesh.clone()),
                MeshMaterial3d(assets.hp_fg_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });

    let mut boss_core = Entity::PLACEHOLDER;
    let mut boss_pods_intact = [Entity::PLACEHOLDER; 2];
    let mut boss_pods_broken = [Entity::PLACEHOLDER; 2];
    let boss = commands
        .spawn((
            Mesh3d(assets.boss_hull_mesh.clone()),
            MeshMaterial3d(assets.vertex_mat.clone()),
            Transform::from_xyz(0.0, ALT_BOSS, -22.0).with_scale(Vec3::splat(1.42)),
            Visibility::Hidden,
        ))
        .with_children(|p| {
            boss_core = p
                .spawn((
                    Mesh3d(assets.unit_sphere.clone()),
                    MeshMaterial3d(assets.boss_core_mat.clone()),
                    Transform::from_xyz(0.0, 0.95, -0.45).with_scale(Vec3::splat(1.18)),
                ))
                .id();
            boss_pods_intact[0] = p
                .spawn((
                    Mesh3d(assets.boss_pod_l_intact.clone()),
                    MeshMaterial3d(assets.vertex_mat.clone()),
                    Transform::from_xyz(-3.8, 0.05, 0.0),
                ))
                .id();
            boss_pods_broken[0] = p
                .spawn((
                    Mesh3d(assets.boss_pod_l_broken.clone()),
                    MeshMaterial3d(assets.vertex_mat.clone()),
                    Transform::from_xyz(-3.8, 0.05, 0.0),
                    Visibility::Hidden,
                ))
                .id();
            boss_pods_intact[1] = p
                .spawn((
                    Mesh3d(assets.boss_pod_r_intact.clone()),
                    MeshMaterial3d(assets.vertex_mat.clone()),
                    Transform::from_xyz(3.8, 0.05, 0.0),
                ))
                .id();
            boss_pods_broken[1] = p
                .spawn((
                    Mesh3d(assets.boss_pod_r_broken.clone()),
                    MeshMaterial3d(assets.vertex_mat.clone()),
                    Transform::from_xyz(3.8, 0.05, 0.0),
                    Visibility::Hidden,
                ))
                .id();
        })
        .id();

    let boss_wreck = commands
        .spawn((
            Mesh3d(assets.boss_hull_mesh.clone()),
            MeshMaterial3d(assets.vertex_mat.clone()),
            Transform::default(),
            Visibility::Hidden,
        ))
        .id();
    let boss_splash = commands
        .spawn((
            Mesh3d(assets.thin_ring.clone()),
            MeshMaterial3d(assets.splash_mat.clone()),
            Transform::default(),
            Visibility::Hidden,
        ))
        .id();
    let pod_wreck = std::array::from_fn(|i| {
        commands
            .spawn((
                Mesh3d(if i == 0 {
                    assets.boss_pod_l_intact.clone()
                } else {
                    assets.boss_pod_r_intact.clone()
                }),
                MeshMaterial3d(assets.vertex_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let pod_splash = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.thin_ring.clone()),
                MeshMaterial3d(assets.splash_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });

    let shots = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.unit_cube.clone()),
                MeshMaterial3d(assets.shot_normal_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let bullets = std::array::from_fn(|_| {
        commands
            .spawn((Transform::default(), Visibility::Hidden))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(assets.unit_sphere.clone()),
                    MeshMaterial3d(assets.bullet_core_mat.clone()),
                    Transform::from_scale(Vec3::splat(0.56)),
                ));
                p.spawn((
                    Mesh3d(assets.thin_ring.clone()),
                    MeshMaterial3d(assets.bullet_rim_mat.clone()),
                    Transform::from_scale(Vec3::new(0.84, 1.35, 0.84)),
                ));
            })
            .id()
    });
    let loot = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.unit_octa.clone()),
                MeshMaterial3d(assets.loot_gold_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let bursts = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.unit_sphere.clone()),
                MeshMaterial3d(assets.burst_boom_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let bolts = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.unit_cyl.clone()),
                MeshMaterial3d(assets.bolt_cyan_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let blades = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.blade_mesh.clone()),
                MeshMaterial3d(assets.bolt_cyan_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let drones = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.drone_mesh.clone()),
                MeshMaterial3d(assets.vertex_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let strike_sky = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.thin_ring.clone()),
                MeshMaterial3d(assets.strike_track_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let strike_sea = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.thin_ring.clone()),
                MeshMaterial3d(assets.strike_track_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let strike_beam = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.unit_cyl.clone()),
                MeshMaterial3d(assets.strike_beam_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let strike_bomb = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.missile_mesh.clone()),
                MeshMaterial3d(assets.strike_bomb_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let islands = std::array::from_fn(|i| {
        commands
            .spawn((
                Mesh3d(assets.island_meshes[i % 3].clone()),
                MeshMaterial3d(assets.island_mat.clone()),
                Transform::default(),
            ))
            .id()
    });
    let beacons = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.beacon_mesh.clone()),
                MeshMaterial3d(assets.beacon_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });
    let clouds = std::array::from_fn(|_| {
        commands
            .spawn((Transform::default(), Visibility::Visible))
            .with_children(|p| {
                let offsets = [
                    (Vec3::new(0.0, 0.0, 0.0), Vec3::new(3.4, 1.05, 2.2)),
                    (Vec3::new(-2.2, -0.18, 0.4), Vec3::new(2.3, 0.85, 1.8)),
                    (Vec3::new(2.1, -0.22, -0.3), Vec3::new(2.5, 0.82, 1.9)),
                    (Vec3::new(0.4, 0.35, -0.2), Vec3::new(1.9, 0.90, 1.5)),
                ];
                for (pos, scl) in offsets {
                    p.spawn((
                        Mesh3d(assets.cloud_puff.clone()),
                        MeshMaterial3d(assets.cloud_mat.clone()),
                        Transform::from_translation(pos).with_scale(scl),
                    ));
                }
            })
            .id()
    });
    let gates = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(assets.classic_gate.clone()),
                MeshMaterial3d(assets.gate_gold_mat.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id()
    });

    commands.insert_resource(WorldEntities {
        cam,
        sun,
        ocean,
        player,
        prop,
        thruster,
        shield,
        hitbox,
        trails,
        enemies,
        crowns,
        hp_bg,
        hp_fg,
        boss,
        boss_core,
        boss_pods_intact,
        boss_pods_broken,
        boss_wreck,
        boss_splash,
        pod_wreck,
        pod_splash,
        shots,
        bullets,
        loot,
        bursts,
        bolts,
        blades,
        drones,
        strike_sky,
        strike_sea,
        strike_beam,
        strike_bomb,
        islands,
        beacons,
        clouds,
        gates,
    });
}

pub fn step_simulation(
    mut sim: ResMut<SimResource>,
    sim_input: Res<SimInput>,
    audio: NonSend<AudioEngine>,
    capture: Res<CaptureMode>,
) {
    if capture.dir.is_some() {
        return;
    }
    sim.0.tick(&sim_input.0);
    let events = sim.0.combat.sound_events;
    if events != 0 {
        sim.0.combat.sound_events = 0;
        if sim.0.sound {
            audio.trigger(events);
        }
    }
}

pub fn sync_atmosphere(
    sim: Res<SimResource>,
    we: Res<WorldEntities>,
    mut active_theme: ResMut<ActiveTheme>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut q_fog: Query<&mut DistanceFog>,
    mut q_sun: Query<&mut DirectionalLight>,
    assets: Res<GameAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let f = &sim.0;
    let theme = if f.classic {
        f.theme()
    } else if f.mode == MENU {
        0
    } else {
        f.combat.region()
    };
    if active_theme.0 == theme {
        return;
    }
    active_theme.0 = theme;
    let t = sea_theme_rgb(theme);
    clear_color.0 = hex_color(t.sky);
    ambient.color = hex_color(t.ambient_color);
    ambient.brightness = t.ambient_brightness;
    if let Ok(mut fog) = q_fog.get_mut(we.cam) {
        fog.color = hex_color(t.fog);
        fog.directional_light_color = hex_color(t.sun_color).with_alpha(0.32);
    }
    if let Ok(mut sun) = q_sun.get_mut(we.sun) {
        sun.color = hex_color(t.sun_color);
        sun.illuminance = t.sun_intensity;
    }
    if let Some(mut ocean) = materials.get_mut(&assets.ocean_mat) {
        ocean.base_color = hex_color(t.shallow).mix(&hex_color(t.deep), 0.35);
    }
    if let Some(mut cloud) = materials.get_mut(&assets.cloud_mat) {
        cloud.base_color = hex_color(t.cloud_tint);
    }
}

pub fn sync_camera_and_player(
    sim: Res<SimResource>,
    we: Res<WorldEntities>,
    cam_style: Res<CameraStyle>,
    assets: Res<GameAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut q_tf: Query<&mut Transform>,
    mut q_vis: Query<&mut Visibility>,
    mut q_proj: Query<&mut Projection>,
    mut q_mat: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let f = &sim.0;
    let b = &f.combat;
    let t = if f.classic { f.time } else { b.time() + f.time * 0.25 };

    let scroll_x = if f.classic {
        f.x * 0.008
    } else if f.mode == MENU {
        f.time * 0.015
    } else {
        b.sky.x * 0.006
    };
    let scroll_y = if f.classic {
        -f.travel * 0.018
    } else if f.mode == MENU {
        -f.time * 0.045
    } else {
        b.sky.y * 0.006
    };
    if let Some(mut ocean) = materials.get_mut(&assets.ocean_mat) {
        ocean.uv_transform = Affine2::from_scale_angle_translation(
            Vec2::splat(16.0),
            0.0,
            Vec2::new(scroll_x.rem_euclid(1.0), scroll_y.rem_euclid(1.0)),
        );
    }
    if let Ok(mut ocean_tf) = q_tf.get_mut(we.ocean) {
        ocean_tf.translation = Vec3::new(0.0, 0.0, if f.classic { -90.0 } else { -45.0 });
    }

    if f.classic {
        let px = f.x * 1.15;
        let py = (f.y - 3.5).max(3.5) * 1.15;
        if let Ok(mut tf) = q_tf.get_mut(we.player) {
            tf.translation = Vec3::new(px, py, 0.0);
            tf.rotation = Quat::from_euler(EulerRot::YXZ, 0.0, f.pitch * 0.9, -f.bank * 1.1);
            tf.scale = Vec3::splat(1.05);
        }
        if let Ok(mut v) = q_vis.get_mut(we.player) { *v = Visibility::Visible; }
        if let Ok(mut tf) = q_tf.get_mut(we.prop) { tf.rotate_y(0.45); }
        if let Ok(mut tf) = q_tf.get_mut(we.thruster) {
            tf.scale = Vec3::new(0.95, 0.8 + f.turbo * 1.15 + 0.14 * sin(t * 42.0), 0.95);
        }
        if let Ok(mut v) = q_vis.get_mut(we.hitbox) { *v = Visibility::Hidden; }
        if let Ok(mut v) = q_vis.get_mut(we.shield) { *v = Visibility::Hidden; }
        for e in we.trails {
            if let Ok(mut v) = q_vis.get_mut(e) { *v = Visibility::Visible; }
        }
        if let Ok(mut cam_tf) = q_tf.get_mut(we.cam) {
            let eye = Vec3::new(px * 0.72, py + 4.4, 13.5 + f.turbo * 2.2);
            let look = Vec3::new(px * 0.55, py + 0.8, -32.0);
            *cam_tf = Transform::from_translation(eye).looking_at(look, Vec3::Y);
        }
        if let Ok(mut proj) = q_proj.get_mut(we.cam) {
            if let Projection::Perspective(p) = &mut *proj {
                p.fov = (54.0 + f.turbo * 8.0).to_radians();
            }
        }
        return;
    }

    // Battle camera
    let sway_x = b.screen.x * 0.25 + b.speed.x * 0.025;
    let shake_z = b.screen.y * 0.25;
    let boss_zoom = if b.boss() { 5.5 } else { 0.0 };
    if let Ok(mut cam_tf) = q_tf.get_mut(we.cam) {
        if f.mode == MENU {
            let a = f.time * 0.16;
            let eye = Vec3::new(a.sin() * 14.0, 24.0 + (f.time * 0.35).cos() * 1.5, 29.0);
            *cam_tf = Transform::from_translation(eye).looking_at(Vec3::new(0.0, 12.0, -14.0), Vec3::Y);
        } else if cam_style.low_chase {
            let eye = Vec3::new(sway_x, 26.5 + boss_zoom * 0.4, 31.0 + shake_z + boss_zoom * 0.5);
            *cam_tf = Transform::from_translation(eye).looking_at(Vec3::new(sway_x * 0.4, 12.2, -16.0), Vec3::Y);
        } else {
            let eye = Vec3::new(sway_x, 36.0 + boss_zoom * 0.6, 46.0 + shake_z + boss_zoom * 0.65);
            *cam_tf = Transform::from_translation(eye).looking_at(Vec3::new(sway_x * 0.32, 11.8, -11.5), Vec3::Y);
        }
    }
    if let Ok(mut proj) = q_proj.get_mut(we.cam) {
        if let Projection::Perspective(p) = &mut *proj {
            p.fov = (if f.mode == MENU {
                50.0f32
            } else if cam_style.low_chase {
                54.0f32
            } else {
                52.0f32
            })
            .to_radians();
        }
    }

    // Player fighter
    if let Ok(mut tf) = q_tf.get_mut(we.player) {
        if f.mode == MENU {
            tf.translation = Vec3::new(sin(f.time * 0.75) * 4.2, ALT_PLANE + sin(f.time * 1.4) * 0.65, -2.5);
            tf.rotation = Quat::from_euler(
                EulerRot::YXZ,
                -cos(f.time * 0.75) * 0.22,
                sin(f.time * 1.4) * 0.08,
                cos(f.time * 0.75) * 0.34,
            );
            tf.scale = Vec3::splat(1.38);
        } else {
            let yaw = (-b.heading.x).atan2(-b.heading.y);
            let pitch = (-b.speed.y * 0.0020).clamp(-0.26, 0.26);
            let roll = (-b.bank * 0.72).clamp(-0.68, 0.68);
            tf.translation = Vec3::new(b.recoil.x * 0.14, ALT_PLANE, b.recoil.y * 0.14);
            tf.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
            tf.scale = Vec3::splat(1.18);
        }
    }
    if let Ok(mut v) = q_vis.get_mut(we.player) { *v = Visibility::Visible; }
    if let Ok(mut tf) = q_tf.get_mut(we.prop) { tf.rotate_y(0.55); }
    if let Ok(mut tf) = q_tf.get_mut(we.thruster) {
        let boost_k = if b.frenzy > 0 { 1.75 } else { 1.0 }
            + (b.speed.len2().sqrt() / 160.0).min(0.65)
            + 0.14 * sin(t * 48.0);
        tf.scale = Vec3::new(1.0, boost_k, 1.0);
    }
    if let Ok(mut v) = q_vis.get_mut(we.hitbox) {
        *v = if f.mode == PLAY { Visibility::Visible } else { Visibility::Hidden };
    }
    if let Ok(mut v) = q_vis.get_mut(we.shield) {
        *v = if f.mode != MENU && (b.shield > 0 || b.frenzy > 0) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut m) = q_mat.get_mut(we.shield) {
        m.0 = if b.frenzy > 0 {
            assets.frenzy_mat.clone()
        } else {
            assets.shield_mat.clone()
        };
    }
    for e in we.trails {
        if let Ok(mut v) = q_vis.get_mut(e) {
            *v = if f.mode == MENU || b.speed.len2() > 140.0 {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
}

pub fn sync_enemies_and_boss(
    sim: Res<SimResource>,
    we: Res<WorldEntities>,
    assets: Res<GameAssets>,
    mut q_tf: Query<&mut Transform>,
    mut q_vis: Query<&mut Visibility>,
    mut q_mesh: Query<&mut Mesh3d>,
    mut q_mat: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let f = &sim.0;
    let b = &f.combat;
    let t = b.time();
    let show_battle = !f.classic && f.mode != MENU;

    for i in 0..FOES {
        let e = b.enemies[i];
        let alive = show_battle && e.alive() && e.kind != BOSS;
        if let Ok(mut v) = q_vis.get_mut(we.enemies[i]) {
            *v = if alive { Visibility::Visible } else { Visibility::Hidden };
        }
        if alive {
            if let Ok(mut tf) = q_tf.get_mut(we.enemies[i]) {
                let yaw = (-e.delta.x).atan2(-e.delta.y);
                let wobble = if matches!(e.kind, ACE | DART) {
                    sin(t * 3.1 + e.seed as f32) * 0.30
                } else {
                    sin(t * 1.9 + e.seed as f32) * 0.14
                };
                let scale = match e.kind {
                    ELITE => 1.55,
                    TANK => 1.25,
                    BLIMP => 1.18,
                    ACE => 1.02,
                    _ => 0.96,
                };
                tf.translation = to_world(e.at, ALT_PLANE);
                tf.rotation = Quat::from_euler(EulerRot::YXZ, yaw, 0.0, wobble);
                tf.scale = Vec3::splat(scale);
            }
            if let Ok(mut mesh) = q_mesh.get_mut(we.enemies[i]) {
                mesh.0 = match e.kind {
                    ACE => assets.ace_mesh.clone(),
                    BLIMP => assets.blimp_mesh.clone(),
                    TANK => assets.tank_mesh.clone(),
                    ELITE => assets.elite_mesh.clone(),
                    _ => assets.dart_mesh.clone(),
                };
            }
            if let Ok(mut mat) = q_mat.get_mut(we.enemies[i]) {
                mat.0 = if e.flash > 0 {
                    assets.flash_mat.clone()
                } else if e.freeze > 0 {
                    assets.freeze_mat.clone()
                } else {
                    assets.vertex_mat.clone()
                };
            }
        }
        let is_elite = alive && e.kind == ELITE;
        if let Ok(mut v) = q_vis.get_mut(we.crowns[i]) {
            *v = if is_elite { Visibility::Visible } else { Visibility::Hidden };
        }
        if let Ok(mut v) = q_vis.get_mut(we.hp_bg[i]) {
            *v = if is_elite { Visibility::Visible } else { Visibility::Hidden };
        }
        if let Ok(mut v) = q_vis.get_mut(we.hp_fg[i]) {
            *v = if is_elite { Visibility::Visible } else { Visibility::Hidden };
        }
        if is_elite {
            if let Ok(mut tf) = q_tf.get_mut(we.crowns[i]) {
                tf.translation = to_world(e.at, ALT_PLANE + 2.8);
                tf.rotation = Quat::from_rotation_y(t * 2.2 + e.seed as f32);
                tf.scale = Vec3::splat(1.75);
            }
            if let Ok(mut tf) = q_tf.get_mut(we.hp_bg[i]) {
                tf.translation = to_world(e.at, ALT_PLANE + 4.3);
                tf.scale = Vec3::new(6.8, 1.0, 1.0);
            }
            if let Ok(mut tf) = q_tf.get_mut(we.hp_fg[i]) {
                let ratio = (e.hp as f32 / e.full_hp.max(1) as f32).clamp(0.0, 1.0);
                let w = 6.5 * ratio;
                tf.translation = to_world(e.at, ALT_PLANE + 4.4) + Vec3::X * ((w - 6.5) * 0.5);
                tf.scale = Vec3::new(w.max(0.05), 1.15, 1.15);
            }
        }
    }

    let boss_alive = show_battle && b.boss() && b.boss_slot != NONE;
    if let Ok(mut v) = q_vis.get_mut(we.boss) {
        *v = if boss_alive { Visibility::Visible } else { Visibility::Hidden };
    }
    if boss_alive {
        let e = b.enemies[b.boss_slot as usize];
        if let Ok(mut tf) = q_tf.get_mut(we.boss) {
            let yaw = (-e.delta.x).atan2(-e.delta.y);
            tf.translation = to_world(e.at, ALT_BOSS + sin(t * 1.4) * 0.55);
            tf.rotation = Quat::from_euler(EulerRot::YXZ, yaw, 0.0, sin(t * 0.9) * 0.06);
            tf.scale = Vec3::splat(1.42);
        }
        let enraged = b.boss_parts == 0;
        if let Ok(mut m) = q_mat.get_mut(we.boss_core) {
            m.0 = if enraged {
                assets.boss_core_rage_mat.clone()
            } else {
                assets.boss_core_mat.clone()
            };
        }
        if let Ok(mut tf) = q_tf.get_mut(we.boss_core) {
            tf.scale = Vec3::splat(if enraged {
                1.18 + sin(t * 12.0) * 0.24
            } else {
                1.08 + sin(t * 4.5) * 0.10
            });
        }
        for side in 0..2 {
            let intact = (b.boss_parts & (1 << side)) != 0;
            if let Ok(mut v) = q_vis.get_mut(we.boss_pods_intact[side]) {
                *v = if intact { Visibility::Visible } else { Visibility::Hidden };
            }
            if let Ok(mut v) = q_vis.get_mut(we.boss_pods_broken[side]) {
                *v = if intact { Visibility::Hidden } else { Visibility::Visible };
            }
        }
    } else {
        for side in 0..2 {
            if let Ok(mut v) = q_vis.get_mut(we.boss_pods_intact[side]) { *v = Visibility::Hidden; }
            if let Ok(mut v) = q_vis.get_mut(we.boss_pods_broken[side]) { *v = Visibility::Hidden; }
        }
    }

    // Plunging boss wreckage
    let w = b.wreck;
    let wreck_on = show_battle && w.life > 0;
    if let Ok(mut v) = q_vis.get_mut(we.boss_wreck) {
        *v = if wreck_on { Visibility::Visible } else { Visibility::Hidden };
    }
    if wreck_on {
        let age = (BREAKUP_TIME - w.life) as f32;
        let k = (age / BREAKUP_TIME as f32).clamp(0.0, 1.0);
        if let Ok(mut tf) = q_tf.get_mut(we.boss_wreck) {
            tf.translation = to_world(w.at, (ALT_BOSS - k * k * ALT_BOSS * 1.15).max(0.0));
            tf.rotation = Quat::from_euler(EulerRot::YXZ, age * 0.05, age * 0.08, age * 0.06);
            tf.scale = Vec3::splat(1.35 * (1.0 - k * 0.35));
        }
        let splash_on = age > CORE_DELAY as f32;
        if let Ok(mut v) = q_vis.get_mut(we.boss_splash) {
            *v = if splash_on { Visibility::Visible } else { Visibility::Hidden };
        }
        if splash_on {
            let sk = ((age - CORE_DELAY as f32) / 52.0).clamp(0.0, 1.0);
            if let Ok(mut tf) = q_tf.get_mut(we.boss_splash) {
                tf.translation = to_world(w.at, 0.25);
                tf.scale = Vec3::splat(3.0 + sk * 24.0);
            }
        }
    } else if let Ok(mut v) = q_vis.get_mut(we.boss_splash) {
        *v = Visibility::Hidden;
    }

    // Plunging wing pod wrecks
    for i in 0..2 {
        let pw = b.pod_wreck[i];
        let on = show_battle && pw.life > 0;
        if let Ok(mut v) = q_vis.get_mut(we.pod_wreck[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if on {
            let age = (POD_BREAK_TIME - pw.life) as f32;
            let k = (age / POD_BREAK_TIME as f32).clamp(0.0, 1.0);
            let drift = pw.side * (pw.sign as f32 * age * 0.95) + pw.forward * (-age * 0.35);
            if let Ok(mut tf) = q_tf.get_mut(we.pod_wreck[i]) {
                tf.translation = to_world(pw.at + drift, (ALT_BOSS + 2.5 * k - 18.0 * k * k).max(0.0));
                tf.rotation = Quat::from_euler(EulerRot::YXZ, age * 0.09, age * 0.14, pw.sign as f32 * age * 0.18);
                tf.scale = Vec3::splat(1.3 * (1.0 - k * 0.25));
            }
            let spl = age > 30.0;
            if let Ok(mut v) = q_vis.get_mut(we.pod_splash[i]) {
                *v = if spl { Visibility::Visible } else { Visibility::Hidden };
            }
            if spl {
                let sk = ((age - 30.0) / 24.0).clamp(0.0, 1.0);
                if let Ok(mut tf) = q_tf.get_mut(we.pod_splash[i]) {
                    tf.translation = to_world(pw.at + drift, 0.22);
                    tf.scale = Vec3::splat(1.5 + sk * 8.5);
                }
            }
        } else if let Ok(mut v) = q_vis.get_mut(we.pod_splash[i]) {
            *v = Visibility::Hidden;
        }
    }
}

pub fn sync_combat_fx(
    sim: Res<SimResource>,
    we: Res<WorldEntities>,
    assets: Res<GameAssets>,
    mut q_tf: Query<&mut Transform>,
    mut q_vis: Query<&mut Visibility>,
    mut q_mesh: Query<&mut Mesh3d>,
    mut q_mat: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let f = &sim.0;
    let b = &f.combat;
    let t = b.time();
    let show = !f.classic && f.mode != MENU;

    for i in 0..SHOTS {
        let s = b.shots[i];
        let on = show && s.time > 0;
        if let Ok(mut v) = q_vis.get_mut(we.shots[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if !on {
            continue;
        }
        if let Ok(mut tf) = q_tf.get_mut(we.shots[i]) {
            tf.translation = to_world(s.at, ALT_PLANE + 0.12);
            tf.rotation = Quat::from_rotation_y((-s.v.x).atan2(-s.v.y));
            tf.scale = match s.kind {
                MISSILE => Vec3::splat(1.18),
                PETAL => Vec3::new(0.45, 0.28, 0.85),
                REFLECT => Vec3::splat(0.55),
                DRONE => Vec3::new(0.24, 0.20, 1.15),
                _ => Vec3::new(0.26, 0.20, 1.55),
            };
        }
        if let Ok(mut mesh) = q_mesh.get_mut(we.shots[i]) {
            mesh.0 = match s.kind {
                MISSILE => assets.missile_mesh.clone(),
                PETAL => assets.unit_octa.clone(),
                REFLECT => assets.unit_sphere.clone(),
                _ => assets.unit_cube.clone(),
            };
        }
        if let Ok(mut mat) = q_mat.get_mut(we.shots[i]) {
            mat.0 = match s.kind {
                MISSILE => assets.vertex_mat.clone(),
                PETAL => assets.shot_petal_mat.clone(),
                REFLECT => assets.shot_reflect_mat.clone(),
                DRONE => assets.shot_drone_mat.clone(),
                _ => assets.shot_normal_mat.clone(),
            };
        }
    }

    for i in 0..BULLETS {
        let p = b.enemy_shots[i];
        let on = show && p.ttl > 0;
        if let Ok(mut v) = q_vis.get_mut(we.bullets[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if on {
            if let Ok(mut tf) = q_tf.get_mut(we.bullets[i]) {
                tf.translation = to_world(p.at, ALT_PLANE + 0.25);
                tf.rotation = Quat::from_rotation_y(t * 4.0 + i as f32);
                tf.scale = Vec3::splat(1.12);
            }
        }
    }

    for i in 0..LOOT {
        let g = b.gems[i];
        let on = show && g.kind != 0;
        if let Ok(mut v) = q_vis.get_mut(we.loot[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if !on {
            continue;
        }
        if let Ok(mut tf) = q_tf.get_mut(we.loot[i]) {
            tf.translation = to_world(g.at, ALT_PLANE + sin(t * 4.0 + i as f32) * 0.45);
            tf.rotation = Quat::from_euler(EulerRot::YXZ, t * 2.5 + i as f32, 0.5, 0.0);
            tf.scale = match g.kind {
                REPAIR_ORB => Vec3::splat(0.75),
                MAGNET_ORB => Vec3::splat(0.85),
                NANO => Vec3::splat(0.62),
                _ => Vec3::splat(0.55),
            };
        }
        if let Ok(mut mesh) = q_mesh.get_mut(we.loot[i]) {
            mesh.0 = match g.kind {
                REPAIR_ORB => assets.unit_sphere.clone(),
                MAGNET_ORB => assets.ring_torus.clone(),
                _ => assets.unit_octa.clone(),
            };
        }
        if let Ok(mut mat) = q_mat.get_mut(we.loot[i]) {
            mat.0 = match g.kind {
                REPAIR_ORB => assets.loot_repair_mat.clone(),
                MAGNET_ORB => assets.loot_magnet_mat.clone(),
                NANO => assets.loot_nano_mat.clone(),
                GOLD_ORB | _ => assets.loot_gold_mat.clone(),
            };
        }
    }

    for i in 0..BURSTS {
        let s = b.sparks[i];
        let on = show && s.duration > 0 && s.age < s.duration;
        if let Ok(mut v) = q_vis.get_mut(we.bursts[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if !on {
            continue;
        }
        let k = s.age as f32 / s.duration as f32;
        let base_r = (s.scale as f32 * WORLD_SCALE * 0.78).max(0.65);
        let is_ring = matches!(s.kind, K_FROST | K_PULSE | K_AWAKEN | K_LEVEL | K_LINK | K_SHATTER);
        if let Ok(mut mesh) = q_mesh.get_mut(we.bursts[i]) {
            mesh.0 = if is_ring {
                assets.thin_ring.clone()
            } else {
                assets.unit_sphere.clone()
            };
        }
        if let Ok(mut tf) = q_tf.get_mut(we.bursts[i]) {
            tf.translation = to_world(s.at, ALT_PLANE + 0.3);
            tf.rotation = Quat::IDENTITY;
            tf.scale = if is_ring {
                Vec3::new(base_r * (0.25 + k * 0.95), 0.35, base_r * (0.25 + k * 0.95))
            } else {
                Vec3::splat((base_r * (0.35 + k * 0.85) * (1.0 - k * 0.55)).max(0.25))
            };
        }
        if let Ok(mut mat) = q_mat.get_mut(we.bursts[i]) {
            mat.0 = match s.kind {
                K_FROST => assets.burst_frost_mat.clone(),
                K_PULSE => assets.burst_pulse_mat.clone(),
                K_AWAKEN | K_LEVEL | K_LIGHT => assets.burst_awaken_mat.clone(),
                K_SHATTER => assets.burst_shatter_mat.clone(),
                K_BIG | _ => assets.burst_boom_mat.clone(),
            };
        }
    }

    for i in 0..BOLTS {
        let a = b.arcs[i];
        let p0 = to_world(a.a, ALT_PLANE + 0.25);
        let p1 = to_world(a.b, ALT_PLANE + 0.25);
        let diff = p1 - p0;
        let len = diff.length();
        let on = show && a.ttl > 0 && len >= 0.05;
        if let Ok(mut v) = q_vis.get_mut(we.bolts[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if !on {
            continue;
        }
        if let Ok(mut tf) = q_tf.get_mut(we.bolts[i]) {
            tf.translation = (p0 + p1) * 0.5;
            tf.rotation = Quat::from_rotation_arc(Vec3::Y, diff / len);
            let thick = 0.14 + (a.ttl as f32 / 9.0) * 0.22;
            tf.scale = Vec3::new(thick, len, thick);
        }
        if let Ok(mut mat) = q_mat.get_mut(we.bolts[i]) {
            mat.0 = if a.color == 5 || a.color == 7 {
                assets.bolt_gold_mat.clone()
            } else {
                assets.bolt_cyan_mat.clone()
            };
        }
    }

    let blade_n = b.blade_count().min(MAX_BLADES);
    for i in 0..MAX_BLADES {
        let on = show && i < blade_n;
        if let Ok(mut v) = q_vis.get_mut(we.blades[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if on {
            if let Ok(mut tf) = q_tf.get_mut(we.blades[i]) {
                tf.translation = to_world(b.blade(i), ALT_PLANE + 0.2);
                tf.rotation = Quat::from_rotation_y(t * 14.0 + i as f32);
                tf.scale = Vec3::splat(1.15);
            }
        }
    }

    let drone_n = b.drones().min(MAX_DRONES);
    for i in 0..MAX_DRONES {
        let on = show && i < drone_n;
        if let Ok(mut v) = q_vis.get_mut(we.drones[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if on {
            if let Ok(mut tf) = q_tf.get_mut(we.drones[i]) {
                tf.translation = to_world(b.satellite(i), ALT_PLANE + 0.55);
                tf.rotation = Quat::from_rotation_y((-b.heading.x).atan2(-b.heading.y));
                tf.scale = Vec3::splat(1.0);
            }
        }
    }

    // Air-raid strikes
    let st = b.strike;
    let active_strikes = if show && st.timer > 0 {
        st.count().min(MAX_STRIKES)
    } else {
        0
    };
    let locked = !st.tracking();
    let strike_progress = if st.span > 0 {
        1.0 - (st.timer as f32 / st.span as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let ring_mat = if locked {
        assets.strike_lock_mat.clone()
    } else {
        assets.strike_track_mat.clone()
    };
    let sr = st.radius() * WORLD_SCALE;

    for i in 0..MAX_STRIKES {
        let on = i < active_strikes;
        if let Ok(mut v) = q_vis.get_mut(we.strike_sky[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if let Ok(mut v) = q_vis.get_mut(we.strike_sea[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if let Ok(mut v) = q_vis.get_mut(we.strike_beam[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if let Ok(mut v) = q_vis.get_mut(we.strike_bomb[i]) {
            *v = if on && locked { Visibility::Visible } else { Visibility::Hidden };
        }
        if !on {
            continue;
        }
        let c = st.center(i);
        if let Ok(mut tf) = q_tf.get_mut(we.strike_sky[i]) {
            let shrink = 1.0 + (1.0 - strike_progress) * 0.45;
            tf.translation = to_world(c, ALT_PLANE + 0.15);
            tf.scale = Vec3::new(sr * shrink, 0.35, sr * shrink);
        }
        if let Ok(mut m) = q_mat.get_mut(we.strike_sky[i]) { m.0 = ring_mat.clone(); }
        if let Ok(mut tf) = q_tf.get_mut(we.strike_sea[i]) {
            tf.translation = to_world(c, 0.25);
            tf.scale = Vec3::new(sr, 0.3, sr);
        }
        if let Ok(mut m) = q_mat.get_mut(we.strike_sea[i]) { m.0 = ring_mat.clone(); }
        if let Ok(mut tf) = q_tf.get_mut(we.strike_beam[i]) {
            let thick = if locked { 0.34 } else { 0.16 };
            tf.translation = to_world(c, ALT_PLANE * 0.5);
            tf.scale = Vec3::new(thick, ALT_PLANE, thick);
        }
        if locked {
            let k = if st.predict > 0 {
                1.0 - (st.timer as f32 / st.predict as f32).clamp(0.0, 1.0)
            } else {
                strike_progress
            };
            if let Ok(mut tf) = q_tf.get_mut(we.strike_bomb[i]) {
                tf.translation = to_world(c, 52.0 - k * (52.0 - ALT_PLANE));
                tf.rotation = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
                tf.scale = Vec3::splat(2.1);
            }
        }
    }
}

pub fn sync_scenery(
    sim: Res<SimResource>,
    we: Res<WorldEntities>,
    assets: Res<GameAssets>,
    mut q_tf: Query<&mut Transform>,
    mut q_vis: Query<&mut Visibility>,
    mut q_mesh: Query<&mut Mesh3d>,
    mut q_mat: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let f = &sim.0;
    let b = &f.combat;
    let t = if f.classic { f.time } else { b.time() + f.time * 0.25 };

    if f.classic {
        let aligned = f.error() <= f.radius();
        for i in 0..CLASSIC_GATES {
            let g = f.gate(i as u32);
            let dz = g.z - f.travel;
            let on = dz > -4.0 && dz < 220.0;
            if let Ok(mut v) = q_vis.get_mut(we.gates[i]) {
                *v = if on { Visibility::Visible } else { Visibility::Hidden };
            }
            if on {
                if let Ok(mut tf) = q_tf.get_mut(we.gates[i]) {
                    tf.translation = Vec3::new(g.x * 1.15, (g.y - 3.5).max(3.5) * 1.15, -dz * 0.95);
                    tf.rotation = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
                    tf.scale = Vec3::splat((f.radius() * 1.15).max(2.6));
                }
                if let Ok(mut m) = q_mat.get_mut(we.gates[i]) {
                    m.0 = if i == 0 && aligned {
                        assets.gate_green_mat.clone()
                    } else {
                        assets.gate_gold_mat.clone()
                    };
                }
            }
        }
        let travel_cell = floor(f.travel / 42.0) as i32;
        for i in 0..ISLAND_GRID {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let row = (i / 2) as i32;
            let on = row < 9;
            if let Ok(mut v) = q_vis.get_mut(we.islands[i]) {
                *v = if on { Visibility::Visible } else { Visibility::Hidden };
            }
            if let Ok(mut v) = q_vis.get_mut(we.beacons[i]) { *v = Visibility::Hidden; }
            if on {
                let gz = travel_cell + row - 1;
                let id = hash((gz as u32).wrapping_mul(131).wrapping_add(i as u32 * 53));
                let z = (gz as f32 * 42.0 - f.travel) * 0.95;
                let x = side * (32.0 + rand(id) * 34.0);
                let s = 1.4 + rand(id + 7) * 1.6;
                if let Ok(mut tf) = q_tf.get_mut(we.islands[i]) {
                    tf.translation = Vec3::new(x, -0.1, -z);
                    tf.scale = Vec3::new(s, s * (0.9 + rand(id + 11) * 0.7), s);
                    tf.rotation = Quat::from_rotation_y(rand(id + 3) * TAU);
                }
                if let Ok(mut m) = q_mesh.get_mut(we.islands[i]) {
                    m.0 = assets.island_meshes[(id as usize) % 3].clone();
                }
            }
        }
        for i in 0..CLOUD_COUNT {
            let id = hash(i as u32 * 97 + 19);
            let z = (((i as f32 * 24.0) - f.travel * 0.45).rem_euclid(200.0)) - 175.0;
            if let Ok(mut v) = q_vis.get_mut(we.clouds[i]) { *v = Visibility::Visible; }
            if let Ok(mut tf) = q_tf.get_mut(we.clouds[i]) {
                tf.translation = Vec3::new((rand(id) - 0.5) * 150.0, 22.0 + rand(id + 2) * 10.0, z);
                tf.scale = Vec3::splat(1.2 + rand(id + 5) * 1.1);
            }
        }
        return;
    }

    for i in 0..CLASSIC_GATES {
        if let Ok(mut v) = q_vis.get_mut(we.gates[i]) { *v = Visibility::Hidden; }
    }

    let sky_x = if f.mode == MENU { f.time * 18.0 } else { b.sky.x };
    let sky_y = if f.mode == MENU { -f.time * 36.0 } else { b.sky.y };
    let cell = 240.0f32;
    let cx = floor(sky_x / cell) as i32;
    let cy = floor(sky_y / cell) as i32;
    for i in 0..ISLAND_GRID {
        let gx = cx + (i % 5) as i32 - 2;
        let gy = cy + (i / 5) as i32 - 2;
        let id = hash(((gx as u32).wrapping_mul(73856093)) ^ ((gy as u32).wrapping_mul(19349663)));
        let on = (id & 7) < 5;
        if let Ok(mut v) = q_vis.get_mut(we.islands[i]) {
            *v = if on { Visibility::Visible } else { Visibility::Hidden };
        }
        if !on {
            if let Ok(mut v) = q_vis.get_mut(we.beacons[i]) { *v = Visibility::Hidden; }
            continue;
        }
        let ox = (rand(id + 1) - 0.5) * cell * 0.62;
        let oy = (rand(id + 2) - 0.5) * cell * 0.62;
        let wx = (gx as f32 * cell + ox - sky_x) * WORLD_SCALE;
        let wz = (gy as f32 * cell + oy - sky_y) * WORLD_SCALE;
        let s = 1.35 + rand(id + 3) * 1.45;
        let sy = s * (0.9 + rand(id + 4) * 0.55);
        let variant = (id as usize) % 3;
        if let Ok(mut tf) = q_tf.get_mut(we.islands[i]) {
            tf.translation = Vec3::new(wx, -0.05, wz);
            tf.scale = Vec3::new(s, sy, s);
            tf.rotation = Quat::from_rotation_y(rand(id + 5) * TAU);
        }
        if let Ok(mut m) = q_mesh.get_mut(we.islands[i]) {
            m.0 = assets.island_meshes[variant].clone();
        }
        let has_beacon = variant % 2 == 0;
        if let Ok(mut v) = q_vis.get_mut(we.beacons[i]) {
            *v = if has_beacon { Visibility::Visible } else { Visibility::Hidden };
        }
        if has_beacon {
            let h = 1.9 + (variant % 3) as f32 * 0.75;
            let top_y = (0.52 + h + 2.45) * sy;
            if let Ok(mut tf) = q_tf.get_mut(we.beacons[i]) {
                tf.translation = Vec3::new(wx, top_y, wz);
                tf.scale = Vec3::splat(1.0 + 0.35 * sin(t * 5.0 + i as f32));
            }
        }
    }

    let cloud_span = 190.0f32;
    for i in 0..CLOUD_COUNT {
        let id = hash(i as u32 * 197 + 41);
        let base_x = (rand(id + 1) - 0.5) * cloud_span * 1.3;
        let base_z = (rand(id + 2) - 0.5) * cloud_span;
        let drift_x = (base_x - sky_x * 0.14 + t * 1.4).rem_euclid(cloud_span * 1.3) - cloud_span * 0.65;
        let drift_z = (base_z - sky_y * 0.14).rem_euclid(cloud_span) - cloud_span * 0.5 - 12.0;
        let s = 1.25 + rand(id + 3) * 1.35;
        if let Ok(mut v) = q_vis.get_mut(we.clouds[i]) { *v = Visibility::Visible; }
        if let Ok(mut tf) = q_tf.get_mut(we.clouds[i]) {
            tf.translation = Vec3::new(drift_x, ALT_CLOUD + rand(id + 4) * 1.6, drift_z);
            tf.scale = Vec3::splat(s);
        }
    }
}
