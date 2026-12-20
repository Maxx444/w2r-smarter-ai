//! The decisions, without the game. Every machine in a match must decide the same, so nothing here
//! depends on a clock, a setting, the local player or a random number: only on the units, in the
//! order of the game's own unit array.

pub const MAGES: [u8; 2] = [0x0a, 0x18];
pub const DEATH_KNIGHTS: [u8; 2] = [0x0b, 0x15];
pub const OGRE_MAGES: [u8; 2] = [0x0d, 0x17];
pub const SAPPERS: [u8; 2] = [0x0e, 0x0f];
pub const DEAD_BODY: u8 = 0x69;
pub const SKELETON: u8 = 0x37;
/// A death knight raises no more dead while its player has this many skeletons.
pub const MOST_SKELETONS: usize = 10;
/// Bit in a unit's `+0x1e` for a unit that was already on the map when the match began.
pub const PLACED_ON_MAP: u8 = 0x20;

/// Stop what you are doing.
pub const ORDER_STOP: u8 = 0x02;
/// A sapper's three ways to blow up: walk to a unit and blow up on it, blow up where it stands,
/// walk to a tile and blow up there.
pub const ORDER_DEMOLISH: u8 = 0x13;
pub const ORDER_EXPLODE: u8 = 0x14;
pub const ORDER_DEMOLISH_AT: u8 = 0x15;
/// The mage's fireball (bit 0x20).
pub const ORDER_FIREBALL: u8 = 0x2b;
/// The mage's area spell (bit 0x200) and the death knight's (bit 0x80000).
/// The mage's spell that hides a unit (bit 0x80). A hidden mage is what the area spell needs.
pub const ORDER_HIDE: u8 = 0x2d;
pub const ORDER_MAGE_AREA: u8 = 0x2f;
pub const ORDER_RAISE_DEAD: u8 = 0x32;
pub const ORDER_RUNES: u8 = 0x37;
pub const ORDER_KNIGHT_AREA: u8 = 0x38;
pub const SPELL_HIDE: u32 = 0x80;
/// Turning an enemy into a critter, the first spell the game tries.
pub const SPELL_CRITTER: u32 = 0x100;
pub const ORDER_CRITTER: u8 = 0x2e;
pub const SPELL_FIREBALL: u32 = 0x20;
pub const SPELL_MAGE_AREA: u32 = 0x200;
pub const SPELL_KNIGHT_AREA: u32 = 0x8_0000;
pub const SPELL_RAISE_DEAD: u32 = 0x2000;
pub const SPELL_RUNES: u32 = 0x4_0000;
/// The new spells of 0.6.0: their learned bits and orders.
pub const SPELL_COIL: u32 = 0x4000;
pub const SPELL_WHIRLWIND: u32 = 0x8000;
pub const SPELL_HASTE: u32 = 0x1_0000;
pub const SPELL_ARMOUR: u32 = 0x2_0000;
pub const ORDER_COIL: u8 = 0x33;
pub const ORDER_WHIRLWIND: u8 = 0x34;
pub const ORDER_HASTE: u8 = 0x35;
pub const ORDER_ARMOUR: u8 = 0x36;

/// Gryphon riders and dragons.
pub const FLYERS: [u8; 2] = [0x2a, 0x2b];
/// Peasants and peons.
pub const WORKERS: [u8; 2] = [0x02, 0x03];
/// Keeps, strongholds, castles and fortresses.
pub const BIG_HALLS: [u8; 4] = [0x58, 0x59, 0x5a, 0x5b];
/// Town halls and great halls.
pub const HALLS: [u8; 2] = [0x4a, 0x4b];
/// In a worker's `+0x75`: it carries something, and what it carries is gold.
pub const CARRIES_GOLD: u8 = 0xa0;

/// Unit type flags.
pub const LAND: u32 = 0x1;
pub const AIR: u32 = 0x2;
pub const BUILDING: u32 = 0x20;
/// A worker or a town hall, as the game's own area spells look for.
pub const WORKER_OR_HALL: u32 = 0x1100;
/// A unit with spells.
pub const CASTER: u32 = 0x2_0000;
/// Both set on what can be turned into a critter.
const LIVING: u32 = 0x808_0000;

/// Bit in a body's `+0x4c` the game sets once a death knight has been sent for it.
pub const BODY_TAKEN: u16 = 0x20;
/// The same for an enemy a mage is about to turn into a critter.
const CRITTER_TAKEN: u16 = 2;

/// How far a death knight looks for bodies and an ogre-mage for enemies, in tiles.
pub const RAISE_REACH: i32 = 8;
pub const RUNE_REACH: i32 = 14;
/// With no enemy this near, a caster keeps its mana.
pub const QUIET_REACH: i32 = 24;
/// A caster goes along with an attack only with this much mana.
pub const JOIN_MANA: u8 = 200;
/// A mage first hides an attacking caster of its side with this much mana, within this many tiles.
pub const HIDE_FIRST_MANA: u8 = 150;
const HIDE_FIRST_REACH: i32 = 12;
/// How far a computer's sapper goes after an enemy.
pub const SAPPER_HUNT: i32 = 12;
/// How far the new spells reach, in tiles.
const FLYER_REACH: i32 = 18;
const ARMOUR_REACH: i32 = 12;
const HASTE_REACH: i32 = 16;
const ECONOMY_REACH: i32 = 50;
/// A death knight armours only casters of its side with this much mana.
pub const ARMOUR_MANA: u8 = 150;
/// How far the game looks around a caster for something to cast on.
const SPELL_REACH: i32 = 15;
/// How near its own side an area spell may land.
const AREA_CLEAR: i32 = 3;
/// Runes are not laid again within 2 tiles of where they were laid in the last 1500 cycles.
const RUNES_KEPT: u32 = 1500;
const RUNES_APART: i32 = 2;
/// The mana a caster trained by a computer starts with.
pub const TRAINED_MANA: u8 = 125;

/// Computer goals, the byte at `+0x5e`: not run by the computer, and attacking.
pub const GOAL_NONE: u8 = 0;
pub const GOAL_ATTACK: u8 = 2;
/// Roaming at random, as flyers do, and a warship's way between its side's harbour and oil.
pub const GOAL_ROAM: u8 = 4;
pub const GOAL_OIL_PATROL: u8 = 6;
/// The flag at `+0x5f` with which the game leaves a unit out of its attacks.
pub const STAYS_HOME: u8 = 2;

/// A gold mine.
pub const GOLD_MINE: u8 = 0x5c;
/// A gold mine is kept clear when a town hall of a computer is within this many tiles of it.
const MINE_HALL_REACH: i32 = 9;
/// How many tiles around such a mine are kept clear.
const MINE_CLEAR: i32 = 3;

/// A worker's order to gather gold or lumber, and where it goes for it.
pub const ORDER_HARVEST: u8 = 0x17;
/// Elven and troll lumber mills.
pub const LUMBER_MILLS: [u8; 2] = [0x4c, 0x4d];
/// Oil platforms, which have a site search of their own.
const OIL_PLATFORMS: [u8; 2] = [0x56, 0x57];
/// A lane is kept between a town hall and each gold mine this near it.
const MINE_LANE_REACH: i32 = 12;
/// And between a town hall or lumber mill and the trees its side cuts this near it.
const WOOD_LANE_REACH: i32 = 20;
/// Lanes are this many tiles wide, half of it doubled: a tile whose centre is within 1.5 tiles of
/// the line between the two centres is on the lane.
const LANE_HALF_WIDTH_X2: i64 = 3;

/// Why a site is refused, in the order the rules are tried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Next to a town hall of its side: a one-tile ring is kept free around halls.
    HallDoor,
    /// On the lane between a town hall and a gold mine.
    MineLane,
    /// On the lane between a town hall or lumber mill and the trees its side cuts.
    WoodLane,
    /// Between two buildings on opposite sides, which makes a wall.
    Wall,
    /// It would cut the base in two: the hall, a mine or a building could no longer be reached.
    Split,
}

