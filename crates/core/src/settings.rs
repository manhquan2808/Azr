use crate::i18n::Lang;
use crate::visibility::policy::Mode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behavior {
    Fixed,
    Overlay,
    Smart,
}

impl Behavior {
    pub fn parse(s: &str) -> Option<Behavior> {
        match s.trim().to_ascii_lowercase().as_str() {
            "fixed" | "tetap" | "permanent" => Some(Behavior::Fixed),
            "overlay" | "menimpa" => Some(Behavior::Overlay),
            "smart" | "autohide" | "auto-hide" | "auto" | "peek" | "hidden" => {
                Some(Behavior::Smart)
            }
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Behavior::Fixed => "fixed",
            Behavior::Overlay => "overlay",
            Behavior::Smart => "smart",
        }
    }

    pub fn mode(self) -> Mode {
        match self {
            Behavior::Fixed | Behavior::Overlay => Mode::Always,
            Behavior::Smart => Mode::AutoHide,
        }
    }

    pub fn reserves(self) -> bool {
        self == Behavior::Fixed
    }

    pub const ALL: [Behavior; 3] = [Behavior::Fixed, Behavior::Overlay, Behavior::Smart];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Auto,
    Light,
    Dark,
}

impl Theme {
    pub fn parse(s: &str) -> Option<Theme> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" | "system" => Some(Theme::Auto),
            "light" | "terang" => Some(Theme::Light),
            "dark" | "gelap" => Some(Theme::Dark),
            _ => None,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Theme::Auto => "auto",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
    pub const ALL: [Theme; 3] = [Theme::Auto, Theme::Light, Theme::Dark];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlurStyle {
    Frosted,
    Clear,
    Vivid,
}

impl BlurStyle {
    pub fn parse(s: &str) -> Option<BlurStyle> {
        match s.trim().to_ascii_lowercase().as_str() {
            "frosted" | "buram" => Some(BlurStyle::Frosted),
            "clear" | "bening" => Some(BlurStyle::Clear),
            "vivid" | "hidup" => Some(BlurStyle::Vivid),
            _ => None,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            BlurStyle::Frosted => "frosted",
            BlurStyle::Clear => "clear",
            BlurStyle::Vivid => "vivid",
        }
    }
    pub const ALL: [BlurStyle; 3] = [BlurStyle::Frosted, BlurStyle::Clear, BlurStyle::Vivid];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Blur,
    Glass,
    Black,
}

impl Material {
    pub fn parse(s: &str) -> Option<Material> {
        match s.trim().to_ascii_lowercase().as_str() {
            "blur" | "buram" | "frosted" => Some(Material::Blur),
            "glass" | "liquid" | "liquidglass" => Some(Material::Glass),
            "black" | "hitam" => Some(Material::Black),
            "clear" | "transparan" | "transparent" => Some(Material::Glass),
            _ => None,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Material::Blur => "blur",
            Material::Glass => "glass",
            Material::Black => "black",
        }
    }
    pub const ALL: [Material; 3] = [Material::Blur, Material::Glass, Material::Black];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarStyle {
    Light,
    Dark,
}

impl BarStyle {
    pub fn parse(s: &str) -> Option<BarStyle> {
        match s.trim().to_ascii_lowercase().as_str() {
            "light" | "terang" => Some(BarStyle::Light),
            "dark" | "gelap" => Some(BarStyle::Dark),
            _ => None,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            BarStyle::Light => "light",
            BarStyle::Dark => "dark",
        }
    }
}

pub const ACCENT_MULTI: u8 = 255;

pub const ACCENTS: [[u8; 3]; 8] = [
    [10, 132, 255],
    [175, 82, 222],
    [255, 55, 95],
    [255, 69, 58],
    [255, 149, 10],
    [255, 204, 0],
    [48, 209, 88],
    [142, 142, 147],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconStyle {
    Default,
    Dark,
    Clear,
    Tinted,
}

impl IconStyle {
    pub fn parse(s: &str) -> Option<IconStyle> {
        match s.trim().to_ascii_lowercase().as_str() {
            "default" | "bawaan" => Some(IconStyle::Default),
            "dark" | "gelap" => Some(IconStyle::Dark),
            "clear" | "bening" => Some(IconStyle::Clear),
            "tinted" | "berwarna" => Some(IconStyle::Tinted),
            _ => None,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            IconStyle::Default => "default",
            IconStyle::Dark => "dark",
            IconStyle::Clear => "clear",
            IconStyle::Tinted => "tinted",
        }
    }
}

pub fn round_factor(round: u8) -> f32 {
    0.2 + 1.6 * (round.min(100) as f32 / 100.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HotAction {
    None,
    Mission,
    Launchpad,
    Desktop,
    Stage,
    Notifications,
    Lock,
}

impl HotAction {
    pub const ALL: [HotAction; 7] = [
        HotAction::None,
        HotAction::Mission,
        HotAction::Launchpad,
        HotAction::Desktop,
        HotAction::Stage,
        HotAction::Notifications,
        HotAction::Lock,
    ];

    pub fn parse(s: &str) -> Option<HotAction> {
        Self::ALL
            .into_iter()
            .find(|a| a.key() == s.trim().to_ascii_lowercase())
    }
    pub fn key(self) -> &'static str {
        match self {
            HotAction::None => "none",
            HotAction::Mission => "mission",
            HotAction::Launchpad => "launchpad",
            HotAction::Desktop => "desktop",
            HotAction::Stage => "stage",
            HotAction::Notifications => "notifications",
            HotAction::Lock => "lock",
        }
    }
    pub fn next(self) -> HotAction {
        let i = Self::ALL.iter().position(|a| *a == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ShortText {
    len: u8,
    buf: [u8; 96],
}

impl ShortText {
    pub const EMPTY: ShortText = ShortText {
        len: 0,
        buf: [0; 96],
    };

    pub fn new(s: &str) -> ShortText {
        let clean: String = s.chars().filter(|c| !c.is_control()).collect();
        let clean = clean.trim();
        let mut end = clean.len().min(96);
        while !clean.is_char_boundary(end) {
            end -= 1;
        }
        let mut buf = [0u8; 96];
        buf[..end].copy_from_slice(&clean.as_bytes()[..end]);
        ShortText {
            len: end as u8,
            buf,
        }
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.buf[..self.len as usize]).unwrap_or("")
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl Default for ShortText {
    fn default() -> Self {
        ShortText::EMPTY
    }
}

impl std::fmt::Debug for ShortText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub takeover: bool,
    pub quick_power_actions: bool,
    pub dock: Behavior,
    pub notch: Behavior,
    pub blur: u8,
    pub style: BlurStyle,
    pub transparency: u8,
    pub theme: Theme,
    pub lang: Lang,
    pub dock_material: Material,
    pub dock_surface: u8,
    pub dock_opacity: u8,
    pub dock_blur: u8,
    pub icon_round: u8,
    pub icon_background: u8,
    pub dock_round: u8,
    pub notch_material: Material,
    pub notch_round: u8,
    pub autostart: bool,
    pub dock_hide_delay: u8,
    pub dock_size: u8,
    pub dock_gap: u8,
    pub dock_zoom: u8,
    pub dock_margin: u8,
    pub anim: bool,
    pub refraction: bool,
    pub dock_enabled: bool,
    pub notch_enabled: bool,
    pub notch_hover_open: bool,
    pub win_shadow: bool,
    pub menubar: bool,
    pub clock_24h: bool,
    pub menubar_glass: bool,
    pub menubar_material: bool,
    pub menubar_style: BarStyle,
    pub menubar_desktop: bool,
    pub menubar_tray: bool,
    pub menubar_autohide: bool,
    pub notch_autohide: bool,
    pub hot: [HotAction; 4],
    pub stage: bool,
    pub switcher: bool,
    pub stage_right: bool,
    pub stage_size: u8,
    pub stage_gap: u8,
    pub stage_count: u8,
    pub stage_speed: u8,
    pub stage_desktop_click: bool,
    pub stage_media: bool,
    pub stage_icons: u8,
    pub stage_titles: bool,
    pub hide_desktop_icons: bool,
    pub dock_plates: bool,
    pub above_fullscreen: bool,
    pub clipboard_history: bool,
    pub icon_style: IconStyle,
    pub icon_tint: u8,
    pub accent: u8,
    pub icon_variant: u8,
    pub min_effect: u8,
    pub notch_idle: u8,
    pub greet_name: ShortText,
    pub greet_text: ShortText,
    pub lyrics_compact: bool,
    pub lyrics_online: bool,
    pub notch_downloads: bool,
    pub notch_send: bool,
    pub mac_shortcuts: bool,
    pub downloads_stack: bool,
    pub recent_apps: bool,
    pub icon_pack: bool,
    pub ui_scale: u8,
    pub notch_island: bool,
    pub widget_style: u8,
    pub battery_pct: u8,
    pub menu_logo: u8,
    pub main_display: u8,
    pub overview_alt_tab: bool,
    pub launchpad_key: u8,
    pub shortcuts: [Option<crate::shortcuts::Chord>; 3],
    pub launchpad_icon: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            takeover: false,
            quick_power_actions: false,
            dock: Behavior::Smart,
            notch: Behavior::Fixed,
            blur: 100,
            style: BlurStyle::Clear,
            transparency: 50,
            theme: Theme::Auto,
            lang: Lang::En,
            dock_material: Material::Glass,
            dock_surface: 0,
            dock_opacity: 32,
            dock_blur: 45,
            icon_round: 75,
            icon_background: 0,
            dock_round: 62,
            notch_material: Material::Black,
            notch_round: 60,
            autostart: false,
            dock_hide_delay: 3,
            dock_size: 48,
            dock_gap: 8,
            dock_zoom: 184,
            dock_margin: 8,
            anim: true,
            refraction: true,
            dock_enabled: true,
            notch_enabled: true,
            notch_hover_open: true,
            win_shadow: true,
            menubar: true,
            clock_24h: false,
            menubar_glass: false,
            menubar_material: true,
            menubar_style: BarStyle::Dark,
            menubar_desktop: false,
            menubar_tray: false,
            menubar_autohide: false,
            notch_autohide: false,
            hot: [HotAction::None; 4],
            stage: false,
            switcher: true,
            stage_right: false,
            stage_size: 152,
            stage_gap: 20,
            stage_count: 6,
            stage_speed: 100,
            stage_desktop_click: true,
            stage_media: false,
            stage_icons: 2,
            stage_titles: true,
            hide_desktop_icons: true,
            dock_plates: true,
            above_fullscreen: false,
            clipboard_history: false,
            icon_style: IconStyle::Default,
            icon_tint: 0,
            accent: 0,
            icon_variant: 1,
            min_effect: 2,
            notch_idle: 0,
            greet_name: ShortText::EMPTY,
            greet_text: ShortText::EMPTY,
            lyrics_compact: true,
            lyrics_online: false,
            notch_downloads: true,
            notch_send: false,
            mac_shortcuts: true,
            downloads_stack: true,
            recent_apps: true,
            icon_pack: true,
            ui_scale: 100,
            notch_island: false,
            widget_style: 0,
            battery_pct: 2,
            menu_logo: 1,
            main_display: 0,
            overview_alt_tab: false,
            launchpad_key: 0,
            shortcuts: [None; 3],
            launchpad_icon: 0,
        }
    }
}

impl Settings {
    pub fn first_launch() -> Self {
        Self {
            notch: Behavior::Overlay,
            theme: Theme::Dark,
            lang: Lang::En,
            dock_opacity: 19,
            dock_blur: 15,
            icon_background: 1,
            dock_round: 41,
            notch_material: Material::Glass,
            notch_round: 59,
            dock_size: 38,
            dock_gap: 6,
            dock_zoom: 124,
            dock_margin: 5,
            clock_24h: true,
            menubar_material: false,
            switcher: false,
            stage_right: true,
            stage_size: 111,
            stage_gap: 11,
            stage_media: true,
            widget_style: 1,
            overview_alt_tab: true,
            launchpad_icon: 1,
            ..Self::default()
        }
    }

    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        let mut legacy_glass = false;
        for line in text.trim_start_matches('\u{feff}').lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "shortcut_search" => s.shortcuts[0] = crate::shortcuts::Chord::parse(v),
                "shortcut_launchpad" => s.shortcuts[1] = crate::shortcuts::Chord::parse(v),
                "shortcut_overview" => s.shortcuts[2] = crate::shortcuts::Chord::parse(v),
                "launchpad_key" => {
                    s.launchpad_key = v.parse::<u8>().ok().filter(|n| *n <= 2).unwrap_or(0);
                }
                "quick_power_actions" => {
                    s.quick_power_actions = parse_bool(v).unwrap_or(s.quick_power_actions);
                }
                "launchpad_icon" => {
                    s.launchpad_icon = v.parse::<u8>().ok().filter(|n| *n <= 3).unwrap_or(0);
                }
                "overview_alt_tab" => {
                    s.overview_alt_tab = parse_bool(v).unwrap_or(s.overview_alt_tab);
                }
                "main_display" => {
                    s.main_display = v.parse().unwrap_or(s.main_display);
                }
                "menu_logo" => {
                    s.menu_logo = v
                        .parse::<i32>()
                        .map(|v| v.clamp(0, 2) as u8)
                        .unwrap_or(s.menu_logo)
                }
                "dock_surface" => {
                    s.dock_surface = v
                        .parse::<i32>()
                        .map(|v| v.clamp(0, 3) as u8)
                        .unwrap_or(s.dock_surface)
                }
                "dock_opacity" => {
                    s.dock_opacity = v
                        .parse::<i32>()
                        .map(|v| v.clamp(0, 100) as u8)
                        .unwrap_or(s.dock_opacity)
                }
                "dock_blur" => {
                    s.dock_blur = v
                        .parse::<i32>()
                        .map(|v| v.clamp(0, 100) as u8)
                        .unwrap_or(s.dock_blur)
                }
                "icon_round" => {
                    s.icon_round = v
                        .parse::<i32>()
                        .map(|v| v.clamp(0, 100) as u8)
                        .unwrap_or(s.icon_round)
                }
                "icon_background" => {
                    s.icon_background = v
                        .parse::<i32>()
                        .map(|v| v.clamp(0, 2) as u8)
                        .unwrap_or(s.icon_background)
                }
                "takeover" => {
                    if let Some(b) = parse_bool(v) {
                        s.takeover = b;
                    }
                }
                "dock" => s.dock = Behavior::parse(v).unwrap_or(s.dock),
                "notch" => s.notch = Behavior::parse(v).unwrap_or(s.notch),
                "blur" => {
                    s.blur = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 100) as u8)
                        .unwrap_or(s.blur)
                }
                "style" => {}
                "transparency" => {
                    s.transparency = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 100) as u8)
                        .unwrap_or(s.transparency)
                }
                "theme" => s.theme = Theme::parse(v).unwrap_or(s.theme),
                "lang" => s.lang = Lang::parse(v).unwrap_or(s.lang),
                "dock_material" => s.dock_material = Material::parse(v).unwrap_or(s.dock_material),
                "notch_material" => {
                    s.notch_material = Material::parse(v).unwrap_or(s.notch_material)
                }
                "dock_round" => {
                    s.dock_round = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 100) as u8)
                        .unwrap_or(s.dock_round)
                }
                "notch_round" => {
                    s.notch_round = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 100) as u8)
                        .unwrap_or(s.notch_round)
                }
                "dock_hide_delay" => {
                    if let Ok(delay @ (1 | 3 | 5 | 10)) = v.parse() {
                        s.dock_hide_delay = delay;
                    }
                }
                "dock_size" => {
                    s.dock_size = v
                        .parse::<i32>()
                        .map(|n| n.clamp(32, 72) as u8)
                        .unwrap_or(s.dock_size)
                }
                "dock_gap" => {
                    s.dock_gap = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 24) as u8)
                        .unwrap_or(s.dock_gap)
                }
                "dock_zoom" => {
                    s.dock_zoom = v
                        .parse::<i32>()
                        .map(|n| n.clamp(100, 250) as u8)
                        .unwrap_or(s.dock_zoom)
                }
                "dock_margin" => {
                    s.dock_margin = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 60) as u8)
                        .unwrap_or(s.dock_margin)
                }
                "dock_enabled" => {
                    if let Some(b) = parse_bool(v) {
                        s.dock_enabled = b;
                    }
                }
                "menubar" => {
                    if let Some(b) = parse_bool(v) {
                        s.menubar = b;
                    }
                }
                "hot_tl" => s.hot[0] = HotAction::parse(v).unwrap_or(s.hot[0]),
                "hot_tr" => s.hot[1] = HotAction::parse(v).unwrap_or(s.hot[1]),
                "hot_bl" => s.hot[2] = HotAction::parse(v).unwrap_or(s.hot[2]),
                "hot_br" => s.hot[3] = HotAction::parse(v).unwrap_or(s.hot[3]),
                "switcher" => {
                    if let Some(b) = parse_bool(v) {
                        s.switcher = b;
                    }
                }
                "stage" => {
                    if let Some(b) = parse_bool(v) {
                        s.stage = b;
                    }
                }
                "stage_right" => {
                    if let Some(b) = parse_bool(v) {
                        s.stage_right = b;
                    }
                }
                "stage_desktop_click" => {
                    if let Some(b) = parse_bool(v) {
                        s.stage_desktop_click = b;
                    }
                }
                "icon_style" => s.icon_style = IconStyle::parse(v).unwrap_or(s.icon_style),
                "downloads_stack" => {
                    if let Some(b) = parse_bool(v) {
                        s.downloads_stack = b;
                    }
                }
                "icon_pack" => {
                    if let Some(b) = parse_bool(v) {
                        s.icon_pack = b;
                    }
                }
                "recent_apps" => {
                    if let Some(b) = parse_bool(v) {
                        s.recent_apps = b;
                    }
                }
                "mac_shortcuts" => {
                    if let Some(b) = parse_bool(v) {
                        s.mac_shortcuts = b;
                    }
                }
                "accent" => {
                    s.accent = v
                        .parse::<i32>()
                        .map(|n| {
                            if n == ACCENT_MULTI as i32 {
                                ACCENT_MULTI
                            } else {
                                n.clamp(0, 7) as u8
                            }
                        })
                        .unwrap_or(s.accent)
                }
                "min_effect" => {
                    s.min_effect = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 2) as u8)
                        .unwrap_or(s.min_effect)
                }
                "notch_idle" => {
                    s.notch_idle = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 2) as u8)
                        .unwrap_or(s.notch_idle)
                }
                "greet_name" => s.greet_name = ShortText::new(v),
                "greet_text" => s.greet_text = ShortText::new(v),
                "lyrics_compact" => {
                    if let Some(b) = parse_bool(v) {
                        s.lyrics_compact = b;
                    }
                }
                "lyrics_online" => {
                    if let Some(b) = parse_bool(v) {
                        s.lyrics_online = b;
                    }
                }
                "notch_downloads" => {
                    if let Some(b) = parse_bool(v) {
                        s.notch_downloads = b;
                    }
                }
                "notch_send" => {
                    if let Some(b) = parse_bool(v) {
                        s.notch_send = b;
                    }
                }
                "icon_variant" => {
                    s.icon_variant = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 2) as u8)
                        .unwrap_or(s.icon_variant)
                }
                "icon_tint" => {
                    s.icon_tint = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 4) as u8)
                        .unwrap_or(s.icon_tint)
                }
                "clipboard_history" => {
                    if let Some(b) = parse_bool(v) {
                        s.clipboard_history = b;
                    }
                }
                "above_fullscreen" => {
                    if let Some(b) = parse_bool(v) {
                        s.above_fullscreen = b;
                    }
                }
                "dock_plates" => {
                    if let Some(b) = parse_bool(v) {
                        s.dock_plates = b;
                    }
                }
                "hide_desktop_icons" => {
                    if let Some(b) = parse_bool(v) {
                        s.hide_desktop_icons = b;
                    }
                }
                "stage_media" => {
                    if let Some(b) = parse_bool(v) {
                        s.stage_media = b;
                    }
                }
                "stage_titles" => {
                    if let Some(b) = parse_bool(v) {
                        s.stage_titles = b;
                    }
                }
                "stage_size" => {
                    s.stage_size = v
                        .parse::<i32>()
                        .map(|n| n.clamp(70, 260) as u8)
                        .unwrap_or(s.stage_size)
                }
                "stage_gap" => {
                    s.stage_gap = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 60) as u8)
                        .unwrap_or(s.stage_gap)
                }
                "stage_count" => {
                    s.stage_count = v
                        .parse::<i32>()
                        .map(|n| n.clamp(2, 10) as u8)
                        .unwrap_or(s.stage_count)
                }
                "stage_speed" => {
                    s.stage_speed = v
                        .parse::<i32>()
                        .map(|n| n.clamp(50, 200) as u8)
                        .unwrap_or(s.stage_speed)
                }
                "stage_icons" => {
                    s.stage_icons = v
                        .parse::<i32>()
                        .map(|n| n.clamp(0, 2) as u8)
                        .unwrap_or(s.stage_icons)
                }
                "menubar_style" => {
                    if matches!(v.to_ascii_lowercase().as_str(), "glass" | "kaca") {
                        legacy_glass = true;
                    } else {
                        s.menubar_style = BarStyle::parse(v).unwrap_or(s.menubar_style);
                    }
                }
                "menubar_desktop" => {
                    if let Some(b) = parse_bool(v) {
                        s.menubar_desktop = b;
                    }
                }
                "menubar_tray" => {
                    if let Some(b) = parse_bool(v) {
                        s.menubar_tray = b;
                    }
                }
                "menubar_autohide" => {
                    if let Some(b) = parse_bool(v) {
                        s.menubar_autohide = b;
                    }
                }
                "notch_autohide" => {
                    if let Some(b) = parse_bool(v) {
                        s.notch_autohide = b;
                    }
                }
                "menubar_material" => {
                    if let Some(b) = parse_bool(v) {
                        s.menubar_material = b;
                    }
                }
                "menubar_glass" => {
                    if let Some(b) = parse_bool(v) {
                        s.menubar_glass = b;
                    }
                }
                "clock_24h" => {
                    if let Some(b) = parse_bool(v) {
                        s.clock_24h = b;
                    }
                }
                "win_shadow" => {
                    if let Some(b) = parse_bool(v) {
                        s.win_shadow = b;
                    }
                }
                "notch_hover_open" => {
                    if let Some(b) = parse_bool(v) {
                        s.notch_hover_open = b;
                    }
                }
                "notch_enabled" => {
                    if let Some(b) = parse_bool(v) {
                        s.notch_enabled = b;
                    }
                }
                "refraction" => {
                    if let Some(b) = parse_bool(v) {
                        s.refraction = b;
                    }
                }
                "anim" => {
                    if let Some(b) = parse_bool(v) {
                        s.anim = b;
                    }
                }
                "ui_scale" => {
                    s.ui_scale = v
                        .trim_end_matches('%')
                        .parse::<i32>()
                        .map(|n| n.clamp(75, 200) as u8)
                        .unwrap_or(s.ui_scale)
                }
                "notch_island" => {
                    if let Some(b) = parse_bool(v) {
                        s.notch_island = b;
                    }
                }
                "widget_style" => {
                    s.widget_style = v.parse::<u8>().map(|n| n.min(1)).unwrap_or(s.widget_style)
                }
                "battery_pct" => {
                    s.battery_pct = v.parse::<u8>().map(|n| n.min(2)).unwrap_or(s.battery_pct)
                }
                "autostart" => {
                    if let Some(b) = parse_bool(v) {
                        s.autostart = b;
                    }
                }
                _ => {}
            }
        }
        if legacy_glass {
            s.menubar_glass = false;
        }
        s
    }

    pub fn serialize(&self) -> String {
        let mut text=format!(
            "# Azr settings\ntakeover={}\ndock={}\nnotch={}\nblur={}\nstyle={}\ntransparency={}\ntheme={}\nlang={}\ndock_material={}\ndock_round={}\nnotch_material={}\nnotch_round={}\nautostart={}\ndock_size={}\ndock_gap={}\ndock_zoom={}\ndock_margin={}\nanim={}\nrefraction={}\ndock_enabled={}\nnotch_enabled={}\nnotch_hover_open={}\nwin_shadow={}\nmenubar={}\nclock_24h={}\nmenubar_glass={}\nhot_tl={}\nhot_tr={}\nhot_bl={}\nhot_br={}\nstage={}\nswitcher={}\nstage_right={}\nstage_size={}\nstage_gap={}\nstage_count={}\nstage_speed={}\nstage_desktop_click={}\nstage_media={}\nstage_icons={}\nstage_titles={}\nhide_desktop_icons={}\nmenubar_style={}\ndock_plates={}\nabove_fullscreen={}\nclipboard_history={}\nicon_style={}\nicon_tint={}\naccent={}\nmac_shortcuts={}\ndownloads_stack={}\nrecent_apps={}\nicon_pack={}\nmenubar_material={}\nicon_variant={}\nmin_effect={}\nnotch_idle={}\ngreet_name={}\ngreet_text={}\nlyrics_compact={}\nlyrics_online={}\nnotch_downloads={}\nnotch_send={}\nui_scale={}\nnotch_island={}\nwidget_style={}\nbattery_pct={}\n",
            self.takeover,
            self.dock.key(),
            self.notch.key(),
            self.blur,
            self.style.key(),
            self.transparency,
            self.theme.key(),
            self.lang.key(),
            self.dock_material.key(),
            self.dock_round,
            self.notch_material.key(),
            self.notch_round,
            self.autostart,
            self.dock_size,
            self.dock_gap,
            self.dock_zoom,
            self.dock_margin,
            self.anim,
            self.refraction,
            self.dock_enabled,
            self.notch_enabled,
            self.notch_hover_open,
            self.win_shadow,
            self.menubar,
            self.clock_24h,
            self.menubar_glass,
            self.hot[0].key(),
            self.hot[1].key(),
            self.hot[2].key(),
            self.hot[3].key(),
            self.stage,
            self.switcher,
            self.stage_right,
            self.stage_size,
            self.stage_gap,
            self.stage_count,
            self.stage_speed,
            self.stage_desktop_click,
            self.stage_media,
            self.stage_icons,
            self.stage_titles,
            self.hide_desktop_icons,
            self.menubar_style.key(),
            self.dock_plates,
            self.above_fullscreen,
            self.clipboard_history,
            self.icon_style.key(),
            self.icon_tint,
            self.accent,
            self.mac_shortcuts,
            self.downloads_stack,
            self.recent_apps,
            self.icon_pack,
            self.menubar_material,
            self.icon_variant,
            self.min_effect,
            self.notch_idle,
            self.greet_name.as_str(),
            self.greet_text.as_str(),
            self.lyrics_compact,
            self.lyrics_online,
            self.notch_downloads,
            self.notch_send,
            self.ui_scale,
            self.notch_island,
            self.widget_style,
            self.battery_pct
        );
        text.push_str(&format!(
            "dock_surface={}\ndock_opacity={}\ndock_blur={}\nicon_round={}\nicon_background={}\n",
            self.dock_surface,
            self.dock_opacity,
            self.dock_blur,
            self.icon_round,
            self.icon_background
        ));
        text.push_str(&format!(
            "menu_logo={}\noverview_alt_tab={}\nmenubar_desktop={}\nmenubar_tray={}\n",
            self.menu_logo, self.overview_alt_tab, self.menubar_desktop, self.menubar_tray
        ));
        text.push_str(&format!(
            "launchpad_key={}\nlaunchpad_icon={}\n",
            self.launchpad_key, self.launchpad_icon
        ));
        for (name, shortcut) in ["shortcut_search", "shortcut_launchpad", "shortcut_overview"]
            .into_iter()
            .zip(self.shortcuts)
        {
            if let Some(shortcut) = shortcut {
                text.push_str(&format!("{name}={}\n", shortcut.encode()));
            }
        }
        text.push_str(&format!("dock_hide_delay={}\n", self.dock_hide_delay));
        text.push_str(&format!("main_display={}\n", self.main_display));
        text.push_str(&format!(
            "quick_power_actions={}\n",
            self.quick_power_actions
        ));
        text.push_str(&format!("menubar_autohide={}\n", self.menubar_autohide));
        text.push_str(&format!("notch_autohide={}\n", self.notch_autohide));
        text
    }

    /// Visibility mode of the Dynamic Island; auto-hide shows it only on demand.
    pub fn notch_mode(&self) -> Mode {
        if self.notch_autohide {
            Mode::OnDemand
        } else {
            self.notch.mode()
        }
    }

    pub fn notch_reserves(&self) -> bool {
        !self.notch_autohide && self.notch.reserves()
    }
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub dark: bool,
    pub blur_sigma: f32,
    pub saturation: f32,
    pub tint: [u8; 4],
    pub rim: [u8; 4],
    pub solid: [u8; 4],
    pub highlight: f32,
    pub fg: [u8; 3],
    pub liquify: bool,
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn look(s: &Settings, system_dark: bool, material: Material) -> Look {
    let dark = match (material, s.theme) {
        (Material::Black, _) => true,
        (_, Theme::Auto) => system_dark,
        (_, Theme::Dark) => true,
        (_, Theme::Light) => false,
    };
    let b = s.blur.min(100) as f32 / 100.0;
    let t = s.transparency.min(100) as f32 / 100.0;
    let (sigma_k, sat) = match s.style {
        BlurStyle::Frosted => (1.0, 1.25),
        BlurStyle::Clear => (0.45, 1.05),
        BlurStyle::Vivid => (0.85, 1.9),
    };
    let mut blur_sigma = lerp(1.0, 40.0, b) * sigma_k;
    let mut saturation: f32 = sat;
    let (tr, tg, tb, a_max, a_min) = if dark {
        (20u8, 20u8, 24u8, 232.0, 40.0)
    } else {
        (255, 255, 255, 215.0, 24.0)
    };
    let mut a = lerp(a_max, a_min, t);
    let highlight: f32;
    let (mut rim, mut solid, fg) = if dark {
        (
            [70u8, 255, 255, 255],
            [235u8, 28, 28, 32],
            [255u8, 255, 255],
        )
    } else {
        ([150, 255, 255, 255], [235, 238, 240, 246], [24, 24, 28])
    };
    let (mut tr, mut tg, mut tb) = (tr, tg, tb);
    match material {
        Material::Glass => {
            a = if dark {
                lerp(120.0, 22.0, t)
            } else {
                lerp(80.0, 18.0, t)
            };
            if !dark {
                (tr, tg, tb) = (226, 231, 240);
            }
            blur_sigma = lerp(1.5, 7.0, b) * sigma_k;
            saturation = saturation.max(1.4);
            rim = [140, 255, 255, 255];
            highlight = 0.35;
        }
        Material::Blur => {
            a = if dark {
                lerp(100.0, 30.0, t)
            } else {
                lerp(120.0, 40.0, t)
            };
            (tr, tg, tb) = if dark { (26, 28, 30) } else { (240, 242, 246) };
            blur_sigma = lerp(8.0, 36.0, b);
            saturation = 1.1;
            rim = if dark {
                [34, 255, 255, 255]
            } else {
                [60, 255, 255, 255]
            };
            highlight = 0.2;
        }
        Material::Black => {
            (tr, tg, tb) = (10, 10, 12);
            a = lerp(255.0, 225.0, t);
            saturation = 1.0;
            blur_sigma *= 0.8;
            rim = [0, 255, 255, 255];
            solid = [255, 10, 10, 12];
            highlight = 0.0;
        }
    }
    let liquify = material == Material::Glass && s.refraction;
    Look {
        dark,
        blur_sigma,
        saturation,
        tint: [a.round() as u8, tr, tg, tb],
        rim,
        solid,
        highlight,
        fg,
        liquify,
    }
}

