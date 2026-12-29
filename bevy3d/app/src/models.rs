use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

fn hex(c: u32) -> [f32; 4] {
    let lin = Color::srgb_u8(((c >> 16) & 255) as u8, ((c >> 8) & 255) as u8, (c & 255) as u8)
        .to_linear();
    [lin.red, lin.green, lin.blue, 1.0]
}

#[derive(Default)]
struct MeshBuilder {
    pos: Vec<[f32; 3]>,
    nor: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

impl MeshBuilder {
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: [f32; 4]) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        let n = if n.length_squared() < 1e-6 {
            Vec3::Y
        } else {
            n
        };
        let base = self.pos.len() as u32;
        self.pos.push(a.to_array());
        self.pos.push(b.to_array());
        self.pos.push(c.to_array());
        for _ in 0..3 {
            self.nor.push(n.to_array());
            self.col.push(color);
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2]);
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: [f32; 4]) {
        self.tri(a, b, c, color);
        self.tri(a, c, d, color);
    }

    fn box_at(&mut self, center: Vec3, size: Vec3, color: [f32; 4]) {
        let h = size * 0.5;
        let (x0, x1) = (center.x - h.x, center.x + h.x);
        let (y0, y1) = (center.y - h.y, center.y + h.y);
        let (z0, z1) = (center.z - h.z, center.z + h.z);
        let p000 = Vec3::new(x0, y0, z0);
        let p100 = Vec3::new(x1, y0, z0);
        let p110 = Vec3::new(x1, y1, z0);
        let p010 = Vec3::new(x0, y1, z0);
        let p001 = Vec3::new(x0, y0, z1);
        let p101 = Vec3::new(x1, y0, z1);
        let p111 = Vec3::new(x1, y1, z1);
        let p011 = Vec3::new(x0, y1, z1);
        let shade = |k: f32| [color[0] * k, color[1] * k, color[2] * k, color[3]];
        self.quad(p010, p011, p111, p110, shade(1.08)); // +Y
        self.quad(p000, p100, p101, p001, shade(0.58)); // -Y
        self.quad(p001, p101, p111, p011, shade(0.92)); // +Z
        self.quad(p100, p000, p010, p110, shade(0.86)); // -Z
        self.quad(p101, p100, p110, p111, shade(0.96)); // +X
        self.quad(p000, p001, p011, p010, shade(0.76)); // -X
    }

    /// Frustum / tapered box oriented along -Z (forward) -> +Z (rear).
    fn tapered_z(
        &mut self,
        z_front: f32,
        w_front: f32,
        h_front: f32,
        y_front: f32,
        z_back: f32,
        w_back: f32,
        h_back: f32,
        y_back: f32,
        color: [f32; 4],
    ) {
        let fbl = Vec3::new(-w_front * 0.5, y_front - h_front * 0.5, z_front);
        let fbr = Vec3::new(w_front * 0.5, y_front - h_front * 0.5, z_front);
        let ftr = Vec3::new(w_front * 0.5, y_front + h_front * 0.5, z_front);
        let ftl = Vec3::new(-w_front * 0.5, y_front + h_front * 0.5, z_front);

        let bbl = Vec3::new(-w_back * 0.5, y_back - h_back * 0.5, z_back);
        let bbr = Vec3::new(w_back * 0.5, y_back - h_back * 0.5, z_back);
        let btr = Vec3::new(w_back * 0.5, y_back + h_back * 0.5, z_back);
        let btl = Vec3::new(-w_back * 0.5, y_back + h_back * 0.5, z_back);

        let shade = |k: f32| [color[0] * k, color[1] * k, color[2] * k, color[3]];
        self.quad(ftl, btl, btr, ftr, shade(1.08)); // top
        self.quad(fbr, bbr, bbl, fbl, shade(0.55)); // bottom
        self.quad(fbl, bbl, btl, ftl, shade(0.78)); // left
        self.quad(ftr, btr, bbr, fbr, shade(0.95)); // right
        self.quad(fbr, fbl, ftl, ftr, shade(0.88)); // front (-Z)
        self.quad(bbl, bbr, btr, btl, shade(0.72)); // back (+Z)
    }

    fn cone_z(&mut self, apex: Vec3, z_base: f32, y_base: f32, rx: f32, ry: f32, segs: usize, color: [f32; 4]) {
        let base_c = Vec3::new(apex.x, y_base, z_base);
        let ring: Vec<Vec3> = (0..segs)
            .map(|i| {
                let a = TAU * i as f32 / segs as f32;
                Vec3::new(apex.x + a.cos() * rx, y_base + a.sin() * ry, z_base)
            })
            .collect();
        let shade = |k: f32| [color[0] * k, color[1] * k, color[2] * k, color[3]];
        for i in 0..segs {
            let next = (i + 1) % segs;
            let k = if ring[i].y >= y_base { 1.04 } else { 0.70 };
            self.tri(apex, ring[next], ring[i], shade(k));
            self.tri(base_c, ring[i], ring[next], shade(0.58));
        }
    }

    fn cone_y(&mut self, base_c: Vec3, r_bot: f32, r_top: f32, h: f32, segs: usize, color: [f32; 4]) {
        let shade = |k: f32| [color[0] * k, color[1] * k, color[2] * k, color[3]];
        let bot: Vec<Vec3> = (0..segs)
            .map(|i| {
                let a = TAU * i as f32 / segs as f32;
                Vec3::new(base_c.x + a.cos() * r_bot, base_c.y, base_c.z + a.sin() * r_bot)
            })
            .collect();
        let top_c = base_c + Vec3::Y * h;
        if r_top <= 0.001 {
            for i in 0..segs {
                let next = (i + 1) % segs;
                self.tri(top_c, bot[i], bot[next], shade(0.92 + 0.14 * ((i % 2) as f32)));
                self.tri(base_c, bot[next], bot[i], shade(0.55));
            }
        } else {
            let top: Vec<Vec3> = (0..segs)
                .map(|i| {
                    let a = TAU * i as f32 / segs as f32;
                    Vec3::new(base_c.x + a.cos() * r_top, base_c.y + h, base_c.z + a.sin() * r_top)
                })
                .collect();
            for i in 0..segs {
                let next = (i + 1) % segs;
                self.quad(bot[i], top[i], top[next], bot[next], shade(0.88 + 0.14 * ((i % 2) as f32)));
                self.tri(top_c, top[i], top[next], shade(1.06));
                self.tri(base_c, bot[next], bot[i], shade(0.54));
            }
        }
    }

    /// Mirrored swept wing pair (x > 0 and x < 0).
    fn wings(
        &mut self,
        root_x: f32,
        tip_x: f32,
        z_root_f: f32,
        z_root_b: f32,
        z_tip_f: f32,
        z_tip_b: f32,
        y_root: f32,
        y_tip: f32,
        thick_root: f32,
        thick_tip: f32,
        color: [f32; 4],
    ) {
        let shade = |k: f32| [color[0] * k, color[1] * k, color[2] * k, color[3]];
        for s in [-1.0f32, 1.0] {
            let rf_t = Vec3::new(s * root_x, y_root + thick_root * 0.5, z_root_f);
            let rb_t = Vec3::new(s * root_x, y_root + thick_root * 0.5, z_root_b);
            let tf_t = Vec3::new(s * tip_x, y_tip + thick_tip * 0.5, z_tip_f);
            let tb_t = Vec3::new(s * tip_x, y_tip + thick_tip * 0.5, z_tip_b);

            let rf_b = Vec3::new(s * root_x, y_root - thick_root * 0.5, z_root_f);
            let rb_b = Vec3::new(s * root_x, y_root - thick_root * 0.5, z_root_b);
            let tf_b = Vec3::new(s * tip_x, y_tip - thick_tip * 0.5, z_tip_f);
            let tb_b = Vec3::new(s * tip_x, y_tip - thick_tip * 0.5, z_tip_b);

            if s > 0.0 {
                self.quad(rf_t, rb_t, tb_t, tf_t, shade(1.06));
                self.quad(rb_b, rf_b, tf_b, tb_b, shade(0.58));
                self.quad(rf_b, rf_t, tf_t, tf_b, shade(0.92));
                self.quad(tb_b, tb_t, rb_t, rb_b, shade(0.76));
                self.quad(tf_b, tf_t, tb_t, tb_b, shade(0.96));
            } else {
                self.quad(rb_t, rf_t, tf_t, tb_t, shade(1.06));
                self.quad(rf_b, rb_b, tb_b, tf_b, shade(0.58));
                self.quad(rf_t, rf_b, tf_b, tf_t, shade(0.92));
                self.quad(tb_t, tb_b, rb_b, rb_t, shade(0.76));
                self.quad(tb_b, tb_t, tf_t, tf_b, shade(0.96));
            }
        }
    }

    fn build(self) -> Mesh {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.col);
        mesh.insert_indices(Indices::U32(self.idx));
        mesh
    }
}

