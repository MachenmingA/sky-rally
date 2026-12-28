//! Short, original effects generated as the game runs. Independent voices use
//! no sample files. Fixed allocations put a hard ceiling on polyphony.
use crate::math::*;
pub const RATE: u32 = 24000;
pub const FRAMES: usize = 360;
pub const KINDS: usize = 15;
const VOICES: usize = 10;
#[derive(Clone, Copy, Default)]
struct Voice {
    id: u8,
    wave: u8,
    pos: u16,
    len: u16,
    initial: f32,
    end: f32,
    phase: f32,
    gain: f32,
    noise: f32,
    filtered: f32,
    state: u32,
}
impl Voice {
    fn make(id: u8, seed: u32) -> Self {
        // Length in ms, pitch sweep in Hz, gain, noise level, waveshape.
        let (ms, start, end, gain, noise, wave) = match id {
            0 => (62, 570., 106., 0.090, 0.20, 1),    // cannon
            1 => (144, 285., 61., 0.12, 0.80, 0),     // missile burn
            2 => (108, 1590., 183., 0.055, 0.40, 3),  // chain arc
            3 => (157, 166., 58., 0.177, 0.30, 2),    // shield hit
            4 => (120, 545., 1210., 0.058, 0.015, 1), // healing
            5 => (441, 196., 36., 0.29, 0.74, 4),     // pulse
            6 => (355, 118., 221., 0.16, 0.13, 2),    // boss entry
            7 => (112, 244., 42., 0.154, 0.65, 0),    // chassis breakup
            8 => (600, 123., 29., 0.33, 0.83, 4),     // boss explosion
            9 => (146, 690., 1080., 0.080, 0.02, 1),  // card choice
            10 => (230, 335., 1350., 0.102, 0.03, 1), // powerup
            11 => (52, 620., 161., 0.080, 0.6, 3),    // kinetic spark
            12 => (147, 160., 46., 0.20, 0.50, 2),    // heavy hit
            13 => (74, 1090., 1660., 0.022, 0.08, 1), // pickup
            _ => (625, 99., 32., 0.27, 0.64, 2),      // delayed hull collapse
        };
        let var = 1. + signed(seed) * 0.067;
        Self {
            id,
            wave,
            pos: 0,
            len: (ms * 24) as u16,
            initial: start * var,
            end: end * var,
            phase: 0.,
            gain,
            noise,
            filtered: 0.,
            state: hash(seed) | 1,
        }
    }
    fn sample(&mut self) -> f32 {
        let a = self.pos as f32 / self.len as f32;
        let decay = 1. - a;
        let pitch = lerp(self.end, self.initial, decay * decay * decay);
        self.phase = fract(self.phase + pitch / RATE as f32);
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        let noise = self.state as i32 as f32 / 2147483648.;
        self.filtered += (noise - self.filtered) * (0.14 + 0.55 * decay * decay);
        let base = sin(self.phase * TAU);
        let character = match self.wave {
            1 => base * 0.8 + sin(self.phase * TAU * 2.03) * 0.20,
            2 => base * 0.73 + sin(self.phase * TAU * 1.48) * 0.34,
            3 => base * (0.63 + 0.37 * sin(a * 42.)) + sin(self.phase * TAU * 3.2) * 0.15,
            4 => base * (0.73 + 0.27 * sin(52. * a)) + self.filtered * 0.58,
            _ => base,
        };
        let attack = (self.pos as f32 / 27.).min(1.);
        self.pos += 1;
        (character * (1. - self.noise * 0.44) + self.filtered * self.noise * 1.82)
            * self.gain
            * attack
            * decay
            * decay
    }
}
#[derive(Default)]
pub struct Mixer {
    voices: [Voice; VOICES],
    next: usize,
    seed: u32,
    cool: [u16; KINDS],
}
impl Mixer {
    pub fn begin(&mut self, flags: u16) {
        if !self.alive() {
            self.cool.fill(0);
        }
        for i in 0..KINDS {
            if flags & (1 << i) == 0 || self.cool[i] > 0 {
                continue;
            }
            let ms = match i {
                0 => 70,
                1 => 110,
                2 => 130,
                7 => 64,
                11 => 67,
                12 => 126,
                13 => 165,
                _ => 90,
            };
            self.cool[i] = ms * 24;
            self.seed = hash(self.seed.wrapping_add(i as u32 + 1));
            let slot = self
                .voices
                .iter()
                .position(|v| v.pos >= v.len)
                .unwrap_or_else(|| {
                    let mut found = self.next;
                    for j in 0..VOICES {
                        let ix = (self.next + j) % VOICES;
                        if !matches!(self.voices[ix].id, 5 | 8 | 10 | 14) {
                            found = ix;
                            break;
                        }
                    }
                    found
                });
            self.voices[slot] = Voice::make(i as u8, self.seed);
            self.next = (slot + 1) % VOICES;
        }
    }
    pub fn alive(&self) -> bool {
        self.voices.iter().any(|v| v.pos < v.len)
    }
    pub fn fill(&mut self, dst: &mut [i16]) {
        for c in &mut self.cool {
            *c = c.saturating_sub(dst.len() as u16)
        }
        for sample in dst {
            let mut amp: f32 = 0.;
            for v in &mut self.voices {
                if v.pos < v.len {
                    amp += v.sample();
                }
            }
            // Soft limiter holds the loudest overlapping impacts below full scale.
            *sample = (amp / (1. + amp.abs()) * 27500.) as i16;
        }
    }
}
#[cfg(lab)]
#[no_mangle]
pub unsafe extern "C" fn render_fx(dst: *mut i16, len: usize, flags: u16) {
    let mut m = Mixer::default();
    m.begin(flags);
    m.fill(core::slice::from_raw_parts_mut(dst, len));
}
