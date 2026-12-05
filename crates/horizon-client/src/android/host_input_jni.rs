use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jfloat, jint, jlong, jstring};
use jni::JNIEnv;
use std::option::Option::{None};
use std::result::Result::{Ok};
use std::string::String;
use winit::keyboard::KeyCode;
use winit::platform::android::host_input;

fn glfw_to_keycode(key: i32) -> KeyCode {
    match key {
        32 => KeyCode::Space,
        39 => KeyCode::Quote,
        44 => KeyCode::Comma,
        45 => KeyCode::Minus,
        46 => KeyCode::Period,
        47 => KeyCode::Slash,
        48 => KeyCode::Digit0,
        49 => KeyCode::Digit1,
        50 => KeyCode::Digit2,
        51 => KeyCode::Digit3,
        52 => KeyCode::Digit4,
        53 => KeyCode::Digit5,
        54 => KeyCode::Digit6,
        55 => KeyCode::Digit7,
        56 => KeyCode::Digit8,
        57 => KeyCode::Digit9,
        59 => KeyCode::Semicolon,
        61 => KeyCode::Equal,
        65 => KeyCode::KeyA,
        66 => KeyCode::KeyB,
        67 => KeyCode::KeyC,
        68 => KeyCode::KeyD,
        69 => KeyCode::KeyE,
        70 => KeyCode::KeyF,
        71 => KeyCode::KeyG,
        72 => KeyCode::KeyH,
        73 => KeyCode::KeyI,
        74 => KeyCode::KeyJ,
        75 => KeyCode::KeyK,
        76 => KeyCode::KeyL,
        77 => KeyCode::KeyM,
        78 => KeyCode::KeyN,
        79 => KeyCode::KeyO,
        80 => KeyCode::KeyP,
        81 => KeyCode::KeyQ,
        82 => KeyCode::KeyR,
        83 => KeyCode::KeyS,
        84 => KeyCode::KeyT,
        85 => KeyCode::KeyU,
        86 => KeyCode::KeyV,
        87 => KeyCode::KeyW,
        88 => KeyCode::KeyX,
        89 => KeyCode::KeyY,
        90 => KeyCode::KeyZ,
        91 => KeyCode::BracketLeft,
        92 => KeyCode::Backslash,
        93 => KeyCode::BracketRight,
        96 => KeyCode::Backquote,
        256 => KeyCode::Escape,
        257 => KeyCode::Enter,
        258 => KeyCode::Tab,
        259 => KeyCode::Backspace,
        260 => KeyCode::Insert,
        261 => KeyCode::Delete,
        262 => KeyCode::ArrowRight,
        263 => KeyCode::ArrowLeft,
        264 => KeyCode::ArrowDown,
        265 => KeyCode::ArrowUp,
        266 => KeyCode::PageUp,
        267 => KeyCode::PageDown,
        268 => KeyCode::Home,
        269 => KeyCode::End,
        280 => KeyCode::CapsLock,
        281 => KeyCode::ScrollLock,
        282 => KeyCode::NumLock,
        283 => KeyCode::PrintScreen,
        284 => KeyCode::Pause,
        290 => KeyCode::F1,
        291 => KeyCode::F2,
        292 => KeyCode::F3,
        293 => KeyCode::F4,
        294 => KeyCode::F5,
        295 => KeyCode::F6,
        296 => KeyCode::F7,
        297 => KeyCode::F8,
        298 => KeyCode::F9,
        299 => KeyCode::F10,
        300 => KeyCode::F11,
        301 => KeyCode::F12,
        320 => KeyCode::Numpad0,
        321 => KeyCode::Numpad1,
        322 => KeyCode::Numpad2,
        323 => KeyCode::Numpad3,
        324 => KeyCode::Numpad4,
        325 => KeyCode::Numpad5,
        326 => KeyCode::Numpad6,
        327 => KeyCode::Numpad7,
        328 => KeyCode::Numpad8,
        329 => KeyCode::Numpad9,
        330 => KeyCode::NumpadDecimal,
        331 => KeyCode::NumpadDivide,
        332 => KeyCode::NumpadMultiply,
        333 => KeyCode::NumpadSubtract,
        334 => KeyCode::NumpadAdd,
        335 => KeyCode::NumpadEnter,
        336 => KeyCode::NumpadEqual,
        340 => KeyCode::ShiftLeft,
        341 => KeyCode::ControlLeft,
        342 => KeyCode::AltLeft,
        343 => KeyCode::SuperLeft,
        344 => KeyCode::ShiftRight,
        345 => KeyCode::ControlRight,
        346 => KeyCode::AltRight,
        347 => KeyCode::SuperRight,
        _ => KeyCode::Fn,
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeKey(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    glfw_key: jint,
    pressed: jboolean,
) {
    let code = glfw_to_keycode(glfw_key);
    host_input::push(host_input::HostInput::Key {
        code,
        pressed: pressed != 0,
        text: None,
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeText(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    text: JString<'_>,
) {
    if let Ok(input_text) = env.get_string(&text) {
        let string: String = input_text.into();
        if !string.is_empty() {
            host_input::push(host_input::HostInput::Text(string));
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeCursor(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    x: jfloat,
    y: jfloat,
) {
    host_input::push(host_input::HostInput::CursorMoved {
        x: x as f64,
        y: y as f64,
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeCursorSilently(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    x: jfloat,
    y: jfloat,
) {
    host_input::menu_cursor(x as f64, y as f64);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeMouseButton(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    glfw_button: jint,
    pressed: jboolean,
) {
    host_input::push(host_input::HostInput::MouseButton {
        button: glfw_button as u8,
        pressed: pressed != 0,
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeScroll(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    x: jfloat,
    y: jfloat,
) {
    host_input::push(host_input::HostInput::Wheel {
        x: x as f32,
        y: y as f32,
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeMouseMotion(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    dx: jfloat,
    dy: jfloat,
) {
    host_input::push(host_input::HostInput::MouseMotion {
        dx: dx as f64,
        dy: dy as f64,
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeIsGrabbed(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jboolean {
    if host_input::pointer_grabbed() { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeIsKeybindCaptureActive(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jboolean {
    0
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeSetMenuMouseCapture(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    enabled: jboolean,
    _x: jfloat,
    _y: jfloat,
) {
    host_input::set_menu_capture(enabled != 0);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeMenuCursor(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jlong {
    -1
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeSetMouseScale(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    _scale: jfloat,
) {
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeSetMenuMouseScale(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    _scale: jfloat,
) {
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeSetMenuMouseClicksToHost(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    _enabled: jboolean,
) {
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeSetKeyRepeat(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    _enabled: jboolean,
) {
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeTakeMenuMouseButton(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jint {
    -1
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeSetImeViewportBottomInset(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    _bottom_inset_px: jint,
) {
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeFps(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jint {
    super::host_handoff::current_fps() as jint
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeCursorShape(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jint {
    super::host_handoff::current_cursor() as jint
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeGraphicsInfo(
    env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jstring {
    if let Ok(s) = env.new_string("Horizon Vulkan/WGPU Engine") {
        s.into_raw()
    } else {
        std::ptr::null_mut()
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeRendererState(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jint {
    1
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInput_nativeVulkanDriverState(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jint {
    1
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonActivity_nativeGrabStateChanged(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    grabbing: jboolean,
) {
    winit::platform::android::host_input::set_pointer_grabbed(grabbing != 0);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonActivity_nativeText(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    text: JString<'_>,
) {
    if let Ok(input_text) = env.get_string(&text) {
        let string: String = input_text.into();
        if !string.is_empty() {
            winit::platform::android::host_input::push(
                winit::platform::android::host_input::HostInput::Text(string)
            );
        }
    }
}


