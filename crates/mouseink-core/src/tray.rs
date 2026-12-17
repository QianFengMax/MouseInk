//! 系统托盘（Shell_NotifyIcon + 原生右键菜单）。
use crate::engine;
use crate::winapi as w;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

#[repr(C)]
struct NOTIFYICONDATAW {
  cbSize: u32, hWnd: w::HWND, uID: u32, uFlags: u32, uCallbackMessage: u32,
  hIcon: w::HICON, szTip: [u16; 128], dwState: u32, dwStateMask: u32,
  szInfo: [u16; 256], uVersion: u32, szInfoTitle: [u16; 64], dwInfoFlags: u32,
}

const NIF_MESSAGE: u32 = 0x01;
const NIF_ICON: u32 = 0x02;
const NIF_TIP: u32 = 0x04;
const NIM_ADD: u32 = 0x00;
const NIM_MODIFY: u32 = 0x01;
const NIM_DELETE: u32 = 0x02;
const IMAGE_ICON: u32 = 1;
const LR_LOADFROMFILE: u32 = 0x0010;

static ADDED: AtomicBool = AtomicBool::new(false);
static ICON_HANDLE: AtomicIsize = AtomicIsize::new(0);
static VISIBLE: AtomicBool = AtomicBool::new(true);

#[link(name = "shell32")]
extern "system" {
  fn Shell_NotifyIconW(msg: u32, data: *mut NOTIFYICONDATAW) -> i32;
}

fn make_nid(hwnd: w::HWND) -> NOTIFYICONDATAW {
  let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
  nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
  nid.hWnd = hwnd;
  nid.uID = 1;
  nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
  nid.uCallbackMessage = engine::WM_TRAYICON;
  nid.hIcon = ICON_HANDLE.load(Ordering::SeqCst) as w::HICON;
  let tip: Vec<u16> = if engine::is_paused() { w::wide("MouseInc (Paused)") } else { w::wide("MouseInc") };
  nid.szTip[..tip.len().min(127)].copy_from_slice(&tip[..tip.len().min(127)]);
  nid
}

fn load_icon() -> w::HICON {
  unsafe {
    let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|x| x.to_path_buf()));
    if let Some(d) = dir {
      for name in ["MouseInc.ico", "Assets\\AppIcon.ico", "AppIcon.ico"] {
        let p = d.join(name);
        if p.exists() {
          let wide = w::wide(&p.to_string_lossy());
          let h = w::LoadImageW(0, wide.as_ptr(), IMAGE_ICON, w::GetSystemMetrics(w::SM_CXSMICON), w::GetSystemMetrics(w::SM_CYSMICON), LR_LOADFROMFILE);
          if h != 0 { return h; }
        }
      }
    }
    let id = w::wide("IDI_APPLICATION");
    w::LoadIconW(0, id.as_ptr() as *const u16)
  }
}

pub fn update_icon() {
  let hwnd = engine::main_hwnd();
  if hwnd == 0 { return; }
  if ICON_HANDLE.load(Ordering::SeqCst) == 0 {
    ICON_HANDLE.store(load_icon(), Ordering::SeqCst);
  }
  let show = engine::with_config(|c| c.get_bool("ShowTrayIcon", true)).unwrap_or(true) && VISIBLE.load(Ordering::SeqCst);
  let mut nid = make_nid(hwnd);
  unsafe {
    if show {
      if !ADDED.load(Ordering::SeqCst) {
        if Shell_NotifyIconW(NIM_ADD, &mut nid) != 0 { ADDED.store(true, Ordering::SeqCst); }
      } else { Shell_NotifyIconW(NIM_MODIFY, &mut nid); }
    } else if ADDED.load(Ordering::SeqCst) {
      Shell_NotifyIconW(NIM_DELETE, &mut nid);
      ADDED.store(false, Ordering::SeqCst);
    }
  }
}

pub fn toggle_icon() {
  VISIBLE.store(!VISIBLE.load(Ordering::SeqCst), Ordering::SeqCst);
  // 写回配置
  if let Some(c) = engine::with_config(|c| c.get_bool("ShowTrayIcon", true)) {
    let mut cfg = engine::cfg().clone();
    cfg.set_path(&["ShowTrayIcon"], Value::Bool(VISIBLE.load(Ordering::SeqCst) && c || VISIBLE.load(Ordering::SeqCst)));
    let _ = cfg.save();
    engine::set_config(cfg);
  }
  update_icon();
}

