//! Leonida Atlas (Unlock Map): reveal and explore the State of Leonida with toggleable region
//! outlines, color-coded landmark blips, searchable GPS waypoints, fast travel and custom persistent
//! pins, plus a Saved Spot: save where you stand and go back to it with one key.
//!
//! | Action / Menu   | Default  | What it does                                                     |
//! |-----------------|----------|------------------------------------------------------------------|
//! | `menu`          | F12      | Opens the Leonida Atlas menu (Map & Landmarks, Saved Spot).      |
//! | `toggle_reveal` | 0        | Reveals or hides all enabled Leonida landmark & region blips.    |
//! | `save_waypoint` | Numpad1  | Saves where you stand and which way you face (the Saved Spot).   |
//! | `go_waypoint`   | Numpad2  | Takes you back to the Saved Spot.                                |
//!
//! Each part can be turned off on its own (`[mod] map_enabled`, `[mod] spot_enabled`, or in the
//! menu). The Saved Spot is kept in the mod's store, so it survives a restart; it shows on the map
//! with the other blips, can be found in "Browse All Places", and can be turned into a named pin.
//!
//! The Saved Spot keys keep the action names of the Waypoint mod it replaces, so `[keys]
//! save_waypoint = ...` / `go_waypoint = ...` lines written for Waypoint still apply. The
//! Saved Spot keys use Ctrl because the launcher hands out bare F5-F12 as other mods' menu keys; the
//! reveal toggle is the digit-row 0, which nothing else binds (Shift+M is VIper's multiplayer
//! interaction key, and M opens the game's map with Keyboard and Mouse Settings). Keys an earlier
//! version wrote as defaults move to these once (see [`keys`]). In-game text names the keys from
//! the config, so it follows a player's own bindings.
//!
//! Note on native pause-map fog-of-war: `crates/viper` does not yet expose a typed fog-of-war
//! reveal API. Until it does, the Atlas reveals all Leonida regions and landmarks via named map
//! blips, region outlines, region-entry zones, GPS routing, and safe-drop fast travel.

#![cfg_attr(not(test), no_std)]
#![cfg_attr(test, allow(dead_code))]

extern crate alloc;

mod keys;
mod places;

use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;

use viper::menu::{Event, Menu, MenuHandler, Page, Row};
use viper::{Args, Blip, BlipType, Chord, Error, Flow, Game, GameEvent, Key, Mod, Result, Vec3, Zone};
use viper_rt::config::Config;

use keys::{KEY_GO, KEY_MENU, KEY_REVEAL, KEY_SAVE};

use places::{format_distance, format_enabled_regions, matches_query, nearest_region, parse_enabled_regions, Region, LANDMARKS};

const PIN_PREFIX: &str = "pin.";
const MAX_CUSTOM_PINS: usize = 32;
/// Store keys of the Saved Spot.
const SPOT_POS: &str = "spot.pos";
const SPOT_HEADING: &str = "spot.heading";
const SPOT_NAME: &str = "Saved Spot";

// Menu page IDs.
const PAGE_MAIN: u32 = 1;
const PAGE_ALL_LANDMARKS: u32 = 2;
const PAGE_REGIONS: u32 = 3;
const PAGE_REGION_DETAIL: u32 = 4;
const PAGE_LANDMARK_DETAIL: u32 = 5;
const PAGE_MAP: u32 = 6;
const PAGE_SPOT: u32 = 7;

/// Where the player saved a spot, and which way they faced.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    pos: Vec3,
    heading: f32,
}

fn saved_spot(g: &Game<'_>) -> Option<Spot> {
    let store = g.store();
    let pos = store.get_vec3(SPOT_POS)?;
    let heading = store.get_f64(SPOT_HEADING).unwrap_or(0.0) as f32;
    Some(Spot { pos, heading })
}

fn save_spot_here(g: &Game<'_>) -> Result<Spot> {
    let me = g.player()?;
    let spot = Spot { pos: me.position()?, heading: me.heading()? };
    let store = g.store();
    store.set_vec3(SPOT_POS, spot.pos)?;
    store.set(SPOT_HEADING, spot.heading)?;
    Ok(spot)
}

fn forget_spot(g: &Game<'_>) -> bool {
    let store = g.store();
    let had = store.remove(SPOT_POS);
    store.remove(SPOT_HEADING);
    had
}

/// How long the saved heading is held after the jump back (ms), and how far the player may turn
/// away from it before it is set again (radians, about 1 degree).
const HOLD_HEADING_MS: u64 = 1000;
const HEADING_SLACK: f32 = 0.02;
/// How long after the hold the facing is logged once more, to show whether it stayed (ms).
const CHECK_AFTER_MS: u64 = 1500;

/// The menu draws a title in a 450 px box (40 px DejaVu Sans Bold) and clips what doesn't fit;
/// 440 px leaves the text field's own margins.
const TITLE_PX: u32 = 440;

/// DejaVu Sans Bold advances for ' '..='~', in font units (2048 per em).
const BOLD_ADVANCE: [u16; 95] = [
    713, 934, 1067, 1716, 1425, 2052, 1786, 627, 936, 936, 1071, 1716, 778, 850, 778, 748,
    1425, 1425, 1425, 1425, 1425, 1425, 1425, 1425, 1425, 1425, 819, 819, 1716, 1716, 1716, 1188,
    2048, 1585, 1561, 1503, 1700, 1399, 1399, 1681, 1714, 762, 762, 1587, 1305, 2038, 1714, 1741,
    1501, 1741, 1577, 1475, 1397, 1663, 1585, 2259, 1579, 1483, 1485, 936, 748, 936, 1716, 1024,
    1024, 1382, 1466, 1214, 1466, 1389, 891, 1466, 1458, 702, 702, 1362, 702, 2134, 1458, 1407,
    1466, 1466, 1010, 1219, 979, 1458, 1335, 1892, 1321, 1335, 1192, 1458, 748, 1458, 1716,
];
/// The width of `…` (and of anything outside ASCII, a safe guess), in font units.
const BOLD_WIDE: u16 = 2048;

/// The width of `s` as a 40 px bold title, in pixels.
fn title_px(s: &str) -> u32 {
    let units: u32 = s
        .chars()
        .map(|c| match c {
            ' '..='~' => BOLD_ADVANCE[c as usize - 0x20] as u32,
            _ => BOLD_WIDE as u32,
        })
        .sum();
    units * 40 / 2048
}

/// `name` as a page title: shortened with an ellipsis when it would not fit the title box.
fn fit_title(name: &str) -> String {
    if title_px(name) <= TITLE_PX {
        return name.into();
    }
    let mut cut: String = name.into();
    while !cut.is_empty() && title_px(&format!("{}\u{2026}", cut.trim_end())) > TITLE_PX {
        cut.pop();
    }
    format!("{}\u{2026}", cut.trim_end())
}

