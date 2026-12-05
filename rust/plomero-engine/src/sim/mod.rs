// ============================================================================
// Simulación 60 Hz: física del jugador, entorno, cámara y música por zona.
// ============================================================================

mod actors;
mod build;
mod clock;
pub(crate) mod music;
pub(crate) mod ice;
pub(crate) mod power;
pub(crate) mod brawl;
pub(crate) mod drill;
pub(crate) mod volcano;
mod fishing;
mod interact;
mod storm;
mod tools;

use crate::types::*;

pub const GRAVITY: f32 = 0.55;
pub const MAX_FALL: f32 = 12.0;
pub const WALK: f32 = 3.4;
pub const RUN: f32 = 5.4;
pub const ORANGE_RUN: f32 = 9.6;
pub const JUMP_V: f32 = 10.7;
pub const RUN_JUMP_V: f32 = 11.5;
pub const DOUBLE_JUMP_V: f32 = 9.7;
pub const BLUE_BOUNCE: f32 = 14.2;
pub const MUSHROOM_BOUNCE: f32 = 15.5;
pub const SUNFLOWER_BOOST: f32 = 14.8;
pub const COYOTE: i32 = 6;
pub const BUFFER: i32 = 7;
pub const MAGNET_LAUNCH: f32 = 18.0;
pub const RETURN_HOLD_FRAMES: i32 = 100;

pub fn paint_fx(color: u8) -> u8 {
    match color {
        paint::BLUE => fxc::PAINT_BLUE,
        paint::ORANGE => fxc::ORANGE,
        paint::GREEN => fxc::PAINT_GREEN,
        _ => fxc::WHITE,
    }
}

/// Pista musical según la zona donde está el jugador.
pub fn music_for(w: &RealmWorld) -> &'static str {
    if let Some(g) = &w.guardian {
        if g.active && !g.defeated {
            return "boss";
        }
    }
    if w.player.star_timer > 0 {
        return "power";
    }
    if w.active_brawl.is_some() {
        return "boss";
    }
    let pc = (((w.player.x + w.player.w * 0.5) / TS) as i32).clamp(0, w.cols as i32 - 1);
    let pr = ((w.player.y + w.player.h * 0.5) / TS) as i32;
    match w.realm {
        RealmId::Roots => {
            let sr = w.surface_row[pc as usize] as i32;
            if pr > sr + 5 {
                "caves"
            } else if w.is_night {
                "roots_night"
            } else {
                "roots_day"
            }
        }
        RealmId::Ink => {
            if pr < 32 {
                "sky"
            } else {
                "ink"
            }
        }
        RealmId::Magnet => {
            if w.water_row >= 0 && pr > w.water_row + 1 {
                "abyss"
            } else {
                "magnet"
            }
        }
        RealmId::Storm => {
            let (px, py) = (w.pcx(), w.pcy());
            let in_storm = w.zones.iter().any(|z| {
                z.kind == ZoneKind::Storm
                    && px > z.x
                    && px < z.x + z.w
                    && py > z.y
                    && py < z.y + z.h
            });
            if in_storm {
                "storm"
            } else {
                "sky"
            }
        }
        RealmId::Clock => "clock",
        RealmId::Music => "symphony",
        RealmId::Ice => "aurora",
        RealmId::Volcano => "caves",
    }
}

impl RealmWorld {
    pub fn tile_at(&self, c: i32, r: i32) -> u8 {
        if c < 0 || c >= self.cols as i32 || r >= self.rows as i32 {
            return tile::BEDROCK;
        }
        if r < 0 {
            return tile::AIR;
        }
        self.tiles[r as usize * self.cols + c as usize]
    }

    pub fn solid_at(&self, c: i32, r: i32) -> bool {
        is_solid(self.tile_at(c, r))
    }

    pub fn paint_at(&self, c: i32, r: i32) -> u8 {
        if c < 0 || r < 0 || c >= self.cols as i32 || r >= self.rows as i32 {
            return paint::NONE;
        }
        self.paint[r as usize * self.cols + c as usize]
    }

    pub fn set_tile(&mut self, c: i32, r: i32, t: u8) {
        if c <= 0 || r < 0 || c >= self.cols as i32 - 1 || r >= self.rows as i32 - 1 {
            return;
        }
        let idx = r as usize * self.cols + c as usize;
        if self.tiles[idx] != t {
            self.tiles[idx] = t;
            self.dirty_tiles.push((c as usize, r as usize, t));
        }
    }

    pub fn set_paint(&mut self, c: i32, r: i32, col: u8) {
        if c < 0 || r < 0 || c >= self.cols as i32 || r >= self.rows as i32 {
            return;
        }
        let idx = r as usize * self.cols + c as usize;
        if self.paint[idx] != col {
            self.paint[idx] = col;
            self.dirty_paint.push((c as usize, r as usize, col));
        }
    }

    pub fn fx(&mut self, kind: u8, x: f32, y: f32, color: u8, n: u8) {
        if self.fx.len() < 48 {
            self.fx.push(FxEvent {
                kind,
                x,
                y,
                color,
                n,
            });
        }
    }

