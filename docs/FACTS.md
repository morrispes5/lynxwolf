# Lynxwolf: Facts

Written by `tests/docs/facts.rs` from the level files and the code. Do not edit it by hand:
change the game, then run `WRITE_DOCS=1 cargo test --test docs`. CI fails when this file
and the game disagree, so when another document disagrees with this one, this one is right.

## Numbers

| What | Value |
|---|---|
| Stages | 30 |
| Stages the leaderboard takes | 1 to 30 |
| Traps placed | 283, of 16 kinds |
| Coins in the stages | 440 |
| Songs | 12 |
| Moods | 17 (one is for dev levels) |
| Things in the shop | 24 for 865 coins in all |
| Coins for a first clear | 5 |
| Coins for a page | 5 |
| Coins for a daily quest | 10 |
| Daily quests | 3 a day |
| Ways to catch a sheep | Caged, Cornered, Crushed, Lured, Stomped |
| Save version | 14 |
| Gravity | 620 px/s2 |
| Run | 90 px/s |
| Jump | 230 px/s, 2.7 tiles up |

## Stages

| # | Name | Size | Mood | Biome | Song | Sheep | Catches | Coins |
|---|---|---|---|---|---|---|---|---|
| 1 | Hungry Start | 64x17 | Dusk | Forest | Hunt | Runner | Cornered | 12 |
| 2 | Lantern Path | 66x17 | Nightfall | Forest | Hunt | Runner | Cornered, Lured | 13 |
| 3 | Crumbling Bridge | 74x17 | Moonrise | Logs | Hunt | Runner | Caged, Cornered | 12 |
| 4 | Swamp Bale | 66x17 | Bog | Forest | Mire | Runner | Cornered, Lured | 12 |
| 5 | Fog Walk | 86x17 | Whiteout | Forest | Frost | WolfDisguise | Crushed, Stomped | 12 |
| 6 | Lantern Row | 83x17 | LanternCamp | Forest | Lantern | Runner | Caged, Cornered | 12 |
| 7 | Ghost Hall | 86x17 | Hollow | Rocky | Hollow | Runner | Caged, Cornered | 12 |
| 8 | Fang Ceiling | 80x17 | Cavern | Rocky | Hollow | WolfDisguise | Crushed, Stomped | 12 |
| 9 | Fake Flag Ridge | 96x17 | Ridge | Rocky | Storm | Runner | Cornered, Lured | 12 |
| 10 | The Sheep Who Wasn't | 130x17 | FullMoon | Forest | Moonrise | WolfDisguise | Crushed, Stomped | 16 |
| 11 | Storm Crossing | 112x17 | Storm | Logs | Storm | Runner | Cornered, Lured | 12 |
| 12 | Aurora Steps | 104x17 | Aurora | Rocky | Frost | WolfDisguise | Crushed, Stomped | 12 |
| 13 | Deepwood Hollow | 110x17 | Deepwood | Forest | Hollow | Runner | Caged, Cornered | 12 |
| 14 | Cinder Run | 116x17 | Ashfall | Rocky | Ember | Runner | Cornered, Lured | 12 |
| 15 | Eclipse | 124x17 | Eclipse | Forest | Ember | WolfDisguise | Crushed, Stomped | 12 |
| 16 | Rising Mire | 112x17 | Bog | Logs | Mire | Runner | Cornered, Lured | 12 |
| 17 | Swing Hall | 116x17 | Cavern | Rocky | Clockwork | WolfDisguise | Crushed, Stomped | 12 |
| 18 | Sunken Belfry | 118x17 | Hollow | Rocky | Hollow | Runner | Caged, Cornered | 12 |
| 19 | Pendulum Pines | 120x17 | Storm | Forest | Clockwork | Runner | Cornered, Lured | 12 |
| 20 | First Light | 138x17 | Dawn | Forest | Dawnbreak | WolfDisguise | Crushed, Stomped | 15 |
| 21 | The Hayloft | 52x26 | Dusk | Logs | Tower | Runner | Cornered, Lured | 16 |
| 22 | Cellar Stairs | 46x26 | Cavern | Rocky | Hollow | WolfDisguise | Crushed, Stomped | 17 |
| 23 | The Lever House | 52x26 | LanternCamp | Logs | Lantern | Runner | Caged, Cornered | 21 |
| 24 | Burrow Town | 50x26 | Bog | Forest | Mire | Runner | Cornered, Lured | 18 |
| 25 | The Chimney | 36x44 | Ridge | Rocky | Storm | Runner | Cornered, Lured | 20 |
| 26 | Mud Cellar | 54x26 | Bog | Logs | Mire | Runner | Cornered, Lured | 19 |
| 27 | Twin Towers | 56x32 | Aurora | Rocky | Frost | WolfDisguise | Crushed, Stomped | 20 |
| 28 | The Clock Barn | 60x26 | Deepwood | Forest | Clockwork | Runner | Cornered, Lured | 19 |
| 29 | Under the Hill | 56x26 | Ashfall | Rocky | Ember | WolfDisguise | Crushed, Stomped | 20 |
| 30 | The Flock's Keep | 64x32 | Dawn | Rocky | Dawnbreak | Runner | Cornered, Lured | 22 |

