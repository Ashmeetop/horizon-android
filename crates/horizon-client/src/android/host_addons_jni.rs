use jni::objects::{JClass};
use jni::sys::{jstring};
use jni::JNIEnv;
use std::result::Result::{Ok};

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonAddons_nativeReportJson(
    env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jstring {
    if let Ok(s) = env.new_string("{}") {
        s.into_raw()
    } else {
        std::ptr::null_mut()
    }
}
