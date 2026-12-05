// ============================================================================
// Generador de Reinos: utilidades compartidas para construir mapas a mano
// (con ruido determinista) y poblarlos de vida: NPCs, cofres, desafíos...
// ============================================================================

mod clock;
mod music;
mod ice;
mod ink;
mod magnet;
mod roots;
mod storm;
mod volcano;

use crate::types::*;

pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }

    pub fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) as f32) / 4294967296.0
    }

    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        lo + (self.next_f32() * (hi - lo + 1) as f32).floor() as i32
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.next_f32() < p
    }
}

pub fn empty_world(realm: RealmId, cols: usize, rows: usize) -> RealmWorld {
    let ec = cols.div_ceil(EXPLORE_CELL);
    let er = rows.div_ceil(EXPLORE_CELL);
    RealmWorld {
        realm,
        level_index: realm as usize,
        cols,
        rows,
        tiles: vec![tile::AIR; cols * rows],
        paint: vec![paint::NONE; cols * rows],
        tile_damage: vec![0; cols * rows],
        explored: vec![0; ec * er],
        explored_cols: ec,
        explored_rows: er,
        surface_row: vec![rows as i16; cols],
        water_row: -1,
        player: Player {
            x: 0.0,
            y: 0.0,
            w: 20.0,
            h: 28.0,
            vx: 0.0,
            vy: 0.0,
            facing: 1.0,
            on_ground: false,
            coyote: 0,
            jump_buffer: 0,
            air_jumps: 0,
            jump_rising: false,
            hp: 6,
            max_hp: 6,
            invuln: 60,
            climbing: false,
            swimming: false,
            gliding: false,
            stuck: StuckState::None,
            oxygen: 1200,
            max_oxygen: 1200,
            polarity: 1,
            polarity_cooldown: 0,
            paint_color: paint::BLUE,
            seeds: 5,
            max_seeds: 9,
            tool_cooldown: 0,
            drilling: 0,
            shooting: 0,
            dash_timer: 0,
            dash_cooldown: 0,
            slamming: false,
            anim: 0,
            land_timer: 0,
            last_safe_x: 0.0,
            last_safe_y: 0.0,
            death_timer: 0,
            blocks: 0,
            max_blocks: 30,
            hooked: false,
            hook_x: 0.0,
            hook_y: 0.0,
            rope: 0.0,
            gusts: 1,
            star_timer: 0,
            drill_up: 0,
            drill_air: false,
        },
        upgrades: Upgrades::default(),
        enemies: Vec::new(),
        guardian: None,
        pickups: Vec::new(),
        fragments: Vec::new(),
        fragments_needed: 6,
        relics_total: 0,
        relics_collected: 0,
        shrines: Vec::new(),
        beacons: Vec::new(),
        zones: Vec::new(),
        sunflowers: Vec::new(),
        chests: Vec::new(),
        npcs: Vec::new(),
        trials: Vec::new(),
        secrets: Vec::new(),
        decor: Vec::new(),
        projectiles: Vec::new(),
        portal_x: 0.0,
        portal_y: 0.0,
        portal_open: false,
        respawn_shrine: 0,
        orbs: 0,
        score: 0,
        clock: 0,
        day_length: 4800,
        has_day_night: false,
        is_night: false,
        camera_x: 0.0,
        camera_y: 0.0,
        shake: 0.0,
        frame: 0,
        hint: String::new(),
        hint_timer: 330,
        hint_seq: 1,
        hint_sent_seq: 0,
        cleared: false,
        clear_timer: 0,
        request_next: false,
        prev_jump: false,
        prev_fire: false,
        prev_spin: false,
        prev_up: false,
        prev_run: false,
        next_id: 1,
        deaths: 0,
        return_hold: 0,
        music: "",
        music_candidate: "",
        music_hold: 0,
        active_trial: None,
        brawls: Vec::new(),
        active_brawl: None,
        brawl_wins: 0,
        secrets_found: 0,
        chests_opened: 0,
        talk_npc: -1,
        quest: None,
        prev_build: false,
        blocks_placed: 0,
        pristine_tiles: Vec::new(),
        pristine_paint: Vec::new(),
        rods: Vec::new(),
        strikes: Vec::new(),
        storm_timer: 120,
        crumbles: Vec::new(),
        fishing_spots: Vec::new(),
        fishing: None,
        last_catch: "",
        fish_caught: 0,
        golden_fish: 0,
        star_timer: 0,
        stars_caught: 0,
        hooks_used: 0,
        time_freeze: 0,
        freeze_cool: 0,
        freezes_used: 0,
        echo: None,
        echo_cool: 0,
        echoes_used: 0,
        history: Vec::new(),
        history_head: 0,
        time_gates: Vec::new(),
        echo_opens: 0,
        beat_phase: 0,
        beat_timer: 0,
        beat_cells: Vec::new(),
        beat_pending: Vec::new(),
        metro_cool: 0,
        metro_used: 0,
        bells: Vec::new(),
        piano_col: -1,
        piano_notes: 0,
        frozen_made: 0,
        flames_used: 0,
        star_kills: 0,
        golden_kills: 0,
        drill_breaks: 0,
        drill_hinted: false,
        cold: 0,
        rng: 0x9e37_79b9 ^ (realm as u32 * 7919 + 1),
        combo: 0,
        combo_timer: 0,
        dirty_tiles: Vec::new(),
        dirty_paint: Vec::new(),
        dirty_explore: Vec::new(),
        dirty_pickups: Vec::new(),
        fx: Vec::new(),
        texts: Vec::new(),
    }
}