fn return_to_spot(g: &Game<'_>, spot: Spot) -> Result<()> {
    let me = g.player()?;
    me.teleport(spot.pos)?;
    // Turning the ped's body alone does not stick: its movement task still has the pre-jump way as
    // its desired heading and turns the ped back to it (0.2.2 held the body for 750 ms; it turned
    // back during and after the hold). Drop the old movement task, turn the body, and give the
    // game's own turn task the saved heading, which also sets the desired heading.
    // In a vehicle, clearing tasks would throw the player out, so there only the body is turned.
    let want = spot.heading;
    let on_foot = matches!(me.vehicle(), Ok(None));
    if on_foot {
        let _ = me.clear_tasks();
    }
    me.set_heading(want)?;
    if on_foot {
        if let Err(e) = me.turn_to(want, Some(HOLD_HEADING_MS as u32)) {
            viper::log!("unlock-map: turn task not given ({e:?}); holding the heading only");
        }
    }
    let start = g.now_ms();
    let (until, check_at) = (start + HOLD_HEADING_MS, start + HOLD_HEADING_MS + CHECK_AFTER_MS);
    let mut fixes = 0u32;
    g.every(1, move |g| {
        let Ok(me) = g.player() else { return Ok(Flow::Stop) };
        let h = me.heading()?;
        let now = g.now_ms();
        if now < until {
            if viper_rt::math::wrap_angle(h - want).abs() > HEADING_SLACK {
                fixes += 1;
                me.set_heading(want)?;
            }
            return Ok(Flow::Continue);
        }
        if fixes != u32::MAX {
            viper::log!(
                "unlock-map: facing {:.1} deg at the saved spot after the hold (saved {:.1}, re-set {fixes} times)",
                h.to_degrees(),
                want.to_degrees()
            );
            fixes = u32::MAX;
        }
        if now < check_at {
            return Ok(Flow::Continue);
        }
        viper::log!(
            "unlock-map: facing {:.1} deg {:.1} s after the hold (saved {:.1})",
            h.to_degrees(),
            CHECK_AFTER_MS as f32 / 1000.0,
            want.to_degrees()
        );
        Ok(Flow::Stop)
    });
    viper::log!("unlock-map: back at the saved spot ({:.1}, {:.1}, {:.1})", spot.pos.x, spot.pos.y, spot.pos.z);
    let _ = g.subtitle("Back at your Saved Spot", 2500);
    Ok(())
}

fn no_spot_hint(g: &Game<'_>, save_key: &str) {
    let _ = g.help_text(&format!("No spot saved yet. Use Save Spot ({save_key}) where you want to come back to."), 4500);
}

/// The keys as the player has them bound, for in-game text.
#[derive(Clone, Debug, PartialEq)]
struct KeyLabels {
    menu: String,
    reveal: String,
    save: String,
    go: String,
}

impl KeyLabels {
    /// `cfg`: the config after the one-time key move, when there is a file (else this start's).
    fn from_config(m: &Mod, cfg: Option<&Config>) -> Self {
        let get = |action: &str, default: &str| key_label(key_now(m, cfg, action), default);
        KeyLabels {
            menu: get("menu", KEY_MENU),
            reveal: get("toggle_reveal", KEY_REVEAL),
            save: get("save_waypoint", KEY_SAVE),
            go: get("go_waypoint", KEY_GO),
        }
    }
}

/// A `[keys]` entry as text for the player: the default when unset, "no key" when unbound, else
/// the first of its keys.
fn key_label(raw: Option<&str>, default: &str) -> String {
    let v = raw.map(str::trim).unwrap_or(default);
    let first = v.split(',').next().unwrap_or("").trim();
    if first.is_empty() || first.eq_ignore_ascii_case("none") {
        return "no key".to_string();
    }
    // The number pad as the player reads it: `Num 1` for `Numpad1`, `Num /` for `NumpadDivide`.
    let lower = first.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("numpad").or_else(|| lower.strip_prefix("num")) {
        let sym = match rest {
            "divide" | "slash" => "/",
            "multiply" | "star" => "*",
            "subtract" | "minus" => "-",
            "add" | "plus" => "+",
            "decimal" | "dot" => ".",
            d if d.len() == 1 && d.as_bytes()[0].is_ascii_digit() => d,
            _ => return first.to_string(),
        };
        return format!("Num {sym}");
    }
    first.to_string()
}

/// A unified entry in the Atlas: a built-in landmark, a user-saved custom pin, or the Saved Spot.
#[derive(Clone, Debug, PartialEq)]
enum AtlasEntry {
    Builtin(usize),
    Custom { name: String, pos: Vec3 },
    Spot(Spot),
}

impl AtlasEntry {
    fn name(&self) -> &str {
        match self {
            AtlasEntry::Builtin(i) => LANDMARKS[*i].name,
            AtlasEntry::Custom { name, .. } => name.as_str(),
            AtlasEntry::Spot(_) => SPOT_NAME,
        }
    }

    fn region_label(&self) -> &'static str {
        match self {
            AtlasEntry::Builtin(i) => LANDMARKS[*i].region.name(),
            AtlasEntry::Custom { .. } => "Custom Pin",
            AtlasEntry::Spot(_) => SPOT_NAME,
        }
    }

    fn pos(&self) -> Vec3 {
        match self {
            AtlasEntry::Builtin(i) => LANDMARKS[*i].pos,
            AtlasEntry::Custom { pos, .. } => *pos,
            AtlasEntry::Spot(s) => s.pos,
        }
    }

    fn summary(&self) -> &'static str {
        match self {
            AtlasEntry::Builtin(i) => LANDMARKS[*i].summary,
            AtlasEntry::Custom { .. } => "Player-pinned Leonida location",
            AtlasEntry::Spot(_) => "Where you last used Save Spot",
        }
    }
}

/// Shared runtime state.
struct AtlasState {
    /// Feature group switches: the map part (blips, banners, browsing, pins) and the Saved Spot.
    map_enabled: bool,
    spot_enabled: bool,
    revealed: bool,
    auto_reveal: bool,
    show_region_rings: bool,
    region_banners: bool,
    enabled_regions: [bool; 6],
    /// Active landmark blips: `(name, blip)`.
    landmark_blips: Vec<(String, Blip)>,
    /// Active region outline blips.
    region_blips: Vec<Blip>,
    /// Currently flashing landmark name, if any.
    focused_name: Option<String>,
    /// The hotkeys as bound, for in-game text.
    keys: KeyLabels,
}

impl AtlasState {
    fn enabled_region_count(&self) -> usize {
        self.enabled_regions.iter().filter(|&&b| b).count()
    }

