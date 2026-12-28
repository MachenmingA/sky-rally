//! Weapon-specific upgrades. All effects share the existing bounded pools.
use super::*;

impl Battle {
    pub fn drones(&self) -> usize {
        let lv = self.build.rank[WING] as usize;
        let base = if self.build.path[WING] == 1 {
            if lv > 4 {
                8
            } else {
                6
            }
        } else {
            [0, 1, 2, 4][lv.min(3)]
        };
        base + 2 * self.build.rank[CLONE] as usize
    }

    pub fn satellite(&self, k: usize) -> Pt {
        let wide = self.build.path[WING] == 2;
        let a = self.time() * if wide { 2.35 } else { 1.62 }
            + TAU * k as f32 / self.drones().max(2) as f32;
        circle(a) * (if wide { 56. } else { 30. } + 3.0 * sin(a * 2.))
    }

    pub fn blade_count(&self) -> usize {
        if self.build.finish[BLADE] == 1 {
            12
        } else {
            [0, 2, 4, 8][self.build.rank[BLADE].min(3) as usize]
        }
    }

    pub fn blade(&self, i: usize) -> Pt {
        let lv = self.build.rank[BLADE];
        let route = self.build.path[BLADE];
        let speed = if route == 2 {
            4.7
        } else if route == 1 && lv >= 5 {
            4.36
        } else {
            3.16
        };
        let a = self.time() * speed + TAU * (i % 4) as f32 / if lv > 1 { 4. } else { 2. };
        if i >= 8 {
            circle(a * 0.76) * 112.
        } else if i >= 4 {
            circle(-a * 1.37) * if route == 2 { 29. } else { 39. }
        } else {
            circle(a)
                * match route {
                    1 => 80.,
                    2 => 50.,
                    _ if lv == 1 => 49.,
                    _ => 62.,
                }
        }
    }

