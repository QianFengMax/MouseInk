//! C ABI 类型与导出函数。
use crate::{config::Config, engine};
use std::ffi::{c_char, CStr, CString};
use std::sync::OnceLock;

#[repr(C)] #[derive(Clone, Copy, Debug)] pub struct MiPoint { pub x: i32, pub y: i32 }

#[repr(C)] #[derive(Clone, Copy)] pub struct MiRecognition {
  pub sign: *const c_char, pub name: *const c_char, pub confidence: f32,
}
#[repr(C)] #[derive(Clone, Copy)] pub struct MiCallbacks {
  pub on_gesture_started: Option<unsafe extern "C" fn()>,
  pub on_gesture_recognized: Option<unsafe extern "C" fn(*const c_char, *const c_char)>,
  pub on_gesture_failed: Option<unsafe extern "C" fn()>,
  pub on_internal: Option<unsafe extern "C" fn(*const c_char)>,
  pub on_capture: Option<unsafe extern "C" fn(*const c_char)>,
  pub on_error: Option<unsafe extern "C" fn(i32, *const c_char)>,
}

static CALLBACKS: OnceLock<MiCallbacks> = OnceLock::new();

pub fn callbacks() -> Option<&'static MiCallbacks> { CALLBACKS.get() }

unsafe fn cstr(p: *const c_char) -> String {
  if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
}
fn into_cstring(s: String) -> *mut c_char { CString::new(s).unwrap_or_default().into_raw() }

#[no_mangle] pub extern "C" fn mi_version() -> *const c_char {
  b"MouseInk Core 0.1.0\0".as_ptr() as *const c_char
}

#[no_mangle] pub unsafe extern "C" fn mi_init(config_json: *const c_char) -> i32 {
  let json = cstr(config_json);
  // 输入为空/无效（首次运行）时回落到完整默认配置
  let cfg = match Config::from_json(&json) {
    Ok(c) if c.raw.as_object().map(|o| o.len() > 0).unwrap_or(false) => c,
    Ok(_) => Config::load_or_default(),
    Err(_) => Config::default(),
  };
  // 合并后立即落盘，确保配置文件存在且完整（原版行为：不存在则释放默认配置）
  let _ = cfg.save();
  engine::set_config(cfg);
  0
}

#[no_mangle] pub unsafe extern "C" fn mi_set_callbacks(cbs: *const MiCallbacks) {
  if cbs.is_null() { return; }
  let _ = CALLBACKS.set(*cbs);
}

#[no_mangle] pub extern "C" fn mi_start() -> i32 {
  match engine::start() { Ok(()) => 0, Err(_) => -1 }
}
#[no_mangle] pub extern "C" fn mi_stop() { engine::stop(); }
#[no_mangle] pub extern "C" fn mi_pause(v: i32) { engine::pause(v != 0); }

#[no_mangle] pub extern "C" fn mi_get_config_json() -> *mut c_char {
  let cfg = engine::with_config(|c| c.to_json_string()).unwrap_or_else(|| "{}".into());
  into_cstring(cfg)
}
#[no_mangle] pub unsafe extern "C" fn mi_set_config_json(json: *const c_char) -> i32 {
  let s = cstr(json);
  match Config::from_json_str(&s) {
    Ok(cfg) => {
      let _ = cfg.save();
      engine::set_config(cfg); 0
    }
    Err(_) => -1,
  }
}

#[no_mangle] pub unsafe extern "C" fn mi_recognize(
  pts: *const MiPoint, len: i32, sensitive: i32) -> *const MiRecognition {
  if pts.is_null() || len < 3 { return std::ptr::null(); }
  let slice = std::slice::from_raw_parts(pts, len as usize);
  let (gestures, sd) = crate::engine::with_config(|c| (
    c.raw.get("Gestures").cloned().unwrap_or(serde_json::Value::Array(Vec::new())),
    c.raw.get("MouseGesture").and_then(|g| g.get("StartDistance")).and_then(serde_json::Value::as_i64).unwrap_or(16) as i32))
    .unwrap_or((serde_json::Value::Array(Vec::new()), 5));
  let rec = crate::recognizer::recognize_with_templates(slice, sensitive, sd, &gestures);
  let name = rec.name();
  let sign = CString::new(rec.sign).unwrap_or_default().into_raw();
  let name_c = CString::new(name).unwrap_or_default().into_raw();
  Box::into_raw(Box::new(MiRecognition { sign: sign as *const c_char, name: name_c as *const c_char, confidence: rec.confidence as f32 }))
}
#[no_mangle] pub extern "C" fn mi_free_recognition(p: *const MiRecognition) {
  if !p.is_null() { unsafe {
    let boxed = Box::from_raw(p as *mut MiRecognition);
    drop(CString::from_raw(boxed.sign as *mut c_char));
    drop(CString::from_raw(boxed.name as *mut c_char));
    drop(boxed);
  } }
}

#[no_mangle] pub unsafe extern "C" fn mi_execute_action(action_json: *const c_char) -> i32 {
  let s = cstr(action_json);
  match serde_json::from_str::<serde_json::Value>(&s) {
    Ok(v) => { let fg = crate::winapi::GetForegroundWindow(); engine::execute_json(v, fg); 0 }
    Err(_) => -1,
  }
}

#[no_mangle] pub unsafe extern "C" fn mi_free_string(p: *const c_char) {
  if !p.is_null() { drop(CString::from_raw(p as *mut c_char)); }
}

#[no_mangle] pub extern "C" fn mi_set_ocr_callback(cb: Option<extern "C" fn(*const u8, usize)>) {
  crate::ocr::set_callback(cb.map(|f| f as usize).unwrap_or(0));
}
/// 设置亮度回调：宿主（C#）用 WMI WmiSetBrightness 调硬件亮度，返回新的亮度百分比。
#[no_mangle] pub extern "C" fn mi_set_brightness_callback(cb: Option<extern "C" fn(i32)>) {
  crate::engine::set_brightness_callback(cb.map(|f| f as usize).unwrap_or(0));
}
/// 宿主回传当前屏幕亮度（启动时同步一次即可；运行中由核心乐观更新，无需逐次回报）。
#[no_mangle] pub extern "C" fn mi_brightness_report(current: i32) {
  crate::engine::sync_brightness(current);
}
/// 宿主已经真正把亮度调好：同步缓存并显示提示（复用现有 OSD 横幅，不自绘新组件）。
#[no_mangle] pub extern "C" fn mi_brightness_applied(current: i32) {
  crate::engine::brightness_applied(current);
}
#[no_mangle] pub unsafe extern "C" fn mi_ocr_result(text: *const c_char) {
  crate::ocr::finish(cstr(text));
}
#[no_mangle] pub unsafe extern "C" fn mi_ocr_error(msg: *const c_char) {
  crate::ocr::fail(&cstr(msg));
}

#[no_mangle] pub extern "C" fn mi_set_clipboard(text: *const c_char) {
  unsafe { crate::actions::set_clipboard(&cstr(text)); }
}
#[no_mangle] pub extern "C" fn mi_get_clipboard() -> *mut c_char {
  into_cstring(crate::actions::get_clipboard())
}

#[no_mangle] pub extern "C" fn mi_test_action(action_json: *const c_char) -> i32 {
  unsafe { mi_execute_action(action_json) }
}