fn player_mesh() -> Mesh {
    let mut b = MeshBuilder::default();
    let red = hex(0xe6352e);
    let dark_red = hex(0x8e1e2c);
    let ivory = hex(0xfff1d6);
    let slate = hex(0x2d3c52);
    // Pointed spinner & nose cone (-Z is forward)
    b.cone_z(Vec3::new(0.0, 0.05, -2.55), -1.75, 0.05, 0.42, 0.36, 8, ivory);
    // Main sculpted fuselage
    b.tapered_z(-1.75, 0.84, 0.72, 0.05, 0.25, 1.02, 0.82, 0.08, red);
    b.tapered_z(0.25, 1.02, 0.82, 0.08, 1.95, 0.44, 0.48, 0.14, red);
    // Underbelly keel & intake scoop
    b.tapered_z(-1.35, 0.48, 0.24, -0.34, 0.65, 0.56, 0.32, -0.36, slate);
    // Swept main wings with ivory racing stripes
    b.wings(0.42, 3.05, -0.70, 0.72, 0.15, 0.92, -0.02, 0.14, 0.22, 0.09, red);
    b.wings(1.55, 2.15, -0.28, 0.80, -0.06, 0.85, 0.08, 0.16, 0.16, 0.11, ivory);
    // Wingtip gun pods
    for s in [-1.0f32, 1.0] {
        b.box_at(Vec3::new(s * 2.98, 0.12, 0.50), Vec3::new(0.20, 0.18, 0.92), dark_red);
        b.box_at(Vec3::new(s * 1.32, -0.10, -0.20), Vec3::new(0.16, 0.16, 1.05), slate);
    }
    // Tailplane + dorsal vertical stabilizer
    b.wings(0.18, 1.35, 1.25, 1.88, 1.55, 1.98, 0.14, 0.20, 0.14, 0.07, ivory);
    b.tapered_z(1.05, 0.16, 0.52, 0.45, 1.92, 0.12, 0.92, 0.64, red);
    b.box_at(Vec3::new(0.0, 0.85, 1.58), Vec3::new(0.18, 0.24, 0.62), ivory);
    b.build()
}