    fn strongest(&self, fallback: usize) -> usize {
        self.enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive() && e.at.len2() < sq(214.))
            .max_by_key(|(_, e)| e.hp)
            .map(|(i, _)| i)
            .unwrap_or(fallback)
    }

    pub(super) fn rail(&mut self, src: Pt, target: usize, strength: f32) {
        let d = (self.enemies[target].at - src).unit();
        let end = src + d * 290.;
        self.lightning(src, end, 7);
        let dmg = (strength * self.power()) as i32;
        for i in 0..FOES {
            let e = self.enemies[i];
            if e.alive()
                && (e.at - src).dot(d) > 0.
                && (e.at - src).dot(d.side()).abs() < e.radius() + 6.
            {
                self.damage(i, dmg);
            }
        }
        self.sound(2);
    }

    pub(super) fn ring(&mut self, at: Pt, n: u32, dmg: f32, kind: u8, target: usize) {
        let start = (self.ticks % 51) as f32 * 0.37;
        for k in 0..n {
            let d = circle(start + k as f32 * TAU / n as f32);
            self.launch(at, d, kind, target, (dmg * self.power()) as u16, 2);
        }
    }

    fn gun_volley(&mut self, rank: u8, first: bool, target: usize, twin: f32) {
        let route = self.build.path[GUN];
        let end = self.build.finish[GUN];
        let salvo = self.fired[GUN];
        let t = if end == 4 {
            self.strongest(target)
        } else {
            target
        };
        let dir = self.enemies[t].at.unit();
        let amount = [0, 2, 3, 5, 7, 7, 9, 9][if route == 2 { 3 } else { rank as usize }]
            + if self.frenzy > 0 { 2 } else { 0 };
        let angle = if route == 2 {
            0.035
        } else if rank >= 3 {
            0.13
        } else {
            0.079
        };
        let pierce = if route == 1 && rank >= 5 {
            4
        } else {
            rank.min(3) - 1
        };
        let burst = route == 2 && rank >= 6 && salvo % 3 == 0;
        let dmg = (7. + rank as f32 * 2.)
            * self.power()
            * if burst { 2. } else { 1. }
            * if end == 4 { 1.65 } else { 1. };
        for j in 0..amount {
            let n = j as f32 - (amount - 1) as f32 * 0.5;
            let off = if rank == 1 { 4.6 } else { 3.2 };
            let d = if rank == 1 {
                dir.rot(-n * 0.044 + twin)
            } else {
                dir.rot(n * angle + twin)
            };
            self.launch(
                dir * 7. + dir.side() * (n * off),
                d,
                NORMAL,
                t,
                dmg as u16,
                pierce,
            );
        }
        if first && salvo % 4 == 0 {
            match end {
                1 => self.ring(O, 16, 27., PETAL, t),
                3 => self.rail(O, self.strongest(t), 162.),
                _ => {}
            }
        }
    }

    fn missiles(&mut self, rank: u8, first: bool, target: usize, twin: f32) {
        let route = self.build.path[ROCKET];
        let salvo = self.fired[ROCKET];
        let strong = if route == 2 {
            self.strongest(target)
        } else {
            target
        };
        let mut seen = [NONE; 9];
        let n = [0, 2, 3, 6][rank.min(3) as usize]
            + if self.frenzy > 0 { 2 } else { 0 }
            + (route == 1 && rank >= 5) as usize;
        let burst = route == 2 && rank >= 6 && salvo % 3 == 0;
        let dmg = (19. + rank as f32 * 9.) * self.power() * if burst { 2. } else { 1. };
        for j in 0..n {
            let i = if route == 2 && j % 2 == 0 {
                strong
            } else {
                self.target(O, &seen, 251.).unwrap_or(target)
            };
            let s = if j % 2 == 0 { 1. } else { -1. };
            let d = self.enemies[i].at.unit();
            self.launch(
                d.side() * (s * 10.),
                d.rot(s * (0.69 + 0.115 * j as f32 + twin)),
                MISSILE,
                i,
                dmg as u16,
                rank.min(3),
            );
            seen[j] = i as u8;
        }
        if first && self.build.finish[ROCKET] == 1 && salvo % 3 == 0 {
            self.ring(O, 12, 48., PETAL, target);
        }
    }

    pub(super) fn detonate(&mut self, q: &Round, i: usize) {
        let route = self.build.path[ROCKET];
        let end = self.build.finish[ROCKET];
        let r = 26 + q.extra * 8 + if route == 1 { 16 } else { 0 };
        let e = self.enemies[i];
        let crit = self.hit_count % 10 == 9;
        self.hit_count = self.hit_count.saturating_add(1);
        let damage = q.damage as i32 * if crit { 2 } else { 1 };
        if end == 2 {
            for u in &mut self.enemies {
                let d = q.at - u.at;
                if u.alive() && !u.armored() && d.len2() < sq(102.) {
                    u.at = u.at + d * 0.26;
                }
            }
        }
        if route == 2 && e.armored() {
            let execute = end == 3 && e.hp < e.full_hp * 2 / 5;
            self.enemies[i].hp -= if execute { damage * 2 } else { damage * 3 / 5 };
            if end == 4 {
                self.lightning(e.at - pt(55., 224.), e.at, 5);
                self.blast(e.at, 36., damage);
            }
        }
        self.blast(q.at, r as f32, damage);
        if route == 1 && self.build.rank[ROCKET] >= 6 {
            self.ring(q.at, 3, 20., PETAL, i);
        }
        if crit {
            self.burst(q.at, K_CRIT, damage.min(65535) as u16, 23);
            self.sound(12);
        }
        self.spark(q.at, K_BIG, r, 20);
    }

    fn chain(&mut self, rank: u8, first: bool, t: usize) {
        let path = self.build.path[ARC];
        let end = self.build.finish[ARC];
        let mut start = O;
        let mut except = [NONE; 20];
        let total = if end == 1 {
            20
        } else if path == 1 {
            14
        } else {
            [0, 3, 5, 10][rank.min(3) as usize]
        };
        let strongest = if path == 2 { self.strongest(t) } else { t };
        let mult = self.power();
        for j in 0..total {
            if j % 5 == 0 {
                start = O;
            }
            let reach = if j % 5 == 0 {
                235.
            } else if path == 1 && rank >= 5 {
                155.
            } else {
                115.
            };
            let Some(i) = self.target(start, &except, reach) else {
                break;
            };
            let to = self.enemies[i].at;
            self.lightning(start, to, rank.min(3));
            self.damage(i, ((12. + 5. * rank as f32) * mult) as i32);
            if path == 1 && rank >= 6 && j % 3 == 2 {
                self.blast(to, 31., (24. * mult) as i32);
                self.spark(to, K_LIGHT, 26, 14);
            }
            if end == 2 && j % 4 == 3 {
                self.energy = (self.energy + 3).min(100);
            }
            except[j] = i as u8;
            start = to;
        }
        if path == 2 {
            let i = if self.enemies[strongest].alive() {
                strongest
            } else {
                self.strongest(t)
            };
            let at = self.enemies[i].at;
            let strikes = if end == 3 { 3 } else { 1 };
            for j in 0..strikes {
                self.lightning(at + pt(54. * (j as f32 - 1.), -211.), at, 5);
                self.damage(i, (75. * mult) as i32);
            }
            if rank >= 5 {
                self.blast(at, 47., (34. * mult) as i32);
                self.spark(at, K_LIGHT, 45, 21);
            }
            if rank >= 6 {
                for e in &mut self.enemies {
                    if e.alive() && !e.armored() && (e.at - at).len2() < sq(47.) {
                        e.freeze = e.freeze.max(18);
                    }
                }
            }
            if end == 4 {
                self.clear_cluster(at, 75.);
            }
        }
        if first {
            self.relay(ARC, self.enemies[t].at);
        }
    }

    pub(super) fn spin_blades(&mut self) {
        let rank = self.build.rank[BLADE];
        let route = self.build.path[BLADE];
        let end = self.build.finish[BLADE];
        let r = if route == 1 && rank >= 6 { 18. } else { 12. };
        let block = if route == 2 && rank >= 5 { 18. } else { 12. };
        let strength = ((16. + rank as f32 * 9.) * self.power()) as i32;
        for j in 0..self.blade_count() {
            let at = self.blade(j);
            for i in 0..FOES {
                let e = self.enemies[i];
                if e.alive() && e.blade_lock == 0 && (e.at - at).len2() < sq(e.radius() + r) {
                    self.damage(i, strength);
                    self.enemies[i].blade_lock = 9;
                    self.spark(e.at, K_HIT, 7, 8);
                }
            }
            if rank >= 3 {
                for k in 0..BULLETS {
                    let q = self.enemy_shots[k];
                    if q.ttl == 0 || (q.at - at).len2() >= sq(block) {
                        continue;
                    }
                    self.enemy_shots[k].ttl = 0;
                    if route == 2 && rank >= 6 {
                        self.energy = (self.energy + 6).min(100);
                    }
                    if end == 3 {
                        if let Some(i) = self.target(at, &[], 255.) {
                            self.launch(
                                at,
                                (self.enemies[i].at - at).unit(),
                                REFLECT,
                                i,
                                (strength * 3).min(65535) as u16,
                                1,
                            );
                            self.spark(at, K_HIT, 11, 9);
                        }
                    }
                }
            }
        }
        if end == 2 && self.ticks % 42 == 0 {
            self.ring(O, 8, 70., PETAL, 0);
        }
        if end == 4 && self.ticks % 240 == 0 {
            self.shield = self.shield.max(58);
            self.clear_pellets(93.);
            self.spark(O, K_HEAL, 93, 26);
        }
    }

    fn wing_volley(&mut self, rank: u8, first: bool, target: usize, twin: f32) {
        let route = self.build.path[WING];
        let end = self.build.finish[WING];
        let mult = self.power();
        let damage = ((7. + rank as f32 * 3.) * mult) as u16;
        let fired = self.fired[WING];
        if first {
            self.relay(WING, self.satellite(fired as usize % self.drones()));
        }
        let extra = (rank >= 3) as u8 + (route == 2 && rank >= 5) as u8;
        for j in 0..self.drones() {
            let pos = self.satellite(j);
            let i = self.target(pos, &[], 230.).unwrap_or(target);
            let v = (self.enemies[i].at - pos).unit().rot(twin);
            self.launch(pos, v, DRONE, i, damage, extra);
            if end == 2 {
                for off in [-0.22, 0.22] {
                    self.launch(pos, v.rot(off), DRONE, i, (damage as u32 * 2 / 3) as u16, 1);
                }
            }
            if first && (j == 0 || j == self.drones() / 2) {
                match end {
                    1 if fired % 3 == 0 => self.launch(pos, v, MISSILE, i, (63. * mult) as u16, 2),
                    3 if fired % 4 == 0 => self.rail(pos, i, 106.),
                    4 if fired % 6 == 0 => self.freeze_at(pos, 95, 46, (50. * mult) as i32),
                    _ => {}
                }
            }
        }
    }

    pub(super) fn freeze_at(&mut self, at: Pt, radius: u8, duration: u8, damage: i32) {
        self.spark(at, K_FROST, radius, 36);
        for e in &mut self.enemies {
            if e.alive() && (e.at - at).len2() < sq(radius as f32) {
                let time = match e.kind {
                    BOSS => 20,
                    ELITE => 26,
                    _ => duration,
                };
                e.freeze = e.freeze.max(time);
                e.hp -= damage;
            }
        }
    }

    fn ice(&mut self, rank: u8, first: bool) {
        let route = self.build.path[ICE];
        let end = self.build.finish[ICE];
        let mult = self.power();
        let radius = if route == 1 {
            200
        } else if rank >= 3 {
            165
        } else {
            68 + rank * 21
        };
        let duration = 40 + rank.min(3) * 17 + if route == 1 && rank >= 5 { 60 } else { 0 };
        let dmg = ((6. + rank as f32 * 9.) * mult * if route == 2 && rank >= 5 { 1.5 } else { 1. })
            as i32;
        self.freeze_at(O, radius, duration, dmg);
        if rank >= 3 {
            self.clear_pellets(radius as f32);
        }
        if first {
            match end {
                1 => {
                    for k in 0..4 {
                        let at = circle(self.time() + PI * 0.5 * k as f32) * 166.;
                        self.freeze_at(at, 78, 81, dmg);
                    }
                }
                2 => self.echo_ice = 19,
                3 => self.energy = (self.energy + 22).min(100),
                4 => {
                    for e in &mut self.enemies {
                        if e.alive()
                            && !e.armored()
                            && e.at.len2() < sq(radius as f32)
                            && e.at.len2() > sq(75.)
                        {
                            e.at = e.at.unit() * 73.;
                        }
                    }
                }
                _ => {}
            }
            self.relay(ICE, self.heading * 72.);
        }
    }

    pub(super) fn fire(&mut self, id: usize, rank: u8, t: usize) {
        let dir = self.enemies[t].at.unit();
        if id == GUN || id == ROCKET {
            self.recoil = dir * if id == ROCKET { -2.6 } else { -1.7 };
            self.spark(dir * 12., K_HIT, if id == ROCKET { 10 } else { 7 }, 5);
        }
        let repeat = if self.build.rank[ECHO] > 0 && self.fired[id] % 2 == 1 {
            2
        } else {
            1
        };
        self.fired[id] = self.fired[id].wrapping_add(1);
        for k in 0..repeat {
            let twin = if k > 0 { 0.098 } else { 0. };
            match id {
                GUN => self.gun_volley(rank, k == 0, t, twin),
                ROCKET => self.missiles(rank, k == 0, t, twin),
                ARC => self.chain(if self.frenzy > 0 { 3.max(rank) } else { rank }, k == 0, t),
                WING => self.wing_volley(rank, k == 0, t, twin),
                ICE => self.ice(rank, k == 0),
                _ => {}
            }
        }
        self.sound(match id {
            ROCKET => 1,
            ARC => 2,
            _ => 0,
        });
    }
}
