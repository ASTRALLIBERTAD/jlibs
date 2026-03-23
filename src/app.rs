// crates/jlibs/src/app.rs
//
// Abstract interface for CConsoleMinecraftApp (app global in the C++ source).
//
// C++ usage in _tWinMain / run_middle:
//   app.UpdateTime()
//   app.HandleXuiActions()
//   app.GetGameStarted() / app.SetGameStarted(bool)
//   app.IsAppPaused() / app.SetAppPaused(bool)
//   app.m_bShutdown

/// Abstract application controller.
/// Mirrors: CConsoleMinecraftApp app global.
///
/// The Windows implementation wraps the real 4JLibs app object.
/// Future Linux/Android implementations will provide equivalents.
pub trait App {
    /// Mirrors: app.UpdateTime()
    /// Updates internal frame timing (used by IsAppPaused, trial timer, etc.)
    fn update_time(&mut self);

    /// Mirrors: app.HandleXuiActions()
    /// Processes deferred UI scene transitions queued during the frame.
    fn handle_xui_actions(&mut self);

    /// Mirrors: app.GetGameStarted()
    fn game_started(&self) -> bool;

    /// Mirrors: app.SetGameStarted(bool)
    fn set_game_started(&mut self, started: bool);

    /// Mirrors: app.IsAppPaused()
    fn is_app_paused(&self) -> bool;

    /// Mirrors: app.SetAppPaused(bool)
    fn set_app_paused(&mut self, paused: bool);

    /// Mirrors: app.m_bShutdown
    fn is_shutdown(&self) -> bool;

    /// Mirrors: app.m_bShutdown = true
    fn request_shutdown(&mut self);
}