fn dart_mesh() -> Mesh {
    let mut b = MeshBuilder::default();
    let body = hex(0x3a648f);
    let accent = hex(0xff6b57);
    let dark = hex(0x1f2f46);
    b.cone_z(Vec3::new(0.0, 0.0, -1.65), -0.65, 0.0, 0.38, 0.30, 6, accent);
    b.tapered_z(-0.65, 0.72, 0.52, 0.0, 1.10, 0.42, 0.36, 0.04, body);
    b.wings(0.32, 1.95, -0.35, 0.65, 0.45, 0.98, 0.0, -0.10, 0.16, 0.06, body);
    b.wings(1.40, 1.95, 0.22, 0.88, 0.46, 1.00, -0.05, -0.10, 0.12, 0.06, accent);
    b.tapered_z(0.55, 0.14, 0.36, 0.28, 1.15, 0.10, 0.58, 0.36, dark);
    b.build()
}

fn ace_mesh() -> Mesh {
    let mut b = MeshBuilder::default();
    let hull = hex(0x6e3ca6);
    let trim = hex(0xff3f6e);
    let dark = hex(0x211936);
    b.cone_z(Vec3::new(0.0, 0.0, -1.95), -0.80, 0.0, 0.40, 0.28, 6, trim);
    b.tapered_z(-0.80, 0.80, 0.48, 0.0, 1.25, 0.52, 0.38, 0.0, hull);
    // Forward-swept dramatic delta wings
    b.wings(0.35, 2.35, -0.25, 0.95, -0.55, 0.22, 0.0, 0.18, 0.18, 0.06, hull);
    b.wings(0.80, 1.50, -0.32, 0.72, -0.45, 0.42, 0.05, 0.12, 0.22, 0.14, trim);
    for s in [-1.0f32, 1.0] {
        b.box_at(Vec3::new(s * 0.72, 0.05, 1.10), Vec3::new(0.28, 0.26, 0.95), dark);
        b.tapered_z(0.70, 0.12, 0.42, 0.32, 1.38, 0.09, 0.65, 0.44, trim);
    }
    b.build()
}

fn blimp_mesh() -> Mesh {
    let mut b = MeshBuilder::default();
    let brass = hex(0xc78f4a);
    let slate = hex(0x3a4d63);
    let trim = hex(0xf0c975);
    b.cone_z(Vec3::new(0.0, 0.25, -2.35), -1.10, 0.25, 0.96, 0.86, 10, brass);
    b.tapered_z(-1.10, 1.88, 1.66, 0.25, 1.25, 1.72, 1.52, 0.25, slate);
    b.cone_z(Vec3::new(0.0, 0.25, 2.35), 1.25, 0.25, 0.86, 0.76, 10, brass);
    // Decorative ribs
    b.box_at(Vec3::new(0.0, 0.25, -0.35), Vec3::new(1.98, 1.74, 0.22), trim);
    b.box_at(Vec3::new(0.0, 0.25, 0.55), Vec3::new(1.92, 1.68, 0.22), trim);
    // Underslung armored gondola
    b.box_at(Vec3::new(0.0, -0.78, 0.05), Vec3::new(0.78, 0.52, 1.85), hex(0x233142));
    b.wings(0.72, 1.78, 0.85, 1.85, 1.35, 2.05, 0.25, 0.25, 0.16, 0.08, trim);
    b.box_at(Vec3::new(0.0, 1.22, 1.45), Vec3::new(0.16, 0.68, 0.82), trim);
    b.build()
}

fn tank_mesh() -> Mesh {
    let mut b = MeshBuilder::default();
    let armor = hex(0x4b5c70);
    let dark = hex(0x25303d);
    let orange = hex(0xff7f2e);
    b.tapered_z(-2.05, 1.55, 0.82, 0.0, 1.75, 1.95, 0.96, 0.05, armor);
    b.box_at(Vec3::new(0.0, 0.65, -0.15), Vec3::new(1.15, 0.48, 1.45), dark);
    b.wings(0.85, 3.05, -0.65, 1.15, -0.05, 1.05, 0.05, 0.12, 0.36, 0.18, armor);
    for s in [-1.0f32, 1.0] {
        b.box_at(Vec3::new(s * 1.95, 0.02, 0.15), Vec3::new(0.68, 0.62, 1.95), dark);
        b.box_at(Vec3::new(s * 1.95, 0.10, -0.92), Vec3::new(0.45, 0.42, 0.24), orange);
        b.box_at(Vec3::new(s * 1.95, 0.05, 1.20), Vec3::new(0.46, 0.42, 0.18), orange);
    }
    b.build()
}

