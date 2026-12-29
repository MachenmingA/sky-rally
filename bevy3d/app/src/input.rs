use bevy::picking::hover::HoverMap;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use sim_core::arsenal::{CARDS, LEVEL, ROLL, SOUND, SWAP};
use sim_core::battle::{BOT, PAIRING, PARTNERS};
use sim_core::evolution::{ATLAS, BOOK, ROUTE, TRACKS as PAGES};
use sim_core::flight::{
    self, ACCEPT, BACK, BOOST, DOWN, HELP, LEFT, MENU, PAUSE, PLAY, RETRY, RIGHT, START, UP,
};

use crate::world3d::{CameraStyle, SimResource};

#[derive(Resource, Default)]
pub struct PendingActions(pub Vec<u32>);

#[derive(Resource, Default)]
pub struct SimInput(pub flight::Input);

#[derive(Resource, Default)]
pub struct CaptureMode {
    pub dir: Option<String>,
    pub frame: u32,
    pub saved: u8,
    pub exit_wait: u32,
}

pub fn toggle_fullscreen(window: &mut Window) {
    window.mode = match window.mode {
        WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        _ => WindowMode::Windowed,
    };
}

pub fn gather_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    hover_map: Option<Res<HoverMap>>,
    mut sim: ResMut<SimResource>,
    mut sim_input: ResMut<SimInput>,
    mut pending: ResMut<PendingActions>,
    mut cam_style: ResMut<CameraStyle>,
    capture: Res<CaptureMode>,
) {
    if capture.dir.is_some() {
        sim_input.0 = flight::Input::default();
        return;
    }

    if keys.just_pressed(KeyCode::F2) {
        cam_style.low_chase = !cam_style.low_chase;
    }

    let mut actions: Vec<u32> = std::mem::take(&mut pending.0);

    // Special UI action sentinel for fullscreen toggle from button click.
    actions.retain(|&a| a != u32::MAX);

    let mode = sim.0.mode;
    let in_play = mode == PLAY;

    let map_just = |code: KeyCode, flag: u32, out: &mut Vec<u32>| {
        if keys.just_pressed(code) {
            out.push(flag);
        }
    };

    if in_play {
        map_just(KeyCode::Escape, BACK, &mut actions);
        map_just(KeyCode::KeyP, PAUSE, &mut actions);
        map_just(KeyCode::KeyR, RETRY, &mut actions);
        map_just(KeyCode::KeyM, SOUND, &mut actions);
        map_just(KeyCode::KeyT, BOT, &mut actions);
        map_just(KeyCode::KeyG, BOOK, &mut actions);
        map_just(KeyCode::KeyC, PARTNERS, &mut actions);
        map_just(KeyCode::Space, BOOST, &mut actions);
        if mouse.just_pressed(MouseButton::Right) {
            actions.push(BOOST);
        }
    } else {
        map_just(KeyCode::Escape, BACK, &mut actions);
        map_just(KeyCode::Enter, ACCEPT, &mut actions);
        map_just(KeyCode::Space, if mode == MENU { START } else { BOOST }, &mut actions);
        map_just(KeyCode::ArrowLeft, LEFT, &mut actions);
        map_just(KeyCode::KeyA, LEFT, &mut actions);
        map_just(KeyCode::ArrowRight, RIGHT, &mut actions);
        map_just(KeyCode::KeyD, RIGHT, &mut actions);
        map_just(KeyCode::ArrowUp, UP, &mut actions);
        map_just(KeyCode::KeyW, UP, &mut actions);
        map_just(KeyCode::ArrowDown, DOWN, &mut actions);
        map_just(KeyCode::KeyS, DOWN, &mut actions);
        map_just(KeyCode::KeyQ, ROUTE, &mut actions);
        map_just(KeyCode::KeyV, LEVEL, &mut actions);
        map_just(KeyCode::KeyT, BOT, &mut actions);
        map_just(KeyCode::KeyG, BOOK, &mut actions);
        map_just(KeyCode::KeyC, PARTNERS, &mut actions);
        map_just(KeyCode::KeyF, ROLL, &mut actions);
        map_just(KeyCode::KeyR, RETRY, &mut actions);
        map_just(KeyCode::KeyP, PAUSE, &mut actions);
        map_just(KeyCode::KeyH, HELP, &mut actions);
        map_just(KeyCode::KeyM, SOUND, &mut actions);
        map_just(KeyCode::Tab, SWAP, &mut actions);
        map_just(KeyCode::Digit1, if matches!(mode, ATLAS | PAIRING) { PAGES[0] } else { CARDS[0] }, &mut actions);
        map_just(KeyCode::Digit2, if matches!(mode, ATLAS | PAIRING) { PAGES[1] } else { CARDS[1] }, &mut actions);
        map_just(KeyCode::Digit3, if matches!(mode, ATLAS | PAIRING) { PAGES[2] } else { CARDS[2] }, &mut actions);
        map_just(KeyCode::Digit4, PAGES[3], &mut actions);
        map_just(KeyCode::Digit5, PAGES[4], &mut actions);
        map_just(KeyCode::Digit6, PAGES[5], &mut actions);
    }

    for act in actions {
        sim.0.action(act);
    }

    // Continuous flight input for FixedUpdate
    let mut held = 0u32;
    if sim.0.mode == PLAY {
        if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
            held |= LEFT;
        }
        if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
            held |= RIGHT;
        }
        if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
            held |= UP;
        }
        if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
            held |= DOWN;
        }
        if keys.pressed(KeyCode::Space) || mouse.pressed(MouseButton::Right) {
            held |= BOOST;
        }
    }

    let mut pointer = false;
    let mut mx = 240;
    let mut my = 152;
    let hovering_ui = hover_map
        .as_ref()
        .map(|hm| hm.values().any(|m| !m.is_empty()))
        .unwrap_or(false);
    if sim.0.mode == PLAY && mouse.pressed(MouseButton::Left) && !hovering_ui {
        if let Some(win) = windows.iter().next() {
            if let Some(pos) = win.cursor_position() {
                let w = win.width().max(1.0);
                let h = win.height().max(1.0);
                mx = ((pos.x / w) * 480.0).clamp(0.0, 480.0) as i32;
                my = ((pos.y / h) * 270.0).clamp(0.0, 270.0) as i32;
                pointer = true;
            }
        }
    }

    sim_input.0 = flight::Input {
        held,
        pointer,
        mx,
        my,
    };
}

pub fn handle_window_toggles(
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if keys.just_pressed(KeyCode::F11) {
        if let Ok(mut win) = windows.single_mut() {
            toggle_fullscreen(&mut win);
        }
    }
}
