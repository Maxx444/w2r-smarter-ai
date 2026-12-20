# Smarter AI 0.9.1 (EXPERIMENTAL)

> **EXPERIMENTAL.** 0.4.2 has been tried in the game and works, but it has had little testing. The rules
> new in 0.5.0 to 0.9.1 (marked *new*) have not been tried in the game yet. Expect rough edges, and do not rely on
> it in games you care about.

A W2R Mod Loader plugin that makes Warcraft II's computer players use their casters,
sappers and warships better.

**Credit:** Ed Gorod (Mistral), author of the AI fix for War2Combat (`AI_fix.w2p`), the
`ai_fix_plugin` function in [War2Mod](https://github.com/Mistral-war2ru/War2Mod). Ported to Remastered and the
mod loader by Maxx444. The code here is new, written for Remastered and the loader; the ideas and rules are Mistral's.

- **Death knights raise dead** when bodies lie within 8 tiles and they have no better spell to cast,
  *new:* until their player has 10 skeletons (those on the map from the start do not count).
- **Ogre-mages lay runes** under the nearest ground enemy within 14 tiles, away from their own side
  and from runes laid lately.
- **Sappers and demolition squads blow up** when they touch an enemy, unless a friend is beside them.
  *New:* they go after the nearest enemy on the ground or building within 12 tiles that has none of
  their own side beside it, and stop when the unit they were sent at dies, instead of blowing up where it was.
- **Mages and death knights, and sappers, go along** when their player sends a land attack.
  *New:* a caster goes when it can be seen and has 200 mana, even with an enemy near; before, it had to
  be idle with no enemy within 30 tiles.
- **Mages throw fireballs** (order 0x2b) at the nearest enemy within 15 tiles that is not a building.
  The game waits until one of its own units is near the enemy, or the mage is badly hurt.
- **Mages hide mages and death knights** (order 0x2d) near them, when there is no enemy to turn
  into a critter or to throw a fireball at. *New:* first an attacking one with 150 mana within 12 tiles.
  The game only does this for a mage that is attacking. A hidden mage
  casts nothing but its area spell, on workers and town halls.
- *New in 0.6.0:* **Mages turn enemy gryphon riders and dragons into critters** within 18 tiles.
- *New in 0.6.0:* **Death knights** cast **death coil** (order 0x33) at an enemy gryphon rider or dragon
  that stands still within 18 tiles, **haste** (0x35) a caster of their side that wears unholy armour
  within 16 tiles, and put **unholy armour** (0x36) on an attacking caster of their side with 150 mana
  within 12 tiles, in that order.
- *New in 0.6.0:* **Hidden or armoured casters go for the economy:** they drop their area spell (mages
  blizzard; death knights death and decay, or whirlwind (0x34) without it) on the nearest enemy worker
  carrying gold within 50 tiles; with none, on a keep, stronghold, castle or fortress; then on a town or
  great hall. Never with their own side within 3 tiles of the target.
- **Mages use their area spell** (order 0x2f) as soon as they have the mana for it; the game waits
  for three times as much. On buildings they, and death knights with theirs (0x38), no longer hold
  back when their own side is near.
- **Casters keep their mana** while no enemy is within 24 tiles (*new:* was 30).
- **Casters a computer trains** start with 125 mana.
- **New land units stay where they appear** until they are sent to attack, instead of walking to the
  edge of the base. Units that are on the map from the start are left alone.
- **Warships roam the map** when idle, as flyers do, instead of going between harbour and oil.
- **Raised skeletons** appear on the nearest free tile when something stands on the body.
- *New in 0.7.0:* **Gold mines are kept clear.** Around every gold mine with a computer's town hall
  within 9 tiles, the tiles up to 3 from the mine are marked "a computer wants to build here", the mark the
  computer's own site search skips, so it builds nothing against the mine. The player's own placement does
  not look at that mark. The marks go when no hall is near; tiles the game marked itself are left alone.
  In a game loaded from a save, marks made before the save stay until the end of the game.
- *New in 0.8.0:* **Computers keep their paths open when they build.** A site the game allows for a
  computer's worker is refused when it touches the worker's own town hall (a one-tile ring stays free, so
  workers reach the hall from every side), when it lies on the lane, three tiles wide, between that hall and
  a gold mine within 12 tiles, or on the lane between the hall or a lumber mill and the nearest trees its
  workers are cutting, within 20 tiles. Town halls and oil platforms are left to the game. When every site
  is refused, the computer builds nothing then and tries again later. Players' own placement is not changed.
- *New in 0.9.0:* **No walls and no split bases.** A computer's building may not stand between two
  buildings (or gold mines) on opposite sides; a farm may touch one other farm. And within 40 × 40 tiles
  around its nearest town hall, a flood fill of the ground units can walk on, with and without the new
  building, must show that every gold mine and building of that player that could reach the hall still
  can, and that the open ground does not fall into more pieces. These cost the most, so they are tried
  last, only for sites every other rule allows. If bases on small maps stop building, say so.

It only uses spells the computer has learned. Apart from the starting mana above it gives the
computer nothing. It changes no game file.

## Install

You need Warcraft II Remastered 1.0.2.3117 and the
[W2R Mod Loader](https://github.com/hastinbe/w2r-mod-loader-releases), core 2.324.0 or newer.

**The plugin** (all you need for the campaign and Custom Scenario): in the W2R Mod Loader app, find
**Smarter AI** in the plugin list and install it, approve what it asks for (`game.read`, `hooks.raw` and
`net.send`, see Capabilities), then start the game. It is not installed for you. The plugin is listed behind
the gear next to "N plugins loaded" on the title screen.

**The extension** (only for Arcade games): the host picks **Smarter AI** in the game's Extensions view
(Catalog tab); guests download it automatically. Every human player needs the plugin at the same version,
or it stays off for everyone.

**To remove it:** turn it off or remove it on the Installed tab, or `w2r-loader remove w2r-smarter-ai`.

## Where it is on

| Game | Plugin |
|---|---|
| Campaign, Custom Scenario | on |
| Arcade, with the Smarter AI extension, when every human player has the same build of the plugin | on |
| Arcade, when anyone has no loader, no plugin or another build of it | off for everyone |
| Any other multiplayer game, and the ladder | off |
| A recording of an Arcade game with the extension | as it was in the game, see below |
| Any other recording | off |

The extension (`smarter-ai-0.9.1.w2rx`) is only the switch. It cannot work without the plugin, and
says so in its manifest.

**How the lobby is checked.** Every plugin tells the lobby's host a fingerprint of its own DLL, and
the host tells everyone which players match. When the match starts, every machine compares that list
with the human players in the match, and the plugin acts only when they are the same. Observers count
as players here, since their machines run the match too.

**Recordings.** The loader records multiplayer games, not single-player ones. A recording needs the
same build of the plugin to play back right. With one human player the plugin is always on. With more,
each machine that played keeps a note of whether it was on (`arcade-games.txt` in the plugin's data
folder); on any other machine it is taken to have been on.

## Log

What the plugin does is written to the loader's log, `w2r\logs\w2r.log`, with the other plugins' lines.
Its detailed lines are at debug level, so they show only when the loader's log is set to debug. Useful when
reporting a problem.

## Capabilities

- `game.read`: looks up the game's units, players, spells and map by the loader's names.
- `hooks.raw`: hooks on `AiCast`, `UnitsUpdate`, `AiLaunchGroup`, `PlaceTrainedUnit`, `AiChoosePost`,
  `AiPassB`, `UnitCreate`, `SiteCheck` and `PresentFrame`, all named by the loader.
- `net.send`: the lobby check described under "Where it is on". Nothing else is sent.

It changes what computer players do, but only while it is on, so `affects_simulation` is false: the loader counts it in the lobby's plugin check (the fingerprint) only while the Smarter AI extension is on, as it does Classic Balance and Waypoint Assist for their modes.

While it is on in a match, it writes a line to `w2r.log` about every two minutes of game time (every 6000 cycles), "match so far at cycle N:", with what it has done (or "nothing yet"), and the same at the end of the match. So a game that is left or closed without a result still shows what it did.

## Build

```
rustup target add i686-pc-windows-msvc
cargo test
python tools/package.py
```

`package.py` makes the release build and puts the plugin zip and the extension in `dist\`.

## Not here

How each rule was ported, and what was left out and why, is in
[docs/PORT-NOTES.md](docs/PORT-NOTES.md).

- **Needs names from the loader:** at most two workers repairing, the new lumber limits for sharing
  workers between gold and wood, cannon towers, building closer to the town hall, and catapults and
  big ships that keep firing with their own side near the target.
- **Left out on purpose:** nudging stuck units, which the loader already does; training sappers,
  because every computer profile in the game asks for none, so that rule never trains any; and two
  rules that would also change the game for human players.

## Licence

MIT, see [LICENSE](LICENSE).
