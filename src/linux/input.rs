// crates/jlibs/src/windows/input.rs
// Windows implementations of InputManager (XInput) and KBMInput (keyboard/mouse).

use crate::input::{
    Action, InputManager, KBMBindings, KBMInput, MapStyle, MouseButton, XUSER_MAX_COUNT,
};

use gilrs::XInput;

use rusty_xinput::XInputHandle;
use winit::keyboard::{KeyCode, PhysicalKey};

// Linux key codes. Mirrors VK_* defines used in WndProc.
pub mod key {
    pub const BTN_LEFT: u32 = 0x110;
    pub const BTN_RIGHT: u32 = 0x111;
    pub const BTN_BACK: u32 = 0x116;
    pub const TAB: u32 = 15;
    pub const RETURN: u32 = 28; // Enter Key
    pub const SHIFT: u32 = 42; // KEY_LEFTSHIFT (Generic)
    pub const CONTROL: u32 = 29; // KEY_LEFTCTRL (Generic)
    pub const MENU: u32 = 139;
    pub const ESCAPE: u32 = 1;
    pub const SPACE: u32 = 57;
    pub const LEFT: u32 = 105;
    pub const UP: u32 = 103;
    pub const RIGHT: u32 = 106;
    pub const DOWN: u32 = 108;
    pub const KEY_0: u32 = 11;
    pub const KEY_9: u32 = 10;
    pub const A: u32 = 30;
    pub const B: u32 = 48;
    pub const C: u32 = 46;
    pub const D: u32 = 32;
    pub const E: u32 = 18;
    pub const F: u32 = 33;
    pub const G: u32 = 34;
    pub const H: u32 = 35;
    pub const I: u32 = 23;
    pub const J: u32 = 36;
    pub const K: u32 = 37;
    pub const L: u32 = 38;
    pub const M: u32 = 50;
    pub const N: u32 = 49;
    pub const O: u32 = 24;
    pub const P: u32 = 25;
    pub const Q: u32 = 16;
    pub const R: u32 = 19;
    pub const S: u32 = 31;
    pub const T: u32 = 20;
    pub const U: u32 = 22;
    pub const V: u32 = 47;
    pub const W: u32 = 14;
    pub const X: u32 = 25;
    pub const Y: u32 = 21;
    pub const Z: u32 = 24;
    pub const LSHIFT: u32 = 42;
    pub const RSHIFT: u32 = 54;
    pub const LCONTROL: u32 = 29; // LEFTCTRL
    pub const RCONTROL: u32 = 97; // RIGHTCTRL
    pub const LMENU: u32 = 56; // Left Alt
    pub const RMENU: u32 = 100; // Right Alt
    pub const F1: u32 = 59;
    pub const F2: u32 = 60;
    pub const F3: u32 = 61;
    pub const F4: u32 = 62;
    pub const F5: u32 = 63;
    pub const F6: u32 = 64;
    pub const F7: u32 = 65;
    pub const F8: u32 = 66;
    pub const F9: u32 = 67;
    pub const F10: u32 = 68;
    pub const F11: u32 = 87;
    pub const F12: u32 = 88;
}

