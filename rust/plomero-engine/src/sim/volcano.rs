// ============================================================================
// R-8 Forja de Magma: el reino volcánico.
//  - X lanza una LANZA DE MAGMA frente a ti: daña enemigos, golpea al guardián
//    y rompe muros agrietados.
//  - Y desata una ERUPCIÓN: te impulsa hacia arriba en una columna de fuego
//    (una vez por salto; se recarga en el suelo o una enredadera) y genera una
//    onda expansiva que daña enemigos cercanos.
// ============================================================================

use crate::types::*;

const MAGMA_REACH: i32 = 4;
const ERUPTION_COOLDOWN: i32 = 28;
const ERUPTION_VY: f32 = -12.4;
const ERUPTION_RADIUS: f32 = 84.0;

impl RealmWorld {
    /// X en R-8: Lanza de Magma frente al jugador.
    pub(super) fn magma_blast(&mut self, events: &mut Vec<RealmEvent>) {
        let f = self.player.facing;
        let fi = if f >= 0.0 { 1 } else { -1 };
        let pc = (self.pcx() / TS).floor() as i32;
        let r0 = (self.player.y / TS).floor() as i32;
        let r1 = ((self.player.y + self.player.h - 1.0) / TS).floor() as i32;
        self.player.shooting = 12;

        for d in 1..=MAGMA_REACH {
            let c = pc + fi * d;
            for r in r0..=r1 {
                if self.tile_at(c, r) == tile::CRACKED {
                    self.break_cracked(events, c, r);
                }
            }
            let x = (c as f32 + 0.5) * TS;
            let y = self.pcy() - 2.0;
            self.fx(
                fxk::BURST,
                x,
                y,
                if d % 2 == 1 { fxc::ORANGE } else { fxc::RED },
                6,
            );
        }

        // Daña enemigos y guardián dentro del chorro de magma
        let (x0, x1) = if fi > 0 {
            (self.pcx(), self.pcx() + MAGMA_REACH as f32 * TS + 10.0)
        } else {
            (self.pcx() - MAGMA_REACH as f32 * TS - 10.0, self.pcx())
        };
        let (y0, y1) = (self.player.y - 16.0, self.player.y + self.player.h + 8.0);
        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive || self.enemy_dormant(idx) {
                continue;
            }
            let e = &self.enemies[idx];
            if e.x + e.w > x0 && e.x < x1 && e.y + e.h > y0 && e.y < y1 {
                self.damage_enemy(events, idx, 2, f);
            }
        }
        let hit_guardian = self.guardian.as_ref().is_some_and(|g| {
            g.active && !g.defeated && g.x + g.w > x0 && g.x < x1 && g.y + g.h > y0 && g.y < y1
        });
        if hit_guardian {
            self.damage_guardian(events, 1, None);
        }

        self.shake = self.shake.max(2.5);
        events.extend([RealmEvent::Sfx("flame"), RealmEvent::Haptic("light")]);
    }

    /// Y en R-8: Erupción vertical con onda de fuego.
    pub(super) fn volcano_eruption(&mut self, events: &mut Vec<RealmEvent>) {
        if self.metro_cool > 0 || self.player.gusts <= 0 || self.player.death_timer > 0 {
            return;
        }
        self.metro_cool = ERUPTION_COOLDOWN;
        self.player.gusts = (self.player.gusts - 1).max(0);
        self.player.vy = ERUPTION_VY;
        self.player.on_ground = false;
        self.player.climbing = false;
        self.player.slamming = false;

        let (cx, cy) = (self.pcx(), self.player.y + self.player.h);
        self.fx(fxk::RING, cx, cy, fxc::ORANGE, 18);
        self.fx(fxk::BURST, cx, cy, fxc::RED, 16);
        self.fx(fxk::SPARKLE, cx, cy - 8.0, fxc::GOLD, 10);
        self.shake = self.shake.max(4.5);

        // Rompe suelo agrietado justo bajo los pies
        let fc = (cx / TS).floor() as i32;
        let fr = ((cy + 2.0) / TS).floor() as i32;
        for dc in -1..=1 {
            if self.tile_at(fc + dc, fr) == tile::CRACKED {
                self.break_cracked(events, fc + dc, fr);
            }
        }

        // Onda expansiva a enemigos cercanos
        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive || self.enemy_dormant(idx) {
                continue;
            }
            let e = &self.enemies[idx];
            let (ex, ey) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            if (ex - cx).hypot(ey - cy) < ERUPTION_RADIUS {
                self.damage_enemy(events, idx, 2, if ex >= cx { 1.0 } else { -1.0 });
            }
        }

        events.extend([
            RealmEvent::Sfx("flame"),
            RealmEvent::Sfx("jump"),
            RealmEvent::Haptic("medium"),
        ]);
    }

    /// Actualización por frame de R-8: recarga la Erupción al tocar suelo o enredadera.
    pub(super) fn update_volcano(&mut self) {
        if self.realm != RealmId::Volcano {
            return;
        }
        if self.metro_cool > 0 {
            self.metro_cool -= 1;
        }
        if self.player.on_ground || self.player.climbing {
            self.player.gusts = 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::gen::build_realm_world;
    use crate::types::*;

    #[test]
    fn volcano_world_builds_and_spawns_on_ground() {
        let mut w = build_realm_world(7);
        assert_eq!(w.realm, RealmId::Volcano);
        for _ in 0..60 {
            w.step(RealmInput::default(), 640.0, 360.0);
        }
        assert!(w.player.on_ground, "R-8 aterriza en suelo firme");
        assert_eq!(w.brawls.len(), 1, "R-8 tiene Desafío de Combate");
        assert!(w.fragments.len() == 6, "R-8 tiene 6 núcleos de magma");
        assert!(w.secrets.len() >= 3, "R-8 tiene al menos 3 salas secretas");
        assert!(w.relics_total >= 5, "R-8 tiene al menos 5 reliquias");
    }

    #[test]
    fn volcano_magma_blast_and_eruption_work() {
        let mut w = build_realm_world(7);
        for _ in 0..10 {
            w.step(RealmInput::default(), 640.0, 360.0);
        }
        // Y: Erupción lanza al jugador hacia arriba
        let y0 = w.player.y;
        let evs = w.step(RealmInput { spin: true, ..Default::default() }, 640.0, 360.0);
        assert!(
            evs.iter().any(|e| matches!(e, RealmEvent::Sfx("flame"))),
            "Y suena a llama en R-8"
        );
        assert!(w.player.vy < -8.0, "Y impulsa hacia arriba");
        for _ in 0..8 {
            w.step(RealmInput::default(), 640.0, 360.0);
        }
        assert!(w.player.y < y0 - 20.0, "el jugador sube con la Erupción");

        // X: Lanza de Magma rompe muros agrietados frente al jugador
        let pc = (w.pcx() / TS).floor() as i32;
        let pr = (w.pcy() / TS).floor() as i32;
        w.player.facing = 1.0;
        w.player.tool_cooldown = 0;
        w.set_tile(pc + 2, pr, tile::CRACKED);
        let evs = w.step(RealmInput { fire: true, ..Default::default() }, 640.0, 360.0);
        assert!(
            evs.iter().any(|e| matches!(e, RealmEvent::Sfx("flame"))),
            "X dispara magma en R-8"
        );
        assert_eq!(w.tile_at(pc + 2, pr), tile::AIR, "el magma rompe grietas");
    }
}