/// Reading surfaces keep their own material and a contrast floor even when
/// the compact Dock is configured to use a nearly clear background.
pub fn launcher_look(s: &Settings, system_dark: bool) -> Look {
    let mut look = look(s, system_dark, Material::Glass);
    let transparency = s.transparency.min(100) as f32 / 100.0;
    let alpha = lerp(232.0, 185.0, transparency).round() as u8;
    let tint = if look.dark {
        [18, 21, 30]
    } else {
        [245, 247, 252]
    };
    look.tint = [alpha, tint[0], tint[1], tint[2]];
    look
}

pub fn bar_look(s: &Settings, system_dark: bool) -> Look {
    let mut t = s.clone();
    match s.menubar_style {
        BarStyle::Light => t.theme = Theme::Light,
        BarStyle::Dark => t.theme = Theme::Dark,
    }
    let mut l = look(&t, system_dark, Material::Glass);
    l.tint[0] = 238;
    l.blur_sigma = l.blur_sigma.min(14.0);
    l.saturation = 1.0;
    l.highlight = 0.25;
    l.rim[0] = l.rim[0].min(60);
    l.liquify = false;
    l
}

#[cfg(test)]
mod tests {
    #[test]
    fn launcher_text_stays_readable_on_opposite_backdrops() {
        fn luminance(rgb: [f32; 3]) -> f32 {
            rgb.into_iter()
                .zip([0.2126, 0.7152, 0.0722])
                .map(|(v, w)| {
                    let linear = if v <= 0.04045 {
                        v / 12.92
                    } else {
                        ((v + 0.055) / 1.055).powf(2.4)
                    };
                    w * linear
                })
                .sum()
        }
        for dark in [false, true] {
            let prefs = Settings {
                transparency: 100,
                dock_opacity: 0,
                dock_surface: 2,
                refraction: true,
                ..Settings::default()
            };
            let look = launcher_look(&prefs, dark);
            assert_eq!(look.dark, dark);
            assert!(look.liquify);
            let a = f32::from(look.tint[0]) / 255.0;
            let backdrop = if dark { 1.0 } else { 0.0 };
            let bg = [look.tint[1], look.tint[2], look.tint[3]]
                .map(|v| f32::from(v) / 255.0 * a + backdrop * (1.0 - a));
            let text = std::array::from_fn(|i| f32::from(look.fg[i]) / 255.0 * 0.85 + bg[i] * 0.15);
            let (bg, text) = (luminance(bg), luminance(text));
            let ratio = (bg.max(text) + 0.05) / (bg.min(text) + 0.05);
            assert!(ratio >= 4.5, "{ratio} for dark={dark}");
        }
    }

