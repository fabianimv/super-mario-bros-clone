// ============================================================================
// REINOS ABIERTOS 3.0 (Rust) - Tipos del motor
// Un único motor Rust que corre nativo (iOS staticlib) y en Expo Go (wasm2js).
// ============================================================================

pub const TS: f32 = 32.0;
pub const EXPLORE_CELL: usize = 4;
pub const MAX_HP_CAP: i32 = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RealmId {
    Roots = 0,
    Ink = 1,
    Magnet = 2,
    Storm = 3,
    Clock = 4,
    Music = 5,
    Ice = 6,
    Volcano = 7,
}

impl RealmId {
    pub fn from_index(idx: usize) -> Self {
        match idx % 8 {
            0 => RealmId::Roots,
            1 => RealmId::Ink,
            2 => RealmId::Magnet,
            3 => RealmId::Storm,
            4 => RealmId::Clock,
            5 => RealmId::Music,
            6 => RealmId::Ice,
            _ => RealmId::Volcano,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            RealmId::Roots => "roots",
            RealmId::Ink => "ink",
            RealmId::Magnet => "magnet",
            RealmId::Storm => "storm",
            RealmId::Clock => "clock",
            RealmId::Music => "music",
            RealmId::Ice => "ice",
            RealmId::Volcano => "volcano",
        }
    }
}

pub mod tile {
    pub const AIR: u8 = 0;
    pub const DIRT: u8 = 1;
    pub const STONE: u8 = 2;
    pub const BEDROCK: u8 = 3;
    pub const GRASS: u8 = 4;
    pub const ORE: u8 = 5;
    pub const CRYSTAL: u8 = 6;
    pub const NIGHT_PLAT: u8 = 7;
    pub const VINE: u8 = 8;
    pub const CLOUD: u8 = 9;
    pub const ROCK: u8 = 10;
    pub const WATER: u8 = 11;
    pub const MAGNET_RED: u8 = 12;
    pub const MAGNET_BLUE: u8 = 13;
    pub const SPIKES: u8 = 14;
    pub const METAL: u8 = 15;
    pub const PLANK: u8 = 16;
    pub const CORAL: u8 = 17;
    pub const INK_SEA: u8 = 18;
    pub const ROOT: u8 = 19;
    pub const MUSHROOM: u8 = 20;
    pub const CRACKED: u8 = 21;
    pub const LEAVES: u8 = 22;
    pub const SAND: u8 = 23;
    pub const BRICK: u8 = 24;
    pub const GLASS: u8 = 25;
    pub const PIPE: u8 = 26;
    pub const KELP: u8 = 27;
    /// Bloque construido por el jugador (caja de madera en R-2)
    pub const BUILT: u8 = 28;
    /// Anillo de gancho (no sólido): punto de agarre para columpiarse (R-4)
    pub const ANCHOR: u8 = 29;
    /// Mármol de la ciudadela celeste (sólido)
    pub const MARBLE: u8 = 30;
    /// Mar de nubes de tormenta: dañino, devuelve al último suelo seguro
    pub const CLOUD_SEA: u8 = 31;
    /// Nube frágil: se desmorona al pisarla y reaparece
    pub const CRUMBLE: u8 = 32;
    /// Latón de la relojería (sólido)
    pub const BRASS: u8 = 33;
    /// Placa de presión: abre compuertas mientras alguien (tú o tu eco) la pisa
    pub const PLATE: u8 = 34;
    /// Compuerta cerrada (sólida) y abierta (se atraviesa)
    pub const GATE: u8 = 35;
    pub const GATE_OPEN: u8 = 36;
    /// Cintas transportadoras (sólidas): arrastran a la derecha / izquierda
    pub const BELT_R: u8 = 37;
    pub const BELT_L: u8 = 38;
    /// R-6: bloques del compás. Rojos sólidos en la fase 0, azules en la fase 1
    pub const BEAT_RED: u8 = 39;
    pub const BEAT_RED_OFF: u8 = 40;
    pub const BEAT_BLUE: u8 = 41;
    pub const BEAT_BLUE_OFF: u8 = 42;
    /// Tambor (sólido): rebota muy alto al pisarlo
    pub const DRUM: u8 = 43;
    // 44 queda libre: chr(48 + 44) es la barra invertida y rompería el JSON
    /// Tecla de piano (sólida): suena una nota distinta en cada tecla
    pub const PIANO: u8 = 45;
    /// Campana (sólida): suena al darle con una nota (X)
    pub const BELL: u8 = 46;
    /// Hielo de glaciar (sólido y resbaladizo)
    pub const ICE: u8 = 47;
    /// Nieve compacta (sólida)
    pub const SNOW: u8 = 48;
    /// Agua congelada con X (sólida, resbaladiza; el fuego la derrite)
    pub const FROZEN: u8 = 49;
    /// Muro de hielo grueso: el fuego (Y) lo derrite
    pub const ICE_WALL: u8 = 50;
    /// Brasero (sólido): se enciende con el fuego (Y)
    pub const BRAZIER: u8 = 51;
    pub const COUNT: u8 = 52;
}

