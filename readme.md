# MyHomeTowerDefense — Neon Ragnarök

A tower-defense game played on **the real streets around your home**. Undead Viking zombies — the *draugr* —
march down your actual roads towards your longhouse. You build rune-forged, futuristic guns along the streets to
stop them, defend one map after another, and slowly cover your whole neighbourhood.

Style: *future · techno · Viking* — a night-lit town of grass and mud, dark asphalt streets with their real names,
glowing runes, neon guns, a techno beat with a Viking war horn.

![Defending real streets — example: Hamburg city centre (map data © OpenStreetMap contributors)](screenshots/real-streets.png)

---

## Screenshots

### Title screen
Your location, an address box, difficulty 1–5, the high-score list and a *Continue* button for a saved game.

![Title screen](screenshots/title.png)

### Defending a map
Guns along the red draugr routes, a wraith flying over the roofs, a gun being upgraded (gold ring with seconds left),
the healing hut with citizens walking to the longhouse, a large barracks with its soldiers, and the side panel with all
eight buildings (huts locked until Ragnarök / Valhalla), the selected gun
with its *Targets this wave* choice, and the next-wave timer.

![Gameplay](screenshots/gameplay.png)

### Escalated draugr on a later map
Bigger and tougher draugr with bronze, silver or gold auras and chevrons; the panel shows "Escalation III".

![Escalation](screenshots/escalation.png)

### Choosing the next map
After all waves you point in a direction. The gold frame is the quest's 3×3 square; the "?" squares can be picked.

![Choose the next map](screenshots/choose-direction.png)

### The larger map with the new piece
Before you defend it, the new map is shown next to the ones you have already defended.

![Next map preview](screenshots/next-map-preview.png)

### New enemy card
The first time a creature appears in a run, the game pauses and shows a card with its picture, numbers, which gun can
hurt it and a tip. "Got it" (or Enter) continues.

![New enemy card](screenshots/new-enemy-card.png)

### Help — creatures
Every draugr and beast with health, speed, size, reward, points, how fast it kills people and which gun can hurt it.

![Help: creatures](screenshots/help-creatures.png)

### Help — buildings
Every building with cost, damage, fire rate, range, what it can hit and its upgrade prices.

![Help: buildings](screenshots/help-buildings.png)

---

## How a game works

1. **Find your home.** The game guesses your location from your internet connection. If it is wrong, type your
   town or street address into the box on the title screen and press Enter. No internet? Play the made-up
   **sample town** instead.
