//! Per-section config schema contracts.
//!
//! Each section (currently only `wallpaper` is implemented) describes itself
//! declaratively: its section name, the JSON file it lives in, and metadata
//! for every field. That metadata is what a settings UI or validator would
//! render, and `validate` reports semantic problems JSON parsing cannot see.

pub mod location;
pub mod wallpaper;
pub mod weather;

/// Metadata for one config field within a section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldMeta {
    /// JSON key in the section file.
    pub key: &'static str,
    /// Older key name still accepted for this field, if any.
    pub deprecated_alias: Option<&'static str>,
    /// Shape of the field's value.
    pub kind: FieldKind,
    /// Human-readable explanation of the field.
    pub description: &'static str,
}

/// The value shape of a [`FieldMeta`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// Filesystem path (may contain `~`).
    Path,
    /// Boolean toggle.
    Bool,
    /// Unsigned 64-bit integer (e.g. millisecond durations).
    U64,
    /// One of a fixed set of names.
    Enum(&'static [&'static str]),
}

/// A single semantic problem found by [`ConfigSection::validate`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaViolation {
    /// Section the offending field belongs to.
    pub section: &'static str,
    /// Field key that is invalid.
    pub field: &'static str,
    /// Why it is invalid.
    pub message: String,
}

/// A config section that can be loaded from its own JSON file.
pub trait ConfigSection {
    /// Stable section name (the key a UI would group fields under).
    const SECTION: &'static str;
    /// File name inside the config root, e.g. `wallpaper.json`.
    const FILE_NAME: &'static str;
    /// Metadata for every field of this section, in display order.
    const FIELDS: &'static [FieldMeta];

    /// Semantic checks beyond serde parsing. Empty means valid.
    fn validate(&self) -> Vec<SchemaViolation>;
}
