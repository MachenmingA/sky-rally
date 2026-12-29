//! Build-time test harness only. This module is never linked into the game.
use crate::*;
use core::{mem::size_of, ptr::*};
fn game() -> &'static mut Flight {
    unsafe { &mut *addr_of_mut!(FLIGHT) }
}
#[no_mangle]
pub extern "C" fn fresh(i: usize) {
    let f = game();
    f.classic = true;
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
static mut COMBINED: [u8; RW * H * SS] = [0; RW * H * SS];
#[no_mangle]
pub extern "C" fn image(pal: *mut u32) -> *const u8 {
    let s = unsafe { &mut *addr_of_mut!(SCREEN) };
    let dest = addr_of_mut!(COMBINED).cast::<u8>();
    for top in (0..H).step_by(ROWS) {
        s.render(game(), top);
        unsafe { copy_nonoverlapping(s.g.px.as_ptr(), dest.add(top * RW * SS), ROWS * RW * SS) }
    }
    if !pal.is_null() {
        unsafe { copy_nonoverlapping(s.g.bmp.pal.as_ptr(), pal, 256) }
    }
    dest
}
#[no_mangle]
pub extern "C" fn draw_scale() -> u32 {
    SS as u32
}
#[no_mangle]
pub extern "C" fn bytes() -> u32 {
    (size_of::<Flight>() + size_of::<Screen>() + size_of::<Input>()) as u32
}
#[cfg(packet)]
#[no_mangle]
pub extern "C" fn packet_capacity() -> usize {
    crate::packet::LIMIT
}
#[cfg(packet)]
#[no_mangle]
pub extern "C" fn pack_frame(data: *mut u8, capacity: usize) -> usize {
    if capacity < crate::packet::LIMIT
        || data.is_null()
        || !data.cast::<crate::packet::Packet>().is_aligned()
    {
        return 0;
    }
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

#[no_mangle]
pub extern "C" fn combat_start(seed: u32, primary: usize, hard: i32, auto: i32, play: i32) {
    clear_all();
    let f = game();
    f.classic = false;
    f.combat.route = battle::QUICK;
    f.combat.hard = hard != 0;
    f.combat.auto = auto != 0;
    f.combat.loadout = primary % 3;
    f.seed = seed;
    if play != 0 {
        f.action(ACCEPT)
    }
}
#[no_mangle]
pub extern "C" fn point_at(x: i32, y: i32) -> u32 {
    let f = game();
    hud::cursor(f, x, y);
    hud::action_at(f, x, y)
}
#[no_mangle]
pub extern "C" fn drag(mx: i32, my: i32, n: u32) {
    let f = game();
    let input = Input {
        mx,
        my,
        pointer: true,
        held: 0,
    };
    for _ in 0..n {
        f.tick(&input)
    }
}
#[no_mangle]
pub extern "C" fn test_card(id: usize) {
    let b = &mut game().combat;
    if id < arsenal::CARD_COUNT {
        if id < arsenal::LIMIT && b.build.rank[id] >= arsenal::cap(id) {
            return;
        }
        b.build.cards[0] = id as u8;
        if !b.choose(0) {
            b.choose(0);
        }
    }
}
#[no_mangle]
pub extern "C" fn test_hit() {
    let b = &mut game().combat;
    b.hp = 1;
    b.shield = 0;
    b.enemy_shots[0] = battle::Pellet {
        at: battle::O,
        v: battle::O,
        ttl: 90,
    };
}
#[no_mangle]
pub extern "C" fn sound_events() -> u16 {
    core::mem::take(&mut game().combat.sound_events)
}
#[no_mangle]
pub extern "C" fn mixer_reset() {
    unsafe {
        core::ptr::write(addr_of_mut!(MIXER), sfx::Mixer::default());
    }
}
static mut MIXER: sfx::Mixer = unsafe { core::mem::zeroed() };
#[no_mangle]
pub unsafe extern "C" fn game_sound(dst: *mut i16, n: usize) {
    let m = &mut *addr_of_mut!(MIXER);
    m.begin(sound_events());
    m.fill(core::slice::from_raw_parts_mut(dst, n));
}
#[no_mangle]
pub extern "C" fn craft_fx(id: u32, age: u8) {
    let b = &mut game().combat;
    b.enemies.fill(battle::Foe::default());
    b.sparks.fill(battle::Burst::default());
    b.sparks[0] = battle::Burst {
        at: battle::pt(-78., 0.),
        kind: id as u8,
        age,
        duration: 24,
        scale: 36,
        seed: 871,
    };
}
#[no_mangle]
pub extern "C" fn flight_pose(n: u32, bank: f32) {
    let b = &mut game().combat;
    b.heading = battle::circle(n as f32 * math::TAU / 32.);
    b.bank = bank;
    b.enemies.fill(battle::Foe::default());
    b.shield = 0;
}
#[no_mangle]
pub extern "C" fn battle_state(out: *mut u32) {
    let f = game();
    let b = &f.combat;
    let data = [
        f.mode as u32,
        b.ticks,
        b.area,
        b.wave,
        b.bosses,
        b.boss_slot as u32,
        b.score,
        b.kills,
        b.hp as u32,
        b.max_hp as u32,
        b.saved as u32,
        b.energy as u32,
        b.combo as u32,
        b.high as u32,
        b.build.level as u32,
        b.xp as u32,
        b.need() as u32,
        b.build.cursor as u32,
        b.build.cards[0] as u32,
        b.build.cards[1] as u32,
        b.build.cards[2] as u32,
        b.build.rerolls as u32,
        b.build.rare as u32,
        b.enemies.iter().filter(|e| e.alive()).count() as u32,
        b.shots.iter().filter(|e| e.time > 0).count() as u32,
        b.gems.iter().filter(|e| e.kind > 0).count() as u32,
        b.auto as u32,
        b.hard as u32,
        b.loadout as u32,
        b.hit_count,
        b.launch_count,
        b.made,
        b.loot_count,
        b.pulse as u32,
        b.shield as u32,
        b.finish as u32,
        b.sky.x.to_bits(),
        b.sky.y.to_bits(),
        f.classic as u32,
        b.build.bonus as u32,
        b.fog as u32,
        b.boss_hp as u32,
        b.frenzy as u32,
        b.frenzies as u32,
        b.nova_count as u32,
        b.stop as u32,
        b.build.revived as u32,
        b.build.count() as u32,
    ];
    unsafe {
        copy_nonoverlapping(data.as_ptr(), out, data.len());
        for i in 0..arsenal::LIMIT {
            *out.add(data.len() + i) = b.build.rank[i] as u32;
        }
    }
}
#[no_mangle]
pub extern "C" fn voyage_state(out: *mut u32) {
    let f = game();
    let b = &f.combat;
    let data = [
        b.route as u32,
        b.legs(),
        b.duration(),
        b.threat(),
        b.event() as u32,
        b.elites as u32,
        b.wounds as u32,
        b.barrages as u32,
        b.dodges as u32,
        b.strike.timer as u32,
        b.strike.layout as u32,
        b.strike.dangerous() as u32,
        b.nova_lock as u32,
        b.build.pending as u32,
        f.page as u32,
        b.enemy_shots.iter().filter(|p| p.ttl > 0).count() as u32,
        b.enemies
            .iter()
            .filter(|p| p.alive() && p.kind == battle::ELITE)
            .count() as u32,
        f.ticks,
        b.enemies
            .get(b.boss_slot as usize)
            .map(|e| e.hp.max(0) as u32)
            .unwrap_or(0),
        b.best[b.score_slot()],
    ];
    unsafe {
        copy_nonoverlapping(data.as_ptr(), out, data.len());
        for i in 0..6 {
            *out.add(data.len() + i) = b.build.path[i] as u32;
            *out.add(data.len() + 6 + i) = b.build.finish[i] as u32;
        }
    }
}
#[no_mangle]
pub extern "C" fn plan_for(id: usize) -> u8 {
    game().combat.plans[id % arsenal::WEAPONS]
}
#[no_mangle]
pub extern "C" fn pending_card(id: usize) {
    let f = game();
    f.combat.build.cards[0] = id.min(arsenal::CARD_COUNT - 1) as u8;
    f.combat.build.cursor = 0;
    f.combat.build.pending = 0;
    f.suspended = true;
    f.mode = arsenal::CHOICE;
}
#[no_mangle]
pub extern "C" fn linked_count(src: usize, dest: usize) -> u32 {
    game().combat.relay_events[src % arsenal::WEAPONS][dest % arsenal::WEAPONS]
}
#[no_mangle]
pub extern "C" fn next_partner(src: usize) -> i32 {
    game()
        .combat
        .partner(src % arsenal::WEAPONS)
        .map(|v| v as i32)
        .unwrap_or(-1)
}
#[no_mangle]
pub extern "C" fn boss_break_state(ptr: *mut u32) {
    let b = &game().combat;
    let data = [
        b.boss_parts as u32,
        b.part_hp[0].max(0) as u32,
        b.part_hp[1].max(0) as u32,
        b.parts_broken as u32,
        b.pod_wreck[0].life as u32,
        b.pod_wreck[1].life as u32,
    ];
    unsafe { copy_nonoverlapping(data.as_ptr(), ptr, data.len()) }
}
