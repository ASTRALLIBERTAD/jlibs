// crates/jlibs/src/linux/mod.rs
// Windows platform implementation.
// Also re-exports all winit and windows-rs types that the entry point
// needs, so minecraft-client/src/linux/main.rs never imports those
// crates directly.

pub mod app;
pub mod input;
pub mod platform;
pub mod render;

// --- winit re-exports ---
pub use winit::application::ApplicationHandler;
pub use winit::dpi::LogicalSize;
pub use winit::event::{DeviceEvent, DeviceId, ElementState, Ime, MouseScrollDelta, WindowEvent};
// Renamed to avoid conflict with jlibs::input::MouseButton
pub use winit::event::MouseButton as WinitMouseButton;
pub use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
pub use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
pub use winit::window::{CursorGrabMode, Window, WindowId};

// --- windows-rs re-exports ---
// pub use windows::Win32::Foundation::HWND;