pub fn is_solid(t: u8) -> bool {
    !matches!(
        t,
        tile::AIR
            | tile::VINE
            | tile::WATER
            | tile::KELP
            | tile::CLOUD
            | tile::PLANK
            | tile::NIGHT_PLAT
            | tile::SPIKES
            | tile::INK_SEA
            | tile::LEAVES
            | tile::ANCHOR
            | tile::CLOUD_SEA
            | tile::GATE_OPEN
            | tile::BEAT_RED_OFF
            | tile::BEAT_BLUE_OFF
    )
}

/// Suelo firme y quieto (sin derrumbes, cintas, rebotes ni bloques que cambian):
/// sirve para la arena de los Desafíos de Combate.
pub fn is_stable_ground(t: u8) -> bool {
    matches!(
        t,
        tile::DIRT
            | tile::STONE
            | tile::BEDROCK
            | tile::GRASS
            | tile::ORE
            | tile::CRYSTAL
            | tile::ROCK
            | tile::METAL
            | tile::CORAL
            | tile::ROOT
            | tile::SAND
            | tile::BRICK
            | tile::MARBLE
            | tile::BRASS
            | tile::ICE
            | tile::SNOW
    )
}

/// Suelos donde se patina (R-7)
pub fn is_slippery(t: u8) -> bool {
    t == tile::ICE || t == tile::FROZEN
}

/// Mares dañinos (tinta, nubes de tormenta): dañan y devuelven a suelo seguro.
pub fn is_hazard_sea(t: u8) -> bool {
    t == tile::INK_SEA || t == tile::CLOUD_SEA
}

pub fn is_one_way(t: u8, is_night: bool) -> bool {
    t == tile::CLOUD || t == tile::PLANK || t == tile::LEAVES || (t == tile::NIGHT_PLAT && is_night)
}

pub fn is_water(t: u8) -> bool {
    t == tile::WATER || t == tile::KELP
}

pub fn magnet_polarity(t: u8) -> i8 {
    match t {
        tile::MAGNET_RED => 1,
        tile::MAGNET_BLUE => -1,
        _ => 0,
    }
}

/// Dureza para el taladro (golpes necesarios). i32::MAX = indestructible.
/// Golpes de taladro que aguanta una casilla (i32::MAX = no se rompe).
/// Con el Taladro de Diamante (3.8.1) todo lo perforable cede de un golpe,
/// también la piedra, el ladrillo, la mena y el cristal.
pub fn tile_hardness(t: u8, diamond: bool) -> i32 {
    match t {
        tile::DIRT | tile::GRASS | tile::ROOT | tile::SAND | tile::LEAVES => {
            if diamond {
                1
            } else {
                2
            }
        }
        tile::CRACKED => 1,
        tile::MUSHROOM => 2,
        tile::ORE => {
            if diamond {
                1
            } else {
                3
            }
        }
        tile::CRYSTAL => {
            if diamond {
                1
            } else {
                4
            }
        }
        tile::STONE | tile::BRICK => {
            if diamond {
                1
            } else {
                i32::MAX
            }
        }
        _ => i32::MAX,
    }
}

pub mod paint {
    pub const NONE: u8 = 0;
    pub const BLUE: u8 = 1;
    pub const ORANGE: u8 = 2;
    pub const GREEN: u8 = 3;
}

/// Índices de color compartidos con el renderer (partículas, textos flotantes).
pub mod fxc {
    pub const WHITE: u8 = 0;
    pub const YELLOW: u8 = 1;
    pub const GOLD: u8 = 2;
    pub const RED: u8 = 3;
    pub const BLUE: u8 = 4;
    pub const SKY: u8 = 5;
    pub const GREEN: u8 = 6;
    pub const ORANGE: u8 = 7;
    pub const BROWN: u8 = 8;
    pub const DIRT: u8 = 9;
    pub const STONE: u8 = 10;
    pub const PURPLE: u8 = 11;
    pub const PINK: u8 = 12;
    pub const CYAN: u8 = 13;
    pub const PAINT_BLUE: u8 = 14;
    pub const PAINT_GREEN: u8 = 15;
    pub const CREAM: u8 = 16;
    pub const MINT: u8 = 17;
    pub const ICE: u8 = 18;
    pub const MAGENTA: u8 = 19;
}