    pub fn text(&mut self, x: f32, y: f32, text: &str, color: u8) {
        if self.texts.len() < 12 {
            self.texts.push(TextEvent {
                x,
                y,
                color,
                text: text.to_string(),
            });
        }
    }

    pub fn show_hint(&mut self, text: &str, frames: i32) {
        self.hint = text.to_string();
        self.hint_timer = frames;
        self.hint_seq = self.hint_seq.wrapping_add(1);
    }

    pub fn pcx(&self) -> f32 {
        self.player.x + self.player.w * 0.5
    }

    pub fn pcy(&self) -> f32 {
        self.player.y + self.player.h * 0.5
    }

    pub fn fragments_collected(&self) -> i32 {
        let f_cnt = self.fragments.iter().filter(|f| f.taken).count() as i32;
        let b_cnt = self.beacons.iter().filter(|b| b.lit).count() as i32;
        let r_cnt = self.rods.iter().filter(|r| r.charged && !r.arena).count() as i32;
        f_cnt + b_cnt + r_cnt
    }

    pub fn explored_pct(&self) -> u32 {
        if self.explored.is_empty() {
            return 0;
        }
        let seen = self.explored.iter().filter(|&&v| v > 0).count();
        ((seen * 100) / self.explored.len()) as u32
    }

    pub fn teleport_to_shrine(&mut self, idx: usize) -> bool {
        if idx >= self.shrines.len() || !self.shrines[idx].active || self.cleared {
            return false;
        }
        let sx = self.shrines[idx].x;
        let sy = self.shrines[idx].y;
        self.player.x = sx - self.player.w * 0.5 + 26.0;
        self.player.y = sy - self.player.h;
        self.player.vx = 0.0;
        self.player.vy = 0.0;
        self.player.slamming = false;
        self.player.dash_timer = 0;
        self.player.drill_up = 0;
        self.player.stuck = StuckState::None;
        self.player.climbing = false;
        self.player.last_safe_x = self.player.x;
        self.player.last_safe_y = self.player.y;
        self.respawn_shrine = idx;
        self.camera_x = self.pcx() - 320.0;
        self.camera_y = self.pcy() - 190.0;
        let name = self.shrines[idx].name;
        self.show_hint(&format!("Viaje rápido: {}", name), 180);
        self.fx(fxk::SPARKLE, sx, sy - 24.0, fxc::YELLOW, 20);
        self.fail_trial();
        true
    }

    fn respawn(&mut self) {
        let s = &self.shrines[self.respawn_shrine];
        self.player.x = s.x - self.player.w * 0.5 + 26.0;
        self.player.y = s.y - self.player.h;
        self.player.vx = 0.0;
        self.player.vy = 0.0;
        self.player.hp = self.player.max_hp;
        self.player.oxygen = self.player.max_oxygen;
        self.player.invuln = 90;
        self.player.star_timer = 0;
        self.player.death_timer = 0;
        self.player.slamming = false;
        self.player.dash_timer = 0;
        self.player.drill_up = 0;
        self.player.stuck = StuckState::None;
        self.player.climbing = false;
        self.player.last_safe_x = self.player.x;
        self.player.last_safe_y = self.player.y;
        let lost = (self.orbs / 10).min(15);
        if lost > 0 {
            self.orbs -= lost;
            self.show_hint(
                &format!("Despiertas en el santuario • perdiste {} orbes", lost),
                200,
            );
        }
    }

    pub fn hurt_player(&mut self, events: &mut Vec<RealmEvent>, src_x: f32) {
        if self.player.invuln > 0
            || self.player.star_timer > 0
            || self.player.death_timer > 0
            || self.player.dash_timer > 0
            || self.player.drill_up > 0
            || self.cleared
        {
            return;
        }
        self.player.hp -= 1;
        self.player.invuln = 75;
        let px = self.pcx();
        self.player.vx = if px < src_x { -5.0 } else { 5.0 };
        self.player.vy = -6.0;
        self.player.stuck = StuckState::None;
        self.player.slamming = false;
        self.player.climbing = false;
        self.shake = self.shake.max(6.0);
        self.fx(fxk::BURST, px, self.pcy(), fxc::RED, 12);
        events.push(RealmEvent::Haptic("heavy"));
        if self.player.hp <= 0 {
            self.player.death_timer = 80;
            self.player.vy = -8.0;
            self.deaths += 1;
            self.fail_trial();
            events.push(RealmEvent::Sfx("die"));
        } else {
            events.push(RealmEvent::Sfx("power_down"));
        }
    }