    #[test]
    fn power_confirmation_defaults_on_and_persists_quick_mode() {
        assert!(!Settings::parse("").quick_power_actions);
        let quick = Settings::parse("quick_power_actions=true");
        assert!(quick.quick_power_actions);
        assert!(Settings::parse(&quick.serialize()).quick_power_actions);
    }

    #[test]
    fn hardened_defaults_require_explicit_sensitive_features() {
        let s = super::Settings::default();
        assert!(!s.clipboard_history, "clipboard history requires opt-in");
        assert!(!s.lyrics_online, "online lyrics require opt-in");
        assert!(!s.notch_send, "LAN sharing requires opt-in");
        assert!(
            !s.autostart && !s.takeover,
            "first run must preserve the Windows desktop"
        );
        assert!(s.dock_enabled && s.notch_enabled && s.menubar);
        let enabled = super::Settings::parse(
            "clipboard_history=true\nlyrics_online=true\nnotch_send=true\ntakeover=true\n",
        );
        assert!(
            enabled.clipboard_history
                && enabled.lyrics_online
                && enabled.notch_send
                && enabled.takeover
        );
    }
    use super::*;

    #[test]
    fn bar_styles_force_theme_and_are_denser_than_glass() {
        let mut s = Settings::default();
        s.menubar_style = BarStyle::Light;
        let light = bar_look(&s, true);
        s.menubar_style = BarStyle::Dark;
        let dark = bar_look(&s, false);
        assert!(!light.dark && dark.dark);
        assert!(light.tint[0] >= 230 && dark.tint[0] >= 230);
        assert_eq!(BarStyle::parse("terang"), Some(BarStyle::Light));
        let again = Settings::parse(&s.serialize());
        assert_eq!(again.menubar_style, BarStyle::Dark);
    }