/// Farms, which may touch one other farm.
const FARMS: [u8; 2] = [0x3a, 0x3b];
/// The base is looked at in a square this many tiles wide around its town hall.
pub const WINDOW: i32 = 40;
/// A piece of open ground this big or bigger counts as a part of the base.
const PIECE: usize = 8;

/// A square of the map: where it starts, how wide and high it is, and which tiles units can walk on,
/// row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub open: Vec<bool>,
}

impl Grid {
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        ((self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y))
            .then(|| ((y - self.y) * self.w + (x - self.x)) as usize)
    }

    /// The piece of open ground of each tile (0 for none), and each piece's size, with `closed`
    /// tiles taken as built on. Diagonal steps count, as units take them.
    fn pieces(&self, closed: &Unit) -> (Vec<u32>, Vec<usize>) {
        let mut label = vec![0u32; self.open.len()];
        let mut sizes = vec![0usize];
        let shut = |x: i32, y: i32| (closed.x..closed.x + closed.w).contains(&x) && (closed.y..closed.y + closed.h).contains(&y);
        let mut stack = Vec::new();
        for start in 0..self.open.len() {
            let (sx, sy) = (self.x + start as i32 % self.w, self.y + start as i32 / self.w);
            if !self.open[start] || label[start] != 0 || shut(sx, sy) {
                continue;
            }
            let id = sizes.len() as u32;
            sizes.push(0);
            label[start] = id;
            stack.push((sx, sy));
            while let Some((x, y)) = stack.pop() {
                sizes[id as usize] += 1;
                for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if let Some(i) = self.index(nx, ny).filter(|&i| self.open[i] && label[i] == 0 && !shut(nx, ny)) {
                        label[i] = id;
                        stack.push((nx, ny));
                    }
                }
            }
        }
        (label, sizes)
    }
}

/// The square of the base the site belongs to: around the town hall of `owner` nearest it, inside
/// a map `side` tiles wide. None when there is no such hall or the site is not inside it.
pub fn base_window(units: &[Unit], owner: u8, site: &Unit, side: i32) -> Option<(i32, i32, i32, i32)> {
    let hall = units.iter().filter(|u| own_hall(u, owner)).min_by_key(|h| gap(h, site))?;
    let (cx, cy) = (hall.x + hall.w / 2, hall.y + hall.h / 2);
    let (x, y) = ((cx - WINDOW / 2).max(0), (cy - WINDOW / 2).max(0));
    let (w, h) = ((cx + WINDOW / 2).min(side) - x, (cy + WINDOW / 2).min(side) - y);
    let inside = site.x >= x && site.y >= y && site.x + site.w <= x + w && site.y + site.h <= y + h;
    (w > 0 && h > 0 && inside).then_some((x, y, w, h))
}

/// Whether `site` would stand between buildings on two opposite sides (map units, any owner, gold
/// mines too), which walls the way off. A farm may touch one other farm.
pub fn makes_wall(units: &[Unit], site: &Unit) -> bool {
    let solid = |u: &&Unit| u.alive() && (u.kind == GOLD_MINE || u.type_flags & BUILDING != 0);
    let covers = |u: &Unit, x: i32, y: i32| (u.x..u.x + u.w).contains(&x) && (u.y..u.y + u.h).contains(&y);
    let touching: Vec<&Unit> = units.iter().filter(solid).filter(|u| gap(u, site) == 1).collect();
    let farms = touching.iter().filter(|u| FARMS.contains(&u.kind)).count();
    let counts = |u: &&&Unit| !(FARMS.contains(&site.kind) && farms == 1 && FARMS.contains(&u.kind));
    let side = |tiles: &mut dyn Iterator<Item = (i32, i32)>| {
        let tiles: Vec<(i32, i32)> = tiles.collect();
        touching.iter().filter(counts).any(|u| tiles.iter().any(|&(x, y)| covers(u, x, y)))
    };
    let (x0, x1, y0, y1) = (site.x, site.x + site.w, site.y, site.y + site.h);
    let left = side(&mut (y0..y1).map(|y| (x0 - 1, y)));
    let right = side(&mut (y0..y1).map(|y| (x1, y)));
    let top = side(&mut (x0..x1).map(|x| (x, y0 - 1)));
    let bottom = side(&mut (x0..x1).map(|x| (x, y1)));
    (left && right) || (top && bottom)
}

/// Whether building on `site` would cut the base in `grid` in two: the town hall of `owner` nearest
/// it, a gold mine or a building of `owner` that could reach that hall no longer can, or the open
/// ground falls into more big pieces than before.
pub fn splits_base(units: &[Unit], owner: u8, site: &Unit, grid: &Grid) -> bool {
    let Some(hall) = units.iter().filter(|u| own_hall(u, owner)).min_by_key(|h| gap(h, site)) else { return false };
    let none = Unit { w: 0, h: 0, ..*site };
    let before = grid.pieces(&none);
    let after = grid.pieces(site);
    let doors = |u: &Unit, (label, _): &(Vec<u32>, Vec<usize>)| -> Vec<u32> {
        let mut found = Vec::new();
        for y in u.y - 1..=u.y + u.h {
            for x in u.x - 1..=u.x + u.w {
                if let Some(&l) = grid.index(x, y).map(|i| &label[i]).filter(|&&l| l != 0) {
                    found.push(l);
                }
            }
        }
        found
    };
    let reaches = |u: &Unit, pieces: &(Vec<u32>, Vec<usize>)| {
        let home = doors(hall, pieces);
        doors(u, pieces).iter().any(|l| home.contains(l))
    };
    let inside = |u: &Unit| grid.index(u.x, u.y).is_some() && grid.index(u.x + u.w - 1, u.y + u.h - 1).is_some();
    let keys = units.iter().filter(|u| {
        u.alive() && !core::ptr::eq(*u, hall) && inside(u) && (u.kind == GOLD_MINE || (u.owner == owner && u.type_flags & BUILDING != 0))
    });
    for u in keys {
        if reaches(u, &before) && !reaches(u, &after) {
            return true;
        }
    }
    let big = |(_, sizes): &(Vec<u32>, Vec<usize>)| sizes.iter().filter(|&&n| n >= PIECE).count();
    big(&after) > big(&before)
}

/// Squared distance, in half tiles, from `p` to the segment `a`-`b`, compared with `r`: whether it is
/// at most `r` half tiles. All in whole numbers, so every machine decides the same.
fn near_segment(p: (i64, i64), a: (i64, i64), b: (i64, i64), r: i64) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (px, py) = (p.0 - a.0, p.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let dot = px * dx + py * dy;
    if len2 == 0 || dot <= 0 {
        return px * px + py * py <= r * r;
    }
    if dot >= len2 {
        let (qx, qy) = (p.0 - b.0, p.1 - b.1);
        return qx * qx + qy * qy <= r * r;
    }
    let cross = px * dy - py * dx;
    cross * cross <= r * r * len2
}

/// A unit's centre in half tiles.
fn centre2(u: &Unit) -> (i64, i64) {
    (i64::from(2 * u.x + u.w), i64::from(2 * u.y + u.h))
}

/// Whether any tile of `site` lies on the lane from `a` to `b` (both in half tiles).
fn on_lane(site: &Unit, a: (i64, i64), b: (i64, i64)) -> bool {
    (site.y..site.y + site.h)
        .any(|y| (site.x..site.x + site.w).any(|x| near_segment((i64::from(2 * x + 1), i64::from(2 * y + 1)), a, b, LANE_HALF_WIDTH_X2)))
}

fn own_hall(u: &Unit, owner: u8) -> bool {
    u.alive() && u.owner == owner && (HALLS.contains(&u.kind) || BIG_HALLS.contains(&u.kind))
}

