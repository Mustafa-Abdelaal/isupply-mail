//! The iSupply Mail engine. It has no UI or Tauri dependency, so any host can use it.

mod filename;
pub mod html;
pub mod mime;

/// The version of the mail engine.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