fn elite_mesh() -> Mesh {
    let mut b = MeshBuilder::default();
    let gold = hex(0xf5bf42);
    let royal = hex(0x293b5c);
    let crimson = hex(0xff3b52);
    b.cone_z(Vec3::new(0.0, 0.1, -3.20), -1.45, 0.1, 0.88, 0.66, 8, gold);
    b.tapered_z(-1.45, 1.76, 1.24, 0.1, 1.95, 1.48, 1.04, 0.18, royal);
    b.box_at(Vec3::new(0.0, 0.82, -0.10), Vec3::new(1.12, 0.56, 1.95), gold);
    b.wings(0.75, 4.10, -0.95, 1.25, 0.05, 1.45, 0.08, 0.32, 0.42, 0.16, royal);
    b.wings(1.65, 3.25, -0.45, 1.10, 0.15, 1.35, 0.26, 0.38, 0.22, 0.14, gold);
    for s in [-1.0f32, 1.0] {
        b.box_at(Vec3::new(s * 2.55, 0.05, -0.35), Vec3::new(0.56, 0.48, 2.15), crimson);
        b.box_at(Vec3::new(s * 4.00, 0.28, 0.65), Vec3::new(0.32, 0.72, 1.55), gold);
    }
    b.build()
}

fn boss_hull_mesh() -> Mesh {
    let mut b = MeshBuilder::default();
    let steel = hex(0x313d57);
    let mid = hex(0x526487);
    let gold = hex(0xffc94d);
    let dark = hex(0x181f30);
    let red = hex(0xd9383a);
    // Heavy multi-deck dreadnought keel & bow
    b.tapered_z(-5.80, 1.85, 1.40, -0.40, -2.50, 4.40, 2.40, 0.0, steel);
    b.tapered_z(-2.50, 4.40, 2.40, 0.0, 3.20, 4.90, 2.50, 0.15, mid);
    b.tapered_z(3.20, 4.90, 2.50, 0.15, 5.90, 2.60, 1.50, 0.30, steel);
    // Deep armored lower hull keel
    b.tapered_z(-3.40, 2.40, 1.45, -1.65, 3.50, 2.90, 1.55, -1.60, dark);
    // Upper armored command deck & bridge tower
    b.box_at(Vec3::new(0.0, 1.65, 0.65), Vec3::new(3.25, 1.15, 4.85), steel);
    b.box_at(Vec3::new(0.0, 2.55, 1.45), Vec3::new(1.95, 0.95, 2.35), mid);
    b.box_at(Vec3::new(0.0, 2.72, 0.32), Vec3::new(1.70, 0.36, 0.25), gold);
    // Trim stripes & prow rams
    b.box_at(Vec3::new(0.0, 1.05, -2.50), Vec3::new(4.55, 0.28, 0.55), gold);
    b.box_at(Vec3::new(0.0, 0.85, -4.90), Vec3::new(2.10, 0.42, 0.95), red);
    // Rear engine cluster
    for s in [-1.5f32, 0.0, 1.5] {
        b.box_at(Vec3::new(s, 0.15, 5.45), Vec3::new(1.05, 1.05, 1.35), dark);
    }
    // Swept inner wing roots connecting out to wing pods
    b.wings(2.25, 4.35, -1.90, 2.50, -1.10, 2.20, 0.15, 0.10, 1.05, 0.72, steel);
    b.build()
}

fn boss_pod_intact_mesh(sign: f32) -> Mesh {
    let mut b = MeshBuilder::default();
    let body = hex(0x465878);
    let gold = hex(0xffc94d);
    let dark = hex(0x1e2638);
    let accent = hex(0xff4f52);
    // Wide armored wing extension + nacelle + twin cannon barrels
    b.box_at(Vec3::new(sign * 1.40, 0.10, 0.30), Vec3::new(3.10, 0.78, 3.60), body);
    b.box_at(Vec3::new(sign * 2.55, 0.20, 0.10), Vec3::new(1.55, 1.35, 4.30), dark);
    b.box_at(Vec3::new(sign * 2.55, 0.88, 0.05), Vec3::new(1.25, 0.28, 3.20), gold);
    // Twin forward heavy cannon barrels
    b.box_at(Vec3::new(sign * 2.15, -0.08, -2.55), Vec3::new(0.32, 0.32, 2.15), accent);
    b.box_at(Vec3::new(sign * 2.95, -0.08, -2.55), Vec3::new(0.32, 0.32, 2.15), accent);
    // Outer winglet fin
    b.box_at(Vec3::new(sign * 3.70, 0.32, 0.65), Vec3::new(0.85, 0.24, 2.50), body);
    b.box_at(Vec3::new(sign * 4.08, 0.70, 1.15), Vec3::new(0.24, 1.15, 1.65), gold);
    b.build()
}