/// Where the workers of `owner` are cutting trees: the tiles their gather orders point at, when that
/// is not a gold mine.
fn trees_in_use(units: &[Unit], owner: u8) -> Vec<(i32, i32)> {
    let mine_at = |x: i32, y: i32| {
        units.iter().any(|m| m.kind == GOLD_MINE && (m.x - 1..m.x + m.w + 1).contains(&x) && (m.y - 1..m.y + m.h + 1).contains(&y))
    };
    units
        .iter()
        .filter(|u| u.alive() && u.owner == owner && WORKERS.contains(&u.kind) && u.order == ORDER_HARVEST)
        .map(|u| (u.order_x, u.order_y))
        .filter(|&(x, y)| (x, y) != (0, 0) && !mine_at(x, y))
        .collect()
}

/// Whether a computer's worker of `owner` should not put `site` (a building, its kind, place and
/// size) where the game's own check allows it, and why. Town halls and oil platforms are left to the
/// game. Only from the units, so every machine decides the same.
pub fn site_refused(units: &[Unit], owner: u8, site: &Unit, grid: impl FnOnce() -> Option<Grid>) -> Option<Refused> {
    if HALLS.contains(&site.kind) || BIG_HALLS.contains(&site.kind) || OIL_PLATFORMS.contains(&site.kind) {
        return None;
    }
    let halls: Vec<&Unit> = units.iter().filter(|u| own_hall(u, owner)).collect();
    if halls.iter().any(|h| gap(h, site) <= 1) {
        return Some(Refused::HallDoor);
    }
    for h in &halls {
        for m in units.iter().filter(|m| m.alive() && m.kind == GOLD_MINE && gap(h, m) <= MINE_LANE_REACH) {
            if on_lane(site, centre2(h), centre2(m)) {
                return Some(Refused::MineLane);
            }
        }
    }
    let trees = trees_in_use(units, owner);
    let stores = units.iter().filter(|u| own_hall(u, owner) || (u.alive() && u.owner == owner && LUMBER_MILLS.contains(&u.kind)));
    for b in stores {
        let reach = |&(x, y): &(i32, i32)| gap(b, &Unit { x, y, w: 1, h: 1, ..*b });
        // The nearest, the first of the workers' array when two are as near.
        let Some(&tree) = trees.iter().filter(|t| reach(t) <= WOOD_LANE_REACH).min_by_key(|t| reach(t)) else { continue };
        if on_lane(site, centre2(b), (i64::from(2 * tree.0 + 1), i64::from(2 * tree.1 + 1))) {
            return Some(Refused::WoodLane);
        }
    }
    if makes_wall(units, site) {
        return Some(Refused::Wall);
    }
    // The dearest last, and only for sites every other rule allows.
    if grid().is_some_and(|g| splits_base(units, owner, site, &g)) {
        return Some(Refused::Split);
    }
    None
}

/// Players 0 to 7; the rest are neutral, rescuable or the map's own.
pub const PLAYERS: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit {
    pub x: i32,
    pub y: i32,
    /// Size in tiles.
    pub w: i32,
    pub h: i32,
    pub kind: u8,
    pub owner: u8,
    /// The low byte of `+0x1e`: the low four bits are clear for a live unit on the map.
    pub state: u8,
    /// `+0x4c`.
    pub marks: u16,
    pub order: u8,
    pub order_x: i32,
    pub order_y: i32,
    pub type_flags: u32,
    /// `+0x44`: how long the unit stays hidden; 0 when it can be seen.
    pub timer: u16,
    /// `+0x26`.
    pub mana: u8,
    /// `+0x46`: how long unholy armour lasts; 0 without it.
    pub armour: u16,
    /// `+0x4a`: how long haste lasts; 0 without it.
    pub haste: u16,
    /// `+0x75`: a worker's load.
    pub load: u8,
    /// Whether it is walking or flying from tile to tile now (`+0x08`, its animation, is 3).
    pub moving: bool,
    pub goal: u8,
    /// `+0x5f`.
    pub goal_flags: u8,
}

/// Where and when an ogre-mage was last told to lay runes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Laid {
    pub cycle: u32,
    pub x: i32,
    pub y: i32,
}

/// Whether runes told to be laid lately lie at or beside a tile. An entry later than `now` is one
/// a rewound recording has not come to yet.
pub fn runes_near(laid: &[Laid], now: u32, x: i32, y: i32) -> bool {
    laid.iter().any(|l| {
        now.checked_sub(l.cycle).is_some_and(|age| age < RUNES_KEPT)
            && (l.x - x).abs() <= RUNES_APART
            && (l.y - y).abs() <= RUNES_APART
    })
}

impl Unit {
    pub fn alive(&self) -> bool {
        self.state & 0xf == 0
    }

    fn free_body(&self) -> bool {
        self.kind == DEAD_BODY && self.state & 0xf == 2 && self.marks & BODY_TAKEN == 0
    }
}

/// `stance[a * 16 + b]` is 0 when player `a` is at war with player `b`.
pub fn enemy(stance: &[u8], a: u8, b: u8) -> bool {
    a != b && b < PLAYERS && stance.get(usize::from(a) * 16 + usize::from(b)) == Some(&0)
}

fn friend(stance: &[u8], a: u8, b: u8) -> bool {
    b < PLAYERS && !enemy(stance, a, b)
}

/// Tiles between two units' edges: 0 when they overlap, 1 when they touch (corners too).
pub fn gap(a: &Unit, b: &Unit) -> i32 {
    let axis = |p: i32, pw: i32, q: i32, qw: i32| (q - (p + pw - 1)).max(p - (q + qw - 1)).max(0);
    axis(a.x, a.w, b.x, b.w).max(axis(a.y, a.h, b.y, b.h))
}

/// The nearest item by `gap`; the first in the array when two are as near.
fn nearest(units: &[Unit], to: usize, reach: i32, pick: impl Fn(usize, &Unit) -> bool) -> Option<usize> {
    let from = units.get(to)?;
    let mut best: Option<(i32, usize)> = None;
    for (i, u) in units.iter().enumerate() {
        let d = gap(from, u);
        if i != to && d <= reach && best.is_none_or(|(b, _)| d < b) && pick(i, u) {
            best = Some((d, i));
        }
    }
    best.map(|(_, i)| i)
}

/// The body a death knight should be sent for.
pub fn body_for(units: &[Unit], knight: usize) -> Option<usize> {
    nearest(units, knight, RAISE_REACH, |_, u| u.free_body())
}

/// The enemy an ogre-mage should lay runes under: on the ground, with none of the mage's own side
/// beside it, not where another ogre-mage of its side is already laying some, and not where some
/// were laid lately.
pub fn rune_target(units: &[Unit], mage: usize, stance: &[u8], laid: &[Laid], now: u32) -> Option<usize> {
    let me = units.get(mage)?;
    nearest(units, mage, RUNE_REACH, |i, u| {
        u.alive()
            && enemy(stance, me.owner, u.owner)
            && u.type_flags & LAND != 0
            && u.type_flags & (BUILDING | AIR) == 0
            && !runes_near(laid, now, u.x, u.y)
            && !units.iter().enumerate().any(|(j, f)| {
                j != i
                    && f.alive()
                    && friend(stance, me.owner, f.owner)
                    && (gap(u, f) <= 1
                        || (f.order == ORDER_RUNES && (f.order_x - u.x).abs() <= 2 && (f.order_y - u.y).abs() <= 2))
            })
    })
}

/// Whether a sapper should blow up where it stands: an enemy unit on the ground or at sea, or an
/// enemy building, touches it and nothing of its own side does.
pub fn should_explode(units: &[Unit], sapper: usize, stance: &[u8]) -> bool {
    let Some(me) = units.get(sapper) else { return false };
    if !me.alive() || !SAPPERS.contains(&me.kind) || me.order == ORDER_EXPLODE {
        return false;
    }
    let mut found = false;
    for (i, u) in units.iter().enumerate() {
        if i == sapper || !u.alive() || u.type_flags & AIR != 0 || gap(me, u) > 1 {
            continue;
        }
        if friend(stance, me.owner, u.owner) {
            return false;
        }
        found |= enemy(stance, me.owner, u.owner);
    }
    found
}

