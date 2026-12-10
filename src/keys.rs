//! Default hotkeys, and the one-time move of keys that are still on an old default.
//!
//! Earlier versions put their defaults into `mods\viper_unlock_map.toml`: the settings page of
//! 0.2.0-0.2.3 writes all four keys when saved, and players coming from the Waypoint mod got its
//! keys carried over. Such a key looks like the player's own, so a new default would never reach
//! them. [`migrate`] moves exactly those old defaults to today's once, and records that in
//! `[mod] keys_version`; every other binding stays as it is.
//!
//! Defaults are plain keys that neither Keyboard and Mouse Settings, the game, VIper nor another
//! store mod uses: no Ctrl / Shift / Alt chord (Keyboard and Mouse Settings binds Ctrl = dive,
//! Shift = sprint, Alt = switch shoulder).

use alloc::string::String;
use alloc::vec::Vec;

use viper_rt::config::Config;
use viper_rt::keys::{parse_bindings, Chord};

/// Default hotkeys (rebindable under `[keys]`).
pub const KEY_MENU: &str = "F12";
/// The digit-row 0: no key the game (through Keyboard and Mouse Settings), VIper or another store
/// mod binds. Shift+M (0.2.0) is multiplayer's interaction key; Alt+M (0.2.1) also pressed M, the
/// map key, and Alt (switch shoulder) with Keyboard and Mouse Settings.
pub const KEY_REVEAL: &str = "0";
/// Number-pad 1 and 2 (Ctrl+F10 / Ctrl+F11 in 0.2.1-0.2.3, F10 / F11 before).
pub const KEY_SAVE: &str = "Numpad1";
pub const KEY_GO: &str = "Numpad2";

/// `[mod] keys_version` once the keys have been moved.
pub const KEYS_VERSION: u32 = 3;

/// Per action: the values an earlier version wrote as defaults, the `keys_version` below which
/// they are still moved (after that they are the player's choice), and where they move.
pub const OLD_DEFAULTS: [(&str, u32, &[&str], &str); 5] = [
    ("toggle_reveal", 2, &["Shift+M", "Alt+M"], KEY_REVEAL),
    ("save_waypoint", 2, &["F10"], KEY_SAVE),
    ("go_waypoint", 2, &["F11"], KEY_GO),
    ("save_waypoint", 3, &["Ctrl+F10"], KEY_SAVE),
    ("go_waypoint", 3, &["Ctrl+F11"], KEY_GO),
];

/// Whether `value` binds exactly the keys of `old` (so `alt+m` matches `Alt+M`).
fn same_binding(value: &str, old: &str) -> bool {
    match (parse_bindings(value), parse_bindings(old)) {
        (Ok(a), Ok(b)) => !a.is_empty() && a == b,
        _ => false,
    }
}

/// Moves keys still on an old default to the new one, once. Returns the new config text when
/// anything changed (`None`: leave the file alone).
pub fn migrate(text: &str) -> Option<String> {
    let (mut cfg, _) = Config::parse(text);
    let done = cfg.get("mod.keys_version").and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(0);
    if done >= KEYS_VERSION {
        return None;
    }
    for (action, before, olds, new) in OLD_DEFAULTS {
        let key = alloc::format!("keys.{action}");
        if done < before && cfg.get(&key).is_some_and(|v| olds.iter().any(|old| same_binding(v, old))) {
            cfg.set(&key, new);
        }
    }
    cfg.set("mod.keys_version", &alloc::string::ToString::to_string(&KEYS_VERSION));
    Some(cfg.to_toml())
}

/// The binding an action has from now on, when it differs from the one this start's bindings were
/// read from (`None` otherwise).
///
/// The launcher embeds the config into the game when it starts it, before this mod runs, so this
/// start's keys come from the file as it was then. A key [`migrate`] has just moved would stay on
/// its old default until the next start; with the binding returned here the action is registered
/// on its new key at once.
pub fn moved_binding(embedded: Option<&str>, now: Option<&str>) -> Option<Vec<Chord>> {
    let (was, now) = (embedded?.trim(), now?.trim());
    if was.eq_ignore_ascii_case(now) {
        return None;
    }
    parse_bindings(now).ok()
}

