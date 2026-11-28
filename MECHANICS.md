# MyHomeTowerDefense — mechanics sheet

There is no original game to measure: everything comes from the person's request
("four artillery types, upgradable five times, different destruction power and fire speed;
zombies; each level a small real map field in another direction with real street names").
Where the request gives no number, the value is **estimated** (my design), and was checked
with a simulated player (`cargo test balance_report`): a mixed set of guns wins levels 1–5,
level 8 beats a simple bot.

Units: distances are in screen pixels of the playing field; **1 px = 0.6 m** of real ground.

## Map and levels (source: request + estimated sizes)
| Value | Number | Source |
|---|---|---|
| Street source | OpenStreetMap (Overpass API), roads with a `highway` tag | decided (Google Maps needs a paid key) |
| Player location | IP lookup (ipwho.is → ipapi.co → ip-api.com) or typed place (Nominatim) | request "location of the user" |
| Field size | 1000 × 740 px = 600 m × 444 m | estimated ("small field doable on a screen") |
| Extra border loaded | 220 px (132 m) on each side | estimated |
| Level 1 (first map) | centred on the player's location | request |
| Next map | right next to the map just defended (maps touch): 600 m east/west, 444 m north/south, 750 m diagonal | person, round 3 ("you choose the direction … so you cover more ground") |
| Choosing | after all waves of a map are defended the game asks "Where should your next cover map be?"; the player points: N, NE, E, SE, S, SW, W, NW (buttons or clicking a ? square) | person, round 3 |
| Already defended tile in that direction | skipped: the next free tile further in the same direction is used | estimated |
| After choosing | overview of all defended maps joined together with the new map added (a larger part of the map), then "Defend this map" | person, round 3 |
| Quest | 3–5 maps: quest 1 = 3 maps, quest 2 = 4, quest 3 and later = 5 | person, round 3 ("3–5 level maps"); exact split estimated |
| Quest bonus | +1000 × quest number points | estimated |
| Difficulty level | +1 for every map played (all quests) | estimated |
| Sample town | one endless made-up town, so neighbouring sample maps join up too | estimated |
| Zombie routes | 2 (levels 1–2), 3 (level 3+), shortest real street path from a field edge to the safe house | estimated |
| Safe house | street junction nearest the field centre (named street preferred) | estimated |
| Offline fallback | made-up sample town (grid with jitter, invented names) | estimated |

## Artillery (estimated)
Each gun has level 1 + **5 upgrades** (max level 6). Per upgrade: damage ×1.4, fire rate +12 %,
range +6 %, blast radius +8 %. Tesla Coil: +1 hit at levels 3 and 5.
Upgrade price from level L = base cost × (0.5 + 0.25·L), rounded to 5. Selling refunds 70 % of all money spent on that gun.

| Gun | Cost | Damage | Shots/s | Range px | Blast px | Special |
|---|---|---|---|---|---|---|
| 1 Berserker Gatling (triple-barrel plasma minigun) | 60 | 6 | 6.0 | 110 | – | instant hit |
| 2 Fenrir Railgun (magnetic rails) | 100 | 35 | 1.0 | 130 | 32 | slug 450 px/s, aims ahead |
| 3 Mjölnir Howitzer | 150 | 95 | 0.35 | 230 | 55 | 1.1 s arcing shell, can't hit closer than 60 px |
| 4 Odin's Tesla Spire | 130 | 22 | 1.5 | 100 | – | chains to 3 zombies within 75 px, −20 % damage per jump |
| 5 Surtr Flamethrower (round 4) | 90 | 4 per shot to every draugr in a 44° cone | 5.0 | 85 | – | sets them burning: 9 dmg/s for 3 s (upgrades: burn ×1.3 and +0.3 s per level); burning draugr show little flames |

| 6 Heimdall Flak (round 5) | 120 | 16 | 2.5 | 170 | 18 | **the only gun that hits flyers**; also hits ground targets; prefers flyers; shell 600 px/s; air bursts only hurt flyers, ground bursts only walkers |

| 7 Eir's Healing Hut (round 6) | 110 (medium) | – | – | – | – | no weapon: revives 1 person in the longhouse every 10 s (level 1), 9, 8, 7, 6, 5 s (level 6) |

| 8 Einherjar Barracks (round 16) | 130 | soldiers: 12 per arrow | 1 / 0.8 s | 75 | – | no gun: sends soldiers (see below) |

## Round 17 (person's requests) — version 0.4.0
- **Realms** (overall levels, by map number): map 1 Midgard (guns 1–6), map 2 Ragnarök (+ Healing Hut), map 3 and later
  Valhalla (+ Barracks). Locked cards show a padlock; building a locked kind is refused. A banner at the start of map 2 / 3
  announces the unlock. (Interpreted "level" as the map number.)
- **Name box**: typed characters are thrown away while no text box is open, and the buffer is emptied when the high-score
  name box opens.
- **Overcrowding fix**: see "Healing hut, overcrowding and new blocks".

## Round 16 (person's requests) — version 0.4.0
- **Hut size**: size = 1 + distance to the longhouse ÷ distance from the longhouse to the map edge in the same direction
  (1.0 … 2.0). Footprint radius 15 + 16.5 × (size − 1) px. Healing hut interval = normal interval ÷ size.
- **Barracks**: a soldier every 13 − level s (12 … 7 s), at most 3 out per barracks. Soldier: speed 30 px/s, health
  40 × size, arrows 12 × size damage every 0.8 s at the nearest ground enemy within 75 px (not flyers, ants or iron draugr);
  enemies touching a soldier do 10 × (their size ÷ 9) damage/s. A soldier claims the nearest unescorted walking citizen,
  walks beside it (citizen can't be hurt while its soldier is within 18 px), and both are gone when the citizen reaches the
  door. Clicking a soldier (within 11 px) toggles stop/go; a stopped soldier holds its spot and keeps shooting. Selling a
  barracks keeps its soldiers. Numbers estimated.
- **Wolves hunt citizens**: a ghost wolf (not yet at the longhouse) picks the nearest unescorted walking citizen within
  110 px and follows it at 27 px/s (citizens walk 20 px/s); its touch kills in 0.3 s (others 0.6 s). Afterwards it prowls
  on along a new route from where it is. Numbers estimated.

## Round 15 (person's requests) — version 0.4.0
- **Gun targets**: each gun has a list of ignored kinds (empty = "any enemy", the default). The selected gun's panel shows
  the kinds of the current wave (plan + queued + on the map; wave 1's before the first wave) that the gun can hurt;
  clicking one toggles it, "Any enemy" clears the list. Saved with the game.
- **Citizens**: a healing hut no longer adds a person directly. Every interval (10 s → 5 s) a citizen steps out and walks
  at 20 px/s towards the longhouse; its direction drifts randomly (turn rate ±2.5/s², clamped ±0.9 rad, steering 2 rad/s
  back towards the house). Touching any ground enemy for 0.6 s kills it. Click (within 11 px) toggles stop / go. Within
  30 px of the longhouse it waits at the door; one citizen goes in every 1.5 s (+1 person, or overcrowding if full).
  Numbers estimated.
- **Muspel fire giant** (end boss): in each of waves 8–10 a 50 % chance that one comes near the end of the wave. Health 900,
  speed 18, size 17, reward $120, 400 points × level. Strength: wave 8 → 1, wave 9 → 1–2, wave 10 → 1–3 (random).
  Strength 1/2/3: throwing range 90/130/170 px, health ×1/×1.6/×2.3, a fireball on the longhouse kills 2/3/4 people.
  A fireball every 3 s at the nearest citizen in range, else at the longhouse if in range (not once the giant stands
  at the longhouse — then it attacks directly); citizens within 16 px of the burst die. Fireballs fly at 160 px/s.
  Every weapon hurts it. Numbers estimated.
- Balance (simulated player, specialists near the longhouse): Lukewarm wins maps 1–8; Grim wins 1–5 (map 5 with 21 of
  300 people left) and loses map 8; Death March survives map 1 only.

## Round 12 (person's requests)
- **Sound button** in the in-game top bar (speaker picture: waves = on, red ✗ = off; hover shows a hint). M still works.
- **Resizable window**: everything is drawn into a fixed 1280×800 picture and scaled to fit the window (keeping its
  shape, black bars on the sides or top/bottom); mouse positions are converted back, so clicks land where they look.
- **New enemy card**: the first time each creature kind appears in a run, the game pauses and a card shows its picture,
  description, health, speed, size, reward, points, people killed per second, first wave, what can hurt it and a tip.
  "Got it" / Enter / Space / Esc closes it. Cards already seen are remembered in the save; a new run shows them again.

## Round 9 (person's requests)
- **Escalations** ("with raised levels all draugr can have three escalations — not faster, but bigger and stronger"):
  stage = clamp((map level − 1) div 2 + (wave ≥ 6 ? 1 : 0) − 1, 0, 3) → maps 1–2: none; map 3–4: I from wave 6;
  map 5–6: I, then II from wave 6; map 7–8: II, then III from wave 6; map 9+: III.
  | Stage | Size | Health | Reward & points | Speed |
  |---|---|---|---|---|
  | I | ×1.25 | ×1.6 | ×1.5 | same |
  | II | ×1.5 | ×2.2 | ×2.0 | same |
  | III | ×1.75 | ×2.8 | ×2.5 | same |
  Bigger draugr also kill more people per second at the longhouse (the kill rate grows with size², unchanged formula).
  Shown with a bronze/silver/gold aura and 1–3 chevrons, and "Escalation I/II/III" in the side panel. Numbers estimated.
  Balance (simulated player): Lukewarm wins maps 1–8; Grim wins maps 1–5 and loses map 8; Death March is lost from map 1.
- **Wolf sound**: the howl (330–590 Hz) is replaced by a low snarling growl around 92 Hz with a throaty rattle; volume 0.3
  (was 0.45).
- **Typing in the address box**: confirmed working by the person.

## Round 8 (person's requests)
- **Quest = 3×3 square of maps** ("the centre and all the surroundings", 9 maps). Quest 1's square is centred on home.
  During a quest the next map must be inside the square: compass buttons point to the first undefended map that way inside
  the square; any other undefended map of the square can be clicked on the overview. When all 9 are defended the quest is
  complete (+1000 × quest number points) and the player points to a neighbouring square (its nearest undefended map) for
  the next quest.
- **Resume**: quitting (closing the window or Cmd/Alt+Q) saves; the game is also saved every 5 s and at every map change.
  Next start continues automatically (paused, with a "Welcome back" note): same quest, defended maps, map, guns (a running
  upgrade counts as finished), money, people, blocks and score; the running wave is replayed. "Menu" saves and goes to the
  title, where "Continue saved game" brings it back. A lost run deletes the save. File: `~/.myhometowerdefense/save.json`.
- **High-score name**: a lost run that makes the top 10 asks for a name (up to 16 letters, Enter saves; last name is offered
  again). The list shows name, score, map level, difficulty and date.
- **Grave ants**: always whole dozens (12; 24 from wave 8), from wave 4, one tight swarm on one route (0.12 s apart).
  Health 8, speed 42, reward $1, 3 points × level. **Only the flamethrower can hurt them.**
- **Iron draugr**: from wave 5 (wave÷5 × difficulty count). Health 120, speed 26, size 11, reward $20, 50 points × level.
  **Only the Tesla Spire can hurt it.**
- Specialists (Flak → flyers, Flamethrower → ants, Tesla → iron) shoot their special prey first.
- **Help (H or the Help button)**: tab 1 lists all 8 creature kinds with health, speed, size, reward, points, people killed
  per second, first wave and what can hurt them; tab 2 lists all 7 buildings plus the longhouse block with cost, damage,
  rate, range, special, what they can hit and upgrade prices. The game pauses while help is open.
- Balance (simulated player that builds the specialists near the longhouse): Lukewarm and Grim win maps 1, 3, 5 and 8;
  Death March survives map 1 (44 of 100 people) and loses from map 3. A player without a Tesla/flamethrower near the
  longhouse loses to iron draugr/ants that reach it.

## Waves come by themselves (person's request, round 7)
Wave 1 starts with W (or the wave button). After that every next wave starts **automatically 3 s after** the current wave
is either destroyed, or its last draugr still on the way has reached the longhouse and begun killing people
(no guessed timer: the game checks the real zombies). W / the button calls the next wave early (and pays the wave bonus
at once). The panel shows "Wave N comes by itself in ≈X s" (estimated from the slowest draugr's remaining way) and,
during the 3 s, the reason. The 3 s delay is estimated.

## Ghost wolf / varg (person's request, round 7; numbers estimated)
| Health | Speed px/s | Reward $ | Points (× level) | Size px | People killed / s |
|---|---|---|---|---|---|
| 60 | 48 (medium: walker 38, runner 70) | 8 | 15 | 8.5 (drawn ×1.3) | ≈0.8 |
Appears from wave 3 (wave÷3 per wave × difficulty count factor), at one of the street entries like the others, but
leaves the streets: it prowls in an arc around the longhouse (4 waypoints, 90–180° around, radius shrinking) and
attacks from a different side. Ground unit: every gun can hit it. Howls when it appears.

## Upgrade time (person's request, round 6)
An upgrade is paid at once but takes time; the gun does not fire (the hut does not heal) until it is done.
Level 1→2: 3 s, 2→3: 4.75 s, 3→4: 6.5 s, 4→5: 8.25 s, 5→6: 10 s (linear from 3 s to 10 s; steps estimated).
A gold ring and the seconds left show on the gun; another upgrade can't be started meanwhile.

## Healing hut, overcrowding and new blocks (person's request, round 6; prices estimated)
- Each hut revives one person per interval while the longhouse has room.
- If a citizen arrives while the longhouse is full (people shown = room, e.g. 100 of 100), the house is overcrowded: that
  citizen costs one person (−5 × level points) and the hut is marked "overcrowded" (it then costs a person per interval
  instead of sending citizens). **Round 17 fix:** the mark is cleared every frame in which the longhouse has room
  (people shown < room), so a hut is never shown overcrowded while there is space.
- New block ("enlarge the centre"): click the longhouse or press B. Cost 100 + 50 × blocks already built $, takes 5 s,
  adds room for 25 people and ends overcrowding of all huts. Built blocks appear around the longhouse.

Air defense request (person, round 5): "flying monsters that fly slowly, and a weapon that can fire on the ground and in
the air — the only weapon, so it's air defense". All other guns (Gatling, Railgun, Howitzer, Tesla, Flamethrower) cannot
target or splash flyers.

Flamethrower request (person, round 4): "medium kill power, zombies with little flames lose power after an amount of time" —
built as direct damage ≈ 20/s per draugr in the cone plus burning damage over time; numbers estimated.

Theme (person's request, round 2): "future, techno, Viking" — names, neon night look, runes, undead Viking
zombies (draugr), longhouse as the safe house. Numbers unchanged by the theme.

Blast damage falls from 100 % at the centre to 50 % at the edge. Guns aim at the zombie furthest along its route.
Gun footprint radius 15 px; not on a street (road half-width + 12 px), not within 34 px of the safe house, not overlapping another gun.

## Zombies (estimated)
| Kind | Health | Speed px/s | Reward $ | People killed / s at the longhouse | Points (× level) | Size px |
|---|---|---|---|---|---|---|
| Walker (draugr) | 50 | 38 | 5 | 0.9 | 10 | 9 |
| Runner (wave 3+) | 30 | 70 | 6 | 1.0 | 15 | 8 |
| Brute with shield and helmet (wave 4+) | 220 | 24 | 15 | 1.4 | 40 | 12.5 |
| Boss / draugr jarl (waves 5 and 10) | 1500 | 20 | 100 | 2.7 | 300 | 18 |
| Flyer / wraith (round 5; from wave 2, wave÷2 per wave × difficulty count) | 70 | 18 (slow) | 12 | 1.1 | 25 | 10 (drawn ×1.5) |

Flyers ignore the streets: they appear just outside a random point of the field edge and fly straight to the
longhouse, swaying ±6 px; at the longhouse they hover and kill people like the others. The first flyer of a map
shows a warning; the side panel warns while flyers are up and no flak is built.
Boss growl (person, round 5): the draugr jarl growls when it appears, every 4.5 s while alive, and when it dies.

## Population (person's request, round 4; numbers estimated)
A draugr that reaches the longhouse no longer costs a life: it stays there and keeps killing people until a gun
destroys it. People killed per second = 0.9 × (size ÷ 9)² × (0.5 + 0.5 × its speed ÷ 38) × difficulty factor.
Population: 100 on the first map, +50 for every further map. The map is lost when nobody is left.
Guns target draugr at the longhouse first.

## Difficulty 1–5 (person's request, round 4; numbers estimated)
| | 1 Lukewarm | 2 Brisk | 3 Grim | 4 Brutal | 5 Death March |
|---|---|---|---|---|---|
| Zombie health | ×0.6 | ×0.8 | ×1.0 | ×1.3 | ×1.85 (round 6, was ×2.0 before upgrades took time) |
| Zombie speed | ×0.9 | ×0.95 | ×1.0 | ×1.07 | ×1.15 |
| Zombies per wave | ×0.8 | ×0.9 | ×1.0 | ×1.15 | ×1.4 |
| Start money | ×1.3 | ×1.15 | ×1.0 | ×0.9 | ×0.8 |
| People killed at the longhouse | ×0.6 | ×0.8 | ×1.0 | ×1.25 | ×1.8 |
| Points | ×0.5 | ×0.75 | ×1.0 | ×1.5 | ×2.5 |
Chosen on the title screen (default 2). Simulated player: wins all tested maps on 1–3; on 5 only 36 of 300 people survive map 5 and map 8 is lost.

## Points and high scores (person's request, round 2; numbers estimated)
| Value | Number |
|---|---|
| Kill | points above × level number × difficulty points factor |
| Person killed by a draugr | −5 × level points, score never below 0 |
| Wave cleared | +25 × wave (× difficulty factor) |
| Map cleared | +10 × people alive × level (× difficulty factor) |
| High-score entry | also stores the difficulty (shown as "L3 D5") |
| Run | score carries from level to level; "Try again" after a loss starts a new run at 0 |
| High-score list | top 10 runs: score, level reached, date (YYYY-MM-DD), place; saved in the home folder (`.myhometowerdefense/highscores.json`) when a run is lost |

## Sound (person's request, round 2; all made by the program)
Gatling burst, railgun zap, howitzer launch, explosion, tesla crackle, zombie death growl, leak alarm,
Viking war horn at every wave, build clank, upgrade/sell chimes, win/lose horn, button click,
looping techno beat (128 BPM, D minor bass, horn drone). M mutes/unmutes; checks run silent.

Speed varies ±10 % per zombie. Health × 1.12^(wave−1) × (1 + 0.25·(level−1)).

## Waves, money, lives (estimated)
| Value | Number |
|---|---|
| Waves per level | 10 |
| Zombies per wave | 8 + 3·wave (+1 boss on waves 5, 10) |
| Spawn gap | max(0.35, 0.95 − 0.05·wave) s |
| Wave-clear bonus | 20 + 5·wave $ (paid at once if the next wave is called early) |
| Start money | (250 + 75·(level−1)) × difficulty money factor $ |
| Population | 100 + 50·(level−1) people |
| Lose | population reaches 0 → retry the map |
| Win | all 10 waves sent and no zombie left → next level |
| Game speed | x1 / x2 / x3 |

## Controls (estimated)
| Input | Action |
|---|---|
| 1 / 2 / 3 / 4 / 5 / 6 / 7 / 8 or click a card | choose Gatling / Railgun / Howitzer / Tesla / Flamethrower / Heimdall Flak / Healing Hut (map 2+) / Barracks (map 3+) |
| Click the longhouse / B | longhouse panel / build a new block |
| Left click on map | build chosen gun, or select a gun |
| Right click / Esc | stop building, deselect |
| U | upgrade selected gun |
| S / Delete | sell selected gun |
| W | send next wave (person, round 4) |
| Space or the round pause/play key | pause and resume (person, round 4); the key is raised with a pause sign while running, pressed in with a glowing play sign while paused |
| F | cycle speed x1/x2/x3 |
| Title: address box | always has the keyboard; typed characters, backup letter-key reading, Cmd/Ctrl+V paste, Backspace (hold repeats), Esc clears, Enter searches |
| M | sound on/off |
| Enter | next level (after a win) |
| R | retry (after a loss) |

## On-screen information
Top bar: quest and map, longhouse street, score, wave n/10, money, people alive / population (with a bar, blinks while attacked), zombies left, sound on/off.
Look (round 4): lighter ground of grass and mud/earth patches, dark asphalt streets with darker kerbs.
Title screen: high-score list (score, level, date). Game-over panel: final score, place on the list, top 5.
Right panel: four gun cards (cost, damage, rate, range), selected gun (level pips, now → next stats, upgrade and sell),
"Zombies come along" list of real street names for each route, wave/speed/pause buttons.
Map: real street names along the roads, red moving arrows on zombie routes, red "Z" entry markers, the safe house.
Bottom strip: OpenStreetMap credit.
