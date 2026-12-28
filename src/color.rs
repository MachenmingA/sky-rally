//! An indexed palette. All lighting and mist stay in the same 256 entries.
pub type Ink = u8;
pub const INK: Ink = 1;
pub const NAVY: Ink = 2;
pub const TEAL: Ink = 3;
pub const DIM: Ink = 4;
pub const WHITE: Ink = 5;
pub const PAPER: Ink = 6;
pub const GOLD: Ink = 7;
pub const ORANGE: Ink = 8;
pub const RED: Ink = 9;
pub const MINT: Ink = 10;
pub const AQUA: Ink = 11;
pub const PINK: Ink = 12;
pub const CYAN: Ink = 13;
pub const VIOLET: Ink = 14;
pub const CORAL: Ink = 15;
pub const SKY: Ink = 16; // 48 sky shades
pub const SEA: Ink = 64; // 32 water shades
pub const SUN: Ink = 96; // 8 glow, 4 wave and 4 cloud shades
pub const WAVE: Ink = 104;
pub const CLOUD: Ink = 108;
pub const MOUNT: Ink = 112; // 4 atmospheric layers
pub const LAND: Ink = 116; // 12 landscape colors x 4 fog levels
pub const SAND: Ink = LAND;
pub const ROCK: Ink = LAND + 2;
pub const LEAF: Ink = LAND + 5;
pub const FOAM: Ink = LAND + 9;
pub const PLANE: Ink = 164; // 6 material ramps x 8
pub const SCARLET: Ink = PLANE;
pub const IVORY: Ink = PLANE + 8;
pub const GLASS: Ink = PLANE + 16;
pub const METAL: Ink = PLANE + 24;
pub const YELLOW: Ink = PLANE + 32;
pub const BLUE: Ink = PLANE + 40;
pub const RING: Ink = 212; // 3 materials x 8
pub const LOCK: Ink = 220;
pub const FAR: Ink = 228;
pub const TRAIL: Ink = 236; // 5 vapor shades
pub const FLASH: Ink = 241;
pub const SHADE: Ink = 248;

#[inline]
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let f = (t.clamp(0., 1.) * 256.) as u32;
    let r = (((a & 0xff00ff) * (256 - f) + (b & 0xff00ff) * f) >> 8) & 0xff00ff;
    let g = (((a & 0x00ff00) * (256 - f) + (b & 0x00ff00) * f) >> 8) & 0x00ff00;
    r | g
}
fn ramp(dst: &mut [u32], start: Ink, n: usize, a: u32, b: u32) {
    for i in 0..n {
        dst[start as usize + i] = mix(a, b, i as f32 / (n - 1) as f32)
    }
}
fn shades(dst: &mut [u32], start: Ink, colors: [u32; 3]) {
    ramp(dst, start, 5, colors[0], colors[1]);
    ramp(dst, start + 4, 4, colors[1], colors[2]);
}
pub fn palette(p: &mut [u32; 256], theme: usize) {
    p[..16].copy_from_slice(&[
        0x000a1c, 0x081b34, 0x0d3050, 0x135073, 0x94c6ce, 0xfffdf1, 0xfff1cd, 0xffd34e, 0xff8333,
        0xff4948, 0x62ffcb, 0x29dada, 0xff68b0, 0x57eaff, 0xbba1ff, 0xff365b,
    ]);
    let (sky, sea, sun, waves, cloud, mount, land, mist) = match theme {
        1 => (
            [0x514592, 0xf58883, 0xffd782],
            [0xffbd84, 0xb95d78, 0x362758],
            [0xff8b55, 0xfff7c6],
            [0x7f4373, 0xe78c88, 0xffb47f, 0xffe6a6],
            [0xc05e80, 0xe68381, 0xffb37c, 0xffe9ae],
            [0xec9576, 0xca7481, 0x965177, 0x6c4169],
            [
                0xffcc75, 0xe87e49, 0x4b2953, 0x79415c, 0xc56a63, 0x29254a, 0x543053, 0x96505b,
                0xeb845b, 0xffb794, 0x803766, 0xbe5f7d,
            ],
            0xf39877,
        ),
        2 => (
            [0x08102e, 0x214990, 0xfc85a3],
            [0x9078b0, 0x205198, 0x07182e],
            [0x577ae1, 0xe9ffff],
            [0x13376f, 0x3577ab, 0x64cadb, 0xc2feff],
            [0x393570, 0x574b96, 0x8367a3, 0xffb6bb],
            [0xb16e9e, 0x785389, 0x453977, 0x29265d],
            [
                0x62c0db, 0x4184b4, 0x0a1537, 0x1a2950, 0x304a88, 0x081129, 0x142347, 0x1a5372,
                0x2c859b, 0x66d1e0, 0x132e61, 0x1a5685,
            ],
            0xa067ab,
        ),
        _ => (
            [0x1461b3, 0x41cce2, 0xfff3bd],
            [0xaff4df, 0x1cb7bd, 0x07507d],
            [0xffd975, 0xffffeb],
            [0x0e8eaa, 0x50d9ce, 0x90f8da, 0xeaffdf],
            [0x70bdd7, 0xa5e4ec, 0xe0faf2, 0xfffdeb],
            [0xb0ded6, 0x74c6cf, 0x4da9bf, 0x3688a4],
            [
                0xffeaad, 0xe4ab70, 0x163555, 0x2b5471, 0x648599, 0x074454, 0x086864, 0x249977,
                0x8ec75a, 0xfffeea, 0x117e91, 0x3dd4c0,
            ],
            0xa3e2df,
        ),
    };
    ramp(p, SKY, 29, sky[0], sky[1]);
    ramp(p, SKY + 28, 20, sky[1], sky[2]);
    ramp(p, SEA, 11, sea[0], sea[1]);
    ramp(p, SEA + 10, 22, sea[1], sea[2]);
    ramp(p, SUN, 8, sun[0], sun[1]);
    p[104..108].copy_from_slice(&waves);
    p[108..112].copy_from_slice(&cloud);
    p[112..116].copy_from_slice(&mount);
    for level in 0..4 {
        for i in 0..12 {
            p[LAND as usize + level * 12 + i] = mix(land[i], mist, [0., 0.24, 0.49, 0.72][level]);
        }
    }
    shades(p, SCARLET, [0x511730, 0xe32325, 0xff8150]);
    shades(p, IVORY, [0x33516a, 0xf9dcaa, 0xfffef2]);
    shades(p, GLASS, [0x091833, 0x14688b, 0x8ffff4]);
    shades(p, METAL, [0x0a192e, 0x50607c, 0xc6dedb]);
    shades(p, YELLOW, [0x9b3923, 0xffb91b, 0xfff286]);
    shades(p, BLUE, [0x0e2256, 0x225bb6, 0x5ad1fa]);
    shades(p, RING, [0xa64118, 0xffb018, 0xffffb0]);
    shades(p, LOCK, [0x0c6a6c, 0x14f6ae, 0xf6ffce]);
    shades(p, FAR, [0xbc7435, 0xffd04e, 0xfffed0]);
    ramp(p, TRAIL, 5, waves[1], 0xfffef0);
    ramp(p, FLASH, 7, 0xff8333, 0xfffee7);
    ramp(p, SHADE, 8, 0x031124, 0x163c56);
}
