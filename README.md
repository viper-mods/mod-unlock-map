# Leonida Atlas (Unlock Map)

Reveal and explore all 6 regions of Leonida: color-coded landmark blips, region outlines, GPS
waypoints, custom pins and safe-drop fast travel, plus a Saved Spot you can return to with one key.

A [VIper](https://github.com/viper-community/viper) mod for GTA VI. Install it from the mod store
in the VIper launcher.

## Keys

| Key     | Action          | What it does                                          |
|---------|-----------------|-------------------------------------------------------|
| F12     | `menu`          | Opens the Leonida Atlas menu (Map & Landmarks, Saved Spot) |
| 0       | `toggle_reveal` | Shows or hides all Atlas blips (the digit-row 0)      |
| Numpad1  | `save_waypoint` | Saves where you stand and which way you face         |
| Numpad2  | `go_waypoint`   | Takes you back to the saved spot                     |

The launcher's Key Bindings tab may give the menu another free F key. Rebind them there, on the
launcher's settings page, or in `mods/viper_unlock_map.toml`:

```toml
[keys]
menu = "F12"
toggle_reveal = "0"
save_waypoint = "Numpad1"
go_waypoint = "Numpad2"

[mod]
map_enabled = true        # the map part: blips, outlines, banners, browsing, pins
spot_enabled = true       # the Saved Spot keys
auto_reveal = false       # reveal the blips when you load into the world
show_region_rings = false # outlines around the 6 regions
region_banners = true     # a banner when you enter a region
enabled_regions = "all"   # or e.g. "vice_city,leonida_keys"
```

Pins and the saved spot are kept in `mods/viper-unlock-map/store.txt`.

This mod replaces the Waypoint mod: its keys became the Saved Spot (now Numpad1/Numpad2 by default).

Earlier versions wrote their default keys into the settings file (F10, F11, Shift+M, and Alt+M in
0.2.1). A key still on one of those moves to today's default once, recorded as
`[mod] keys_version = "2"`; every other binding stays, and an old key you pick again afterwards
is kept.

## Building

```sh
rustup target add x86_64-pc-windows-msvc
cargo build --release --locked
```

The DLL is `target/x86_64-pc-windows-msvc/release/viper_unlock_map.dll`.

## Releasing

Bump `version` in `Cargo.toml`, add a `## v<version>` section to `CHANGELOG.md`, and merge the
change into `main` through a pull request. GitHub Actions builds and attests the DLL, and the
VIper marketplace publishes it after its checks. See
[docs/mod-repos.md](https://github.com/viper-community/viper/blob/main/docs/mod-repos.md).

Don't edit `.github/` or `CODEOWNERS`: they come from the VIper template.

## License

GPL-3.0-or-later. See `LICENSE`.

## Credits

- **Luna** (`@dumbkit`, [Discord](https://discord.com/users/1201189203950710835)) — original Whole Map Unlock request