/// Tipos de efecto visual (el cliente simula las partículas).
pub mod fxk {
    pub const BURST: u8 = 0;
    pub const SPARKLE: u8 = 1;
    pub const DUST: u8 = 2;
    pub const SPLASH: u8 = 3;
    pub const RING: u8 = 4;
    pub const DEBRIS: u8 = 5;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RealmInput {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump: bool,  // A
    pub run: bool,   // B
    pub fire: bool,  // X
    pub spin: bool,  // Y
    pub build: bool, // 🧱 construir
}

impl RealmInput {
    pub fn from_bits(bits: u32) -> Self {
        Self {
            left: (bits & 1) != 0,
            right: (bits & 2) != 0,
            up: (bits & 4) != 0,
            down: (bits & 8) != 0,
            jump: (bits & 16) != 0,
            run: (bits & 32) != 0,
            fire: (bits & 64) != 0,
            spin: (bits & 128) != 0,
            build: (bits & 256) != 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyKind {
    Mole,
    Shade,
    Gull,
    Eraser,
    Jelly,
    Crab,
    Drone,
    Bat,
    Beetle,
    Puffer,
    Inkling,
    Chomper,
    InkShark,
    Eel,
    Turret,
    Gargoyle,
    StormCloud,
    Hawk,
    /// Péndulo con cuchilla (R-5): invencible; sólo se detiene congelando el tiempo
    Pendulum,
    /// Cucú: sale de su reloj y dispara engranajes
    Cuckoo,
    /// Soldadito de cuerda: marcha rápido y se para a darse cuerda
    Windup,
    /// Corchea saltarina (R-6): brinca al compás
    NoteHopper,
    /// Platillos (R-6): flotan y chocan con una onda que duele
    Cymbal,
    /// Pingüino (R-7): camina y de pronto se lanza deslizándose de panza
    Penguin,
    /// Muñeco de nieve (R-7): lanza bolas de nieve en arco
    Snowman,
    /// Carámbano (R-7): cuelga del techo y cae cuando pasas debajo
    Icicle,
}

impl EnemyKind {
    /// Vuela (aparece en el aire en las oleadas del Desafío de Combate)
    pub fn is_flyer(&self) -> bool {
        matches!(
            self,
            EnemyKind::Bat
                | EnemyKind::Gull
                | EnemyKind::Drone
                | EnemyKind::Hawk
                | EnemyKind::Gargoyle
                | EnemyKind::Cymbal
                | EnemyKind::Jelly
                | EnemyKind::StormCloud
        )
    }

    /// Puede aparecer en versión dorada (no los péndulos ni los carámbanos)
    pub fn can_be_golden(&self) -> bool {
        !matches!(self, EnemyKind::Pendulum | EnemyKind::Icicle | EnemyKind::Turret)
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            EnemyKind::Mole => "mole",
            EnemyKind::Shade => "shade",
            EnemyKind::Gull => "gull",
            EnemyKind::Eraser => "eraser",
            EnemyKind::Jelly => "jelly",
            EnemyKind::Crab => "crab",
            EnemyKind::Drone => "drone",
            EnemyKind::Bat => "bat",
            EnemyKind::Beetle => "beetle",
            EnemyKind::Puffer => "puffer",
            EnemyKind::Inkling => "inkling",
            EnemyKind::Chomper => "chomper",
            EnemyKind::InkShark => "ink_shark",
            EnemyKind::Eel => "eel",
            EnemyKind::Turret => "turret",
            EnemyKind::Gargoyle => "gargoyle",
            EnemyKind::StormCloud => "storm_cloud",
            EnemyKind::Hawk => "hawk",
            EnemyKind::Pendulum => "pendulum",
            EnemyKind::Cuckoo => "cuckoo",
            EnemyKind::Windup => "windup",
            EnemyKind::NoteHopper => "note_hopper",
            EnemyKind::Cymbal => "cymbal",
            EnemyKind::Penguin => "penguin",
            EnemyKind::Snowman => "snowman",
            EnemyKind::Icicle => "icicle",
        }
    }

    /// (ancho, alto, vida)
    pub fn stats(&self) -> (f32, f32, i32) {
        match self {
            EnemyKind::Mole => (24.0, 22.0, 2),
            EnemyKind::Shade => (24.0, 24.0, 1),
            EnemyKind::Gull => (26.0, 18.0, 2),
            EnemyKind::Eraser => (26.0, 22.0, 2),
            EnemyKind::Jelly => (22.0, 26.0, 2),
            EnemyKind::Crab => (28.0, 20.0, 2),
            EnemyKind::Drone => (24.0, 20.0, 1),
            EnemyKind::Bat => (24.0, 18.0, 1),
            EnemyKind::Beetle => (28.0, 22.0, 3),
            EnemyKind::Puffer => (24.0, 24.0, 2),
            EnemyKind::Inkling => (22.0, 20.0, 2),
            EnemyKind::Chomper => (24.0, 28.0, 3),
            EnemyKind::InkShark => (30.0, 20.0, 2),
            EnemyKind::Eel => (30.0, 14.0, 2),
            EnemyKind::Turret => (24.0, 24.0, 3),
            EnemyKind::Gargoyle => (26.0, 22.0, 3),
            EnemyKind::StormCloud => (32.0, 20.0, 2),
            EnemyKind::Hawk => (28.0, 18.0, 2),
            EnemyKind::Pendulum => (28.0, 28.0, 99),
            EnemyKind::Cuckoo => (26.0, 24.0, 2),
            EnemyKind::Windup => (24.0, 26.0, 2),
            EnemyKind::NoteHopper => (22.0, 26.0, 2),
            EnemyKind::Cymbal => (30.0, 20.0, 2),
            EnemyKind::Penguin => (24.0, 24.0, 2),
            EnemyKind::Snowman => (26.0, 34.0, 3),
            EnemyKind::Icicle => (14.0, 28.0, 1),
        }
    }

    pub fn is_walker(&self) -> bool {
        matches!(
            self,
            EnemyKind::Mole
                | EnemyKind::Eraser
                | EnemyKind::Crab
                | EnemyKind::Beetle
                | EnemyKind::Windup
                | EnemyKind::NoteHopper
                | EnemyKind::Penguin
        )
    }
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub id: u32,
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub alive: bool,
    pub dir: f32,
    pub home_x: f32,
    pub home_y: f32,
    pub tick: u32,
    pub hurt_timer: i32,
    pub state: u8,
    pub timer: i32,
    pub on_ground: bool,
    pub night_only: bool,
    pub respawn_timer: i32,
    /// Enemigo dorado: más resistente y suelta +10 orbes
    pub golden: bool,
    /// Pertenece a un Desafío de Combate: sólo aparece durante las oleadas
    pub arena: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GuardianKind {
    KingMole,
    ChromaKraken,
    MagnetLeviathan,
    StormTitan,
    ClockMaster,
    Maestro,
    Yeti,
}

impl GuardianKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            GuardianKind::KingMole => "king_mole",
            GuardianKind::ChromaKraken => "chroma_kraken",
            GuardianKind::MagnetLeviathan => "magnet_leviathan",
            GuardianKind::StormTitan => "storm_titan",
            GuardianKind::ClockMaster => "clock_master",
            GuardianKind::Maestro => "maestro",
            GuardianKind::Yeti => "yeti",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Guardian {
    pub kind: GuardianKind,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub active: bool,
    pub defeated: bool,
    pub phase: u8,
    pub state: u8,
    pub state_timer: i32,
    pub hurt_timer: i32,
    pub polarity: i8,
    pub needed_color: u8,
    pub home_x: f32,
    pub home_y: f32,
    pub on_ground: bool,
    /// Fotogramas restantes de aturdimiento (Titán: sin escudo)
    pub stun: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickupKind {
    Orb,
    BigOrb,
    Heart,
    Seed,
    Relic,
    HeartContainer,
    UpDoubleJump,
    UpDiamondDrill,
    UpPaintOrange,
    UpPaintGreen,
    UpOxygen,
    UpMagnetBoots,
    UpLongHook,
    UpDoubleGust,
    BlockCrate,
    QuestItem,
    /// Estrella Prisma: invencibilidad temporal que arrolla enemigos
    SuperStar,
}

impl PickupKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            PickupKind::Orb => "orb",
            PickupKind::BigOrb => "big_orb",
            PickupKind::Heart => "heart",
            PickupKind::Seed => "seed",
            PickupKind::Relic => "relic",
            PickupKind::HeartContainer => "heart_container",
            PickupKind::UpDoubleJump => "up_double_jump",
            PickupKind::UpDiamondDrill => "up_diamond_drill",
            PickupKind::UpPaintOrange => "up_paint_orange",
            PickupKind::UpPaintGreen => "up_paint_green",
            PickupKind::UpOxygen => "up_oxygen",
            PickupKind::UpMagnetBoots => "up_magnet_boots",
            PickupKind::UpLongHook => "up_long_hook",
            PickupKind::UpDoubleGust => "up_double_gust",
            PickupKind::BlockCrate => "block_crate",
            PickupKind::QuestItem => "quest_item",
            PickupKind::SuperStar => "super_star",
        }
    }

    pub fn is_upgrade(&self) -> bool {
        matches!(
            self,
            PickupKind::UpDoubleJump
                | PickupKind::UpDiamondDrill
                | PickupKind::UpPaintOrange
                | PickupKind::UpPaintGreen
                | PickupKind::UpOxygen
                | PickupKind::UpMagnetBoots
                | PickupKind::UpLongHook
                | PickupKind::UpDoubleGust
        )
    }
}

#[derive(Clone, Debug)]
pub struct Pickup {
    pub id: u32,
    pub kind: PickupKind,
    pub x: f32,
    pub y: f32,
    pub taken: bool,
    pub respawn: i32,
    pub respawn_timer: i32,
    pub bob: i32,
}

#[derive(Clone, Debug)]
pub struct Fragment {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub taken: bool,
    pub hint: &'static str,
}

#[derive(Clone, Debug)]
pub struct Shrine {
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub active: bool,
    pub name: &'static str,
}

#[derive(Clone, Debug)]
pub struct Beacon {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub color: u8,
    pub lit: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ZoneKind {
    Updraft,
    Bubbles,
    /// Tormenta eléctrica: caen rayos sobre la columna del jugador
    Storm,
}

#[derive(Clone, Debug)]
pub struct Zone {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: ZoneKind,
    pub force: f32,
}

#[derive(Clone, Debug)]
pub struct Sunflower {
    pub id: u32,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChestLoot {
    Orbs(i32),
    HeartContainer,
    Seeds(i32),
}

#[derive(Clone, Debug)]
pub struct Chest {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub opened: bool,
    pub loot: ChestLoot,
    pub hidden: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NpcKind {
    Elder,
    Kid,
    Merchant,
    Sailor,
    Robot,
    Sage,
}

impl NpcKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            NpcKind::Elder => "elder",
            NpcKind::Kid => "kid",
            NpcKind::Merchant => "merchant",
            NpcKind::Sailor => "sailor",
            NpcKind::Robot => "robot",
            NpcKind::Sage => "sage",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShopKind {
    HeartContainer,
    TreasureMap,
    OrbMagnet,
    DashTurbo,
    SeedPouch,
    RapidInk,
    PulseAmp,
    BlockPack,
}

impl ShopKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ShopKind::HeartContainer => "heart_container",
            ShopKind::TreasureMap => "treasure_map",
            ShopKind::OrbMagnet => "orb_magnet",
            ShopKind::DashTurbo => "dash_turbo",
            ShopKind::SeedPouch => "seed_pouch",
            ShopKind::RapidInk => "rapid_ink",
            ShopKind::PulseAmp => "pulse_amp",
            ShopKind::BlockPack => "block_pack",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ShopKind::HeartContainer => "CORAZÓN EXTRA",
            ShopKind::TreasureMap => "MAPA DEL TESORO",
            ShopKind::OrbMagnet => "IMÁN DE ORBES",
            ShopKind::DashTurbo => "DASH TURBO",
            ShopKind::SeedPouch => "BOLSA DE SEMILLAS",
            ShopKind::RapidInk => "TINTA RÁPIDA",
            ShopKind::PulseAmp => "PULSO AMPLIFICADO",
            ShopKind::BlockPack => "CAJA DE 20 BLOQUES",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ShopItem {
    pub kind: ShopKind,
    pub price: i32,
    pub sold: bool,
}

#[derive(Clone, Debug)]
pub struct Npc {
    pub id: u32,
    pub kind: NpcKind,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub lines: Vec<&'static str>,
    pub line: usize,
    pub shop: Vec<ShopItem>,
}

/// Misión de un aldeano: buscar un objeto perdido y devolvérselo.
#[derive(Clone, Debug)]
pub struct Quest {
    pub npc: usize,
    pub item: &'static str,
    pub offer: &'static str,
    pub waiting: &'static str,
    pub thanks: &'static str,
    /// 0 sin aceptar, 1 aceptada, 2 objeto encontrado, 3 completada
    pub state: u8,
    pub found: bool,
    pub reward_orbs: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrialState {
    Idle,
    Running,
    Done,
}

#[derive(Clone, Debug)]
pub struct Trial {
    pub id: u32,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub rings: Vec<(f32, f32)>,
    pub time_limit: i32,
    pub timer: i32,
    pub mask: u32,
    pub state: TrialState,
    pub cooldown: i32,
}

/// Desafío de Combate (3.7): tótem que lanza 3 oleadas de enemigos del reino.
#[derive(Clone, Debug)]
pub struct Brawl {
    pub id: u32,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub c: i32,
    pub foot_row: i32,
    pub kinds: Vec<EnemyKind>,
    /// Índices (en `enemies`) de los enemigos reservados para las oleadas
    pub enemies: Vec<usize>,
    pub running: bool,
    pub wave: u8,
    pub timer: i32,
    /// Respiro entre oleadas (fotogramas)
    pub pause: i32,
    pub cooldown: i32,
    pub wins: i32,
}

#[derive(Clone, Debug)]
pub struct Secret {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub found: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DecorKind {
    HouseA,
    HouseB,
    Lamp,
    Sign,
    Fence,
    Crate,
    Barrel,
    Bush,
    BigTree,
    Crane,
    Chimney,
    Lighthouse,
    Mast,
    Statue,
    Rock,
    Flowers,
    Tent,
    Pillar,
    Anchor,
    Antenna,
    Clock,
    Gear,
    Organ,
    Harp,
    Igloo,
    SnowPine,
}

impl DecorKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            DecorKind::HouseA => "house_a",
            DecorKind::HouseB => "house_b",
            DecorKind::Lamp => "lamp",
            DecorKind::Sign => "sign",
            DecorKind::Fence => "fence",
            DecorKind::Crate => "crate",
            DecorKind::Barrel => "barrel",
            DecorKind::Bush => "bush",
            DecorKind::BigTree => "big_tree",
            DecorKind::Crane => "crane",
            DecorKind::Chimney => "chimney",
            DecorKind::Lighthouse => "lighthouse",
            DecorKind::Mast => "mast",
            DecorKind::Statue => "statue",
            DecorKind::Rock => "rock",
            DecorKind::Flowers => "flowers",
            DecorKind::Tent => "tent",
            DecorKind::Pillar => "pillar",
            DecorKind::Anchor => "anchor",
            DecorKind::Antenna => "antenna",
            DecorKind::Clock => "clock",
            DecorKind::Gear => "gear",
            DecorKind::Organ => "organ",
            DecorKind::Harp => "harp",
            DecorKind::Igloo => "igloo",
            DecorKind::SnowPine => "snow_pine",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Decor {
    pub kind: DecorKind,
    /// Centro horizontal y pie (y del suelo) en píxeles lógicos.
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProjectileKind {
    Paint,
    Pulse,
    Shockwave,
    BossOrb,
    Rock,
    /// Estrella fugaz (se atrapa para ganar orbes)
    Star,
    /// Rayito que deja caer el Nubarrón
    Bolt,
    /// Semilla escupida por la Planta Mordisco
    Seed,
    /// Engranaje lanzado por el Cucú y el Gran Relojero
    Gear,
    /// Nota musical: la tuya (X en R-6) o las del Maestro Sinfónico
    Note,
    /// Esquirla de hielo (X en R-7): vuela en arco y congela el agua
    Ice,
    /// Bola de nieve del muñeco y del Yeti
    Snowball,
}

impl ProjectileKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProjectileKind::Paint => "paint",
            ProjectileKind::Pulse => "pulse",
            ProjectileKind::Shockwave => "shockwave",
            ProjectileKind::BossOrb => "boss_orb",
            ProjectileKind::Rock => "rock",
            ProjectileKind::Star => "star",
            ProjectileKind::Bolt => "bolt",
            ProjectileKind::Seed => "seed",
            ProjectileKind::Gear => "gear",
            ProjectileKind::Note => "note",
            ProjectileKind::Ice => "ice",
            ProjectileKind::Snowball => "snowball",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub id: u32,
    pub kind: ProjectileKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub color: u8,
    pub life: i32,
    pub max_life: i32,
    pub player_owned: bool,
    pub radius: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Upgrades {
    pub double_jump: bool,
    pub diamond_drill: bool,
    pub paint_orange: bool,
    pub paint_green: bool,
    pub oxygen_tank: bool,
    pub magnet_boots: bool,
    pub treasure_map: bool,
    pub orb_magnet: bool,
    pub dash_turbo: bool,
    pub rapid_ink: bool,
    pub pulse_amp: bool,
    pub long_hook: bool,
    pub double_gust: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StuckState {
    None,
    WallLeft,
    WallRight,
    Ceiling,
}

impl StuckState {
    pub fn as_str(&self) -> &'static str {
        match self {
            StuckState::None => "none",
            StuckState::WallLeft => "wall_left",
            StuckState::WallRight => "wall_right",
            StuckState::Ceiling => "ceiling",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Player {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub on_ground: bool,
    pub coyote: i32,
    pub jump_buffer: i32,
    pub air_jumps: i32,
    pub jump_rising: bool,
    pub hp: i32,
    pub max_hp: i32,
    pub invuln: i32,
    pub climbing: bool,
    pub swimming: bool,
    pub gliding: bool,
    pub stuck: StuckState,
    pub oxygen: i32,
    pub max_oxygen: i32,
    pub polarity: i8,
    pub polarity_cooldown: i32,
    pub paint_color: u8,
    pub seeds: i32,
    pub max_seeds: i32,
    pub tool_cooldown: i32,
    pub drilling: i32,
    pub shooting: i32,
    pub dash_timer: i32,
    pub dash_cooldown: i32,
    pub slamming: bool,
    pub anim: u32,
    pub land_timer: i32,
    pub last_safe_x: f32,
    pub last_safe_y: f32,
    pub death_timer: i32,
    pub blocks: i32,
    pub max_blocks: i32,
    pub hooked: bool,
    pub hook_x: f32,
    pub hook_y: f32,
    pub rope: f32,
    pub gusts: i32,
    /// Fotogramas restantes de Estrella Prisma (invencible)
    pub star_timer: i32,
    /// Super Taladro hacia arriba (3.8): fotogramas restantes
    pub drill_up: i32,
    /// Ya usaste el Super Taladro en este salto (se recarga al tocar suelo)
    pub drill_air: bool,
}

/// Pararrayos: se carga cuando un rayo cae cerca. Los de arena aturden al Titán.
#[derive(Clone, Debug)]
pub struct Rod {
    pub x: f32,
    pub y: f32,
    pub charged: bool,
    pub arena: bool,
    pub glow: i32,
}

/// Rayo: aviso en la columna `x` y luego impacto.
#[derive(Clone, Debug)]
pub struct Strike {
    pub x: f32,
    pub top: f32,
    pub bottom: f32,
    pub warn: i32,
    pub hit: i32,
    pub from_boss: bool,
}

/// Lugar de pesca: X lanza el sedal, A recoge cuando pica.
#[derive(Clone, Debug)]
pub struct FishingSpot {
    pub x: f32,
    pub y: f32,
    pub bob_x: f32,
    pub bob_y: f32,
}

/// Compuerta del tiempo: se abre mientras se pisan sus placas (todas si `need_all`).
#[derive(Clone, Debug)]
pub struct TimeGate {
    pub plates: Vec<(i32, i32)>,
    pub gates: Vec<(i32, i32)>,
    pub need_all: bool,
    pub open: bool,
    /// Sigue abierta unos instantes tras soltar la placa
    pub hold: i32,
    /// Ya se contó que el eco la sostuvo (logro y aviso)
    pub echo_credit: bool,
}

/// R-6: campana que suena al darle con una nota.
#[derive(Clone, Debug)]
pub struct Bell {
    pub c: i32,
    pub r: i32,
    /// Fotogramas que sigue vibrando (en la arena, el acorde dura mientras vibra)
    pub lit: i32,
    /// Campana de la arena del Maestro (las tres juntas lo aturden)
    pub arena: bool,
    /// Ya sonó alguna vez (premio y logro)
    pub rung: bool,
}

#[derive(Clone, Debug)]
pub enum RealmEvent {
    Sfx(&'static str),
    Haptic(&'static str),
    Cleared {
        realm_index: usize,
        score: i32,
        orbs: i32,
        relics: i32,
        explored_pct: u32,
        time_frames: u64,
        secrets: i32,
        chests: i32,
    },
}

#[derive(Clone, Debug)]
pub struct FxEvent {
    pub kind: u8,
    pub x: f32,
    pub y: f32,
    pub color: u8,
    pub n: u8,
}

#[derive(Clone, Debug)]
pub struct TextEvent {
    pub x: f32,
    pub y: f32,
    pub color: u8,
    pub text: String,
}

pub struct RealmWorld {
    pub realm: RealmId,
    pub level_index: usize,
    pub cols: usize,
    pub rows: usize,
    pub tiles: Vec<u8>,
    pub paint: Vec<u8>,
    pub tile_damage: Vec<u8>,
    pub explored: Vec<u8>,
    pub explored_cols: usize,
    pub explored_rows: usize,
    /// Fila de superficie por columna (cielo arriba, subsuelo abajo).
    pub surface_row: Vec<i16>,
    /// Fila donde empieza el mar (-1 si no hay).
    pub water_row: i32,
    pub player: Player,
    pub upgrades: Upgrades,
    pub enemies: Vec<Enemy>,
    pub guardian: Option<Guardian>,
    pub pickups: Vec<Pickup>,
    pub fragments: Vec<Fragment>,
    pub fragments_needed: i32,
    pub relics_total: i32,
    pub relics_collected: i32,
    pub shrines: Vec<Shrine>,
    pub beacons: Vec<Beacon>,
    pub zones: Vec<Zone>,
    pub sunflowers: Vec<Sunflower>,
    pub chests: Vec<Chest>,
    pub npcs: Vec<Npc>,
    pub trials: Vec<Trial>,
    pub secrets: Vec<Secret>,
    pub decor: Vec<Decor>,
    pub projectiles: Vec<Projectile>,
    pub portal_x: f32,
    pub portal_y: f32,
    pub portal_open: bool,
    pub respawn_shrine: usize,
    pub orbs: i32,
    pub score: i32,
    pub clock: u32,
    pub day_length: u32,
    pub has_day_night: bool,
    pub is_night: bool,
    pub camera_x: f32,
    pub camera_y: f32,
    pub shake: f32,
    pub frame: u64,
    pub hint: String,
    pub hint_timer: i32,
    pub hint_seq: u32,
    pub hint_sent_seq: u32,
    pub cleared: bool,
    pub clear_timer: i32,
    pub request_next: bool,
    pub prev_jump: bool,
    pub prev_fire: bool,
    pub prev_spin: bool,
    pub prev_up: bool,
    pub prev_run: bool,
    pub next_id: u32,
    pub deaths: u32,
    pub return_hold: i32,
    pub music: &'static str,
    pub music_candidate: &'static str,
    pub music_hold: i32,
    pub active_trial: Option<usize>,
    pub brawls: Vec<Brawl>,
    pub active_brawl: Option<usize>,
    /// Desafíos de Combate superados (cuenta repeticiones)
    pub brawl_wins: i32,
    pub secrets_found: i32,
    pub chests_opened: i32,
    pub talk_npc: i32,
    pub quest: Option<Quest>,
    pub prev_build: bool,
    pub blocks_placed: i32,
    /// Copia del mapa recién generado (el guardado sólo guarda diferencias)
    pub pristine_tiles: Vec<u8>,
    pub pristine_paint: Vec<u8>,
    pub rods: Vec<Rod>,
    pub strikes: Vec<Strike>,
    pub storm_timer: i32,
    /// Casillas de nube frágil: (índice, temporizador, fase 0 temblando / 1 rota)
    pub crumbles: Vec<(usize, i32, u8)>,
    pub fishing_spots: Vec<FishingSpot>,
    /// Pesca: (lugar, estado 0 nada / 1 esperando / 2 ¡pica! / 3 atrapado, temporizador)
    pub fishing: Option<(usize, u8, i32)>,
    pub last_catch: &'static str,
    pub fish_caught: i32,
    pub golden_fish: i32,
    pub star_timer: i32,
    pub stars_caught: i32,
    pub hooks_used: i32,
    /// R-5: tiempo congelado (X) y espera hasta poder volver a congelarlo
    pub time_freeze: i32,
    pub freeze_cool: i32,
    pub freezes_used: i32,
    /// R-5: eco temporal (Y): posición del eco (x, y del jugador) y vida restante
    pub echo: Option<(f32, f32, i32)>,
    pub echo_cool: i32,
    pub echoes_used: i32,
    /// Posiciones recientes del jugador (para volver 2 s atrás)
    pub history: Vec<(f32, f32)>,
    pub history_head: usize,
    pub time_gates: Vec<TimeGate>,
    /// Veces que tu eco abrió una compuerta (logro)
    pub echo_opens: i32,
    /// R-6: fase del compás (0 rojos sólidos / 1 azules sólidos) y su reloj
    pub beat_phase: u8,
    pub beat_timer: i32,
    /// Bloques del compás: (índice, es rojo)
    pub beat_cells: Vec<(usize, bool)>,
    /// Bloques que deberían ser sólidos pero estás dentro (esperan a que salgas)
    pub beat_pending: Vec<usize>,
    /// Espera del metrónomo (Y) y veces que lo usaste
    pub metro_cool: i32,
    pub metro_used: i32,
    pub bells: Vec<Bell>,
    /// Última tecla de piano pisada (para no repetir la nota) y notas tocadas
    pub piano_col: i32,
    pub piano_notes: i32,
    /// R-7: casillas de agua congeladas, llamaradas y frío en el agua helada
    pub frozen_made: i32,
    pub flames_used: i32,
    /// Enemigos arrollados con la Estrella Prisma
    pub star_kills: i32,
    /// Enemigos dorados derrotados
    pub golden_kills: i32,
    /// Bloques rotos con el Super Taladro (3.8)
    pub drill_breaks: i32,
    pub drill_hinted: bool,
    pub cold: i32,
    pub rng: u32,
    pub combo: i32,
    pub combo_timer: i32,
    // Cambios incrementales para que el puente JSON sea liviano a 60 Hz
    pub dirty_tiles: Vec<(usize, usize, u8)>,
    pub dirty_paint: Vec<(usize, usize, u8)>,
    pub dirty_explore: Vec<usize>,
    pub dirty_pickups: Vec<usize>,
    pub fx: Vec<FxEvent>,
    pub texts: Vec<TextEvent>,
}
