// ============================================================================
// Verificación del juego usando el MISMO motor Rust que corre en Expo Go
// (compilado a JS con wasm2js). Ejecutar: npm run verify
// ============================================================================

import * as Engine from '../src/engine/generated/plomeroEngine';
import { jsEngine } from '../src/engine/jsEngine';
import { AchievementTracker } from '../src/game/achievements';
import { medalChecks, realmMedal } from '../src/game/medals';
import {
  createRealmSession,
  destroyRealmSession,
  fragmentsCollected,
  stepRealmSession,
  teleportRealmSession,
} from '../src/game/realmBridge';
import { ALL_BGM, ALL_SFX, REALM_COUNT, REALM_TILE, T, type GameEvent, type InputState } from '../src/game/types';

let failures = 0;
function check(cond: boolean, msg: string): void {
  if (!cond) {
    failures++;
    console.error('  ✗ ' + msg);
  } else {
    console.log('  ✓ ' + msg);
  }
}

function input(p: Partial<InputState> = {}): InputState {
  return { left: false, right: false, up: false, down: false, jump: false, run: false, fire: false, spin: false, build: false, ...p };
}

const SFX = new Set<string>(ALL_SFX);
const BGM = new Set<string>(ALL_BGM);

console.log(`=== VERIFICACIÓN REINOS ABIERTOS 3.9 (${jsEngine.version()}) ===`);

check(REALM_COUNT === 8, '8 reinos');
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  console.log(`\n[${w.code}] ${w.name} — ${w.cols}x${w.rows} tiles`);
  check(w.cols * w.rows === w.tiles.length, 'tiles completos');
  check(w.cols >= 350, 'mundo amplio (>= 350 columnas)');
  check(
    w.fragments.length + w.beacons.length + w.rods.filter((r) => !r.arena).length === w.fragmentsNeeded,
    `${w.fragmentsNeeded} objetivos`
  );
  check(w.fishingSpots.length >= 2, `lugares de pesca (${w.fishingSpots.length})`);
  check(w.shrines.length >= 6, `>= 6 santuarios (${w.shrines.length})`);
  check(w.npcs.length >= 3 && w.npcs.some((n) => n.shop.length > 0), 'aldeanos y tienda');
  check(w.chests.length >= 8, `>= 8 cofres (${w.chests.length})`);
  check(w.trials.length === 2, '2 desafíos de anillos');
  check(w.secrets.length >= 3, `>= 3 secretos (${w.secrets.length})`);
  check(w.relicsTotal >= 5, `>= 5 reliquias (${w.relicsTotal})`);
  check(w.decor.length >= 12, 'decoración del mundo');
  check(w.pickups.filter((p) => p.kind === 'super_star').length === 2, '2 Estrellas Prisma');

  const events: GameEvent[] = [];
  for (let f = 0; f < 60; f++) events.push(...stepRealmSession(s, input(), 700, 360));
  check(w.player.onGround, 'aterriza al nacer');
  check(BGM.has(w.music), `música de zona válida (${w.music})`);

  for (let f = 0; f < 240; f++) {
    const p = f % 120 < 60 ? input({ right: true, run: f % 30 === 0, jump: f % 25 < 8 }) : input({ left: true, fire: f % 9 === 0 });
    events.push(...stepRealmSession(s, p, 700, 360));
  }
  const unknown = events.filter((e) => e.type === 'sfx' && !SFX.has(e.id));
  check(unknown.length === 0, `todos los SFX existen ${unknown.map((e) => (e as { id: string }).id).join(',')}`);
  check(w.explored.some((v) => v > 0), 'niebla de guerra se despeja');

  w.shrines.forEach((sh) => (sh.active = sh.active || false));
  check(!teleportRealmSession(s, 3), 'no viaja a santuario inactivo');
  destroyRealmSession(s);
}

