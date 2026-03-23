// crates/jlibs/src/lib.rs
// Platform abstraction layer.
// Traits compile on all targets.
// Platform implementations compile only on their target OS.

pub mod app;
pub mod input;
pub mod platform;
pub mod render;

#[cfg(target_os = "windows")]
pub mod windows;

// #[cfg(target_os = "linux")]
// pub mod linux;

// #[cfg(target_os = "android")]
// pub mod android;