// Maps winit PhysicalKey to Linux key. Mirrors WndProc WM_KEYDOWN translation.
pub fn physical_key_to_vk(key: &PhysicalKey) -> Option<u32> {
    let PhysicalKey::Code(code) = key else {
        return None;
    };
    let v = match code {
        KeyCode::Backspace => key::BACK,
        KeyCode::Tab => key::TAB,
        KeyCode::Enter => key::RETURN,
        KeyCode::ShiftLeft => key::LSHIFT,
        KeyCode::ShiftRight => key::RSHIFT,
        KeyCode::ControlLeft => key::LCONTROL,
        KeyCode::ControlRight => key::RCONTROL,
        KeyCode::AltLeft => key::LMENU,
        KeyCode::AltRight => key::RMENU,
        KeyCode::Escape => key::ESCAPE,
        KeyCode::Space => key::SPACE,
        KeyCode::ArrowLeft => key::LEFT,
        KeyCode::ArrowUp => key::UP,
        KeyCode::ArrowRight => key::RIGHT,
        KeyCode::ArrowDown => key::DOWN,
        KeyCode::Digit0 => key::KEY_0,
        KeyCode::Digit1 => key::KEY_0 - 9,
        KeyCode::Digit2 => key::KEY_0 - 8,
        KeyCode::Digit3 => key::KEY_0 - 7,
        KeyCode::Digit4 => key::KEY_0 - 6,
        KeyCode::Digit5 => key::KEY_0 - 5,
        KeyCode::Digit6 => key::KEY_0 - 4,
        KeyCode::Digit7 => key::KEY_0 - 3,
        KeyCode::Digit8 => key::KEY_0 - 2,
        KeyCode::Digit9 => key::KEY_9,
        KeyCode::KeyA => key::A,
        KeyCode::KeyB => key::B,
        KeyCode::KeyC => key::C,
        KeyCode::KeyD => key::D,
        KeyCode::KeyE => key::E,
        KeyCode::KeyF => key::F,
        KeyCode::KeyG => key::G,
        KeyCode::KeyH => key::H,
        KeyCode::KeyI => key::I,
        KeyCode::KeyJ => key::J,
        KeyCode::KeyK => key::K,
        KeyCode::KeyL => key::L,
        KeyCode::KeyM => key::M,
        KeyCode::KeyN => key::N,
        KeyCode::KeyO => key::O,
        KeyCode::KeyP => key::P,
        KeyCode::KeyQ => key::Q,
        KeyCode::KeyR => key::R,
        KeyCode::KeyS => key::S,
        KeyCode::KeyT => key::T,
        KeyCode::KeyU => key::U,
        KeyCode::KeyV => key::V,
        KeyCode::KeyW => key::W,
        KeyCode::KeyX => key::X,
        KeyCode::KeyY => key::Y,
        KeyCode::KeyZ => key::Z,
        KeyCode::F1 => key::F1,
        KeyCode::F2 => key::F2,
        KeyCode::F3 => key::F3,
        KeyCode::F4 => key::F4,
        KeyCode::F5 => key::F5,
        KeyCode::F6 => key::F6,
        KeyCode::F7 => key::F7,
        KeyCode::F8 => key::F8,
        KeyCode::F9 => key::F9,
        KeyCode::F10 => key::F10,
        KeyCode::F11 => key::F11,
        KeyCode::F12 => key::F12,
        _ => return None,
    };
    Some(v)
}

// KeyState — per-frame edge detection for 256 VK slots.
pub struct KeyState {
    cur: [bool; 256],
    prev: [bool; 256],
    pressed: [bool; 256], // rose this frame
}

impl Default for KeyState {
    fn default() -> Self {
        Self {
            cur: [false; 256],
            prev: [false; 256],
            pressed: [false; 256],
        }
    }
}

impl KeyState {
    pub fn advance(&mut self) {
        for i in 0..256 {
            self.pressed[i] = self.cur[i] && !self.prev[i];
            self.prev[i] = self.cur[i];
        }
    }
}

// WindowsKBMInput
pub struct LinuxKBMInput {
    pub key_state: KeyState,
    mouse_cur: [bool; 3],
    mouse_prev: [bool; 3],
    mouse_pressed: [bool; 3],
    mouse_x: i32,
    mouse_y: i32,
    raw_dx: f32,
    raw_dy: f32,
    mouse_wheel: i32,
    pub window_focused: bool,
    pub mouse_grabbed: bool,
    pub kbm_active: bool,
    screen_cursor_hidden: bool,
    pub char_buffer: Vec<char>,
    pub bindings: KBMBindings,
}

impl Default for LinuxKBMInput {
    fn default() -> Self {
        Self::new()
    }
}

