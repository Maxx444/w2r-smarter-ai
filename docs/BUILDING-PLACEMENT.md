# Building placement: how to make the computer build differently and not block itself

A plan, not built yet. Written 2026-12-17 for Smarter AI, from the code of game build 1.0.2.3110 and
loader core 2.254.0. Main is now on build 3117, so check these addresses there before using them. Nothing
here has been tested in the game.

## The problem

Computer players often build themselves in: they wall off a gold mine or the way to the trees, put a
building in a gap their units need, or pack the town hall so tightly that workers queue around it. AI_fix
for War2Combat only changed one number here (see "What AI_fix did"), so this would be new work, not a port.

## How the game picks a site

All addresses are Remastered 1.0.2.3110.

1. **Where it looks from:** the nearest town hall or keep of that player that the worker can reach
   (0x4dc0c0), or the worker's own tile if there is none.
2. **Which routine looks:** one per building type, from a table at 0x8c5c88 (type 0x3a first):

   | Building | Routine | Step | Notes |
   |---|---|---|---|
   | Farm | 0x4dbb40 | 2 | |
   | Barracks, church, stables, inventor, aviary/roost, lumber mill, mage tower, blacksmith, towers | 0x4dbb00 | 6 | |
   | Foundry, refinery | 0x4dbb80 | 1 | only with a shipyard |
   | Shipyard | 0x4dbbd0 | 1 | starts from a spot picked near water; not read in detail |

   Town halls and oil platforms have their own searches; those were not read.

3. **The ring search (0x4dc150):** it walks the four sides of a square around that centre, one candidate
   every *step* tiles. The first square is 3 × step tiles wide, and each round adds 2 × step. So barracks
   and the like are tried 9 tiles out first, then 15, 21 and so on. Farms are tried 3, 5, 7… tiles out.
4. **Each candidate (0x4dbde0) must:**
   - be in the same connected area as the centre (`TileKindPtr` value matches);
   - have no blocking tile flag under it (`TileFlagsPtr` masked with 0xdde, or 0xd11 for types with flag 0x10000);
     flag 0x400 means "the computer wants to build here" (Mistral's `defs.h`), so a tile already claimed is refused;
   - pass `SiteCheck` (0x4b4d80), the same check the player's own placement uses (0 = allowed, otherwise a
     reason code);
   - for a shipyard, also have a tile of the same kind as that spot under it.
5. **The gap, and how it is lost:** the caller (around 0x4db2a1) first sets a switch (0x923808) that makes
   every candidate also need a free border one tile wide around it. **If no site is found with the border,
   it tries again without it.** That second try is where buildings end up shoulder to shoulder and walls
   form. Two routines mark tiles 0x400 (claimed): 0x4dbc70 around a unit (its size + 2) and 0x4dbcd0
   a block around a centre. Who calls them was not traced.

## What AI_fix did

It changed the step of the general search from 6 to 1 in War2Combat (`43a3ff`). Barracks and the like then
start 3 tiles from the hall, and every tile is tried. That makes bases tighter. It does not keep paths open,
and with the fallback above it may block more, not less.

## How Smarter AI could do it

### First step: keep gold mines clear

The later version of the AI fix does this (see [AI-FIX-LATER-VERSION.md](AI-FIX-LATER-VERSION.md), D1):
each gold mine with a town hall within 9 tiles gets the tiles around it marked 0x400, so the ring search
never puts a building against the mine. `TileFlagsPtr` is named, so this can be done after `UnitsUpdate`.
Check first that the player's own placement ignores 0x400.

### Then, with names the loader already publishes

Hook **`SiteCheck`** (0x4b4d80; the loader also names it `PlacementCheck`). It is called for every
candidate site, by the computer's ring search and by the player's placement screen. The hook would:

- act only for a computer player's worker, only while the plugin is on in the match, and only inside
  `UnitsUpdate` (the same guards the other hooks use), so the player's own placement never changes;
- first run the game's check, and only turn a "yes" into a "no", never the other way round;
- give a "no" when the site breaks one of the rules below.

When every candidate is refused, the computer builds nothing there and tries again later, which is better
than a wall.

**Rules to keep paths open** (all from the units and tiles, so every machine decides the same):

1. **Mine lanes:** no building on the straight band, three tiles wide, between the town hall and each gold
   mine within 12 tiles of it.
2. **Wood lanes:** no building between the town hall and the nearest edge of the forest used for lumber, or
   between a lumber mill and that edge.
3. **A free ring:** the site's border (one tile all round) must not touch another building on two
   opposite sides, so no unbroken wall forms. Farms may touch one other farm, as players do.
4. **Don't split the base:** flood-fill the walkable tiles in a window around the town hall, once with the
   new building and once without. Refuse the site when the hall, a mine or a building's door can no longer
   reach the others, or when the open area falls into two pieces.
5. **Hall doors:** keep a one-tile ring free around the town hall, so workers can drop off gold from every side.

**Build differently** (later, after the rules above work): prefer sites on the side of the hall away from
the mines and trees, and keep towers toward the enemy. With only a yes/no hook this means refusing the
worse sites the ring search reaches first.

### Better, with names from Beau

- **The ring search** (0x4dc150) or the table at 0x8c5c88: the plugin could pick the site itself, using
  the rules above to score every site, instead of only refusing.
- **The border switch** (0x923808): keep the border on and never fall back to packing, which alone may stop
  most walls.
- The loader's note on `SiteCheck` points to a document of Beau's, `docs/ai-building-placement.md`.
  It is not in any copy of the loader here, so it may say more about this. Worth asking for.

## Cost and risks

- **Speed:** the flood fill runs for every candidate a computer tries. Keep the window small (about 40 × 40
  tiles) and work it out only for sites that pass the game's own check.
- **Fewer buildings:** on small or crowded maps the rules may refuse everything. Loosen them in order
  (rule 3 first, then 2), never rule 4.
- **Multiplayer:** this changes the match, so it falls under the plugin's existing "every human has the same
  build" check.

## How to test it

1. Custom Scenario on a cramped map against two or three computers; save before they build up. Compare
   their bases with the plugin off and on, at 5, 10 and 20 minutes.
2. Count in the debug log how many sites were refused, and by which rule.
3. Watch that no base stops building altogether.
4. A map where the stock computer is known to wall a mine is the best test. Note which ones while playing.

## Open questions

- Who calls 0x4dbc70 and 0x4dbcd0, and when the border switch is set for other buildings.
- How the town hall and oil platform searches work.
- Whether the computer really retries a building after every site was refused, or gives that building up.
- The same addresses in build 3117.
