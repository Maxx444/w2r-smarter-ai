# The later version of the AI fix: what it adds, and a plan to port it

A plan, nothing built yet. Written 2026-12-17.

Smarter AI 0.3.1 was ported from `AI_fix.w2p` (built 2021-01-11). This note looks at a later version of
the AI fix. It keeps almost everything in `AI_fix.w2p` and adds or changes about twenty things.

Short addresses (like `427fff`) are War2Combat's. `0x...` addresses are Remastered build 1.0.2.3110's.
Main is on build 3117 now, so check addresses there before using them. The unit fields (+0x44 hidden,
+0x46 shield, +0x4a haste, +0x5e goal) come from Mistral's public `names.h` and match what we read in the code.

## Already the same in Smarter AI 0.4.2

Runes, sappers sent with attacks, 125 starting mana, cheaper area spell, the area spell's checks, warships
roaming, new units holding their place, skeletons on a free tile, and the fireball rule.

## What the later version changes

### A. Spells (all in `AiCast`, which is named)

| # | Change | In 0.4.2 now |
|---|---|---|
| A1 | **Raise dead stops at 10 skeletons** of the player's own. Skeletons placed on the map don't count. | no limit: **a gap in the port**, also in `AI_fix.w2p` |
| A2 | "Enemy near" means within **24** tiles, not 30. | 30 |
| A3 | **Casters stand their ground:** with enemy units within 12 tiles, a mage or death knight that is neither shielded nor hidden gets the "defend" goal (1) at its own tile instead of chasing. | no |
| A4 | **Invisibility** only on the player's own mages and death knights that are attacking (goal 2) and have at least 150 mana, within 12 tiles. | any of them within 15 |
| A5 | **Polymorph enemy flyers:** a mage turns the nearest gryphon rider or dragon within 18 tiles into a critter. | the game's own choice |
| A6 | **Unholy armour:** a death knight protects an attacking mage or death knight of its own with at least 150 mana within 12 tiles. | no |
| A7 | **Haste:** a death knight hastes its own casters that already have unholy armour, within 16 tiles. | no |
| A8 | **Death coil on flyers:** a death knight casts it at a gryphon rider or dragon that is not moving, within 18 tiles. | no |
| A9 | **Protected casters attack the economy:** a mage or death knight with a shield or invisibility drops blizzard or death and decay (whirlwind if it has no death and decay) on enemy workers that carry nothing within 50 tiles. With none, it targets a keep, stronghold, castle or fortress, then a town or great hall. | hidden mages only, on workers and halls the game finds |
| A10 | Every one of these needs the spell learned and the mana. When nothing new is cast, the game's own choice runs. | same |

### B. Attacks

| # | Change | In 0.4.2 now | Name needed |
|---|---|---|---|
| B1 | Casters join an attack only with **at least 200 mana**. | idle casters with no enemy near | none (`AiLaunchGroup`) |
| B2 | **Units sent to the nearest enemy** (`427fff`) get the attack goal toward its spot, instead of the game's direct order, so they travel as the attack does. | no | the twin of `427fff`, inside `AiStrategicOrders`, not found yet |

### C. Sappers

| # | Change | In 0.4.2 now | Name needed |
|---|---|---|---|
| C1 | **Sappers hunt:** a computer's sapper goes after the nearest enemy land unit within 12 tiles (checked at 12, 5 and 1 tiles, the nearest wins) and blows up on it. | only when touching an enemy | none (after `UnitsUpdate`) |
| C2 | **When a unit dies, sappers sent at it stop** instead of running on to its spot. | no | a hook when a unit dies (`451728`); none published. After `UnitsUpdate`, a check of each sapper's target would do. |

### D. Building and the base

| # | Change | Name needed |
|---|---|---|
| D1 | **Keep gold mines clear:** every cycle, each gold mine with a town hall within 9 tiles gets the tiles around it marked 0x400, "the computer wants to build here". The ring search refuses such tiles, so no building goes up against the mine. Mines with no hall nearby are unmarked again. This is the first piece of [BUILDING-PLACEMENT.md](BUILDING-PLACEMENT.md). | none: `TileFlagsPtr` is named |
| D2 | **Towers:** a cannon tower when the player has a blacksmith and either no lumber mill, or an even number of towers. (`AI_fix.w2p`: a cannon tower whenever there was no lumber mill.) | yes: the start routine 0x4ad130 |
| D3 | Repairs, the gold and lumber split, tight building and more workers per building: as in `AI_fix.w2p`. | yes |
| D4 | **Computers break walls** (`44ecbe`): a wall tile is no longer marked "can't pass" (0x80), so computers' paths go through walls and they attack them, instead of treating a walled base as closed. This changes walls for every player's pathing. | to be found |

### E. Left out in this version, or not ours

- **Catapults' caution is kept** (the "cata afraid" patch is switched off).
  Smarter AI's "needs names" list has "catapults keep firing with their own side near"; with this version
  it can be dropped.
- **Unsticking** now also covers workers. The loader already unsticks units, so leave it out as before.
- **Saving and loading fixes** are switched off in this version. Leave them out.
- **Flame shield** (`442910`, `44295c`): lets it be cast again on a unit that already has one, and doesn't
  reset the timer there. Not fully worked out, and it is a rule for human players too. Leave it out for now.
- **Everything is always on** in this version (`if (true)`). Smarter AI keeps its own on/off rules.

## Plan

Each step is a version of its own, tested in the game before the next. The plan for every version,
including the building ones, is in [ROADMAP.md](ROADMAP.md).

1. **Start from 0.4.2,** which has been tried in the game and works. Version numbers below are counted from there.
2. **0.5.0, the safe fixes, all on hooks we already have:**
   - A1 (10 skeletons), A2 (24 tiles), A4 (invisibility conditions), B1 (200 mana).
   - C1 (sappers hunt within 12 tiles), C2 (they stop when the target dies).
   - Unit tests for each in `model.rs`.
3. **0.6.0, the new spells:** A3, A5 to A9, through `AiCast`. Needs the orders (0x2e polymorph, 0x33 death
   coil, 0x35 haste, 0x36 unholy armour, 0x2f blizzard, 0x38 death and decay, 0x34 whirlwind) checked
   against Remastered's order table. A3 needs the routine that sets a unit's goal (`4275b0` in War2Combat);
   until it is found, A3 can wait.
4. **0.7.0, gold mines (D1):** after `UnitsUpdate`, set or clear 0x400 around each mine through `TileFlagsPtr`.
   First check that the player's own placement screen ignores 0x400. If it doesn't, players couldn't build
   there either, and this needs another way. Then the other rules in [BUILDING-PLACEMENT.md](BUILDING-PLACEMENT.md).
5. **Ask Beau for names:** the twin of `427fff` (B2), the goal setter (A3), the tower and training start
   routine (D2), the worker routine (D3) and the wall routine (D4). Send it together with the earlier asks.
6. **Decide on D4 (walls)** with Maxx444 before porting: it changes how walls work for human players.

## How to test

- Custom Scenario against Human and Orc computers with spells researched (a map that starts late, or the
  campaign's last missions): watch for polymorph and coil on flyers, armour and haste on casters, blizzard
  and death and decay on workers.
- Count skeletons in a long game: never more than 10 per computer.
- A map with gold mines close to the start: no building against a mine.
- The loader's log at debug level shows each action of the plugin.