impl LinuxKBMInput {
    pub fn new() -> Self {
        Self {
            key_state: KeyState::default(),
            mouse_cur: [false; 3],
            mouse_prev: [false; 3],
            mouse_pressed: [false; 3],
            mouse_x: 0,
            mouse_y: 0,
            raw_dx: 0.0,
            raw_dy: 0.0,
            mouse_wheel: 0,
            window_focused: false,
            mouse_grabbed: false,
            kbm_active: true,
            screen_cursor_hidden: false,
            char_buffer: Vec::new(),
            bindings: KBMBindings::default(),
        }
    }
}

impl KBMInput for LinuxKBMInput {
    fn tick(&mut self) {
        self.key_state.advance();
        for i in 0..3 {
            self.mouse_pressed[i] = self.mouse_cur[i] && !self.mouse_prev[i];
            self.mouse_prev[i] = self.mouse_cur[i];
        }
        self.mouse_wheel = 0;
    }

    fn is_window_focused(&self) -> bool {
        self.window_focused
    }

    fn set_window_focused(&mut self, focused: bool) {
        self.window_focused = focused;
        if !focused {
            self.clear_all_state();
            if self.mouse_grabbed {
                self.set_mouse_grabbed(false);
            }
        }
    }

    fn is_mouse_grabbed(&self) -> bool {
        self.mouse_grabbed
    }

    fn set_mouse_grabbed(&mut self, grabbed: bool) {
        self.mouse_grabbed = grabbed;
        // Cursor clip/show is handled in main.rs via winit window methods.
    }

    fn is_kbm_active(&self) -> bool {
        self.kbm_active
    }
    fn set_kbm_active(&mut self, active: bool) {
        self.kbm_active = active;
    }
    fn is_screen_cursor_hidden(&self) -> bool {
        self.screen_cursor_hidden
    }
    fn set_cursor_hidden_for_ui(&mut self, hidden: bool) {
        self.screen_cursor_hidden = hidden;
    }

    fn on_key_down(&mut self, vk: u32) {
        if (vk as usize) < 256 {
            self.key_state.cur[vk as usize] = true;
        }
    }

    fn on_key_up(&mut self, vk: u32) {
        if (vk as usize) < 256 {
            self.key_state.cur[vk as usize] = false;
        }
    }

    fn on_char(&mut self, ch: char) {
        self.char_buffer.push(ch);
    }

    fn on_mouse_button_down(&mut self, button: MouseButton) {
        self.mouse_cur[button as usize] = true;
    }

    fn on_mouse_button_up(&mut self, button: MouseButton) {
        self.mouse_cur[button as usize] = false;
    }

    fn on_mouse_move(&mut self, x: i32, y: i32) {
        self.mouse_x = x;
        self.mouse_y = y;
    }

    fn on_mouse_wheel(&mut self, delta: i32) {
        // Normalise Win32 WHEEL_DELTA (120 per notch) to +1 / -1.
        if delta > 0 {
            self.mouse_wheel = 1;
        } else if delta < 0 {
            self.mouse_wheel = -1;
        }
    }

    fn on_raw_mouse_delta(&mut self, dx: i32, dy: i32) {
        self.raw_dx += dx as f32;
        self.raw_dy += dy as f32;
    }

    fn is_key_pressed(&self, vk: u32) -> bool {
        (vk as usize) < 256 && self.key_state.pressed[vk as usize]
    }

    fn is_key_down(&self, vk: u32) -> bool {
        (vk as usize) < 256 && self.key_state.cur[vk as usize]
    }

    fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
        self.mouse_pressed[button as usize]
    }

    fn is_mouse_button_down(&self, button: MouseButton) -> bool {
        self.mouse_cur[button as usize]
    }

    fn get_mouse_wheel(&self) -> i32 {
        self.mouse_wheel
    }

    fn consume_mouse_delta(&mut self) -> (f32, f32) {
        let d = (self.raw_dx, self.raw_dy);
        self.raw_dx = 0.0;
        self.raw_dy = 0.0;
        d
    }

    fn has_any_input(&self) -> bool {
        self.key_state.cur.iter().any(|&k| k)
            || self.mouse_cur.iter().any(|&b| b)
            || self.mouse_wheel != 0
            || self.raw_dx != 0.0
            || self.raw_dy != 0.0
    }

    fn clear_all_state(&mut self) {
        self.key_state = KeyState::default();
        self.mouse_cur = [false; 3];
        self.mouse_prev = [false; 3];
        self.mouse_pressed = [false; 3];
        self.raw_dx = 0.0;
        self.raw_dy = 0.0;
        self.mouse_wheel = 0;
    }

    fn clear_char_buffer(&mut self) {
        self.char_buffer.clear();
    }

    fn bindings(&self) -> &KBMBindings {
        &self.bindings
    }
    fn bindings_mut(&mut self) -> &mut KBMBindings {
        &mut self.bindings
    }
}

// ---------------------------------------------------------------------------
// XInput controller state — one slot per pad.
// ---------------------------------------------------------------------------
struct PadState {
    connected: bool,
    buttons_cur: u32,
    buttons_prev: u32,
    lx: f32,
    ly: f32,
    rx: f32,
    ry: f32,
    lt: f32,
    rt: f32,
}

impl PadState {
    fn new() -> Self {
        Self {
            connected: false,
            buttons_cur: 0,
            buttons_prev: 0,
            lx: 0.0,
            ly: 0.0,
            rx: 0.0,
            ry: 0.0,
            lt: 0.0,
            rt: 0.0,
        }
    }

    fn pressed(&self, mask: u32) -> bool {
        (self.buttons_cur & mask) != 0 && (self.buttons_prev & mask) == 0
    }

    fn down(&self, mask: u32) -> bool {
        (self.buttons_cur & mask) != 0
    }
}

// Internal XInput button bitmasks from xinput.h.
mod xi {
    pub const DPAD_UP: u16 = 0x0001;
    pub const DPAD_DOWN: u16 = 0x0002;
    pub const DPAD_LEFT: u16 = 0x0004;
    pub const DPAD_RIGHT: u16 = 0x0008;
    pub const START: u16 = 0x0010;
    pub const BACK: u16 = 0x0020;
    pub const LEFT_THUMB: u16 = 0x0040;
    pub const RIGHT_THUMB: u16 = 0x0080;
    pub const LEFT_SHOULDER: u16 = 0x0100;
    pub const RIGHT_SHOULDER: u16 = 0x0200;
    pub const A: u16 = 0x1000;
    pub const B: u16 = 0x2000;
    pub const X: u16 = 0x4000;
    pub const Y: u16 = 0x8000;
}

// Our internal button bitmask layout — mirrors jlibs::input::buttons.
mod mask {
    pub const A: u32 = 1 << 0;
    pub const B: u32 = 1 << 1;
    pub const X: u32 = 1 << 2;
    pub const Y: u32 = 1 << 3;
    pub const LB: u32 = 1 << 4;
    pub const RB: u32 = 1 << 5;
    pub const LT: u32 = 1 << 6;
    pub const RT: u32 = 1 << 7;
    pub const START: u32 = 1 << 8;
    pub const BACK: u32 = 1 << 9;
    pub const LTHUMB: u32 = 1 << 10;
    pub const RTHUMB: u32 = 1 << 11;
    pub const DPAD_UP: u32 = 1 << 12;
    pub const DPAD_DOWN: u32 = 1 << 13;
    pub const DPAD_LEFT: u32 = 1 << 14;
    pub const DPAD_RIGHT: u32 = 1 << 15;
    pub const LSTICK_UP: u32 = 1 << 16;
    pub const LSTICK_DOWN: u32 = 1 << 17;
    pub const LSTICK_LEFT: u32 = 1 << 18;
    pub const LSTICK_RIGHT: u32 = 1 << 19;
    pub const RSTICK_UP: u32 = 1 << 20;
    pub const RSTICK_DOWN: u32 = 1 << 21;
    pub const RSTICK_LEFT: u32 = 1 << 22;
    pub const RSTICK_RIGHT: u32 = 1 << 23;
}

