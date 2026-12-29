//! Exact-colour Sprite Forge art. Each frame is a short sequence of opaque
//! scanline runs. Transparent pixels, palettes, and PNG decoders cost no RAM
//! per instance. A run is clipped against the current raster strip.
use crate::{color::*, draw::*};
include!("atlas.rs");

pub const HIT: usize = 0;
pub const BURST: usize = 1;
pub const CHAIN: usize = 2;
pub const ICE: usize = 3;
pub const BLADE: usize = 4;
pub const PULSE: usize = 5;
pub const REPAIR: usize = 6;
pub const SHATTER: usize = 7;
pub const LINK: usize = 8;
pub const AWAKEN: usize = 9;
pub const POD_ON: usize = 9;
pub const POD_OFF: usize = 10;

pub fn palette_into(p: &mut [u32; 256]) {
    p[96..116].copy_from_slice(&COLORS);
}

pub fn landmark_palette(p: &mut [u32; 256], sea: u32, shade: f32) {
    for (i, &c) in SCENERY.iter().enumerate() {
        let idx = if i < 24 { 212 + i } else { 153 + i - 24 };
        let fog = if matches!(i, 12 | 13 | 30) {
            shade * 0.35
        } else {
            shade
        };
        p[idx] = mix(c, sea, fog);
    }
}

pub fn landmark(g: &mut Canvas, id: usize, x: i32, y: i32) {
    stamp(g, LANDMARK_BASE + id, x, y - 16, 48, 48, false)
}

pub fn emblem(g: &mut Canvas, id: usize, x: i32, y: i32, size: i32) {
    stamp(g, ADMIRAL_BASE + id, x, y, 32, size, false)
}

fn stamp(g: &mut Canvas, frame: usize, x: i32, y: i32, side: i32, size: i32, muted: bool) {
    let (left, top) = ((x - size / 2) * SS as i32, (y - size / 2) * SS as i32);
    let s = size * SS as i32;
    let y0 = g.top * SS as i32;
    let y1 = y0 + (ROWS * SS) as i32;
    if top + s <= y0 || top >= y1 || left + s <= 0 || left >= RW as i32 {
        return;
    }
    let data = &ART[OFF[frame]..OFF[frame + 1]];
    for row in data.chunks_exact(4) {
        let i = row[0] as i32;
        let j = row[1] as i32;
        let a = top + (j * s + side / 2) / side;
        let b = top + ((j + 1) * s + side / 2) / side;
        if a >= y1 {
            break;
        }
        if b <= y0 || a == b {
            continue;
        }
        let from = left + (i * s + side / 2) / side;
        let to = left + ((i + row[2] as i32) * s + side / 2) / side;
        if from >= to {
            continue;
        }
        let mut color = row[3];
        if muted {
            color = match color {
                WHITE | PAPER | CYAN | MINT => DIM,
                0..=3 => INK,
                _ => TEAL,
            };
        }
        for k in a.max(y0)..b.min(y1) {
            g.fine_span(from, to, k, color);
        }
    }
}

pub fn badge(g: &mut Canvas, id: usize, x: i32, y: i32, scale: i32, muted: bool) {
    stamp(g, id, x, y, 32, 16 * scale, muted)
}

// One-shot animations begin at the semantic hit event in the Forge clip.
// Arc wind-up is drawn continuously by the orbiting weapon before contact.
pub fn fx(g: &mut Canvas, kind: usize, x: i32, y: i32, age: u8, size: i32) {
    let (start, end, duration, hit) = FX[kind];
    let time = age as u16 * 100 / 6 + hit;
    if time >= duration {
        return;
    }
    let n = FX[0].0;
    for frame in start..end {
        if END_MS[frame - n] > time {
            stamp(g, frame, x, y, 72, size, false);
            break;
        }
    }
}
