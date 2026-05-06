// crates/jlibs/src/platform.rs
// The Platform trait — the single object the game logic talks to.
// Each target (Windows, Linux, Android) provides exactly one impl.
//
// Mirrors the collection of globals in the C++ source:
//   RenderManager  (C4JRender)
//   InputManager   (4JLibs input)
//   g_KBMInput     (KeyboardMouseInput)
//   app            (CConsoleMinecraftApp)

use crate::{
    app::App,
    input::{InputManager, KBMInput},
    render::RenderManager,
};

#[derive(Debug, Clone, Copy)]
pub struct ScreenSize {
    pub width: u32,
    pub height: u32,
}

pub trait Platform {
    fn render_manager(&mut self) -> &mut dyn RenderManager;
    fn input_manager(&mut self) -> &mut dyn InputManager;
    fn kbm_input(&mut self) -> &mut dyn KBMInput;
    fn app(&mut self) -> &mut dyn App;

    /// Logical resolution — mirrors g_iScreenWidth / g_iScreenHeight.
    fn logical_size(&self) -> ScreenSize;

    /// Real backbuffer resolution — mirrors g_rScreenWidth / g_rScreenHeight.
    fn window_size(&self) -> ScreenSize;

    /// Mirrors: ResizeD3D(newW, newH)
    fn on_resize(&mut self, new_width: u32, new_height: u32);

    /// Called once per frame before game logic.
    /// Mirrors: g_KBMInput.Tick() + InputManager.Tick() + app.UpdateTime()
    fn begin_frame(&mut self);

    /// Called once per frame after game logic.
    /// Mirrors: app.HandleXuiActions()
    fn end_frame(&mut self);

    /// True if the platform wants to exit.
    fn should_exit(&self) -> bool;

    // -----------------------------------------------------------------------
    // Direct access to the concrete Windows render manager.
    // Used by minecraft-client/src/windows_render.rs to write matrix stacks,
    // Tesselator geometry, and fog params without going through the trait.
    //
    // Default returns None — only WindowsPlatform overrides this.
    // All call sites are #[cfg(target_os = "windows")] so this method is
    // never compiled or called on Linux/Android.
    // -----------------------------------------------------------------------
    #[cfg(target_os = "windows")]
    fn render_manager_windows(
        &mut self,
    ) -> Option<&mut crate::windows::render::WindowsRenderManager> {
        None
    }
}