/// Whether a player already has as many skeletons as a death knight may raise. Skeletons that were
/// on the map from the start do not count.
pub fn skeletons_full(units: &[Unit], player: u8) -> bool {
    units
        .iter()
        .filter(|u| u.alive() && u.kind == SKELETON && u.owner == player && u.state & PLACED_ON_MAP == 0)
        .count()
        >= MOST_SKELETONS
}

/// The enemy a computer's sapper should go and blow up on: the nearest on the ground within 12
/// tiles, building or not, with none of the sapper's own side beside it. None while it is already
/// on its way to blow up.
pub fn hunt_target(units: &[Unit], sapper: usize, stance: &[u8]) -> Option<usize> {
    let me = units.get(sapper)?;
    if !me.alive() || !SAPPERS.contains(&me.kind) || matches!(me.order, ORDER_DEMOLISH | ORDER_EXPLODE | ORDER_DEMOLISH_AT) {
        return None;
    }
    nearest(units, sapper, SAPPER_HUNT, |i, u| {
        u.alive()
            && enemy(stance, me.owner, u.owner)
            && u.type_flags & (LAND | BUILDING) != 0
            && u.type_flags & AIR == 0
            && !units
                .iter()
                .enumerate()
                .any(|(j, f)| j != i && j != sapper && f.alive() && friend(stance, me.owner, f.owner) && gap(u, f) <= 1)
    })
}

/// Whether a sapper on its way to blow up on a unit should stop, because that unit is dead.
/// `target` is where the sapper's target sits in the unit array; none when it has no target there.
pub fn chase_over(units: &[Unit], sapper: usize, target: Option<usize>) -> bool {
    let (Some(me), Some(t)) = (units.get(sapper), target.and_then(|t| units.get(t))) else { return false };
    me.alive() && SAPPERS.contains(&me.kind) && me.order == ORDER_DEMOLISH && !t.alive()
}

fn caster(u: &Unit) -> bool {
    MAGES.contains(&u.kind) || DEATH_KNIGHTS.contains(&u.kind)
}

/// The flyer a mage should turn into a critter: the nearest enemy gryphon rider or dragon within 18
/// tiles that no other mage is turning already.
pub fn flyer_to_critter(units: &[Unit], mage: usize, stance: &[u8]) -> Option<usize> {
    let me = units.get(mage)?;
    nearest(units, mage, FLYER_REACH, |_, u| {
        u.alive() && enemy(stance, me.owner, u.owner) && FLYERS.contains(&u.kind) && u.marks & CRITTER_TAKEN == 0
    })
}

/// The flyer a death knight should cast death coil at: the nearest enemy gryphon rider or dragon
/// within 18 tiles that is not moving.
pub fn coil_target(units: &[Unit], knight: usize, stance: &[u8]) -> Option<usize> {
    let me = units.get(knight)?;
    nearest(units, knight, FLYER_REACH, |_, u| u.alive() && enemy(stance, me.owner, u.owner) && FLYERS.contains(&u.kind) && !u.moving)
}

/// The caster a death knight should put unholy armour on: the nearest other mage or death knight of
/// its side within 12 tiles that is attacking, has 150 mana and no armour yet.
pub fn armour_target(units: &[Unit], knight: usize, stance: &[u8]) -> Option<usize> {
    let me = units.get(knight)?;
    nearest(units, knight, ARMOUR_REACH, |_, u| {
        u.alive() && friend(stance, me.owner, u.owner) && caster(u) && u.armour == 0 && u.mana >= ARMOUR_MANA && u.goal == GOAL_ATTACK
    })
}

/// The caster a death knight should haste: the nearest other mage or death knight of its side within
/// 16 tiles that has unholy armour and no haste yet.
pub fn haste_target(units: &[Unit], knight: usize, stance: &[u8]) -> Option<usize> {
    let me = units.get(knight)?;
    nearest(units, knight, HASTE_REACH, |_, u| u.alive() && friend(stance, me.owner, u.owner) && caster(u) && u.armour != 0 && u.haste == 0)
}

/// Where a hidden or armoured caster should drop its area spell: the nearest enemy worker carrying
/// gold within 50 tiles; with none, the nearest keep, stronghold, castle or fortress; with none of
/// those, the nearest town or great hall. Never with its own side within 3 tiles of the target.
pub fn economy_target(units: &[Unit], at: usize, stance: &[u8]) -> Option<usize> {
    let me = units.get(at)?;
    let clear = |i: usize, t: &Unit| {
        !units.iter().enumerate().any(|(j, u)| j != i && u.alive() && friend(stance, me.owner, u.owner) && gap(t, u) <= AREA_CLEAR)
    };
    let foe = |u: &Unit| u.alive() && enemy(stance, me.owner, u.owner);
    nearest(units, at, ECONOMY_REACH, |i, u| foe(u) && WORKERS.contains(&u.kind) && u.load & CARRIES_GOLD == CARRIES_GOLD && clear(i, u))
        .or_else(|| nearest(units, at, ECONOMY_REACH, |i, u| foe(u) && BIG_HALLS.contains(&u.kind) && clear(i, u)))
        .or_else(|| nearest(units, at, ECONOMY_REACH, |i, u| foe(u) && HALLS.contains(&u.kind) && clear(i, u)))
}

/// Whether no enemy is near a unit.
pub fn quiet(units: &[Unit], at: usize, stance: &[u8]) -> bool {
    let Some(me) = units.get(at) else { return true };
    !units.iter().any(|u| u.alive() && enemy(stance, me.owner, u.owner) && gap(me, u) <= QUIET_REACH)
}

/// Whether a mage in a fight should cast its area spell on a worker or a town hall: the game's own
/// test, which it only makes with three times the mana.
pub fn area_on_workers(units: &[Unit], mage: usize, target: usize, stance: &[u8]) -> bool {
    let (Some(me), Some(t)) = (units.get(mage), units.get(target)) else { return false };
    me.timer != 0
        && me.order != ORDER_MAGE_AREA
        && enemy(stance, me.owner, t.owner)
        && t.type_flags & WORKER_OR_HALL != 0
        && !units.iter().enumerate().any(|(i, u)| {
            i != target && u.alive() && friend(stance, me.owner, u.owner) && gap(t, u) <= AREA_CLEAR
        })
}

/// Whether a mage has an enemy in reach to turn into a critter.
pub fn critter_near(units: &[Unit], mage: usize, stance: &[u8]) -> bool {
    nearest(units, mage, SPELL_REACH, |_, t| {
        t.alive()
            && units.get(mage).is_some_and(|me| enemy(stance, me.owner, t.owner))
            && t.type_flags & LIVING == LIVING
            && t.marks & CRITTER_TAKEN == 0
    })
    .is_some()
}

/// The enemy a mage should throw a fireball at: the nearest in reach that is not a building. The
/// game only does this beside its own side, or when the mage is badly hurt.
pub fn fireball_target(units: &[Unit], mage: usize, stance: &[u8]) -> Option<usize> {
    let me = units.get(mage)?;
    nearest(units, mage, SPELL_REACH, |_, t| t.alive() && enemy(stance, me.owner, t.owner) && t.type_flags & BUILDING == 0)
}

