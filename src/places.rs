//! The places of Leonida the Atlas knows: its six regions and the built-in landmarks, plus the
//! small text and distance helpers the menu uses.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use viper::{BlipType, Vec3};

/// The six canonical regions of the State of Leonida.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Region {
    ViceCity = 0,
    LeonidaKeys = 1,
    Grassrivers = 2,
    PortGellhorn = 3,
    Ambrosia = 4,
    MountKalaga = 5,
}

impl Region {
    pub const ALL: [Region; 6] = [
        Region::ViceCity,
        Region::LeonidaKeys,
        Region::Grassrivers,
        Region::PortGellhorn,
        Region::Ambrosia,
        Region::MountKalaga,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn slug(self) -> &'static str {
        match self {
            Region::ViceCity => "vice_city",
            Region::LeonidaKeys => "leonida_keys",
            Region::Grassrivers => "grassrivers",
            Region::PortGellhorn => "port_gellhorn",
            Region::Ambrosia => "ambrosia",
            Region::MountKalaga => "mount_kalaga",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Region::ViceCity => "Vice City",
            Region::LeonidaKeys => "Leonida Keys",
            Region::Grassrivers => "Grassrivers",
            Region::PortGellhorn => "Port Gellhorn",
            Region::Ambrosia => "Ambrosia",
            Region::MountKalaga => "Mount Kalaga",
        }
    }

    pub const fn tagline(self) -> &'static str {
        match self {
            Region::ViceCity => "Neon beachfronts, downtown skyline & VCIA",
            Region::LeonidaKeys => "Tropical archipelago, reefs & causeways",
            Region::Grassrivers => "Untamed wetlands, mangroves & airboat trails",
            Region::PortGellhorn => "Forgotten coast, pawn strips & penitentiary",
            Region::Ambrosia => "Industrial heartland & sugar refineries",
            Region::MountKalaga => "Northern wilderness, overlooks & river trails",
        }
    }

    /// Center point and approximate radius (metres) used for region outline blips & entry zones.
    pub const fn bounds(self) -> (Vec3, f32) {
        match self {
            Region::ViceCity => (Vec3::new(420.0, -1450.0, 15.0), 1350.0),
            Region::LeonidaKeys => (Vec3::new(-1750.0, -3550.0, 8.0), 1150.0),
            Region::Grassrivers => (Vec3::new(-2280.0, -520.0, 8.0), 1200.0),
            Region::PortGellhorn => (Vec3::new(-2720.0, 1880.0, 16.0), 1150.0),
            Region::Ambrosia => (Vec3::new(-320.0, 1880.0, 20.0), 1100.0),
            Region::MountKalaga => (Vec3::new(380.0, 3520.0, 120.0), 1250.0),
        }
    }

    /// Blip colour style layered over landmarks in this region.
    pub const fn blip_style(self) -> BlipType {
        match self {
            Region::ViceCity => BlipType::PINK,
            Region::LeonidaKeys => BlipType::BLUE,
            Region::Grassrivers => BlipType::GREEN,
            Region::PortGellhorn => BlipType::YELLOW,
            Region::Ambrosia => BlipType::RED,
            Region::MountKalaga => BlipType::FRIENDLY,
        }
    }

    pub fn from_slug(s: &str) -> Option<Self> {
        match s.trim() {
            "vice_city" | "vice-city" | "vicecity" => Some(Region::ViceCity),
            "leonida_keys" | "leonida-keys" | "keys" => Some(Region::LeonidaKeys),
            "grassrivers" => Some(Region::Grassrivers),
            "port_gellhorn" | "port-gellhorn" | "gellhorn" => Some(Region::PortGellhorn),
            "ambrosia" => Some(Region::Ambrosia),
            "mount_kalaga" | "mount-kalaga" | "kalaga" => Some(Region::MountKalaga),
            _ => None,
        }
    }
}


/// A built-in Leonida landmark.
#[derive(Clone, Copy, Debug)]
pub struct Landmark {
    pub name: &'static str,
    pub region: Region,
    pub pos: Vec3,
    pub summary: &'static str,
}

