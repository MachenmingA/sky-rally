//! Build-time test harness only. This module is never linked into the game.
use crate::*;
use core::{mem::size_of, ptr::*};
fn game() -> &'static mut Flight {
    unsafe { &mut *addr_of_mut!(FLIGHT) }
}
#[no_mangle]
pub extern "C" fn fresh(i: usize) {
    let f = game();
    f.course = i % COURSE_COUNT;
    f.mode = MENU;
    f.reset();
    unsafe {
        (*addr_of_mut!(SCREEN)).init();
    }
}
#[no_mangle]
pub extern "C" fn clear_all() {
    unsafe {
        write_bytes(addr_of_mut!(FLIGHT), 0, 1);
    }
    fresh(0)
}
#[no_mangle]
pub extern "C" fn event(k: u32) {
    game().action(k)
}
#[no_mangle]
pub extern "C" fn step_n(k: u32, n: u32) {
    let f = game();
    let input = Input {
        held: k,
        ..Default::default()
    };
    for _ in 0..n {
        f.tick(&input)
    }
}
#[no_mangle]
pub extern "C" fn read_state(ptr: *mut f32) {
    let f = game();
    let target = f.gate(0);
    let data = [
        f.x,
        f.y,
        f.vx,
        f.vy,
        f.bank,
        f.pitch,
        f.distance,
        f.speed,
        f.time,
        f.fuel,
        f.mode as f32,
        f.done as f32,
        f.hits as f32,
        f.stars as f32,
        f.streak as f32,
        f.score as f32,
        f.shield as f32,
        f.course as f32,
        f.last as f32,
        f.turbo,
        target.x,
        target.y,
        f.radius(),
        f.best[f.course].score as f32,
        f.award() as f32,
        f.best_streak as f32,
        f.best[f.course].badge as f32,
        f.new_record as u8 as f32,
        f.reward as f32,
        f.track().len as f32,
        f.theme() as f32,
        f.challenge(),
    ];
    unsafe { copy_nonoverlapping(data.as_ptr(), ptr, data.len()) }
}
static mut COMBINED: [u8; W * H] = [0; W * H];
#[no_mangle]
pub extern "C" fn image(pal: *mut u32) -> *const u8 {
    let s = unsafe { &mut *addr_of_mut!(SCREEN) };
    let dest = addr_of_mut!(COMBINED).cast::<u8>();
    for top in (0..H).step_by(ROWS) {
        s.render(game(), top);
        unsafe { copy_nonoverlapping(s.g.px.as_ptr(), dest.add(top * W), ROWS * W) }
    }
    if !pal.is_null() {
        unsafe { copy_nonoverlapping(s.g.bmp.pal.as_ptr(), pal, 256) }
    }
    dest
}
#[no_mangle]
pub extern "C" fn bytes() -> u32 {
    (size_of::<Flight>() + size_of::<Screen>() + size_of::<Input>()) as u32
}
#[cfg(packet)]
#[no_mangle]
pub extern "C" fn pack_test(data: *mut u8) -> usize {
    let buf = unsafe { &mut *data.cast::<crate::packet::Packet>() };
    buf.encode(unsafe { &mut *addr_of_mut!(SCREEN) }, game())
}
#[no_mangle]
pub extern "C" fn place(x: f32, y: f32, z: f32, dx: f32, dy: f32) {
    let f = game();
    f.x = x;
    f.y = y;
    f.distance = z;
    f.vx = dx;
    f.vy = dy;
}
#[no_mangle]
pub extern "C" fn drive(frames: u32, render: bool, boost: bool) -> u32 {
    let mut crosses = 0;
    let f = game();
    for q in 0..frames {
        if f.mode != PLAY {
            break;
        }
        let target = f.gate(0);
        let dx = target.x - f.x - 0.0714 * f.vx;
        let dy = target.y - f.y - 0.0714 * f.vy;
        let k = (if dx > 0.085 {
            RIGHT
        } else if dx < -0.085 {
            LEFT
        } else {
            0
        }) | (if dy > 0.085 {
            UP
        } else if dy < -0.085 {
            DOWN
        } else {
            0
        }) | (if boost { BOOST } else { 0 });
        let input = Input {
            held: k,
            ..Default::default()
        };
        let n = f.done;
        for _ in 0..2 {
            f.tick(&input)
        }
        if f.done != n {
            crosses += 1
        }
        if render && q % 2 == 0 {
            for top in (0..H).step_by(ROWS) {
                unsafe {
                    (*addr_of_mut!(SCREEN)).render(f, top);
                }
            }
        }
    }
    crosses
}
#[no_mangle]
pub extern "C" fn follow_pointer(frames: u32, boost: bool) -> u32 {
    let f = game();
    for _ in 0..frames {
        if f.mode != PLAY {
            break;
        }
        let world = f.gate(0) + math::Z * (f.travel + VIEW);
        let a = f.camera().project(world);
        let input = Input {
            held: if boost { BOOST } else { 0 },
            pointer: true,
            mx: math::round(a.x).clamp(0, 479),
            my: math::round(a.y).clamp(0, 269),
        };
        for _ in 0..4 {
            f.tick(&input);
        }
    }
    f.hits
}
#[no_mangle]
pub extern "C" fn buttons() -> u32 {
    let f = game();
    f.mode = MENU;
    hud::cursor(f, 87, 211);
    hud::action_at(f, 87, 211) + hud::action_at(f, 193, 256)
}
