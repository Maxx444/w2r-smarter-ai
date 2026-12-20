//! The game-facing half (32-bit only). Hooks, all on functions the loader names:
//!
//! - `AiCast`, the computer's spell choice for one unit, called every 50 cycles. With no enemy near
//!   there is none. An ogre-mage's runes, a hidden or armoured caster's area spell on gold carriers
//!   and halls, a mage's area spell on workers, a mage turning flyers into critters, a death knight's
//!   death coil, haste and unholy armour, fireball and hiding of other casters are tried before the
//!   game's own choice; raise dead and area spells on buildings
//!   after it, when the game found nothing to cast. Orders are given as the game gives its own.
//! - `UnitsUpdate`, the unit step of one cycle. After it, a computer's sapper that touches an enemy
//!   is told to blow up; one on its way to a unit that has died stops; one with an enemy within 12
//!   tiles goes and blows up on it.
//!   Every 8 cycles the tiles up to 3 around a gold mine with a computer's town hall within 9 tiles
//!   are marked "a computer wants to build here" (`TileFlagsPtr`), so its site search skips them.
//! - `AiLaunchGroup`, which sends a group to attack. After it, casters with 200 mana and sappers go along.
//! - `PlaceTrainedUnit`: a caster a computer trained starts with 125 mana.
//! - `AiChoosePost`: a land unit a computer gets during the match stays where it appears.
//! - `AiPassB`, the computers' goal pass. Before it, warships that go back and forth to the oil are
//!   set to roam.
//! - `UnitCreate`: a skeleton a computer raises on a taken tile appears on the nearest free one.
//! - `SiteCheck`, the game's check of a building site. For a computer's worker, a site the game
//!   allows is refused beside its town hall, on the lane from the hall to a gold mine within 12 tiles,
//!   on the lane from the hall or a lumber mill to the trees its workers cut, between two buildings on
//!   opposite sides, and where a flood fill of the 40 x 40 tiles around the hall shows it would cut a
//!   mine or a building off from the hall or the open ground in two. Town halls and oil
//!   platforms are left to the game. When it refuses every site, the computer tries again later.
//! - `PresentFrame`, for the lobby's messages and the notes file. Without it the plugin still works,
//!   but is off in Arcade games with several human players.
//!
//! Detours run on the game's thread, outside the host's crash guard (w2r-sdk docs/abi.md): they
//! catch panics and always reach the original, except for a caster that has no enemy near, is busy
//! with a spell of ours or is a hidden mage, and for the post of a unit that stays. Those inside the simulation call no host function except the log.

use core::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Instant;

use w2r_abi::*;

use crate::lobby::{self, Lobby, To};
use crate::model::{self, Laid, Match, Note, Unit};

type CastFn = unsafe extern "C" fn(*mut u8) -> i32;
type StepFn = unsafe extern "C" fn();
type LaunchFn = unsafe extern "C" fn(i32) -> i32;
type PlaceFn = unsafe extern "C" fn(u32, u32, u32, u32, *const c_void) -> *mut u8;
type PostFn = unsafe extern "C" fn(*mut u8, *mut u32);
type CreateFn = unsafe extern "C" fn(u32, u32, u32, u32) -> *mut u8;
type SiteFn = unsafe extern "C" fn(*mut u8, i32, i32, i32) -> i32;
type SearchFn = unsafe extern "C" fn(*mut u8) -> *mut u8;
type UnitOrderFn = unsafe extern "C" fn(*mut u8, i32, i32, *mut c_void, *mut c_void);
type OrderSetFn = unsafe extern "C" fn(*mut u8, u32);

/// The map extension that switches the plugin on in an Arcade game.
const EXTENSION: &str = "smarter-ai";

const UNIT_SIZE: usize = 0x98;
const UNIT_X: usize = 0x18;
const UNIT_Y: usize = 0x1a;
const UNIT_STATE: usize = 0x1e;
const UNIT_MANA: usize = 0x26;
const UNIT_KIND: usize = 0x27;
const UNIT_OWNER: usize = 0x2c;
const UNIT_ORDER: usize = 0x2e;
const UNIT_NEXT_ORDER: usize = 0x2f;
/// The unit's animation; 3 while it walks or flies from tile to tile.
const UNIT_ANIMATION: usize = 0x08;
const ANIMATION_MOVING: u8 = 3;
const UNIT_TIMER: usize = 0x44;
const UNIT_ARMOUR: usize = 0x46;
const UNIT_HASTE: usize = 0x4a;
const UNIT_LOAD: usize = 0x75;
const UNIT_MARKS: usize = 0x4c;
/// Where a computer's unit is headed: x in the low half, y in the high.
const UNIT_POST: usize = 0x58;
const UNIT_GOAL: usize = 0x5e;
const UNIT_GOAL_FLAGS: usize = 0x5f;
/// In `UNIT_GOAL_FLAGS`: the unit has to cross water first, so its post is not where it goes.
const CROSSES_WATER: u8 = 1;
const UNIT_ORDER_X: usize = 0x84;
const UNIT_ORDER_Y: usize = 0x86;
/// The unit an order is aimed at.
const UNIT_ORDER_TARGET: usize = 0x88;
/// More units than the game can hold; a count above it is not believed.
const MOST_UNITS: usize = 4096;

const OWNER_COMPUTER: u8 = 1;
const LOBBY_SLOT_STRIDE: usize = 0x26;
const LOBBY_SLOT_NET: usize = 4;
const LOBBY_SLOT_KIND: usize = 0x08;
const LOBBY_SLOT_HUMAN: u8 = 0;

struct Game {
    units: *const *mut u8,
    unit_count: *const u32,
    type_flags: *const u32,
    footprint: *const i16,
    stance: *const u8,
    owner: *const u8,
    spells: *const u32,
    mana_cost: *const u16,
    order_handlers: *const *mut c_void,
    order_current: *mut u16,
    networked: *const u8,
    lobby_slots: *const u8,
    countdown: *const u8,
    game_seed: *const u32,
    map_side: *const u16,
    tile_kinds: *const *const u16,
    /// The tile flags; none when the loader does not name them, and then gold mines are not kept clear.
    tile_flags: Option<*const *mut u16>,
    cycle: *const u32,
    enemy_search: SearchFn,
    unit_order: UnitOrderFn,
    order_set: OrderSetFn,
}

// SAFETY: addresses of the game's globals, fixed for the session; used from the game's main thread.
unsafe impl Send for Game {}
unsafe impl Sync for Game {}

static GAME: OnceLock<Game> = OnceLock::new();
static HOST: AtomicPtr<W2rHost> = AtomicPtr::new(core::ptr::null_mut());
static HOOKS: Mutex<Vec<W2rHandle>> = Mutex::new(Vec::new());
static ORIGINAL_CAST: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_STEP: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_LAUNCH: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_PLACE: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_POST: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_PASS: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_CREATE: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_SITE: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_FRAME: AtomicUsize = AtomicUsize::new(0);

/// The decision for this match: not made yet, off or on. Made when the match first needs it and
/// kept until the next match starts: a player whose own game is over may still be watching, and
/// their machine must go on as the others do.
const UNDECIDED: u8 = 0;
const OFF: u8 = 1;
const ON: u8 = 2;
static DECISION: AtomicU8 = AtomicU8::new(UNDECIDED);
/// Set while the game runs its unit step and this plugin acts in the match. Units are also made
/// while a map loads, before the decision for that match, and those must be left alone.
static IN_STEP: AtomicBool = AtomicBool::new(false);
/// Set while a skeleton is being put on a free tile, which makes a unit too.
static PLACING: AtomicBool = AtomicBool::new(false);
static REPLAY: AtomicBool = AtomicBool::new(false);
static EXTENSION_ON: AtomicBool = AtomicBool::new(false);

/// What the lobby left behind, read at match start: the human seats' net slots and the host's answer.
static SEATS: Mutex<(Option<u8>, Option<u8>)> = Mutex::new((None, None));
/// The fingerprint of this DLL; none when its file could not be read.
static BUILD: OnceLock<Option<u128>> = OnceLock::new();
static LOBBY: Mutex<Option<Lobby>> = Mutex::new(None);
/// What happened in the lobby since the last frame. Events only add to it, so one that arrives
/// while a message is being sent never waits for itself.
static NEWS: Mutex<Vec<(u64, News)>> = Mutex::new(Vec::new());
/// The thread the host sends events on; frames drawn on another one are left alone.
static MAIN_THREAD: AtomicU32 = AtomicU32::new(0);

