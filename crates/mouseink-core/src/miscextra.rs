//! 杂项：开机启动、快速跳转对话框（原版 try_quick_jump_dialog 简化版）。
use crate::winapi as w;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

pub fn is_autorun_enabled() -> bool {
  unsafe {
    let mut hkey: isize = 0;
    let sub = w::wide(RUN_KEY);
    if w::RegOpenKeyExW(w::HKEY_CURRENT_USER, sub.as_ptr(), 0, w::KEY_READ, &mut hkey) != 0 { return false; }
    let mut buf = [0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let name = w::wide("MouseInc");
    let r = w::RegQueryValueExW(hkey, name.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), buf.as_mut_ptr() as *mut u8, &mut size);
    w::RegCloseKey(hkey);
    r == 0 && size > 2
  }
}

pub fn toggle_autorun() {
  unsafe {
    let mut hkey: isize = 0;
    let sub = w::wide(RUN_KEY);
    if w::RegOpenKeyExW(w::HKEY_CURRENT_USER, sub.as_ptr(), 0, w::KEY_WRITE, &mut hkey) != 0 { return; }
    let name = w::wide("MouseInc");
    if is_autorun_enabled() {
      w::RegDeleteValueW(hkey, name.as_ptr());
    } else {
      let mut path = [0u16; 1024];
      let n = w::GetModuleFileNameW(0, path.as_mut_ptr(), 1024);
      let exe = String::from_utf16_lossy(&path[..n as usize]);
      let quoted = format!("\"{exe}\"");
      let v = w::wide(&quoted);
      w::RegSetValueExW(hkey, name.as_ptr(), 0, w::REG_SZ, v.as_ptr() as *const u8, (v.len()*2) as u32);
    }
    w::RegCloseKey(hkey);
  }
}

/// 快速跳转：文件对话框打开时把它跳到最近打开的资源管理器目录（简化：直接写入编辑框）
pub fn try_quick_jump(_dlg: w::HWND) {
  // 完整实现需要枚举 Explorer 窗口 + 子控件定位，代价高且易误操作；
  // 这里保留接口，后续按原版 find_top_explorer_folder_path 补齐。
}
