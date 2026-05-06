// crates/jlibs/src/windows/platform.rs
// Windows implementation of the Platform trait.

use crate::app::App;
use crate::input::{InputManager, KBMInput};
use crate::platform::{Platform, ScreenSize};
use crate::render::RenderManager;
use crate::windows::app::WindowsApp;
use crate::windows::input::{WindowsInputManager, WindowsKBMInput};
use crate::windows::render::WindowsRenderManager;
use windows::Win32::Foundation::HWND;

pub struct WindowsPlatform {
    pub render: WindowsRenderManager,
    pub input: WindowsInputManager,
    pub kbm: WindowsKBMInput,
    pub app: WindowsApp,
    logical: ScreenSize,
    window: ScreenSize,
}

impl WindowsPlatform {
    pub fn new(logical_w: u32, logical_h: u32, window_w: u32, window_h: u32) -> Self {
        Self {
            render: WindowsRenderManager::new(),
            input: WindowsInputManager::new(),
            kbm: WindowsKBMInput::new(),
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

    pub fn init_device(&mut self, hwnd: HWND, width: u32, height: u32) {
        self.render.init_device(hwnd, width, height);
        self.window = ScreenSize { width, height };
    }

    pub fn input_manager_mut(&mut self) -> &mut WindowsInputManager {
        &mut self.input
    }
    pub fn kbm_input_mut(&mut self) -> &mut WindowsKBMInput {
        &mut self.kbm
    }
}

impl Platform for WindowsPlatform {
    fn render_manager(&mut self) -> &mut dyn RenderManager {
        &mut self.render
    }
    fn input_manager(&mut self) -> &mut dyn InputManager {
        &mut self.input
    }
    fn kbm_input(&mut self) -> &mut dyn KBMInput {
        &mut self.kbm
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
        self.render.resize(new_width, new_height);
    }

    fn begin_frame(&mut self) {
        use crate::input::{InputManager as _, KBMInput as _};
        self.kbm.tick();
        self.input.tick();
        self.app.update_time();
    }

    fn end_frame(&mut self) {
        self.app.handle_xui_actions();
    }

    fn should_exit(&self) -> bool {
        self.app.is_shutdown()
    }

    // Override the default None — return direct access to our concrete type.
    // This is the only place in the codebase where WindowsRenderManager is
    // accessed concretely from game logic.
    fn render_manager_windows(&mut self) -> Option<&mut WindowsRenderManager> {
        Some(&mut self.render)
    }
}