/// Where runes were laid this match.
static LAID: Mutex<Vec<Laid>> = Mutex::new(Vec::new());

/// Games with several human players this machine played, oldest first, and whether the file is behind.
static NOTES: Mutex<(Vec<Note>, bool)> = Mutex::new((Vec::new(), false));
const NOTES_FILE: &str = "arcade-games.txt";
const MOST_NOTES: usize = 2000;

enum News {
    Enter,
    Leave,
    PlayerLeft(u32),
    Message(u32, lobby::Message),
}

/// What was done this match, for the log.
static DONE: [AtomicU32; 30] = [const { AtomicU32::new(0) }; 30];
const RAISED: usize = 0;
const RUNED: usize = 1;
const EXPLODED: usize = 2;
const STOCK: usize = 3;
const AREA_WORKERS: usize = 4;
const AREA_BUILDINGS: usize = 5;
const FIREBALLS: usize = 6;
const SENT_CASTERS: usize = 7;
const SENT_SAPPERS: usize = 8;
const TRAINED: usize = 9;
const KEPT_QUIET: usize = 10;
const HIDDEN: usize = 11;
const STAYED: usize = 12;
const ROAMING: usize = 13;
const MOVED_OVER: usize = 14;
const SKELETONS_FULL: usize = 15;
const HUNTED: usize = 16;
const CHASE_OVER: usize = 17;
const FLYERS_TURNED: usize = 18;
const COILS: usize = 19;
const ARMOURED: usize = 20;
const HASTED: usize = 21;
const ECONOMY: usize = 22;
const MINE_TILES: usize = 23;
const MINE_TILES_FREED: usize = 24;
const SITE_HALL_DOOR: usize = 25;
const SITE_MINE_LANE: usize = 26;
const SITE_WOOD_LANE: usize = 27;
const SITE_WALL: usize = 28;
const SITE_SPLIT: usize = 29;
const DONE_NAMES: [&str; 30] = [
    "raise dead",
    "runes",
    "sappers blown up",
    "spells the game chose",
    "area spells on workers or halls",
    "area spells on buildings",
    "fireballs",
    "casters sent along",
    "sappers sent along",
    "casters trained with extra mana",
    "spell choices skipped with no enemy near",
    "casters hidden by a mage",
    "new land units left where they appeared",
    "warships set to roam",
    "skeletons put beside a taken tile",
    "raise dead held back at 10 skeletons",
    "sappers sent after an enemy",
    "sappers stopped, their target dead",
    "flyers turned into critters",
    "death coils at flyers",
    "casters given unholy armour",
    "casters hasted",
    "area spells on gold carriers or halls by hidden or armoured casters",
    "tiles around gold mines kept clear",
    "tiles around gold mines given back",
    "building sites refused beside a town hall",
    "building sites refused on a lane to a gold mine",
    "building sites refused on a lane to the trees",
    "building sites refused between two buildings",
    "building sites refused that would cut the base in two",
];

/// The units as the site check last saw them, with the cycle and the unit count then. The site search
/// asks about many sites in one go, and a copy of every unit for each would be slow.
static SITE_UNITS: Mutex<(u32, usize, Vec<Unit>)> = Mutex::new((0, 0, Vec::new()));

/// In a tile's flags, what land units cannot walk over: rock and trees, water, a building, walls.
const TILE_NO_WALKING: u16 = 0x80 | 0x40 | TILE_BUILDING | 0x4 | 0x8;

/// What `SiteCheck` answers for a site this plugin refuses: "something is in the way", one of the
/// game's own answers. 0 is "allowed".
const SITE_IN_THE_WAY: i32 = 2;

/// In a tile's flags: a computer wants to build here, so its site search skips the tile. The
/// player's own placement does not look at it.
const TILE_CLAIMED: u16 = 0x400;
/// In a tile's flags: a building stands on it.
const TILE_BUILDING: u16 = 0x800;
/// Gold mines are looked at every this many cycles.
const MINES_EVERY: u32 = 8;
/// The tiles this plugin marked claimed in this match, by index, in order.
static MARKED: Mutex<Vec<u32>> = Mutex::new(Vec::new());

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

fn host() -> Option<&'static W2rHost> {
    unsafe { HOST.load(Ordering::Acquire).as_ref() }
}

fn s(text: &str) -> W2rStr {
    W2rStr { ptr: text.as_ptr().cast(), len: text.len() as u32 }
}

/// Every line goes to the loader's log, as other plugins' do; the loader decides which levels show.
fn log(level: u32, msg: &str) {
    if let Some(h) = host() {
        unsafe { (h.log)(h.token, level, s(msg)) };
    }
}

fn handle_of(name: &str) -> Option<W2rHandle> {
    let h = host()?;
    let mut handle = 0;
    (unsafe { (h.symbol_lookup)(h.token, s(name), &mut handle) } == W2R_OK).then_some(handle)
}

fn lookup(name: &str) -> Option<usize> {
    let h = host()?;
    let handle = handle_of(name)?;
    let mut addr = 0usize;
    (unsafe { (h.symbol_address)(h.token, handle, &mut addr) } == W2R_OK && addr != 0).then_some(addr)
}

fn resolve() -> Result<Game, &'static str> {
    let at = |name: &'static str| lookup(name).ok_or(name);
    Ok(Game {
        units: at("UnitArrayPtr")? as _,
        unit_count: at("UnitCount")? as _,
        type_flags: at("UnitTypeFlags")? as _,
        footprint: at("UnitTypeFootprint")? as _,
        stance: at("DiplomacyStance")? as _,
        owner: at("PlayerOwner")? as _,
        spells: at("PlayerSpellBits")? as _,
        mana_cost: at("SpellManaCost")? as _,
        order_handlers: at("OrderHandlers")? as _,
        order_current: at("OrderCurrent")? as _,
        networked: at("NetworkedMatch")? as _,
        lobby_slots: at("MpLobbySlots")? as _,
        countdown: at("MpLobbyCountdownActive")? as _,
        game_seed: at("GameSeed")? as _,
        map_side: at("MapSide")? as _,
        tile_kinds: at("TileKindPtr")? as _,
        tile_flags: lookup("TileFlagsPtr").map(|a| a as _),
        cycle: at("SimCycle")? as _,
        // SAFETY: the loader publishes these names with these shapes.
        enemy_search: unsafe { core::mem::transmute::<usize, SearchFn>(at("AiEnemySearch")?) },
        unit_order: unsafe { core::mem::transmute::<usize, UnitOrderFn>(at("UnitOrder")?) },
        order_set: unsafe { core::mem::transmute::<usize, OrderSetFn>(at("OrderSet")?) },
    })
}

unsafe fn byte(unit: *const u8, at: usize) -> u8 {
    unsafe { unit.add(at).read() }
}

unsafe fn word(unit: *const u8, at: usize) -> u16 {
    unsafe { unit.add(at).cast::<u16>().read_unaligned() }
}

impl Game {
    /// The unit array and how many units it holds; none outside a match.
    fn array(&self) -> (*mut u8, usize) {
        let (base, n) = unsafe { (self.units.read(), self.unit_count.read() as usize) };
        if base.is_null() || n > MOST_UNITS { (base, 0) } else { (base, n) }
    }

    unsafe fn unit(&self, p: *const u8) -> Unit {
        unsafe {
            let kind = byte(p, UNIT_KIND);
            let size = self.footprint.add(usize::from(kind) * 2);
            Unit {
                x: word(p, UNIT_X).into(),
                y: word(p, UNIT_Y).into(),
                w: i32::from(size.read()).clamp(1, 8),
                h: i32::from(size.add(1).read()).clamp(1, 8),
                kind,
                owner: byte(p, UNIT_OWNER),
                state: byte(p, UNIT_STATE),
                marks: word(p, UNIT_MARKS),
                // An order just given waits in the next-order byte until the unit takes it up.
                order: match byte(p, UNIT_NEXT_ORDER) {
                    next @ (model::ORDER_EXPLODE
                    | model::ORDER_RUNES
                    | model::ORDER_RAISE_DEAD
                    | model::ORDER_HIDE
                    | model::ORDER_MAGE_AREA
                    | model::ORDER_KNIGHT_AREA
                    | model::ORDER_FIREBALL
                    | model::ORDER_DEMOLISH
                    | model::ORDER_DEMOLISH_AT
                    | model::ORDER_CRITTER
                    | model::ORDER_COIL
                    | model::ORDER_WHIRLWIND
                    | model::ORDER_HASTE
                    | model::ORDER_ARMOUR) => next,
                    _ => byte(p, UNIT_ORDER),
                },
                order_x: word(p, UNIT_ORDER_X).into(),
                order_y: word(p, UNIT_ORDER_Y).into(),
                type_flags: self.type_flags.add(kind.into()).read(),
                timer: word(p, UNIT_TIMER),
                mana: byte(p, UNIT_MANA),
                armour: word(p, UNIT_ARMOUR),
                haste: word(p, UNIT_HASTE),
                load: byte(p, UNIT_LOAD),
                moving: byte(p, UNIT_ANIMATION) == ANIMATION_MOVING,
                goal: byte(p, UNIT_GOAL),
                goal_flags: byte(p, UNIT_GOAL_FLAGS),
            }
        }
    }