const STICK_THRESHOLD: f32 = 0.5;

// ---------------------------------------------------------------------------
// WindowsInputManager
// ---------------------------------------------------------------------------
pub struct WindowsInputManager {
    xinput: XInputHandle,
    pads: [PadState; XUSER_MAX_COUNT],
    joypad_maps: Vec<Vec<u32>>, // [style][action] = button mask
    map_val: [MapStyle; XUSER_MAX_COUNT],
    poll_frame: u64,
}

impl Default for WindowsInputManager {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsInputManager {
    pub fn new() -> Self {
        let num_actions = 64;
        Self {
            xinput: XInputHandle::load_default().expect("Failed to load XInput"),
            pads: [
                PadState::new(),
                PadState::new(),
                PadState::new(),
                PadState::new(),
            ],
            joypad_maps: vec![vec![0u32; num_actions]; 3],
            map_val: [MapStyle::Style0; XUSER_MAX_COUNT],
            poll_frame: 0,
        }
    }

    fn build_button_mask(state: &rusty_xinput::XInputState) -> u32 {
        let g = &state.raw.Gamepad;
        let b = g.wButtons;
        let lt = g.bLeftTrigger as f32 / 255.0;
        let rt = g.bRightTrigger as f32 / 255.0;
        let lx = g.sThumbLX as f32 / 32767.0;
        let ly = g.sThumbLY as f32 / 32767.0;
        let rx = g.sThumbRX as f32 / 32767.0;
        let ry = g.sThumbRY as f32 / 32767.0;

        let mut m = 0u32;
        if b & xi::A != 0 {
            m |= mask::A;
        }
        if b & xi::B != 0 {
            m |= mask::B;
        }
        if b & xi::X != 0 {
            m |= mask::X;
        }
        if b & xi::Y != 0 {
            m |= mask::Y;
        }
        if b & xi::LEFT_SHOULDER != 0 {
            m |= mask::LB;
        }
        if b & xi::RIGHT_SHOULDER != 0 {
            m |= mask::RB;
        }
        if b & xi::START != 0 {
            m |= mask::START;
        }
        if b & xi::BACK != 0 {
            m |= mask::BACK;
        }
        if b & xi::LEFT_THUMB != 0 {
            m |= mask::LTHUMB;
        }
        if b & xi::RIGHT_THUMB != 0 {
            m |= mask::RTHUMB;
        }
        if b & xi::DPAD_UP != 0 {
            m |= mask::DPAD_UP;
        }
        if b & xi::DPAD_DOWN != 0 {
            m |= mask::DPAD_DOWN;
        }
        if b & xi::DPAD_LEFT != 0 {
            m |= mask::DPAD_LEFT;
        }
        if b & xi::DPAD_RIGHT != 0 {
            m |= mask::DPAD_RIGHT;
        }
        if lt > 0.5 {
            m |= mask::LT;
        }
        if rt > 0.5 {
            m |= mask::RT;
        }
        if ly > STICK_THRESHOLD {
            m |= mask::LSTICK_UP;
        }
        if ly < -STICK_THRESHOLD {
            m |= mask::LSTICK_DOWN;
        }
        if lx < -STICK_THRESHOLD {
            m |= mask::LSTICK_LEFT;
        }
        if lx > STICK_THRESHOLD {
            m |= mask::LSTICK_RIGHT;
        }
        if ry > STICK_THRESHOLD {
            m |= mask::RSTICK_UP;
        }
        if ry < -STICK_THRESHOLD {
            m |= mask::RSTICK_DOWN;
        }
        if rx < -STICK_THRESHOLD {
            m |= mask::RSTICK_LEFT;
        }
        if rx > STICK_THRESHOLD {
            m |= mask::RSTICK_RIGHT;
        }
        m
    }