    pub fn step(&mut self, input: RealmInput, view_w: f32, view_h: f32) -> Vec<RealmEvent> {
        let mut events = Vec::new();
        self.frame += 1;
        let jump_pressed = input.jump && !self.prev_jump;
        let fire_pressed = input.fire && !self.prev_fire;
        let spin_pressed = input.spin && !self.prev_spin;
        let run_pressed = input.run && !self.prev_run;
        let up_pressed = input.up && !self.prev_up;
        let build_pressed = input.build && !self.prev_build;
        self.prev_build = input.build;
        self.prev_jump = input.jump;
        self.prev_fire = input.fire;
        self.prev_spin = input.spin;
        self.prev_up = input.up;
        self.prev_run = input.run;

        if self.hint_timer > 0 {
            self.hint_timer -= 1;
        }
        if self.shake > 0.0 {
            self.shake = (self.shake - 0.5).max(0.0);
        }
        if self.combo_timer > 0 {
            self.combo_timer -= 1;
            if self.combo_timer == 0 {
                self.combo = 0;
            }
        }

        if self.cleared {
            self.clear_timer += 1;
            if self.clear_timer % 10 == 0 {
                let c = [fxc::PINK, fxc::SKY, fxc::YELLOW, fxc::GREEN]
                    [(self.clear_timer as usize / 10) % 4];
                let sx = self.portal_x + ((self.clear_timer as f32) * 0.7).sin() * 90.0;
                let sy = self.portal_y - 90.0 - ((self.clear_timer as f32) * 0.3).cos() * 30.0;
                self.fx(fxk::BURST, sx, sy, c, 16);
            }
            if self.clear_timer > 260 {
                self.request_next = true;
            }
            self.update_camera(view_w, view_h);
            return events;
        }

        // Ciclo día/noche
        if self.has_day_night {
            self.clock += 1;
            let phase = (self.clock % self.day_length) as f32 / self.day_length as f32;
            let night = phase > 0.62;
            if night != self.is_night {
                self.is_night = night;
                self.show_hint(
                    if night {
                        "CAE LA NOCHE: brillan las escaleras de luciérnagas y salen las sombras"
                    } else {
                        "AMANECE: los girasoles vuelven a impulsarte"
                    },
                    240,
                );
                events.push(RealmEvent::Sfx(if night {
                    "chase_growl"
                } else {
                    "checkpoint"
                }));
            }
        }

        if self.player.death_timer > 0 {
            self.player.death_timer -= 1;
            self.player.vy = (self.player.vy + 0.3).min(6.0);
            self.player.y += self.player.vy;
            if self.player.death_timer <= 0 {
                self.respawn();
            }
            self.update_camera(view_w, view_h);
            return events;
        }

        let p = &mut self.player;
        if p.invuln > 0 {
            p.invuln -= 1;
        }
        if p.tool_cooldown > 0 {
            p.tool_cooldown -= 1;
        }
        if p.polarity_cooldown > 0 {
            p.polarity_cooldown -= 1;
        }
        if p.drilling > 0 {
            p.drilling -= 1;
        }
        if p.shooting > 0 {
            p.shooting -= 1;
        }
        if p.dash_timer > 0 {
            p.dash_timer -= 1;
        }
        if p.dash_cooldown > 0 {
            p.dash_cooldown -= 1;
        }
        if p.drill_up > 0 {
            p.drill_up -= 1;
            if p.drill_up == 0 {
                // Al terminar de perforar sigue subiendo un poco, sin tirón
                p.vy = p.vy.max(-4.0);
            }
        }
        if p.land_timer > 0 {
            p.land_timer -= 1;
        }
        p.anim = p.anim.wrapping_add(1);

        // Mantener Y: volver al último santuario
        self.return_hold = if input.spin { self.return_hold + 1 } else { 0 };
        if self.return_hold == RETURN_HOLD_FRAMES {
            let target = self.respawn_shrine;
            if self.teleport_to_shrine(target) {
                events.extend([RealmEvent::Sfx("portal"), RealmEvent::Haptic("medium")]);
            }
        }

        // Super Taladro hacia arriba (B + ▲); si no, dash táctico con B
        let drilled_up = run_pressed && input.up && self.try_drill_up(&mut events);
        if run_pressed
            && !drilled_up
            && !input.up
            && self.player.dash_cooldown <= 0
            && !self.player.swimming
        {
            let dir = if input.right {
                1.0
            } else if input.left {
                -1.0
            } else {
                self.player.facing
            };
            let turbo = self.upgrades.dash_turbo;
            let p = &mut self.player;
            p.facing = dir;
            p.dash_timer = if turbo { 13 } else { 11 };
            p.dash_cooldown = if turbo { 18 } else { 34 };
            p.vx = dir * 9.8;
            p.vy = p.vy.min(0.5);
            p.stuck = StuckState::None;
            p.climbing = false;
            let (x, y) = (self.pcx(), self.pcy());
            self.fx(fxk::DUST, x - dir * 10.0, y + 8.0, fxc::SKY, 8);
            events.extend([RealmEvent::Sfx("cape_spin"), RealmEvent::Haptic("light")]);
        }

        // Pisotón sísmico (▼ en el aire)
        if !self.player.on_ground
            && !self.player.swimming
            && !self.player.climbing
            && self.player.stuck == StuckState::None
            && input.down
            && !self.player.slamming
            && self.player.vy > -4.0
        {
            self.player.slamming = true;
            self.player.vy = 13.5;
            self.player.vx *= 0.2;
            events.push(RealmEvent::Sfx("wrench_throw"));
        }

        // Pesca (X junto a un lugar de pesca); si no, herramientas (X) y secundaria (Y)
        let was_fishing = self.fishing.is_some();
        if !self.update_fishing(&mut events, input, fire_pressed, jump_pressed) {
            self.use_tools(&mut events, input, fire_pressed, spin_pressed);
        }
        let jump_pressed = jump_pressed && !was_fishing && self.fishing.is_none();

        // Construir bloques (🧱) y recarga lenta para no quedar varado
        if build_pressed {
            self.try_build(&mut events, input);
        }
        if self.realm != RealmId::Roots && self.player.blocks < 6 && self.frame % 240 == 0 {
            self.player.blocks += 1;
        }

        // Conversar / comprar (▲)
        self.update_npcs(&mut events, up_pressed);

        // Entorno: agua, oxígeno, enredaderas, zonas
        self.physics(&mut events, input, jump_pressed);

        // Peligros, girasoles, santuarios, portal
        if self.hazards_and_landmarks(&mut events) {
            return events;
        }

        self.collect(&mut events);
        self.update_chests(&mut events);
        self.update_secrets(&mut events);
        self.update_trials(&mut events);
        self.update_brawls(&mut events, up_pressed);
        self.step_enemies(&mut events);
        self.step_guardian(&mut events);
        self.step_projectiles(&mut events);
        self.update_storm(&mut events, view_w);
        self.update_clock(&mut events);
        self.update_symphony(&mut events);
        self.update_glacier(&mut events);
        self.update_volcano();
        self.update_star();
        self.explore();
        self.update_music();
        self.update_camera(view_w, view_h);
        events
    }

