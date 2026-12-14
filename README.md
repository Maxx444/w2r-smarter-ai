# Smarter AI 0.3.1 (EXPERIMENTAL)

> **EXPERIMENTAL. This has never been run in the game.** It builds and its unit tests pass, and that is
> all that is known. Expect bugs, and do not use it in games you care about.

A W2R Mod Loader plugin that makes Warcraft II's computer players use their casters,
sappers and warships better.

**Credit:** Ed Gorod (Mistral), author of the AI fix for War2Combat (`AI_fix.w2p`), the
`ai_fix_plugin` function in [War2Mod](https://github.com/Mistral-war2ru/War2Mod). Ported to Remastered and the
mod loader by Maxx444. The code here is new, written for Remastered and the loader; the ideas and rules are Mistral's.

- **Death knights raise dead** when bodies lie within 8 tiles and they have no better spell to cast.
- **Ogre-mages lay runes** under the nearest ground enemy within 14 tiles, away from their own side
  and from runes laid lately.
- **Sappers and demolition squads blow up** when they touch an enemy, unless a friend is beside them.
- **Idle mages and death knights, and sappers, go along** when their player sends a land attack.
- **Mages throw fireballs** (order 0x2b) at the nearest enemy within 15 tiles that is not a building.
  The game waits until one of its own units is near the enemy, or the mage is badly hurt.
- **Mages hide mages and death knights** (order 0x2d) near them, when there is no enemy to turn
  into a critter or to throw a fireball at. The game only does this for a mage that is attacking. A hidden mage
  casts nothing but its area spell, on workers and town halls.
- **Mages use their area spell** (order 0x2f) as soon as they have the mana for it; the game waits
  for three times as much. On buildings they, and death knights with theirs (0x38), no longer hold
  back when their own side is near.
- **Casters keep their mana** while no enemy is within 30 tiles.
- **Casters a computer trains** start with 125 mana.
- **New land units stay where they appear** until they are sent to attack, instead of walking to the
  edge of the base. Units that are on the map from the start are left alone.
- **Warships roam the map** when idle, as flyers do, instead of going between harbour and oil.
- **Raised skeletons** appear on the nearest free tile when something stands on the body.

It only uses spells the computer has learned. Apart from the starting mana above it gives the
computer nothing. It changes no game file.

## Install

You need Warcraft II Remastered 1.0.2.3110 and the
[W2R Mod Loader](https://github.com/hastinbe/w2r-mod-loader-releases), core 2.254.0 or newer. The plugin
is not in the plugin index. Both files are on the
[releases page](https://github.com/Maxx444/w2r-smarter-ai/releases).

**The plugin** (all you need for the campaign and Custom Scenario):

1. Close the game. Download `w2r-smarter-ai-0.3.1.zip` and do not unpack it.
2. In the W2R Mod Loader app, under Settings, turn on **Allow native plugins (DLLs) from files**.
3. On the Installed tab, choose **Install from file...** and pick the zip (or drop it on the window).
4. Approve what it asks for: `game.read`, `hooks.raw` and `net.send` (see Capabilities).
5. Start the game. The plugin is listed behind the gear next to "N plugins loaded" on the title screen.

Or on the command line:

```
w2r-loader allow-native-files on
w2r-loader install-file w2r-smarter-ai-0.3.1.zip
```

**The extension** (only for Arcade games): put `smarter-ai-0.3.1.w2rx` in
`Saved Games\Warcraft2Remastered\w2r\extensions\` and attach it to the game you host. Every human
player needs the plugin from the same zip; a copy you build yourself counts as another build.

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

The extension (`smarter-ai-0.3.1.w2rx`) is only the switch. It cannot work without the plugin, and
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
  `AiPassB`, `UnitCreate` and `PresentFrame`, all named by the loader.
- `net.send`: the lobby check described under "Where it is on". Nothing else is sent.

It changes what computer players do, so `affects_simulation` is true.

## Build

```
rustup target add i686-pc-windows-msvc
cargo test
python tools/package.py
```

`package.py` makes the release build and puts the plugin zip and the extension in `dist\`.

## Not tested, and not here

Nothing has been tested in the game. How each rule was ported, and what was left out and why, is in
[docs/PORT-NOTES.md](docs/PORT-NOTES.md).

- **Needs names from the loader:** at most two workers repairing, the new lumber limits for sharing
  workers between gold and wood, cannon towers, building closer to the town hall, and catapults and
  big ships that keep firing with their own side near the target.
- **Left out on purpose:** nudging stuck units, which the loader already does; training sappers,
  because every computer profile in the game asks for none, so that rule never trains any; and two
  rules that would also change the game for human players.

## Licence

MIT, see [LICENSE](LICENSE).