    #[test]
    fn legacy_glass_bar_becomes_transparent_and_light_glass_is_brighter() {
        let s = Settings::parse(
            "menubar_glass=true
menubar_style=glass
",
        );
        assert!(!s.menubar_glass, "latar kaca lama menjadi transparan");
        let mut st = Settings::default();
        st.theme = Theme::Light;
        let light = look(&st, false, Material::Glass);
        st.theme = Theme::Dark;
        let dark = look(&st, false, Material::Glass);
        assert!(
            light.tint[0] >= 40 && light.tint[0] <= 60,
            "kaca terang cukup terang: {}",
            light.tint[0]
        );
        assert!(dark.tint[0] >= 60);
    }

    #[test]
    fn roundtrip() {
        let s = Settings {
            takeover: false,
            dock: Behavior::Smart,
            notch: Behavior::Overlay,
            blur: 12,
            style: BlurStyle::Clear,
            transparency: 90,
            theme: Theme::Light,
            lang: Lang::En,
            dock_material: Material::Black,
            dock_round: 80,
            notch_material: Material::Glass,
            notch_round: 10,
            autostart: true,
            dock_hide_delay: 10,
            dock_size: 60,
            dock_gap: 10,
            dock_zoom: 200,
            dock_margin: 30,
            anim: false,
            refraction: false,
            dock_enabled: false,
            notch_enabled: false,
            notch_hover_open: false,
            win_shadow: false,
            menubar: true,
            clock_24h: false,
            menubar_glass: true,
            hot: [
                HotAction::Mission,
                HotAction::Launchpad,
                HotAction::Lock,
                HotAction::Stage,
            ],
            stage: true,
            switcher: false,
            menubar_autohide: true,
            notch_autohide: true,
            ..Default::default()
        };
        assert_eq!(Settings::parse(&s.serialize()), s);
    }

