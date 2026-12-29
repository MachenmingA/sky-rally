#![allow(dead_code, unused_imports)]

#[path = "../../../src/math.rs"]
pub mod math;
#[path = "../../../src/color.rs"]
pub mod color;
#[path = "../../../src/arsenal.rs"]
pub mod arsenal;
#[path = "../../../src/evolution.rs"]
pub mod evolution;
#[path = "../../../src/flight.rs"]
pub mod flight;
#[path = "../../../src/battle.rs"]
pub mod battle;
#[path = "../../../src/sfx.rs"]
pub mod sfx;

pub mod draw {
    use crate::math::{lerp, V};

    #[derive(Clone, Copy, Default)]
    pub struct P {
        pub x: f32,
        pub y: f32,
        pub q: f32,
    }

    #[inline]
    pub const fn p(x: f32, y: f32) -> P {
        P { x, y, q: 0. }
    }

    impl P {
        #[inline]
        pub fn offset(self, dx: f32, dy: f32) -> P {
            P {
                x: self.x + dx,
                y: self.y + dy,
                q: self.q,
            }
        }
        #[inline]
        pub fn mix(self, b: P, t: f32) -> P {
            P {
                x: lerp(self.x, b.x, t),
                y: lerp(self.y, b.y, t),
                q: lerp(self.q, b.q, t),
            }
        }
    }

    #[derive(Clone, Copy)]
    pub struct Camera {
        pub eye: V,
        pub f: f32,
        pub hy: f32,
        pub cx: f32,
    }

    impl Camera {
        #[inline]
        pub fn project(&self, w: V) -> P {
            let a = w - self.eye;
            let z = a.z.max(0.25);
            let s = self.f / z;
            P {
                x: self.cx + a.x * s,
                y: self.hy - a.y * s,
                q: 245760. / z,
            }
        }
        #[inline]
        pub fn factor(&self, z: f32) -> f32 {
            self.f / (z - self.eye.z).max(0.25)
        }
    }
}

pub mod coast {
    pub const CAM_ZOOM: f32 = 0.74;
    pub const CAM_ORIGIN_Y: f32 = 152.;
    pub const CAM_PITCH: f32 = 0.66;

    #[derive(Clone, Copy, Debug)]
    pub struct SeaTheme {
        pub deep: u32,
        pub mid: u32,
        pub shallow: u32,
        pub foam: u32,
        pub sky: u32,
        pub fog: u32,
        pub sand: u32,
        pub foliage: u32,
        pub sun_color: u32,
        pub sun_intensity: f32,
        pub ambient_color: u32,
        pub ambient_brightness: f32,
        pub cloud_tint: u32,
    }

    pub fn sea_theme_rgb(theme: usize) -> SeaTheme {
        let (deep, mid, shallow, foam) = match theme {
            1 => (0x372451, 0x75466d, 0xad5977, 0xffaa70), // 赤霞浅湾
            2 => (0x06142f, 0x102455, 0x154178, 0x468fc9), // 极夜群岛
            3 => (0x052c43, 0x07605e, 0x148171, 0x78c9a4), // 翡翠暗礁
            4 => (0x451e3d, 0x72364d, 0xad563a, 0xffb761), // 流火海峡
            5 => (0x100e36, 0x292765, 0x503987, 0x866cc1), // 月影深湾
            6 => (0x123053, 0x1a546e, 0x2e8297, 0x98cfdf), // 浮冰水道
            7 => (0x341645, 0x54285d, 0x973c6a, 0xff9150), // 暮光断崖
            8 => (0x0a092b, 0x181744, 0x293671, 0x8756b8), // 风暴中心
            _ => (0x0e3252, 0x096182, 0x128f9e, 0x73d9c3), // 碧潮海域
        };
        let (sky, fog, sun_color, sun_intensity, ambient_color, ambient_brightness, cloud_tint) =
            match theme {
                1 => (0xc87478, 0xe8a088, 0xffcb94, 14500.0, 0xffb8a0, 360.0, 0xffdcc8),
                2 => (0x162d59, 0x264173, 0x9dc4ff, 6800.0, 0x5f88c9, 280.0, 0x9cb4d6),
                3 => (0x4ea8a8, 0x85cbbf, 0xf2ffe8, 15000.0, 0x96e0d2, 380.0, 0xe6f7f2),
                4 => (0x8c4442, 0xc46b54, 0xffb878, 14000.0, 0xff9c70, 320.0, 0xffcdb0),
                5 => (0x2a2460, 0x453b82, 0xc5b8ff, 7800.0, 0x8a7bc9, 290.0, 0xbab0df),
                6 => (0x6aa3ba, 0xa8d4e0, 0xf2fbff, 15500.0, 0xbce6f2, 460.0, 0xf0faff),
                7 => (0x7c3b64, 0xc76d72, 0xffad73, 13000.0, 0xe6948a, 340.0, 0xffd0b5),
                8 => (0x1d1c47, 0x35326b, 0xa89aff, 8200.0, 0x7669bd, 300.0, 0x9e97c9),
                _ => (0x48a8d8, 0x95dbde, 0xfff5d6, 17500.0, 0x9ee0ff, 440.0, 0xf5fbff),
            };
        let (sand, foliage) = match theme {
            1 => (0xd6a674, 0xc45e45),
            2 => (0x6c8ca8, 0x2f6c78),
            4 => (0xb58164, 0x9c4e4a),
            5 | 8 => (0x7982a6, 0x3e5287),
            6 => (0xa4d0dc, 0x629bb0),
            7 => (0xc48b78, 0xa64e78),
            _ => (0xe5c88a, 0x389458),
        };
        SeaTheme {
            deep,
            mid,
            shallow,
            foam,
            sky,
            fog,
            sand,
            foliage,
            sun_color,
            sun_intensity,
            ambient_color,
            ambient_brightness,
            cloud_tint,
        }
    }
}

pub fn new_flight() -> flight::Flight {
    let mut f: flight::Flight = unsafe { core::mem::zeroed() };
    f.sound = true;
    f.seed = 0x51a7_2026;
    f.reset();
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_to_play_transition() {
        let mut f = new_flight();
        assert_eq!(f.mode, flight::MENU);
        f.action(flight::START);
        assert_eq!(f.mode, flight::PLAY);
        assert!(f.combat.hp > 0);
    }

    #[test]
    fn combat_circling_runs_cleanly() {
        let mut f = new_flight();
        f.combat.route = battle::QUICK;
        f.combat.auto = true;
        f.action(flight::START);
        let dirs = [flight::RIGHT, flight::DOWN, flight::LEFT, flight::UP];
        for i in 0..3600 {
            let mut input = flight::Input::default();
            input.held = dirs[(i / 45) % 4];
            if i % 120 == 0 {
                input.held |= flight::BOOST;
            }
            f.tick(&input);
        }
        assert!(f.combat.wave > 0 || f.combat.bosses > 0 || f.combat.kills > 0);
        assert!(f.combat.kills > 10, "expected kills, got {}", f.combat.kills);
    }

    #[test]
    fn sfx_mixer_generates_bounded_pcm() {
        let mut mixer = sfx::Mixer::default();
        mixer.begin(0b111);
        let mut buf = [0i16; 1024];
        mixer.fill(&mut buf);
        let max_abs = buf.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(max_abs > 100, "expected audible signal, got {max_abs}");
        assert!(max_abs <= 27500, "exceeded soft limiter bound: {max_abs}");
    }
}
