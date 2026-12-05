// ============================================================================
// Herramientas de cada reino: taladro y semillas (R-1), tinta (R-2),
// polaridad y pulso EMP (R-3), además del Pisotón Sísmico y las grietas.
// ============================================================================

use super::{paint_fx, MAGNET_LAUNCH};
use crate::types::*;

pub(super) fn tile_fx(t: u8) -> u8 {
    match t {
        tile::DIRT => fxc::DIRT,
        tile::GRASS | tile::LEAVES => fxc::GREEN,
        tile::STONE | tile::BRICK | tile::CRACKED => fxc::STONE,
        tile::ORE => fxc::GOLD,
        tile::CRYSTAL => fxc::PURPLE,
        tile::ROOT => fxc::BROWN,
        tile::MUSHROOM => fxc::PINK,
        tile::SAND => fxc::CREAM,
        _ => fxc::STONE,
    }
}

impl RealmWorld {
    pub(super) fn use_tools(
        &mut self,
        events: &mut Vec<RealmEvent>,
        input: RealmInput,
        fire_pressed: bool,
        spin_pressed: bool,
    ) {
        match self.realm {
            RealmId::Roots => {
                if input.fire && self.player.tool_cooldown <= 0 {
                    self.drill(events, input);
                    self.player.tool_cooldown = 8;
                }
                if spin_pressed {
                    self.plant_seed(events);
                }
            }
            RealmId::Ink => {
                if (fire_pressed || input.fire) && self.player.tool_cooldown <= 0 {
                    self.shoot_paint(events, input);
                    let rapid = self.upgrades.rapid_ink;
                    self.player.tool_cooldown = match (fire_pressed, rapid) {
                        (true, true) => 7,
                        (true, false) => 11,
                        (false, true) => 9,
                        (false, false) => 15,
                    };
                }
                if spin_pressed {
                    self.cycle_paint(events);
                }
            }
            RealmId::Magnet => {
                if fire_pressed && self.player.tool_cooldown <= 0 {
                    self.magnet_pulse(events);
                    self.player.tool_cooldown = if self.upgrades.pulse_amp { 18 } else { 28 };
                }
                if spin_pressed && self.player.polarity_cooldown <= 0 {
                    self.flip_polarity(events);
                }
            }
            RealmId::Storm => {
                if fire_pressed {
                    self.try_hook(events);
                }
                if spin_pressed {
                    self.gust(events);
                }
            }
            RealmId::Clock => {
                if fire_pressed {
                    self.freeze_time(events);
                }
                if spin_pressed {
                    self.time_echo(events);
                }
            }
            RealmId::Music => {
                if (fire_pressed || input.fire) && self.player.tool_cooldown <= 0 {
                    self.shoot_note(events, input);
                    self.player.tool_cooldown = if fire_pressed { 12 } else { 18 };
                }
                if spin_pressed {
                    self.metronome(events);
                }
            }
            RealmId::Ice => {
                if fire_pressed && self.player.tool_cooldown <= 0 {
                    self.shoot_ice(events, input);
                    self.player.tool_cooldown = 16;
                }
                if spin_pressed {
                    self.flame(events);
                }
            }
            RealmId::Volcano => {
                if fire_pressed && self.player.tool_cooldown <= 0 {
                    self.magma_blast(events);
                    self.player.tool_cooldown = 18;
                }
                if spin_pressed {
                    self.volcano_eruption(events);
                }
            }
        }
    }

    pub fn break_cracked(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        // Rompe la grieta y sus vecinas verticales conectadas
        let mut rr = r;
        while rr > 0 && self.tile_at(c, rr - 1) == tile::CRACKED {
            rr -= 1;
        }
        let mut broke = 0;
        while self.tile_at(c, rr) == tile::CRACKED {
            self.set_tile(c, rr, tile::AIR);
            let (x, y) = (c as f32 * TS + 16.0, rr as f32 * TS + 16.0);
            self.fx(fxk::DEBRIS, x, y, fxc::STONE, 8);
            rr += 1;
            broke += 1;
        }
        // y las horizontales del mismo bloque (suelos agrietados)
        for dc in [-1, 1] {
            let mut cc = c + dc;
            while self.tile_at(cc, r) == tile::CRACKED {
                self.set_tile(cc, r, tile::AIR);
                let (x, y) = (cc as f32 * TS + 16.0, r as f32 * TS + 16.0);
                self.fx(fxk::DEBRIS, x, y, fxc::STONE, 8);
                cc += dc;
                broke += 1;
            }
        }
        if broke > 0 {
            self.shake = self.shake.max(5.0);
            events.extend([RealmEvent::Sfx("crumble"), RealmEvent::Haptic("heavy")]);
        }
    }