    fn snapshot(&self) -> Vec<Unit> {
        let (base, n) = self.array();
        (0..n).map(|i| unsafe { self.unit(base.add(i * UNIT_SIZE)) }).collect()
    }

    fn stance(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.stance, 256) }
    }

    fn is_computer(&self, owner: u8) -> bool {
        owner < model::PLAYERS && unsafe { self.owner.add(owner.into()).read() } == OWNER_COMPUTER
    }

    fn can_cast(&self, unit: *const u8, owner: u8, spell: u32, order: u8) -> bool {
        unsafe {
            self.spells.add(owner.into()).read() & spell != 0
                && u16::from(byte(unit, UNIT_MANA)) >= self.mana_cost.add(order.into()).read()
        }
    }

    /// Sends `unit` to cast `order` at a tile, or on `target` unless it is null, as the game's own
    /// spell choice does. Whether the unit took the order.
    unsafe fn cast_at(&self, unit: *mut u8, order: u8, x: i32, y: i32, target: *mut u8) -> bool {
        unsafe {
            let handler = self.order_handlers.add(order.into()).read();
            if handler.is_null() {
                return false;
            }
            self.order_current.write(order.into());
            (self.unit_order)(unit, x, y, target.cast(), handler);
            self.order_current.write(0);
            byte(unit, UNIT_NEXT_ORDER) == order || byte(unit, UNIT_ORDER) == order
        }
    }

    /// Gives `unit` an order as the game gives its own, at a tile or on `target` unless it is
    /// null. Whether the unit took it.
    unsafe fn order(&self, unit: *mut u8, order: u8, x: i32, y: i32, target: *mut u8) -> bool {
        unsafe {
            let handler = self.order_handlers.add(order.into()).read();
            if handler.is_null() {
                return false;
            }
            (self.unit_order)(unit, x, y, target.cast(), handler);
            byte(unit, UNIT_NEXT_ORDER) == order || byte(unit, UNIT_ORDER) == order
        }
    }

    /// The net slots of the human seats, one bit each; none when a seat makes no sense.
    fn human_seats(&self) -> Option<u8> {
        let mut seats = 0u8;
        for i in 0..usize::from(model::PLAYERS) {
            let seat = unsafe { self.lobby_slots.add(i * LOBBY_SLOT_STRIDE) };
            if unsafe { seat.add(LOBBY_SLOT_KIND).read() } != LOBBY_SLOT_HUMAN {
                continue;
            }
            let net = unsafe { seat.add(LOBBY_SLOT_NET).cast::<u32>().read_unaligned() };
            let bit = 1u8.checked_shl(net)?;
            if seats & bit != 0 {
                return None;
            }
            seats |= bit;
        }
        Some(seats)
    }

    /// Whether the plugin acts in this match, settled once, when the match first asks.
    fn acts(&self) -> bool {
        match DECISION.load(Ordering::Acquire) {
            ON => return true,
            OFF => return false,
            _ => {}
        }
        let (seats, agreed) = *locked(&SEATS);
        let seed = unsafe { self.game_seed.read() };
        let build = BUILD.get().copied().flatten();
        let replay = REPLAY.load(Ordering::Acquire);
        let note = locked(&NOTES).0.iter().rev().find(|n| n.seed == seed).copied().filter(|_| replay);
        let m = Match {
            networked: unsafe { self.networked.read() } != 0,
            replay,
            extension: EXTENSION_ON.load(Ordering::Acquire),
            seats,
            agreed,
            noted: note.map(|n| n.on),
        };
        let (on, why) = model::verdict(m);
        DECISION.store(if on { ON } else { OFF }, Ordering::Release);
        log(W2R_LOG_INFO, why);
        log(W2R_LOG_DEBUG, &format!("{why} (game {seed:08x}, {m:?})"));
        if on && note.is_some_and(|n| Some(n.build) != build) {
            log(W2R_LOG_WARN, "the game was played with another build of this plugin, so its recording may not play back cleanly");
        }
        if m.networked
            && !replay
            && m.extension
            && let Some(build) = build
        {
            let mut notes = locked(&NOTES);
            notes.0.push(Note { seed, on, build });
            let extra = notes.0.len().saturating_sub(MOST_NOTES);
            notes.0.drain(..extra);
            notes.1 = true;
        }
        on
    }

    fn note(&self, what: usize, line: impl Fn() -> String) {
        DONE[what].fetch_add(1, Ordering::Relaxed);
        log(W2R_LOG_DEBUG, &format!("cycle {}: {}", unsafe { self.cycle.read() }, line()));
    }

    /// The array index of a unit the game handed over.
    fn index_of(&self, unit: *const u8) -> Option<usize> {
        let (base, n) = self.array();
        let offset = (unit as usize).checked_sub(base as usize)?;
        (offset % UNIT_SIZE == 0 && offset / UNIT_SIZE < n).then_some(offset / UNIT_SIZE)
    }

    /// An ogre-mage's runes; whether the mage is busy with them.
    fn runes(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        if !model::OGRE_MAGES.contains(&me.kind) || !me.alive() || !self.is_computer(me.owner) {
            return false;
        }
        if me.order == model::ORDER_RUNES {
            return true;
        }
        if !self.can_cast(unit, me.owner, model::SPELL_RUNES, model::ORDER_RUNES) {
            return false;
        }
        let Some(i) = self.index_of(unit) else { return false };
        let units = self.snapshot();
        let now = unsafe { self.cycle.read() };
        let target = model::rune_target(&units, i, self.stance(), &locked(&LAID), now);
        let Some(t) = target.map(|t| units[t]) else { return false };
        let sent = unsafe { self.cast_at(unit, model::ORDER_RUNES, t.x, t.y, core::ptr::null_mut()) };
        if sent {
            locked(&LAID).push(Laid { cycle: now, x: t.x, y: t.y });
            self.note(RUNED, || format!("player {} ogre-mage at {},{} lays runes at {},{}", me.owner, me.x, me.y, t.x, t.y));
        }
        sent
    }

    /// A death knight on its way to raise the dead is left to it.
    fn raising(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        model::DEATH_KNIGHTS.contains(&me.kind) && me.alive() && self.is_computer(me.owner) && me.order == model::ORDER_RAISE_DEAD
    }

    fn raise_dead(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        if !model::DEATH_KNIGHTS.contains(&me.kind)
            || !me.alive()
            || !self.is_computer(me.owner)
            || !self.can_cast(unit, me.owner, model::SPELL_RAISE_DEAD, model::ORDER_RAISE_DEAD)
        {
            return false;
        }
        let Some(i) = self.index_of(unit) else { return false };
        let units = self.snapshot();
        if model::skeletons_full(&units, me.owner) {
            DONE[SKELETONS_FULL].fetch_add(1, Ordering::Relaxed);
            return false;
        }
        let Some(b) = model::body_for(&units, i) else { return false };
        let at = units[b];
        if !unsafe { self.cast_at(unit, model::ORDER_RAISE_DEAD, at.x, at.y, core::ptr::null_mut()) } {
            return false;
        }
        unsafe {
            let marks = self.array().0.add(b * UNIT_SIZE + UNIT_MARKS).cast::<u16>();
            marks.write_unaligned(marks.read_unaligned() | model::BODY_TAKEN);
        }
        self.note(RAISED, || format!("player {} death knight at {},{} raises the dead at {},{}", me.owner, me.x, me.y, at.x, at.y));
        true
    }

    /// The nearest enemy as the game's own spell choice finds it: the unit, every unit, and the
    /// places of the caster and the enemy among them.
    fn facing(&self, unit: *mut u8) -> Option<(*mut u8, Vec<Unit>, usize, usize)> {
        let target = unsafe { (self.enemy_search)(unit) };
        let (me, at) = (self.index_of(unit)?, self.index_of(target)?);
        Some((target, self.snapshot(), me, at))
    }

    /// Casts `order` on the nearest enemy when `fits` says so.
    fn cast_on_nearest(&self, unit: *mut u8, order: u8, what: usize, fits: impl Fn(&[Unit], usize, usize) -> bool) -> Option<*mut u8> {
        let (target, units, me, at) = self.facing(unit)?;
        if !fits(&units, me, at) || !unsafe { self.cast_at(unit, order, 0, 0, target) } {
            return None;
        }
        let (me, t) = (units[me], units[at]);
        self.note(what, || {
            format!("player {} caster {:#04x} at {},{} casts {order:#04x} on {:#04x} at {},{}", me.owner, me.kind, me.x, me.y, t.kind, t.x, t.y)
        });
        Some(target)
    }

    /// A computer's caster with no enemy near keeps its mana.
    fn quiet(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        if !me.alive() || !self.is_computer(me.owner) {
            return false;
        }
        let Some(i) = self.index_of(unit) else { return false };
        let quiet = model::quiet(&self.snapshot(), i, self.stance());
        if quiet {
            DONE[KEPT_QUIET].fetch_add(1, Ordering::Relaxed);
        }
        quiet
    }

    fn area_on_workers(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        model::MAGES.contains(&me.kind)
            && me.alive()
            && me.timer != 0
            && self.is_computer(me.owner)
            && self.can_cast(unit, me.owner, model::SPELL_MAGE_AREA, model::ORDER_MAGE_AREA)
            && self
                .cast_on_nearest(unit, model::ORDER_MAGE_AREA, AREA_WORKERS, |u, me, at| {
                    model::area_on_workers(u, me, at, self.stance())
                })
                .is_some()
    }

    /// A computer's caster that is hidden or wears unholy armour drops its area spell on enemy
    /// workers carrying gold, or on halls; whether it is busy with that.
    fn economy(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        if !me.alive() || !self.is_computer(me.owner) || (me.timer == 0 && me.armour == 0) {
            return false;
        }
        let (order, spell) = if model::MAGES.contains(&me.kind) {
            (model::ORDER_MAGE_AREA, model::SPELL_MAGE_AREA)
        } else if model::DEATH_KNIGHTS.contains(&me.kind) {
            if self.can_cast(unit, me.owner, model::SPELL_KNIGHT_AREA, model::ORDER_KNIGHT_AREA) || me.order == model::ORDER_KNIGHT_AREA {
                (model::ORDER_KNIGHT_AREA, model::SPELL_KNIGHT_AREA)
            } else {
                (model::ORDER_WHIRLWIND, model::SPELL_WHIRLWIND)
            }
        } else {
            return false;
        };
        if me.order == order {
            return true;
        }
        if !self.can_cast(unit, me.owner, spell, order) {
            return false;
        }
        let Some(i) = self.index_of(unit) else { return false };
        let units = self.snapshot();
        let Some(t) = model::economy_target(&units, i, self.stance()).map(|t| units[t]) else { return false };
        if !unsafe { self.cast_at(unit, order, t.x, t.y, core::ptr::null_mut()) } {
            return false;
        }
        self.note(ECONOMY, || {
            format!("player {} caster {:#04x} at {},{} casts {order:#04x} on {:#04x} at {},{}", me.owner, me.kind, me.x, me.y, t.kind, t.x, t.y)
        });
        true
    }

    /// Casts `order` on the unit at `t` in `units`; whether the caster took the order.
    fn cast_on(&self, unit: *mut u8, order: u8, units: &[Unit], t: usize, what: usize, verb: &str) -> bool {
        let target = unsafe { self.array().0.add(t * UNIT_SIZE) };
        if !unsafe { self.cast_at(unit, order, 0, 0, target) } {
            return false;
        }
        let (me, t) = (unsafe { self.unit(unit) }, units[t]);
        self.note(what, || format!("player {} caster {:#04x} at {},{} {verb} {:#04x} at {},{}", me.owner, me.kind, me.x, me.y, t.kind, t.x, t.y));
        true
    }

    /// A mage that can be seen turns an enemy gryphon rider or dragon into a critter; whether it is
    /// busy with that.
    fn flyer_critter(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        if !model::MAGES.contains(&me.kind)
            || !me.alive()
            || !self.is_computer(me.owner)
            || me.timer != 0
            || me.armour != 0
            || !self.can_cast(unit, me.owner, model::SPELL_CRITTER, model::ORDER_CRITTER)
        {
            return false;
        }
        let Some(i) = self.index_of(unit) else { return false };
        let units = self.snapshot();
        model::flyer_to_critter(&units, i, self.stance())
            .is_some_and(|t| self.cast_on(unit, model::ORDER_CRITTER, &units, t, FLYERS_TURNED, "turns into a critter"))
    }

    /// A death knight that can be seen and wears no armour: death coil at a flyer standing still,
    /// haste on an armoured caster, unholy armour on an attacking one; whether it is busy with one.
    fn knight_spells(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        if !model::DEATH_KNIGHTS.contains(&me.kind) || !me.alive() || !self.is_computer(me.owner) || me.timer != 0 || me.armour != 0 {
            return false;
        }
        if matches!(me.order, model::ORDER_COIL | model::ORDER_HASTE | model::ORDER_ARMOUR) {
            return true;
        }
        let Some(i) = self.index_of(unit) else { return false };
        let units = self.snapshot();
        let stance = self.stance();
        if self.can_cast(unit, me.owner, model::SPELL_COIL, model::ORDER_COIL)
            && let Some(t) = model::coil_target(&units, i, stance).map(|t| units[t])
            && unsafe { self.cast_at(unit, model::ORDER_COIL, t.x, t.y, core::ptr::null_mut()) }
        {
            self.note(COILS, || format!("player {} death knight at {},{} casts death coil at {:#04x} at {},{}", me.owner, me.x, me.y, t.kind, t.x, t.y));
            return true;
        }
        if self.can_cast(unit, me.owner, model::SPELL_HASTE, model::ORDER_HASTE)
            && model::haste_target(&units, i, stance).is_some_and(|t| self.cast_on(unit, model::ORDER_HASTE, &units, t, HASTED, "hastes"))
        {
            return true;
        }
        self.can_cast(unit, me.owner, model::SPELL_ARMOUR, model::ORDER_ARMOUR)
            && model::armour_target(&units, i, stance).is_some_and(|t| self.cast_on(unit, model::ORDER_ARMOUR, &units, t, ARMOURED, "armours"))
    }

    /// Whether a unit is a computer's mage that cannot be seen. It casts nothing but its area
    /// spell, on workers and halls, and otherwise keeps its mana.
    fn hidden_mage(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        model::MAGES.contains(&me.kind) && me.alive() && me.timer != 0 && self.is_computer(me.owner)
    }

    /// Hides a mage or death knight near a mage; whether the mage is busy with it.
    fn hide(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        if !model::MAGES.contains(&me.kind)
            || !me.alive()
            || !self.is_computer(me.owner)
            || !self.can_cast(unit, me.owner, model::SPELL_HIDE, model::ORDER_HIDE)
        {
            return false;
        }
        if me.order == model::ORDER_HIDE {
            return true;
        }
        let Some(i) = self.index_of(unit) else { return false };
        let units = self.snapshot();
        // The game's first choice goes before this one, too.
        if self.can_cast(unit, me.owner, model::SPELL_CRITTER, model::ORDER_CRITTER) && model::critter_near(&units, i, self.stance()) {
            return false;
        }
        let Some(t) = model::hide_target(&units, i, self.stance()) else { return false };
        let target = unsafe { self.array().0.add(t * UNIT_SIZE) };
        if !unsafe { self.cast_at(unit, model::ORDER_HIDE, 0, 0, target) } {
            return false;
        }
        let t = units[t];
        self.note(HIDDEN, || format!("player {} mage at {},{} hides {:#04x} at {},{}", me.owner, me.x, me.y, t.kind, t.x, t.y));
        true
    }

    /// Warships that go back and forth between their harbour and the oil roam the map instead.
    fn roam(&self) {
        let (base, n) = self.array();
        for i in 0..n {
            let p = unsafe { base.add(i * UNIT_SIZE) };
            let (goal, state, owner) = unsafe { (byte(p, UNIT_GOAL), byte(p, UNIT_STATE), byte(p, UNIT_OWNER)) };
            if goal == model::GOAL_OIL_PATROL && state & 0xf == 0 && self.is_computer(owner) {
                unsafe { p.add(UNIT_GOAL).write(model::GOAL_ROAM) };
                self.note(ROAMING, || format!("player {owner} warship {:#04x} roams", unsafe { byte(p, UNIT_KIND) }));
            }
        }
    }

    /// A mage's area spell needs its cost here, a death knight's three times that, as in the game.
    fn area_on_building(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        let (order, spell, times) = if model::MAGES.contains(&me.kind) {
            (model::ORDER_MAGE_AREA, model::SPELL_MAGE_AREA, 1)
        } else if model::DEATH_KNIGHTS.contains(&me.kind) {
            (model::ORDER_KNIGHT_AREA, model::SPELL_KNIGHT_AREA, 3)
        } else {
            return false;
        };
        me.alive()
            && self.is_computer(me.owner)
            && self.can_cast(unit, me.owner, spell, order)
            && u16::from(unsafe { byte(unit, UNIT_MANA) }) >= times * unsafe { self.mana_cost.add(order.into()).read() }
            && self
                .cast_on_nearest(unit, order, AREA_BUILDINGS, |u, me, at| model::area_on_building(&u[me], &u[at], self.stance()))
                .is_some()
    }

    /// A mage's fireball; whether the mage is busy with it. The game's first choice, turning an
    /// enemy into a critter, goes before it when the mage can do that.
    fn fireball(&self, unit: *mut u8) -> bool {
        let me = unsafe { self.unit(unit) };
        if !model::MAGES.contains(&me.kind)
            || !me.alive()
            || !self.is_computer(me.owner)
            || !self.can_cast(unit, me.owner, model::SPELL_FIREBALL, model::ORDER_FIREBALL)
        {
            return false;
        }
        if me.order == model::ORDER_FIREBALL {
            return true;
        }
        let Some(i) = self.index_of(unit) else { return false };
        let units = self.snapshot();
        if self.can_cast(unit, me.owner, model::SPELL_CRITTER, model::ORDER_CRITTER) && model::critter_near(&units, i, self.stance()) {
            return false;
        }
        let Some(t) = model::fireball_target(&units, i, self.stance()) else { return false };
        let target = unsafe { self.array().0.add(t * UNIT_SIZE) };
        if !unsafe { self.cast_at(unit, model::ORDER_FIREBALL, 0, 0, target) } {
            return false;
        }
        let t = units[t];
        self.note(FIREBALLS, || format!("player {} mage at {},{} throws a fireball at {:#04x} at {},{}", me.owner, me.x, me.y, t.kind, t.x, t.y));
        true
    }

    /// What kind of ground a tile is on: the game's number for one stretch of land or water.
    fn ground(&self, x: i32, y: i32) -> Option<u16> {
        let side = i32::from(unsafe { self.map_side.read() });
        let kinds = unsafe { self.tile_kinds.read() };
        ((0..side).contains(&x) && (0..side).contains(&y) && !kinds.is_null())
            .then(|| unsafe { kinds.add((y * side + x) as usize).read() })
    }

    /// The units of a computer player that are attacking now.
    fn attacking(&self, player: u8) -> Vec<bool> {
        self.snapshot().iter().map(|u| u.alive() && u.owner == player && u.goal == model::GOAL_ATTACK).collect()
    }

    /// Sends idle casters and sappers along with the land units that were just sent to attack. They
    /// get what the game gives a unit that can walk there: the same post and the attack goal. Those
    /// that would have to cross water stay.
    fn send_along(&self, player: u8, before: &[bool]) {
        let units = self.snapshot();
        let (base, _) = self.array();
        let post_of = |i: usize| unsafe { base.add(i * UNIT_SIZE + UNIT_POST).cast::<u32>().read_unaligned() };
        let leader = units.iter().enumerate().find(|(i, u)| {
            u.alive()
                && u.owner == player
                && u.goal == model::GOAL_ATTACK
                && before.get(*i) != Some(&true)
                && u.type_flags & model::LAND != 0
                && u.goal_flags & CROSSES_WATER == 0
        });
        let Some((leader, _)) = leader else { return };
        let post = post_of(leader);
        let Some(there) = self.ground((post & 0xffff) as i32, (post >> 16) as i32) else { return };
        for (i, u) in units.iter().enumerate() {
            if !model::joins_attack(&units, i, player) || self.ground(u.x, u.y) != Some(there) {
                continue;
            }
            unsafe {
                let p = base.add(i * UNIT_SIZE);
                p.add(UNIT_POST).cast::<u32>().write_unaligned(post);
                p.add(UNIT_GOAL).write(model::GOAL_ATTACK);
            }
            let what = if model::SAPPERS.contains(&u.kind) { SENT_SAPPERS } else { SENT_CASTERS };
            self.note(what, || {
                format!("player {player} unit {:#04x} at {},{} goes along to {},{}", u.kind, u.x, u.y, post & 0xffff, post >> 16)
            });
        }
    }

    /// A caster a computer just trained starts with more mana.
    fn trained(&self, unit: *mut u8) {
        if self.index_of(unit).is_none() {
            return;
        }
        let me = unsafe { self.unit(unit) };
        if me.type_flags & model::CASTER == 0 || !self.is_computer(me.owner) {
            return;
        }
        let mana = unsafe { byte(unit, UNIT_MANA) };
        if mana < model::TRAINED_MANA {
            unsafe { unit.add(UNIT_MANA).write(model::TRAINED_MANA) };
            self.note(TRAINED, || format!("player {} caster {:#04x} starts with {} mana, not {mana}", me.owner, me.kind, model::TRAINED_MANA));
        }
    }

    /// D1: marks the tiles around gold mines with a computer's town hall near as claimed, so the
    /// computer builds nothing against the mine, and gives back the tiles it marked once no hall is near.
    /// Tiles the game itself claimed are never touched.
    fn keep_mines_clear(&self) {
        let Some(flags) = self.tile_flags else { return };
        if unsafe { self.cycle.read() } % MINES_EVERY != 0 {
            return;
        }
        let flags = unsafe { flags.read() };
        let side = i32::from(unsafe { self.map_side.read() });
        if flags.is_null() || !(1..=1024).contains(&side) {
            return;
        }
        let units = self.snapshot();
        let wanted: Vec<u32> =
            model::mine_clear_tiles(&units, side, |p| self.is_computer(p)).into_iter().map(|(x, y)| (y * side + x) as u32).collect();
        let mut marked = locked(&MARKED);
        let at = |i: u32| unsafe { flags.add(i as usize) };
        let (mut freed, mut claimed) = (0, 0);
        marked.retain(|&i| {
            if wanted.binary_search(&i).is_ok() {
                return true;
            }
            unsafe { at(i).write(at(i).read() & !TILE_CLAIMED) };
            freed += 1;
            false
        });
        for &i in &wanted {
            let f = unsafe { at(i).read() };
            if f & (TILE_CLAIMED | TILE_BUILDING) == 0 {
                unsafe { at(i).write(f | TILE_CLAIMED) };
                if let Err(k) = marked.binary_search(&i) {
                    marked.insert(k, i);
                    claimed += 1;
                }
            }
        }
        drop(marked);
        if claimed != 0 {
            self.note(MINE_TILES, || format!("{claimed} tiles around gold mines kept clear"));
            DONE[MINE_TILES].fetch_add(claimed - 1, Ordering::Relaxed);
        }
        if freed != 0 {
            self.note(MINE_TILES_FREED, || format!("{freed} tiles around gold mines given back, no hall near"));
            DONE[MINE_TILES_FREED].fetch_add(freed - 1, Ordering::Relaxed);
        }
    }

    /// Whether a computer's worker should not put a building of `kind` at `x`,`y`, where the game's
    /// own check allows it. Counted by rule; each try is not logged, as the site search makes many.
    fn site_refused(&self, worker: *const u8, x: i32, y: i32, kind: u8) -> bool {
        let (owner, who) = unsafe { (byte(worker, UNIT_OWNER), byte(worker, UNIT_KIND)) };
        if !self.is_computer(owner) || !model::WORKERS.contains(&who) {
            return false;
        }
        let size = unsafe { self.footprint.add(usize::from(kind) * 2) };
        let (w, h) = unsafe { (i32::from(size.read()).clamp(1, 8), i32::from(size.add(1).read()).clamp(1, 8)) };
        let now = (unsafe { self.cycle.read() }, self.array().1);
        let mut seen = locked(&SITE_UNITS);
        if (seen.0, seen.1) != now || seen.2.is_empty() {
            *seen = (now.0, now.1, self.snapshot());
        }
        let units = &seen.2;
        let site = Unit { x, y, w, h, kind, type_flags: model::BUILDING, ..unsafe { self.unit(worker) } };
        let side = i32::from(unsafe { self.map_side.read() });
        let grid = || {
            let (gx, gy, gw, gh) = model::base_window(units, owner, &site, side)?;
            let flags = unsafe { self.tile_flags?.read() };
            if flags.is_null() || !(1..=1024).contains(&side) {
                return None;
            }
            let open = (gy..gy + gh)
                .flat_map(|ty| (gx..gx + gw).map(move |tx| (ty * side + tx) as usize))
                .map(|i| unsafe { flags.add(i).read() } & TILE_NO_WALKING == 0)
                .collect();
            Some(model::Grid { x: gx, y: gy, w: gw, h: gh, open })
        };
        let why = model::site_refused(units, owner, &site, grid);
        if let Some(why) = why {
            let what = match why {
                model::Refused::HallDoor => SITE_HALL_DOOR,
                model::Refused::MineLane => SITE_MINE_LANE,
                model::Refused::WoodLane => SITE_WOOD_LANE,
                model::Refused::Wall => SITE_WALL,
                model::Refused::Split => SITE_SPLIT,
            };
            DONE[what].fetch_add(1, Ordering::Relaxed);
        }
        why.is_some()
    }

    fn sappers(&self) {
        let (base, n) = self.array();
        let waiting = |i: usize| unsafe {
            let p = base.add(i * UNIT_SIZE);
            model::SAPPERS.contains(&byte(p, UNIT_KIND)) && byte(p, UNIT_STATE) & 0xf == 0 && self.is_computer(byte(p, UNIT_OWNER))
        };
        if !(0..n).any(waiting) {
            return;
        }
        let units = self.snapshot();
        for i in (0..n).filter(|&i| waiting(i)) {
            let p = unsafe { base.add(i * UNIT_SIZE) };
            let me = units[i];
            if !model::should_explode(&units, i, self.stance()) {
                let aimed = unsafe { p.add(UNIT_ORDER_TARGET).cast::<*const u8>().read_unaligned() };
                let aimed = if aimed.is_null() { None } else { self.index_of(aimed) };
                if model::chase_over(&units, i, aimed) {
                    if unsafe { self.order(p, model::ORDER_STOP, me.x, me.y, core::ptr::null_mut()) } {
                        self.note(CHASE_OVER, || format!("player {} sapper at {},{} stops: its target died", me.owner, me.x, me.y));
                    }
                } else if let Some(t) = model::hunt_target(&units, i, self.stance()) {
                    let target = unsafe { base.add(t * UNIT_SIZE) };
                    let at = units[t];
                    if unsafe { self.order(p, model::ORDER_DEMOLISH, at.x, at.y, target) } {
                        self.note(HUNTED, || {
                            format!("player {} sapper at {},{} goes after {:#04x} at {},{}", me.owner, me.x, me.y, at.kind, at.x, at.y)
                        });
                    }
                }
                continue;
            }
            // Its own tile as the destination, and no target, so nothing is left of its last order.
            unsafe { (self.unit_order)(p, me.x, me.y, core::ptr::null_mut(), explode as *mut c_void) };
            if unsafe { byte(p, UNIT_NEXT_ORDER) } == model::ORDER_EXPLODE {
                self.note(EXPLODED, || format!("player {} sapper at {},{} blows up", me.owner, me.x, me.y));
            }
        }
    }
}

