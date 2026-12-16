# Porting AI_fix to Remastered: notes

What Mistral's `AI_fix.w2p` for War2Combat does, where each part sits in Warcraft II Remastered, and
what became of it here. Written 2026-12-14 for game build 1.0.2.3110 (base 0x400000) and loader core
2.254.0. Everything was read from the code of the two games; the port has since been tried in the game and works.

Short addresses (like `425b14`) are War2Combat's and mark the place the plugin hooks or patches. `0x4...`
addresses in the Remastered column are Remastered's. Spell names in brackets are inferred from order
numbers, costs and behaviour.

## Ported

| AI_fix | What it does | Remastered | In Smarter AI |
|---|---|---|---|
| tick routine | a computer's sappers next to an enemy blow up (order 0x14) | after `UnitsUpdate` | yes; not with a friend beside them |
| `42757e` | a computer's caster only looks for a spell with an enemy within 30 tiles | `AiCast` 0x4ca7e0 | yes |
| `427fae` | idle casters and sappers go along with an attack | `AiLaunchGroup` 0x4cc460 | yes, on the same ground only |
| `425d1c` | death knights raise dead, bodies within 8 tiles (order 0x32) | `AiCast` | yes, after the game's own choice |
| `424f94`, `424fd7`, `424f85` | ogre-mages lay runes, enemies within 14 tiles (order 0x37) | `AiCast` | yes; no runes near those of the last 1500 cycles (that number is a guess) |
| `40df71` | units made for a computer start with 125 mana | `PlaceTrainedUnit` | yes, casters only |
| `42558e`, `4256cc` | the mage's area spell (0x2f) needs its mana cost once, not three times | `AiCast` | yes |
| `425b14` | mages throw fireballs (0x2b) at any enemy that is not a building | `AiCast`, twin test 0x4ca9f0 | yes |
| `425b81`, `42626f` | area spells on buildings (0x2f, 0x38) ignore their own side nearby | `AiCast` | yes |
| `425c79`, `4255d2`, `425569` | mages hide mages and death knights (0x2d); a hidden mage only uses its area spell | `AiCast`, twin 0x4cb7c0 | yes, with its own choice of target |
| `4271e3` | new land units stay where they appear | `AiChoosePost` 0x4cd460 | yes |
| `49d934` | idle warships roam instead of going between harbour and oil | goal 6 becomes 4 before `AiPassB` 0x4cd020 | yes |
| `442e25` | a raised skeleton appears on a free tile | `UnitCreate` 0x4edf50 fails on a taken tile, then `PlaceTrainedUnit` | yes, only when the tile is taken |

Units are also made while a map loads, before the plugin knows whether it is on in this match. The
hooks on `AiChoosePost` and `UnitCreate` therefore act only inside `UnitsUpdate`.

## Open: needs a name from the loader

`hook_install` takes only published names, and these routines have none.

| AI_fix | What it does | Remastered |
|---|---|---|
| `439022`, `4390ad` | at most two workers repair; one condition less on what they repair | worker routine, 0x4db2xx to 0x4db58b |
| `4392c0`, `4392df` | lumber limits 2000 to 2235 and 500 to 1204 when sharing workers between gold and wood | same routine, 0x4db4d2 to 0x4db555 |
| `43a3ff` | the search for a building site starts at ring 1, not 6, so closer to the hall | 0x4dbb00 (`push 6` at 0x4dbb1c) |
| `40b1ab` | catapults and big ships keep firing with their own units near the target | 0x4a9bf0 (test at 0x4a9eb6); for human players too in AI_fix |
| `40eedd` | watch towers become cannon towers (0x62, 0x63) without a lumber mill, and every other time with a smithy; the game only makes guard towers | 0x4adbf0, which calls the start routine 0x4ad130 with mode 3 |

## Left out on purpose

- **Nudging stuck units** (tick routine): the loader already does this.
- **Any building trains any unit** (`40d9f6`, `40d9fc`) and **either race's buildings** (`455be8`, `475fd4`):
  these change the rules for human players too. They may suit a separate plugin or game mode in which one
  player has both races.
- **Training sappers** (`40fb09`): see below.

### Training sappers: why it is not here

At the end of the Gnomish Inventor's and Goblin Alchemist's training routine, which otherwise only makes
flying machines and zeppelins, AI_fix trains a sapper while the computer owns fewer than its profile wants.

That number is field +0x1f of the computer profile. All 83 profiles in `Rez\ai.bin` set it to 0 and never
change it, and nothing else fills it. War2Combat's `ai.bin` and Remastered's are the same file, byte for byte.
So the rule never trains a sapper in either game. Eleven of the 83 profiles build an inventor or alchemist
at all. A rule with a number of our own was considered and turned down: it would not be a port.

How it could be built, should profiles ever ask for sappers:

- **Wanted and owned:** wanted is the byte at `AiTechList` - 4, 0x30 bytes per player; owned is
  `AiCountTable[0x0e]`, a word per player.
- **When:** the game's idle step (0x4be820) counts the building's +0x6e up to the profile's delay, sets it to 0
  and runs the training routine. So after `UnitsUpdate`: the building (type 0x44 or 0x45) is complete, not
  busy, and +0x6e went from non-zero to 0.
- **Starting it,** as 0x4ad130 does for a unit: `TrainRequirement`, then `CostCheck`; take `ProductionCost` from
  `PlayerGold`, `PlayerLumber` and `PlayerOil`; add 1 to `UnitsInProduction`; on the building set bit 0x10 in
  +0x1c, +0x6e = 0, the word at +0x25 = 0x175, +0x6c = 0, +0x6d = the type, the word at +0x70 = twice
  `UnitTypeBuildTime`; then `OrderSet` with 0x25.

## Unit fields used

| Offset | Meaning |
|---|---|
| +0x18, +0x1a | tile x, y |
| +0x1c | flags; 0x10 = busy making something |
| +0x1e | state; low four bits clear = alive on the map, 0x80 = complete |
| +0x22, +0x26, +0x27, +0x2c | health, mana, type, owner |
| +0x2e, +0x2f | order, next order |
| +0x44 | how long the unit stays hidden |
| +0x4c | marks: 0x2 and 0x20 = already chosen by a caster |
| +0x58, +0x5e, +0x5f | a computer unit's post, goal and goal flags |

## Open questions

- Does each ported rule do in a match what the code says it should? None has been seen working.
- Is raise dead's order always carried out inside `UnitsUpdate`? If not, the skeleton's free tile rule does not act.
- Does the Arcade screen accept the extension? `w2r-loader extensions check` does.
- Do the machines in a multiplayer Arcade game stay in step?
