use std::collections::VecDeque;
use std::sync::Mutex;
use android_activity::AndroidAppWaker;
use crate::keyboard::{Key, KeyCode, NamedKey, NativeKey};

pub const DEVICE_ID: i32 = 0x4849;

#[derive(Clone, Debug)]
pub enum HostInput {
    MouseMotion { dx: f64, dy: f64 },
    CursorMoved { x: f64, y: f64 },
    MouseButton { button: u8, pressed: bool },
    Wheel { x: f32, y: f32 },
    Text(String),
    Key {
        code: KeyCode,
        pressed: bool,
        text: Option<String>,
    },
}

struct HostInputState {
    enabled: bool,
    waker: Option<AndroidAppWaker>,
    queue: VecDeque<HostInput>,
    menu_capture: bool,
    pointer_grabbed: bool,
}

static STATE: Mutex<HostInputState> = Mutex::new(HostInputState {
    enabled: false,
    waker: None,
    queue: VecDeque::new(),
    menu_capture: false,
    pointer_grabbed: false,
});

pub fn enable(enabled: bool) {
    if let Ok(mut state) = STATE.lock() {
        state.enabled = enabled;
    }
}

pub fn enabled() -> bool {
    STATE.lock().map(|s| s.enabled).unwrap_or(false)
}

pub fn set_waker(waker: AndroidAppWaker) {
    if let Ok(mut state) = STATE.lock() {
        state.waker = Some(waker);
    }
}

pub fn push(input: HostInput) {
    if let Ok(mut state) = STATE.lock() {
        state.queue.push_back(input);
        if let Some(waker) = state.waker.take() {
            waker.wake();
        }
    }
}

pub fn drain() -> impl Iterator<Item = HostInput> {
    let mut queue = VecDeque::new();
    if let Ok(mut state) = STATE.lock() {
        std::mem::swap(&mut queue, &mut state.queue);
    }
    queue.into_iter()
}

pub fn menu_cursor(x: f64, y: f64) {
    push(HostInput::CursorMoved { x, y });
}

pub fn menu_cursor_motion(x: f64, y: f64, _size: (f64, f64)) -> Option<(f64, f64)> {
    let captured = STATE.lock().map(|s| s.menu_capture).unwrap_or(false);
    if captured {
        Some((x, y))
    } else {
        None
    }
}

pub fn set_menu_capture(captured: bool) {
    if let Ok(mut state) = STATE.lock() {
        state.menu_capture = captured;
    }
}

pub fn set_pointer_grabbed(grabbed: bool) {
    if let Ok(mut state) = STATE.lock() {
        state.pointer_grabbed = grabbed;
    }
}

pub fn pointer_grabbed() -> bool {
    STATE.lock().map(|s| s.pointer_grabbed).unwrap_or(false)
}

pub fn gamepads_to_host() -> bool {
    false
}

pub fn logical_key(code: KeyCode, text: Option<&str>) -> Key {
    if let Some(text) = text {
        Key::Character(smol_str::SmolStr::new(text))
    } else {
        match code {
            KeyCode::Enter => Key::Named(NamedKey::Enter),
            KeyCode::Backspace => Key::Named(NamedKey::Backspace),
            KeyCode::Tab => Key::Named(NamedKey::Tab),
            KeyCode::Space => Key::Character(" ".into()),
            _ => Key::Unidentified(NativeKey::Unidentified),
        }
    }
}