    fn drill(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        let px = self.pcx();
        let py = self.pcy();
        let (dx, dy) = if input.down {
            (0.0, 1.0)
        } else if input.up {
            (0.0, -1.0)
        } else {
            (self.player.facing, 0.0)
        };
        let tcol = ((px + dx * (self.player.w * 0.5 + 14.0)) / TS).floor() as i32;
        let trow = ((py + dy * (self.player.h * 0.5 + 14.0)) / TS).floor() as i32;
        if tcol < 0 || trow < 0 || tcol >= self.cols as i32 || trow >= self.rows as i32 {
            return;
        }
        self.player.drilling = 10;

        let hx = tcol as f32 * TS + TS * 0.5;
        let hy = trow as f32 * TS + TS * 0.5;
        for idx in 0..self.enemies.len() {
            let en = &self.enemies[idx];
            if en.alive
                && (hx - (en.x + en.w * 0.5)).abs() < 28.0
                && (hy - (en.y + en.h * 0.5)).abs() < 28.0
            {
                let dir = self.player.facing;
                self.damage_enemy(events, idx, 2, dir);
            }
        }
        if let Some(ref g) = self.guardian {
            if g.active
                && !g.defeated
                && (hx - (g.x + g.w * 0.5)).abs() < 48.0
                && (hy - (g.y + g.h * 0.5)).abs() < 48.0
            {
                self.damage_guardian(events, 1, None);
            }
        }

        let t = self.tile_at(tcol, trow);
        let hard = tile_hardness(t, self.upgrades.diamond_drill);
        if hard == i32::MAX {
            if (t == tile::STONE || t == tile::BRICK)
                && !self.upgrades.diamond_drill
                && self.frame % 4 == 0
            {
                self.text(hx, trow as f32 * TS, "¡NECESITA DIAMANTE!", fxc::STONE);
                events.push(RealmEvent::Sfx("bump"));
            }
            return;
        }
        let key = trow as usize * self.cols + tcol as usize;
        let acc = self.tile_damage[key].saturating_add(1);
        self.tile_damage[key] = acc;
        self.fx(fxk::DEBRIS, hx, hy, tile_fx(t), 5);
        if acc as i32 >= hard {
            self.tile_damage[key] = 0;
            if t == tile::CRACKED {
                self.break_cracked(events, tcol, trow);
                return;
            }
            self.set_tile(tcol, trow, tile::AIR);
            self.set_paint(tcol, trow, paint::NONE);
            // La tierra excavada se guarda como bloques para construir
            if matches!(
                t,
                tile::DIRT | tile::GRASS | tile::SAND | tile::ROOT | tile::LEAVES | tile::MUSHROOM
            ) && self.player.blocks < self.player.max_blocks
            {
                self.player.blocks += 1;
            }
            if t == tile::ORE || t == tile::CRYSTAL {
                let crystal = t == tile::CRYSTAL;
                self.orbs += if crystal { 3 } else { 1 };
                self.score += if crystal { 150 } else { 80 };
                self.text(
                    hx,
                    trow as f32 * TS,
                    if crystal { "+3 ●" } else { "+1 ●" },
                    fxc::GOLD,
                );
                self.fx(
                    fxk::SPARKLE,
                    hx,
                    hy,
                    if crystal { fxc::PURPLE } else { fxc::GOLD },
                    8,
                );
                events.push(RealmEvent::Sfx("gem"));
            }
            events.extend([RealmEvent::Sfx("break_block"), RealmEvent::Haptic("light")]);
            self.shake = self.shake.max(1.5);
        } else {
            events.push(RealmEvent::Sfx("drill"));
        }
    }

