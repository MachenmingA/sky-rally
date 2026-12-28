#![no_std]
#![no_main]
#![windows_subsystem = "windows"]
#![cfg_attr(lab, allow(dead_code))]
#[no_mangle]
pub static _fltused: i32 = 0;
mod air;
mod arena;
mod arsenal;
mod battle;
mod battle_ui;
mod coast;
mod color;
mod draw;
mod evolution;
mod flight;
mod forge;
mod hud;
mod island;
#[cfg(lab)]
mod lab;
mod math;
#[cfg(packet)]
mod packet;
mod sfx;
mod sky;
#[cfg(not(lab))]
mod sound;
mod typeface;
#[cfg(not(lab))]
mod win;
mod world;

use crate::{air::*, draw::*, flight::*};
unsafe extern "system" {
    fn ExitProcess(code: u32) -> !;
}
#[panic_handler]
fn fail(_: &core::panic::PanicInfo) -> ! {
    unsafe { ExitProcess(101) }
}

pub struct Screen {
    pub g: Canvas,
    pub air: Air,
}
static mut SCREEN: Screen = unsafe { core::mem::zeroed() };
static mut FLIGHT: Flight = unsafe { core::mem::zeroed() };
impl Screen {
    fn init(&mut self) {
        self.g.init();
    }
    fn render(&mut self, f: &Flight, top: usize) {
        if top == 0 {
            self.air.start_frame();
        }
        self.g.top = top as i32;
        world::draw(&mut self.g, &mut self.air, f);
        hud::draw(&mut self.g, f);
    }
}
#[cfg(lab)]
#[no_mangle]
pub extern "system" fn dll_start(_h: usize, _why: u32, _p: usize) -> i32 {
    1
}
