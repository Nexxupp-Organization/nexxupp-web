//! Calendar accent palette — soft editorial tints for event chips.
//! Base surfaces stay canvas/ink; these are the only chromatic accents on events.

#[derive(Debug, Clone, Copy)]
pub struct NotionColor {
    pub name: &'static str,
    pub text: &'static str,
    pub background: &'static str,
    pub icon: &'static str,
}

/// Light accents — warm stone ink + pastel fills (aligned with gradient-orb family).
pub const NOTION_LIGHT: [NotionColor; 10] = [
    NotionColor {
        name: "default",
        text: "#292524",
        background: "#FFFFFF",
        icon: "#777169",
    },
    NotionColor {
        name: "gray",
        text: "#4e4e4e",
        background: "#f0efed",
        icon: "#a8a29e",
    },
    NotionColor {
        name: "brown",
        text: "#78716c",
        background: "#f5f0eb",
        icon: "#a8a29e",
    },
    NotionColor {
        name: "orange",
        text: "#9a6b4a",
        background: "#faf0e8",
        icon: "#f4c5a8",
    },
    NotionColor {
        name: "yellow",
        text: "#8a7348",
        background: "#faf6e8",
        icon: "#e8d5a8",
    },
    NotionColor {
        name: "green",
        text: "#4a7a68",
        background: "#eef8f4",
        icon: "#a7e5d3",
    },
    NotionColor {
        name: "blue",
        text: "#4a6d8a",
        background: "#eef4f9",
        icon: "#a8c8e8",
    },
    NotionColor {
        name: "purple",
        text: "#6b5a8a",
        background: "#f4f0f8",
        icon: "#c8b8e0",
    },
    NotionColor {
        name: "pink",
        text: "#8a5a6e",
        background: "#f9f0f3",
        icon: "#e8b8c4",
    },
    NotionColor {
        name: "red",
        text: "#9a5550",
        background: "#faf0ef",
        icon: "#e8a8a4",
    },
];

pub const NOTION_DARK: [NotionColor; 10] = [
    NotionColor {
        name: "default",
        text: "#f5f5f4",
        background: "#1c1917",
        icon: "#a8a29e",
    },
    NotionColor {
        name: "gray",
        text: "#d6d3d1",
        background: "#292524",
        icon: "#a8a29e",
    },
    NotionColor {
        name: "brown",
        text: "#d6d3d1",
        background: "#292524",
        icon: "#a8a29e",
    },
    NotionColor {
        name: "orange",
        text: "#f4c5a8",
        background: "#2a211c",
        icon: "#f4c5a8",
    },
    NotionColor {
        name: "yellow",
        text: "#e8d5a8",
        background: "#2a261c",
        icon: "#e8d5a8",
    },
    NotionColor {
        name: "green",
        text: "#a7e5d3",
        background: "#1c2924",
        icon: "#a7e5d3",
    },
    NotionColor {
        name: "blue",
        text: "#a8c8e8",
        background: "#1c242c",
        icon: "#a8c8e8",
    },
    NotionColor {
        name: "purple",
        text: "#c8b8e0",
        background: "#241c2a",
        icon: "#c8b8e0",
    },
    NotionColor {
        name: "pink",
        text: "#e8b8c4",
        background: "#2a1c22",
        icon: "#e8b8c4",
    },
    NotionColor {
        name: "red",
        text: "#e8a8a4",
        background: "#2a1c1c",
        icon: "#e8a8a4",
    },
];

/// Default calendar accent — muted soft stone (no saturated brand color).
pub const DEFAULT_CALENDAR_HEX: &str = "#a8a29e";

/// Map a stored calendar hex to the closest accent palette entry.
pub fn resolve(hex: &str) -> &'static NotionColor {
    let h = normalize_hex(hex);
    NOTION_LIGHT
        .iter()
        .skip(1)
        .min_by_key(|c| color_distance(&h, c.icon))
        .unwrap_or(&NOTION_LIGHT[1])
}

pub fn resolve_dark(hex: &str) -> &'static NotionColor {
    let light = resolve(hex);
    NOTION_DARK
        .iter()
        .find(|c| c.name == light.name)
        .unwrap_or(&NOTION_DARK[1])
}

pub fn event_style(hex: &str) -> String {
    let c = resolve(hex);
    let d = resolve_dark(hex);
    format!(
        "--event-accent:{};--event-fill:{};--event-text:{};\
         --event-accent-dark:{};--event-fill-dark:{};--event-text-dark:{};\
         --event-glow:{};--event-shine:{}",
        c.icon,
        c.background,
        c.text,
        d.icon,
        d.background,
        d.text,
        accent_glow(c.icon),
        accent_shine(c.background),
    )
}

pub fn dot_style(hex: &str) -> String {
    format!("background:{}", resolve(hex).icon)
}

fn accent_glow(hex: &str) -> String {
    format!("color-mix(in srgb, {hex} 22%, transparent)")
}

fn accent_shine(hex: &str) -> String {
    format!("color-mix(in srgb, white 55%, {hex})")
}

fn normalize_hex(hex: &str) -> String {
    let h = hex.trim().trim_start_matches('#');
    if h.len() == 3 {
        h.chars().flat_map(|c| [c, c]).collect()
    } else {
        h.to_ascii_lowercase()
    }
}

fn color_distance(a: &str, b: &str) -> u32 {
    let parse = |s: &str| {
        if s.len() != 6 {
            return (128u32, 128, 128);
        }
        let r = u32::from_str_radix(&s[0..2], 16).unwrap_or(128);
        let g = u32::from_str_radix(&s[2..4], 16).unwrap_or(128);
        let b = u32::from_str_radix(&s[4..6], 16).unwrap_or(128);
        (r, g, b)
    };
    let (r1, g1, b1) = parse(a);
    let (r2, g2, b2) = parse(&normalize_hex(b));
    r1.abs_diff(r2) + g1.abs_diff(g2) + b1.abs_diff(b2)
}
