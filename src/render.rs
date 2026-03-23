// crates/4jlibs/src/render.rs
//
// Abstract interface for RenderManager (C4JRender in the original).
//
// C++ usage in _tWinMain / run_middle:
//   RenderManager.StartFrame()
//   RenderManager.Tick()
//   RenderManager.Present()
//   RenderManager.IsWidescreen()
//   RenderManager.StateSetViewport(eViewportType)
//   RenderManager.Suspend() / Resume() / Suspended()
//   RenderManager.CBuffLockStaticCreations()

/// Viewport layout modes.
/// Mirrors: C4JRender::eViewportType
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewportType {
    Fullscreen,
    SplitTop,
    SplitBottom,
    SplitLeft,
    SplitRight,
    QuadrantTopLeft,
    QuadrantTopRight,
    QuadrantBottomLeft,
    QuadrantBottomRight,
}

/// Abstract render manager.
/// Mirrors: C4JRender RenderManager global.
///
/// Windows impl → D3D11 swap chain + device context.
/// Linux impl   → Vulkan or OpenGL (future).
/// Android impl → OpenGL ES (future).
pub trait RenderManager {
    /// Mirrors: RenderManager.StartFrame()
    /// Clears the backbuffer and prepares for a new frame.
    fn start_frame(&mut self);

    /// Mirrors: RenderManager.Tick()
    /// Internal bookkeeping called once per frame.
    fn tick(&mut self);

    /// Mirrors: RenderManager.Present()
    /// Submits the completed frame to the display.
    fn present(&mut self);

    /// Mirrors: RenderManager.IsWidescreen()
    fn is_widescreen(&self) -> bool;

    /// Mirrors: RenderManager.StateSetViewport(eViewportType)
    /// Sets the D3D11/GL scissor + viewport for the given split-screen region.
    fn state_set_viewport(&mut self, viewport: ViewportType);

    /// Mirrors: RenderManager.Suspend() — called before ResizeD3D
    fn suspend(&mut self);

    /// Mirrors: RenderManager.Resume() — called after ResizeD3D
    fn resume(&mut self);

    /// Mirrors: RenderManager.Suspended()
    fn is_suspended(&self) -> bool;
}