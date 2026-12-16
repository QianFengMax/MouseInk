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

pub fn show_menu() {
  let hwnd = engine::main_hwnd();
  unsafe {
    let menu = w::CreatePopupMenu();
    let autorun = crate::miscextra::is_autorun_enabled();
    let paused = engine::is_paused();
    let mf = w::MF_STRING;
    let add = |id: usize, text: &str, checked: bool| {
      let tw = w::wide(text);
      let flags = if checked { mf | w::MF_CHECKED } else { mf };
      w::AppendMenuW(menu, flags, id, tw.as_ptr());
    };
    add(engine::ID_TRAY_AUTORUN, "开机启动(&A)", autorun);
    let sep = w::wide("");
    w::AppendMenuW(menu, w::MF_SEPARATOR, 0, sep.as_ptr());
    add(engine::ID_TRAY_SETTINGS, "设置(&S)...", false);
    add(engine::ID_TRAY_RELOAD, "重新加载配置(&R)", false);
    add(engine::ID_TRAY_PAUSE, "暂停/恢复(&P)", paused);
    w::AppendMenuW(menu, w::MF_SEPARATOR, 0, sep.as_ptr());
    add(engine::ID_TRAY_MANUAL, "使用手册(&H)", false);
    add(engine::ID_TRAY_UPDATE, "检查更新(&U)", false);
    add(engine::ID_TRAY_ABOUT, "关于(&B)", false);
    w::AppendMenuW(menu, w::MF_SEPARATOR, 0, sep.as_ptr());
    add(engine::ID_TRAY_EXIT, "退出(&X)", false);
    let mut pt = w::POINT::default();
    w::GetCursorPos(&mut pt);
    w::SetForegroundWindow(hwnd);
    let cmd = w::TrackPopupMenu(menu, w::TPM_RETURNCMD | w::TPM_NONOTIFY | w::TPM_RIGHTBUTTON,
      pt.x, pt.y, 0, hwnd, std::ptr::null());
    w::DestroyMenu(menu);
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
