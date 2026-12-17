//! 原生 Win32 菜单暗色主题。
//!
//! 问题：Windows 原生弹窗/托盘菜单默认按"浅色"绘制（背景 #F9F9F9），但本进程是
//! WinUI3 暗色，菜单文字取到暗色主题的白色 → 白字白底，看不见。
//!
//! 修法：读系统亮/暗设置，用 uxtheme.dll 的未公开序号导出，让进程级原生菜单强制匹配：
//!   - 序号 135 `SetPreferredAppMode`  (Win10 1903 起)
//!   - 序号 136 `FlushMenuThemes`      (Win10 1903 起)
//! 若序号不存在（旧系统）则静默跳过，菜单保持系统默认。

use crate::winapi as w;
use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};

fn dlog(msg: &str) {
  if let Ok(exe) = std::env::current_exe() {
    if let Some(dir) = exe.parent() {
      use std::io::Write;
      if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("core.log")) {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let _ = writeln!(f, "{} darkmode: {}", ms, msg);
      }
    }
  }
}

// 缓存当前是否暗色（apply() 时更新，自绘菜单直接读）
static DARK: AtomicBool = AtomicBool::new(false);

/// 当前系统是否为暗色主题（供自绘菜单选色）。
pub fn is_dark() -> bool {
  DARK.load(Ordering::SeqCst)
}

// PreferredAppMode 取值
const APPMODE_FORCE_DARK: i32 = 2;
const APPMODE_FORCE_LIGHT: i32 = 3;

/// 读系统应用亮暗设置：AppsUseLightTheme = 1 表示浅色，0 表示暗色。默认浅色。
fn system_is_dark() -> bool {
  unsafe {
    let mut hkey: isize = 0;
    let sub = w::wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    if w::RegOpenKeyExW(w::HKEY_CURRENT_USER, sub.as_ptr(), 0, w::KEY_READ, &mut hkey) != 0 {
      return false;
    }
    let name = w::wide("AppsUseLightTheme");
    let mut data: u32 = 1;
    let mut size: u32 = 4;
    let r = w::RegQueryValueExW(hkey, name.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(),
      &mut data as *mut u32 as *mut u8, &mut size);
    w::RegCloseKey(hkey);
    if r == 0 { data == 0 } else { false }
  }
}

/// 取 uxtheme.dll 中指定序号的导出地址（lpProcName 传小序号整数而非字符串）。
unsafe fn uxtheme_proc(ordinal: usize) -> isize {
  static MODULE: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
  let mut h = MODULE.load(std::sync::atomic::Ordering::SeqCst);
  if h == 0 {
    let name = w::wide("uxtheme.dll");
    h = w::LoadLibraryW(name.as_ptr());
    MODULE.store(h, std::sync::atomic::Ordering::SeqCst);
  }
  if h == 0 { return 0; }
  w::GetProcAddress(h, ordinal as *const u8)
}

fn apply() {
  let dark = system_is_dark();
  DARK.store(dark, Ordering::SeqCst);
  dlog(&format!("apply: system_dark={}", dark));
  unsafe {
    let set = uxtheme_proc(135);
    if set != 0 {
      let f: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(set);
      let mode = if dark { APPMODE_FORCE_DARK } else { APPMODE_FORCE_LIGHT };
      let prev = f(mode);
      dlog(&format!("apply: SetPreferredAppMode({}) prev={}", mode, prev));
    } else {
      dlog("apply: ordinal135 not found");
      return;
    }
    let flush = uxtheme_proc(136);
    if flush != 0 {
      let f: unsafe extern "system" fn() = std::mem::transmute(flush);
      f();
      dlog("apply: FlushMenuThemes done");
    }
  }
}

/// 启动时调用一次。
pub fn init() {
  static ONCE: Once = Once::new();
  ONCE.call_once(apply);
}

/// 系统主题变化后重新套用（WM_SETTINGCHANGE / WM_THEMECHANGED / WM_SYSCOLORCHANGE）。
pub fn refresh() {
  apply();
}