    #[test]
    fn notch_autohide_overrides_behavior() {
        let fixed = Settings {
            notch: Behavior::Fixed,
            ..Default::default()
        };
        assert_eq!(fixed.notch_mode(), Mode::Always);
        assert!(fixed.notch_reserves());
        let auto = Settings {
            notch_autohide: true,
            ..fixed
        };
        assert_eq!(auto.notch_mode(), Mode::OnDemand);
        assert!(!auto.notch_reserves());
    }

    #[test]
    fn menubar_autohide_defaults_off() {
        assert!(!Settings::default().menubar_autohide);
        assert!(Settings::parse("menubar_autohide=true").menubar_autohide);
    }

    #[test]
    fn defaults_show_rail_visor_and_dock() {
        assert_eq!(Settings::parse("dock=smart").dock_hide_delay, 3);
        assert_eq!(Settings::parse("dock_hide_delay=8").dock_hide_delay, 3);
        let fast = Settings::parse("dock_hide_delay=1");
        assert_eq!(Settings::parse(&fast.serialize()).dock_hide_delay, 1);
        let d = Settings::default();
        assert!(
            !d.takeover && d.menubar && d.notch_enabled && d.dock_enabled && d.notch.reserves()
        );
        assert_eq!(
            (d.dock, d.menubar_style, d.autostart),
            (Behavior::Smart, BarStyle::Dark, false)
        );
    }

