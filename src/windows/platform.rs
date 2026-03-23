// crates/jlibs/src/windows/platform.rs
// Mirrors: the 4JLibs platform globals (RenderManager, InputManager, g_KBMInput, app).

use windows::Win32::Foundation::HWND;

use crate::{
    app::App,
    input::{InputManager, KBMInput},
    platform::{Platform, ScreenSize},
    render::RenderManager,
    windows::{
        app::WindowsApp,
        input::{WindowsInputManager, WindowsKBMInput},
        render::WindowsRenderManager,
    },
};

pub struct WindowsPlatform {
    render_manager: WindowsRenderManager,
    input_manager: WindowsInputManager,
    kbm_input: WindowsKBMInput,
    app: WindowsApp,
    logical: ScreenSize,
    window: ScreenSize,
}

impl WindowsPlatform {
    pub fn new(logical_w: u32, logical_h: u32, window_w: u32, window_h: u32) -> Self {
        Self {
            render_manager: WindowsRenderManager::new(),
            input_manager: WindowsInputManager::new(),
            kbm_input: WindowsKBMInput::new(),
            app: WindowsApp::new(),
            logical: ScreenSize {
                width: logical_w,
                height: logical_h,
            },
            window: ScreenSize {
                width: window_w,
                height: window_h,
            },
        }
    }

    // Concrete accessors for the entry point (main.rs).
    // Game logic always goes through the trait accessors below.

    /// Mirrors: InitDevice()
    pub fn init_device(&mut self, hwnd: HWND, width: u32, height: u32) {
        self.render_manager.init_device(hwnd, width, height);
    }

    pub fn kbm_input_mut(&mut self) -> &mut WindowsKBMInput {
        &mut self.kbm_input
    }

    pub fn input_manager_mut(&mut self) -> &mut WindowsInputManager {
        &mut self.input_manager
    }
}

impl Platform for WindowsPlatform {
    fn render_manager(&mut self) -> &mut dyn RenderManager {
        &mut self.render_manager
    }
    fn input_manager(&mut self) -> &mut dyn InputManager {
        &mut self.input_manager
    }
    fn kbm_input(&mut self) -> &mut dyn KBMInput {
        &mut self.kbm_input
    }
    fn app(&mut self) -> &mut dyn App {
        &mut self.app
    }

    fn logical_size(&self) -> ScreenSize {
        self.logical
    }
    fn window_size(&self) -> ScreenSize {
        self.window
    }

    fn on_resize(&mut self, new_width: u32, new_height: u32) {
        self.window = ScreenSize {
            width: new_width,
            height: new_height,
        };
        self.render_manager.resize(new_width, new_height);
    }

    // Mirrors: the per-frame setup in _tWinMain before run_middle
    fn begin_frame(&mut self) {
        self.kbm_input.tick();
        self.input_manager.tick();
        self.app.update_time();
        self.render_manager.start_frame();
        self.render_manager.tick();
    }

    // Mirrors: the per-frame teardown in _tWinMain after run_middle
    fn end_frame(&mut self) {
        self.render_manager.present();
        self.app.handle_xui_actions();
    }

    fn should_exit(&self) -> bool {
        self.app.is_shutdown()
    }
}