    fn physics(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput, jump_pressed: bool) {
        let cc = (self.pcx() / TS).floor() as i32;
        let cr = (self.pcy() / TS).floor() as i32;
        let hr = ((self.player.y + 4.0) / TS).floor() as i32;
        let in_water = is_water(self.tile_at(cc, cr));
        let head_water = is_water(self.tile_at(cc, hr));
        if in_water && !self.player.swimming && self.player.vy > 3.0 {
            let (x, y) = (self.pcx(), self.player.y + self.player.h);
            self.fx(fxk::SPLASH, x, y, fxc::SKY, 12);
            events.push(RealmEvent::Sfx("splash"));
        }
        self.player.swimming = in_water;
        if in_water {
            self.player.slamming = false;
            self.player.drill_up = 0;
        }

        // Columna de la enredadera que toca el jugador (si hay)
        let vine_col = {
            let p = &self.player;
            let l = ((p.x + 5.0) / TS).floor() as i32;
            let rr = ((p.x + p.w - 5.0) / TS).floor() as i32;
            let t0 = ((p.y + 4.0) / TS).floor() as i32;
            let b0 = ((p.y + p.h - 4.0) / TS).floor() as i32;
            let mut found = None;
            'outer: for r in t0..=b0 {
                for c in l..=rr {
                    if self.tile_at(c, r) == tile::VINE {
                        found = Some(c);
                        break 'outer;
                    }
                }
            }
            found
        };
        let on_vine = vine_col.is_some();
        if !on_vine {
            self.player.climbing = false;
        } else if (input.up || (input.down && !self.player.on_ground))
            && !self.player.climbing
            && !self.player.slamming
            && self.player.dash_timer == 0
            && self.player.drill_up == 0
        {
            self.player.climbing = true;
            self.player.drill_air = false;
        }

        if head_water {
            self.player.oxygen = (self.player.oxygen - 1).max(0);
            if self.player.oxygen == 0 && self.frame % 80 == 0 {
                self.player.invuln = 0;
                let px = self.pcx();
                self.hurt_player(events, px);
                self.show_hint(
                    "¡SIN AIRE! Busca columnas de burbujas o sal a la superficie",
                    140,
                );
            }
        } else {
            self.player.oxygen = (self.player.oxygen + 14).min(self.player.max_oxygen);
        }

        let mut updraft = 0.0_f32;
        let mut in_bubbles = false;
        for z in &self.zones {
            let p = &self.player;
            if p.x + p.w > z.x && p.x < z.x + z.w && p.y + p.h > z.y && p.y < z.y + z.h {
                if z.kind == ZoneKind::Bubbles {
                    self.player.oxygen = (self.player.oxygen + 16).min(self.player.max_oxygen);
                    updraft = updraft.max(z.force * 0.5);
                    in_bubbles = true;
                } else {
                    updraft = updraft.max(z.force);
                }
            }
        }

        let dir_x = (input.right as i32 - input.left as i32) as f32;
        if dir_x != 0.0 && self.player.stuck == StuckState::None && self.player.dash_timer == 0 {
            self.player.facing = dir_x;
        }
        let floor_paint = if self.player.on_ground {
            let fc0 = ((self.player.x + 2.0) / TS).floor() as i32;
            let fc1 = ((self.player.x + self.player.w - 2.0) / TS).floor() as i32;
            let fr = ((self.player.y + self.player.h + 1.0) / TS).floor() as i32;
            let p0 = self.paint_at(fc0, fr);
            if p0 != paint::NONE {
                p0
            } else {
                self.paint_at(fc1, fr)
            }
        } else {
            paint::NONE
        };
        let mut max_speed = if floor_paint == paint::ORANGE {
            ORANGE_RUN
        } else if input.run {
            RUN
        } else {
            WALK
        };
        if in_water {
            max_speed = if input.run { 3.8 } else { 2.8 };
        }

