mod audio;
mod input;
mod models;
mod ui;
mod world3d;

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::window::screenshot::{save_to_disk, Screenshot};
use bevy::window::{PresentMode, WindowResolution};
use sim_core::arsenal::{CHOICE, SWAP};
use sim_core::battle::QUICK;
use sim_core::flight::{self, BOOST, DOWN, LEFT, RIGHT, START, UP};

use audio::AudioEngine;
use input::{CaptureMode, PendingActions, SimInput};
use models::build_assets;
use world3d::{ActiveTheme, CameraStyle, SimResource};

fn parse_capture_dir() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--capture" && i + 1 < args.len() {
            return Some(args[i + 1].clone());
        }
        i += 1;
    }
    None
}

fn setup_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let game_assets = build_assets(&mut meshes, &mut materials, &mut images);
    commands.insert_resource(game_assets);
}

fn capture_driver(
    mut commands: Commands,
    mut capture: ResMut<CaptureMode>,
    mut sim: ResMut<SimResource>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(dir) = capture.dir.clone() else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    capture.frame += 1;
    let frame = capture.frame;

    let snap = |cmds: &mut Commands, path: String| {
        cmds.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    };

    match frame {
        // Wait for async PBR/Bloom/Shadow shader pipelines to finish compiling on first boot
        150 if capture.saved == 0 => {
            sim.0.time = 1.6;
            sim.0.combat.route = QUICK;
            snap(&mut commands, format!("{dir}/01-menu-3d.png"));
            capture.saved = 1;
        }
        // Transition into active 3D combat
        168 if capture.saved == 1 => {
            sim.0 = sim_core::new_flight();
            sim.0.combat.route = QUICK;
            sim.0.combat.auto = true;
            sim.0.action(START);
            let dirs = [RIGHT, DOWN, LEFT, UP];
            for i in 0..420 {
                let mut inp = flight::Input::default();
                inp.held = dirs[(i / 45) % 4];
                if i == 300 {
                    inp.held |= BOOST;
                }
                sim.0.tick(&inp);
            }
        }
        // Shot 2: Active 3D combat
        184 if capture.saved == 1 => {
            snap(&mut commands, format!("{dir}/02-combat-3d.png"));
            capture.saved = 2;
        }
        // Prepare Shot 3: Level-up CHOICE modal over live 3D battlefield
        200 if capture.saved == 2 => {
            sim.0.combat.auto = false;
            sim.0.combat.draft(false);
            sim.0.mode = CHOICE;
        }
        214 if capture.saved == 2 => {
            snap(&mut commands, format!("{dir}/03-choice-3d.png"));
            capture.saved = 3;
        }
        // Prepare Shot 4: Boss Dreadnought battle with broken wing pod & active air-raid strike
        230 if capture.saved == 3 => {
            sim.0 = sim_core::new_flight();
            sim.0.combat.route = QUICK;
            sim.0.combat.auto = true;
            sim.0.action(START);
            let dirs = [RIGHT, DOWN, LEFT, UP];
            for i in 0..6400 {
                let mut inp = flight::Input::default();
                inp.held = dirs[(i / 40) % 4];
                if i % 90 == 0 {
                    inp.held |= BOOST;
                }
                sim.0.tick(&inp);
                if sim.0.combat.boss() && sim.0.combat.boss_parts != 0b11 {
                    break;
                }
                if sim.0.combat.boss() && i > 3200 {
                    if sim.0.combat.enemies[sim.0.combat.boss_slot as usize].at.y > -120.0 {
                        break;
                    }
                }
            }
        }
        244 if capture.saved == 3 => {
            snap(&mut commands, format!("{dir}/04-boss-3d.png"));
            capture.saved = 4;
        }
        // Prepare Shot 5: Classic 3D Ring Course
        260 if capture.saved == 4 => {
            sim.0 = sim_core::new_flight();
            sim.0.action(SWAP);
            sim.0.action(START);
            for _ in 0..85 {
                let mut inp = flight::Input::default();
                inp.held = BOOST;
                sim.0.tick(&inp);
            }
        }
        274 if capture.saved == 4 => {
            snap(&mut commands, format!("{dir}/05-classic-3d.png"));
            capture.saved = 5;
        }
        _ if capture.saved == 5 => {
            capture.exit_wait += 1;
            if capture.exit_wait >= 24 {
                info!("capture complete: 5 screenshots saved to {dir}");
                exit.write(AppExit::Success);
            }
        }
        _ => {}
    }
}

fn main() {
    let capture_dir = parse_capture_dir();
    let silent = capture_dir.is_some();

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "逐风 · Sky Rally 3D (Bevy)".to_string(),
            resolution: WindowResolution::new(1600, 900),
            present_mode: PresentMode::AutoVsync,
            resizable: true,
            ..default()
        }),
        ..default()
    }))
    .insert_resource(Time::<Fixed>::from_hz(120.0))
    .insert_resource(SimResource::default())
    .insert_resource(SimInput::default())
    .insert_resource(PendingActions::default())
    .insert_resource(CameraStyle::default())
    .insert_resource(ActiveTheme::default())
    .insert_resource(CaptureMode {
        dir: capture_dir,
        ..default()
    })
    .insert_non_send(AudioEngine::new(silent))
    .add_systems(
        Startup,
        (
            setup_assets,
            world3d::setup_world.after(setup_assets),
            ui::setup_ui,
        ),
    )
    .add_systems(
        Update,
        (
            input::handle_window_toggles,
            input::gather_input,
            capture_driver,
            world3d::sync_atmosphere
                .after(input::gather_input)
                .after(capture_driver),
            (
                world3d::sync_camera_and_player,
                world3d::sync_enemies_and_boss,
                world3d::sync_combat_fx,
                world3d::sync_scenery,
            )
                .after(world3d::sync_atmosphere),
            ui::rebuild_modals
                .after(input::gather_input)
                .after(capture_driver),
            ui::update_hud.after(ui::rebuild_modals),
        ),
    )
    .add_systems(FixedUpdate, world3d::step_simulation);

    app.run();
}