fn boss_pod_broken_mesh(sign: f32) -> Mesh {
    let mut b = MeshBuilder::default();
    let charred = hex(0x1d1a24);
    let scorch = hex(0x4a2925);
    let ember = hex(0xd95626);
    // Jagged sheared stump
    b.box_at(Vec3::new(sign * 0.65, 0.05, 0.25), Vec3::new(1.45, 0.68, 2.65), charred);
    b.box_at(Vec3::new(sign * 1.25, 0.18, -0.35), Vec3::new(0.55, 0.42, 0.92), scorch);
    b.box_at(Vec3::new(sign * 1.15, -0.18, 0.75), Vec3::new(0.70, 0.34, 0.85), scorch);
    b.box_at(Vec3::new(sign * 1.38, 0.02, 0.12), Vec3::new(0.22, 0.36, 0.60), ember);
    b.build()
}

fn missile_mesh() -> Mesh {
    let mut b = MeshBuilder::default();
    let white = hex(0xfff4d9);
    let red = hex(0xff423d);
    let dark = hex(0x283244);
    b.cone_z(Vec3::new(0.0, 0.0, -1.05), -0.38, 0.0, 0.22, 0.22, 6, red);
    b.tapered_z(-0.38, 0.36, 0.36, 0.0, 0.65, 0.34, 0.34, 0.0, white);
    b.wings(0.14, 0.56, 0.22, 0.68, 0.45, 0.75, 0.0, 0.0, 0.08, 0.05, dark);
    b.build()
}

fn blade_mesh() -> Mesh {
    let mut b = MeshBuilder::default();
    let cyan = hex(0x52f2ff);
    let edge = hex(0xe8ffff);
    b.wings(0.12, 1.35, -0.35, 0.18, -0.12, 0.10, 0.0, 0.0, 0.10, 0.04, cyan);
    b.box_at(Vec3::ZERO, Vec3::new(0.35, 0.18, 0.35), edge);
    b.wings(0.12, 1.35, 0.18, -0.35, 0.10, -0.12, 0.0, 0.0, 0.10, 0.04, edge);
    b.build()
}

fn drone_mesh() -> Mesh {
    let mut b = MeshBuilder::default();
    let teal = hex(0x2ce8c2);
    let white = hex(0xf2fffb);
    b.cone_z(Vec3::new(0.0, 0.0, -0.95), -0.25, 0.0, 0.32, 0.24, 6, white);
    b.tapered_z(-0.25, 0.55, 0.36, 0.0, 0.62, 0.32, 0.26, 0.0, teal);
    b.wings(0.24, 1.05, -0.15, 0.48, 0.22, 0.62, 0.0, 0.08, 0.12, 0.05, white);
    b.build()
}

fn island_mesh(variant: usize) -> Mesh {
    let mut b = MeshBuilder::default();
    let reef = hex(0x3ba6a8);
    let sand = hex(0xe3c382);
    let cliff = hex(0x4b5c6e);
    let cliff_top = hex(0x6c7c8c);
    let grass = hex(0x3b9656);
    let pine_a = hex(0x1f6e4b);
    let pine_b = hex(0x2b8756);
    let trunk = hex(0x6e472f);
    let wall = hex(0xfff1d6);
    let roof = hex(0xd95638);
    let seed = variant as f32 * 2.13;

    // Submerged turquoise reef skirt
    let base_r = 6.8 + (variant % 3) as f32 * 0.85;
    b.cone_y(Vec3::new(0.0, -0.35, 0.0), base_r, base_r * 0.82, 0.50, 12, reef);
    // Warm sand beach ring
    b.cone_y(Vec3::new(0.0, 0.10, 0.0), base_r * 0.78, base_r * 0.65, 0.50, 11, sand);
    // Natural stepped terraced cliff slopes (wider & more grounded than tall cylinders)
    let h = 1.9 + (variant % 3) as f32 * 0.75;
    b.cone_y(Vec3::new(0.0, 0.52, 0.0), base_r * 0.63, base_r * 0.44, h * 0.58, 10, cliff);
    b.cone_y(Vec3::new(0.0, 0.52 + h * 0.50, 0.0), base_r * 0.48, base_r * 0.36, h * 0.52, 9, cliff_top);
    // Lush grass plateau cap
    let top_y = 0.52 + h;
    b.cone_y(Vec3::new(0.0, top_y, 0.0), base_r * 0.38, base_r * 0.34, 0.28, 9, grass);

    // Trees cluster
    for k in 0..4 {
        let a = seed + k as f32 * 1.55;
        let r = 1.05 + (k % 2) as f32 * 0.95;
        let tx = a.cos() * r;
        let tz = a.sin() * r;
        let ty = top_y + 0.32;
        let th = 1.5 + ((variant + k) % 3) as f32 * 0.45;
        b.box_at(Vec3::new(tx, ty + 0.3, tz), Vec3::new(0.24, 0.6, 0.24), trunk);
        b.cone_y(Vec3::new(tx, ty + 0.55, tz), 0.78, 0.0, th, 6, if k % 2 == 0 { pine_a } else { pine_b });
    }

    // Landmark diversity: lighthouse on even islands, gabled village house on odd
    if variant % 2 == 0 {
        let lx = -0.55;
        let lz = -0.35;
        b.cone_y(Vec3::new(lx, top_y + 0.30, lz), 0.58, 0.40, 2.1, 8, wall);
        b.cone_y(Vec3::new(lx, top_y + 1.15, lz), 0.51, 0.46, 0.55, 8, roof);
        b.cone_y(Vec3::new(lx, top_y + 2.40, lz), 0.48, 0.0, 0.72, 8, roof);
    } else {
        let hx = 0.45;
        let hz = 0.25;
        b.box_at(Vec3::new(hx, top_y + 0.72, hz), Vec3::new(1.35, 0.85, 1.05), wall);
        b.cone_y(Vec3::new(hx, top_y + 1.14, hz), 1.05, 0.0, 0.85, 4, roof);
    }
    b.build()
}

