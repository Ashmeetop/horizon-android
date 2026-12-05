use jni::objects::{GlobalRef, JClass, JObject, JString, JValue};
use jni::sys::{jboolean, jint, jlong, jstring};
use jni::JNIEnv;
use std::path::Path;
use std::string::String;
use std::result::Result::{Ok, Err};
use horizon_client::official_install::{self, InstallStage};

fn report_progress(
    env: &mut JNIEnv<'_>,
    listener: &GlobalRef,
    stage: jint,
    label: &str,
    done: jlong,
    total: jlong,
) {
    if listener.as_obj().is_null() {
        return;
    }
    if let Ok(label_str) = env.new_string(label) {
        let _ = env.call_method(
            listener.as_obj(),
            "onProgress",
            "(ILjava/lang/String;JJ)V",
            &[
                JValue::Int(stage),
                JValue::Object(&label_str),
                JValue::Long(done),
                JValue::Long(total),
            ],
        );
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInstaller_nativeReady(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    home: JString<'_>,
) -> jboolean {
    let home_path = match env.get_string(&home) {
        Ok(s) => String::from(s),
        Err(_) => return 0,
    };
    let path = Path::new(&home_path);
    if official_install::ready(path) {
        1
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_horizon_android_HorizonInstaller_nativeInstall(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    home: JString<'_>,
    _cache: JString<'_>,
    listener: JObject<'_>,
) -> jstring {
    let home_path = match env.get_string(&home) {
        Ok(s) => String::from(s),
        Err(_) => return std::ptr::null_mut(),
    };
    let path = Path::new(&home_path);

    let java_vm = match env.get_java_vm() {
        Ok(vm) => vm,
        Err(_) => return std::ptr::null_mut(),
    };
    let global_listener = match env.new_global_ref(&listener) {
        Ok(g) => g,
        Err(_) => return std::ptr::null_mut(),
    };

    let result = official_install::install_with_progress(path, move |update| {
        if let Ok(mut env) = java_vm.attach_current_thread() {
            let stage_index = InstallStage::ALL
                .iter()
                .position(|s| *s == update.stage)
                .unwrap_or(0) as jint;
            report_progress(
                &mut env,
                &global_listener,
                stage_index,
                update.stage.label(),
                update.done as jlong,
                update.total as jlong,
            );
        }
    });

    match result {
        Ok(()) => std::ptr::null_mut(),
        Err(e) => {
            if let Ok(err_str) = env.new_string(e.to_string()) {
                err_str.into_raw()
            } else {
                std::ptr::null_mut()
            }
        }
    }
}