    #[test]
    fn dock_metrics_clamped() {
        let s = Settings::parse(
            "dock_size=500
dock_zoom=5
dock_margin=900",
        );
        assert_eq!((s.dock_size, s.dock_zoom, s.dock_margin), (72, 100, 60));
    }

    #[test]
    fn junk_is_ignored_and_clamped() {
        let s = Settings::parse(
            "\u{feff}blur=999\ntransparency=-5\ndock=banana\nwat\ntheme=gelap\n#x=1",
        );
        assert_eq!(s.blur, 100);
        assert_eq!(s.transparency, 0);
        assert_eq!(s.dock, Behavior::Smart);
        assert_eq!(s.theme, Theme::Dark);
    }

    #[test]
    fn behavior_maps_to_policy() {
        assert_eq!(Behavior::Fixed.mode(), Mode::Always);
        assert!(Behavior::Fixed.reserves());
        assert!(!Behavior::Overlay.reserves());
        assert_eq!(Behavior::Overlay.mode(), Mode::Always);
        assert_eq!(Behavior::Smart.mode(), Mode::AutoHide);
        assert!(!Behavior::Smart.reserves());
        for old in ["autohide", "peek", "smart"] {
            assert_eq!(Behavior::parse(old), Some(Behavior::Smart));
        }
    }