fn tlog(msg: &str) {
  if let Ok(exe) = std::env::current_exe() {
    if let Some(dir) = exe.parent() {
      use std::io::Write;
      if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("core.log")) {
        let _ = writeln!(f, "menu: {}", msg);
      }
    }
  }
}

/// 自绘菜单项数据（MF_OWNERDRAW 的 dwItemData 指向它，必须存活到菜单关闭）。
pub struct MenuItem {
  pub text: Vec<u16>,
  pub checked: bool,
  pub enabled: bool,
  pub is_separator: bool,
}

static MENU_FONT: AtomicIsize = AtomicIsize::new(0);
static MENU_DPI: AtomicIsize = AtomicIsize::new(0);

fn scale(v: i32, dpi: i32) -> i32 { (v * dpi + 48) / 96 }

/// COLORREF：0x00BBGGRR
fn rgb(r: u8, g: u8, b: u8) -> u32 {
  (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

/// 菜单字体（按主窗口 DPI 创建一次，10pt）。
unsafe fn menu_font(hwnd: w::HWND) -> (w::HGDIOBJ, i32) {
  let mut dpi = MENU_DPI.load(Ordering::SeqCst);
  if dpi <= 0 {
    let hdc = w::GetDC(hwnd);
    dpi = if hdc != 0 {
      let d = w::GetDeviceCaps(hdc, w::LOGPIXELSY) as isize;
      w::ReleaseDC(hwnd, hdc);
      d
    } else { 96 };
    if dpi <= 0 { dpi = 96; }
    MENU_DPI.store(dpi, Ordering::SeqCst);
  }
  let mut font = MENU_FONT.load(Ordering::SeqCst);
  if font == 0 {
    let px = -(((10 * dpi as i32) + 36) / 72);
    font = w::CreateFontW_manual(px, 400);
    MENU_FONT.store(font, Ordering::SeqCst);
  }
  (font, dpi as i32)
}

/// WM_MEASUREITEM：按文字实际宽度计算菜单项尺寸。
pub fn measure_item(hwnd: w::HWND, item: &MenuItem) -> (u32, u32) {
  unsafe {
    let (font, dpi) = menu_font(hwnd);
    // 分隔线：自绘为一条细线，高度很小
    if item.is_separator {
      return (scale(150, dpi) as u32, scale(9, dpi) as u32);
    }
    let hdc = w::GetDC(hwnd);
    if hdc == 0 {
      return (scale(160, dpi) as u32, scale(26, dpi) as u32);
    }
    let old = w::SelectObject(hdc, font);
    let mut sz = w::SIZEL::default();
    let n = item.text.len().saturating_sub(1) as i32;
    w::GetTextExtentPoint32W(hdc, item.text.as_ptr(), n, &mut sz);
    w::SelectObject(hdc, old);
    w::ReleaseDC(hwnd, hdc);
    let pad_l = scale(30, dpi);
    let pad_r = scale(26, dpi);
    tlog(&format!("measure text_w={} text_h={} dpi={}", sz.cx, sz.cy, dpi));
    let wpx = (sz.cx + pad_l + pad_r).max(scale(150, dpi));
    let hpx = (sz.cy + scale(12, dpi)).max(scale(26, dpi));
    (wpx as u32, hpx as u32)
  }
}

/// WM_DRAWITEM：完全自绘背景、勾选、文字，避开系统菜单"文字色==背景色"的 bug。
pub fn draw_item(hwnd: w::HWND, dis: &w::DRAWITEMSTRUCT, item: &MenuItem) {
  unsafe {
    let dark = crate::darkmode::is_dark();
    if item.is_separator {
      let (_, dpi) = menu_font(hwnd);
      let bg = if dark { rgb(43, 43, 43) } else { rgb(249, 249, 249) };
      let brush = w::CreateSolidBrush(bg);
      w::FillRect(dis.hDC, &dis.rcItem, brush);
      w::DeleteObject(brush);
      let line_color = if dark { rgb(74, 74, 74) } else { rgb(200, 200, 200) };
      let pen = w::CreatePen(w::PS_SOLID, 1, line_color);
      let oldpen = w::SelectObject(dis.hDC, pen);
      let y = (dis.rcItem.top + dis.rcItem.bottom) / 2;
      let left = dis.rcItem.left + scale(12, dpi);
      let right = dis.rcItem.right - scale(12, dpi);
      w::MoveToEx(dis.hDC, left, y, std::ptr::null_mut());
      w::LineTo(dis.hDC, right, y);
      w::SelectObject(dis.hDC, oldpen);
      w::DeleteObject(pen);
      return;
    }
    let selected = (dis.itemState & w::ODS_SELECTED) != 0;
    let (bg, fg) = if !item.enabled {
      if dark { (rgb(43, 43, 43), rgb(130, 130, 130)) } else { (rgb(249, 249, 249), rgb(150, 150, 150)) }
    } else if selected {
      if dark { (rgb(0, 95, 184), rgb(255, 255, 255)) } else { (rgb(0, 120, 215), rgb(255, 255, 255)) }
    } else if dark {
      (rgb(43, 43, 43), rgb(240, 240, 240))
    } else {
      (rgb(249, 249, 249), rgb(28, 28, 28))
    };

    // 背景
    let brush = w::CreateSolidBrush(bg);
    w::FillRect(dis.hDC, &dis.rcItem, brush);
    w::DeleteObject(brush);

    let (font, dpi) = menu_font(hwnd);
    let old = w::SelectObject(dis.hDC, font);
    w::SetBkMode(dis.hDC, w::TRANSPARENT);
    w::SetTextColor(dis.hDC, fg);

    // 勾选符号（√）
    if item.checked {
      let mut rc = dis.rcItem;
      rc.left += scale(8, dpi);
      rc.right = rc.left + scale(18, dpi);
      let mark = w::wide("\u{221A}");
      w::DrawTextW(dis.hDC, mark.as_ptr(), -1, &mut rc,
        w::DT_LEFT | w::DT_SINGLELINE | w::DT_VCENTER);
    }

    // 文字
    let mut rc = dis.rcItem;
    rc.left += scale(30, dpi);
    rc.right -= scale(16, dpi);
    let n = item.text.len().saturating_sub(1) as i32;
    w::DrawTextW(dis.hDC, item.text.as_ptr(), n, &mut rc,
      w::DT_LEFT | w::DT_SINGLELINE | w::DT_VCENTER);

    w::SelectObject(dis.hDC, old);
    let plain = String::from_utf16_lossy(&item.text[..item.text.len().saturating_sub(1)]);
    tlog(&format!("draw id={} sel={} checked={} dark={} text={}", dis.itemID, selected, item.checked, dark, plain));
  }
}

/// 菜单窗口的子类过程：把非客户区压成 0，去掉系统绘制的那圈浅色边框。
unsafe extern "system" fn menu_subclass(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
  if msg == w::WM_NCCALCSIZE && wp != 0 {
    return 0;
  }
  let old = MENU_OLD_PROC.load(Ordering::SeqCst);
  w::CallWindowProcW(old, h, msg, wp, lp)
}

static MENU_OLD_PROC: AtomicIsize = AtomicIsize::new(0);

/// 给当前线程弹出的菜单窗口挂子类化（菜单窗口由 TrackPopupMenu 在本线程创建）。
/// 返回 true 表示本轮已处理（或此前已处理过）菜单窗口。
fn strip_menu_border() -> bool {
  if MENU_FOUND.load(Ordering::SeqCst) { return true; }
  unsafe { w::EnumThreadWindows(w::GetCurrentThreadId(), Some(enum_menu_proc), 0); }
  MENU_FOUND.load(Ordering::SeqCst)
}

static MENU_FOUND: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn enum_menu_proc(h: w::HWND, _l: isize) -> i32 {
  // 菜单窗口类名固定为 #32768
  let mut buf = [0u16; 32];
  let n = w::GetClassNameW(h, buf.as_mut_ptr(), 32);
  if n > 0 {
    let cls = String::from_utf16_lossy(&buf[..n as usize]);
    if cls == "#32768" {
      let old = w::SetWindowLongPtrW(h, w::GWLP_WNDPROC, menu_subclass as usize as isize);
      if old != 0 {
        MENU_OLD_PROC.store(old, Ordering::SeqCst);
        MENU_FOUND.store(true, Ordering::SeqCst);
        // 让窗口重算非客户区并重绘
        w::SetWindowPos(h, 0, 0, 0, 0, 0,
          w::SWP_NOMOVE | w::SWP_NOSIZE | w::SWP_NOZORDER | w::SWP_NOACTIVATE | w::SWP_FRAMECHANGED);
        tlog(&format!("menu: subclass installed on 0x{:X} old=0x{:X}", h, old));
      } else {
        tlog(&format!("menu: subclass FAILED on 0x{:X} err={}", h, w::GetLastError()));
      }
    }
  }
  1
}

/// 菜单弹出后由定时器反复调用（菜单窗口可能晚于定时器出现）；成功后自动停表。
pub fn on_menu_shown_timer(hwnd: w::HWND) {
  if strip_menu_border() {
    unsafe { w::KillTimer(hwnd, engine::TIMER_MENU_STRIP_BORDER); }
  }
}

pub fn show_menu() {
  let hwnd = engine::main_hwnd();
  if hwnd == 0 { return; }
  unsafe {
    let menu = w::CreatePopupMenu();
    if menu == 0 { return; }
    let autorun = crate::miscextra::is_autorun_enabled();
    let paused = engine::is_paused();
    // 所有自绘项的 Box 必须存活到菜单关闭
    let mut keep: Vec<Box<MenuItem>> = Vec::new();

    // 统一入口：自绘分隔线也用 OWNERDRAW，避免系统 MF_SEPARATOR 在自绘菜单里被拉成一条大空白带
    let mut add = |id: usize, text: &str, checked: bool, enabled: bool, is_separator: bool| {
      let item = Box::new(MenuItem { text: w::wide(text), checked, enabled, is_separator });
      let data = &*item as *const MenuItem as *const u16;
      keep.push(item);
      let mut flags = w::MF_OWNERDRAW;
      if !enabled { flags |= w::MF_GRAYED; }
      w::AppendMenuW(menu, flags, id, data);
    };

    add(engine::ID_TRAY_AUTORUN, "开机启动(&A)", autorun, true, false);
    add(0, "", false, true, true);
    add(engine::ID_TRAY_SETTINGS, "设置(&S)...", false, true, false);
    add(engine::ID_TRAY_RELOAD, "重新加载配置(&R)", false, true, false);
    add(engine::ID_TRAY_PAUSE, "暂停/恢复(&P)", paused, true, false);
    add(0, "", false, true, true);
    add(engine::ID_TRAY_MANUAL, "使用手册(&H)", false, true, false);
    add(engine::ID_TRAY_UPDATE, "检查更新(&U)", false, true, false);
    add(engine::ID_TRAY_ABOUT, "关于(&B)", false, true, false);
    add(0, "", false, true, true);
    add(engine::ID_TRAY_EXIT, "退出(&X)", false, true, false);
    drop(add);

    tlog("show owner-draw popup");
    let mut pt = w::POINT::default();
    w::GetCursorPos(&mut pt);
    w::SetForegroundWindow(hwnd);
    MENU_FOUND.store(false, Ordering::SeqCst);
    // 菜单窗口由 TrackPopupMenu 在内部创建并进入模态循环，这里先挂一个一次性定时器，
    // 在模态循环内去掉它自带的浅色边框（WM_NCCALCSIZE）。
    w::SetTimer(hwnd, engine::TIMER_MENU_STRIP_BORDER, 30, std::ptr::null_mut());
    let cmd = w::TrackPopupMenu(menu, w::TPM_RETURNCMD | w::TPM_NONOTIFY | w::TPM_RIGHTBUTTON,
      pt.x, pt.y, 0, hwnd, std::ptr::null());
    w::KillTimer(hwnd, engine::TIMER_MENU_STRIP_BORDER);
    w::DestroyMenu(menu);
    drop(keep);
    if cmd > 0 { w::PostMessageW(hwnd, w::WM_COMMAND, cmd as usize, 0); }
  }
}

pub fn remove() {
  let hwnd = engine::main_hwnd();
  if hwnd != 0 && ADDED.load(Ordering::SeqCst) {
    let mut nid = make_nid(hwnd);
    unsafe { Shell_NotifyIconW(NIM_DELETE, &mut nid); }
    ADDED.store(false, Ordering::SeqCst);
  }
}
