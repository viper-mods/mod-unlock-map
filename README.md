# Leonida Atlas (Unlock Map)

Reveal and explore all 6 regions of Leonida: color-coded landmark blips, region outlines, GPS
waypoints, custom pins and safe-drop fast travel. F12 opens the Atlas menu, Shift+M toggles the
blips.

A [VIper](https://github.com/viper-community/viper) mod for GTA VI. Install it from the mod store
in the VIper launcher.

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
