// src/config/schema/wallpaper.rs
use super::{ConfigSection, FieldKind, FieldMeta, SchemaViolation};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const DEFAULT_TRANSITION_MS: u64 = 800;
pub const DEFAULT_RANDOMIZED_INTERVAL_MS: u64 = 3_600_000;

const fn default_transition_duration_ms() -> u64 {
    DEFAULT_TRANSITION_MS
}

const fn default_randomized_interval_ms() -> u64 {
    DEFAULT_RANDOMIZED_INTERVAL_MS
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WallpaperFillMode {
    #[default]
    Cover,
    Contain,
    Stretch,
    Tile,
}

impl WallpaperFillMode {
    pub const ALL: &[Self] = &[Self::Cover, Self::Contain, Self::Stretch, Self::Tile];
    pub const NAMES: &[&str] = &["Cover", "Contain", "Stretch", "Tile"];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WallpaperTransition {
    None,
    #[default]
    Crossfade,
    #[serde(rename = "fadecolor")]
    FadeColor,
    Directional,
    DirectionalScaled,
    DirectionalWipe,
    CircleCrop,
    Iris,
    Crosswarp,
    Morph,
    Pixelate,
    PixelfadeWave,
    #[serde(rename = "randomsquares")]
    RandomSquares,
    Crosshatch,
    PolkaDotsCurtain,
    ColourDistance,
    Perlin,
    PlasmaFlow,
    HeatMelt,
    MosaicTumble,
    SoftWarpFade,
    Glitch,
    ParametricGlitch,
    InkwellDrop,
    PuzzleRight,
    VoronoiShatter,
}

impl WallpaperTransition {
    pub const ALL: &[Self] = &[
        Self::None,
        Self::Crossfade,
        Self::FadeColor,
        Self::Directional,
        Self::DirectionalScaled,
        Self::DirectionalWipe,
        Self::CircleCrop,
        Self::Iris,
        Self::Crosswarp,
        Self::Morph,
        Self::Pixelate,
        Self::PixelfadeWave,
        Self::RandomSquares,
        Self::Crosshatch,
        Self::PolkaDotsCurtain,
        Self::ColourDistance,
        Self::Perlin,
        Self::PlasmaFlow,
        Self::HeatMelt,
        Self::MosaicTumble,
        Self::SoftWarpFade,
        Self::Glitch,
        Self::ParametricGlitch,
        Self::InkwellDrop,
        Self::PuzzleRight,
        Self::VoronoiShatter,
    ];

    pub const NAMES: &[&str] = &[
        "none",
        "crossfade",
        "fadecolor",
        "directional",
        "directional-scaled",
        "directional-wipe",
        "circle-crop",
        "iris",
        "crosswarp",
        "morph",
        "pixelate",
        "pixelfade-wave",
        "randomsquares",
        "crosshatch",
        "polka-dots-curtain",
        "colour-distance",
        "perlin",
        "plasma-flow",
        "heat-melt",
        "mosaic-tumble",
        "soft-warp-fade",
        "glitch",
        "parametric-glitch",
        "inkwell-drop",
        "puzzle-right",
        "voronoi-shatter",
    ];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WallpaperConfig {
    pub dir: PathBuf,
    pub wallpaper: PathBuf,
    #[serde(default)]
    pub randomized: bool,
    #[serde(default = "default_randomized_interval_ms")]
    pub randomized_interval: u64,
    #[serde(default)]
    pub fill_mode: WallpaperFillMode,
    #[serde(default)]
    pub transition: WallpaperTransition,
    #[serde(default = "default_transition_duration_ms")]
    pub transition_duration_ms: u64,
}

impl Default for WallpaperConfig {
    fn default() -> Self {
        Self {
            dir: PathBuf::from("~/Pictures/Wallpapers"),
            wallpaper: PathBuf::new(),
            randomized: false,
            randomized_interval: DEFAULT_RANDOMIZED_INTERVAL_MS,
            fill_mode: WallpaperFillMode::default(),
            transition: WallpaperTransition::default(),
            transition_duration_ms: DEFAULT_TRANSITION_MS,
        }
    }
}

impl ConfigSection for WallpaperConfig {
    const SECTION: &'static str = "wallpaper";
    const FILE_NAME: &'static str = "wallpaper.json";
    const FIELDS: &'static [FieldMeta] = &[
        FieldMeta {
            key: "dir",
            deprecated_alias: None,
            kind: FieldKind::Path,
            description: "Directory to search for wallpapers",
        },
        FieldMeta {
            key: "wallpaper",
            deprecated_alias: None,
            kind: FieldKind::Path,
            description: "Current wallpaper path",
        },
        FieldMeta {
            key: "randomized",
            deprecated_alias: None,
            kind: FieldKind::Bool,
            description: "Enable random wallpaper selection at intervals",
        },
        FieldMeta {
            key: "randomized_interval",
            deprecated_alias: None,
            kind: FieldKind::U64,
            description: "Interval in milliseconds for wallpaper changes",
        },
        FieldMeta {
            key: "fill_mode",
            deprecated_alias: None,
            kind: FieldKind::Enum(WallpaperFillMode::NAMES),
            description: "How the wallpaper fits the screen",
        },
        FieldMeta {
            key: "transition",
            deprecated_alias: None,
            kind: FieldKind::Enum(WallpaperTransition::NAMES),
            description: "Effect used when switching wallpapers",
        },
        FieldMeta {
            key: "transition_duration_ms",
            deprecated_alias: None,
            kind: FieldKind::U64,
            description: "Transition duration in milliseconds (0 is instant)",
        },
    ];

    fn validate(&self) -> Vec<SchemaViolation> {
        let mut violations = Vec::new();
        if self.randomized && self.randomized_interval == 0 {
            violations.push(SchemaViolation {
                section: Self::SECTION,
                field: "randomized_interval",
                message: "must be > 0 when randomized is true".into(),
            });
        }
        violations
    }
}