    fn action_mask(&self, pad: usize, action: Action) -> u32 {
        let s = self.map_val[pad] as usize;
        let a = action as usize;
        if s < self.joypad_maps.len() && a < self.joypad_maps[s].len() {
            self.joypad_maps[s][a]
        } else {
            0
        }
    }
}

impl InputManager for WindowsInputManager {
    fn tick(&mut self) {
        self.poll_frame += 1;
        for i in 0..XUSER_MAX_COUNT {
            self.pads[i].buttons_prev = self.pads[i].buttons_cur;

            // Skip disconnected slots most frames to avoid XInput timeout overhead.
            if !self.pads[i].connected && (self.poll_frame % 60 != i as u64) {
                self.pads[i].buttons_cur = 0;
                continue;
            }

            match self.xinput.get_state(i as u32) {
                Ok(state) => {
                    let g = &state.raw.Gamepad;
                    self.pads[i].connected = true;
                    self.pads[i].buttons_cur = Self::build_button_mask(&state);
                    self.pads[i].lx = g.sThumbLX as f32 / 32767.0;
                    self.pads[i].ly = g.sThumbLY as f32 / 32767.0;
                    self.pads[i].rx = g.sThumbRX as f32 / 32767.0;
                    self.pads[i].ry = g.sThumbRY as f32 / 32767.0;
                    self.pads[i].lt = g.bLeftTrigger as f32 / 255.0;
                    self.pads[i].rt = g.bRightTrigger as f32 / 255.0;
                }
                Err(_) => {
                    self.pads[i].connected = false;
                    self.pads[i].buttons_cur = 0;
                    self.pads[i].lx = 0.0;
                    self.pads[i].ly = 0.0;
                    self.pads[i].rx = 0.0;
                    self.pads[i].ry = 0.0;
                    self.pads[i].lt = 0.0;
                    self.pads[i].rt = 0.0;
                }
            }
        }
    }

    fn button_pressed(&self, pad: usize, action: Action) -> bool {
        if pad >= XUSER_MAX_COUNT {
            return false;
        }
        self.pads[pad].pressed(self.action_mask(pad, action))
    }

    fn button_down(&self, pad: usize, action: Action) -> bool {
        if pad >= XUSER_MAX_COUNT {
            return false;
        }
        self.pads[pad].down(self.action_mask(pad, action))
    }

    fn get_stick_lx(&self, pad: usize, _raw: bool) -> f32 {
        if pad < XUSER_MAX_COUNT {
            self.pads[pad].lx
        } else {
            0.0
        }
    }
    fn get_stick_ly(&self, pad: usize, _raw: bool) -> f32 {
        if pad < XUSER_MAX_COUNT {
            self.pads[pad].ly
        } else {
            0.0
        }
    }
    fn get_stick_rx(&self, pad: usize, _raw: bool) -> f32 {
        if pad < XUSER_MAX_COUNT {
            self.pads[pad].rx
        } else {
            0.0
        }
    }
    fn get_stick_ry(&self, pad: usize, _raw: bool) -> f32 {
        if pad < XUSER_MAX_COUNT {
            self.pads[pad].ry
        } else {
            0.0
        }
    }

