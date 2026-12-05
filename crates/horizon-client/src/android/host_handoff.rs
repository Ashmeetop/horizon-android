use std::path::{PathBuf};
use std::option::Option::{self, None, Some};
use std::vec::Vec;
use std::string::{String, ToString};

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostRenderer {
    Vulkan,
    VulkanBatching,
    OpenGl,
}

#[derive(Clone, Debug)]
pub struct AccountInfo {
    pub name: String,
    pub uuid: String,
    pub token: String,
    pub account_type: String, // "local" or "microsoft"
    pub skin_path: Option<PathBuf>,
    pub cape_path: Option<PathBuf>,
}

pub struct HostHandoff {
    pub host_controls: bool,
    pub renderer: Option<HostRenderer>,
    pub autoplay: bool,
    pub account: Option<AccountInfo>,
}

impl HostHandoff {
    pub fn embedded(&self) -> bool {
        false
    }
    pub fn engine_home(&self, internal_data_path: Option<PathBuf>) -> Option<PathBuf> {
        std::env::var_os("HYPER_HORIZON_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .or(internal_data_path)
    }
    pub fn game_home(&self, f: impl FnOnce() -> PathBuf) -> PathBuf {
        f()
    }
    pub fn quick_play_arguments(&self) -> Vec<String> {
        Vec::new()
    }
    pub fn documents_authority(&self, _package: &str) -> String {
        String::new()
    }
}

pub fn get() -> HostHandoff {
    let name = std::env::var("HYPER_HORIZON_ACCOUNT_NAME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            crate::account::Accounts::load()
                .selected()
                .map(|a| a.name.clone())
                .unwrap_or_else(|| "Player".to_string())
        });
    let uuid = std::env::var("HYPER_HORIZON_ACCOUNT_UUID").unwrap_or_else(|_| "00000000-0000-0000-0000-000000000000".to_string());
    let token = std::env::var("HYPER_HORIZON_ACCOUNT_TOKEN").unwrap_or_default();
    let account_type = std::env::var("HYPER_HORIZON_ACCOUNT_TYPE").unwrap_or_else(|_| "local".to_string());
    let skin_path = std::env::var_os("HYPER_HORIZON_SKIN_PATH").map(PathBuf::from);
    let cape_path = std::env::var_os("HYPER_HORIZON_CAPE_PATH").map(PathBuf::from);

    let host_controls = std::env::var("HYPER_HORIZON_HOST_CONTROLS").map(|v| v != "0").unwrap_or(true);

    HostHandoff {
        host_controls,
        renderer: None,
        autoplay: true,
        account: Some(AccountInfo {
            name,
            uuid,
            token,
            account_type,
            skin_path,
            cape_path,
        }),
    }
}

pub fn prepare_vulkan_driver() {}

static CURRENT_CURSOR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static CURRENT_FPS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn note_cursor(cursor: u32) {
    CURRENT_CURSOR.store(cursor, std::sync::atomic::Ordering::Relaxed);
}

pub fn current_cursor() -> u32 {
    CURRENT_CURSOR.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn note_fps(fps: f32) {
    CURRENT_FPS.store(fps.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

pub fn current_fps() -> f32 {
    f32::from_bits(CURRENT_FPS.load(std::sync::atomic::Ordering::Relaxed))
}

pub fn note_renderer(_opengl: bool, _vulkan: bool, _recovered: bool) {}

pub fn return_to_host() -> bool {
    false
}

pub fn take_session() -> Option<PathBuf> {
    None
}

pub fn note_capture(_capture: bool) {}