    /// Removes every blip created by this mod.
    fn clear_blips(&mut self, g: &Game<'_>) -> usize {
        let mut removed = 0usize;
        for (_, b) in self.landmark_blips.drain(..) {
            if g.remove_blip(b).is_ok() {
                removed += 1;
            }
        }
        for b in self.region_blips.drain(..) {
            if g.remove_blip(b).is_ok() {
                removed += 1;
            }
        }
        self.focused_name = None;
        self.revealed = false;
        removed
    }

    /// Rebuilds all blips according to `enabled_regions`, `show_region_rings`, saved pins and the
    /// Saved Spot.
    fn apply_blips(&mut self, g: &Game<'_>) -> Result<(usize, usize)> {
        self.clear_blips(g);
        let mut placed_landmarks = 0usize;
        let mut placed_rings = 0usize;

        for lm in LANDMARKS {
            if !self.enabled_regions[lm.region.index()] {
                continue;
            }
            if let Ok(blip) = g.add_blip(BlipType::LOCATION, lm.pos) {
                let _ = g.set_blip_style(blip, lm.region.blip_style(), true);
                let _ = g.set_blip_name(blip, lm.name);
                self.landmark_blips.push((lm.name.to_string(), blip));
                placed_landmarks += 1;
            }
        }

        for (name, pos) in custom_pins(g) {
            if let Ok(blip) = g.add_blip(BlipType::OBJECTIVE, pos) {
                let _ = g.set_blip_style(blip, BlipType::YELLOW, true);
                let _ = g.set_blip_name(blip, &name);
                self.landmark_blips.push((name, blip));
                placed_landmarks += 1;
            }
        }

        if let Some(spot) = saved_spot(g).filter(|_| self.spot_enabled) {
            if let Ok(blip) = g.add_blip(BlipType::OBJECTIVE, spot.pos) {
                let _ = g.set_blip_style(blip, BlipType::GREEN, true);
                let _ = g.set_blip_name(blip, SPOT_NAME);
                self.landmark_blips.push((SPOT_NAME.to_string(), blip));
                placed_landmarks += 1;
            }
        }

        if self.show_region_rings {
            for r in Region::ALL {
                if !self.enabled_regions[r.index()] {
                    continue;
                }
                let (center, radius) = r.bounds();
                if let Ok(ring) = g.add_radius_blip(BlipType::RADIUS_OUTLINE, center, radius) {
                    let _ = g.set_blip_style(ring, r.blip_style(), true);
                    let _ = g.set_blip_name(ring, r.name());
                    self.region_blips.push(ring);
                    placed_rings += 1;
                }
            }
        }

        self.revealed = true;
        Ok((placed_landmarks, placed_rings))
    }

    /// Rebuilds the blips if they are showing (after a pin or the Saved Spot changed).
    fn refresh_blips(&mut self, g: &Game<'_>) {
        if self.revealed {
            let _ = self.apply_blips(g);
        }
    }

    fn toggle_focus(&mut self, g: &Game<'_>, name: &str) -> Result<bool> {
        if !self.revealed {
            self.apply_blips(g)?;
        }
        // Turn off previous flash if different.
        if let Some(prev) = self.focused_name.take() {
            if let Some((_, b)) = self.landmark_blips.iter().find(|(n, _)| n == &prev) {
                let _ = g.set_blip_style(*b, BlipType::FLASH, false);
            }
            if prev == name {
                return Ok(false);
            }
        }
        if let Some((_, b)) = self.landmark_blips.iter().find(|(n, _)| n == name) {
            g.set_blip_style(*b, BlipType::FLASH, true)?;
            self.focused_name = Some(name.to_string());
            return Ok(true);
        }
        Ok(false)
    }

    fn persist_settings(&self, g: &Game<'_>) {
        let s = g.settings();
        let _ = s.set("map_enabled", self.map_enabled);
        let _ = s.set("spot_enabled", self.spot_enabled);
        let _ = s.set("auto_reveal", self.auto_reveal);
        let _ = s.set("show_region_rings", self.show_region_rings);
        let _ = s.set("region_banners", self.region_banners);
        let _ = s.set("enabled_regions", format_enabled_regions(&self.enabled_regions));
        let _ = s.save();
    }
}

/// Reads user-saved custom pins from `Game::store()`.
fn custom_pins(g: &Game<'_>) -> Vec<(String, Vec3)> {
    g.store()
        .with_prefix(PIN_PREFIX)
        .into_iter()
        .filter_map(|(name, v)| Some((name, viper::storage::parse_vec3(&v)?)))
        .collect()
}

/// Built-in landmarks, custom pins and (when that part is on and a spot is saved) the Saved Spot.
fn all_entries(g: &Game<'_>, with_spot: bool) -> Vec<AtlasEntry> {
    let mut out: Vec<AtlasEntry> = Vec::new();
    if let Some(spot) = saved_spot(g).filter(|_| with_spot) {
        out.push(AtlasEntry::Spot(spot));
    }
    out.extend((0..LANDMARKS.len()).map(AtlasEntry::Builtin));
    for (name, pos) in custom_pins(g) {
        out.push(AtlasEntry::Custom { name, pos });
    }
    out
}

fn find_entry(g: &Game<'_>, with_spot: bool, query: &str) -> Option<AtlasEntry> {
    all_entries(g, with_spot)
        .into_iter()
        .find(|e| matches_query(e.name(), query) || matches_query(e.region_label(), query))
}

/// Saves `pos` as a custom pin (`name`, or the next free "Pin N").
fn save_pin(g: &Game<'_>, name: Option<&str>, pos: Vec3) -> Result<String> {
    let existing = custom_pins(g);
    if existing.len() >= MAX_CUSTOM_PINS {
        return Err(Error::Refused("custom pin limit reached (max 32)"));
    }
    let name = match name.map(str::trim).filter(|s| !s.is_empty()) {
        Some(n) => n.to_string(),
        None => (1..)
            .map(|i| format!("Pin {i}"))
            .find(|n| !existing.iter().any(|(e, _)| e == n))
            .unwrap_or_else(|| "Pin".to_string()),
    };
    g.store().set_vec3(&format!("{PIN_PREFIX}{name}"), pos)?;
    Ok(name)
}

/// Asks for a pin name, then pins `pos` (the player's position when `pos` is `None`).
fn ask_pin(g: &Game<'_>, st: &Rc<RefCell<AtlasState>>, title: &str, pos: Option<Vec3>) -> Result<()> {
    let st = st.clone();
    let suggested = format!("Pin {}", custom_pins(g).len() + 1);
    g.ask_text(title, &suggested, move |g, answer| {
        let Some(raw) = answer.map(|a| a.trim().to_string()).filter(|a| !a.is_empty()) else {
            return Ok(());
        };
        let pos = match pos {
            Some(p) => p,
            None => g.player()?.position()?,
        };
        let name = save_pin(g, Some(&raw), pos)?;
        st.borrow_mut().refresh_blips(g);
        g.notify(&format!("Pinned '{name}' to Leonida Atlas"))
    })
}