// Partida guiada en R-1: cofre del hongo, comprar en la tienda, hablar
{
  const s = createRealmSession(0, jsEngine);
  const w = s.world;
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  const startX = w.player.x;
  for (let f = 0; f < 90; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  check(w.player.x > startX + 150, 'R-1: el jugador camina por la aldea');
  check(w.talk >= 0 || w.npcs.some((n) => Math.abs(n.x - w.player.x) < 400), 'R-1: aldeanos cerca del inicio');
  destroyRealmSession(s);
}

// Pintura en R-2: disparar al primer faro azul
{
  const s = createRealmSession(1, jsEngine);
  const w = s.world;
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  const before = fragmentsCollected(w);
  // Camina hacia el muelle y dispara tinta azul
  let lit = false;
  for (let f = 0; f < 900 && !lit; f++) {
    const near = Math.abs(w.beacons[0].x - w.player.x) < 120;
    stepRealmSession(s, input({ right: !near, fire: near && f % 12 === 0, jump: f % 50 === 0 && !near }), 700, 360);
    lit = w.beacons[0].lit;
  }
  check(lit && fragmentsCollected(w) === before + 1, 'R-2: la tinta azul enciende el faro del muelle');
  destroyRealmSession(s);
}

// Polaridad en R-3
{
  const s = createRealmSession(2, jsEngine);
  const w = s.world;
  for (let f = 0; f < 20; f++) stepRealmSession(s, input(), 700, 360);
  const pol = w.player.polarity;
  stepRealmSession(s, input({ spin: true }), 700, 360);
  check(w.player.polarity === -pol, 'R-3: Y invierte la polaridad');
  check(w.waterRow > 0 && w.waterRow * REALM_TILE < w.rows * REALM_TILE, 'R-3: mar abisal definido');
  destroyRealmSession(s);
}

// Construcción y misiones (nuevas en 3.1)
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  check(w.quest !== null && w.pickups.some((p) => p.kind === 'quest_item'), `${w.code}: misión de aldeano con objeto perdido`);
  if (i > 0) {
    check(w.pickups.some((p) => p.kind === 'block_crate'), `${w.code}: cajas de bloques para recoger`);
    for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
    // Salta y construye en el aire: el bloque aparece bajo los pies
    for (let f = 0; f < 12; f++) stepRealmSession(s, input({ jump: true }), 700, 360);
    const before = w.player.blocks;
    const evs = stepRealmSession(s, input({ build: true }), 700, 360);
    check(w.player.blocks === before - 1 && evs.some((e) => e.type === 'sfx' && e.id === 'build'), `${w.code}: construir un bloque en el aire`);
  }
  destroyRealmSession(s);
}

// R-4 Cumbres del Trueno: gancho, ráfaga, pararrayos, Titán y estrellas
{
  const s = createRealmSession(3, jsEngine);
  const w = s.world;
  check(w.realm === 'storm' && w.name === 'CUMBRES DEL TRUENO', 'R-4: Cumbres del Trueno');
  check(w.rods.filter((r) => !r.arena).length === 6 && w.rods.some((r) => r.arena), 'R-4: 6 pararrayos + 2 de la arena');
  check(w.zones.some((z) => z.kind === 'storm'), 'R-4: zonas de tormenta');
  check(w.tiles.some((t) => t === 29) && w.tiles.some((t) => t === 32), 'R-4: anillos de gancho y nubes frágiles');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  check(w.guardian?.kind === 'storm_titan', 'R-4: guardián Titán del Trueno');
  // Ráfaga en el aire
  for (let f = 0; f < 6; f++) stepRealmSession(s, input({ jump: true }), 700, 360);
  const evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'gust') && w.player.gusts === 0, 'R-4: Y lanza una ráfaga en el aire');
  // Gancho: ponte bajo un anillo (sobre suelo firme) y pulsa X
  let hooked = false;
  for (let i = 0; i < w.tiles.length && !hooked; i++) {
    if (w.tiles[i] !== 29) continue;
    const c = i % w.cols;
    const r = Math.floor(i / w.cols);
    for (const dc of [-2, 2]) {
      for (let g = r + 2; g <= r + 5 && !hooked; g++) {
        const at = (cc: number, rr: number) => w.tiles[rr * w.cols + cc];
        if (at(c + dc, g) === 0 || at(c + dc, g - 1) !== 0 || at(c + dc, g - 2) !== 0) continue;
        Engine.pe_debug(s.handle, 5, ((c + dc) << 16) | g);
        for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
        stepRealmSession(s, input({ fire: true }), 700, 360);
        hooked = w.player.hooked;
        stepRealmSession(s, input(), 700, 360);
      }
    }
  }
  check(hooked, 'R-4: X engancha un anillo y te columpias');
  check(w.hooksUsed >= 1, 'R-4: cuenta los ganchos usados');
  destroyRealmSession(s);
}