/// The order handler for a sapper, called by the game's `UnitOrder` once the destination is set.
unsafe extern "C" fn explode(unit: *mut u8) {
    if let Some(g) = GAME.get() {
        unsafe { (g.order_set)(unit, model::ORDER_EXPLODE.into()) };
    }
}

/// Runs `f` with the game when the plugin acts in this match; a panic counts as "did nothing".
fn acting(f: impl FnOnce(&Game) -> bool) -> bool {
    catch_unwind(AssertUnwindSafe(|| GAME.get().is_some_and(|g| g.acts() && f(g)))).unwrap_or(false)
}

unsafe extern "C" fn cast_detour(unit: *mut u8) -> i32 {
    if !unit.is_null() {
        if acting(|g| g.raising(unit)) {
            return 1;
        }
        if acting(|g| g.quiet(unit)) {
            return 0;
        }
        if acting(|g| g.runes(unit) || g.economy(unit) || g.area_on_workers(unit)) {
            return 1;
        }
        if acting(|g| g.hidden_mage(unit)) {
            return 0;
        }
        if acting(|g| g.flyer_critter(unit) || g.knight_spells(unit) || g.fireball(unit) || g.hide(unit)) {
            return 1;
        }
    }
    let original = ORIGINAL_CAST.load(Ordering::Acquire);
    if original == 0 {
        return 0;
    }
    let original: CastFn = unsafe { core::mem::transmute(original) };
    let cast = unsafe { original(unit) };
    if cast != 0 {
        DONE[STOCK].fetch_add(1, Ordering::Relaxed);
        return cast;
    }
    i32::from(!unit.is_null() && acting(|g| g.raise_dead(unit) || g.area_on_building(unit)))
}

