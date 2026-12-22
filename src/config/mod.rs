//! Configuration: per-section JSON files under a config root.
//!
//! - [`loader`]: async load/save of one JSON section file (`load_json` /
//!   atomic `save_json`), missing file means defaults.
//! - [`schema`]: the section contracts (`ConfigSection`, field metadata,
//!   validation) plus the section type definitions.
//! - [`watch`]: OS filesystem watcher that only emits change signals.
//! - [`service`]: hot-reload policy — reload + validate on signal,
//!   keep-last-good on error, swap only on an actual change.

pub mod loader;
pub mod schema;
pub mod service;
pub mod watch;

pub use loader::ConfigLoader;
