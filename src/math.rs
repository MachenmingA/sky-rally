//! Small, allocation-free maths for the flight model and the rasterizer.
use core::ops::{Add, Mul, Neg, Sub};
pub const PI: f32 = core::f32::consts::PI;
pub const TAU: f32 = 2.0 * PI;

#[inline]
pub fn floor(x: f32) -> i32 {
    let i = x as i32;
    i - ((i as f32 > x) as i32)
}
#[inline]
pub fn round(x: f32) -> i32 {
    floor(x + 0.5)
}
#[inline]
pub fn fract(x: f32) -> f32 {
    x - floor(x) as f32
}
#[inline]
pub fn lerp(a: f32, b: f32, f: f32) -> f32 {
    a + (b - a) * f
}
#[inline]
pub fn sq(x: f32) -> f32 {
    x * x
}
#[inline]
pub fn sqrt(x: f32) -> f32 {
    use core::arch::x86_64::*;
    unsafe { _mm_cvtss_f32(_mm_sqrt_ss(_mm_set_ss(x))) }
}
#[inline]
pub fn sin(t: f32) -> f32 {
    let mut x = t - TAU * round(t / TAU) as f32;
    if x > PI * 0.5 {
        x = PI - x
    } else if x < -PI * 0.5 {
        x = -PI - x
    }
    let z = x * x;
    x * (1.
        + z * (-0.16666667
            + z * (0.008333331 + z * (-0.000198409 + z * (0.0000027526 - z * 0.0000000239)))))
}
#[inline]
pub fn cos(t: f32) -> f32 {
    sin(t + PI * 0.5)
}
#[inline]
pub fn rot(x: f32, y: f32, angle: f32) -> (f32, f32) {
    let c = cos(angle);
    let s = sin(angle);
    (c * x - s * y, s * x + c * y)
}
#[inline]
pub fn hash(mut x: u32) -> u32 {
    x = x.wrapping_add(0x9e3779b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
#[inline]
pub fn rand(key: u32) -> f32 {
    (hash(key) >> 8) as f32 * (1.0 / 16777216.0)
}
#[inline]
pub fn signed(key: u32) -> f32 {
    rand(key) * 2. - 1.
}

#[derive(Clone, Copy, Default, Debug)]
pub struct V {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[inline]
pub const fn v(x: f32, y: f32, z: f32) -> V {
    V { x, y, z }
}
pub const X: V = v(1., 0., 0.);
pub const Y: V = v(0., 1., 0.);
pub const Z: V = v(0., 0., 1.);
impl Add for V {
    type Output = Self;
    #[inline]
    fn add(self, o: V) -> V {
        v(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V {
    type Output = Self;
    #[inline]
    fn sub(self, o: V) -> V {
        v(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    #[inline]
    fn mul(self, f: f32) -> V {
        v(self.x * f, self.y * f, self.z * f)
    }
}
impl Neg for V {
    type Output = Self;
    #[inline]
    fn neg(self) -> V {
        v(-self.x, -self.y, -self.z)
    }
}
impl V {
    #[inline]
    pub fn dot(self, o: V) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    #[inline]
    pub fn norm(self) -> V {
        self * (1. / sqrt(self.dot(self).max(0.0000001)))
    }
    #[inline]
    pub fn mix(self, o: V, t: f32) -> V {
        self + (o - self) * t
    }
}
/// Local aircraft coordinates. Positive bank lowers the starboard wing.
#[derive(Clone, Copy)]
pub struct Basis {
    pub p: V,
    pub x: V,
    pub y: V,
    pub z: V,
}
impl Basis {
    pub fn new(p: V, yaw: f32, pitch: f32, bank: f32, scale: f32) -> Self {
        let u = v(cos(yaw), 0., -sin(yaw));
        let f = v(sin(yaw), 0., cos(yaw));
        let z = f * cos(pitch) + Y * sin(pitch);
        let w = Y * cos(pitch) - f * sin(pitch);
        Self {
            p,
            x: (u * cos(bank) - w * sin(bank)) * scale,
            y: (w * cos(bank) + u * sin(bank)) * scale,
            z: z * scale,
        }
    }
    #[inline]
    pub fn pt(self, q: V) -> V {
        self.p + self.x * q.x + self.y * q.y + self.z * q.z
    }
}
