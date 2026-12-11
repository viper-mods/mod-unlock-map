# Changelog

## v0.2.10

- **Fixed: double presses in mod menus.** With several mods installed, one tap of an arrow key,
  Enter, the D-pad or A / Cross could count twice (moving two rows, or selecting and then closing
  the menu). Built on VIper 08494111, which stops the controller copy that older mods needed from
  being read a second time; one updated mod with a menu fixes it for every mod menu.

## v0.2.9

- **Menus and messages in 21 languages**: this mod now follows the language picked in the VIper launcher (or `language` under `[viper]`): English, Spanish, Brazilian Portuguese, French, German, Italian, Russian, Polish, Turkish, Ukrainian, Dutch, Czech, Swedish, Danish, Norwegian, Finnish, Romanian, Hungarian, Greek, Indonesian and Vietnamese. The menu font now draws Latin-Extended, Greek and Cyrillic text (VIper fc226270).

## v0.2.8

- **New controller chord: View + D-pad down** (hold it, 600 ms) opens the mod menus, instead of L3 + R3, which also is the game's focus mode. Change it with `pad_menu_chord` under `[viper]` in this mod's settings (for example `"L3+R3"` for the old one), and `pad_menu_hold_ms` for the hold time. Every mod uses the same chord. Arrow keys and controller buttons count once in menus. New: `game_language` under `[viper]` runs the game in any of its 13 languages, Japanese included (VIper 3b3fe10f).

## v0.2.7

- **Controller menus work alongside every other mod**: **L3 + R3** opens the newest mod's "VIper Mods" picker even when older mods are installed, and while any mod menu is open the game gets no controller or menu-key input at all (B no longer punches, D-pad up no longer opens the phone) until you let go of the buttons. Native DualSense under every runtime, LARP included (VIper 707533a1).

## v0.2.6

- **Controller menus**: this mod's menu now works with a controller, a native DualSense included. Press **L3 + R3** to open it (with several mods, pick it in the "VIper Mods" list); the D-pad or left stick moves, A / Cross selects, B / Circle goes back, LB / RB change pages, and L3 + R3 closes it. `[viper] pad_menu = false` in its settings turns this off (VIper aa18256e).

## v0.2.5

- **Fix: no more crash when the menu opens.** The previous release was built on a VIper menu change (text that shrinks to fit) that made the game crash with a "device removed" error whenever this mod's menu opened. The menu is back to the VIper 0.2.24 one; your keys and settings are kept (VIper 8711262f).

## v0.2.4

- Built on VIper framework 9d713180: menu text that is too long now shrinks, then ends in "…".
- New default keys for the Saved Spot, plain number-pad keys: Save Spot **Num 1** (was Ctrl+F10),
  Return to Spot **Num 2** (was Ctrl+F11). With Keyboard and Mouse Settings, Ctrl also made you
  dive. Keys still on an earlier default (Ctrl+F10 / Ctrl+F11, or F10 / F11 from 0.2.0 and the
  Waypoint mod, which the settings page wrote into the settings file) move once, in the same game;
  keys you set yourself stay. The menu, its hints and the settings page show the new keys.

## v0.2.3

- Return to Saved Spot faces the saved way for good. 0.2.2 turned the body and held it for 0.75 s,
  but the ped's movement still steered back to the way it faced before the jump. On foot the
  jump now drops the old movement and has the game's own turn task face the saved way, then
  holds it for 1 s. The log shows the facing after the hold and 1.5 s later.
- Long place names in page titles end in "..." instead of being cut off.

## v0.2.2

- The quick blip toggle is now the digit-row **0** (was Alt+M). With Keyboard and Mouse Settings, M
  is the game's map key and Alt switches shoulders, so Alt+M also opened the map. Nothing in the
  game, VIper or another store mod uses 0.
- Keys earlier versions wrote into the settings file as defaults now move to the new ones, once:
  Save Spot F10 -> Ctrl+F10, Return to Spot F11 -> Ctrl+F11, toggle Shift+M or Alt+M -> 0. The
  settings page saves all keys, so these old defaults stayed for everyone who had saved it. They
  move in the first game after the update. Keys you chose yourself are kept, and so is an old key
  you pick again afterwards.
- Return to Saved Spot faces the way you saved again. The heading was set once and the ped's
  movement turned it back to where it faced before the jump.

## v0.2.1

- New default keys, so no other store mod or VIper itself shares them: Save Spot is
  now Ctrl+F10 (was F10), Return to Saved Spot Ctrl+F11 (was F11) and the quick blip toggle Alt+M
  (was Shift+M). Bare F5-F12 are the keys the launcher gives other mods' menus, and VIper itself
  uses Shift+M. Keys you bound yourself (in the launcher or `[keys]`) are
  kept: the action names are unchanged.
- In-game hints and menu text name the keys you actually have bound instead of fixed ones.

## v0.2.0

- Merged in the Waypoint mod as **Saved Spot**: F10 saves where you stand and which way you
  face, F11 takes you back. Waypoint's hotkeys are unchanged and no Atlas key collides with them.
- The saved spot is now kept between sessions (Waypoint forgot it on restart), shows on the map as
  a green "Saved Spot" blip with the other Atlas blips, is listed in Browse All Places for GPS and
  fast travel, and can be kept as a named custom pin ("Save Spot as Pin").
- One menu (F12) with two sections, Map & Landmarks and Saved Spot, each with its own on/off
  switch (`[mod] map_enabled`, `[mod] spot_enabled`), so players who want only one part can turn
  the other off. The launcher settings page has the same two sections.
- Settings carry over: Atlas settings, pins and keys stay where they were. The Saved Spot keys
  keep Waypoint's action names (`save_waypoint`, `go_waypoint`), so `[keys]` lines written for
  Waypoint still apply; the settings page also takes rebound keys from `viper_waypoint.toml` once
  if this mod has none yet.
- F11 with no saved spot now shows a hint instead of failing silently, and saving a spot shows a
  confirmation.
- Blips are removed when the mod is reloaded.

## v0.1.0

- First release built from this repository (moved out of the VIper monorepo, where it was
  `mods/examples/unlock-map`). Same behaviour as the store's v0.1.0.