// ---------------------------------------------------------------------------------------------
// The file
// ---------------------------------------------------------------------------------------------

#[cfg(not(test))]
mod file {
    use alloc::string::String;
    use alloc::vec::Vec;

    use viper_rt::sys::{self, WidePath};

    const TOML_REL: &str = "mods\\viper_unlock_map.toml";
    const MAX: usize = 64 * 1024;

    /// The game folder, and the folder above when the game runs from a `.viper-rt-*` folder
    /// inside it.
    fn base_dirs() -> Vec<String> {
        let mut dir = viper::files::game_folder();
        while dir.ends_with('\\') || dir.ends_with('/') {
            dir.pop();
        }
        let mut out = Vec::new();
        if dir.is_empty() {
            return out;
        }
        let parent = dir.rsplit_once(['\\', '/']).map(|(p, leaf)| (String::from(p), leaf.to_ascii_lowercase()));
        out.push(dir);
        if let Some((p, leaf)) = parent {
            if leaf.starts_with(".viper-rt-") && !p.is_empty() {
                out.push(p);
            }
        }
        out
    }

    fn path(base: &str) -> WidePath {
        WidePath::join(&[], &alloc::format!("{base}\\{TOML_REL}"))
    }

    /// Runs [`super::migrate`] on the config in each base folder that has one, and returns the
    /// first one's text afterwards (the game folder's, which the launcher writes).
    pub fn load_and_migrate() -> Option<String> {
        let mut first = None;
        for base in base_dirs() {
            let p = path(&base);
            let Some(text) = sys::read_file(&p, MAX).and_then(|b| String::from_utf8(b).ok()) else { continue };
            let text = match super::migrate(&text) {
                Some(new) => {
                    if !sys::write_file_atomic(&p, new.as_bytes()) {
                        viper::log!("unlock-map: could not write {TOML_REL}");
                    }
                    new
                }
                None => text,
            };
            first.get_or_insert(text);
        }
        first
    }
}

#[cfg(not(test))]
pub use file::load_and_migrate;