unsafe extern "C" fn launch_detour(player: i32) -> i32 {
    let original = ORIGINAL_LAUNCH.load(Ordering::Acquire);
    if original == 0 {
        return 0;
    }
    let mut before = None;
    let who = player as u8;
    acting(|g| {
        before = g.is_computer(who).then(|| g.attacking(who));
        true
    });
    let original: LaunchFn = unsafe { core::mem::transmute(original) };
    let result = unsafe { original(player) };
    if let Some(before) = before {
        acting(|g| {
            g.send_along(who, &before);
            true
        });
    }
    result
}

unsafe extern "C" fn place_detour(x: u32, y: u32, kind: u32, owner: u32, footprint: *const c_void) -> *mut u8 {
    let original = ORIGINAL_PLACE.load(Ordering::Acquire);
    if original == 0 {
        return core::ptr::null_mut();
    }
    let original: PlaceFn = unsafe { core::mem::transmute(original) };
    let unit = unsafe { original(x, y, kind, owner, footprint) };
    if !unit.is_null() {
        acting(|g| {
            g.trained(unit);
            true
        });
    }
    unit
}

/// The post of a land unit a computer just got: where the unit is.
unsafe extern "C" fn post_detour(unit: *mut u8, post: *mut u32) {
    if IN_STEP.load(Ordering::Acquire) && !unit.is_null() && !post.is_null() {
        let stays = acting(|g| {
            let me = unsafe { g.unit(unit) };
            let stays = g.is_computer(me.owner);
            if stays {
                g.note(STAYED, || format!("player {} new unit {:#04x} stays at {},{}", me.owner, me.kind, me.x, me.y));
            }
            stays
        });
        if stays {
            unsafe { post.write_unaligned(unit.add(UNIT_X).cast::<u32>().read_unaligned()) };
            return;
        }
    }
    let original = ORIGINAL_POST.load(Ordering::Acquire);
    if original != 0 {
        let original: PostFn = unsafe { core::mem::transmute(original) };
        unsafe { original(unit, post) };
    }
}