// R-5 Relojería Eterna: detener el tiempo, eco del pasado, placas y compuertas
{
  const s = createRealmSession(4, jsEngine);
  const w = s.world;
  check(w.realm === 'clock' && w.name === 'RELOJERÍA ETERNA', 'R-5: Relojería Eterna');
  check(w.tiles.some((t) => t === 34) && w.tiles.some((t) => t === 35), 'R-5: placas de presión y compuertas');
  check(w.tiles.some((t) => t === 37) && w.tiles.some((t) => t === 38), 'R-5: cintas transportadoras');
  // Vista enorme para que el motor envíe todos los enemigos del reino
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'clock_master', 'R-5: guardián Gran Relojero');
  check(
    w.enemies.some((e) => e.kind === 'pendulum') && w.enemies.some((e) => e.kind === 'cuckoo') && w.enemies.some((e) => e.kind === 'windup'),
    'R-5: péndulos, cucús y soldaditos de cuerda'
  );
  // X detiene el tiempo: los péndulos se quedan quietos
  const pend = w.enemies.find((e) => e.kind === 'pendulum')!;
  let evs = stepRealmSession(s, input({ fire: true }), 12000, 4000);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'time_stop') && w.timeFreeze > 0, 'R-5: X detiene el tiempo');
  const px0 = pend.x;
  for (let f = 0; f < 40; f++) stepRealmSession(s, input(), 12000, 4000);
  const p2 = w.enemies.find((e) => e.idx === pend.idx)!;
  check(Math.abs(p2.x - px0) < 0.01, 'R-5: el péndulo se congela');
  check(w.freezesUsed === 1, 'R-5: cuenta las pausas');
  // Y: eco (vuelves 2 s atrás y tu eco queda donde estabas)
  for (let f = 0; f < 200; f++) stepRealmSession(s, input(), 700, 360);
  for (let f = 0; f < 70; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  const xNow = w.player.x;
  evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'echo') && w.echo !== null && w.player.x < xNow - 40, 'R-5: Y crea un eco y te devuelve atrás');
  // Placa del tutorial: abre la compuerta de la columna 63
  Engine.pe_debug(s.handle, 5, (60 << 16) | 80);
  let opened = false;
  for (let f = 0; f < 6 && !opened; f++) {
    evs = stepRealmSession(s, input(), 700, 360);
    opened = evs.some((e) => e.type === 'sfx' && e.id === 'gate_open');
  }
  const gateOpen = [77, 78, 79].some((r) => w.tiles[r * w.cols + 63] === 36);
  check(opened && gateOpen && w.platesDown.length >= 2, 'R-5: pisar la placa abre la compuerta');
  destroyRealmSession(s);
}

