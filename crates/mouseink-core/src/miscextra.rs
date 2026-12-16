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
pub fn try_quick_jump(dlg: w::HWND) {
  // 原版：文件对话框中按 Alt 反复跳转到最近打开的资源管理器目录。
  // 实现：找最近的 Explorer 窗口路径 → 写入对话框地址栏 → 触发 IDOK。
  unsafe {
    // 只在 #32770（对话框）上工作
    let mut cls = [0u16; 64];
    w::GetClassNameW(dlg, cls.as_mut_ptr(), 64);
    let n = w::lstrlenW(cls.as_ptr()) as usize;
    if String::from_utf16_lossy(&cls[..n]) != "#32770" { return; }

    let Some(folder) = find_top_explorer_folder() else { return; };
    // 定位编辑框：GetDlgItem(1148) 或 ComboBoxEx32→ComboBox→Edit
    let mut edit = w::GetDlgItem(dlg, 1148);
    if edit == 0 {
      let comboex_cls = w::wide("ComboBoxEx32");
      let combo_ex = w::FindWindowExW(dlg, 0, comboex_cls.as_ptr(), std::ptr::null());
      if combo_ex != 0 {
        let combo_cls = w::wide("ComboBox");
        let combo = w::FindWindowExW(combo_ex, 0, combo_cls.as_ptr(), std::ptr::null());
        if combo != 0 {
          let edit_cls = w::wide("Edit");
          edit = w::FindWindowExW(combo, 0, edit_cls.as_ptr(), std::ptr::null());
        }
        if edit == 0 { edit = combo_ex; }
      }
    }
    if edit == 0 { return; }
    // 保存原文 → 写入路径 → 触发跳转 → 恢复原文
    let mut old_buf = [0u16; 1024];
    let old_len = w::GetWindowTextW(edit, old_buf.as_mut_ptr(), 1024) as usize;
    let folder_w = w::wide(&folder);
    w::SetWindowTextW(edit, folder_w.as_ptr());
    w::PostMessageW(dlg, w::WM_COMMAND, 1 /*IDOK*/, 0);
    // 恢复（异步，稍等）
    std::thread::sleep(std::time::Duration::from_millis(60));
    let restore = String::from_utf16_lossy(&old_buf[..old_len]);
    if !restore.is_empty() {
      let rw = w::wide(&restore);
      w::SetWindowTextW(edit, rw.as_ptr());
    }
  }
}

/// 枚举 Windows 找可见的资源管理器窗口，取其地址栏路径
unsafe fn find_top_explorer_folder() -> Option<String> {
  struct Ctx { result: Option<String> }
  unsafe extern "system" fn cb(h: w::HWND, lp: isize) -> i32 {
    let ctx = &mut *(lp as *mut Ctx);
    if w::IsWindowVisible(h) == 0 { return 1; }
    let mut cls = [0u16; 64];
    w::GetClassNameW(h, cls.as_mut_ptr(), 64);
    let n = w::lstrlenW(cls.as_ptr()) as usize;
    let cname = String::from_utf16_lossy(&cls[..n]);
    if cname != "CabinetWClass" && cname != "ExploreWClass" { return 1; }
    // 找 ToolbarWindow32
    let tb_cls = w::wide("ToolbarWindow32");
    let tb = w::FindWindowExW(h, 0, tb_cls.as_ptr(), std::ptr::null());
    if tb == 0 { return 1; }
    let mut buf = [0u16; 1024];
    let len = w::SendMessageW(tb, 0x000D /*WM_GETTEXT*/, 1024, buf.as_mut_ptr() as isize);
    if len <= 0 { return 1; }
    let text = String::from_utf16_lossy(&buf[..len as usize]);
    // 形如 "C:\Users\sheng\AIWORK: 某个文件夹"，取 ": " 之后
    if let Some(idx) = text.find(": ") {
      let candidate = text[idx + 2..].trim().to_string();
      if !candidate.is_empty() {
        ctx.result = Some(candidate);
        return 0; // 停止枚举
      }
    }
    1
  }
  let mut ctx = Ctx { result: None };
  w::EnumWindows(Some(cb), &mut ctx as *mut Ctx as isize);
  ctx.result
}