unsafe extern "C" fn pass_detour() {
    acting(|g| {
        g.roam();
        true
    });
    let original = ORIGINAL_PASS.load(Ordering::Acquire);
    if original != 0 {
        let original: StepFn = unsafe { core::mem::transmute(original) };
        unsafe { original() };
    }
}

unsafe extern "C" fn create_detour(x: u32, y: u32, kind: u32, owner: u32) -> *mut u8 {
    let original = ORIGINAL_CREATE.load(Ordering::Acquire);
    if original == 0 {
        return core::ptr::null_mut();
    }
    let original: CreateFn = unsafe { core::mem::transmute(original) };
    let unit = unsafe { original(x, y, kind, owner) };
    let place = ORIGINAL_PLACE.load(Ordering::Acquire);
    // Only the raising of the dead makes skeletons during a match.
    if !unit.is_null()
        || kind != u32::from(model::SKELETON)
        || place == 0
        || !IN_STEP.load(Ordering::Acquire)
        || PLACING.swap(true, Ordering::AcqRel)
    {
        return unit;
    }
    let mut unit = core::ptr::null_mut();
    acting(|g| {
        if g.is_computer(owner as u8) {
            let place: PlaceFn = unsafe { core::mem::transmute(place) };
            let size = unsafe { g.footprint.add(kind as usize * 2) };
            unit = unsafe { place(x / 32, y / 32, kind, owner, size.cast()) };
            if !unit.is_null() {
                g.note(MOVED_OVER, || format!("player {owner} skeleton for {},{} put on a free tile", x / 32, y / 32));
            }
        }
        true
    });
    PLACING.store(false, Ordering::Release);
    unit
}