fn set_gps_to(g: &Game<'_>, name: &str, pos: Vec3) -> Result<()> {
    g.set_waypoint(pos)?;
    let dist = g
        .player()
        .and_then(|p| p.position())
        .map(|here| format!(" ({})", format_distance(here.distance(pos))))
        .unwrap_or_default();
    let _ = g.help_text(&format!("GPS waypoint set: {name}{dist}"), 4500);
    Ok(())
}

fn fast_travel_safe(g: &Game<'_>, name: &str, pos: Vec3) -> Result<()> {
    g.set_waypoint(pos)?;
    match g.player()?.teleport_to_waypoint() {
        Ok(()) => {
            let _ = g.subtitle(&format!("Traveling to {name}..."), 3500);
            Ok(())
        }
        Err(Error::Refused(_)) => {
            let _ = g.help_text(&format!("GPS set to {name}. Exit your vehicle for safe-drop fast travel, or use Direct Teleport."), 5500);
            Ok(())
        }
        Err(e) => Err(e),
    }
}

#[cfg(not(test))]
viper::register!(register);

/// `action`'s binding from now on: the migrated file's, else the one this start was given.
fn key_now<'a>(m: &'a Mod, cfg: Option<&'a Config>, action: &str) -> Option<&'a str> {
    match cfg {
        Some(c) => c.get(&format!("keys.{action}")),
        None => m.key_setting(action),
    }
}

/// Registers `action` on `default` (or the player's binding), or, when the one-time key move has
/// just changed its key, on the new key at once: under a name used only for this start, since the
/// config this start was given still binds `action` itself to the old key. That name is never
/// written anywhere, so the config and Key Bindings only ever see `action`.
fn action_now<F>(m: &mut Mod, cfg: Option<&Config>, action: &str, default: Chord, run: F)
where
    F: FnMut(&Game<'_>) -> Result<()> + 'static,
{
    let now = cfg.and_then(|c| c.get(&format!("keys.{action}")));
    match keys::moved_binding(m.key_setting(action), now) {
        Some(chords) => {
            viper::log!(
                "unlock-map: `{action}` moved from {} to {} (the old default)",
                m.key_setting(action).unwrap_or("").trim(),
                now.unwrap_or("").trim()
            );
            m.action(&format!("{action}_moved"), chords, run);
        }
        None => {
            m.action(action, default, run);
        }
    }
}

#[allow(dead_code)]
fn register(m: &mut Mod) {
    m.author("VIper").description(
        "Reveal and explore the State of Leonida map with landmark blips, region outlines, GPS waypoints and fast travel, \
         and save a spot to return to with one key.",
    );

    // The one-time key move, before anything is bound (see `keys`).
    let cfg = keys::load_and_migrate().map(|t| Config::parse(&t).0);
    let cfg = cfg.as_ref();

    let state = Rc::new(RefCell::new(AtlasState {
        map_enabled: m.setting_bool("map_enabled").unwrap_or(true),
        spot_enabled: m.setting_bool("spot_enabled").unwrap_or(true),
        revealed: false,
        auto_reveal: m.setting_bool("auto_reveal").unwrap_or(false),
        show_region_rings: m.setting_bool("show_region_rings").unwrap_or(false),
        region_banners: m.setting_bool("region_banners").unwrap_or(true),
        enabled_regions: parse_enabled_regions(m.setting("enabled_regions")),
        landmark_blips: Vec::new(),
        region_blips: Vec::new(),
        focused_name: None,
        keys: KeyLabels::from_config(m, cfg),
    }));

    // Region zones, so entering a major Leonida region can display a discovery banner.
    for r in Region::ALL {
        let (center, radius) = r.bounds();
        m.zone(r.slug(), Zone::circle(center.x, center.y, radius));
    }

    // The Leonida Atlas menu on F12 (rebindable via [keys] menu = "..."; the launcher assigns one).
    m.menu(Key::F12, AtlasMenu::new(state.clone()));

    // Quick-toggle reveal on 0 (rebindable via [keys] toggle_reveal = "...").
    {
        let st = state.clone();
        action_now(m, cfg, "toggle_reveal", Chord::new(Key::D0), move |g| {
            let mut s = st.borrow_mut();
            if !s.map_enabled {
                viper::log!("unlock-map: map features are off; toggle_reveal ignored");
                return Ok(());
            }
            if s.revealed {
                let n = s.clear_blips(g);
                viper::log!("unlock-map: hid {n} blips");
                let _ = g.notify(&format!("Leonida Atlas hidden ({n} blips removed)"));
            } else {
                let (lm, rings) = s.apply_blips(g)?;
                viper::log!("unlock-map: revealed {lm} landmarks and {rings} region outlines");
                let _ = g.big_message(
                    "Leonida Map Unlocked",
                    &format!("{lm} landmarks visible across {} regions", s.enabled_region_count()),
                    3.5,
                );
            }
            Ok(())
        });
    }

    // Saved Spot: Num 1 saves where you stand, Num 2 takes you back. The action names are those of
    // the Waypoint mod this part replaces, so its key bindings carry over.
    {
        let st = state.clone();
        action_now(m, cfg, "save_waypoint", Chord::new(Key::Numpad1), move |g| {
            if !st.borrow().spot_enabled {
                return Ok(());
            }
            let spot = save_spot_here(g)?;
            st.borrow_mut().refresh_blips(g);
            let (region, _) = nearest_region(spot.pos);
            viper::log!("unlock-map: spot saved at ({:.1}, {:.1}, {:.1})", spot.pos.x, spot.pos.y, spot.pos.z);
            let _ = g.notify(&format!("Spot saved near {}", region.name()));
            Ok(())
        });
    }
    {
        let st = state.clone();
        action_now(m, cfg, "go_waypoint", Chord::new(Key::Numpad2), move |g| {
            if !st.borrow().spot_enabled {
                return Ok(());
            }
            match saved_spot(g) {
                Some(spot) => return_to_spot(g, spot),
                None => {
                    no_spot_hint(g, &st.borrow().keys.save);
                    Ok(())
                }
            }
        });
    }

    // Apply auto-reveal if configured in TOML / launcher UI.
    {
        let st = state.clone();
        m.on_start(move |g| {
            let mut s = st.borrow_mut();
            if s.map_enabled && s.auto_reveal {
                let (lm, rings) = s.apply_blips(g)?;
                viper::log!("unlock-map: auto-revealed {lm} landmarks and {rings} region outlines");
                let _ = g.notify(&format!("Leonida Atlas: {lm} landmarks revealed ({} menu)", s.keys.menu));
            } else {
                let k = &s.keys;
                viper::log!(
                    "unlock-map: ready ({} Leonida Atlas, {} reveal, {}/{} Saved Spot)",
                    k.menu,
                    k.reveal,
                    k.save,
                    k.go
                );
            }
            Ok(())
        });
    }

    // A rebuilt copy replacing this one (hot reload) starts clean.
    {
        let st = state.clone();
        m.on_unload(move |g| {
            st.borrow_mut().clear_blips(g);
            Ok(())
        });
    }

    // Show a subtle region banner when crossing into a Leonida region.
    {
        let st = state.clone();
        m.on_game_event(move |g, event| {
            if let GameEvent::ZoneEntered { zone } = event {
                let s = st.borrow();
                if s.map_enabled && s.region_banners {
                    if let Some(region) = Region::from_slug(zone) {
                        let _ = g.subtitle(&format!("{} — {}", region.name(), region.tagline()), 4000);
                    }
                }
            }
            Ok(())
        });
    }

    // Console commands (usable via VIper debug console mod).
    {
        let st = state.clone();
        m.command("map_reveal", "reveal all enabled Leonida landmark & region blips", move |g, _| {
            let mut s = st.borrow_mut();
            if !s.map_enabled {
                return Err(Error::Refused("map features are turned off (Leonida Atlas menu)"));
            }
            let (lm, rings) = s.apply_blips(g)?;
            Ok(Args::new().with(format!("revealed {lm} landmarks, {rings} region outlines")))
        });
    }
    {
        let st = state.clone();
        m.command("map_hide", "remove all Unlock Map blips", move |g, _| {
            let n = st.borrow_mut().clear_blips(g);
            Ok(Args::new().with(format!("removed {n} blips")))
        });
    }
    {
        let st = state.clone();
        m.command("map_goto", "<place>: set GPS waypoint to a Leonida landmark, pin or the saved spot", move |g, a| {
            let q = a.str(0).ok_or(Error::InvalidArgument("usage: map_goto <name>"))?;
            let entry = find_entry(g, st.borrow().spot_enabled, q).ok_or(Error::NotFound)?;
            set_gps_to(g, entry.name(), entry.pos())?;
            Ok(Args::new().with(format!("waypoint set to {}", entry.name())))
        });
    }
    {
        let st = state.clone();
        m.command("map_tp", "<place>: fast travel to a Leonida landmark, pin or the saved spot", move |g, a| {
            let q = a.str(0).ok_or(Error::InvalidArgument("usage: map_tp <name>"))?;
            let entry = find_entry(g, st.borrow().spot_enabled, q).ok_or(Error::NotFound)?;
            fast_travel_safe(g, entry.name(), entry.pos())?;
            Ok(Args::new().with(format!("traveling to {}", entry.name())))
        });
    }
    {
        let st = state.clone();
        m.command("map_pin", "[name]: pin current position to the Leonida Atlas", move |g, a| {
            let pos = g.player()?.position()?;
            let name = save_pin(g, a.str(0), pos)?;
            st.borrow_mut().refresh_blips(g);
            Ok(Args::new().with(format!("pinned {name} at ({:.0}, {:.0}, {:.0})", pos.x, pos.y, pos.z)))
        });
    }
    {
        let st = state.clone();
        m.command("map_status", "show Leonida Atlas status and nearest region", move |g, _| {
            let s = st.borrow();
            let here = g.player().and_then(|p| p.position()).ok();
            let near = here
                .map(|p| {
                    let (r, d) = nearest_region(p);
                    format!("nearest: {} ({})", r.name(), format_distance(d))
                })
                .unwrap_or_else(|| "position unavailable".to_string());
            let pool = g
                .blip_count()
                .map(|(used, cap)| format!("blips {used}/{cap}"))
                .unwrap_or_else(|| "blip pool n/a".to_string());
            let spot = match saved_spot(g) {
                Some(sp) => format!("({:.0}, {:.0}, {:.0})", sp.pos.x, sp.pos.y, sp.pos.z),
                None => "none".to_string(),
            };
            Ok(Args::new().with(format!(
                "map={}, spot={}, revealed={}, atlas_blips={}, {pool}, {near}, saved_spot={spot}",
                s.map_enabled,
                s.spot_enabled,
                s.revealed,
                s.landmark_blips.len() + s.region_blips.len()
            )))
        });
    }
}

/// What a row of the hub, Map, Saved Spot and place-detail pages does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowId {
    OpenMap,
    OpenSpot,
    Browse,
    MapEnabled,
    Reveal,
    Rings,
    Banners,
    AutoReveal,
    Regions,
    PinHere,
    ClearGps,
    SpotEnabled,
    SpotSave,
    SpotReturn,
    SpotGps,
    SpotToPin,
    SpotForget,
    Gps,
    TravelSafe,
    TravelDirect,
    Flash,
    DeletePin,
}