    #[test]
    fn materials_differ() {
        let s = Settings::default();
        let g = look(&s, false, Material::Glass);
        let k = look(&s, false, Material::Black);
        assert!(!g.dark && k.dark, "hitam selalu gelap");
        assert!(g.tint[0] < k.tint[0], "alfa: glass < black");
        assert_eq!(Material::parse("clear"), Some(Material::Glass));
    }

    #[test]
    fn round_factor_scales() {
        assert!((round_factor(50) - 1.0).abs() < 1e-6);
        assert!(round_factor(0) < 0.5 && round_factor(100) > 1.5);
    }

    #[test]
    fn blur_material_is_foggier_than_glass_and_follows_theme() {
        let s = Settings::default();
        let glass = look(&s, true, Material::Glass);
        let blur = look(&s, true, Material::Blur);
        assert!(
            blur.blur_sigma > glass.blur_sigma * 1.5,
            "blur {} vs glass {}",
            blur.blur_sigma,
            glass.blur_sigma
        );
        assert!(glass.liquify && !blur.liquify, "Crystal = gaya Liquify");
        assert!(
            glass.blur_sigma <= 7.0 && glass.rim[0] == 140,
            "Liquify: blur tipis, kilau atas 55%"
        );
        let no_refr = Settings {
            refraction: false,
            ..Settings::default()
        };
        assert!(
            !look(&no_refr, true, Material::Glass).liquify,
            "refraksi dimatikan: kaca biasa"
        );
        assert!(blur.dark && !look(&s, false, Material::Blur).dark);
        assert!(
            blur.tint[0] >= 60 && blur.rim[0] > 0 && blur.rim[0] < 60,
            "rim Blur sangat tipis"
        );
        assert_eq!(Material::parse("blur"), Some(Material::Blur));
        assert_eq!(Material::Blur.key(), "blur");
        assert_eq!(Material::ALL.len(), 3);
    }

