// ============================================================================
// plomero-engine: motor Rust de REINOS ABIERTOS 3.0
// - Nativo (iOS dev build): staticlib + C-ABI (plomero_*), módulo Expo PlomeroRust.
// - Expo Go: el mismo código compilado a wasm32 y luego a JavaScript (wasm2js),
//   expuesto con la API pe_* (handles u32, buffer de salida reutilizable).
// ============================================================================

pub mod gen;
pub mod json;
pub mod save;
pub mod sim;
pub mod types;

#[cfg(test)]
mod tests;

use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::ffi::CString;
#[cfg(not(target_arch = "wasm32"))]
use std::os::raw::c_char;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

pub use gen::build_realm_world;
use types::{RealmInput, RealmWorld};

static NEXT_HANDLE: AtomicU32 = AtomicU32::new(1);
static WORLDS: OnceLock<Mutex<HashMap<u32, RealmWorld>>> = OnceLock::new();

fn worlds() -> &'static Mutex<HashMap<u32, RealmWorld>> {
    WORLDS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub const VERSION: &str = "plomero-reinos-rust 3.9.0";
#[cfg(not(target_arch = "wasm32"))]
static VERSION_CSTR: &[u8] = b"plomero-reinos-rust 3.9.0\0";

fn create(level_index: u32) -> u32 {
    let id = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
    let world = build_realm_world(level_index as usize);
    if let Ok(mut map) = worlds().lock() {
        map.insert(id, world);
    }
    id
}

fn destroy(handle: u32) {
    if let Ok(mut map) = worlds().lock() {
        map.remove(&handle);
    }
}

fn snapshot(handle: u32) -> String {
    match worlds().lock() {
        Ok(map) => match map.get(&handle) {
            Some(w) => w.to_snapshot_json(),
            None => "{\"error\":\"invalid_handle\"}".to_string(),
        },
        Err(_) => "{\"error\":\"lock_poisoned\"}".to_string(),
    }
}

fn step(handle: u32, input_bits: u32, view_w: f32, view_h: f32) -> String {
    let input = RealmInput::from_bits(input_bits);
    match worlds().lock() {
        Ok(mut map) => match map.get_mut(&handle) {
            Some(w) => {
                let events = w.step(input, view_w, view_h);
                w.to_step_json(&events, view_w, view_h)
            }
            None => "{\"error\":\"invalid_handle\"}".to_string(),
        },
        Err(_) => "{\"error\":\"lock_poisoned\"}".to_string(),
    }
}

fn teleport(handle: u32, shrine_index: u32) -> bool {
    if let Ok(mut map) = worlds().lock() {
        if let Some(w) = map.get_mut(&handle) {
            return w.teleport_to_shrine(shrine_index as usize);
        }
    }
    false
}

fn save(handle: u32) -> String {
    match worlds().lock() {
        Ok(map) => map
            .get(&handle)
            .map(|w| w.to_save_string())
            .unwrap_or_default(),
        Err(_) => String::new(),
    }
}

fn load(handle: u32, text: &str) -> bool {
    if let Ok(mut map) = worlds().lock() {
        if let Some(w) = map.get_mut(&handle) {
            return w.apply_save(text);
        }
    }
    false
}

#[cfg(not(target_arch = "wasm32"))]
fn to_c(s: String) -> *mut c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("{}").unwrap())
        .into_raw()
}