unsafe extern "C" fn frame_detour() {
    let _ = catch_unwind(|| {
        if MAIN_THREAD.load(Ordering::Acquire) == unsafe { GetCurrentThreadId() } {
            catch_up();
            talk();
            save_notes();
        }
    });
    let original = ORIGINAL_FRAME.load(Ordering::Acquire);
    if original != 0 {
        let original: StepFn = unsafe { core::mem::transmute(original) };
        unsafe { original() };
    }
}

// ---- the lobby ---------------------------------------------------------------------------

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentThreadId() -> u32;
    fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut *mut c_void) -> i32;
    fn GetModuleFileNameW(module: *mut c_void, name: *mut u16, size: u32) -> u32;
}

/// The fingerprint of the file this code was loaded from.
fn own_build() -> Option<u128> {
    const FROM_ADDRESS: u32 = 4;
    const UNCHANGED_REFCOUNT: u32 = 2;
    let mut module = core::ptr::null_mut();
    let mut name = vec![0u16; 32 * 1024];
    let len = unsafe {
        if GetModuleHandleExW(FROM_ADDRESS | UNCHANGED_REFCOUNT, own_build as *const u16, &mut module) == 0 {
            return None;
        }
        GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32) as usize
    };
    if len == 0 || len >= name.len() {
        return None;
    }
    let path: std::ffi::OsString = std::os::windows::ffi::OsStringExt::from_wide(&name[..len]);
    Some(lobby::fingerprint(&std::fs::read(path).ok()?))
}

/// Brings the lobby up to date with what happened in it, in the order it happened.
fn catch_up() {
    let news = std::mem::take(&mut *locked(&NEWS));
    let mut lobby = locked(&LOBBY);
    let Some(lobby) = lobby.as_mut() else { return };
    for (at, n) in news {
        match n {
            News::Enter => lobby.enter(),
            News::Leave => lobby.leave(),
            News::PlayerLeft(slot) => lobby.player_left(slot),
            News::Message(from, m) => lobby.heard(at, from, m),
        }
    }
}

/// Says what is due in the lobby.
fn talk() {
    let (Some(h), Some(g)) = (host(), GAME.get()) else { return };
    let mut lobby = locked(&LOBBY);
    let Some(lobby) = lobby.as_mut() else { return };
    let before = lobby.agreed();
    let countdown = unsafe { g.countdown.read() } != 0;
    lobby.tick(now_ms(), countdown, |to, m| {
        let bytes = m.encode();
        let slot = match to {
            To::Host => lobby::HOST_SLOT,
            To::Everyone => W2R_SLOT_ALL,
        };
        let buf = W2rBuf { ptr: bytes.as_ptr(), len: bytes.len() as u32 };
        unsafe { (h.peer_send)(h.token, slot, buf) == W2R_OK }
    });
    if lobby.agreed() != before {
        log(W2R_LOG_DEBUG, &format!("lobby: told net slots {:#010b} run this build", lobby.agreed().unwrap_or(0)));
    }
}

// ---- the notes file ----------------------------------------------------------------------

fn load_notes(h: &W2rHost) {
    let mut file = 0;
    if unsafe { (h.data_open)(h.token, s(NOTES_FILE), W2R_FILE_READ, &mut file) } != W2R_OK {
        return;
    }
    let mut text = Vec::new();
    let mut part = [0u8; 4096];
    loop {
        let mut n = 0;
        let status = unsafe { (h.data_read)(h.token, file, part.as_mut_ptr().cast(), part.len() as u32, &mut n) };
        if status != W2R_OK || n == 0 {
            break;
        }
        text.extend_from_slice(&part[..(n as usize).min(part.len())]);
    }
    unsafe { (h.data_close)(h.token, file) };
    locked(&NOTES).0 = String::from_utf8_lossy(&text).lines().filter_map(Note::read).collect();
}

/// Writes the notes when there is a new one.
fn save_notes() {
    let mut notes = locked(&NOTES);
    let Some(h) = host().filter(|_| notes.1) else { return };
    notes.1 = false;
    let text: String = notes.0.iter().map(Note::line).collect();
    let mut file = 0;
    let mut status = unsafe { (h.data_open)(h.token, s(NOTES_FILE), W2R_FILE_WRITE, &mut file) };
    if status == W2R_OK {
        for part in text.as_bytes().chunks(32 * 1024) {
            status = unsafe { (h.data_write)(h.token, file, part.as_ptr().cast(), part.len() as u32) };
            if status != W2R_OK {
                break;
            }
        }
        unsafe { (h.data_close)(h.token, file) };
    }
    if status != W2R_OK {
        log(W2R_LOG_WARN, &format!("{NOTES_FILE} not written ({status}); a recording of this game is taken to have had the plugin on"));
    }
}

/// The game's check of a building site, for the player's placement and the computer's site search
/// alike: 0 when the building may go there. Only a "yes" for a computer's worker is ever turned into a "no".
unsafe extern "C" fn site_detour(unit: *mut u8, x: i32, y: i32, kind: i32) -> i32 {
    let original = ORIGINAL_SITE.load(Ordering::Acquire);
    if original == 0 {
        return SITE_IN_THE_WAY;
    }
    let original: SiteFn = unsafe { core::mem::transmute(original) };
    let answer = unsafe { original(unit, x, y, kind) };
    // The game reads only the low half of each place, signed.
    let (x, y) = (i32::from(x as i16), i32::from(y as i16));
    if answer == 0 && !unit.is_null() && x >= 0 && y >= 0 && acting(|g| g.site_refused(unit, x, y, kind as u8)) {
        return SITE_IN_THE_WAY;
    }
    answer
}

unsafe extern "C" fn step_detour() {
    acting(|g| {
        progress(unsafe { g.cycle.read() });
        true
    });
    let original = ORIGINAL_STEP.load(Ordering::Acquire);
    if original != 0 {
        let original: StepFn = unsafe { core::mem::transmute(original) };
        IN_STEP.store(acting(|_| true), Ordering::Release);
        unsafe { original() };
        IN_STEP.store(false, Ordering::Release);
    }
    acting(|g| {
        g.sappers();
        g.keep_mines_clear();
        true
    });
}

fn install_hook(symbol: &str, detour: *mut c_void, original: &AtomicUsize) -> Result<(), String> {
    let h = host().ok_or("no host")?;
    let target = handle_of(symbol).ok_or_else(|| format!("{symbol}: unknown symbol"))?;
    // The host fills in the original before the hook goes live (w2r-sdk docs/abi.md).
    let mut hook = 0;
    let status = unsafe { (h.hook_install)(h.token, target, detour, original.as_ptr().cast(), &mut hook) };
    if status != W2R_OK {
        return Err(format!("{symbol}: hook_install returned {status}"));
    }
    HOOKS.lock().unwrap_or_else(|e| e.into_inner()).push(hook);
    Ok(())
}

fn remove_hooks() {
    let handles = std::mem::take(&mut *HOOKS.lock().unwrap_or_else(|e| e.into_inner()));
    if let Some(h) = host() {
        for hook in handles.into_iter().rev() {
            unsafe { (h.hook_remove)(h.token, hook) };
        }
    }
}

/// Asks the loader whether the extension is in force; a loader without the question means no.
fn ask_extension(h: &W2rHost) -> bool {
    let mut active = 0i64;
    h.struct_size >= W2R_HOST_EXTENSION_SIZE
        && unsafe { (h.extension_active)(h.token, s(EXTENSION), &mut active) } == W2R_OK
        && active == 1
}