2. **Pick a difficulty** from 1 to 5 (see below) and press **Defend my home**.
3. **Build guns** next to the red routes the draugr will walk (they can't stand on streets).
4. **Press W** to sound the horn for wave 1. After that, waves come by themselves: the next one starts 3 seconds
   after the current wave is destroyed — or as soon as its last draugr has reached the longhouse. **W** calls the
   next wave early.
5. **Survive 10 waves** to defend the map. Then you **choose the direction** of your next map (north, north-east,
   east, …). The new map is built right next to the last one, so your defended maps join into one big area, shown
   on the overview map.
6. **A quest is a 3×3 square of maps**: your centre map and the 8 around it. Defend all 9 for a quest bonus, then
   point to the next square.

### Your people
The longhouse holds **people** — 100 on the first map, 50 more on every further map. A draugr that reaches the
longhouse does not just disappear: it **stays there and kills people** until you destroy it. Bigger and faster
draugr kill faster. When nobody is left, the map is lost.

You can build **new blocks** onto the longhouse (click it or press **B**): room for 25 more people, 5 seconds to build.

---

## The real map

- Streets and street names come from **OpenStreetMap** (© OpenStreetMap contributors, ODbL).
- Each map is a small field of **600 m × 444 m**; the draugr take the shortest real street routes from the edges
  of the field to your longhouse, which stands at the junction nearest the middle.
- Downloaded streets are kept on your computer, and the next maps are fetched in the background while you play.
- If no usable streets exist in a direction (fields, water), that map uses the sample town.

---

## What you can build

Every building can be **upgraded 5 times** (level 1 → 6). Upgrades take time — 3 s for the first, up to 10 s for
the last — and the gun does not fire while it is being upgraded. Selling gives back 70 % of what you spent.

| Key | Building | Cost | What it does |
|---|---|---|---|
| 1 | **Berserker Gatling** | $60 | Triple-barrel plasma minigun: very fast, weak bullets |
| 2 | **Fenrir Railgun** | $100 | Magnetic slugs with a small blast |
| 3 | **Mjölnir Howitzer** | $150 | Slow arcing shells, huge blast, long range (not too close) |
| 4 | **Odin's Tesla Spire** | $130 | Chain lightning that jumps between draugr — **the only gun that hurts iron draugr** |
| 5 | **Surtr Flamethrower** | $90 | Fire cone; draugr keep burning for a few seconds — **the only gun that hurts grave ants** |
| 6 | **Heimdall Flak** | $120 | Air defence, hits flyers and ground — **the only gun that hurts flyers** |
| 7 | **Eir's Healing Hut** (from map 2, Ragnarök) | $110 | No weapon: revives one person every 10 s (5 s at level 6), who then walks to the longhouse; bigger and faster far out |
| 8 | **Einherjar Barracks** (from map 3, Valhalla) | $130 | Sends soldiers (every 12 s → 7 s, up to 3) who escort citizens to the longhouse and shoot draugr; bigger and stronger far out |
| B | **New longhouse block** | $100 (+$50 each) | Room for 25 more people |

**Realms:** map 1 is **Midgard** (guns only), map 2 **Ragnarök** (healing huts unlock), map 3 and later **Valhalla**
(barracks unlock). Locked cards show a padlock.

**Hut size:** huts grow the farther they stand from the longhouse — 100 % beside it, **200 % at the edge of the map
square**. A bigger healing hut revives faster in the same proportion (double size = twice as fast); a bigger barracks
trains stronger soldiers (up to double health and damage). The build preview shows the size at the mouse.

**Soldiers:** a soldier looks for a citizen walking alone, walks beside them to the longhouse, and then both are gone.
Enemies can't hurt a citizen with a soldier at their side. Soldiers shoot arrows at ground draugr within 75 px and can be
hurt by enemies touching them. **Click a soldier to stop it** (e.g. on a street, where it holds the spot and fights) and
click again to send it on. Soldiers can't be sold.

**Choosing targets:** click a gun to see *Targets this wave*. By default it shoots at **any enemy** it can hurt.
Click a creature picture to switch that kind off for this gun (crossed out), click again — or *Any enemy* — to switch
it back on. Only the kinds coming in the current wave are offered.

**Walking citizens:** people revived by a healing hut walk from the hut to the longhouse, wandering a little and
crossing streets. A draugr that touches them kills them. **Click a citizen to stop them** (red pause sign) and click
again to let them go (green arrow). At the longhouse they wait at the door and go in one by one.

**Overcrowding:** if a citizen arrives when the longhouse is already full (100 of 100), the house is overcrowded and
loses a person instead. As soon as there is room again, huts work normally; a new block gives 25 more places.

---

## The draugr and beasts

| Creature | From wave | Notes | Hurt by |
|---|---|---|---|
| **Draugr walker** | 1 | Shambles along the streets | every weapon |
| **Wraith (flyer)** | 2 | Flies slowly straight over the roofs | only Heimdall Flak |
| **Draugr runner** | 3 | Fast and frail | every weapon |
| **Ghost wolf** | 3 | Leaves the streets, prowls around, attacks from another side; hunts citizens walking alone (a little faster than they walk) and eats them; growls | every weapon |
| **Shield brute** | 4 | Helmet and round shield, slow and tough | every weapon |
| **Grave ants** | 4 | Always a dozen at once (two dozens from wave 8) | only Surtr Flamethrower |
| **Draugr jarl (boss)** | 5 and 10 | Huge, slow, growls | every weapon |
| **Iron draugr** | 5 | Metal-plated; bullets and fire bounce off | only Odin's Tesla Spire |
| **Muspel fire giant (end boss)** | 8–10, sometimes | Throws fireballs at citizens and the longhouse; strength 1–3 = range 90 / 130 / 170 (orange ring) | every weapon |

**Escalations:** on later maps the draugr come in three escalation stages — **bigger and stronger, never faster**
(stage I from map 3, II from map 5, III from map 7). They show a bronze, silver or gold glow with 1–3 chevrons.

Press **H** in the game for the full numbers of every creature and building.

---

## Difficulty

| | Name | Zombie health | Points |
|---|---|---|---|
| 1 | Lukewarm | ×0.6 | ×0.5 |
| 2 | Brisk | ×0.8 | ×0.75 |
| 3 | Grim | ×1.0 | ×1.0 |
| 4 | Brutal | ×1.3 | ×1.5 |
| 5 | Death March | ×1.85 | ×2.5 |

Higher difficulties also bring more, slightly faster draugr, less starting money and deadlier attacks on the longhouse.

---

## Points and high scores

- Destroying draugr earns points (more on later maps, for escalated draugr and on harder difficulties).
- Every person killed by a draugr costs points.
- Bonuses for every cleared wave, for the people still alive when a map is defended, and for completing a quest.
- When a run ends and makes the **top 10**, you type in your **name**. The list shows name, score, map, difficulty
  and date.

---

## Controls

| Input | Action |
|---|---|
| 1 – 8 or click a card | choose what to build |
| Left click on the map | build it there / select a gun / select the longhouse / stop or go a citizen or soldier |
| Click a creature picture (gun selected) | switch that kind off/on for this gun; *Any enemy* resets |
| Right click or Esc | stop building, deselect |
| U / S | upgrade / sell the selected gun |
| B | build a new longhouse block |
| W | send the next wave early (wave 1: start) |
| Space or the round play/pause key | pause and resume |
| F | game speed x1 / x2 / x3 |
| Speaker button (top right) or M | sound on / off |
| H or the Help button | help (all creatures and buildings with their numbers) |
| Enter / Space / Esc | close a "new enemy" card |

The window can be **resized or maximised**; the game scales to fit (black bars fill any leftover space).
| Enter | next map after a win; save your high-score name |
| R | try again after a loss |

---

## Saving

The game saves itself when you quit, every few seconds, and at every new map. Next time it **continues where you
left off** (paused). **Menu** (top right) goes to the title screen, where *Continue saved game* brings you back.
A lost run deletes the save.

Saved files live in the folder `.myhometowerdefense` in your home folder (`save.json`, `highscores.json`, `name.txt`).

---

## Internet and privacy

When started normally the game contacts:
- an IP-location service (ipwho.is, ipapi.co or ip-api.com) to guess your town — skip it by typing a place or
  playing the sample town,
- OpenStreetMap's **Nominatim** search, only when you type a place,
- OpenStreetMap's **Overpass** servers to download the streets of each map.

Nothing else is sent anywhere. The sample town works completely offline.

---

## Sound and graphics

Everything is made by the program itself — no image or sound files: the streets, houses, trees, guns and creatures
are drawn from shapes, and all sounds (shots, explosions, growls, the war horn, the techno beat) are synthesized.

---

## Building from source

Written in **Rust** with the **macroquad** game library.

```sh
cargo build --release
cargo run --release
```

Options for automatic checks: `--screenshot <file.png>` (draws ~120 frames of a sample game, saves a picture and
exits) and `--self-test <file.json>` (plays a scripted game and reports whether every part works). Neither touches
your saved game or uses the internet.

All gameplay numbers are listed in [MECHANICS.md](MECHANICS.md) (and `mechanics.json`). What changed in each
version: [changelog.md](changelog.md).

## Support

If you want to support this work, then consider buying me a coffee.

[<img src="https://img.buymeacoffee.com/button-api/?text=Buy%20me%20a%20coffee&emoji=&slug=megaproaktiv&button_colour=5F7FFF&font_colour=ffffff&font_family=Bree&outline_colour=000000&coffee_colour=FFDD00" alt="Buy me a coffee" height="48">](https://www.buymeacoffee.com/megaproaktiv)