/// Host tests have no game folder.
#[cfg(test)]
pub fn load_and_migrate() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use viper_rt::keys::Key;

    fn keys_of(text: &str) -> Config {
        Config::parse(text).0
    }

    #[test]
    fn a_0_2_0_config_moves_to_the_new_keys_once() {
        // What 0.2.0's settings page saved (all four keys, the menu as the launcher assigned it).
        let old = "[keys]\nmenu = \"F7\"\ntoggle_reveal = \"Shift+M\"\nsave_waypoint = \"F10\"\ngo_waypoint = \"F11\"\n\n[mod]\nmap_enabled = true\nauto_reveal = false\n";
        let text = migrate(old).expect("moved");
        let cfg = keys_of(&text);
        assert_eq!(cfg.get("keys.toggle_reveal"), Some("0"));
        assert_eq!(cfg.get("keys.save_waypoint"), Some("Numpad1"));
        assert_eq!(cfg.get("keys.go_waypoint"), Some("Numpad2"));
        assert_eq!(cfg.get("keys.menu"), Some("F7"), "the menu key is the launcher's");
        assert_eq!(cfg.get("mod.map_enabled"), Some("true"), "other settings stay");
        assert_eq!(cfg.get("mod.keys_version"), Some("3"));
        assert_eq!(migrate(&text), None, "it runs once");

        // This start was given the old file: the moved keys are bound to their new keys now.
        let was = keys_of(old);
        let moved = |a: &str| {
            let k = alloc::format!("keys.{a}");
            moved_binding(was.get(&k), cfg.get(&k))
        };
        assert_eq!(moved("toggle_reveal"), Some(alloc::vec![Chord::new(Key::D0)]));
        assert_eq!(moved("save_waypoint"), Some(alloc::vec![Chord::new(Key::Numpad1)]));
        assert_eq!(moved("go_waypoint"), Some(alloc::vec![Chord::new(Key::Numpad2)]));
        assert_eq!(moved("menu"), None);
        // The next start is given the migrated file: nothing moves.
        let again = keys_of(&cfg.to_toml());
        assert_eq!(moved_binding(again.get("keys.toggle_reveal"), cfg.get("keys.toggle_reveal")), None);
    }

    #[test]
    fn the_0_2_1_reveal_default_moves_too() {
        let cfg = keys_of(&migrate("[keys]\ntoggle_reveal = \"alt+m\"\nsave_waypoint = \"Ctrl+F10\"\n").unwrap());
        assert_eq!(cfg.get("keys.toggle_reveal"), Some("0"));
        assert_eq!(cfg.get("keys.save_waypoint"), Some("Numpad1"));
    }

    #[test]
    fn the_0_2_1_keys_move_to_the_number_pad() {
        // What the 0.2.1-0.2.3 settings page saved after the 0.2.2 move (keys_version 2).
        let v2 = "[keys]\nmenu = \"F9\"\ntoggle_reveal = \"0\"\nsave_waypoint = \"ctrl+f10\"\ngo_waypoint = \"Ctrl+F11\"\n\n[mod]\nkeys_version = \"2\"\n";
        let text = migrate(v2).expect("moved");
        let cfg = keys_of(&text);
        assert_eq!(cfg.get("keys.save_waypoint"), Some("Numpad1"));
        assert_eq!(cfg.get("keys.go_waypoint"), Some("Numpad2"));
        assert_eq!(cfg.get("keys.toggle_reveal"), Some("0"));
        assert_eq!(cfg.get("mod.keys_version"), Some("3"));
        assert_eq!(migrate(&text), None, "it runs once");
        let was = keys_of(v2);
        assert_eq!(
            moved_binding(was.get("keys.save_waypoint"), cfg.get("keys.save_waypoint")),
            Some(alloc::vec![Chord::new(Key::Numpad1)])
        );

        // F10 chosen after the 0.2.2 move stays; so does anything after this one.
        let chosen = keys_of(&migrate("[keys]\nsave_waypoint = \"F10\"\n\n[mod]\nkeys_version = \"2\"\n").unwrap());
        assert_eq!(chosen.get("keys.save_waypoint"), Some("F10"));
        assert_eq!(migrate("[keys]\nsave_waypoint = \"Ctrl+F10\"\n\n[mod]\nkeys_version = \"3\"\n"), None);
    }

    #[test]
    fn keys_the_player_chose_stay() {
        let custom = "[keys]\ntoggle_reveal = \"Ctrl+M\"\nsave_waypoint = \"F10, Numpad1\"\ngo_waypoint = \"none\"\n";
        let cfg = keys_of(&migrate(custom).unwrap());
        assert_eq!(cfg.get("keys.toggle_reveal"), Some("Ctrl+M"));
        assert_eq!(cfg.get("keys.save_waypoint"), Some("F10, Numpad1"));
        assert_eq!(cfg.get("keys.go_waypoint"), Some("none"));

        // Once moved, picking an old default again is the player's choice.
        let chosen = "[keys]\nsave_waypoint = \"F10\"\n\n[mod]\nkeys_version = \"3\"\n";
        assert_eq!(migrate(chosen), None);

        // Missing keys stay missing (the compiled defaults apply).
        let cfg = keys_of(&migrate("[mod]\nauto_reveal = true\n").unwrap());
        assert_eq!(cfg.get("keys.toggle_reveal"), None);
        assert_eq!(moved_binding(None, Some("0")), None);
    }

    #[test]
    fn the_new_reveal_key_has_no_modifier_and_no_letter() {
        let chords = parse_bindings(KEY_REVEAL).unwrap();
        assert_eq!(chords, alloc::vec![Chord::new(Key::D0)]);
    }
}