/// The mage or death knight a mage should hide: first the nearest of its own side within 12 tiles
/// that is attacking and has 150 mana, otherwise the nearest of its own side that can be seen. None
/// while another mage of the same player is hiding one.
pub fn hide_target(units: &[Unit], mage: usize, stance: &[u8]) -> Option<usize> {
    let me = units.get(mage)?;
    if units.iter().any(|u| u.alive() && u.owner == me.owner && u.order == ORDER_HIDE) {
        return None;
    }
    let can_hide = |u: &Unit| {
        u.alive() && friend(stance, me.owner, u.owner) && u.timer == 0 && (MAGES.contains(&u.kind) || DEATH_KNIGHTS.contains(&u.kind))
    };
    nearest(units, mage, HIDE_FIRST_REACH, |_, u| can_hide(u) && u.goal == GOAL_ATTACK && u.mana >= HIDE_FIRST_MANA)
        .or_else(|| nearest(units, mage, SPELL_REACH, |_, u| can_hide(u)))
}

/// Whether an area spell should go on a building, with its own side near it or not.
pub fn area_on_building(me: &Unit, target: &Unit, stance: &[u8]) -> bool {
    !matches!(me.order, ORDER_MAGE_AREA | ORDER_KNIGHT_AREA)
        && enemy(stance, me.owner, target.owner)
        && target.type_flags & BUILDING != 0
}

/// Whether a unit that stayed behind should go with the attack its player just sent: a mage or
/// death knight that can be seen and has 200 mana, or a sapper.
pub fn joins_attack(units: &[Unit], at: usize, player: u8) -> bool {
    let Some(u) = units.get(at) else { return false };
    u.alive()
        && u.owner == player
        && !matches!(u.goal, GOAL_NONE | GOAL_ATTACK)
        && u.goal_flags & STAYS_HOME == 0
        && (SAPPERS.contains(&u.kind)
            || ((MAGES.contains(&u.kind) || DEATH_KNIGHTS.contains(&u.kind)) && u.timer == 0 && u.mana >= JOIN_MANA))
}

/// The tiles a computer's site search should skip: up to 3 tiles around every gold mine that has a
/// town hall of a computer within 9 tiles, without the mine's own tiles and those under other
/// buildings, inside a map `side` tiles wide. In order, without repeats.
pub fn mine_clear_tiles(units: &[Unit], side: i32, computer: impl Fn(u8) -> bool) -> Vec<(i32, i32)> {
    let hall = |u: &Unit| u.alive() && (HALLS.contains(&u.kind) || BIG_HALLS.contains(&u.kind)) && computer(u.owner);
    let mut tiles = Vec::new();
    for mine in units.iter().filter(|u| u.alive() && u.kind == GOLD_MINE) {
        if !units.iter().any(|h| hall(h) && gap(h, mine) <= MINE_HALL_REACH) {
            continue;
        }
        for y in (mine.y - MINE_CLEAR).max(0)..(mine.y + mine.h + MINE_CLEAR).min(side) {
            for x in (mine.x - MINE_CLEAR).max(0)..(mine.x + mine.w + MINE_CLEAR).min(side) {
                tiles.push((x, y));
            }
        }
    }
    let under_building = |&(x, y): &(i32, i32)| {
        units.iter().any(|u| {
            u.alive() && (u.kind == GOLD_MINE || u.type_flags & BUILDING != 0) && (u.x..u.x + u.w).contains(&x) && (u.y..u.y + u.h).contains(&y)
        })
    };
    tiles.sort_unstable_by_key(|&(x, y)| (y, x));
    tiles.dedup();
    tiles.retain(|t| !under_building(t));
    tiles
}

/// A match with several human players that this machine played, for its recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub seed: u32,
    pub on: bool,
    pub build: u128,
}

impl Note {
    pub fn line(&self) -> String {
        format!("{:08x} {} {:032x}\n", self.seed, if self.on { "on" } else { "off" }, self.build)
    }

    pub fn read(line: &str) -> Option<Note> {
        let mut w = line.split_ascii_whitespace();
        let seed = u32::from_str_radix(w.next()?, 16).ok()?;
        let on = match w.next()? {
            "on" => true,
            "off" => false,
            _ => return None,
        };
        Some(Note { seed, on, build: u128::from_str_radix(w.next()?, 16).ok()? })
    }
}

/// What is known about a match when its first cycle runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Match {
    pub networked: bool,
    /// A recording is being played.
    pub replay: bool,
    /// The Smarter AI extension is in force (for a recording: was, when it was made).
    pub extension: bool,
    /// The net slots of the human seats, when they could be read.
    pub seats: Option<u8>,
    /// The net slots that run this very build, as the lobby's host last said.
    pub agreed: Option<u8>,
    /// For a recording: whether the plugin acted, when this machine played the match.
    pub noted: Option<bool>,
}

