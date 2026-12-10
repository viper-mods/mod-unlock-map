# Changelog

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