/// Built-in State of Leonida landmarks across all 6 regions.
pub const LANDMARKS: &[Landmark] = &[
    // Vice City
    Landmark {
        name: "Vice Beach & Ocean View",
        region: Region::ViceCity,
        pos: Vec3::new(1450.0, -1650.0, 12.0),
        summary: "Iconic neon hotel strip along the eastern shoreline",
    },
    Landmark {
        name: "Vice City Downtown",
        region: Region::ViceCity,
        pos: Vec3::new(350.0, -850.0, 18.0),
        summary: "Financial towers, elevated plazas and metro core",
    },
    Landmark {
        name: "Vice City Intl Airport (VCIA)",
        region: Region::ViceCity,
        pos: Vec3::new(-980.0, -2420.0, 14.0),
        summary: "Main runways, hangars and terminal loop",
    },
    Landmark {
        name: "Starfish Island",
        region: Region::ViceCity,
        pos: Vec3::new(820.0, -1120.0, 10.0),
        summary: "Gated bayfront estates linking Vice Beach to the mainland",
    },
    Landmark {
        name: "Vice Harbor & Little Cuba",
        region: Region::ViceCity,
        pos: Vec3::new(-180.0, -1720.0, 10.0),
        summary: "Container docks, marinas and bustling street markets",
    },
    // Leonida Keys
    Landmark {
        name: "Key Lento Strip",
        region: Region::LeonidaKeys,
        pos: Vec3::new(-1650.0, -3450.0, 8.0),
        summary: "Laid-back island bars, dive shops and palm-lined highway",
    },
    Landmark {
        name: "Gator Keys Marina",
        region: Region::LeonidaKeys,
        pos: Vec3::new(-2580.0, -4050.0, 6.0),
        summary: "Southernmost docks and shallow-water reefs",
    },
    Landmark {
        name: "Seven-Mile Causeway",
        region: Region::LeonidaKeys,
        pos: Vec3::new(-920.0, -3120.0, 14.0),
        summary: "Ocean-spanning bridge connecting the mainland to the Keys",
    },
    // Grassrivers
    Landmark {
        name: "Grassrivers Airboat Outpost",
        region: Region::Grassrivers,
        pos: Vec3::new(-2250.0, -680.0, 6.0),
        summary: "Marshland docks and swamp tour launch",
    },
    Landmark {
        name: "Cypress Bayou Watchtower",
        region: Region::Grassrivers,
        pos: Vec3::new(-2950.0, 320.0, 8.0),
        summary: "Remote ranger tower overlooking the western wetlands",
    },
    Landmark {
        name: "Tamiami Canal Crossing",
        region: Region::Grassrivers,
        pos: Vec3::new(-1680.0, -1150.0, 7.0),
        summary: "Swamp highway bridge bordering Vice City's western edge",
    },
    // Port Gellhorn
    Landmark {
        name: "Port Gellhorn Strip",
        region: Region::PortGellhorn,
        pos: Vec3::new(-3150.0, 1480.0, 14.0),
        summary: "Coastline highway of motels, diners and pawn shops",
    },
    Landmark {
        name: "Gellhorn Pawn & Motel Row",
        region: Region::PortGellhorn,
        pos: Vec3::new(-2780.0, 1820.0, 16.0),
        summary: "Back-alley strip malls and late-night hangouts",
    },
    Landmark {
        name: "Leonida State Penitentiary",
        region: Region::PortGellhorn,
        pos: Vec3::new(-2150.0, 2450.0, 22.0),
        summary: "Maximum-security correctional facility north of Gellhorn",
    },
    // Ambrosia
    Landmark {
        name: "Allied Crystal Sugar Refinery",
        region: Region::Ambrosia,
        pos: Vec3::new(-450.0, 1980.0, 24.0),
        summary: "Massive industrial plant anchoring Ambrosia's skyline",
    },
    Landmark {
        name: "Ambrosia Freight Yard",
        region: Region::Ambrosia,
        pos: Vec3::new(180.0, 2250.0, 20.0),
        summary: "Rail sidings, warehouses and biker club territory",
    },
    Landmark {
        name: "Lake Leonida Causeway",
        region: Region::Ambrosia,
        pos: Vec3::new(-780.0, 1340.0, 15.0),
        summary: "Inland shoreline road skirting the central basin",
    },
    // Mount Kalaga
    Landmark {
        name: "Mount Kalaga Overlook",
        region: Region::MountKalaga,
        pos: Vec3::new(420.0, 3850.0, 185.0),
        summary: "High-altitude vista across northern Leonida",
    },
    Landmark {
        name: "Kalaga River Trailhead",
        region: Region::MountKalaga,
        pos: Vec3::new(-320.0, 3420.0, 65.0),
        summary: "Whitewater canyon, kayaks and backcountry dirt tracks",
    },
    Landmark {
        name: "Pinecrest Ranger Station",
        region: Region::MountKalaga,
        pos: Vec3::new(1120.0, 3280.0, 48.0),
        summary: "National park outpost and northern hunting lodges",
    },
];
/// Parses `[mod] enabled_regions` (comma-separated slugs, or `"all"` / `"none"`).
pub fn parse_enabled_regions(raw: Option<&str>) -> [bool; 6] {
    let Some(text) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return [true; 6];
    };
    if text.eq_ignore_ascii_case("all") {
        return [true; 6];
    }
    if text.eq_ignore_ascii_case("none") {
        return [false; 6];
    }
    let mut flags = [false; 6];
    let mut matched = false;
    for part in text.split(',') {
        if let Some(r) = Region::from_slug(part) {
            flags[r.index()] = true;
            matched = true;
        }
    }
    if matched { flags } else { [true; 6] }
}

