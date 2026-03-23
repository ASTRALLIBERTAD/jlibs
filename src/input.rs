// crates/jlibs/src/input.rs
// Abstract input interfaces — InputManager (controllers) and KBMInput (keyboard/mouse).

pub const XUSER_MAX_COUNT: usize = 4;

// Controller button bitmasks. Mirrors _360_JOY_BUTTON_* in the original.
pub mod buttons {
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

// Mirrors MINECRAFT_ACTION_* and ACTION_MENU_* enums.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Action {
    Jump = 0,
    Forward = 1,
    Backward = 2,
    Left = 3,
    Right = 4,
    LookLeft = 5,
    LookRight = 6,
    LookUp = 7,
    LookDown = 8,
    Use = 9,
    Attack = 10,
    RightScroll = 11,
    LeftScroll = 12,
    Inventory = 13,
    PauseMenu = 14,
    Drop = 15,
    SneakToggle = 16,
    Crafting = 17,
    RenderThirdPerson = 18,
    GameInfo = 19,
    DpadLeft = 20,
    DpadRight = 21,
    DpadUp = 22,
    DpadDown = 23,
    RenderDebug = 24,
    FlyToggle = 25,
    ChangeSkin = 26,
    SpawnCreeper = 27,
    MenuA = 32,
    MenuB = 33,
    MenuX = 34,
    MenuY = 35,
    MenuOk = 36,
    MenuCancel = 37,
    MenuUp = 38,
    MenuDown = 39,
    MenuLeft = 40,
    MenuRight = 41,
    MenuPageUp = 42,
    MenuPageDown = 43,
    MenuRightScroll = 44,
    MenuLeftScroll = 45,
    MenuPauseMenu = 46,
    MenuStickPress = 47,
    MenuOtherStickPress = 48,
}

// Mirrors MAP_STYLE_0 / MAP_STYLE_1 / MAP_STYLE_2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapStyle {
    Style0 = 0,
    Style1 = 1,
    Style2 = 2,
}

// Mirrors KeyboardMouseInput::MOUSE_LEFT etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left = 0,
    Right = 1,
    Middle = 2,
}

// KBMBindings
//
// Rebindable keyboard/mouse action map. Stored as VK codes so they work
// identically across Windows, and will map to platform keycodes on Linux/Android.
// Mirrors the Options keymap that options.txt persists.

#[derive(Debug, Clone)]
pub struct KBMBindings {
    pub forward: u32,
    pub backward: u32,
    pub strafe_left: u32,
    pub strafe_right: u32,
    pub jump: u32,
    pub sneak: u32,
    pub sprint: u32,
    pub attack: u32,   // mouse button — LBUTTON
    pub use_item: u32, // mouse button — RBUTTON
    pub inventory: u32,
    pub drop: u32,
    pub crafting: u32,
    pub crafting_alt: u32,
    pub chat: u32,
    pub pause: u32,
    pub third_person: u32,
    pub debug_overlay: u32,
    // Hotbar slots 1-9 — stored as first slot VK, rest are sequential
    pub hotbar_first: u32,
}

impl Default for KBMBindings {
    fn default() -> Self {
        Self {
            forward: 0x57,       // W
            backward: 0x53,      // S
            strafe_left: 0x41,   // A
            strafe_right: 0x44,  // D
            jump: 0x20,          // SPACE
            sneak: 0xA0,         // LSHIFT
            sprint: 0xA2,        // LCONTROL
            attack: 0x01,        // LBUTTON
            use_item: 0x02,      // RBUTTON
            inventory: 0x45,     // E
            drop: 0x51,          // Q
            crafting: 0x43,      // C
            crafting_alt: 0x58,  // X
            chat: 0x54,          // T
            pause: 0x1B,         // ESCAPE
            third_person: 0x74,  // F5
            debug_overlay: 0x72, // F3
            hotbar_first: 0x31,  // '1'
        }
    }
}
// InputManager trait — controller input
pub trait InputManager {
    fn tick(&mut self);
    fn button_pressed(&self, pad: usize, action: Action) -> bool;
    fn button_down(&self, pad: usize, action: Action) -> bool;
    fn get_stick_lx(&self, pad: usize, raw: bool) -> f32;
    fn get_stick_ly(&self, pad: usize, raw: bool) -> f32;
    fn get_stick_rx(&self, pad: usize, raw: bool) -> f32;
    fn get_stick_ry(&self, pad: usize, raw: bool) -> f32;
    fn get_value(&self, pad: usize, action: Action, raw: bool) -> f32;
    fn is_pad_connected(&self, pad: usize) -> bool;
    fn set_joypad_map(&mut self, style: MapStyle, action: Action, buttons: u32);
    fn get_joypad_map(&self, style: MapStyle, action: Action) -> u32;
    fn set_joypad_map_val(&mut self, pad: usize, style: MapStyle);
    fn get_joypad_map_val(&self, pad: usize) -> MapStyle;

    // Rebinding persistence — called by Options load/save
    fn serialize_bindings(&self) -> Vec<(MapStyle, Action, u32)>;
    fn deserialize_bindings(&mut self, bindings: &[(MapStyle, Action, u32)]);
}

// KBMInput trait — keyboard + mouse input
pub trait KBMInput {
    fn tick(&mut self);

    // Focus / cursor state
    fn is_window_focused(&self) -> bool;
    fn set_window_focused(&mut self, focused: bool);
    fn is_mouse_grabbed(&self) -> bool;
    fn set_mouse_grabbed(&mut self, grabbed: bool);
    fn is_kbm_active(&self) -> bool;
    fn set_kbm_active(&mut self, active: bool);
    fn is_screen_cursor_hidden(&self) -> bool;
    fn set_cursor_hidden_for_ui(&mut self, hidden: bool);

    // Raw event ingestion — fed from WndProc / winit events
    fn on_key_down(&mut self, vk: u32);
    fn on_key_up(&mut self, vk: u32);
    fn on_char(&mut self, ch: char);
    fn on_mouse_button_down(&mut self, button: MouseButton);
    fn on_mouse_button_up(&mut self, button: MouseButton);
    fn on_mouse_move(&mut self, x: i32, y: i32);
    fn on_mouse_wheel(&mut self, delta: i32);
    fn on_raw_mouse_delta(&mut self, dx: i32, dy: i32);

    // State queries
    fn is_key_pressed(&self, vk: u32) -> bool; // edge triggered
    fn is_key_down(&self, vk: u32) -> bool; // level triggered
    fn is_mouse_button_pressed(&self, button: MouseButton) -> bool;
    fn is_mouse_button_down(&self, button: MouseButton) -> bool;
    fn get_mouse_wheel(&self) -> i32;
    fn consume_mouse_delta(&mut self) -> (f32, f32);
    fn has_any_input(&self) -> bool;
    fn clear_all_state(&mut self);
    fn clear_char_buffer(&mut self);

    // Rebinding — read/write the current KBMBindings
    fn bindings(&self) -> &KBMBindings;
    fn bindings_mut(&mut self) -> &mut KBMBindings;
}