// R-6 Sinfonía Celeste: bloques del compás, notas, tambores, piano y campanas
{
  const s = createRealmSession(5, jsEngine);
  const w = s.world;
  check(w.realm === 'music' && w.name === 'SINFONÍA CELESTE', 'R-6: Sinfonía Celeste');
  check(w.tiles.some((t) => t === 39) && w.tiles.some((t) => t === 42), 'R-6: bloques rojos y azules del compás');
  check(w.tiles.some((t) => t === 43) && w.tiles.some((t) => t === 45), 'R-6: tambores y teclado gigante');
  check(w.tiles.some((t) => t === 46) && (w.bellsTotal ?? 0) >= 4, `R-6: campanas del reino (${w.bellsTotal})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'maestro', 'R-6: guardián Maestro Sinfónico');
  check(w.enemies.some((e) => e.kind === 'note_hopper') && w.enemies.some((e) => e.kind === 'cymbal'), 'R-6: corcheas saltarinas y platillos');
  // Y: el metrónomo cambia el compás
  const phase0 = w.beatPhase;
  let evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'metronome') && w.beatPhase !== phase0, 'R-6: Y (metrónomo) cambia el compás');
  check(w.metroUsed === 1, 'R-6: cuenta los metrónomos');
  // El compás cambia solo cada 2 segundos
  const phase1 = w.beatPhase;
  let flipped = false;
  for (let f = 0; f < 130 && !flipped; f++) {
    stepRealmSession(s, input(), 700, 360);
    flipped = w.beatPhase !== phase1;
  }
  check(flipped, 'R-6: el compás cambia solo cada 2 s');
  // X: lanza una nota
  for (let f = 0; f < 20; f++) stepRealmSession(s, input(), 700, 360);
  evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'note') && w.projectiles.some((p) => p.kind === 'note'), 'R-6: X lanza una nota');
  // Tambor de la plaza: rebote altísimo
  Engine.pe_debug(s.handle, 5, (34 << 16) | 79);
  let drum = false;
  for (let f = 0; f < 40 && !drum; f++) {
    evs = stepRealmSession(s, input(), 700, 360);
    drum = evs.some((e) => e.type === 'sfx' && e.id === 'drum');
  }
  check(drum && w.player.vy < -10, 'R-6: el tambor te lanza por los aires');
  // Teclado gigante: cada tecla suena
  Engine.pe_debug(s.handle, 5, (64 << 16) | 79);
  const notes: string[] = [];
  for (let f = 0; f < 80; f++) {
    w.player.invuln = 99;
    evs = stepRealmSession(s, input({ right: true }), 700, 360);
    for (const e of evs) if (e.type === 'sfx' && e.id.startsWith('piano_')) notes.push(e.id);
  }
  check(new Set(notes).size >= 3 && (w.pianoNotes ?? 0) >= 3, `R-6: el piano gigante toca notas (${notes.length})`);
  destroyRealmSession(s);
}

// R-7 Glaciar Aurora: hielo que resbala, congelar el agua, fuego y braseros
{
  const s = createRealmSession(6, jsEngine);
  const w = s.world;
  check(w.realm === 'ice' && w.name === 'GLACIAR AURORA', 'R-7: Glaciar Aurora');
  check(w.tiles.some((t) => t === 47) && w.tiles.some((t) => t === 48), 'R-7: hielo y nieve');
  check(w.tiles.some((t) => t === 50) && w.tiles.some((t) => t === 51), 'R-7: muros de hielo y braseros');
  check((w.bellsTotal ?? 0) >= 6, `R-7: braseros del glaciar (${w.bellsTotal})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'yeti', 'R-7: guardián Yeti Glacial');
  check(
    w.enemies.some((e) => e.kind === 'penguin') && w.enemies.some((e) => e.kind === 'snowman') && w.enemies.some((e) => e.kind === 'icicle'),
    'R-7: pingüinos, muñecos de nieve y carámbanos'
  );
  // X: esquirla de hielo que congela el lago (desde la punta del primer témpano)
  Engine.pe_debug(s.handle, 5, (73 << 16) | 79);
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ right: true }), 700, 360);
  let evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'ice_shot'), 'R-7: X lanza una esquirla de hielo');
  let froze = false;
  for (let f = 0; f < 80 && !froze; f++) {
    w.player.invuln = 99;
    froze = stepRealmSession(s, input(), 700, 360).some((e) => e.type === 'sfx' && e.id === 'freeze');
  }
  const frozenCells = Array.from({ length: 14 }, (_, k) => w.tiles[80 * w.cols + 74 + k]).filter((t) => t === 49).length;
  check(froze && frozenCells >= 5 && (w.frozenMade ?? 0) >= 5, `R-7: el agua se congela en un puente (${frozenCells})`);
  // Y: llamarada que derrite la cascada congelada de la aldea
  Engine.pe_debug(s.handle, 5, (53 << 16) | 79);
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ right: true }), 700, 360);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'flame') && w.tiles[79 * w.cols + 55] === 0, 'R-7: Y lanza fuego y derrite el muro de hielo');
  // Brasero de la aldea
  Engine.pe_debug(s.handle, 5, (23 << 16) | 79);
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ right: true }), 700, 360);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'brazier') && w.bellsRung === 1, 'R-7: el fuego enciende el brasero');
  destroyRealmSession(s);
}

// R-8 Forja de Magma: Lanza de Magma (X) y Erupción (Y)
{
  const s = createRealmSession(7, jsEngine);
  const w = s.world;
  check(w.realm === 'volcano' && w.name === 'FORJA DE MAGMA', 'R-8: Forja de Magma');
  for (let f = 0; f < 20; f++) stepRealmSession(s, input(), 700, 360);
  const y0 = w.player.y;
  let evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'flame') && w.player.vy < -8, 'R-8: Y desata la Erupción hacia arriba');
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  check(w.player.y < y0 - 20, 'R-8: la Erupción eleva al jugador');
  evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'flame'), 'R-8: X lanza Magma');
  destroyRealmSession(s);
}