    fn get_value(&self, pad: usize, action: Action, _raw: bool) -> f32 {
        if pad >= XUSER_MAX_COUNT {
            return 0.0;
        }
        match action {
            Action::Use => self.pads[pad].lt,
            Action::Attack => self.pads[pad].rt,
            _ => {
                if self.button_down(pad, action) {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    fn is_pad_connected(&self, pad: usize) -> bool {
        pad < XUSER_MAX_COUNT && self.pads[pad].connected
    }

    fn set_joypad_map(&mut self, style: MapStyle, action: Action, buttons: u32) {
        let s = style as usize;
        let a = action as usize;
        if s < self.joypad_maps.len() && a < self.joypad_maps[s].len() {
            self.joypad_maps[s][a] = buttons;
        }
    }

    fn get_joypad_map(&self, style: MapStyle, action: Action) -> u32 {
        let s = style as usize;
        let a = action as usize;
        if s < self.joypad_maps.len() && a < self.joypad_maps[s].len() {
            self.joypad_maps[s][a]
        } else {
            0
        }
    }

    fn set_joypad_map_val(&mut self, pad: usize, style: MapStyle) {
        if pad < XUSER_MAX_COUNT {
            self.map_val[pad] = style;
        }
    }

    fn get_joypad_map_val(&self, pad: usize) -> MapStyle {
        if pad < XUSER_MAX_COUNT {
            self.map_val[pad]
        } else {
            MapStyle::Style0
        }
    }

    fn serialize_bindings(&self) -> Vec<(MapStyle, Action, u32)> {
        // Collect all non-zero entries from the joypad_maps table.
        let styles = [MapStyle::Style0, MapStyle::Style1, MapStyle::Style2];
        let mut out = Vec::new();
        for style in styles {
            for a in 0..self.joypad_maps[style as usize].len() {
                let v = self.joypad_maps[style as usize][a];
                if v != 0 {
                    // Safe to transmute only if action variants cover 0..len.
                    // For now skip unknown action indices.
                    if let Some(action) = action_from_u32(a as u32) {
                        out.push((style, action, v));
                    }
                }
            }
        }
        out
    }

    fn deserialize_bindings(&mut self, bindings: &[(MapStyle, Action, u32)]) {
        for &(style, action, buttons) in bindings {
            self.set_joypad_map(style, action, buttons);
        }
    }
}

// Helper: convert raw u32 back to Action. Returns None for unknown values.
fn action_from_u32(v: u32) -> Option<Action> {
    match v {
        0 => Some(Action::Jump),
        1 => Some(Action::Forward),
        2 => Some(Action::Backward),
        3 => Some(Action::Left),
        4 => Some(Action::Right),
        5 => Some(Action::LookLeft),
        6 => Some(Action::LookRight),
        7 => Some(Action::LookUp),
        8 => Some(Action::LookDown),
        9 => Some(Action::Use),
        10 => Some(Action::Attack),
        11 => Some(Action::RightScroll),
        12 => Some(Action::LeftScroll),
        13 => Some(Action::Inventory),
        14 => Some(Action::PauseMenu),
        15 => Some(Action::Drop),
        16 => Some(Action::SneakToggle),
        17 => Some(Action::Crafting),
        18 => Some(Action::RenderThirdPerson),
        19 => Some(Action::GameInfo),
        20 => Some(Action::DpadLeft),
        21 => Some(Action::DpadRight),
        22 => Some(Action::DpadUp),
        23 => Some(Action::DpadDown),
        24 => Some(Action::RenderDebug),
        25 => Some(Action::FlyToggle),
        26 => Some(Action::ChangeSkin),
        27 => Some(Action::SpawnCreeper),
        32 => Some(Action::MenuA),
        33 => Some(Action::MenuB),
        34 => Some(Action::MenuX),
        35 => Some(Action::MenuY),
        36 => Some(Action::MenuOk),
        37 => Some(Action::MenuCancel),
        38 => Some(Action::MenuUp),
        39 => Some(Action::MenuDown),
        40 => Some(Action::MenuLeft),
        41 => Some(Action::MenuRight),
        42 => Some(Action::MenuPageUp),
        43 => Some(Action::MenuPageDown),
        44 => Some(Action::MenuRightScroll),
        45 => Some(Action::MenuLeftScroll),
        46 => Some(Action::MenuPauseMenu),
        47 => Some(Action::MenuStickPress),
        48 => Some(Action::MenuOtherStickPress),
        _ => None,
    }
}
