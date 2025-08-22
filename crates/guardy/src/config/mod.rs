#[allow(clippy::module_inception)]
pub mod config;
pub mod core;
pub mod files;
pub mod formats;
pub mod general;
pub mod hooks;
pub mod macros;
pub mod scanner;
pub mod status;
pub mod sync;

// Re-export main types for easier access
pub use core::CONFIG;

pub use formats::ConfigFormat;
// config_build macro is exported at crate root via #[macro_export]
// Individual configs are used internally, not exposed publicly