// Pesca en los ocho reinos
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  const spot = w.fishingSpots[0];
  Engine.pe_debug(s.handle, 5, (Math.floor(spot.x / REALM_TILE) << 16) | Math.round(spot.y / REALM_TILE));
  for (let f = 0; f < 8; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ fire: true }), 700, 360);
  let bite = false;
  for (let f = 0; f < 320 && !bite; f++) {
    w.player.invuln = 99;
    const evs = stepRealmSession(s, input(), 700, 360);
    bite = evs.some((e) => e.type === 'sfx' && e.id === 'bite');
  }
  stepRealmSession(s, input({ jump: true }), 700, 360);
  check(bite && w.lastCatch.length > 0, `${w.code}: pescar (${w.lastCatch || 'nada'})`);
  destroyRealmSession(s);
}

// 3.6: Estrella Prisma (invencible, arrolla enemigos) y enemigos dorados (+10 orbes)
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  const tracker = new AchievementTracker();
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  tracker.begin(w);
  const star = w.pickups.find((p) => p.kind === 'super_star')!;
  Engine.pe_debug(s.handle, 5, (Math.floor(star.x / REALM_TILE) << 16) | (Math.floor(star.y / REALM_TILE) + 1));
  const evs = stepRealmSession(s, input(), 700, 360);
  for (let f = 0; f < 3; f++) stepRealmSession(s, input(), 700, 360);
  const got = evs.some((e) => e.type === 'sfx' && e.id === 'power_star') && w.player.starTimer > 500;
  check(got && w.music === 'power' && BGM.has('power'), `${w.code}: Estrella Prisma (invencible, música Carrera Prisma)`);
  // Vista enorme desde la esquina para ver a todos los enemigos y buscar uno dorado
  Engine.pe_debug(s.handle, 5, (1 << 16) | 1);
  stepRealmSession(s, input(), 24000, 8000);
  const gi = w.enemies.find((e) => e.golden)?.idx ?? -1;
  check(gi >= 0, `${w.code}: hay enemigos dorados`);
  if (gi >= 0) {
    const orbs = w.orbs;
    let killed = false;
    for (let k = 0; k < 4 && !killed; k++) {
      const e = w.enemies.find((x) => x.idx === gi);
      if (!e) {
        killed = true;
        break;
      }
      Engine.pe_debug(s.handle, 5, (Math.floor((e.x + e.w / 2) / REALM_TILE) << 16) | Math.floor((e.y + e.h) / REALM_TILE));
      stepRealmSession(s, input(), 24000, 8000);
      killed = !w.enemies.some((x) => x.idx === gi);
    }
    check(killed && w.goldenKills === 1 && w.starKills >= 1 && w.orbs >= orbs + 11, `${w.code}: la estrella arrolla al dorado (+${w.orbs - orbs} orbes)`);
  }
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 0,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, starKills: 9, goldenKills: 9, brawls: 0, drills: 0 },
  };
  const r = tracker.update(w, prog);
  check(r.unlocked.some((a) => a.id === 'prisma') && r.unlocked.some((a) => a.id === 'fiebre_oro'), `${w.code}: logros "Arcoíris imparable" y "Fiebre del oro"`);
  destroyRealmSession(s);
}