fn create_ocean_texture() -> Image {
    let size = 256usize;
    let mut data = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32 * TAU;
            let v = y as f32 / size as f32 * TAU;
            // Broad elongated organic wave swells with crisp sunlit foam streaks (no dotty grid)
            let swell1 = (v * 3.0 + (u * 2.0 + v).sin() * 0.85).sin();
            let swell2 = (v * 5.0 - u * 1.0 + (u * 3.0 - v * 2.0).cos() * 0.55).sin();
            let ripple = (v * 9.0 + u * 2.0).sin() * 0.5 + (v * 6.0 - u * 3.0).cos() * 0.5;
            let h = (0.52 + 0.25 * swell1 + 0.14 * swell2 + 0.09 * ripple).clamp(0.0, 1.0);
            let foam = ((h - 0.78) * 4.5).clamp(0.0, 1.0);
            let shade = 0.58 + h * 0.46;
            let r = ((shade * 188.0 + foam * 95.0).clamp(0.0, 255.0)) as u8;
            let g = ((shade * 218.0 + foam * 72.0).clamp(0.0, 255.0)) as u8;
            let b = ((shade * 238.0 + foam * 50.0).clamp(0.0, 255.0)) as u8;
            let i = (y * size + x) * 4;
            data[i] = r;
            data[i + 1] = g;
            data[i + 2] = b;
            data[i + 3] = 255;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: size as u32,
            height: size as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

#[derive(Resource)]
pub struct GameAssets {
    pub player_mesh: Handle<Mesh>,
    pub canopy_mesh: Handle<Mesh>,
    pub thruster_mesh: Handle<Mesh>,
    pub prop_mesh: Handle<Mesh>,
    pub dart_mesh: Handle<Mesh>,
    pub ace_mesh: Handle<Mesh>,
    pub blimp_mesh: Handle<Mesh>,
    pub tank_mesh: Handle<Mesh>,
    pub elite_mesh: Handle<Mesh>,
    pub boss_hull_mesh: Handle<Mesh>,
    pub boss_pod_l_intact: Handle<Mesh>,
    pub boss_pod_l_broken: Handle<Mesh>,
    pub boss_pod_r_intact: Handle<Mesh>,
    pub boss_pod_r_broken: Handle<Mesh>,
    pub missile_mesh: Handle<Mesh>,
    pub blade_mesh: Handle<Mesh>,
    pub drone_mesh: Handle<Mesh>,
    pub island_meshes: [Handle<Mesh>; 3],
    pub unit_sphere: Handle<Mesh>,
    pub unit_cube: Handle<Mesh>,
    pub unit_cyl: Handle<Mesh>,
    pub unit_octa: Handle<Mesh>,
    pub ring_torus: Handle<Mesh>,
    pub thin_ring: Handle<Mesh>,
    pub beacon_mesh: Handle<Mesh>,
    pub cloud_puff: Handle<Mesh>,
    pub ocean_plane: Handle<Mesh>,
    pub classic_gate: Handle<Mesh>,
    pub hp_bar_mesh: Handle<Mesh>,

    pub vertex_mat: Handle<StandardMaterial>,
    pub flash_mat: Handle<StandardMaterial>,
    pub freeze_mat: Handle<StandardMaterial>,
    pub canopy_mat: Handle<StandardMaterial>,
    pub thruster_mat: Handle<StandardMaterial>,
    pub prop_mat: Handle<StandardMaterial>,
    pub core_hitbox_mat: Handle<StandardMaterial>,
    pub shield_mat: Handle<StandardMaterial>,
    pub frenzy_mat: Handle<StandardMaterial>,
    pub boss_core_mat: Handle<StandardMaterial>,
    pub boss_core_rage_mat: Handle<StandardMaterial>,
    pub gold_crown_mat: Handle<StandardMaterial>,
    pub ocean_mat: Handle<StandardMaterial>,
    pub cloud_mat: Handle<StandardMaterial>,
    pub bullet_core_mat: Handle<StandardMaterial>,
    pub bullet_rim_mat: Handle<StandardMaterial>,
    pub shot_normal_mat: Handle<StandardMaterial>,
    pub shot_petal_mat: Handle<StandardMaterial>,
    pub shot_reflect_mat: Handle<StandardMaterial>,
    pub shot_drone_mat: Handle<StandardMaterial>,
    pub loot_gold_mat: Handle<StandardMaterial>,
    pub loot_repair_mat: Handle<StandardMaterial>,
    pub loot_magnet_mat: Handle<StandardMaterial>,
    pub loot_nano_mat: Handle<StandardMaterial>,
    pub bolt_cyan_mat: Handle<StandardMaterial>,
    pub bolt_gold_mat: Handle<StandardMaterial>,
    pub strike_track_mat: Handle<StandardMaterial>,
    pub strike_lock_mat: Handle<StandardMaterial>,
    pub strike_beam_mat: Handle<StandardMaterial>,
    pub strike_bomb_mat: Handle<StandardMaterial>,
    pub splash_mat: Handle<StandardMaterial>,
    pub burst_boom_mat: Handle<StandardMaterial>,
    pub burst_frost_mat: Handle<StandardMaterial>,
    pub burst_pulse_mat: Handle<StandardMaterial>,
    pub burst_awaken_mat: Handle<StandardMaterial>,
    pub burst_shatter_mat: Handle<StandardMaterial>,
    pub trail_mat: Handle<StandardMaterial>,
    pub hp_bg_mat: Handle<StandardMaterial>,
    pub hp_fg_mat: Handle<StandardMaterial>,
    pub beacon_mat: Handle<StandardMaterial>,
    pub gate_gold_mat: Handle<StandardMaterial>,
    pub gate_green_mat: Handle<StandardMaterial>,
    pub island_mat: Handle<StandardMaterial>,
}

pub fn build_assets(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> GameAssets {
    let ocean_tex = images.add(create_ocean_texture());
    let vertex_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.42,
        metallic: 0.16,
        ..default()
    });
    let island_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.85,
        metallic: 0.02,
        ..default()
    });

    GameAssets {
        player_mesh: meshes.add(player_mesh()),
        canopy_mesh: meshes.add(Sphere::new(0.42).mesh().ico(2).unwrap()),
        thruster_mesh: meshes.add(Cone::new(0.28, 1.35)),
        prop_mesh: meshes.add(Cylinder::new(0.72, 0.04)),
        dart_mesh: meshes.add(dart_mesh()),
        ace_mesh: meshes.add(ace_mesh()),
        blimp_mesh: meshes.add(blimp_mesh()),
        tank_mesh: meshes.add(tank_mesh()),
        elite_mesh: meshes.add(elite_mesh()),
        boss_hull_mesh: meshes.add(boss_hull_mesh()),
        boss_pod_l_intact: meshes.add(boss_pod_intact_mesh(-1.0)),
        boss_pod_l_broken: meshes.add(boss_pod_broken_mesh(-1.0)),
        boss_pod_r_intact: meshes.add(boss_pod_intact_mesh(1.0)),
        boss_pod_r_broken: meshes.add(boss_pod_broken_mesh(1.0)),
        missile_mesh: meshes.add(missile_mesh()),
        blade_mesh: meshes.add(blade_mesh()),
        drone_mesh: meshes.add(drone_mesh()),
        island_meshes: [
            meshes.add(island_mesh(0)),
            meshes.add(island_mesh(1)),
            meshes.add(island_mesh(2)),
        ],
        unit_sphere: meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap()),
        unit_cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        unit_cyl: meshes.add(Cylinder::new(1.0, 1.0)),
        unit_octa: meshes.add({
            let mut b = MeshBuilder::default();
            let top = Vec3::Y;
            let bot = -Vec3::Y;
            let ring = [
                Vec3::X,
                Vec3::Z,
                -Vec3::X,
                -Vec3::Z,
            ];
            let c = [1.0, 1.0, 1.0, 1.0];
            for i in 0..4 {
                let n = (i + 1) % 4;
                b.tri(top, ring[n], ring[i], c);
                b.tri(bot, ring[i], ring[n], c);
            }
            b.build()
        }),
        ring_torus: meshes.add(Torus::new(0.75, 1.0)),
        thin_ring: meshes.add(Torus::new(0.91, 1.0)),
        beacon_mesh: meshes.add(Sphere::new(0.32).mesh().ico(1).unwrap()),
        cloud_puff: meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap()),
        ocean_plane: meshes.add(Plane3d::default().mesh().size(520.0, 520.0)),
        classic_gate: meshes.add(Torus::new(0.86, 1.0)),
        hp_bar_mesh: meshes.add(Cuboid::new(1.0, 0.22, 0.22)),

        vertex_mat,
        island_mat,
        flash_mat: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: LinearRgba::rgb(4.5, 4.5, 4.5),
            unlit: true,
            ..default()
        }),
        freeze_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.45, 0.90, 1.0),
            emissive: LinearRgba::rgb(0.4, 1.3, 2.2),
            perceptual_roughness: 0.18,
            metallic: 0.35,
            ..default()
        }),
        canopy_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.78, 0.96),
            emissive: LinearRgba::rgb(0.1, 0.65, 1.0),
            perceptual_roughness: 0.09,
            metallic: 0.45,
            ..default()
        }),
        thruster_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.72, 0.22),
            emissive: LinearRgba::rgb(8.0, 3.4, 0.45),
            unlit: true,
            ..default()
        }),
        prop_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.95, 0.98, 1.0, 0.32),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        core_hitbox_mat: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: LinearRgba::rgb(2.5, 6.0, 7.5),
            unlit: true,
            ..default()
        }),
        shield_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.35, 0.92, 1.0, 0.20),
            emissive: LinearRgba::rgb(0.3, 1.6, 2.2),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        frenzy_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.72, 0.20, 0.24),
            emissive: LinearRgba::rgb(3.5, 1.6, 0.2),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        boss_core_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.65, 0.20),
            emissive: LinearRgba::rgb(5.0, 2.0, 0.3),
            unlit: true,
            ..default()
        }),
        boss_core_rage_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.22, 0.32),
            emissive: LinearRgba::rgb(10.0, 1.2, 1.5),
            unlit: true,
            ..default()
        }),
        gold_crown_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.24),
            emissive: LinearRgba::rgb(4.2, 2.8, 0.3),
            perceptual_roughness: 0.2,
            metallic: 0.85,
            ..default()
        }),
        ocean_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.50, 0.68),
            base_color_texture: Some(ocean_tex),
            perceptual_roughness: 0.28,
            metallic: 0.10,
            reflectance: 0.58,
            ..default()
        }),
        cloud_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.98, 1.0),
            perceptual_roughness: 0.95,
            metallic: 0.0,
            ..default()
        }),
        bullet_core_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.25, 0.35),
            emissive: LinearRgba::rgb(8.5, 1.1, 1.8),
            unlit: true,
            ..default()
        }),
        bullet_rim_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.06, 0.05, 0.12),
            unlit: true,
            ..default()
        }),
        shot_normal_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.92, 0.42),
            emissive: LinearRgba::rgb(6.5, 4.6, 0.8),
            unlit: true,
            ..default()
        }),
        shot_petal_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.52, 0.82),
            emissive: LinearRgba::rgb(6.0, 1.8, 4.2),
            unlit: true,
            ..default()
        }),
        shot_reflect_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.45, 1.0, 0.88),
            emissive: LinearRgba::rgb(1.2, 6.2, 5.2),
            unlit: true,
            ..default()
        }),
        shot_drone_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.45, 1.0, 0.72),
            emissive: LinearRgba::rgb(1.2, 5.5, 3.0),
            unlit: true,
            ..default()
        }),
        loot_gold_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.86, 0.25),
            emissive: LinearRgba::rgb(4.0, 3.0, 0.5),
            perceptual_roughness: 0.18,
            metallic: 0.8,
            ..default()
        }),
        loot_repair_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 1.0, 0.62),
            emissive: LinearRgba::rgb(1.0, 5.2, 2.2),
            unlit: true,
            ..default()
        }),
        loot_magnet_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.35, 0.88, 1.0),
            emissive: LinearRgba::rgb(0.8, 4.2, 6.2),
            unlit: true,
            ..default()
        }),
        loot_nano_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.56, 1.0),
            emissive: LinearRgba::rgb(3.2, 1.6, 6.0),
            unlit: true,
            ..default()
        }),
        bolt_cyan_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.96, 1.0),
            emissive: LinearRgba::rgb(2.0, 7.5, 9.5),
            unlit: true,
            ..default()
        }),
        bolt_gold_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.90, 0.45),
            emissive: LinearRgba::rgb(8.5, 5.8, 1.2),
            unlit: true,
            ..default()
        }),
        strike_track_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.82, 0.25, 0.88),
            emissive: LinearRgba::rgb(5.8, 3.8, 0.5),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        strike_lock_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.22, 0.25, 0.92),
            emissive: LinearRgba::rgb(9.0, 0.8, 0.9),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        strike_beam_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.35, 0.30, 0.42),
            emissive: LinearRgba::rgb(6.5, 1.4, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        strike_bomb_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.22, 0.28),
            emissive: LinearRgba::rgb(4.5, 1.2, 0.2),
            perceptual_roughness: 0.35,
            metallic: 0.75,
            ..default()
        }),
        splash_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.92, 0.99, 1.0, 0.78),
            emissive: LinearRgba::rgb(2.2, 2.8, 3.2),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        burst_boom_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.68, 0.22, 0.44),
            emissive: LinearRgba::rgb(9.5, 3.6, 0.5),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        burst_frost_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.42, 0.92, 1.0, 0.58),
            emissive: LinearRgba::rgb(1.4, 5.2, 7.5),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        burst_pulse_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.45, 1.0, 0.88, 0.54),
            emissive: LinearRgba::rgb(1.2, 5.8, 4.8),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        burst_awaken_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.88, 0.36, 0.66),
            emissive: LinearRgba::rgb(7.0, 5.2, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        burst_shatter_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.44, 0.20, 0.52),
            emissive: LinearRgba::rgb(10.5, 2.8, 0.6),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        trail_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.95, 0.98, 1.0, 0.48),
            emissive: LinearRgba::rgb(0.8, 1.2, 1.4),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        hp_bg_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.10, 0.16),
            unlit: true,
            ..default()
        }),
        hp_fg_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.78, 0.22),
            emissive: LinearRgba::rgb(3.2, 2.0, 0.2),
            unlit: true,
            ..default()
        }),
        beacon_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.94, 0.65),
            emissive: LinearRgba::rgb(7.5, 6.2, 2.2),
            unlit: true,
            ..default()
        }),
        gate_gold_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.82, 0.28),
            emissive: LinearRgba::rgb(5.5, 3.6, 0.6),
            perceptual_roughness: 0.22,
            metallic: 0.65,
            ..default()
        }),
        gate_green_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.28, 1.0, 0.65),
            emissive: LinearRgba::rgb(1.0, 6.2, 2.8),
            perceptual_roughness: 0.22,
            metallic: 0.5,
            ..default()
        }),
    }
}