## What stands in each stage

Positions are in the level files.

| # | Traps | Objects |
|---|---|---|
| 1 | HiddenSpike | - |
| 2 | HiddenSpike x3 | Bell, Spring |
| 3 | DecoySheep, FakeGround x4, FallingCrate x2, HiddenSpike x3 | Cage, Lever |
| 4 | BounceBale x2, HiddenSpike x3 | Bell |
| 5 | FogInverter x2, TrollPlatform x2 | Rope |
| 6 | FlameJet x3, WindGust x2 | Cage, Lever, Spring |
| 7 | DecoySheep, GhostBlocks x4, IronGate x2 | Cage, Lever |
| 8 | CeilingFangs x3, FallingCrate x2 | Rope |
| 9 | DecoySheep, FakeCheckpoint x2, IronGate x2, TrollPlatform x2 | Bell |
| 10 | BounceBale, CeilingFangs, DecoySheep, FakeCheckpoint, FakeGround, FallingCrate, FlameJet, FogInverter, GhostBlocks x2, HiddenSpike x2, IronGate, TrollPlatform, WindGust, WolfInSheepSkin | Rope |
| 11 | DecoySheep, FakeGround, FlameJet x2, GhostBlocks x2, HiddenSpike, IronGate, TrollPlatform, WindGust | Bell, Spring |
| 12 | BounceBale, CeilingFangs x3, FakeCheckpoint, FallingCrate, FogInverter, HiddenSpike x2, TrollPlatform | Rope |
| 13 | BounceBale, CeilingFangs, FakeCheckpoint, FakeGround, FogInverter, HiddenSpike x3, IronGate, TrollPlatform | Cage, Door, Lever x2 |
| 14 | DecoySheep, FakeCheckpoint, FlameJet x7, GhostBlocks x3, HiddenSpike, IronGate, WolfInSheepSkin | Bell |
| 15 | CeilingFangs x2, DecoySheep, FakeCheckpoint, FakeGround, FogInverter, GhostBlocks x3, HiddenSpike, IronGate, WindGust x2, WolfInSheepSkin | Rope |
| 16 | FakeGround, GhostBlocks, HiddenSpike, MudTide x5 | Bell |
| 17 | FakeCheckpoint, IronGate, Pendulum x8, WolfInSheepSkin | Rope |
| 18 | FakeGround, HiddenSpike, MudTide x7, Pendulum x3, WindGust | Cage, Lever, Spring |
| 19 | DecoySheep, FakeCheckpoint, FlameJet, GhostBlocks, HiddenSpike x2, Pendulum x6, WindGust | Bell |
| 20 | CeilingFangs x2, DecoySheep, FlameJet, HiddenSpike, MudTide x6, Pendulum x7, WindGust, WolfInSheepSkin | Rope |
| 21 | CeilingFangs, DecoySheep, FakeGround x2, FallingCrate, FlameJet, HiddenSpike x3 | Bell |
| 22 | CeilingFangs, FakeGround, FlameJet x2, GhostBlocks, HiddenSpike x2, IronGate, Pendulum, WolfInSheepSkin | Rope |
| 23 | CeilingFangs, DecoySheep, FakeGround, FallingCrate, FlameJet, HiddenSpike, IronGate, Pendulum | Cage, Door x2, Lever x3 |
| 24 | FakeGround, FlameJet, HiddenSpike, MudTide x3, Pendulum | Bell, Burrow x10 |
| 25 | DecoySheep, FallingCrate, FlameJet, GhostBlocks, HiddenSpike x2, TrollPlatform, WindGust | Bell, Spring |
| 26 | FakeGround, FlameJet, GhostBlocks, HiddenSpike, MudTide x3, Pendulum | Bell, Door, Lever |
| 27 | CeilingFangs, DecoySheep, FallingCrate, FlameJet, HiddenSpike x2, IronGate, WindGust x2 | Rope, Spring |
| 28 | DecoySheep, FlameJet x4, GhostBlocks x2, Pendulum x6 | Bell |
| 29 | FlameJet x3, FogInverter, HiddenSpike x3, IronGate, MudTide, Pendulum x2, WolfInSheepSkin | Burrow x4, Door x2, Lever x2, Rope |
| 30 | CeilingFangs, FakeCheckpoint, FlameJet x3, GhostBlocks x2, HiddenSpike, Pendulum, TrollPlatform, WindGust, WolfInSheepSkin | Bell, Burrow x2, Door x2, Lever x2 |

