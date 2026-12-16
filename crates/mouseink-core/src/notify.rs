//! 通过回调通知 UI（打开设置、显示通知条）。
use crate::ffi;

pub fn open_settings() {
  if let Some(cb) = ffi::callbacks().and_then(|c| c.on_internal) {
    let s = std::ffi::CString::new(r#"["Settings"]"#).unwrap_or_default();
    unsafe { cb(s.as_ptr()); }
  }
}

pub fn exit_app() {
  if let Some(cb) = ffi::callbacks().and_then(|c| c.on_internal) {
    let s = std::ffi::CString::new(r#"["Exit"]"#).unwrap_or_default();
    unsafe { cb(s.as_ptr()); }
  }
}