/// Constructor de mundos: escribe tiles y entidades sobre un RealmWorld.
pub struct Gen {
    pub w: RealmWorld,
    pub rng: Rng,
}

/// Enemigos por oleada como máximo en un Desafío de Combate
pub const BRAWL_SLOTS: usize = 5;

/// Una Estrella Prisma vuelve a aparecer al minuto de tomarla
pub const STAR_RESPAWN: i32 = 3600;

pub fn tc(c: i32) -> f32 {
    c as f32 * TS + TS * 0.5
}

impl Gen {
    pub fn new(realm: RealmId, cols: usize, rows: usize, seed: u32) -> Self {
        Self {
            w: empty_world(realm, cols, rows),
            rng: Rng::new(seed),
        }
    }

    pub fn cols(&self) -> i32 {
        self.w.cols as i32
    }

    pub fn rows(&self) -> i32 {
        self.w.rows as i32
    }

    fn id(&mut self) -> u32 {
        let id = self.w.next_id;
        self.w.next_id += 1;
        id
    }

    pub fn get(&self, c: i32, r: i32) -> u8 {
        if c < 0 || r < 0 || c >= self.cols() || r >= self.rows() {
            return tile::BEDROCK;
        }
        self.w.tiles[r as usize * self.w.cols + c as usize]
    }

    /// Escribe un tile protegiendo el marco de roca madre del mapa.
    pub fn set(&mut self, c: i32, r: i32, t: u8) {
        if c < 0 || r < 0 || c >= self.cols() || r >= self.rows() {
            return;
        }
        if c == 0 || c == self.cols() - 1 || r == self.rows() - 1 {
            return;
        }
        self.w.tiles[r as usize * self.w.cols + c as usize] = t;
    }

    pub fn rect(&mut self, c0: i32, r0: i32, w: i32, h: i32, t: u8) {
        for r in r0..(r0 + h) {
            for c in c0..(c0 + w) {
                self.set(c, r, t);
            }
        }
    }

