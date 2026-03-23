// crates/jlibs/src/windows/app.rs
// Mirrors: CConsoleMinecraftApp app global.

use crate::app::App;

pub struct WindowsApp {
    game_started: bool,
    app_paused: bool,
    shutdown: bool,
}

impl Default for WindowsApp {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsApp {
    pub fn new() -> Self {
        Self {
            game_started: false,
            app_paused: false,
            shutdown: false,
        }
    }
}

impl App for WindowsApp {
    fn update_time(&mut self) {}
    fn handle_xui_actions(&mut self) {}
    fn game_started(&self) -> bool {
        self.game_started
    }
    fn set_game_started(&mut self, v: bool) {
        self.game_started = v;
    }
    fn is_app_paused(&self) -> bool {
        self.app_paused
    }
    fn set_app_paused(&mut self, v: bool) {
        self.app_paused = v;
    }
    fn is_shutdown(&self) -> bool {
        self.shutdown
    }
    fn request_shutdown(&mut self) {
        self.shutdown = true;
    }
}