/// Whether the plugin acts in this match, and why, for the log.
pub fn verdict(m: Match) -> (bool, &'static str) {
    let alone = m.seats.is_some_and(|s| s.count_ones() == 1);
    if m.replay {
        return match m {
            Match { extension: false, .. } => (false, "off: a recording without the Smarter AI extension"),
            _ if alone => (true, "on: a recording with the Smarter AI extension and one human player"),
            Match { noted: Some(true), .. } => (true, "on: a recording of a game this computer played with it on"),
            Match { noted: Some(false), .. } => (false, "off: a recording of a game this computer played with it off"),
            _ => (true, "on: a recording with the Smarter AI extension, so it is taken to have been on"),
        };
    }
    match m {
        Match { networked: false, .. } => (true, "on: single player"),
        Match { extension: false, .. } => (false, "off: a multiplayer game without the Smarter AI extension"),
        _ if alone => (true, "on: an Arcade game with one human player"),
        Match { seats: Some(s), agreed: Some(a), .. } if s == a && s != 0 => (true, "on: an Arcade game where every player has this build of the plugin"),
        _ => (false, "off: an Arcade game where not every player has this build of the plugin"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: u8 = 1;
    const FOE: u8 = 0;
    const PAL: u8 = 2;

    /// Players 1 and 2 are allied, all others at war; everyone is at peace with themself.
    fn stance() -> Vec<u8> {
        let mut s = vec![0u8; 256];
        for i in 0..16 {
            s[i * 16 + i] = 1;
        }
        s[16 + 2] = 1;
        s[2 * 16 + 1] = 1;
        s
    }

    fn unit(kind: u8, owner: u8, x: i32, y: i32) -> Unit {
        Unit { x, y, w: 1, h: 1, kind, owner, state: 0, marks: 0, order: 2, order_x: 0, order_y: 0, type_flags: LAND, timer: 0, mana: 0, armour: 0, haste: 0, load: 0, moving: false, goal: 1, goal_flags: 0 }
    }

    fn body(x: i32, y: i32) -> Unit {
        Unit { state: 2, type_flags: 0, ..unit(DEAD_BODY, 15, x, y) }
    }

    fn building(owner: u8, x: i32, y: i32, size: i32) -> Unit {
        Unit { w: size, h: size, type_flags: BUILDING, ..unit(0x3a, owner, x, y) }
    }

    #[test]
    fn sites_refused() {
        let hall = Unit { w: 4, h: 4, type_flags: BUILDING, ..unit(HALLS[0], ME, 20, 20) };
        let mine = Unit { w: 3, h: 3, type_flags: BUILDING, ..unit(GOLD_MINE, 15, 30, 20) };
        let site = |x: i32, y: i32| Unit { w: 3, h: 3, type_flags: BUILDING, ..unit(0x3c, ME, x, y) };
        let units = vec![hall, mine];
        // Beside the hall, on the lane to the mine, and well away.
        assert_eq!(site_refused(&units, ME, &site(17, 20), || None), Some(Refused::HallDoor));
        assert_eq!(site_refused(&units, ME, &site(26, 21), || None), Some(Refused::MineLane));
        assert_eq!(site_refused(&units, ME, &site(26, 26), || None), None);
        assert_eq!(site_refused(&units, ME, &site(12, 12), || None), None);
        // A hall of another player has no doors kept, and a town hall is left to the game.
        assert_eq!(site_refused(&units, FOE, &site(17, 20), || None), None);
        assert_eq!(site_refused(&units, ME, &Unit { kind: HALLS[1], ..site(17, 20) }, || None), None);
        // A worker cutting the trees to the north: the lane runs up from the hall.
        let cutter = Unit { order: ORDER_HARVEST, order_x: 21, order_y: 8, ..unit(WORKERS[0], ME, 21, 9) };
        let mut units = units;
        units.push(cutter);
        assert_eq!(site_refused(&units, ME, &site(20, 13), || None), Some(Refused::WoodLane));
        assert_eq!(site_refused(&units, ME, &site(12, 12), || None), None);
        // One sent to the mine is not cutting trees.
        units[2] = Unit { order_x: 31, order_y: 21, ..cutter };
        assert_eq!(site_refused(&units, ME, &site(20, 13), || None), None);
    }

    #[test]
    fn walls_refused() {
        let b = |kind: u8, x: i32, y: i32, size: i32| Unit { w: size, h: size, type_flags: BUILDING, ..unit(kind, ME, x, y) };
        let site = b(0x3c, 10, 10, 3);
        // One building beside it is fine; one on each of two opposite sides is a wall.
        assert!(!makes_wall(&[b(0x3c, 7, 10, 3)], &site));
        assert!(makes_wall(&[b(0x3c, 7, 10, 3), b(0x3c, 13, 11, 3)], &site));
        assert!(makes_wall(&[b(0x3c, 10, 7, 3), b(0x3c, 11, 13, 2)], &site));
        // Beside each other on two sides that meet at a corner is not.
        assert!(!makes_wall(&[b(0x3c, 7, 10, 3), b(0x3c, 10, 13, 3)], &site));
        // A farm may touch one farm, not two buildings across it.
        let farm = b(0x3a, 10, 10, 2);
        assert!(!makes_wall(&[b(0x3a, 8, 10, 2), b(0x3c, 12, 10, 3)], &farm));
        assert!(makes_wall(&[b(0x3a, 8, 10, 2), b(0x3a, 12, 10, 2)], &farm));
    }

    #[test]
    fn base_not_split() {
        // A corridor two tiles high, x 0 to 29, rock above and below; the hall at its west end and
        // a gold mine at its east end, both in the corridor's open ground.
        let (w, h) = (30, 6);
        let open = (0..w * h).map(|i| (2..4).contains(&(i / w))).collect();
        let grid = Grid { x: 0, y: 0, w, h, open };
        let hall = Unit { w: 2, h: 2, type_flags: BUILDING, ..unit(HALLS[0], ME, 0, 2) };
        let mine = Unit { w: 2, h: 2, type_flags: BUILDING, ..unit(GOLD_MINE, 15, 28, 2) };
        let units = [hall, mine];
        let farm = |x: i32, y: i32| Unit { w: 2, h: 2, type_flags: BUILDING, ..unit(0x3a, ME, x, y) };
        assert!(splits_base(&units, ME, &farm(14, 2), &grid));
        // In an open field nothing is cut off.
        let field = Grid { open: vec![true; (w * h) as usize], ..grid.clone() };
        assert!(!splits_base(&units, ME, &farm(14, 2), &field));
        // The window is around the nearest hall and holds the site.
        assert_eq!(base_window(&units, ME, &farm(14, 2), 64), Some((0, 0, 21, 23)));
        assert_eq!(base_window(&units, ME, &farm(40, 2), 64), None);
        assert_eq!(base_window(&units, FOE, &farm(14, 2), 64), None);
    }

    #[test]
    fn mines_kept_clear() {
        let mine = Unit { w: 3, h: 3, type_flags: BUILDING, ..unit(GOLD_MINE, 15, 10, 10) };
        let hall = Unit { w: 4, h: 4, type_flags: BUILDING, ..unit(HALLS[0], ME, 18, 10) };
        let far_mine = Unit { x: 40, ..mine };
        let computer = |p: u8| p == ME;
        let tiles = mine_clear_tiles(&[mine, hall, far_mine], 64, computer);
        // A 9 x 9 square without the mine's 3 x 3.
        assert_eq!(tiles.len(), 81 - 9);
        assert!(tiles.contains(&(7, 7)) && tiles.contains(&(15, 15)));
        assert!(!tiles.contains(&(11, 11)) && !tiles.contains(&(16, 10)));
        // Not for a hall of a human player, and nothing past the map's edge.
        assert!(mine_clear_tiles(&[mine, hall], 64, |_| false).is_empty());
        let corner = Unit { x: 1, y: 1, ..mine };
        let hall = Unit { x: 6, y: 1, ..hall };
        assert!(mine_clear_tiles(&[corner, hall], 64, computer).iter().all(|&(x, y)| x >= 0 && y >= 0));
    }

    #[test]
    fn gaps() {
        let a = unit(0, 0, 10, 10);
        assert_eq!(gap(&a, &unit(0, 0, 11, 11)), 1);
        assert_eq!(gap(&a, &unit(0, 0, 13, 10)), 3);
        let hall = building(0, 6, 8, 4);
        assert_eq!(gap(&a, &hall), 1);
        assert_eq!(gap(&hall, &a), 1);
        assert_eq!(gap(&unit(0, 0, 7, 9), &hall), 0);
    }

    #[test]
    fn nearest_free_body() {
        let mut u = vec![unit(0x0b, ME, 20, 20), body(27, 20), body(22, 20), body(20, 22), body(29, 29)];
        assert_eq!(body_for(&u, 0), Some(2));
        u[2].marks = BODY_TAKEN;
        assert_eq!(body_for(&u, 0), Some(3));
        u[3].state = 0xa; // gone
        assert_eq!(body_for(&u, 0), Some(1));
        u[1].x = 29;
        assert_eq!(body_for(&u, 0), None);
    }

    #[test]
    fn runes_under_ground_enemies_only() {
        let s = stance();
        let mage = unit(0x0d, ME, 20, 20);
        assert_eq!(rune_target(&[mage, unit(0, FOE, 30, 20)], 0, &s, &[], 0), Some(1));
        assert_eq!(rune_target(&[mage, unit(0, FOE, 35, 20)], 0, &s, &[], 0), None);
        assert_eq!(rune_target(&[mage, unit(0, PAL, 25, 20)], 0, &s, &[], 0), None);
        assert_eq!(rune_target(&[mage, building(FOE, 25, 20, 3)], 0, &s, &[], 0), None);
        let flyer = Unit { type_flags: AIR, ..unit(0x2a, FOE, 25, 20) };
        assert_eq!(rune_target(&[mage, flyer], 0, &s, &[], 0), None);
        let critter = unit(0x39, 15, 25, 20);
        assert_eq!(rune_target(&[mage, critter], 0, &s, &[], 0), None);
    }

    #[test]
    fn runes_spare_own_side_and_do_not_double_up() {
        let s = stance();
        let mage = unit(0x0d, ME, 20, 20);
        let foe = unit(0, FOE, 28, 20);
        assert_eq!(rune_target(&[mage, foe, unit(1, PAL, 29, 21)], 0, &s, &[], 0), None);
        assert_eq!(rune_target(&[mage, unit(0, FOE, 21, 20)], 0, &s, &[], 0), None, "the mage is beside it");
        let busy = Unit { order: ORDER_RUNES, order_x: 27, order_y: 21, ..unit(0x0d, ME, 18, 20) };
        assert_eq!(rune_target(&[mage, foe, busy], 0, &s, &[], 0), None);
        let far = Unit { order_x: 10, ..busy };
        assert_eq!(rune_target(&[mage, foe, far], 0, &s, &[], 0), Some(1));
    }

    #[test]
    fn sappers() {
        let s = stance();
        let sapper = unit(0x0f, ME, 20, 20);
        let foe = unit(0, FOE, 21, 21);
        assert!(should_explode(&[sapper, foe], 0, &s));
        assert!(should_explode(&[sapper, building(FOE, 16, 18, 4)], 0, &s));
        assert!(!should_explode(&[sapper, unit(0, FOE, 22, 20)], 0, &s));
        assert!(!should_explode(&[sapper, foe, unit(1, ME, 19, 20)], 0, &s));
        assert!(!should_explode(&[sapper, foe, building(PAL, 16, 18, 4)], 0, &s));
        assert!(!should_explode(&[sapper, unit(0x39, 15, 21, 20)], 0, &s), "a critter");
        assert!(!should_explode(&[Unit { order: ORDER_EXPLODE, ..sapper }, foe], 0, &s));
        assert!(!should_explode(&[unit(1, ME, 20, 20), foe], 0, &s), "a grunt");
        let dead = Unit { state: 2, ..foe };
        assert!(!should_explode(&[sapper, dead], 0, &s));
        let flyer = Unit { type_flags: AIR, ..foe };
        assert!(!should_explode(&[sapper, flyer], 0, &s));
    }

    #[test]
    fn runes_are_not_laid_beside_runes() {
        let s = stance();
        let u = [unit(0x0d, ME, 20, 20), unit(0, FOE, 28, 20)];
        let laid = [Laid { cycle: 1000, x: 26, y: 22 }];
        assert_eq!(rune_target(&u, 0, &s, &laid, 1100), None);
        assert_eq!(rune_target(&u, 0, &s, &laid, 2500), Some(1), "they are gone by now");
        assert_eq!(rune_target(&u, 0, &s, &laid, 900), Some(1), "a rewound recording");
        assert_eq!(rune_target(&u, 0, &s, &[Laid { x: 25, ..laid[0] }], 1100), Some(1));
    }

    #[test]
    fn quiet_means_no_enemy_within_24() {
        let s = stance();
        let me = unit(0x0a, ME, 50, 50);
        assert!(quiet(&[me], 0, &s));
        assert!(!quiet(&[me, unit(0, FOE, 74, 50)], 0, &s));
        assert!(quiet(&[me, unit(0, FOE, 75, 50), unit(0, PAL, 51, 50), unit(0x39, 15, 52, 50)], 0, &s));
        assert!(quiet(&[me, Unit { state: 2, ..unit(0, FOE, 60, 50) }], 0, &s));
    }

    #[test]
    fn area_spells() {
        let s = stance();
        let me = Unit { timer: 9, ..unit(0x0a, ME, 20, 20) };
        let worker = Unit { type_flags: LAND | 0x100, ..unit(2, FOE, 28, 20) };
        assert!(area_on_workers(&[me, worker], 0, 1, &s));
        assert!(!area_on_workers(&[Unit { timer: 0, ..me }, worker], 0, 1, &s));
        assert!(!area_on_workers(&[me, unit(0, FOE, 28, 20)], 0, 1, &s));
        assert!(!area_on_workers(&[me, worker, unit(1, PAL, 31, 20)], 0, 1, &s));
        assert!(!area_on_workers(&[me, Unit { owner: PAL, ..worker }], 0, 1, &s));
        assert!(area_on_building(&me, &building(FOE, 22, 20, 3), &s));
        assert!(!area_on_building(&me, &building(PAL, 22, 20, 3), &s));
        assert!(!area_on_building(&me, &worker, &s));
        assert!(!area_on_building(&Unit { order: ORDER_MAGE_AREA, ..me }, &building(FOE, 22, 20, 3), &s));
    }

    #[test]
    fn hiding_mages() {
        let s = stance();
        let me = unit(0x0a, ME, 20, 20);
        let other = unit(0x0b, PAL, 24, 20);
        assert_eq!(hide_target(&[me, unit(1, ME, 21, 20), other], 0, &s), Some(2));
        assert_eq!(hide_target(&[me, unit(0x0a, ME, 36, 20)], 0, &s), None, "too far");
        assert_eq!(hide_target(&[me, Unit { timer: 5, ..other }], 0, &s), None, "hidden already");
        assert_eq!(hide_target(&[me, Unit { owner: FOE, ..other }], 0, &s), None);
        let busy = Unit { order: ORDER_HIDE, timer: 5, ..unit(0x0a, ME, 60, 60) };
        assert_eq!(hide_target(&[me, other, busy], 0, &s), None);
    }

    #[test]
    fn fireballs() {
        let s = stance();
        let me = unit(0x0a, ME, 20, 20);
        let foe = unit(0, FOE, 30, 20);
        assert_eq!(fireball_target(&[me, foe], 0, &s), Some(1), "with nobody of its own side near it");
        assert_eq!(fireball_target(&[me, foe, Unit { type_flags: AIR, ..unit(0x2a, FOE, 25, 20) }], 0, &s), Some(2));
        assert_eq!(fireball_target(&[me, building(FOE, 22, 20, 3), unit(0, PAL, 21, 20)], 0, &s), None);
        assert_eq!(fireball_target(&[me, unit(0, FOE, 36, 20)], 0, &s), None, "too far");
        assert!(!critter_near(&[me, foe], 0, &s));
        let living = Unit { type_flags: LAND | LIVING, ..foe };
        assert!(critter_near(&[me, living], 0, &s));
        assert!(!critter_near(&[me, Unit { marks: CRITTER_TAKEN, ..living }], 0, &s));
    }

    #[test]
    fn who_joins_an_attack() {
        let joins = |u: Unit, rest: &[Unit]| joins_attack(&[&[u], rest].concat(), 0, ME);
        let mage = Unit { mana: JOIN_MANA, ..unit(0x0a, ME, 20, 20) };
        let foe = unit(0, FOE, 30, 20);
        assert!(joins(mage, &[]));
        assert!(joins(mage, &[foe]), "an enemy near does not keep it home");
        assert!(!joins(Unit { mana: JOIN_MANA - 1, ..mage }, &[]));
        assert!(!joins(Unit { timer: 1, ..mage }, &[]));
        assert!(!joins(Unit { goal: GOAL_ATTACK, ..mage }, &[]));
        assert!(!joins(Unit { goal: GOAL_NONE, ..mage }, &[]));
        assert!(!joins(Unit { goal_flags: STAYS_HOME, ..mage }, &[]));
        assert!(!joins(Unit { owner: PAL, ..mage }, &[]));
        assert!(joins(unit(0x0e, ME, 20, 20), &[foe]), "a sapper goes anyway");
        assert!(!joins(unit(1, ME, 20, 20), &[]), "a grunt is the game's own business");
        assert!(!joins(Unit { state: 2, ..mage }, &[]));
    }

    #[test]
    fn ten_skeletons_at_most() {
        let skeleton = |owner, state| Unit { state, ..unit(SKELETON, owner, 5, 5) };
        let mut u: Vec<Unit> = (0..9).map(|_| skeleton(ME, 0)).collect();
        assert!(!skeletons_full(&u, ME));
        u.push(skeleton(PAL, 0));
        u.push(skeleton(ME, PLACED_ON_MAP));
        u.push(skeleton(ME, 2));
        assert!(!skeletons_full(&u, ME), "another player's, the map's own and dead ones do not count");
        u.push(skeleton(ME, 0));
        assert!(skeletons_full(&u, ME));
    }

    #[test]
    fn hiding_attackers_first() {
        let s = stance();
        let me = unit(0x0a, ME, 20, 20);
        let near = unit(0x0b, ME, 22, 20);
        let attacker = Unit { goal: GOAL_ATTACK, mana: HIDE_FIRST_MANA, ..unit(0x0a, ME, 30, 20) };
        assert_eq!(hide_target(&[me, near, attacker], 0, &s), Some(2));
        assert_eq!(hide_target(&[me, near, Unit { mana: HIDE_FIRST_MANA - 1, ..attacker }], 0, &s), Some(1));
        assert_eq!(hide_target(&[me, near, Unit { goal: 1, ..attacker }], 0, &s), Some(1));
        assert_eq!(hide_target(&[me, near, Unit { x: 34, ..attacker }], 0, &s), Some(1), "more than 12 tiles");
    }

    #[test]
    fn sappers_hunt() {
        let s = stance();
        let sapper = unit(0x0f, ME, 20, 20);
        let foe = unit(0, FOE, 30, 20);
        assert_eq!(hunt_target(&[sapper, foe], 0, &s), Some(1));
        assert_eq!(hunt_target(&[sapper, foe, unit(0, FOE, 25, 25)], 0, &s), Some(2), "the nearest");
        assert_eq!(hunt_target(&[sapper, building(FOE, 28, 18, 4)], 0, &s), Some(1));
        assert_eq!(hunt_target(&[sapper, unit(0, FOE, 33, 20)], 0, &s), None, "more than 12 tiles");
        assert_eq!(hunt_target(&[sapper, foe, unit(1, PAL, 31, 20)], 0, &s), None, "a friend beside it");
        assert_eq!(hunt_target(&[sapper, Unit { type_flags: AIR, ..foe }], 0, &s), None);
        assert_eq!(hunt_target(&[sapper, Unit { state: 2, ..foe }], 0, &s), None);
        assert_eq!(hunt_target(&[sapper, unit(0x39, 15, 25, 20)], 0, &s), None, "a critter");
        assert_eq!(hunt_target(&[unit(1, ME, 20, 20), foe], 0, &s), None, "a grunt");
        for order in [ORDER_DEMOLISH, ORDER_EXPLODE, ORDER_DEMOLISH_AT] {
            assert_eq!(hunt_target(&[Unit { order, ..sapper }, foe], 0, &s), None, "on its way already");
        }
    }

    #[test]
    fn sappers_stop_when_the_target_dies() {
        let sapper = Unit { order: ORDER_DEMOLISH, ..unit(0x0f, ME, 20, 20) };
        let foe = unit(0, FOE, 30, 20);
        let dead = Unit { state: 2, ..foe };
        assert!(chase_over(&[sapper, dead], 0, Some(1)));
        assert!(!chase_over(&[sapper, foe], 0, Some(1)));
        assert!(!chase_over(&[sapper, dead], 0, None));
        assert!(!chase_over(&[sapper, dead], 0, Some(7)));
        assert!(!chase_over(&[Unit { order: ORDER_DEMOLISH_AT, ..sapper }, dead], 0, Some(1)));
        assert!(!chase_over(&[Unit { kind: 1, ..sapper }, dead], 0, Some(1)));
    }

    #[test]
    fn flyers_turned_and_coiled() {
        let s = stance();
        let mage = unit(0x0a, ME, 20, 20);
        let gryphon = Unit { type_flags: AIR, ..unit(0x2a, FOE, 35, 20) };
        assert_eq!(flyer_to_critter(&[mage, gryphon], 0, &s), Some(1));
        assert_eq!(flyer_to_critter(&[mage, Unit { x: 39, ..gryphon }], 0, &s), None, "more than 18 tiles");
        assert_eq!(flyer_to_critter(&[mage, Unit { marks: CRITTER_TAKEN, ..gryphon }], 0, &s), None);
        assert_eq!(flyer_to_critter(&[mage, Unit { owner: PAL, ..gryphon }], 0, &s), None);
        assert_eq!(flyer_to_critter(&[mage, unit(0, FOE, 25, 20)], 0, &s), None, "a grunt");
        let knight = unit(0x0b, ME, 20, 20);
        let dragon = Unit { kind: 0x2b, ..gryphon };
        assert_eq!(coil_target(&[knight, dragon], 0, &s), Some(1));
        assert_eq!(coil_target(&[knight, Unit { moving: true, ..dragon }], 0, &s), None);
    }

    #[test]
    fn armour_then_haste() {
        let s = stance();
        let knight = unit(0x0b, ME, 20, 20);
        let mage = Unit { goal: GOAL_ATTACK, mana: ARMOUR_MANA, ..unit(0x0a, ME, 25, 20) };
        assert_eq!(armour_target(&[knight, mage], 0, &s), Some(1));
        assert_eq!(armour_target(&[knight, Unit { mana: ARMOUR_MANA - 1, ..mage }], 0, &s), None);
        assert_eq!(armour_target(&[knight, Unit { goal: 1, ..mage }], 0, &s), None);
        assert_eq!(armour_target(&[knight, Unit { armour: 9, ..mage }], 0, &s), None, "armoured already");
        assert_eq!(armour_target(&[knight, Unit { x: 34, ..mage }], 0, &s), None, "more than 12 tiles");
        assert_eq!(armour_target(&[knight, Unit { owner: FOE, ..mage }], 0, &s), None);
        assert_eq!(armour_target(&[Unit { goal: GOAL_ATTACK, mana: 255, ..knight }], 0, &s), None, "not itself");
        let armoured = Unit { armour: 9, ..mage };
        assert_eq!(haste_target(&[knight, armoured], 0, &s), Some(1));
        assert_eq!(haste_target(&[knight, mage], 0, &s), None, "no armour");
        assert_eq!(haste_target(&[knight, Unit { haste: 4, ..armoured }], 0, &s), None);
        assert_eq!(haste_target(&[knight, Unit { x: 37, ..armoured }], 0, &s), None, "more than 16 tiles");
    }

    #[test]
    fn economy_first() {
        let s = stance();
        let me = Unit { timer: 9, ..unit(0x0a, ME, 20, 20) };
        let worker = Unit { load: CARRIES_GOLD, ..unit(2, FOE, 60, 20) };
        let keep = Unit { kind: 0x58, ..building(FOE, 30, 20, 4) };
        let hall = Unit { kind: 0x4a, ..building(FOE, 25, 25, 4) };
        assert_eq!(economy_target(&[me, worker, keep, hall], 0, &s), Some(1), "a worker before any hall");
        assert_eq!(economy_target(&[me, Unit { load: 0x20, ..worker }, keep, hall], 0, &s), Some(2), "it carries no gold");
        assert_eq!(economy_target(&[me, hall], 0, &s), Some(1));
        assert_eq!(economy_target(&[me, Unit { x: 71, ..worker }], 0, &s), None, "more than 50 tiles");
        assert_eq!(economy_target(&[me, worker, unit(1, PAL, 61, 21)], 0, &s), None, "its own side beside it");
        assert_eq!(economy_target(&[me, Unit { state: 8, ..worker }], 0, &s), None, "inside a building");
    }

    #[test]
    fn notes_survive_the_file() {
        for on in [true, false] {
            let n = Note { seed: 0xab, on, build: 0xc };
            assert_eq!(Note::read(&n.line()), Some(n));
        }
        assert_eq!(Note::read(""), None);
        assert_eq!(Note::read("12 maybe 3"), None);
    }

    #[test]
    fn when_it_acts() {
        let on = |m| verdict(m).0;
        let sp = Match::default();
        assert!(on(sp));
        let net = Match { networked: true, seats: Some(0b100), ..sp };
        assert!(!on(net));
        let arcade = Match { extension: true, ..net };
        assert!(on(arcade), "one human needs nobody's word");
        let two = Match { seats: Some(0b101), ..arcade };
        assert!(!on(two));
        assert!(on(Match { agreed: Some(0b101), ..two }));
        assert!(!on(Match { agreed: Some(0b001), ..two }));
        assert!(!on(Match { agreed: Some(0b111), ..two }), "one left");
        assert!(!on(Match { agreed: Some(0b101), extension: false, ..two }));
        assert!(!on(Match { agreed: Some(0), seats: Some(0), ..two }));
        assert!(!on(Match { agreed: Some(0b101), seats: None, ..two }));
        // A recording is not a networked game, so it must never count as single player.
        let rec = Match { replay: true, ..sp };
        assert!(!on(rec));
        let rec = Match { extension: true, seats: Some(0b101), ..rec };
        assert!(on(rec));
        assert!(on(Match { noted: Some(true), ..rec }));
        assert!(!on(Match { noted: Some(false), ..rec }));
        assert!(on(Match { seats: Some(1), ..rec }));
    }
}