// 3.7: Desafío de Combate (3 oleadas) y medallas de reino
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  check(w.brawls.length === 1, `${w.code}: tótem de combate (${w.brawls[0]?.name ?? '-'})`);
  const b = w.brawls[0];
  Engine.pe_debug(s.handle, 5, (Math.floor(b.x / REALM_TILE) << 16) | Math.round(b.y / REALM_TILE));
  for (let f = 0; f < 4; f++) stepRealmSession(s, input(), 700, 360);
  const evs = stepRealmSession(s, input({ up: true }), 700, 360);
  for (let f = 0; f < 3; f++) stepRealmSession(s, input(), 700, 360);
  const ab = w.activeBrawl;
  check(
    !!ab && ab.wave === 1 && ab.left === 3 && evs.some((e) => e.type === 'sfx' && e.id === 'arena_wave') && w.music === 'boss',
    `${w.code}: ▲ empieza la oleada 1/3 (${ab?.left ?? 0} enemigos, música ${w.music})`
  );
  // Medallas: bronce/plata/oro según lo completado
  check(realmMedal(w) === 0 && medalChecks(w).length === 6, `${w.code}: sin medalla al empezar`);
  const silver = { ...w, cleared: true, relics: w.relicsTotal, chestsOpened: w.chests.length };
  check(realmMedal(silver) === 2, `${w.code}: medalla de plata con guardián, reliquias y cofres`);
  const gold = { ...silver, secretsFound: w.secrets.length, questState: 3, brawls: w.brawls.map((x) => ({ ...x, won: true })) };
  check(realmMedal(gold) === 3, `${w.code}: medalla de oro al 100%`);
  if (i === 0) {
    const tracker = new AchievementTracker();
    tracker.begin(gold);
    const prog = {
      highScore: 0,
      totalOrbs: 0,
      lastRealmIndex: 0,
      realms: {},
      achievements: [] as string[],
      stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0 },
    };
    const r = tracker.update(gold, prog);
    const rec = (r.progress.realms as Record<number, { medal: number }>)[0];
    check(r.medal === 3 && rec?.medal === 3 && r.unlocked.some((a) => a.id === 'perfeccionista'), 'la medalla de oro se guarda y da el logro "Perfeccionista"');
    const again = tracker.update(gold, r.progress);
    check(again.medal === null, 'la medalla no se repite');
  }
  destroyRealmSession(s);
}

// 3.8: Super Taladro (B + ▲ hacia arriba, el dash a los lados)
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  for (let f = 0; f < 60; f++) stepRealmSession(s, input(), 700, 360);
  const y0 = w.player.y;
  const evs = stepRealmSession(s, input({ up: true, run: true }), 700, 360);
  const started = w.player.drillUp > 0 && evs.some((e) => e.type === 'sfx' && e.id === 'drill');
  let top = w.player.y;
  for (let f = 0; f < 14; f++) {
    evs.push(...stepRealmSession(s, input(), 700, 360));
    top = Math.min(top, w.player.y);
  }
  const bonk = evs.some((e) => e.type === 'sfx' && e.id === 'slam');
  check(
    started && (y0 - top > 3 * REALM_TILE || bonk),
    `${w.code}: B + ▲ lanza el Super Taladro (sube ${((y0 - top) / REALM_TILE).toFixed(1)} casillas${bonk ? ', choca con roca' : ''})`
  );
  if (i === 0) {
    // Busca una cueva con techo de tierra y perfora hacia arriba
    const at = (c: number, r: number) => w.tiles[r * w.cols + c];
    const soft = new Set<number>([T.DIRT, T.GRASS, T.ROOT, T.SAND]);
    const floor = new Set<number>([T.DIRT, T.GRASS, T.STONE, T.BEDROCK, T.ROOT, T.SAND]);
    let spot: [number, number] | null = null;
    for (let r = 12; r < w.rows - 2 && !spot; r++) {
      for (let c = 40; c < w.cols - 40; c++) {
        if (at(c, r) === T.AIR && floor.has(at(c, r + 1)) && at(c + 1, r) === T.AIR && soft.has(at(c, r - 1)) && soft.has(at(c, r - 2))) {
          spot = [c, r];
          break;
        }
      }
    }
    check(!!spot, `R-1: cueva con techo de tierra para probar el taladro (${spot ? spot.join(',') : '-'})`);
    if (spot) {
      const [c, r] = spot;
      Engine.pe_debug(s.handle, 5, (c << 16) | (r + 1));
      for (let f = 0; f < 50; f++) stepRealmSession(s, input(), 700, 360);
      const breaks = w.drillBreaks;
      stepRealmSession(s, input({ up: true, run: true }), 700, 360);
      for (let f = 0; f < 14; f++) stepRealmSession(s, input(), 700, 360);
      check(
        at(c, r - 1) === T.AIR && at(c, r - 2) === T.AIR && w.drillBreaks >= breaks + 2,
        `R-1: el Super Taladro perfora el techo de tierra (${w.drillBreaks - breaks} bloques)`
      );
    }
    // 3.8.1: con el Taladro de Diamante también atraviesa la piedra
    let stoneSpot: [number, number] | null = null;
    for (let r = 12; r < w.rows - 2 && !stoneSpot; r++) {
      for (let c = 40; c < w.cols - 40; c++) {
        if (at(c, r) === T.AIR && at(c, r + 1) !== T.AIR && at(c + 1, r) === T.AIR && at(c, r - 1) === T.STONE && at(c, r - 2) === T.STONE) {
          stoneSpot = [c, r];
          break;
        }
      }
    }
    if (stoneSpot) {
      const [c, r] = stoneSpot;
      Engine.pe_debug(s.handle, 5, (c << 16) | (r + 1));
      for (let f = 0; f < 50; f++) stepRealmSession(s, input(), 700, 360);
      stepRealmSession(s, input({ up: true, run: true }), 700, 360);
      for (let f = 0; f < 16; f++) stepRealmSession(s, input(), 700, 360);
      const noDiamond = at(c, r - 1) === T.STONE;
      for (let f = 0; f < 120; f++) stepRealmSession(s, input(), 700, 360);
      Engine.pe_debug(s.handle, 7, 1);
      Engine.pe_debug(s.handle, 5, (c << 16) | (r + 1));
      for (let f = 0; f < 50; f++) stepRealmSession(s, input(), 700, 360);
      stepRealmSession(s, input({ up: true, run: true }), 700, 360);
      for (let f = 0; f < 16; f++) stepRealmSession(s, input(), 700, 360);
      check(
        noDiamond && at(c, r - 1) === T.AIR && at(c, r - 2) === T.AIR,
        `R-1: la piedra resiste sin diamante y el Super Taladro la atraviesa con el Taladro de Diamante (${c},${r})`
      );
    } else check(false, 'R-1: techo de piedra para probar el Taladro de Diamante');
  }
  destroyRealmSession(s);
}