        let hooked = self.player.hooked;
        let jump_pressed = if hooked {
            self.hook_physics(events, input, jump_pressed);
            false
        } else {
            jump_pressed
        };
        if hooked {
            // El péndulo del gancho ya calculó la velocidad
        } else if self.player.climbing {
            // Trepando arriba/abajo, el lateral apenas desvía y el jugador se
            // centra solo en la enredadera: no te caes por rozar ◀ ▶.
            let vertical = input.up || input.down;
            self.player.vx = dir_x * if vertical { 1.1 } else { 2.5 };
            if let (Some(c), true) = (vine_col, dir_x == 0.0 && vertical) {
                let target = c as f32 * TS + TS * 0.5;
                self.player.vx = ((target - self.pcx()) * 0.25).clamp(-2.0, 2.0);
            }
            self.player.vy = (input.down as i32 - input.up as i32) as f32 * 3.2;
            self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
            if jump_pressed {
                self.player.climbing = false;
                self.player.vy = -JUMP_V * 0.92;
                self.player.jump_rising = true;
                events.push(RealmEvent::Sfx("jump"));
            }
        } else if self.player.stuck != StuckState::None {
            self.player.vx = 0.0;
            self.player.vy = 0.0;
            if self.player.stuck == StuckState::Ceiling {
                self.player.vx = dir_x * 2.8;
            } else {
                self.player.vy = (input.down as i32 - input.up as i32) as f32 * 2.8;
            }
            let release = match self.player.stuck {
                StuckState::Ceiling => input.down,
                StuckState::WallLeft => input.right,
                StuckState::WallRight => input.left,
                StuckState::None => false,
            };
            if jump_pressed || release {
                let prev = self.player.stuck;
                self.player.stuck = StuckState::None;
                self.player.vy = if prev == StuckState::Ceiling {
                    2.0
                } else {
                    -JUMP_V * 0.92
                };
                if prev == StuckState::WallLeft {
                    self.player.vx = 5.5;
                } else if prev == StuckState::WallRight {
                    self.player.vx = -5.5;
                }
                events.push(RealmEvent::Sfx("wall_jump"));
            }
            // Si ya no hay pintura verde, se despega
            if !self.still_stuck() {
                self.player.stuck = StuckState::None;
            }
        } else if self.player.drill_up > 0 {
            // Super Taladro: sube recto, con un poco de control lateral
            self.player.vy = -drill::DRILL_UP_V;
            self.player.vx = dir_x * 2.2;
        } else if self.player.dash_timer > 0 {
            self.player.vy = (self.player.vy + 0.1).min(2.0);
            if self.frame % 3 == 0 {
                let (x, y) = (self.pcx() - self.player.facing * 12.0, self.pcy());
                self.fx(fxk::DUST, x, y, fxc::SKY, 2);
            }
        } else {
            // En el hielo cuesta frenar y arrancar (R-7)
            let on_ice = self.player.on_ground && {
                let fc0 = ((self.player.x + 2.0) / TS).floor() as i32;
                let fc1 = ((self.player.x + self.player.w - 2.0) / TS).floor() as i32;
                let fr = ((self.player.y + self.player.h + 1.0) / TS).floor() as i32;
                is_slippery(self.tile_at(fc0, fr)) || is_slippery(self.tile_at(fc1, fr))
            };
            let accel = if on_ice {
                if dir_x == 0.0 {
                    0.05
                } else {
                    0.13
                }
            } else if self.player.on_ground {
                0.42
            } else {
                0.28
            };
            let target_vx = dir_x * max_speed;
            let p = &mut self.player;
            if (p.vx - target_vx).abs() <= accel {
                p.vx = target_vx;
            } else if p.vx < target_vx {
                p.vx += accel;
            } else {
                p.vx -= accel;
            }

            if self.realm == RealmId::Magnet {
                let (ax, ay) = self.magnet_field();
                self.player.vx += ax * 0.5;
                self.player.vy += ay * 0.5;
            }

            if in_water {
                let p = &mut self.player;
                p.vy += 0.12;
                if input.up {
                    p.vy -= 0.45;
                }
                if input.down {
                    p.vy += 0.35;
                }
                let mut leap = false;
                if jump_pressed {
                    if !head_water {
                        // Cerca de la superficie: salto completo fuera del agua
                        p.vy = -10.4;
                        leap = true;
                        events.push(RealmEvent::Sfx("splash"));
                    } else {
                        p.vy = -5.8;
                        events.push(RealmEvent::Sfx("swim"));
                    }
                }
                // Elevador de burbujas: mantener ▲ o A dentro de una columna
                if in_bubbles && (input.up || input.jump) {
                    p.vy = (p.vy - 0.9).max(-7.5);
                    leap = leap || !head_water;
                }
                if !leap {
                    p.vy = p.vy.clamp(-7.5, 4.8);
                }
            } else {
                let p = &mut self.player;
                p.gliding = !p.on_ground
                    && p.vy > 0.0
                    && input.jump
                    && self.realm == RealmId::Ink
                    && !p.slamming;
                if p.gliding {
                    p.vy = (p.vy + 0.15).min(2.0) - updraft * 0.55;
                } else {
                    p.vy = (p.vy + GRAVITY - updraft).min(MAX_FALL);
                }
            }
        }