## Where each trap stands

| Trap | Stages |
|---|---|
| BounceBale | 4, 10, 12, 13 |
| CeilingFangs | 8, 10, 12, 13, 15, 20 to 23, 27, 30 |
| DecoySheep | 3, 7, 9 to 11, 14, 15, 19 to 21, 23, 25, 27, 28 |
| FakeCheckpoint | 9, 10, 12 to 15, 17, 19, 30 |
| FakeGround | 3, 10, 11, 13, 15, 16, 18, 21 to 24, 26 |
| FallingCrate | 3, 8, 10, 12, 21, 23, 25, 27 |
| FlameJet | 6, 10, 11, 14, 19 to 30 |
| FogInverter | 5, 10, 12, 13, 15, 29 |
| GhostBlocks | 7, 10, 11, 14 to 16, 19, 22, 25, 26, 28, 30 |
| HiddenSpike | 1 to 4, 10 to 16, 18 to 27, 29, 30 |
| IronGate | 7, 9 to 11, 13 to 15, 17, 22, 23, 27, 29 |
| MudTide | 16, 18, 20, 24, 26, 29 |
| Pendulum | 17 to 20, 22 to 24, 26, 28 to 30 |
| TrollPlatform | 5, 9 to 13, 25, 30 |
| WindGust | 6, 10, 11, 15, 18 to 20, 25, 27, 30 |
| WolfInSheepSkin | 10, 14, 15, 17, 20, 22, 29, 30 |

## Where each mood and biome is

| Look | Stages |
|---|---|
| Night | - |
| Dusk | 1, 21 |
| Nightfall | 2 |
| Moonrise | 3 |
| Bog | 4, 16, 24, 26 |
| Whiteout | 5 |
| LanternCamp | 6, 23 |
| Hollow | 7, 18 |
| Cavern | 8, 17, 22 |
| Ridge | 9, 25 |
| FullMoon | 10 |
| Storm | 11, 19 |
| Aurora | 12, 27 |
| Deepwood | 13, 28 |
| Ashfall | 14, 29 |
| Eclipse | 15 |
| Dawn | 20, 30 |
| Forest (ground) | 1, 2, 4 to 6, 10, 13, 15, 19, 20, 24, 28 |
| Rocky (ground) | 7 to 9, 12, 14, 17, 18, 22, 25, 27, 29, 30 |
| Logs (ground) | 3, 11, 16, 21, 23, 26 |

## Songs

Moonrise also plays on the title and in the menus, The Den in the shop.

| Song | In code | Tempo | Loop | Stages |
|---|---|---|---|---|
| MOONRISE | `Moonrise` | 100 bpm | 96 s | 10 |
| THE DEN | `Den` | 92 bpm | 63 s | - |
| THE HUNT | `Hunt` | 112 bpm | 86 s | 1 to 3 |
| MUD BOOTS | `Mire` | 104 bpm | 74 s | 4, 16, 24, 26 |
| THIN ICE | `Frost` | 84 bpm | 69 s | 5, 12, 27 |
| LANTERN WALTZ | `Lantern` | 138 bpm | 63 s | 6, 23 |
| HOLLOW WOOD | `Hollow` | 92 bpm | 63 s | 7, 8, 13, 18, 22 |
| EMBER RUN | `Ember` | 128 bpm | 75 s | 14, 15, 29 |
| HEADWIND | `Storm` | 144 bpm | 67 s | 9, 11, 25 |
| TICK TOCK | `Clockwork` | 108 bpm | 71 s | 17, 19, 28 |
| UPSTAIRS | `Tower` | 122 bpm | 79 s | 21 |
| DAWNBREAK | `Dawnbreak` | 116 bpm | 83 s | 20, 30 |

## Coats

The grey wolf is there from the start and has no skill. Each other coat is won from a totem.

| Coat | Skill | What it does | Totem in stage | Out of reach without |
|---|---|---|---|---|
| Glacier | HIGH JUMP | JUMPS ONE TILE HIGHER | 4 | - |
| Cinder | FIRE HIDE | FLAME JETS DO NOT BURN | 6 | DOUBLE JUMP |
| Bracken | LIGHT STEP | DARK TURF DOES NOT CRUMBLE | 8 | - |
| Orchid | CLEAR SIGHT | EVERY TRAP SHOWS ITS WARNING | 10 | - |
| Tempest | DOUBLE JUMP | JUMP AGAIN IN THE AIR | 12 | HIGH JUMP |
| Dune | STEADY | WIND DOES NOT PUSH YOU | 14 | FIRE HIDE |

## Shop

Looks and title songs only, for coins found in the game. There is no real money.

