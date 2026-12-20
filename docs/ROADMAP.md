# Smarter AI: the plan, version by version

Each version is one draft pull request. It is built, installed and tried in the game before it is merged,
and the next one starts only after that. Where each rule comes from and how it works is in
[AI-FIX-LATER-VERSION.md](AI-FIX-LATER-VERSION.md) (letters such as A1 refer to its tables),
[BUILDING-PLACEMENT.md](BUILDING-PLACEMENT.md) and [PORT-NOTES.md](PORT-NOTES.md).

Addresses in those notes are for game build 1.0.2.3110. The plugin uses only names the loader publishes,
so it is not tied to one build, but any address still to be turned into a name must be found again in 3117.

| Version | What | State |
|---|---|---|
| 0.4.2 | The port of `AI_fix.w2p` | Released, tried in the game and works |
| 0.4.3 | Beau's: counted in the lobby check only while the extension is on | Released; its change is in every draft below |
| 0.5.1 | The safe fixes from the later AI fix | [Draft PR #3](https://github.com/Maxx444/w2r-smarter-ai/pull/3), being tried in the game |
| 0.6.1 | The new spells | [Draft PR #4](https://github.com/Maxx444/w2r-smarter-ai/pull/4), on top of #3 |
| 0.7.1 | Keep gold mines clear | [Draft PR #5](https://github.com/Maxx444/w2r-smarter-ai/pull/5), on top of #4 |
| 0.8.1 | Building: lanes and hall doors | [Draft PR #6](https://github.com/Maxx444/w2r-smarter-ai/pull/6), on top of #5 |
| 0.9.1 | Building: no walls, no split base | [Draft PR #7](https://github.com/Maxx444/w2r-smarter-ai/pull/7), on top of #6 |
| later | Rules that need names from Beau | Waiting for names |

## 0.5.0: the safe fixes

All on hooks 0.4.2 already uses.

- **A1** Raise dead stops at 10 skeletons per player (those on the map from the start don't count).
- **A2** Casters keep their mana while no enemy is within 24 tiles (was 30).
- **A4** Mages first hide an attacking caster of their side with 150 mana within 12 tiles.
- **B1** Casters go along with an attack when they can be seen and have 200 mana.
- **C1** Computer sappers go after the nearest enemy within 12 tiles; **C2** they stop when the target dies.

**Try in the game:** never more than 10 skeletons per computer; sappers walk up to enemies and blow up on
them, and stop when the target dies first.
**Watch:** three unit fields and orders taken from the classic game's layout (see the PR).

## 0.6.0: the new spells

Through `AiCast`, tried before the game's own choice; when none fits, the game chooses as before.

- **A5** Mages polymorph enemy gryphon riders and dragons within 18 tiles.
- **A6** Death knights put unholy armour on an attacking caster of their side with 150 mana, within 12 tiles.
- **A7** Death knights haste their armoured casters within 16 tiles.
- **A8** Death knights cast death coil at a gryphon rider or dragon that is standing still, within 18 tiles.
- **A9** Shielded or hidden casters drop blizzard or death and decay (whirlwind without it) on enemy workers
  carrying gold within 50 tiles, otherwise on keeps and castles, then on town halls.
- **A3** Casters stand their ground with enemies within 12 tiles. Only if the routine that sets a unit's
  goal has a name by then; otherwise it moves to "later".

**First:** check each spell's order number (0x2e, 0x2f, 0x33, 0x34, 0x35, 0x36, 0x38), learned bit and mana
cost in Remastered, and the unit fields for unholy armour (+0x46) and haste (+0x4a).
**Try in the game:** a Custom Scenario with spells researched, against Human and Orc computers: polymorph
and coil on flyers, armour and haste on casters, area spells on workers.

## 0.7.0: keep gold mines clear

- **D1** After `UnitsUpdate`, every gold mine with a town hall within 9 tiles gets the tiles up to 3 around
  it marked "the computer wants to build here" (0x400, through `TileFlagsPtr`), so the computer's site
  search skips them. Unmark them when no hall is near, but only the tiles this plugin marked.

**First:** check that the player's own placement ignores 0x400. If it doesn't, players couldn't build
there either, and this needs the `SiteCheck` hook of 0.8.0 instead.
**Try in the game:** a map with gold mines close to the start: no computer building against a mine.

## 0.8.0: building, lanes and hall doors

Hook `SiteCheck` for computer workers only, inside `UnitsUpdate`, and only ever turn a "yes" into a "no".

- **Mine lanes:** no building on the band, three tiles wide, between a town hall and each mine within 12 tiles.
- **Wood lanes:** no building between the hall or a lumber mill and the nearest edge of the forest in use.
- **Hall doors:** a one-tile ring kept free around the town hall.

**First:** check that the computer tries again later when every site is refused, and doesn't give the
building up.
**Try in the game:** a cramped map against two or three computers, against a save from before they build
up. The debug log counts the sites refused, by rule.

## 0.9.0: building, no walls and no split base

Two more rules in the same hook. They cost more, so they come after 0.8.0 is seen to work.

- **A free ring:** a new building must not touch other buildings on two opposite sides (farms may touch one farm).
- **Don't split the base:** a flood fill of the walkable tiles around the hall, with and without the new
  building; refuse it when the hall, a mine or a building's door is cut off.

**Watch:** speed (keep the window about 40 × 40 tiles), and whether bases on small maps stop building. If
they do, loosen the rules in reverse order.

## Later: waiting for names from Beau

These routines have no name the loader publishes, so they can't be hooked yet. One message to Beau with
the whole list, sent by Maxx444:

- **B2** Units sent at the nearest enemy travel with the attack (the twin of `427fff`).
- **A3** The goal setter (`4275b0`), if 0.6.0 had to leave it out.
- **D2** Cannon towers (the start routine 0x4ad130).
- **D3** At most two workers repairing, and the gold and lumber limits (the worker routine near 0x4db2xx).
- **Tight building** (`43a3ff`): the site search starting next to the hall.
- **The ring search** (0x4dc150) and **the border switch** (0x923808): picking sites outright, and never
  packing buildings once the gap rule fails. This would replace much of 0.8.0 and 0.9.0.
- Beau's note on building sites, `docs/ai-building-placement.md`, which the loader refers to.

## Decided, or for Maxx444 to decide

- **D4 walls** (computers path through walls and break them): changes walls for human players too.
  Maxx444 decides before it is planned.
- **Catapults' caution** stays as the game has it, as in the later AI fix.
- **Left out:** nudging stuck units (the loader does it), training sappers (no computer profile asks for
  any), saving and loading fixes, the flame shield change, and the rules for any building or either race
  training any unit (a separate plugin or game mode, perhaps).
