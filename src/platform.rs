// crates/jlibs/src/platform.rs
//
// The Platform trait — the single object the game logic talks to.
// Each target (Windows, Linux, Android) provides exactly one impl.
//
// This mirrors the collection of globals in the C++ source:
//   RenderManager  (C4JRender)
//   InputManager   (4JLibs input)
//   g_KBMInput     (KeyboardMouseInput)
//   app            (CConsoleMinecraftApp)
//
// The game loop in Minecraft.cpp calls into these via globals.
// In Rust we pass a &mut dyn Platform instead, which is cleaner
// and makes the Windows → Linux → Android progression straightforward.

use crate::{
    app::App,
    input::{InputManager, KBMInput},
    render::RenderManager,
};

/// Screen dimension pair — used for both logical and real resolution.
#[derive(Debug, Clone, Copy)]
pub struct ScreenSize {
    pub width: u32,
    pub height: u32,
}

/// Combines all 4JLibs subsystems into a single platform handle.
///
/// The game loop calls:
///   platform.render_manager()  → &mut dyn RenderManager
///   platform.input_manager()   → &mut dyn InputManager
///   platform.kbm_input()       → &mut dyn KBMInput
///   platform.app()             → &mut dyn App
///   platform.logical_size()    → ScreenSize  (mirrors g_iScreenWidth/Height)
///   platform.window_size()     → ScreenSize  (mirrors g_rScreenWidth/Height)
pub trait Platform {
    // Subsystem accessors

    fn render_manager(&mut self) -> &mut dyn RenderManager;
    fn input_manager(&mut self) -> &mut dyn InputManager;
    fn kbm_input(&mut self) -> &mut dyn KBMInput;
    fn app(&mut self) -> &mut dyn App;

    // Screen size

    /// Logical resolution — mirrors g_iScreenWidth / g_iScreenHeight.
    /// Used for game logic, ortho projection, UI layout.
    fn logical_size(&self) -> ScreenSize;

    /// Real window/backbuffer resolution — mirrors g_rScreenWidth / g_rScreenHeight.
    /// Updated on every resize event.
    fn window_size(&self) -> ScreenSize;

    /// Mirrors: ResizeD3D(newW, newH) — called on WM_SIZE / winit Resized.
    fn on_resize(&mut self, new_width: u32, new_height: u32);

    // Frame lifecycle
    // These are called by the game's MSG-loop equivalent in order.

    /// Called once per frame before game logic.
    /// Mirrors: g_KBMInput.Tick() + InputManager.Tick() + app.UpdateTime()
    ///          + RenderManager.StartFrame() + RenderManager.Tick()
    fn begin_frame(&mut self);

    /// Called once per frame after game logic.
    /// Mirrors: RenderManager.Present() + app.HandleXuiActions()
    fn end_frame(&mut self);

    /// True if the platform wants to exit (WM_QUIT / app.m_bShutdown).
    fn should_exit(&self) -> bool;
}