/// The rows of a page, each with what it does.
type Rows = Vec<(RowId, Row)>;

/// Interactive in-game menu for the Leonida Atlas.
struct AtlasMenu {
    state: Rc<RefCell<AtlasState>>,
    /// What each row does, per page built from [`RowId`]s.
    row_ids: Vec<(u32, Vec<RowId>)>,
    search_results: Vec<AtlasEntry>,
    active_region: Region,
    active_entry: Option<AtlasEntry>,
}

impl AtlasMenu {
    fn new(state: Rc<RefCell<AtlasState>>) -> Self {
        Self {
            state,
            row_ids: Vec::new(),
            search_results: Vec::new(),
            active_region: Region::ViceCity,
            active_entry: None,
        }
    }

    /// Remembers what the rows of `page` do and returns the rows.
    fn take_rows(&mut self, page: u32, rows: Rows) -> Vec<Row> {
        let (ids, rows): (Vec<RowId>, Vec<Row>) = rows.into_iter().unzip();
        self.row_ids.retain(|(p, _)| *p != page);
        self.row_ids.push((page, ids));
        rows
    }

    fn row_id(&self, page: u32, row: usize) -> Option<RowId> {
        self.row_ids.iter().find(|(p, _)| *p == page)?.1.get(row).copied()
    }

    /// Rebuilds the page on top (its rows depend on what just changed).
    fn refresh(&mut self, g: &Game<'_>, menu: &mut Menu, page: u32) {
        let rows = match page {
            PAGE_MAP => self.map_rows(),
            PAGE_SPOT => self.spot_rows(g),
            _ => return,
        };
        let rows = self.take_rows(page, rows);
        if let Some(p) = menu.page_mut().filter(|p| p.id == page) {
            p.set_rows(rows);
        }
    }