    fn plant_seed(&mut self, events: &mut Vec<RealmEvent>) {
        if self.player.seeds <= 0 {
            self.show_hint(
                "Sin semillas • recoge brotes verdes o compra una Bolsa de Semillas",
                150,
            );
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        let c = (self.pcx() / TS).floor() as i32;
        let r0 = ((self.player.y + self.player.h - 2.0) / TS).floor() as i32;
        let mut placed = 0;
        for dr in 0..16 {
            let r = r0 - dr;
            if r < 2 || self.tile_at(c, r) != tile::AIR {
                break;
            }
            self.set_tile(c, r, tile::VINE);
            placed += 1;
        }
        if placed > 0 {
            self.player.seeds -= 1;
            self.player.climbing = true;
            let (x, y) = (c as f32 * TS + 16.0, r0 as f32 * TS);
            self.fx(fxk::SPARKLE, x, y, fxc::GREEN, 14);
            events.extend([RealmEvent::Sfx("grow"), RealmEvent::Haptic("medium")]);
        }
    }

    fn shoot_paint(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        let f = self.player.facing;
        let (vx, vy) = if input.up {
            (f * 4.5, -7.8)
        } else if input.down {
            (f * 5.2, 4.6)
        } else {
            (f * 8.4, -2.2)
        };
        let id = self.next_id;
        self.next_id += 1;
        self.projectiles.push(Projectile {
            id,
            kind: ProjectileKind::Paint,
            x: self.pcx() + f * 10.0,
            y: self.player.y + self.player.h * 0.42,
            vx,
            vy,
            color: self.player.paint_color,
            life: 70,
            max_life: 70,
            player_owned: true,
            radius: 6.0,
        });
        self.player.shooting = 10;
        events.extend([RealmEvent::Sfx("paint"), RealmEvent::Haptic("tick")]);
    }

    fn cycle_paint(&mut self, events: &mut Vec<RealmEvent>) {
        let mut avail = vec![paint::BLUE];
        if self.upgrades.paint_orange {
            avail.push(paint::ORANGE);
        }
        if self.upgrades.paint_green {
            avail.push(paint::GREEN);
        }
        if avail.len() <= 1 {
            self.show_hint(
                "Sólo tienes tinta AZUL • busca las mejoras naranja y verde",
                160,
            );
            events.push(RealmEvent::Sfx("bump"));
            return;
        }
        let pos = avail
            .iter()
            .position(|&c| c == self.player.paint_color)
            .unwrap_or(0);
        let next = avail[(pos + 1) % avail.len()];
        self.player.paint_color = next;
        let name = match next {
            paint::BLUE => "AZUL",
            paint::ORANGE => "NARANJA",
            _ => "VERDE",
        };
        let (x, y) = (self.pcx(), self.player.y - 10.0);
        self.text(x, y, name, paint_fx(next));
        self.fx(fxk::RING, self.pcx(), self.pcy(), paint_fx(next), 10);
        events.extend([RealmEvent::Sfx("switch_toggle"), RealmEvent::Haptic("tick")]);
    }

    pub(super) fn splash_paint(&mut self, c: i32, r: i32, color: u8) {
        for dr in -1..=1 {
            for dc in -1..=1 {
                let t = self.tile_at(c + dc, r + dr);
                if is_solid(t) && t != tile::BEDROCK && t != tile::CRACKED {
                    self.set_paint(c + dc, r + dr, color);
                }
            }
        }
    }

    fn flip_polarity(&mut self, events: &mut Vec<RealmEvent>) {
        self.player.polarity = -self.player.polarity;
        self.player.polarity_cooldown = 10;
        events.extend([RealmEvent::Sfx("switch_toggle"), RealmEvent::Haptic("tick")]);
        let pol_col = if self.player.polarity == 1 {
            fxc::RED
        } else {
            fxc::BLUE
        };
        self.fx(fxk::RING, self.pcx(), self.pcy(), pol_col, 12);
        if let Some((tpol, side)) = self.touching_magnet() {
            if tpol == self.player.polarity {
                let boost = if self.upgrades.magnet_boots {
                    MAGNET_LAUNCH + 3.0
                } else {
                    MAGNET_LAUNCH
                };
                match side {
                    0 => self.player.vy = -boost,
                    1 => self.player.vy = boost * 0.6,
                    2 => self.player.vx = boost * 0.7,
                    _ => self.player.vx = -boost * 0.7,
                }
                self.player.on_ground = false;
                self.fx(fxk::BURST, self.pcx(), self.pcy(), pol_col, 16);
                events.push(RealmEvent::Sfx("magnet_launch"));
            }
        }
    }

    fn magnet_pulse(&mut self, events: &mut Vec<RealmEvent>) {
        let cx = self.pcx();
        let cy = self.pcy();
        let radius = if self.upgrades.pulse_amp {
            170.0
        } else {
            112.0
        };
        let id = self.next_id;
        self.next_id += 1;
        self.projectiles.push(Projectile {
            id,
            kind: ProjectileKind::Pulse,
            x: cx,
            y: cy,
            vx: 0.0,
            vy: 0.0,
            color: paint::BLUE,
            life: 20,
            max_life: 20,
            player_owned: true,
            radius,
        });
        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive || self.enemy_dormant(idx) {
                continue;
            }
            let dx = self.enemies[idx].x + self.enemies[idx].w * 0.5 - cx;
            let dy = self.enemies[idx].y + self.enemies[idx].h * 0.5 - cy;
            let d = dx.hypot(dy);
            if d < radius {
                self.damage_enemy(events, idx, 1, if dx >= 0.0 { 1.0 } else { -1.0 });
                self.enemies[idx].vx = (dx / d.max(1.0)) * 6.0;
                self.enemies[idx].vy = (dy / d.max(1.0)) * 6.0;
            }
        }
        if let Some(ref g) = self.guardian {
            if g.active && !g.defeated {
                let d = (g.x + g.w * 0.5 - cx).hypot(g.y + g.h * 0.5 - cy);
                if d < radius + 10.0 {
                    self.damage_guardian(events, 2, None);
                }
            }
        }
        // El pulso rompe grietas cercanas
        let rc = (radius / TS).ceil() as i32;
        let pc = (cx / TS).floor() as i32;
        let pr = (cy / TS).floor() as i32;
        for r in (pr - rc)..=(pr + rc) {
            for c in (pc - rc)..=(pc + rc) {
                if self.tile_at(c, r) == tile::CRACKED {
                    let d = ((c as f32 + 0.5) * TS - cx).hypot((r as f32 + 0.5) * TS - cy);
                    if d < radius {
                        self.break_cracked(events, c, r);
                    }
                }
            }
        }
        self.shake = self.shake.max(3.5);
        events.extend([
            RealmEvent::Sfx("gravity_flip"),
            RealmEvent::Haptic("medium"),
        ]);
    }