// ----------------------------------------------------------------------------
// API C nativa (iOS). Se mantienen las firmas u64 del módulo Swift existente.
// ----------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn plomero_engine_version() -> *const c_char {
    VERSION_CSTR.as_ptr() as *const c_char
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn plomero_realm_create(level_index: u32) -> u64 {
    create(level_index) as u64
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn plomero_realm_destroy(handle: u64) {
    destroy(handle as u32);
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn plomero_realm_snapshot(handle: u64) -> *mut c_char {
    to_c(snapshot(handle as u32))
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn plomero_realm_step(
    handle: u64,
    input_bits: u32,
    view_w: f32,
    view_h: f32,
) -> *mut c_char {
    to_c(step(handle as u32, input_bits, view_w, view_h))
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn plomero_realm_teleport(handle: u64, shrine_index: u32) -> i32 {
    teleport(handle as u32, shrine_index) as i32
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn plomero_realm_save(handle: u64) -> *mut c_char {
    to_c(save(handle as u32))
}

/// Carga un guardado (texto UTF-8 terminado en NUL). 1 si se aplicó.
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn plomero_realm_load(handle: u64, data: *const c_char) -> i32 {
    if data.is_null() {
        return 0;
    }
    let text = unsafe { std::ffi::CStr::from_ptr(data) };
    match text.to_str() {
        Ok(t) => load(handle as u32, t) as i32,
        Err(_) => 0,
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn plomero_string_free(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        let _ = CString::from_raw(ptr);
    }
}

// ----------------------------------------------------------------------------
// API para JavaScript (wasm32 → wasm2js). El texto queda en un buffer interno;
// JS lee `pe_out_ptr()` / `pe_out_len()` directamente de la memoria lineal.
// ----------------------------------------------------------------------------

static OUT: Mutex<String> = Mutex::new(String::new());

fn put_out(s: String) -> u32 {
    let len = s.len() as u32;
    if let Ok(mut o) = OUT.lock() {
        *o = s;
    }
    len
}

#[no_mangle]
pub extern "C" fn pe_out_ptr() -> u32 {
    OUT.lock().map(|o| o.as_ptr() as usize as u32).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn pe_out_len() -> u32 {
    OUT.lock().map(|o| o.len() as u32).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn pe_version() -> u32 {
    put_out(VERSION.to_string())
}

#[no_mangle]
pub extern "C" fn pe_create(level_index: u32) -> u32 {
    create(level_index)
}

#[no_mangle]
pub extern "C" fn pe_destroy(handle: u32) {
    destroy(handle);
}

#[no_mangle]
pub extern "C" fn pe_snapshot(handle: u32) -> u32 {
    put_out(snapshot(handle))
}

#[no_mangle]
pub extern "C" fn pe_step(handle: u32, input_bits: u32, view_w: f32, view_h: f32) -> u32 {
    put_out(step(handle, input_bits, view_w, view_h))
}

#[no_mangle]
pub extern "C" fn pe_teleport(handle: u32, shrine_index: u32) -> u32 {
    teleport(handle, shrine_index) as u32
}

#[no_mangle]
pub extern "C" fn pe_save(handle: u32) -> u32 {
    put_out(save(handle))
}

static IN: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// Reserva un buffer de entrada de `len` bytes; JS escribe ahí y llama a pe_load.
#[no_mangle]
pub extern "C" fn pe_in_alloc(len: u32) -> u32 {
    match IN.lock() {
        Ok(mut v) => {
            v.clear();
            v.resize(len as usize, 0);
            v.as_ptr() as usize as u32
        }
        Err(_) => 0,
    }
}

#[no_mangle]
pub extern "C" fn pe_load(handle: u32, len: u32) -> u32 {
    let text = match IN.lock() {
        Ok(v) => String::from_utf8_lossy(&v[..(len as usize).min(v.len())]).into_owned(),
        Err(_) => return 0,
    };
    load(handle, &text) as u32
}

/// Utilidades de depuración para vistas previas y pruebas automáticas.
/// cmd 1: activa todos los santuarios. cmd 2: fija el reloj (día/noche) a `arg`.
/// cmd 3: despierta al guardián. cmd 4: fija los orbes a `arg`.
/// cmd 5: coloca al jugador. cmd 6: imán y mapa. cmd 7: Taladro de Diamante (arg != 0).
#[no_mangle]
pub extern "C" fn pe_debug(handle: u32, cmd: u32, arg: u32) -> u32 {
    if let Ok(mut map) = worlds().lock() {
        if let Some(w) = map.get_mut(&handle) {
            match cmd {
                1 => {
                    for s in &mut w.shrines {
                        s.active = true;
                    }
                }
                2 => w.clock = arg,
                3 => {
                    // Despierta al guardián (como si se hubieran reunido los objetivos)
                    for f in &mut w.fragments {
                        f.taken = true;
                    }
                    for b in &mut w.beacons {
                        b.lit = true;
                    }
                    for r in w.rods.iter_mut().filter(|r| !r.arena) {
                        r.charged = true;
                    }
                    let mut evs = Vec::new();
                    w.on_fragment_collected(&mut evs);
                    if let Some(g) = &w.guardian {
                        // El Titán flota: el suelo de su arena está 7 casillas más abajo
                        let floor = match g.kind {
                            types::GuardianKind::StormTitan => 7.0 * types::TS,
                            types::GuardianKind::ClockMaster | types::GuardianKind::Maestro => {
                                6.0 * types::TS
                            }
                            _ => 0.0,
                        };
                        let (gx, gy) = (g.home_x, g.home_y + g.h + floor);
                        w.player.x = gx - 160.0;
                        w.player.y = gy - w.player.h;
                    }
                }
                4 => w.orbs = arg as i32,
                7 => w.upgrades.diamond_drill = arg != 0,
                6 => {
                    w.upgrades.orb_magnet = true;
                    w.upgrades.treasure_map = true;
                }
                5 => {
                    // Coloca al jugador en la columna/fila (arg = col << 16 | fila del suelo)
                    let c = (arg >> 16) as f32;
                    let r = (arg & 0xffff) as f32;
                    w.player.x = c * types::TS + 6.0;
                    w.player.y = r * types::TS - w.player.h;
                    w.player.vx = 0.0;
                    w.player.vy = 0.0;
                    w.camera_x = w.player.x - 320.0;
                    w.camera_y = w.player.y - 190.0;
                }
                _ => return 0,
            }
            return 1;
        }
    }
    0
}