    fn main_page(&mut self, g: &Game<'_>) -> Page {
        let (map_on, spot_on, revealed, active, keys) = {
            let s = self.state.borrow();
            (s.map_enabled, s.spot_enabled, s.revealed, s.landmark_blips.len(), s.keys.clone())
        };
        let here = g.player().and_then(|p| p.position()).ok();
        let spot_detail = match (spot_on, saved_spot(g)) {
            (false, _) => "OFF".to_string(),
            (true, None) => "nothing saved".to_string(),
            (true, Some(spot)) => here.map_or_else(|| "saved".to_string(), |h| format_distance(h.distance(spot.pos))),
        };
        let map_detail = match (map_on, revealed) {
            (false, _) => "OFF".to_string(),
            (true, true) => format!("{active} on map"),
            (true, false) => "hidden".to_string(),
        };
        let mut rows: Rows = vec![
            (
                RowId::OpenMap,
                Row::submenu("Map & Landmarks")
                    .detail(map_detail)
                    .description(format!("Landmark blips, region outlines, region banners, custom pins and GPS ({} reveals).", keys.reveal)),
            ),
            (
                RowId::OpenSpot,
                Row::submenu(SPOT_NAME)
                    .detail(spot_detail)
                    .description(format!("Save where you stand and come back to it ({} saves, {} returns).", keys.save, keys.go)),
            ),
        ];
        if map_on {
            rows.push((
                RowId::Browse,
                Row::submenu("Browse All Places")
                    .detail(format!("{}", all_entries(g, spot_on).len()))
                    .description("Search every landmark, custom pin and your Saved Spot; set GPS or fast travel."),
            ));
        }
        let rows = self.take_rows(PAGE_MAIN, rows);
        Page::new(PAGE_MAIN, "Leonida Atlas", rows)
    }

    fn map_rows(&self) -> Rows {
        let s = self.state.borrow();
        let mut rows: Rows = vec![(
            RowId::MapEnabled,
            Row::toggle("Map Features", s.map_enabled)
                .description("Turn the whole map part on or off: blips, outlines, banners, browsing and pins."),
        )];
        if !s.map_enabled {
            return rows;
        }
        let active_count = s.landmark_blips.len();
        rows.extend([
            (
                RowId::Reveal,
                Row::toggle("Reveal All Landmarks", s.revealed)
                    .detail(if s.revealed { format!("{active_count} active") } else { "OFF".to_string() })
                    .description(format!("Place color-coded blips for all enabled Leonida regions & custom pins ({}).", s.keys.reveal)),
            ),
            (
                RowId::Rings,
                Row::toggle("Show Region Outlines", s.show_region_rings)
                    .detail(if s.show_region_rings { "6 regions" } else { "OFF" })
                    .description("Draw circular boundary outlines around Leonida's 6 major regions on the map."),
            ),
            (
                RowId::Banners,
                Row::toggle("Region Entry Banners", s.region_banners)
                    .description("Show a region banner when you travel into a new part of Leonida."),
            ),
            (
                RowId::AutoReveal,
                Row::toggle("Auto-Reveal on Start", s.auto_reveal)
                    .description("Automatically reveal Leonida blips whenever you load into the world."),
            ),
            (
                RowId::Browse,
                Row::submenu("Browse All Places")
                    .description("Search every Leonida landmark, custom pin and your Saved Spot; set GPS or fast travel."),
            ),
            (
                RowId::Regions,
                Row::submenu("Regions of Leonida")
                    .detail(format!("{}/6 on", s.enabled_region_count()))
                    .description("Toggle individual regions on the map or browse landmarks by region."),
            ),
            (
                RowId::PinHere,
                Row::action("Pin Current Location").description("Save where you stand as a custom Leonida Atlas landmark & blip."),
            ),
            (RowId::ClearGps, Row::action("Clear Map Waypoint").description("Remove your active GPS route and waypoint.")),
        ]);
        rows
    }

    fn spot_rows(&self, g: &Game<'_>) -> Rows {
        let (on, keys) = {
            let s = self.state.borrow();
            (s.spot_enabled, s.keys.clone())
        };
        let mut rows: Rows = vec![(
            RowId::SpotEnabled,
            Row::toggle("Saved Spot Keys", on).description(format!(
                "{} saves where you stand, {} takes you back. Turn off to make both keys do nothing.",
                keys.save, keys.go
            )),
        )];
        if !on {
            return rows;
        }
        let spot = saved_spot(g);
        let here = g.player().and_then(|p| p.position()).ok();
        let dist = match (spot, here) {
            (Some(s), Some(h)) => format_distance(h.distance(s.pos)),
            (Some(_), None) => "saved".to_string(),
            (None, _) => "nothing saved".to_string(),
        };
        rows.extend([
            (
                RowId::SpotSave,
                Row::action("Save Spot Here").description(format!("Remember where you stand and which way you face (same as {}).", keys.save)),
            ),
            (
                RowId::SpotReturn,
                Row::action("Return to Saved Spot")
                    .detail(dist)
                    .description(format!("Go straight back there, facing the same way (same as {}).", keys.go)),
            ),
            (RowId::SpotGps, Row::action("Set GPS to Saved Spot").description("Draw a GPS route to your Saved Spot instead.")),
            (
                RowId::SpotToPin,
                Row::action("Save Spot as Pin")
                    .detail(format!("{}/{MAX_CUSTOM_PINS}", custom_pins(g).len()))
                    .description("Keep the Saved Spot as a named custom pin in the Atlas, so you can save a new spot."),
            ),
            (RowId::SpotForget, Row::action("Forget Saved Spot").description("Clear the Saved Spot and its map blip.")),
        ]);
        rows
    }

    fn browse_rows(&mut self, g: &Game<'_>, filter: &str) -> Vec<Row> {
        let here = g.player().and_then(|p| p.position()).ok();
        let entries: Vec<AtlasEntry> = all_entries(g, self.state.borrow().spot_enabled)
            .into_iter()
            .filter(|e| matches_query(e.name(), filter) || matches_query(e.region_label(), filter))
            .collect();
        let rows = entries
            .iter()
            .map(|e| {
                let detail = here.map_or_else(|| e.region_label().to_string(), |h| format_distance(h.distance(e.pos())));
                Row::submenu(e.name())
                    .detail(detail)
                    .description(format!("{} — {}", e.region_label(), e.summary()))
            })
            .collect();
        self.search_results = entries;
        rows
    }

    fn regions_page(&self) -> Page {
        let s = self.state.borrow();
        let rows: Vec<Row> = Region::ALL
            .iter()
            .map(|r| {
                let count = LANDMARKS.iter().filter(|l| l.region == *r).count();
                let status = if s.enabled_regions[r.index()] { "ON" } else { "OFF" };
                Row::submenu(r.name()).detail(format!("{status} · {count}")).description(r.tagline())
            })
            .collect();
        Page::new(PAGE_REGIONS, "Regions of Leonida", rows)
    }

