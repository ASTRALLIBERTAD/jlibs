// crates/jlibs/src/windows/mod.rs

pub mod app;
pub mod input;
pub mod math;
pub mod platform;
pub mod render;
pub mod tesselator;

// --- winit re-exports ---
pub use winit::application::ApplicationHandler;
pub use winit::dpi::LogicalSize;
pub use winit::event::MouseButton as WinitMouseButton;
pub use winit::event::{DeviceEvent, DeviceId, ElementState, Ime, MouseScrollDelta, WindowEvent};
pub use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
pub use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
pub use winit::window::{CursorGrabMode, Window, WindowId};

// windows-rs re-exports
pub use windows::Win32::Foundation::HWND;