    pub(super) fn execute_slam_impact(&mut self, events: &mut Vec<RealmEvent>) {
        self.player.slamming = false;
        let cx = self.pcx();
        let fy = self.player.y + self.player.h;
        let id = self.next_id;
        self.next_id += 1;
        let color = if self.realm == RealmId::Ink {
            self.player.paint_color
        } else {
            paint::ORANGE
        };
        self.projectiles.push(Projectile {
            id,
            kind: ProjectileKind::Shockwave,
            x: cx,
            y: fy - 6.0,
            vx: 0.0,
            vy: 0.0,
            color,
            life: 16,
            max_life: 16,
            player_owned: true,
            radius: 96.0,
        });
        self.shake = self.shake.max(6.0);
        events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("heavy")]);

        let foot_c = (cx / TS).floor() as i32;
        let foot_r = ((fy + 3.0) / TS).floor() as i32;
        for dc in -1..=1 {
            if self.tile_at(foot_c + dc, foot_r) == tile::CRACKED {
                self.break_cracked(events, foot_c + dc, foot_r);
            }
        }
        match self.realm {
            RealmId::Roots => {
                for dc in -1..=1 {
                    let t = self.tile_at(foot_c + dc, foot_r);
                    if t != tile::AIR
                        && tile_hardness(t, self.upgrades.diamond_drill) <= 2
                        && !self.shrine_pad(foot_c + dc, foot_r)
                    {
                        self.set_tile(foot_c + dc, foot_r, tile::AIR);
                        let (x, y) = ((foot_c + dc) as f32 * TS + 16.0, foot_r as f32 * TS + 16.0);
                        self.fx(fxk::DEBRIS, x, y, tile_fx(t), 6);
                    }
                }
                self.fx(fxk::DUST, cx, fy, fxc::BROWN, 14);
            }
            RealmId::Ink => {
                let col = self.player.paint_color;
                self.splash_paint(foot_c, foot_r, col);
                self.fx(fxk::BURST, cx, fy, paint_fx(col), 18);
            }
            RealmId::Magnet => {
                self.fx(fxk::RING, cx, fy, fxc::SKY, 18);
            }
            RealmId::Storm => {
                self.fx(fxk::RING, cx, fy, fxc::ICE, 18);
                self.fx(fxk::DUST, cx, fy, fxc::WHITE, 12);
            }
            RealmId::Clock => {
                self.fx(fxk::RING, cx, fy, fxc::GOLD, 18);
                self.fx(fxk::DUST, cx, fy, fxc::ORANGE, 12);
            }
            RealmId::Music => {
                self.fx(fxk::RING, cx, fy, fxc::PINK, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::GOLD, 12);
            }
            RealmId::Ice => {
                self.fx(fxk::RING, cx, fy, fxc::ICE, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::WHITE, 12);
            }
            RealmId::Volcano => {
                self.fx(fxk::RING, cx, fy, fxc::ORANGE, 18);
                self.fx(fxk::BURST, cx, fy, fxc::RED, 14);
            }
        }

        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive || self.enemy_dormant(idx) {
                continue;
            }
            let ex = self.enemies[idx].x + self.enemies[idx].w * 0.5;
            let ey = self.enemies[idx].y + self.enemies[idx].h * 0.5;
            if (ex - cx).hypot(ey - fy) < 96.0 {
                self.damage_enemy(events, idx, 2, if ex >= cx { 1.0 } else { -1.0 });
                self.enemies[idx].vy = -6.0;
            }
        }
        if let Some(ref g) = self.guardian {
            if g.active && !g.defeated && (g.x + g.w * 0.5 - cx).hypot(g.y + g.h * 0.5 - fy) < 110.0
            {
                let color_opt = if self.realm == RealmId::Ink {
                    Some(self.player.paint_color)
                } else {
                    None
                };
                self.damage_guardian(events, 2, color_opt);
            }
        }
    }

    pub(super) fn magnet_field(&self) -> (f32, f32) {
        let range = if self.upgrades.magnet_boots { 8 } else { 6 };
        let gain = if self.upgrades.magnet_boots {
            1.45
        } else {
            1.0
        };
        let cap = if self.upgrades.magnet_boots {
            1.9
        } else {
            1.35
        };
        let cx = self.pcx() / TS;
        let cy = self.pcy() / TS;
        let c0 = (cx.floor() as i32 - range).max(0);
        let c1 = (cx.floor() as i32 + range).min(self.cols as i32 - 1);
        let r0 = (cy.floor() as i32 - range).max(0);
        let r1 = (cy.floor() as i32 + range).min(self.rows as i32 - 1);
        let mut ax = 0.0;
        let mut ay = 0.0;
        for r in r0..=r1 {
            let row = r as usize * self.cols;
            for c in c0..=c1 {
                let pol = magnet_polarity(self.tiles[row + c as usize]);
                if pol == 0 {
                    continue;
                }
                let dx = c as f32 + 0.5 - cx;
                let dy = r as f32 + 0.5 - cy;
                let d = dx.hypot(dy);
                if d > range as f32 || d < 0.01 {
                    continue;
                }
                let sign = if pol == self.player.polarity {
                    -0.3
                } else {
                    1.0
                };
                let mag = (gain * 0.55) / d.max(1.0).powf(1.25);
                ax += (dx / d) * mag * sign;
                ay += (dy / d) * mag * sign;
            }
        }
        let len = ax.hypot(ay);
        if len > cap {
            ax = (ax / len) * cap;
            ay = (ay / len) * cap;
        }
        (ax, ay)
    }

    /// (polaridad, lado: 0 abajo, 1 arriba, 2 izquierda, 3 derecha)
    fn touching_magnet(&self) -> Option<(i8, u8)> {
        let p = &self.player;
        let l = ((p.x + 2.0) / TS).floor() as i32;
        let rr = ((p.x + p.w - 2.0) / TS).floor() as i32;
        let below = ((p.y + p.h + 2.0) / TS).floor() as i32;
        let above = ((p.y - 2.0) / TS).floor() as i32;
        for c in l..=rr {
            let pb = magnet_polarity(self.tile_at(c, below));
            if pb != 0 {
                return Some((pb, 0));
            }
            let pa = magnet_polarity(self.tile_at(c, above));
            if pa != 0 {
                return Some((pa, 1));
            }
        }
        let t0 = ((p.y + 2.0) / TS).floor() as i32;
        let t1 = ((p.y + p.h - 2.0) / TS).floor() as i32;
        let lc = ((p.x - 2.0) / TS).floor() as i32;
        let rc = ((p.x + p.w + 2.0) / TS).floor() as i32;
        for r in t0..=t1 {
            let pl = magnet_polarity(self.tile_at(lc, r));
            if pl != 0 {
                return Some((pl, 2));
            }
            let pr = magnet_polarity(self.tile_at(rc, r));
            if pr != 0 {
                return Some((pr, 3));
            }
        }
        None
    }
}