    fn region_detail_page(&self, g: &Game<'_>, region: Region) -> Page {
        let s = self.state.borrow();
        let here = g.player().and_then(|p| p.position()).ok();
        let enabled = s.enabled_regions[region.index()];
        let mut rows = vec![Row::toggle("Show Region on Map", enabled)
            .description("Include this region's landmarks and outline when the Atlas is revealed.")];
        for lm in LANDMARKS.iter().filter(|l| l.region == region) {
            let dist = here.map_or_else(String::new, |h| format_distance(h.distance(lm.pos)));
            rows.push(Row::submenu(lm.name).detail(dist).description(lm.summary));
        }
        Page::new(PAGE_REGION_DETAIL, region.name(), rows)
    }

    fn open_entry(&mut self, g: &Game<'_>, menu: &mut Menu, entry: AtlasEntry) {
        let pos = entry.pos();
        let dist = g
            .player()
            .and_then(|p| p.position())
            .map(|h| format_distance(h.distance(pos)))
            .unwrap_or_default();
        let flashing = self.state.borrow().focused_name.as_deref() == Some(entry.name());
        let mut rows: Rows = vec![
            (
                RowId::Gps,
                Row::action("Set GPS Waypoint").detail(dist).description("Mark this place on your map and draw a GPS route."),
            ),
            (
                RowId::TravelSafe,
                Row::action("Fast Travel (Safe Drop)").description("Teleport on foot above the place and land safely once ground loads."),
            ),
            (
                RowId::TravelDirect,
                Row::action("Fast Travel (Direct)").description(format!("Teleport directly to ({:.0}, {:.0}, {:.0}).", pos.x, pos.y, pos.z)),
            ),
            (
                RowId::Flash,
                Row::toggle("Highlight Blip (Flash)", flashing).description("Flash this place's blip on the pause map so it stands out."),
            ),
        ];
        match entry {
            AtlasEntry::Custom { .. } => {
                rows.push((RowId::DeletePin, Row::action("Delete Custom Pin").description("Remove this saved custom pin from your Atlas.")));
            }
            AtlasEntry::Spot(_) => {
                rows.push((RowId::SpotToPin, Row::action("Save Spot as Pin").description("Keep this spot as a named custom pin.")));
                rows.push((RowId::SpotForget, Row::action("Forget Saved Spot").description("Clear the Saved Spot and its map blip.")));
            }
            AtlasEntry::Builtin(_) => {}
        }
        let title = fit_title(entry.name());
        self.active_entry = Some(entry);
        let rows = self.take_rows(PAGE_LANDMARK_DETAIL, rows);
        menu.push(Page::new(PAGE_LANDMARK_DETAIL, title, rows));
    }