        // Coyote, buffer, salto y doble salto
        let p = &mut self.player;
        if p.on_ground {
            p.drill_air = false;
            p.coyote = COYOTE;
            p.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
            p.gusts = if self.upgrades.double_gust { 2 } else { 1 };
        } else if p.coyote > 0 {
            p.coyote -= 1;
        }
        if jump_pressed {
            p.jump_buffer = BUFFER;
        } else if p.jump_buffer > 0 {
            p.jump_buffer -= 1;
        }
        if p.jump_buffer > 0 && !p.swimming && !p.climbing && p.stuck == StuckState::None {
            if p.coyote > 0 {
                p.vy = -(if input.run || p.vx.abs() > RUN {
                    RUN_JUMP_V
                } else {
                    JUMP_V
                });
                p.on_ground = false;
                p.coyote = 0;
                p.jump_buffer = 0;
                p.jump_rising = true;
                p.slamming = false;
                let (x, y) = (p.x + p.w * 0.5, p.y + p.h);
                self.fx(fxk::DUST, x, y, fxc::CREAM, 5);
                events.extend([RealmEvent::Sfx("jump"), RealmEvent::Haptic("light")]);
            } else if p.air_jumps > 0 {
                p.air_jumps -= 1;
                p.vy = -DOUBLE_JUMP_V;
                p.jump_buffer = 0;
                p.jump_rising = true;
                p.slamming = false;
                let (x, y) = (p.x + p.w * 0.5, p.y + p.h);
                self.fx(fxk::RING, x, y, fxc::ICE, 10);
                events.extend([RealmEvent::Sfx("spin_jump"), RealmEvent::Haptic("light")]);
            }
        }
        let p = &mut self.player;
        if !input.jump && p.jump_rising && p.vy < -3.5 {
            p.vy *= 0.55;
            p.jump_rising = false;
        }
        if p.vy >= 0.0 {
            p.jump_rising = false;
        }

        // Dash = Super Taladro lateral: grietas, tus bloques y (en Raíces) la tierra
        if self.player.dash_timer > 0 {
            self.drill_sideways(events);
        }

        // Colisión horizontal
        self.player.x += self.player.vx;
        let t0 = ((self.player.y + 2.0) / TS).floor() as i32;
        let b0 = ((self.player.y + self.player.h - 2.0) / TS).floor() as i32;
        if self.player.vx > 0.0 {
            let rc = ((self.player.x + self.player.w) / TS).floor() as i32;
            for r in t0..=b0 {
                if self.solid_at(rc, r) {
                    self.player.x = rc as f32 * TS - self.player.w;
                    self.player.vx = 0.0;
                    if self.paint_at(rc, r) == paint::GREEN
                        && !self.player.on_ground
                        && !self.player.swimming
                    {
                        self.player.stuck = StuckState::WallRight;
                        self.player.facing = 1.0;
                    }
                    break;
                }
            }
        } else if self.player.vx < 0.0 {
            let lc = (self.player.x / TS).floor() as i32;
            for r in t0..=b0 {
                if self.solid_at(lc, r) {
                    self.player.x = (lc + 1) as f32 * TS;
                    self.player.vx = 0.0;
                    if self.paint_at(lc, r) == paint::GREEN
                        && !self.player.on_ground
                        && !self.player.swimming
                    {
                        self.player.stuck = StuckState::WallLeft;
                        self.player.facing = -1.0;
                    }
                    break;
                }
            }
        }

        // Super Taladro: perfora el techo antes de chocar con él
        if self.player.drill_up > 0 {
            self.drill_ceiling(events);
        }

