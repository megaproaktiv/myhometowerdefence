# Changelog

All notable changes to MyHomeTowerDefense. Newest version first.

## v0.4.0 — next version

### New
- **Choose what each gun shoots at.** Click a gun: below its upgrade and sell buttons you now see
  *Targets this wave*. By default a gun shoots at **any enemy** it can hurt. Click a creature picture to switch that
  kind off for this gun (crossed out in red); click it again, or *Any enemy*, to switch it back on. Only the kinds that
  come in the current wave (or are already on the map) are offered. Choices are kept in the saved game.
- **Walking citizens.** People revived by *Eir's Healing Hut* no longer appear in the longhouse instantly: they step out
  of the hut and **walk**, wandering a little, towards the longhouse — straight across streets. An enemy that touches
  a citizen attacks and kills them.
  - **Click a citizen to stop them** (red pause sign) and click again to let them go (green arrow) — keep them out of the
    way of draugr on the streets.
  - At the longhouse they **wait at the door** and go in one by one (every 1.5 s).
  - Overcrowding now happens at the door: if the house is full when a citizen goes in, the hut flips to "overcrowded"
    and costs a person each time, until you sell it or build a new block.
- **Muspel fire giant — new end boss.** Sometimes appears in the **last three waves** (8–10, 50 % chance each). It walks
  the streets and **throws fireballs** every 3 s at citizens in range, or at the longhouse while it is still on its way.
  Three **strength levels**: 1 / 2 / 3 = throwing range 90 / 130 / 170 px, health ×1 / ×1.6 / ×2.3, a fireball on the
  longhouse kills 2 / 3 / 4 people. Wave 8 brings strength 1, wave 9 up to 2, wave 10 up to 3. Its range is shown as an
  orange ring; the flames on its head show its strength. Every weapon can hurt it.
- Help screen and "new enemy" card for the fire giant; the creature tab now lists all nine kinds.
- **Realms (overall levels).** Map 1 is **Midgard** (guns only), map 2 is **Ragnarök** — *Eir's Healing Hut* unlocks —
  and from map 3 on it is **Valhalla**, where the *Einherjar Barracks* unlock. Locked cards show a padlock and where
  they unlock; the side panel shows the current realm, and a banner announces a newly unlocked building.
- **Bigger huts far out.** A healing hut grows the farther it stands from the longhouse: 100 % right beside it, up to
  **200 % at the edge of the map square**. Its size also speeds it up the same way (20 % bigger = 20 % faster, double
  size = a person every 5 s instead of 10 s at level 1). The build preview shows the size and timing at the mouse.
- **Einherjar Barracks [8] — soldiers.** ($130) Sends out a soldier every 12 s (7 s at level 6), up to 3 at once.
  A soldier finds a citizen walking alone, walks beside them to the longhouse, and then both are gone. While a soldier is
  at their side, enemies can't hurt the citizen.
  - Soldiers **shoot arrows** (12 damage every 0.8 s, range 75) at ground draugr and beasts nearby; enemies that touch
    them hurt them (40 health).
  - **Click a soldier to stop it** — e.g. on a street, where it holds the spot and fights whatever comes by — and click
    again to send it on. Soldiers can't be sold, and they stay when their barracks is sold.
  - A barracks also grows with distance (up to 200 % at the edge); bigger barracks train **stronger** soldiers (up to
    double health and arrow damage), not faster ones.
- **Ghost wolves hunt citizens.** A wolf that comes within 110 px of a citizen walking alone follows them — a little
  faster than a citizen walks (27 vs 20 px/s) — and eats them within 0.3 s. Citizens with a soldier are left alone.
- New self-test steps: citizens, gun targets, fire giant, hut size, soldiers, wolves hunting citizens, realms.

### Changed
- Healing hut: a revived person counts only once they have walked into the longhouse.
- The routes list in the side panel is replaced by the target choice while a gun is selected.
- Side panel: eight building cards (slightly smaller); keys 1–8.
- Help, buildings tab: all eight buildings and the longhouse block.

### Fixed
- **High-score name box:** keys pressed during the game (W, U, 1–8 …) no longer show up in the name box at the end.
- **Overcrowding:** a hut was still shown as "overcrowded" (and kept costing people) after the longhouse had room again.
  Now the longhouse is overcrowded only while it is really full (e.g. 100 of 100): a citizen arriving at a full house
  costs a person; as soon as there is room, huts work normally again.

## v0.3.0
- readme: support section.
- More developer pictures.

## v0.2.0
- **Escalations**: from map 3 the draugr come in three stages — bigger and tougher, never faster
  (bronze / silver / gold markers).
- **New enemy cards**: the first time a creature appears in a run the game pauses and shows its card.
- **Sound button** in the top bar; **resizable window** (the game scales to fit).
- Lower, growl-like ghost-wolf sound.
- **Quests are 3×3 squares** of maps (centre + the 8 around it); choose the direction of each next map.
- **Save and continue**: the game saves on quit and every few seconds and continues where you left off.
- **High-score names**.
- New creatures: **grave ants** (in dozens, only the flamethrower hurts them) and **iron draugr** (only the Tesla
  Spire hurts them); flyers (only the flak), ghost wolves (off-road).
- **Help screen** (H) with all creatures and buildings.
- Healing hut, longhouse blocks, upgrade time, automatic waves, population instead of lives, difficulty 1–5,
  flamethrower, air defence, points.
- readme with screenshots.

## v0.1.0
- First release: tower defence on the real streets around your home (OpenStreetMap), four guns with five upgrades
  each, zombie waves, a new map in another direction for every level.