    fn toggled(&mut self, g: &Game<'_>, menu: &mut Menu, page: u32, id: RowId, on: bool) -> Result<()> {
        match id {
            RowId::MapEnabled => {
                {
                    let mut s = self.state.borrow_mut();
                    s.map_enabled = on;
                    if !on {
                        s.clear_blips(g);
                    }
                    s.persist_settings(g);
                }
                let _ = g.notify(if on { "Leonida Atlas map features on" } else { "Leonida Atlas map features off" });
                self.refresh(g, menu, page);
            }
            RowId::SpotEnabled => {
                {
                    let mut s = self.state.borrow_mut();
                    s.spot_enabled = on;
                    s.refresh_blips(g);
                    s.persist_settings(g);
                }
                let _ = g.notify(if on { "Saved Spot keys on" } else { "Saved Spot keys off" });
                self.refresh(g, menu, page);
            }
            RowId::Reveal => {
                let mut s = self.state.borrow_mut();
                if on {
                    let (lm, rings) = s.apply_blips(g)?;
                    let _ = g.notify(&format!("Leonida Atlas revealed ({lm} landmarks, {rings} outlines)"));
                } else {
                    let n = s.clear_blips(g);
                    let _ = g.notify(&format!("Leonida Atlas hidden ({n} blips removed)"));
                }
            }
            RowId::Rings => {
                let mut s = self.state.borrow_mut();
                s.show_region_rings = on;
                s.refresh_blips(g);
                s.persist_settings(g);
            }
            RowId::Banners => {
                let mut s = self.state.borrow_mut();
                s.region_banners = on;
                s.persist_settings(g);
            }
            RowId::AutoReveal => {
                let mut s = self.state.borrow_mut();
                s.auto_reveal = on;
                s.persist_settings(g);
            }
            RowId::Flash => {
                if let Some(entry) = self.active_entry.as_ref() {
                    let on = self.state.borrow_mut().toggle_focus(g, entry.name())?;
                    let _ = g.notify(if on { "Blip flashing on map" } else { "Blip highlight off" });
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn selected(&mut self, g: &Game<'_>, menu: &mut Menu, page: u32, id: RowId) -> Result<()> {
        match id {
            RowId::OpenMap => {
                let rows = self.map_rows();
                let rows = self.take_rows(PAGE_MAP, rows);
                menu.push(Page::new(PAGE_MAP, "Map & Landmarks", rows));
            }
            RowId::OpenSpot => {
                let rows = self.spot_rows(g);
                let rows = self.take_rows(PAGE_SPOT, rows);
                menu.push(Page::new(PAGE_SPOT, SPOT_NAME, rows));
            }
            RowId::Browse => {
                let rows = self.browse_rows(g, "");
                menu.push(Page::new(PAGE_ALL_LANDMARKS, "All Leonida Places", rows).with_search());
            }
            RowId::Regions => menu.push(self.regions_page()),
            RowId::PinHere => {
                menu.close();
                return ask_pin(g, &self.state, "Name this Leonida pin", None);
            }
            RowId::ClearGps => {
                g.clear_waypoint()?;
                let _ = g.notify("Map waypoint cleared");
            }
            RowId::SpotSave => {
                let spot = save_spot_here(g)?;
                self.state.borrow_mut().refresh_blips(g);
                let _ = g.notify(&format!("Spot saved near {}", nearest_region(spot.pos).0.name()));
                self.refresh(g, menu, page);
            }
            RowId::SpotReturn => match saved_spot(g) {
                Some(spot) => {
                    menu.close();
                    return return_to_spot(g, spot);
                }
                None => no_spot_hint(g, &self.state.borrow().keys.save),
            },
            RowId::SpotGps => match saved_spot(g) {
                Some(spot) => {
                    set_gps_to(g, SPOT_NAME, spot.pos)?;
                    menu.close();
                }
                None => no_spot_hint(g, &self.state.borrow().keys.save),
            },
            RowId::SpotToPin => match saved_spot(g) {
                Some(spot) => {
                    menu.close();
                    return ask_pin(g, &self.state, "Name this pin", Some(spot.pos));
                }
                None => no_spot_hint(g, &self.state.borrow().keys.save),
            },
            RowId::SpotForget => {
                if forget_spot(g) {
                    self.state.borrow_mut().refresh_blips(g);
                    let _ = g.notify("Saved Spot cleared");
                }
                if page == PAGE_LANDMARK_DETAIL {
                    menu.close();
                } else {
                    self.refresh(g, menu, page);
                }
            }
            RowId::Gps | RowId::TravelSafe | RowId::TravelDirect | RowId::DeletePin => {
                let Some(entry) = self.active_entry.clone() else { return Ok(()) };
                match id {
                    RowId::Gps => set_gps_to(g, entry.name(), entry.pos())?,
                    RowId::TravelSafe => fast_travel_safe(g, entry.name(), entry.pos())?,
                    RowId::TravelDirect => match entry {
                        AtlasEntry::Spot(spot) => return_to_spot(g, spot)?,
                        _ => {
                            g.player()?.teleport(entry.pos())?;
                            let _ = g.subtitle(&format!("Arrived at {}", entry.name()), 3000);
                        }
                    },
                    _ => {
                        if let AtlasEntry::Custom { name, .. } = &entry {
                            g.store().remove(&format!("{PIN_PREFIX}{name}"));
                            self.state.borrow_mut().refresh_blips(g);
                            let _ = g.notify(&format!("Removed pin '{name}'"));
                        }
                    }
                }
                menu.close();
            }
            _ => {}
        }
        Ok(())
    }
}

impl MenuHandler for AtlasMenu {
    fn open(&mut self, g: &Game<'_>) -> Result<Page> {
        Ok(self.main_page(g))
    }

    fn event(&mut self, g: &Game<'_>, menu: &mut Menu, event: Event) -> Result<()> {
        match event {
            Event::Toggled { page, row, on } => {
                if let Some(id) = self.row_id(page, row) {
                    return self.toggled(g, menu, page, id, on);
                }
                if page == PAGE_REGION_DETAIL && row == 0 {
                    let mut s = self.state.borrow_mut();
                    s.enabled_regions[self.active_region.index()] = on;
                    s.refresh_blips(g);
                    s.persist_settings(g);
                }
            }
            Event::Selected { page, row } => {
                if let Some(id) = self.row_id(page, row) {
                    return self.selected(g, menu, page, id);
                }
                match page {
                    PAGE_ALL_LANDMARKS => {
                        if let Some(entry) = self.search_results.get(row).cloned() {
                            self.open_entry(g, menu, entry);
                        }
                    }
                    PAGE_REGIONS => {
                        if let Some(&region) = Region::ALL.get(row) {
                            self.active_region = region;
                            menu.push(self.region_detail_page(g, region));
                        }
                    }
                    PAGE_REGION_DETAIL if row > 0 => {
                        let idx = LANDMARKS
                            .iter()
                            .enumerate()
                            .filter(|(_, l)| l.region == self.active_region)
                            .nth(row - 1)
                            .map(|(i, _)| i);
                        if let Some(i) = idx {
                            self.open_entry(g, menu, AtlasEntry::Builtin(i));
                        }
                    }
                    _ => {}
                }
            }
            Event::Search { page: PAGE_ALL_LANDMARKS, text } => {
                let rows = self.browse_rows(g, &text);
                if let Some(p) = menu.page_mut() {
                    p.set_rows(rows);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(map_enabled: bool) -> Rc<RefCell<AtlasState>> {
        Rc::new(RefCell::new(AtlasState {
            map_enabled,
            spot_enabled: true,
            revealed: false,
            auto_reveal: false,
            show_region_rings: false,
            region_banners: true,
            enabled_regions: [true; 6],
            landmark_blips: Vec::new(),
            region_blips: Vec::new(),
            focused_name: None,
            keys: KeyLabels { menu: "F12".into(), reveal: KEY_REVEAL.into(), save: KEY_SAVE.into(), go: KEY_GO.into() },
        }))
    }

    #[test]
    fn map_page_collapses_when_the_part_is_off() {
        let menu = AtlasMenu::new(state(false));
        let ids: Vec<RowId> = menu.map_rows().into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids, vec![RowId::MapEnabled]);

        let menu = AtlasMenu::new(state(true));
        let ids: Vec<RowId> = menu.map_rows().into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids.len(), 9);
        assert_eq!(ids[0], RowId::MapEnabled);
        assert!(ids.contains(&RowId::Browse) && ids.contains(&RowId::PinHere));
    }

    #[test]
    fn key_labels_follow_the_config() {
        assert_eq!(key_label(None, KEY_SAVE), "Num 1");
        assert_eq!(key_label(Some("Numpad2"), KEY_GO), "Num 2");
        assert_eq!(key_label(Some("Ctrl+F10"), KEY_SAVE), "Ctrl+F10");
        assert_eq!(key_label(Some("F10"), KEY_SAVE), "F10", "a custom binding is shown");
        assert_eq!(key_label(Some("none"), KEY_SAVE), "no key");
        assert_eq!(key_label(Some("F4, M"), KEY_MENU), "F4");
        assert_eq!(key_label(Some(" "), KEY_MENU), "no key");
    }

    #[test]
    fn rows_map_back_to_what_they_do_per_page() {
        let mut menu = AtlasMenu::new(state(true));
        let rows = menu.map_rows();
        let shown = menu.take_rows(PAGE_MAP, rows);
        assert_eq!(shown.len(), 9);
        assert_eq!(menu.row_id(PAGE_MAP, 0), Some(RowId::MapEnabled));
        assert_eq!(menu.row_id(PAGE_MAP, 8), Some(RowId::ClearGps));
        assert_eq!(menu.row_id(PAGE_MAP, 9), None);
        assert_eq!(menu.row_id(PAGE_SPOT, 0), None);

        // Rebuilding a page replaces its ids instead of adding a second list.
        menu.state.borrow_mut().map_enabled = false;
        let rows = menu.map_rows();
        menu.take_rows(PAGE_MAP, rows);
        assert_eq!(menu.row_id(PAGE_MAP, 1), None);
        assert_eq!(menu.row_ids.len(), 1);
    }

    #[test]
    fn the_saved_spot_is_an_atlas_entry() {
        let spot = Spot { pos: Vec3::new(1.0, 2.0, 3.0), heading: 90.0 };
        let e = AtlasEntry::Spot(spot);
        assert_eq!(e.name(), SPOT_NAME);
        assert_eq!(e.pos(), spot.pos);
        assert!(matches_query(e.region_label(), "saved"));
    }

    #[test]
    fn place_titles_fit_the_title_box() {
        assert_eq!(fit_title("Leonida Atlas"), "Leonida Atlas");
        for name in ["Allied Crystal Sugar Refinery", "Vice City Intl Airport (VCIA)", "WWWWWWWWWWWWWWWWWWWWWWWWW"] {
            let t = fit_title(name);
            assert!(t.ends_with('\u{2026}') && title_px(&t) <= TITLE_PX, "{t}");
        }
    }
}