        // Colisión vertical + pintura + hongos + pisotón
        let prev_bottom = self.player.y + self.player.h;
        let was_ground = self.player.on_ground;
        let fall_speed = self.player.vy;
        self.player.y += self.player.vy;
        self.player.on_ground = false;
        let l0 = ((self.player.x + 2.0) / TS).floor() as i32;
        let r0 = ((self.player.x + self.player.w - 2.0) / TS).floor() as i32;
        if self.player.vy >= 0.0 {
            let bc = ((self.player.y + self.player.h) / TS).floor() as i32;
            for c in l0..=r0 {
                let t = self.tile_at(c, bc);
                let hit_one_way = is_one_way(t, self.is_night)
                    && !input.down
                    && prev_bottom <= bc as f32 * TS + 6.0;
                if is_solid(t) || hit_one_way {
                    self.player.y = bc as f32 * TS - self.player.h;
                    if self.player.slamming {
                        self.player.vy = 0.0;
                        self.player.on_ground = true;
                        self.execute_slam_impact(events);
                    } else if t == tile::MUSHROOM && !input.down {
                        self.player.vy = -(if input.jump {
                            MUSHROOM_BOUNCE + 1.8
                        } else {
                            MUSHROOM_BOUNCE
                        });
                        self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
                        let x = c as f32 * TS + 16.0;
                        let y = bc as f32 * TS;
                        self.fx(fxk::BURST, x, y, fxc::PINK, 10);
                        events.extend([RealmEvent::Sfx("bounce"), RealmEvent::Haptic("medium")]);
                    } else if self.paint_at(c, bc) == paint::BLUE && !input.down {
                        self.player.vy = -BLUE_BOUNCE;
                        let x = c as f32 * TS + 16.0;
                        let y = bc as f32 * TS;
                        self.fx(fxk::BURST, x, y, fxc::PAINT_BLUE, 12);
                        events.extend([RealmEvent::Sfx("spring"), RealmEvent::Haptic("medium")]);
                    } else {
                        self.player.vy = 0.0;
                        self.player.on_ground = true;
                        if !was_ground && fall_speed > 6.0 {
                            self.player.land_timer = 8;
                            let (x, y) = (self.pcx(), self.player.y + self.player.h);
                            self.fx(fxk::DUST, x, y, fxc::CREAM, 6);
                            events.push(RealmEvent::Sfx("land"));
                        }
                        if !hit_one_way
                            && t != tile::CRUMBLE
                            && !is_solid(self.tile_at(c, bc - 1))
                            && !is_water(self.tile_at(c, bc - 1))
                        {
                            self.player.last_safe_x = self.player.x;
                            self.player.last_safe_y = self.player.y;
                        }
                    }
                    break;
                }
            }
        } else {
            let tcr = (self.player.y / TS).floor() as i32;
            for c in l0..=r0 {
                if self.solid_at(c, tcr) {
                    self.player.y = (tcr + 1) as f32 * TS;
                    self.player.vy = 0.0;
                    if self.player.drill_up > 0 {
                        self.drill_bonk(events);
                    } else if self.paint_at(c, tcr) == paint::GREEN && !self.player.swimming {
                        self.player.stuck = StuckState::Ceiling;
                    } else {
                        events.push(RealmEvent::Sfx("bump"));
                    }
                    break;
                }
            }
        }
        if self.player.on_ground {
            if self.player.hooked {
                self.player.hooked = false;
            }
            if self.combo > 0 && self.combo_timer == 0 {
                self.combo = 0;
            }
            if self.player.stuck != StuckState::None {
                self.player.stuck = StuckState::None;
            }
        }
    }

    fn still_stuck(&self) -> bool {
        let p = &self.player;
        match p.stuck {
            StuckState::None => false,
            StuckState::WallLeft | StuckState::WallRight => {
                let c = if p.stuck == StuckState::WallLeft {
                    ((p.x - 2.0) / TS).floor() as i32
                } else {
                    ((p.x + p.w + 2.0) / TS).floor() as i32
                };
                let t0 = ((p.y + 2.0) / TS).floor() as i32;
                let b0 = ((p.y + p.h - 2.0) / TS).floor() as i32;
                (t0..=b0).any(|r| self.solid_at(c, r) && self.paint_at(c, r) == paint::GREEN)
            }
            StuckState::Ceiling => {
                let r = ((p.y - 2.0) / TS).floor() as i32;
                let l = ((p.x + 2.0) / TS).floor() as i32;
                let rr = ((p.x + p.w - 2.0) / TS).floor() as i32;
                (l..=rr).any(|c| self.solid_at(c, r) && self.paint_at(c, r) == paint::GREEN)
            }
        }
    }

    /// Devuelve true si el reino se completó este frame.
    fn hazards_and_landmarks(&mut self, events: &mut Vec<RealmEvent>) -> bool {
        let feet_c = (self.pcx() / TS).floor() as i32;
        let feet_r = ((self.player.y + self.player.h - 2.0) / TS).floor() as i32;
        let center_t = self.tile_at(feet_c, feet_r);
        if center_t == tile::SPIKES || is_hazard_sea(center_t) {
            let sx = self.pcx();
            self.player.invuln = 0;
            self.hurt_player(events, sx);
            if is_hazard_sea(center_t) && self.player.hp > 0 {
                let (x, y) = (self.pcx(), self.player.y + self.player.h);
                let col = if center_t == tile::CLOUD_SEA {
                    fxc::WHITE
                } else {
                    fxc::MAGENTA
                };
                self.fx(fxk::SPLASH, x, y, col, 14);
                self.player.hooked = false;
                self.fishing = None;
                self.player.x = self.player.last_safe_x;
                self.player.y = self.player.last_safe_y;
                self.player.vx = 0.0;
                self.player.vy = 0.0;
            }
        }
        // Caída fuera del mundo: vuelve al último suelo seguro
        if self.player.y > self.rows as f32 * TS + 64.0 {
            self.player.x = self.player.last_safe_x;
            self.player.y = self.player.last_safe_y;
            self.player.vx = 0.0;
            self.player.vy = 0.0;
        }

        if !self.is_night {
            let mut boost: Option<(f32, f32)> = None;
            for sf in &self.sunflowers {
                if (self.pcx() - sf.x).abs() < 22.0
                    && (self.player.y + self.player.h - sf.y).abs() < 24.0
                    && self.player.vy >= -2.0
                {
                    boost = Some((sf.x, sf.y));
                    break;
                }
            }
            if let Some((sx, sy)) = boost {
                self.player.vy = -SUNFLOWER_BOOST;
                self.player.on_ground = false;
                self.player.slamming = false;
                self.fx(fxk::BURST, sx, sy - 24.0, fxc::YELLOW, 14);
                events.extend([RealmEvent::Sfx("spring"), RealmEvent::Haptic("medium")]);
            }
        }

        for idx in 0..self.shrines.len() {
            let sx = self.shrines[idx].x;
            let sy = self.shrines[idx].y;
            if (self.pcx() - sx).abs() < 30.0 && (self.player.y + self.player.h - sy).abs() < 40.0 {
                self.respawn_shrine = idx;
                if self.player.hp < self.player.max_hp && self.frame % 40 == 0 {
                    self.player.hp += 1;
                }
                if !self.shrines[idx].active {
                    self.shrines[idx].active = true;
                    let name = self.shrines[idx].name;
                    self.show_hint(
                        &format!("Santuario {} activado • abre el MAPA para viajar", name),
                        240,
                    );
                    self.fx(fxk::SPARKLE, sx, sy - 30.0, fxc::YELLOW, 22);
                    self.score += 300;
                    events.extend([RealmEvent::Sfx("checkpoint"), RealmEvent::Haptic("success")]);
                }
            }
        }

        if self.portal_open
            && (self.pcx() - self.portal_x).abs() < 36.0
            && (self.player.y + self.player.h - self.portal_y).abs() < 48.0
        {
            self.cleared = true;
            self.clear_timer = 0;
            self.score += 5000 + self.relics_collected * 1000 + self.secrets_found * 500;
            self.fail_trial();
            events.extend([
                RealmEvent::Sfx("stage_clear"),
                RealmEvent::Haptic("success"),
            ]);
            events.push(RealmEvent::Cleared {
                realm_index: self.level_index,
                score: self.score,
                orbs: self.orbs,
                relics: self.relics_collected,
                explored_pct: self.explored_pct(),
                time_frames: self.frame,
                secrets: self.secrets_found,
                chests: self.chests_opened,
            });
            return true;
        }
        false
    }

    fn explore(&mut self) {
        let ec = (self.pcx() / TS) as isize / EXPLORE_CELL as isize;
        let er = (self.pcy() / TS) as isize / EXPLORE_CELL as isize;
        for dr in -2..=2 {
            for dc in -3..=3 {
                let x = ec + dc;
                let y = er + dr;
                if x >= 0
                    && y >= 0
                    && (x as usize) < self.explored_cols
                    && (y as usize) < self.explored_rows
                {
                    let idx = y as usize * self.explored_cols + x as usize;
                    if self.explored[idx] == 0 {
                        self.explored[idx] = 1;
                        self.dirty_explore.push(idx);
                    }
                }
            }
        }
    }

    fn update_music(&mut self) {
        let want = music_for(self);
        if want == self.music {
            self.music_candidate = want;
            self.music_hold = 0;
            return;
        }
        if want == self.music_candidate {
            self.music_hold += 1;
        } else {
            self.music_candidate = want;
            self.music_hold = 0;
        }
        // Histéresis para no cortar la música al cruzar un borde
        if self.music_hold > 40 || want == "boss" || want == "power" || self.music == "power" {
            self.music = want;
            self.music_hold = 0;
        }
    }

    pub fn update_camera(&mut self, view_w: f32, view_h: f32) {
        let look_y = if self.player.vy > 7.0 { 60.0 } else { 0.0 };
        let tx = self.pcx() + self.player.facing * 48.0 - view_w * 0.5;
        let mut ty = self.pcy() - view_h * 0.52 + look_y;
        // Pescando: baja la cámara para ver el corcho (sin perder al jugador)
        if let Some(spot) = self.fishing.and_then(|(i, _, _)| self.fishing_spots.get(i)) {
            ty = ty.max(spot.bob_y + 60.0 - view_h).min(self.player.y - 40.0);
        }
        // Jefe que flota sobre ti (Titán): sube la cámara para verlo, sin perderte
        if let Some(g) = &self.guardian {
            if g.active && !g.defeated && (g.x + g.w * 0.5 - self.pcx()).abs() < view_w * 0.75 {
                let p = &self.player;
                ty = ty.min(g.y - 36.0).max(p.y + p.h + 56.0 - view_h);
            }
        }
        let max_x = (self.cols as f32 * TS - view_w).max(0.0);
        let max_y = (self.rows as f32 * TS - view_h).max(0.0);
        self.camera_x += (tx.clamp(0.0, max_x) - self.camera_x) * 0.14;
        self.camera_y += (ty.clamp(0.0, max_y) - self.camera_y) * 0.14;
    }
}