    /// Rellena sólo donde hay aire (no pisa estructuras).
    pub fn rect_if_air(&mut self, c0: i32, r0: i32, w: i32, h: i32, t: u8) {
        for r in r0..(r0 + h) {
            for c in c0..(c0 + w) {
                if self.get(c, r) == tile::AIR {
                    self.set(c, r, t);
                }
            }
        }
    }

    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, t: u8) {
        let r0 = (cy - ry).floor() as i32;
        let r1 = (cy + ry).ceil() as i32;
        let c0 = (cx - rx).floor() as i32;
        let c1 = (cx + rx).ceil() as i32;
        for r in r0..=r1 {
            for c in c0..=c1 {
                let dx = (c as f32 - cx) / rx;
                let dy = (r as f32 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 && self.get(c, r) != tile::BEDROCK {
                    self.set(c, r, t);
                }
            }
        }
    }

    /// Cueva con suelo plano caminable.
    pub fn cave(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, floor: u8) {
        self.ellipse(cx, cy, rx, ry, tile::AIR);
        let fr = (cy + ry * 0.55).round() as i32;
        let half = (rx * 0.72) as i32;
        for c in (cx as i32 - half)..=(cx as i32 + half) {
            if self.get(c, fr) != tile::BEDROCK {
                self.set(c, fr, floor);
            }
            // Relleno bajo el suelo para no dejar huecos colgantes
            for r in (fr + 1)..(fr + 3) {
                if self.get(c, r) == tile::AIR {
                    self.set(c, r, floor);
                }
            }
        }
    }

    /// Túnel horizontal de 3 de alto entre dos columnas.
    pub fn tunnel_h(&mut self, c0: i32, c1: i32, floor_row: i32, floor: u8) {
        let (a, b) = if c0 <= c1 { (c0, c1) } else { (c1, c0) };
        for c in a..=b {
            for r in (floor_row - 3)..floor_row {
                if self.get(c, r) != tile::BEDROCK {
                    self.set(c, r, tile::AIR);
                }
            }
            if self.get(c, floor_row) == tile::AIR {
                self.set(c, floor_row, floor);
            }
        }
    }

    /// Pozo vertical de ancho w con enredadera en el centro para volver a subir.
    pub fn shaft(&mut self, c: i32, r0: i32, r1: i32, w: i32, vine: bool) {
        for r in r0..=r1 {
            for dc in 0..w {
                if self.get(c + dc, r) != tile::BEDROCK {
                    self.set(c + dc, r, tile::AIR);
                }
            }
            if vine {
                self.set(c + w / 2, r, tile::VINE);
            }
        }
    }

    pub fn enemy(&mut self, kind: EnemyKind, col: i32, foot_row: i32, dir: f32) {
        let (ew, eh, hp) = kind.stats();
        // Uno de cada seis enemigos es dorado: aguanta un golpe más y suelta +10 orbes
        let eligible = self.w.enemies.iter().filter(|e| e.kind.can_be_golden()).count();
        let golden = kind.can_be_golden() && eligible % 6 == 2;
        let hp = if golden { hp + 1 } else { hp };
        let cx = tc(col);
        let x = cx - ew * 0.5;
        let y = foot_row as f32 * TS - eh;
        let id = self.id();
        self.w.enemies.push(Enemy {
            id,
            kind,
            x,
            y,
            w: ew,
            h: eh,
            vx: 0.0,
            vy: 0.0,
            hp,
            max_hp: hp,
            alive: true,
            dir,
            home_x: x,
            home_y: y,
            tick: (col as u32 * 31) % 97,
            hurt_timer: 0,
            state: 0,
            timer: 0,
            on_ground: false,
            night_only: kind == EnemyKind::Shade,
            respawn_timer: 0,
            golden,
            arena: false,
        });
    }

    pub fn pickup(&mut self, kind: PickupKind, c: i32, r: i32, respawn: i32) {
        let id = self.id();
        self.w.pickups.push(Pickup {
            id,
            kind,
            x: tc(c),
            y: r as f32 * TS + TS * 0.5,
            taken: false,
            respawn,
            respawn_timer: 0,
            bob: (c * 7 + r * 13).rem_euclid(60),
        });
        if kind == PickupKind::Relic {
            self.w.relics_total += 1;
        }
    }

    /// Hilera de orbes (dc, dr por paso). Se saltan los que caen en sólido.
    pub fn orbs(&mut self, c0: i32, r0: i32, count: i32, dc: i32, dr: i32) {
        for i in 0..count {
            let c = c0 + i * dc;
            let r = r0 + i * dr;
            if !is_solid(self.get(c, r)) {
                self.pickup(PickupKind::Orb, c, r, 0);
            }
        }
    }

    /// Arco de orbes que sugiere un salto.
    pub fn orb_arc(&mut self, c0: i32, base_row: i32, count: i32, height: f32) {
        for i in 0..count {
            let t = if count > 1 {
                i as f32 / (count - 1) as f32
            } else {
                0.5
            };
            let lift = (t * std::f32::consts::PI).sin() * height;
            let r = base_row - lift.round() as i32;
            let c = c0 + i;
            if !is_solid(self.get(c, r)) {
                self.pickup(PickupKind::Orb, c, r, 0);
            }
        }
    }

    pub fn fragment(&mut self, c: i32, r: i32, hint: &'static str) {
        let id = self.id();
        self.w.fragments.push(Fragment {
            id,
            x: tc(c),
            y: r as f32 * TS + TS * 0.5,
            taken: false,
            hint,
        });
    }

    /// Santuario de 5 tiles de ancho con suelo firme y espacio libre encima.
    pub fn shrine(&mut self, c: i32, foot_row: i32, name: &'static str, floor: u8) {
        for cc in (c - 2)..=(c + 2) {
            let ft = self.get(cc, foot_row);
            if !is_solid(ft) || ft == tile::CRACKED || ft == tile::MUSHROOM {
                self.set(cc, foot_row, floor);
            }
            for r in (foot_row - 4)..foot_row {
                if !is_water(self.get(cc, r)) {
                    self.set(cc, r, tile::AIR);
                }
            }
        }
        let id = self.w.shrines.len();
        self.w.shrines.push(Shrine {
            id,
            x: tc(c),
            y: foot_row as f32 * TS,
            active: id == 0,
            name,
        });
    }

    pub fn chest(&mut self, c: i32, foot_row: i32, loot: ChestLoot, hidden: bool) {
        if !is_solid(self.get(c, foot_row)) {
            self.set(c, foot_row, tile::STONE);
        }
        if is_solid(self.get(c, foot_row - 1)) {
            self.set(c, foot_row - 1, tile::AIR);
        }
        let id = self.id();
        self.w.chests.push(Chest {
            id,
            x: tc(c),
            y: foot_row as f32 * TS,
            opened: false,
            loot,
            hidden,
        });
    }

    pub fn npc(
        &mut self,
        kind: NpcKind,
        name: &'static str,
        c: i32,
        foot_row: i32,
        lines: &[&'static str],
        shop: &[(ShopKind, i32)],
    ) {
        let id = self.id();
        self.w.npcs.push(Npc {
            id,
            kind,
            name,
            x: tc(c),
            y: foot_row as f32 * TS,
            lines: lines.to_vec(),
            line: 0,
            shop: shop
                .iter()
                .map(|&(kind, price)| ShopItem {
                    kind,
                    price,
                    sold: false,
                })
                .collect(),
        });
    }

    /// Misión del aldeano `npc` (índice): el objeto aparece en (c, r).
    #[allow(clippy::too_many_arguments)]
    pub fn quest(
        &mut self,
        npc: usize,
        item: &'static str,
        c: i32,
        r: i32,
        offer: &'static str,
        waiting: &'static str,
        thanks: &'static str,
    ) {
        self.pickup(PickupKind::QuestItem, c, r, 0);
        self.w.quest = Some(Quest {
            npc,
            item,
            offer,
            waiting,
            thanks,
            state: 0,
            found: false,
            reward_orbs: 30,
        });
    }

    pub fn trial(
        &mut self,
        name: &'static str,
        c: i32,
        foot_row: i32,
        rings: &[(i32, i32)],
        seconds: i32,
    ) {
        let id = self.id();
        self.w.trials.push(Trial {
            id,
            name,
            x: tc(c),
            y: foot_row as f32 * TS,
            rings: rings
                .iter()
                .map(|&(rc, rr)| (tc(rc), rr as f32 * TS + TS * 0.5))
                .collect(),
            time_limit: seconds * 60,
            timer: 0,
            mask: 0,
            state: TrialState::Idle,
            cooldown: 0,
        });
        // Cada desafío premia con una reliquia
        self.w.relics_total += 1;
    }

    /// Desafío de Combate: tótem en (c, foot_row) con oleadas de estos enemigos.
    /// El suelo de c-7..=c+7 debe ser firme y tener 5 filas libres encima.
    pub fn brawl(&mut self, name: &'static str, c: i32, foot_row: i32, kinds: &[EnemyKind]) {
        let id = self.id();
        self.w.brawls.push(Brawl {
            id,
            name,
            x: tc(c),
            y: foot_row as f32 * TS,
            c,
            foot_row,
            kinds: kinds.to_vec(),
            enemies: Vec::new(),
            running: false,
            wave: 0,
            timer: 0,
            pause: 0,
            cooldown: 0,
            wins: 0,
        });
    }

    pub fn secret(&mut self, c: i32, r: i32, w: i32, h: i32) {
        self.w.secrets.push(Secret {
            x: c as f32 * TS,
            y: r as f32 * TS,
            w: w as f32 * TS,
            h: h as f32 * TS,
            found: false,
        });
    }

    pub fn decor(&mut self, kind: DecorKind, c: i32, foot_row: i32) {
        self.w.decor.push(Decor {
            kind,
            x: tc(c),
            y: foot_row as f32 * TS,
        });
    }

    pub fn zone(&mut self, kind: ZoneKind, c: i32, r: i32, w: i32, h: i32, force: f32) {
        self.w.zones.push(Zone {
            x: c as f32 * TS,
            y: r as f32 * TS,
            w: w as f32 * TS,
            h: h as f32 * TS,
            kind,
            force,
        });
    }

    pub fn sunflower(&mut self, c: i32, foot_row: i32) {
        self.rect(c - 1, foot_row - 3, 3, 3, tile::AIR);
        let id = self.id();
        self.w.sunflowers.push(Sunflower {
            id,
            x: tc(c),
            y: foot_row as f32 * TS,
        });
    }

    pub fn beacon(&mut self, c: i32, foot_row: i32, color: u8) {
        let id = self.id();
        self.w.beacons.push(Beacon {
            id,
            x: tc(c),
            y: foot_row as f32 * TS,
            color,
            lit: false,
        });
    }

    pub fn guardian(
        &mut self,
        kind: GuardianKind,
        name: &'static str,
        c: i32,
        foot_row: i32,
        size: f32,
        hp: i32,
    ) {
        let x = tc(c) - size * 0.5;
        let y = foot_row as f32 * TS - size;
        self.w.guardian = Some(Guardian {
            kind,
            name,
            x,
            y,
            w: size,
            h: size,
            vx: 1.6,
            vy: 0.0,
            hp,
            max_hp: hp,
            active: false,
            defeated: false,
            phase: 1,
            state: 0,
            state_timer: 0,
            hurt_timer: 0,
            polarity: 1,
            needed_color: paint::BLUE,
            home_x: x,
            home_y: y,
            on_ground: false,
            stun: 0,
        });
    }

    pub fn rod(&mut self, c: i32, foot_row: i32, arena: bool) {
        if !is_solid(self.get(c, foot_row)) {
            self.set(c, foot_row, tile::MARBLE);
        }
        self.w.rods.push(Rod {
            x: tc(c),
            y: foot_row as f32 * TS,
            charged: false,
            arena,
            glow: 0,
        });
    }

    /// Lugar de pesca en (c, fila del piso); el corcho cae al primer líquido hacia `dir`.
    pub fn fishing_spot(&mut self, c: i32, foot_row: i32, dir: i32) {
        let bc = c + dir * 2;
        let mut r = foot_row;
        while r < self.rows() - 1 {
            let t = self.get(bc, r);
            if is_water(t) || is_hazard_sea(t) {
                break;
            }
            r += 1;
        }
        self.w.fishing_spots.push(FishingSpot {
            x: tc(c),
            y: foot_row as f32 * TS,
            bob_x: tc(bc),
            bob_y: r as f32 * TS + 4.0,
        });
    }

    /// Compuerta del tiempo: placas en el suelo (fila de los pies) y una
    /// columna de compuerta de `h` casillas desde `gate_r0`.
    pub fn time_gate(
        &mut self,
        plates: &[(i32, i32)],
        gate_c: i32,
        gate_r0: i32,
        h: i32,
        need_all: bool,
    ) {
        for &(c, r) in plates {
            self.set(c, r, tile::PLATE);
        }
        let mut gates = Vec::new();
        for r in gate_r0..gate_r0 + h {
            self.set(gate_c, r, tile::GATE);
            gates.push((gate_c, r));
        }
        self.w.time_gates.push(TimeGate {
            plates: plates.to_vec(),
            gates,
            need_all,
            open: false,
            hold: 0,
            echo_credit: false,
        });
    }

    /// Bloques del compás (R-6): rojos empiezan sólidos y los azules apagados.
    pub fn beat_blocks(&mut self, c: i32, r: i32, w: i32, h: i32, red: bool) {
        for rr in r..r + h {
            for cc in c..c + w {
                self.set(cc, rr, if red { tile::BEAT_RED } else { tile::BEAT_BLUE_OFF });
                let idx = rr as usize * self.w.cols + cc as usize;
                self.w.beat_cells.retain(|&(i, _)| i != idx);
                self.w.beat_cells.push((idx, red));
            }
        }
    }

    /// Campana (R-6): suena con una nota. Las de la arena aturden al Maestro.
    pub fn bell(&mut self, c: i32, r: i32, arena: bool) {
        self.set(c, r, tile::BELL);
        self.w.bells.push(Bell {
            c,
            r,
            lit: 0,
            arena,
            rung: false,
        });
    }

    /// Brasero (R-7): se enciende con el fuego (Y). Los de la arena derriten
    /// la armadura del Yeti. Reutiliza la lista de campanas.
    pub fn brazier(&mut self, c: i32, r: i32, arena: bool) {
        self.set(c, r, tile::BRAZIER);
        self.w.bells.push(Bell {
            c,
            r,
            lit: 0,
            arena,
            rung: false,
        });
    }

    pub fn portal_at_shrine(&mut self, idx: usize) {
        if let Some(s) = self.w.shrines.get(idx) {
            self.w.portal_x = s.x;
            self.w.portal_y = s.y;
        }
    }

    /// Primer tile sólido (o plataforma) en o debajo de `r`.
    pub fn floor_below(&self, c: i32, r: i32) -> i32 {
        let mut rr = r.max(0);
        while rr < self.rows() - 1 {
            let t = self.get(c, rr);
            if is_solid(t) || is_one_way(t, false) {
                return rr;
            }
            rr += 1;
        }
        self.rows() - 1
    }

    /// Primer tile sólido encima de `r` (techo).
    pub fn ceil_above(&self, c: i32, r: i32) -> i32 {
        let mut rr = r;
        while rr > 0 {
            if is_solid(self.get(c, rr)) {
                return rr;
            }
            rr -= 1;
        }
        0
    }

    /// Murciélago colgado del techo de la cueva sobre (c, r).
    pub fn bat(&mut self, c: i32, r: i32) {
        let ceil = self.ceil_above(c, r);
        let (_, eh, _) = EnemyKind::Bat.stats();
        let foot = ((ceil + 1) as f32 * TS + eh) / TS;
        self.enemy(EnemyKind::Bat, c, foot.ceil() as i32, 1.0);
    }

    /// Enemigo caminante apoyado en el suelo bajo (c, r).
    pub fn walker(&mut self, kind: EnemyKind, c: i32, r: i32, dir: f32) {
        let fr = self.floor_below(c, r);
        self.enemy(kind, c, fr, dir);
    }

    /// Recalcula la fila de superficie (primer sólido desde arriba) por columna.
    pub fn compute_surface(&mut self) {
        for c in 0..self.cols() {
            let mut sr = self.rows();
            for r in 0..self.rows() {
                let t = self.get(c, r);
                if is_solid(t) && t != tile::CLOUD {
                    sr = r;
                    break;
                }
            }
            self.w.surface_row[c as usize] = sr as i16;
        }
    }

    pub fn finish(mut self, start_shrine: usize) -> RealmWorld {
        // Enemigos reservados para las oleadas de cada Desafío de Combate
        for bi in 0..self.w.brawls.len() {
            let kind = self.w.brawls[bi].kinds[0];
            let (ew, eh, hp) = kind.stats();
            let (x, y) = (self.w.brawls[bi].x, self.w.brawls[bi].y - eh);
            for _ in 0..BRAWL_SLOTS {
                let id = self.id();
                let idx = self.w.enemies.len();
                self.w.enemies.push(Enemy {
                    id,
                    kind,
                    x,
                    y,
                    w: ew,
                    h: eh,
                    vx: 0.0,
                    vy: 0.0,
                    hp,
                    max_hp: hp,
                    alive: false,
                    dir: 1.0,
                    home_x: x,
                    home_y: y,
                    tick: 0,
                    hurt_timer: 0,
                    state: 0,
                    timer: 0,
                    on_ground: false,
                    night_only: false,
                    respawn_timer: 0,
                    golden: false,
                    arena: true,
                });
                self.w.brawls[bi].enemies.push(idx);
            }
        }
        // Dos Estrellas Prisma por reino, flotando sobre santuarios intermedios
        for si in [2usize, 4] {
            if let Some(s) = self.w.shrines.get(si) {
                // Justo sobre el punto de reaparición: se alcanza con un salto recto
                let c = (s.x / TS).floor() as i32 + 1;
                let r = (s.y / TS).round() as i32 - 3;
                self.pickup(PickupKind::SuperStar, c, r, STAR_RESPAWN);
            }
        }
        let s = &self.w.shrines[start_shrine];
        self.w.player.x = s.x - self.w.player.w * 0.5 + 26.0;
        self.w.player.y = s.y - self.w.player.h;
        self.w.player.last_safe_x = self.w.player.x;
        self.w.player.last_safe_y = self.w.player.y;
        self.w.respawn_shrine = start_shrine;
        self.w
    }
}

pub fn build_realm_world(level_index: usize) -> RealmWorld {
    let mut w = match level_index % 8 {
        0 => roots::build(),
        1 => ink::build(),
        2 => magnet::build(),
        3 => storm::build(),
        4 => clock::build(),
        5 => music::build(),
        6 => ice::build(),
        _ => volcano::build(),
    };
    w.level_index = level_index % 8;
    w.music = crate::sim::music_for(&w);
    w.music_candidate = w.music;
    w.pristine_tiles = w.tiles.clone();
    w.pristine_paint = w.paint.clone();
    w
}