| Good | Kind | Coins |
|---|---|---|
| WOOL SCARF | Gear | 15 |
| BELL COLLAR | Gear | 20 |
| STRAW HAT | Gear | 30 |
| FLOWER CROWN | Gear | 40 |
| NIGHTCAP | Gear | 40 |
| GOGGLES | Gear | 50 |
| WITCH HAT | Gear | 75 |
| SHEEP KING'S CROWN | Gear | 150 |
| LEAVES | Trail | 25 |
| BUBBLES | Trail | 30 |
| SNOW | Trail | 40 |
| SPARKS | Trail | 50 |
| STARS | Trail | 80 |
| THE DEN | Song | 20 |
| THE HUNT | Song | 20 |
| MUD BOOTS | Song | 20 |
| THIN ICE | Song | 20 |
| LANTERN WALTZ | Song | 20 |
| HOLLOW WOOD | Song | 20 |
| EMBER RUN | Song | 20 |
| HEADWIND | Song | 20 |
| TICK TOCK | Song | 20 |
| UPSTAIRS | Song | 20 |
| DAWNBREAK | Song | 20 |

## Daily quests

A day never has two quests of one family. The numbers and names in the lines are examples.

| Quest | Family | Offered when |
|---|---|---|
| CLEAR 3 STAGES | Clear | always |
| CLEAR STAGE 7 | Clear | always |
| CLEAR A STAGE OF ACT II | Clear | stages of two acts are open |
| CLEAR A STAGE WITH NO DEATHS | Flawless | always |
| 2 DEATHLESS CLEARS IN A ROW | Flawless | 3 open stages are cleared |
| CLEAR STAGE 7 UNDER 0:45 | Speed | an open stage has a best time |
| BEAT YOUR 0:41.25 ON STAGE 7 | Speed | a best run has a death in it |
| LURE A SHEEP WITH A BELL | Catch | an open stage has that way to catch |
| FIND A NEW SECRET PAGE | Secret | an open stage has a page not found |
| GET TROLLED 10 TIMES | Trolled | always |
| COLLECT 5 NEW COINS | Coins | open stages hold enough coins not taken |
| CLEAR A STAGE IN DUNE COAT | Coat | that coat is owned |

## Streak rewards

Paid each time a streak reaches the length. After the last one, its coins again every 30 days.

| Days in a row | Coins |
|---|---|
| 3 | 15 |
| 7 | 30 |
| 14 | 60 |
| 30 | 100 |

## Trophies

On their own screen, opened from the daily quests. They are read from the save and give nothing.

| Trophy | What to do |
|---|---|
| FIRST BITE | CATCH YOUR FIRST SHEEP |
| ONE LONG NIGHT | CLEAR EVERY STAGE OF ACT I |
| NIGHT SHIFT | CLEAR EVERY STAGE OF ACT II |
| UP WITH THE SUN | CLEAR EVERY STAGE OF ACT III |
| NOSY WOLF | FIND A SECRET PAGE |
| BEDTIME READING | FIND EVERY PAGE OF ACT I |
| LATE FEES | FIND EVERY PAGE OF ACT II |
| THE WHOLE STORY | FIND EVERY PAGE OF ACT III |
| SWEPT CLEAN | TAKE EVERY COIN OF ONE STAGE |
| FIVE WAYS HOME | CATCH A SHEEP EACH OF FIVE WAYS |
| SHEEP SCHOLAR | EVERY WAY OF CATCH ON EVERY STAGE |
| NOT A SCRATCH | CLEAR A STAGE, NO DEATHS, IN GREY |
| UNTROLLABLE | CLEAR 10 STAGES LIKE THAT |
| HILL LEGEND | CLEAR EVERY STAGE LIKE THAT |
| FRESH FUR | WIN A COAT FROM A TOTEM |
| FULL WARDROBE | WIN EVERY COAT |
| TIDY DAY | FINISH ALL QUESTS OF ONE DAY |
| SEVEN MOONS | KEEP A STREAK OF 7 DAYS |
| BUSY PAWS | FINISH 50 DAILY QUESTS |
| PROUDLY TROLLED | GET TROLLED 1000 TIMES |
| OWL'S CUSTOMER | BUY SOMETHING IN THE SHOP |
| THE OWL RETIRES | BUY EVERYTHING IN THE SHOP |
| VEGETARIAN WOLF | CLEAR WITHOUT TOUCHING EVEN FADED COINS |
| PROFESSIONAL VICTIM | DIE 100 TIMES |
| YOU AGAIN?! | DIE TO THE SAME TRAP 10 TIMES |
| WHO'S HUNTING WHO? | GET BITTEN BY THE GOAL SHEEP 50 TIMES |
| SHERLOCK WOLF | FIND EVERY SECRET PAGE |
| CAPITALIST WOLF | TAKE EVERY COIN IN THE GAME |
| PERFECT PREDATOR | CLEAR 1-30 IN ORDER WITHOUT DYING |