unsafe extern "C" fn on_load(host: *const W2rHost) -> W2rStatus {
    HOST.store(host.cast_mut(), Ordering::Release);
    let Some(h) = self::host() else { return W2R_E_STATE };
    match resolve() {
        Ok(g) => {
            if g.tile_flags.is_none() {
                log(W2R_LOG_WARN, "symbol TileFlagsPtr not available; gold mines are not kept clear");
            }
            drop(GAME.set(g))
        }
        Err(name) => {
            log(W2R_LOG_ERROR, &format!("symbol {name} not available; the computer plays as it always does"));
            return W2R_E_STATE;
        }
    }
    let build = own_build();
    let _ = BUILD.set(build);
    *locked(&LOBBY) = build.map(Lobby::new);
    load_notes(h);
    // Before the hooks, so no match is played without these being heard.
    for e in [W2R_EVT_MATCH_START, W2R_EVT_MATCH_END, W2R_EVT_GAME_MODE, W2R_EVT_EXTENSIONS, W2R_EVT_SHUTDOWN] {
        let status = unsafe { (h.subscribe)(h.token, e) };
        // Without the replay flag a recording would be taken for single player.
        if status != W2R_OK && e != W2R_EVT_EXTENSIONS {
            log(W2R_LOG_ERROR, &format!("event {e} not available ({status}); the computer plays as it always does"));
            return W2R_E_STATE;
        }
    }
    // Without these the plugin is off in an Arcade game with several human players, and only there.
    let mut lobby_works = build.is_some();
    for e in [W2R_EVT_LOBBY_ENTER, W2R_EVT_LOBBY_LEAVE, W2R_EVT_LOBBY_PLAYER_LEAVE, W2R_EVT_PEER_MESSAGE] {
        lobby_works &= unsafe { (h.subscribe)(h.token, e) } == W2R_OK;
    }
    let hooks = install_hook("AiCast", cast_detour as *mut c_void, &ORIGINAL_CAST)
        .and_then(|()| install_hook("UnitsUpdate", step_detour as *mut c_void, &ORIGINAL_STEP))
        .and_then(|()| install_hook("AiLaunchGroup", launch_detour as *mut c_void, &ORIGINAL_LAUNCH))
        .and_then(|()| install_hook("PlaceTrainedUnit", place_detour as *mut c_void, &ORIGINAL_PLACE))
        .and_then(|()| install_hook("AiChoosePost", post_detour as *mut c_void, &ORIGINAL_POST))
        .and_then(|()| install_hook("AiPassB", pass_detour as *mut c_void, &ORIGINAL_PASS))
        .and_then(|()| install_hook("UnitCreate", create_detour as *mut c_void, &ORIGINAL_CREATE));
    if let Err(e) = hooks {
        remove_hooks();
        log(W2R_LOG_ERROR, &format!("{e}; the computer plays as it always does"));
        return W2R_E_STATE;
    }
    // Without it the computer picks its building sites as the game always does.
    if let Err(e) = install_hook("SiteCheck", site_detour as *mut c_void, &ORIGINAL_SITE) {
        log(W2R_LOG_WARN, &format!("{e}; computers pick their building sites as the game does"));
    }
    if let Err(e) = install_hook("PresentFrame", frame_detour as *mut c_void, &ORIGINAL_FRAME) {
        lobby_works = false;
        log(W2R_LOG_ERROR, &e);
    }
    if !lobby_works {
        // Say nothing at all, so no other machine counts on this one.
        *locked(&LOBBY) = None;
        log(W2R_LOG_WARN, "the lobby check cannot run, so the plugin is off in Arcade games with more than one human player");
    }
    log(W2R_LOG_INFO, "ready: single player, and Arcade games with the extension where every player has this build");
    W2R_OK
}

/// A line in the log about every two minutes of game time while the plugin acts, so a match that
/// is left or closed without a result still shows what it did.
const PROGRESS_EVERY: u32 = 6000;
static LAST_PROGRESS: AtomicU32 = AtomicU32::new(0);

fn progress(cycle: u32) {
    if cycle == 0 || cycle % PROGRESS_EVERY != 0 || LAST_PROGRESS.swap(cycle, Ordering::Relaxed) == cycle {
        return;
    }
    let parts: Vec<String> = DONE
        .iter()
        .zip(DONE_NAMES)
        .map(|(n, what)| (n.load(Ordering::Relaxed), what))
        .filter(|&(n, _)| n != 0)
        .map(|(n, what)| format!("{n} {what}"))
        .collect();
    let done = if parts.is_empty() { "nothing yet".to_string() } else { parts.join(", ") };
    log(W2R_LOG_INFO, &format!("match so far at cycle {cycle}: {done}"));
}

/// Ends the match's count, with a line when the plugin acted in it.
fn summary() {
    let counts = DONE.each_ref().map(|n| n.swap(0, Ordering::Relaxed));
    if DECISION.load(Ordering::Acquire) == ON && counts.iter().any(|&n| n != 0) {
        let parts: Vec<String> = counts.iter().zip(DONE_NAMES).map(|(n, what)| format!("{n} {what}")).collect();
        let line = format!("match so far: {}", parts.join(", "));
        log(W2R_LOG_INFO, &line);
        log(W2R_LOG_DEBUG, &line);
    }
}

fn news(n: News) {
    MAIN_THREAD.store(unsafe { GetCurrentThreadId() }, Ordering::Release);
    locked(&NEWS).push((now_ms(), n));
}

unsafe extern "C" fn on_event(event: *const W2rEvent) {
    let Some(event) = (unsafe { event.as_ref() }) else { return };
    let _ = catch_unwind(AssertUnwindSafe(|| match event.id {
        W2R_EVT_GAME_MODE => {
            if let Some(mode) = unsafe { event.payload.cast::<W2rEvtGameMode>().as_ref() } {
                REPLAY.store(mode.flags & W2R_GAME_MODE_REPLAY != 0, Ordering::Release);
            }
        }
        W2R_EVT_EXTENSIONS => {
            if let Some(h) = host() {
                EXTENSION_ON.store(ask_extension(h), Ordering::Release);
            }
        }
        W2R_EVT_MATCH_START => {
            summary();
            if let Some(h) = host() {
                EXTENSION_ON.store(ask_extension(h), Ordering::Release);
            }
            catch_up();
            let agreed = locked(&LOBBY).as_ref().and_then(Lobby::agreed);
            *locked(&SEATS) = (GAME.get().and_then(Game::human_seats), agreed);
            locked(&LAID).clear();
            // A new map: its tiles carry no marks of ours.
            locked(&MARKED).clear();
            *locked(&SITE_UNITS) = (0, 0, Vec::new());
            LAST_PROGRESS.store(0, Ordering::Relaxed);
            DECISION.store(UNDECIDED, Ordering::Release);
        }
        W2R_EVT_MATCH_END => {
            summary();
        }
        W2R_EVT_LOBBY_ENTER => news(News::Enter),
        W2R_EVT_LOBBY_LEAVE => news(News::Leave),
        W2R_EVT_LOBBY_PLAYER_LEAVE => {
            if let Some(p) = unsafe { event.payload.cast::<W2rEvtPlayer>().as_ref() } {
                news(News::PlayerLeft(p.net_slot));
            }
        }
        W2R_EVT_PEER_MESSAGE => {
            if let Some(m) = unsafe { event.payload.cast::<W2rEvtPeerMessage>().as_ref() }
                && !m.data.ptr.is_null()
                && let Some(message) = lobby::Message::decode(unsafe { core::slice::from_raw_parts(m.data.ptr, m.data.len as usize) })
            {
                news(News::Message(m.net_slot, message));
            }
        }
        W2R_EVT_SHUTDOWN => summary(),
        _ => {}
    }));
}

unsafe extern "C" fn on_ui(ui: *const W2rUi) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(ui) = (unsafe { ui.as_ref() }) else { return };
        let line = |t: &str| unsafe { (ui.label)(ui.ctx, s(t)) };
        line("EXPERIMENTAL: expect rough edges.");
        line("Computer casters use their spells better and join attacks with the sappers,");
        line("and sappers blow up next to enemies.");
        line("On by itself in the campaign and Custom Scenario, and in an Arcade game with");
        line("the Smarter AI extension when every player has this same build of the plugin.");
        line("Off in every other game.");
        line("Ported from Ed Gorod (Mistral)'s AI fix for War2Combat.");

    }));
}

unsafe extern "C" fn on_unload() {
    remove_hooks();
}

static TABLE: W2rPlugin = W2rPlugin {
    struct_size: W2R_PLUGIN_V1_SIZE,
    on_load: Some(on_load),
    on_event: Some(on_event),
    on_ui: Some(on_ui),
    on_unload: Some(on_unload),
};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn w2r_plugin_main(_host: *const W2rHost) -> *const W2rPlugin {
    &TABLE
}