    #[test]
    fn notch_greeting_settings_round_trip() {
        let s = Settings::parse(
            "notch_idle=1\ngreet_name=  Rani =)  \ngreet_text=Semangat, \u{1F680}!\n",
        );
        assert_eq!(s.notch_idle, 1);
        assert_eq!(s.greet_name.as_str(), "Rani =)");
        let again = Settings::parse(&s.serialize());
        assert_eq!(
            (again.notch_idle, again.greet_name, again.greet_text),
            (1, s.greet_name, s.greet_text)
        );
        assert_eq!(Settings::default().notch_idle, 0);
        assert_eq!(
            Settings::parse(&Settings::parse("notch_idle=2\n").serialize()).notch_idle,
            2,
            "musik & lirik"
        );
        assert_eq!(Settings::parse("notch_idle=9\n").notch_idle, 2);
        let d = Settings::default();
        assert!(
            d.lyrics_compact && !d.lyrics_online,
            "online lyrics require opt-in"
        );
        let off = Settings::parse(
            &Settings::parse("lyrics_online=false\nlyrics_compact=0\nnotch_downloads=0\n")
                .serialize(),
        );
        assert!(!off.lyrics_online && !off.lyrics_compact && !off.notch_downloads);
        assert!(d.notch_downloads, "unduhan di notch aktif bawaan");
        assert!(!d.notch_send, "LAN sharing requires opt-in");
        assert!(!Settings::parse(&Settings::parse("notch_send=0\n").serialize()).notch_send);
        assert!(Settings::default().greet_name.is_empty());
        assert_eq!(ShortText::new("a\nb").as_str(), "ab");
        let long = "é".repeat(80);
        let t = ShortText::new(&long);
        assert!(t.as_str().len() <= 96 && t.as_str().chars().all(|c| c == 'é'));
    }

    #[test]
    fn multicolor_accent_and_icon_variant_round_trip() {
        let s = Settings::parse("accent=255\nicon_variant=2\n");
        assert_eq!(s.accent, ACCENT_MULTI);
        assert_eq!(s.icon_variant, 2);
        let again = Settings::parse(&s.serialize());
        assert_eq!((again.accent, again.icon_variant), (ACCENT_MULTI, 2));
        assert_eq!(Settings::parse("accent=9\n").accent, 7);
    }

    #[test]
    fn blur_style_option_is_gone_and_always_clear() {
        let s = Settings::parse(
            "style=vivid
menubar_material=true
",
        );
        assert_eq!(s.style, BlurStyle::Clear);
        assert!(s.menubar_material);
        assert!(Settings::default().style == BlurStyle::Clear);
    }

    #[test]
    fn look_responds_to_controls() {
        let mut s = Settings::default();
        let base = look(&s, true, Material::Glass);
        s.blur = 20;
        assert!(look(&s, true, Material::Glass).blur_sigma < base.blur_sigma);
        s = Settings::default();
        s.transparency = 100;
        assert!(look(&s, true, Material::Glass).tint[0] < base.tint[0]);
        s = Settings::default();
        s.theme = Theme::Light;
        assert!(!look(&s, true, Material::Glass).dark);
        s.theme = Theme::Auto;
        assert!(look(&s, true, Material::Glass).dark && !look(&s, false, Material::Glass).dark);
    }

    #[test]
    fn scale_island_and_widget_style_round_trip() {
        let s = Settings::parse("ui_scale=125%\nnotch_island=1\nwidget_style=1\n");
        assert_eq!((s.ui_scale, s.notch_island, s.widget_style), (125, true, 1));
        let again = Settings::parse(&s.serialize());
        assert_eq!(
            (again.ui_scale, again.notch_island, again.widget_style),
            (125, true, 1)
        );
        assert_eq!(Settings::parse("ui_scale=999").ui_scale, 200);
        assert_eq!(Settings::default().ui_scale, 100);
        assert_eq!(
            Settings::parse(&Settings::parse("battery_pct=2").serialize()).battery_pct,
            2
        );
        assert_eq!(Settings::parse("battery_pct=9").battery_pct, 2);
        assert_eq!(Settings::default().battery_pct, 2);
    }
}

/// Independent Dock surface, including alpha-correct remote rendering fallback.
pub fn dock_look(s: &Settings, system_dark: bool) -> Look {
    let mut look = look(s, system_dark, s.dock_material);
    let opacity = (s.dock_opacity.min(100) as f32 * 2.55).round() as u8;
    let blur = s.dock_blur.min(100) as f32 / 100.0;
    look.tint[0] = opacity;
    look.solid[0] = opacity;
    match s.dock_surface.min(3) {
        0 => {
            look.blur_sigma = 1.5 + 26.5 * blur;
            look.saturation = 1.45;
            look.rim = [150, 255, 255, 255];
            look.highlight = 0.7;
            look.liquify = s.refraction;
        }
        1 => {
            look.blur_sigma = 8.0 + 28.0 * blur;
            look.saturation = 1.1;
            look.rim = [65, 255, 255, 255];
            look.highlight = 0.2;
            look.liquify = false;
        }
        2 => {
            look.tint[0] = 0;
            look.solid[0] = 0;
            look.blur_sigma = 0.0;
            look.saturation = 1.0;
            look.rim[0] = 0;
            look.highlight = 0.0;
            look.liquify = false;
        }
        _ => {
            look.tint[0] = 255;
            look.solid[0] = 255;
            look.rim[0] = 60;
            look.highlight = 0.0;
            look.liquify = false;
        }
    }
    look
}

#[cfg(test)]
mod launchpad_pref_tests {
    use super::*;

    #[test]
    fn custom_shortcuts_round_trip_without_changing_legacy_presets() {
        use crate::shortcuts::{Chord, ALT, CTRL, SHIFT};
        let settings = Settings {
            launchpad_key: 2,
            shortcuts: [
                Chord::new(ALT, 0x20),
                Chord::new(CTRL | SHIFT, b'L' as u16),
                Chord::new(CTRL | ALT, b'O' as u16),
            ],
            ..Settings::default()
        };
        let restored = Settings::parse(&settings.serialize());
        assert_eq!(restored.shortcuts, settings.shortcuts);
        assert_eq!(restored.launchpad_key, 2);
        assert_eq!(Settings::parse("launchpad_key=2").shortcuts, [None; 3]);
    }

    #[test]
    fn overview_alt_tab_requires_explicit_opt_in() {
        assert!(!Settings::parse("switcher=true\n").overview_alt_tab);
        let selected = Settings::parse("overview_alt_tab=true\n");
        assert!(Settings::parse(&selected.serialize()).overview_alt_tab);
    }

    #[test]
    fn launchpad_defaults_and_changes_survive_reload() {
        let defaults = Settings::parse("");
        assert_eq!(defaults.launchpad_key, 0);
        assert_eq!(defaults.launchpad_icon, 0);
        let settings = Settings::parse("launchpad_key=2\nlaunchpad_icon=3\n");
        let restored = Settings::parse(&settings.serialize());
        assert_eq!(restored.launchpad_key, 2);
        assert_eq!(restored.launchpad_icon, 3);
    }
}
