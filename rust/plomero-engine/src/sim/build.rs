// ============================================================================
// Construcción: el botón 🧱 coloca un bloque.
//  - En el aire o nadando: bajo tus pies (pilares para salir del agua o salvar
//    una caída).
//  - En el suelo: alarga el piso hacia delante (puentes, hasta 3 casillas).
//    Con ▲: escalón/muro delante, a la altura del cuerpo.
// R-1 coloca tierra (la ganas taladrando), R-2 cajas de madera pintables y
// R-3 imanes de polaridad opuesta (¡pon uno bajo tus pies y pulsa Y!) y R-4
// cajas de madera sobre el mar de nubes.
// ============================================================================

use crate::types::*;

fn free(t: u8) -> bool {
    t == tile::AIR || is_water(t) || is_hazard_sea(t)
}

impl RealmWorld {
    fn block_tile(&self) -> u8 {
        match self.realm {
            RealmId::Roots => tile::DIRT,
            RealmId::Ink
            | RealmId::Storm
            | RealmId::Clock
            | RealmId::Music
            | RealmId::Ice
            | RealmId::Volcano => tile::BUILT,
            RealmId::Magnet => {
                if self.player.polarity == 1 {
                    tile::MAGNET_BLUE
                } else {
                    tile::MAGNET_RED
                }
            }
        }
    }

    pub(super) fn try_build(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.player.blocks <= 0 {
            let how = match self.realm {
                RealmId::Roots => "Sin bloques • taladra tierra con X para juntar más",
                _ => "Sin bloques • busca cajas naranjas o espera: se recargan solos",
            };
            self.show_hint(how, 160);
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        let p = self.player.clone();
        let cc = (self.pcx() / TS).floor() as i32;
        let foot_r = ((p.y + p.h + 2.0) / TS).floor() as i32;
        let body_r = ((p.y + p.h - 4.0) / TS).floor() as i32;
        let mut target: Option<(i32, i32)> = None;
        // En el aire: la fila justo debajo de la que ocupan los pies
        let under_r = ((p.y + p.h - 1.0) / TS).floor() as i32 + 1;
        if !p.on_ground && !p.climbing && free(self.tile_at(cc, under_r)) {
            target = Some((cc, under_r));
        }
        if target.is_none() {
            let dir = if p.facing < 0.0 { -1 } else { 1 };
            let fc = ((self.pcx() + p.facing * (p.w * 0.5 + 12.0)) / TS).floor() as i32;
            let mut options: Vec<(i32, i32)> = Vec::with_capacity(4);
            if input.up {
                // ▲: escalón / muro delante
                options.extend([(fc, body_r), (fc, body_r - 1)]);
            } else {
                // Puente: alarga el piso hasta 3 casillas por delante
                for k in 0..3 {
                    let c = fc + dir * k;
                    let t = self.tile_at(c, foot_r);
                    if free(t) {
                        options.push((c, foot_r));
                        break;
                    }
                    if !is_solid(t) && !is_one_way(t, self.is_night) {
                        break;
                    }
                }
            }
            target = options
                .into_iter()
                .find(|&(c, r)| free(self.tile_at(c, r)) && !self.overlaps_player(c, r));
        }
        let Some((c, r)) = target else {
            events.push(RealmEvent::Sfx("bump"));
            return;
        };
        if c <= 0 || r <= 0 || c >= self.cols as i32 - 1 || r >= self.rows as i32 - 1 {
            return;
        }
        // Bajo los pies: si el jugador ya se hundió un poco, lo subimos encima
        if self.overlaps_player(c, r) {
            let top = r as f32 * TS;
            if p.y + p.h - top < 14.0 {
                self.player.y = top - p.h;
                self.player.vy = self.player.vy.min(0.0);
            } else {
                events.push(RealmEvent::Sfx("bump"));
                return;
            }
        }
        let t = self.block_tile();
        self.set_tile(c, r, t);
        self.set_paint(c, r, paint::NONE);
        self.player.blocks -= 1;
        self.blocks_placed += 1;
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        let col = match self.realm {
            RealmId::Roots => fxc::DIRT,
            RealmId::Ink
            | RealmId::Storm
            | RealmId::Clock
            | RealmId::Music
            | RealmId::Ice
            | RealmId::Volcano => fxc::ORANGE,
            RealmId::Magnet => {
                if t == tile::MAGNET_RED {
                    fxc::RED
                } else {
                    fxc::BLUE
                }
            }
        };
        self.fx(fxk::DUST, x, y, col, 8);
        events.extend([RealmEvent::Sfx("build"), RealmEvent::Haptic("light")]);
        if self.blocks_placed == 1 {
            let tip = match self.realm {
                RealmId::Roots => {
                    "¡Bloque de tierra! Construye escaleras y puentes con lo que taladras"
                }
                RealmId::Ink => {
                    "¡Caja construida! Píntala de azul para rebotar • B (Dash) la recupera"
                }
                RealmId::Magnet => "¡Imán construido! Párate encima y pulsa Y para salir disparado",
                RealmId::Storm => {
                    "¡Caja sobre las nubes! Puentes entre islas • B (Dash) la recupera"
                }
                RealmId::Clock => "¡Caja de engranajes! Escalones y puentes • B (Dash) la recupera",
                RealmId::Music => "¡Caja de música! Escalones y puentes • B (Dash) la recupera",
                RealmId::Ice => "¡Caja sobre el hielo! Escalones y puentes • B (Dash) la recupera",
                RealmId::Volcano => {
                    "¡Caja de basalto! Escalones y puentes sobre la forja • B (Dash) la recupera"
                }
            };
            self.show_hint(tip, 300);
        }
    }

    fn overlaps_player(&self, c: i32, r: i32) -> bool {
        let p = &self.player;
        let (bx, by) = (c as f32 * TS, r as f32 * TS);
        p.x + p.w > bx + 1.0 && p.x < bx + TS - 1.0 && p.y + p.h > by + 1.0 && p.y < by + TS - 1.0
    }
}