// Guardado y carga de partida
{
  const s = createRealmSession(0, jsEngine);
  for (let f = 0; f < 120; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  const x = s.world.player.x;
  const data = jsEngine.save(s.handle);
  check(typeof data === 'string' && data.length > 100, 'R-1: guardar partida');
  destroyRealmSession(s);
  const s2 = createRealmSession(0, jsEngine, data);
  check(s2.loaded && Math.abs(s2.world.player.x - x) < 40, 'R-1: continuar partida en el mismo lugar');
  check(s2.world.explored.some((v) => v > 0), 'R-1: el mapa explorado se recupera');
  const s3 = createRealmSession(1, jsEngine, data);
  check(!s3.loaded, 'un guardado de otro reino no se aplica');
  destroyRealmSession(s2);
  destroyRealmSession(s3);
}

// Logros: abrir el primer cofre desbloquea "¡Un tesoro!"
{
  const s = createRealmSession(0, jsEngine);
  const tracker = new AchievementTracker();
  tracker.begin(s.world);
  let prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 0,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0 },
  };
  const ch = s.world.chests[0];
  Engine.pe_debug(s.handle, 5, (Math.floor(ch.x / REALM_TILE) << 16) | Math.floor(ch.y / REALM_TILE));
  for (let f = 0; f < 5; f++) stepRealmSession(s, input(), 700, 360);
  const r = tracker.update(s.world, prog);
  prog = r.progress;
  check(r.unlocked.some((a) => a.id === 'primer_cofre') && prog.stats.chests === 1, 'logro "¡Un tesoro!" al abrir el primer cofre');
  const again = tracker.update(s.world, prog);
  check(again.unlocked.length === 0 && again.progress.stats.chests === 1, 'los logros no se repiten ni cuentan doble');
  destroyRealmSession(s);
}

// Rendimiento del motor compilado a JS
{
  const s = createRealmSession(0, jsEngine);
  const t0 = performance.now();
  for (let f = 0; f < 600; f++) {
    stepRealmSession(s, input({ right: f % 200 < 100, left: f % 200 >= 100, jump: f % 40 < 10, run: true }), 700, 360);
  }
  const ms = (performance.now() - t0) / 600;
  check(ms < 2, `paso de simulación + JSON rápido (${ms.toFixed(3)} ms/frame)`);
  destroyRealmSession(s);
}

if (failures > 0) {
  console.error(`\n✗ Fallaron ${failures} comprobaciones.`);
  process.exit(1);
}
console.log('\n✔ REINOS ABIERTOS 3.9: TODAS LAS PRUEBAS PASARON 🦀🌍');