/// Serializes enabled region flags back into a TOML-friendly string.
pub fn format_enabled_regions(flags: &[bool; 6]) -> String {
    if flags.iter().all(|&b| b) {
        return "all".to_string();
    }
    if flags.iter().all(|&b| !b) {
        return "none".to_string();
    }
    let parts: Vec<&'static str> = Region::ALL
        .iter()
        .filter(|r| flags[r.index()])
        .map(|r| r.slug())
        .collect();
    parts.join(",")
}

/// Case-insensitive substring match without pulling in std.
pub fn matches_query(haystack: &str, query: &str) -> bool {
    let q = query.trim();
    if q.is_empty() {
        return true;
    }
    haystack.to_ascii_lowercase().contains(&q.to_ascii_lowercase())
}

/// Formats a distance in metres cleanly (`420 m` or `2.4 km`).
pub fn format_distance(metres: f32) -> String {
    if !metres.is_finite() || metres < 0.0 {
        return String::new();
    }
    if metres >= 1000.0 {
        format!("{:.1} km", metres / 1000.0)
    } else {
        format!("{:.0} m", metres)
    }
}

/// Returns the nearest Leonida region to `pos` (horizontal distance in metres).
pub fn nearest_region(pos: Vec3) -> (Region, f32) {
    let flat_pos = Vec3::new(pos.x, pos.y, 0.0);
    let mut best = (Region::ViceCity, f32::MAX);
    for r in Region::ALL {
        let (center, _) = r.bounds();
        let d = flat_pos.distance(Vec3::new(center.x, center.y, 0.0));
        if d < best.1 {
            best = (r, d);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_regions_have_landmarks_and_valid_bounds() {
        for r in Region::ALL {
            let count = LANDMARKS.iter().filter(|l| l.region == r).count();
            assert!(count >= 3, "region {:?} should have at least 3 landmarks", r);
            let (center, radius) = r.bounds();
            assert!(center.x.is_finite() && center.y.is_finite() && center.z.is_finite());
            assert!(radius > 0.0);
            assert_eq!(Region::from_slug(r.slug()), Some(r));
        }
    }

    #[test]
    fn enabled_regions_parse_and_round_trip() {
        assert_eq!(parse_enabled_regions(None), [true; 6]);
        assert_eq!(parse_enabled_regions(Some("all")), [true; 6]);
        assert_eq!(parse_enabled_regions(Some("none")), [false; 6]);
        assert_eq!(format_enabled_regions(&[true; 6]), "all");
        assert_eq!(format_enabled_regions(&[false; 6]), "none");

        let subset = parse_enabled_regions(Some("vice_city, mount_kalaga"));
        assert!(subset[Region::ViceCity.index()]);
        assert!(subset[Region::MountKalaga.index()]);
        assert!(!subset[Region::Grassrivers.index()]);
        assert_eq!(format_enabled_regions(&subset), "vice_city,mount_kalaga");
    }

    #[test]
    fn query_matching_is_case_insensitive() {
        assert!(matches_query("Vice City Intl Airport (VCIA)", "vcia"));
        assert!(matches_query("Mount Kalaga Overlook", "KALAGA"));
        assert!(matches_query("Grassrivers", ""));
        assert!(!matches_query("Ambrosia", "gellhorn"));
    }

    #[test]
    fn distance_formatting_and_nearest_region() {
        assert_eq!(format_distance(420.4), "420 m");
        assert_eq!(format_distance(2450.0), "2.5 km");
        assert_eq!(format_distance(f32::NAN), "");

        let (region, dist) = nearest_region(Vec3::new(1450.0, -1650.0, 12.0));
        assert_eq!(region, Region::ViceCity);
        assert!(dist < 1500.0);

        let (north, _) = nearest_region(Vec3::new(420.0, 3850.0, 185.0));
        assert_eq!(north, Region::MountKalaga);
    }
}
