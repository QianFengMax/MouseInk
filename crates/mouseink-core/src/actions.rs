//! 动作分发器：解析并执行 Actions 数组。
use crate::config::Config;
use crate::winapi as w;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};

pub static PAUSED: AtomicBool = AtomicBool::new(false);

pub enum ActionResult {
  Ok,
  Internal(String),      // 交给 UI 处理
  Capture(String),       // 截图/OCR/贴图的 JSON 参数交给 UI
  Error(String),
}

pub fn execute_batch(cfg: &Config, actions: &[serde_json::Value], gesture_points: &[w::POINT]) -> Vec<ActionResult> {
  let mut out = Vec::new();
  for action in actions {
    out.push(execute_one(cfg, action, gesture_points));
    std::thread::sleep(std::time::Duration::from_millis(100)); // 原版每个动作间隔 100ms
  }
  out
}

pub fn execute_one(cfg: &Config, action: &serde_json::Value, gp: &[w::POINT]) -> ActionResult {
  let arr = match action.as_array() { Some(a) if !a.is_empty() => a, _ => return ActionResult::Error("action not array".into()) };
  let name = arr[0].as_str().unwrap_or("").to_ascii_lowercase();
  let arg = |i: usize| -> String { arr.get(i).and_then(serde_json::Value::as_str).unwrap_or("").to_string() };
  match name.as_str() {
    "window" => window_action(&arg(1), gp),
    "internal" => ActionResult::Internal(serde_json::to_string(&arr[1..]).unwrap_or_default()),
    "sendkeys" => { send_keys(&arg(1)); ActionResult::Ok }
    "sendkeydown" => { key_down(&arg(1), false); ActionResult::Ok }
    "sendkeyup" => { key_up(&arg(1), false); ActionResult::Ok }
    "activate" => { if let Some(h) = target_hwnd(gp) { unsafe { w::SetForegroundWindow(h); } } ActionResult::Ok }
    "sendclick" => { send_click(&arg(1)); ActionResult::Ok }
    "mousemove" => { mouse_move(&arg(1), &arg(2), gp); ActionResult::Ok }
    "setclipboard" => { set_clipboard(&expand(cfg, &arg(1))); ActionResult::Ok }
    "execute" | "execute2" => { execute_program(cfg, &arg(1), &arg(2)); ActionResult::Ok }
    "algorithm" => algorithm(&arg(1), &arg(2)),
    "screenshot" | "snapshot" | "getclipboard" | "screenshot_hq" | "screenshot hq" => {
      ActionResult::Capture(serde_json::to_string(&arr.iter().skip(1).collect::<Vec<_>>()).unwrap_or_default())
    }
    "explorer" => { explorer(&arg(1), &arg(2)); ActionResult::Ok },
    "setbrightness" => { brightness(&arg(1)); ActionResult::Ok }
    "postmessage" => {
      let h = target_hwnd(gp).unwrap_or_else(|| unsafe { w::GetForegroundWindow() });
      let to_u = |s: &str| s.parse::<usize>().unwrap_or(0);
      unsafe { w::PostMessageW(h, to_u(&arg(1)) as u32, to_u(&arg(2)), to_u(&arg(3)) as isize); }
      ActionResult::Ok
    }
    "regset" => { reg_set(&arg(1), &arg(2), &arg(3)); ActionResult::Ok }
    _ => ActionResult::Error(format!("unknown action: {name}")),
  }
}

fn target_hwnd(gp: &[w::POINT]) -> Option<w::HWND> {
  let p = gp.first().copied().unwrap_or_else(|| { let mut p = w::POINT::default(); unsafe { w::GetCursorPos(&mut p); } p });
  let hwnd = unsafe { w::WindowFromPoint(p) };
  if hwnd == 0 { None } else { Some(hwnd) }
}

fn window_action(op: &str, gp: &[w::POINT]) -> ActionResult {
  let h = match target_hwnd(gp) { Some(x) => x, None => return ActionResult::Ok };
  let (cmd, flag) = match op.to_ascii_lowercase().as_str() {
    "maximize" => (w::WM_SYSCOMMAND, w::SC_MAXIMIZE),
    "minimize" => (w::WM_SYSCOMMAND, w::SC_MINIMIZE),
    "close" => (w::WM_SYSCOMMAND, w::SC_CLOSE),
    "restore" => (w::WM_SYSCOMMAND, w::SC_RESTORE),
    _ => (0, 0),
  };
  if cmd != 0 { unsafe { w::PostMessageW(h, cmd, flag, 0); } return ActionResult::Ok; }
  match op.to_ascii_lowercase().as_str() {
    "top" => {
      let mut r = w::RECT::default(); unsafe { w::GetWindowRect(h, &mut r); }
      let top = is_topmost(h);
      unsafe { w::SetWindowPos(h, if top { w::HWND_NOTOPMOST } else { w::HWND_TOPMOST },
        r.left, r.top, 0, 0, w::SWP_NOSIZE | w::SWP_NOACTIVATE); }
    }
    "center" => {
      let mut r = w::RECT::default(); unsafe { w::GetWindowRect(h, &mut r); }
      let sw = unsafe { w::GetSystemMetrics(w::SM_CXSCREEN) };
      let sh = unsafe { w::GetSystemMetrics(w::SM_CYSCREEN) };
      let (cw, ch) = (r.right - r.left, r.bottom - r.top);
      unsafe { w::MoveWindow(h, (sw-cw)/2, (sh-ch)/2, cw, ch, 1); }
    }
    _ => {}
  }
  ActionResult::Ok
}
fn is_topmost(h: w::HWND) -> bool {
  // GWL_EXSTYLE = -20, WS_EX_TOPMOST = 0x00000008
  let style = unsafe { w::GetWindowLongW(h, -20) } as u32;
  style & 0x00000008 != 0
}

pub fn expand(cfg: &Config, s: &str) -> String {
  let mut out = s.to_string();
  let pairs: [(&str, String); 7] = [
    ("%appdir%", std::env::current_exe().ok().and_then(|p| p.parent().map(|x| x.to_string_lossy().into_owned() + "\\")).unwrap_or_default()),
    ("%clipboard%", get_clipboard()),
    ("%tempstr%", String::new()),
    ("%filepath%", String::new()),
    ("%filename%", String::new()),
    ("%pid%", String::new()),
    ("%port%", String::new()),
  ];
  for (k, v) in pairs { out = out.replace(k, &v); }
  for (k, v) in [("TEMP",""),("APPDATA",""),("SystemRoot",""),("PATH","")] {
    if let Ok(val) = std::env::var(k) { out = out.replace(&format!("%{k}%"), &val); }
    let _ = v;
  }
  out
}

fn key_code(key: &str) -> (u16, bool) {
  let k = key.to_ascii_lowercase();
  let table: &[(&str,u16,bool)] = &[
    ("ctrl",0x11,false),("control",0x11,false),("alt",0x12,false),("shift",0x10,false),
    ("win",0x5B,false),("esc",0x1B,false),("escape",0x1B,false),("tab",0x09,false),
    ("backspace",0x08,false),("enter",0x0D,false),("space",0x20,false),
    ("prtsc",0x2C,false),("scroll",0x91,false),("pause",0x13,false),("break",0x13,false),
    ("insert",0x2D,false),("delete",0x2E,false),("del",0x2E,false),
    ("home",0x24,false),("end",0x23,false),("left",0x25,true),("right",0x27,true),
    ("up",0x26,true),("down",0x28,true),("pageup",0x21,false),("pgup",0x21,false),
    ("pagedown",0x22,false),("pgdn",0x22,false),("plus",0xBB,false),("minus",0xBD,false),
    ("back",0xB0,false),("forward",0xB1,false),("refresh",0xB5,false),
    ("volumemute",0xAD,false),("volumedown",0xAE,false),("volumeup",0xAF,false),
    ("medianext",0xB0,false),("mediaprev",0xB1,false),("mediaplaypause",0xB3,false),
  ];
  for (n, code, ext) in table { if *n == k { return (*code, *ext); } }
  if let Some(num) = k.strip_prefix("num ") {
    if let Ok(v) = num.parse::<u16>() { return (0x60 + v, false); }
  }
  if k.len() == 1 {
    let c = k.as_bytes()[0] as char;
    let vk = unsafe { w::VkKeyScanW(c as u16) };
    if vk != -1 { return (vk as u8 as u16, false); }
    let ch = c.to_ascii_uppercase();
    if ch.is_ascii_alphanumeric() { return (ch as u16, false); }
  }
  if let Some(f) = k.strip_prefix('f') { if let Ok(n) = f.parse::<u16>() { if (1..=24).contains(&n) { return (0x6F + n, false); } } }
  (0, false)
}

fn send_input_vk(vk: u16, ext: bool, up: bool) {
  let mut inp = w::INPUT::key(w::KEYBDINPUT {
    wVk: vk, wScan: 0,
    dwFlags: (if up { w::KEYEVENTF_KEYUP } else { 0 }) | (if ext { w::KEYEVENTF_EXTENDEDKEY } else { 0 }),
    time: 0, dwExtraInfo: 0,
  });
  unsafe { w::SendInput(1, &mut inp, std::mem::size_of::<w::INPUT>() as i32); }
}

pub fn key_down(key: &str, up: bool) {
  let (vk, ext) = key_code(key);
  if vk != 0 { send_input_vk(vk, ext, up); }
}
pub fn key_up(key: &str, ext_hint: bool) {
  let (vk, ext) = key_code(key);
  if vk != 0 { send_input_vk(vk, ext || ext_hint, true); }
}

pub fn send_keys(spec: &str) {
  let activate = !spec.contains("NOACTIVATE");
  let spec = spec.replace("NOACTIVATE", "").trim().to_string();
  if activate {
    if let Some(h) = target_hwnd(&[]) { unsafe { w::SetForegroundWindow(h); } }
  }
  let parts: Vec<&str> = spec.split('+').map(str::trim).filter(|s| !s.is_empty()).collect();
  let mut mods: Vec<(u16,bool)> = Vec::new();
  let mut main_key = "";
  for p in &parts {
    let (vk, ext) = key_code(p);
    if matches!(vk, 0x10|0x11|0x12|0x5B|0x5C) { mods.push((vk,ext)); }
    else { main_key = p; }
  }
  for (vk, ext) in &mods { send_input_vk(*vk, *ext, false); }
  if !main_key.is_empty() { key_down(main_key, false); key_up(main_key, false); }
  for (vk, ext) in mods.iter().rev() { send_input_vk(*vk, *ext, true); }
}

fn send_click(which: &str) {
  let (down, up) = match which.to_ascii_lowercase().as_str() {
    "right" => (w::MOUSEEVENTF_RIGHTDOWN, w::MOUSEEVENTF_RIGHTUP),
    "middle" => (w::MOUSEEVENTF_MIDDLEDOWN, w::MOUSEEVENTF_MIDDLEUP),
    "x1" => (0x0100, 0x0200), "x2" => (0x0400, 0x0800),
    _ => (w::MOUSEEVENTF_LEFTDOWN, w::MOUSEEVENTF_LEFTUP),
  };
  for flags in [down, up] {
    let mut inp = w::INPUT::mouse(w::MOUSEINPUT { dwFlags: flags, ..Default::default() });
    unsafe { w::SendInput(1, &mut inp, std::mem::size_of::<w::INPUT>() as i32); }
  }
}
fn mouse_move(x: &str, y: &str, gp: &[w::POINT]) {
  let start = gp.first().copied().unwrap_or_default();
  let end = gp.last().copied().unwrap_or(start);
  let resolve = |s: &str, sv: i32, ev: i32| -> Option<i32> {
    match s { "start_x" => Some(sv), "start_y" => Some(sv), "end_x" => Some(ev), "end_y" => Some(ev),
      _ => s.parse().ok() }
  };
  if let (Some(x), Some(y)) = (resolve(x, start.x, end.x), resolve(y, start.y, end.y)) {
    unsafe { w::SetCursorPos(x, y); }
  }
}

pub fn set_clipboard(text: &str) {
  let wide = w::wide(text);
  unsafe {
    if w::OpenClipboard(0) == 0 { return; }
    w::EmptyClipboard();
    let h = w::GlobalAlloc(w::GMEM_MOVEABLE, wide.len() * 2);
    if h != 0 {
      let p = w::GlobalLock(h) as *mut u16;
      std::ptr::copy_nonoverlapping(wide.as_ptr(), p, wide.len());
      w::GlobalUnlock(h);
      w::SetClipboardData(w::CF_UNICODETEXT, h);
    }
    w::CloseClipboard();
  }
}
pub fn get_clipboard() -> String {
  unsafe {
    if w::OpenClipboard(0) == 0 { return String::new(); }
    let h = w::GetClipboardData(w::CF_UNICODETEXT);
    let mut out = String::new();
    if h != 0 {
      let p = w::GlobalLock(h) as *const u16;
      if !p.is_null() {
        let len = w::lstrlenW(p) as usize;
        out = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
        w::GlobalUnlock(h);
      }
    }
    w::CloseClipboard();
    out
  }
}

fn execute_program(cfg: &Config, cmd: &str, extra: &str) {
  let target = expand(cfg, cmd);
  let verb = if extra.contains("admin") { "runas" } else { "open" };
  let show = if extra.contains("hide") { w::SW_HIDE } else { w::SW_SHOWNORMAL };
  let (file, params) = split_command(&target);
  let verb_w = w::wide(verb);
  let file_w = w::wide(&file);
  let params_w = w::wide(&params);
  let mut sei: w::SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
  sei.cbSize = std::mem::size_of::<w::SHELLEXECUTEINFOW>() as u32;
  sei.fMask = w::SEE_MASK_NOCLOSEPROCESS;
  sei.lpVerb = verb_w.as_ptr();
  sei.lpFile = file_w.as_ptr();
  sei.lpParameters = params_w.as_ptr();
  sei.nShow = show;
  unsafe {
    if w::ShellExecuteExW(&mut sei) != 0 && extra.contains("wait") && sei.hProcess != 0 {
      w::WaitForSingleObject(sei.hProcess, w::INFINITE);
      w::CloseHandle(sei.hProcess);
    }
  }
}
fn split_command(s: &str) -> (String, String) {
  let s = s.trim();
  if let Some(rest) = s.strip_prefix('"') {
    if let Some(idx) = rest.find('"') { return (rest[..idx].to_string(), rest[idx+1..].trim().to_string()); }
  }
  if let Some(i) = s.find(' ') { (s[..i].to_string(), s[i+1..].to_string()) }
  else { (s.to_string(), String::new()) }
}

fn algorithm(op: &str, arg: &str) -> ActionResult {
  use base64::Engine;
  let data = arg.as_bytes();
  let result = match op.to_ascii_lowercase().as_str() {
    "b64decode" => base64::engine::general_purpose::STANDARD.decode(arg).ok().map(|v| String::from_utf8_lossy(&v).into_owned()),
    "b64encode" => Some(base64::engine::general_purpose::STANDARD.encode(data)),
    "urlencode" => Some(url_encode(arg)),
    "urldecode" => Some(url_decode(arg)),
    "md5" => { use md5::Digest; let h = md5::Md5::digest(data); Some(hex(&h)) }
    "sha1" => { use sha1::Digest; let h = sha1::Sha1::digest(data); Some(hex(&h)) }
    "sha256" => { use sha2::Digest; let h = sha2::Sha256::digest(data); Some(hex(&h)) }
    _ => None,
  };
  match result {
    Some(s) => { set_clipboard(&s); ActionResult::Ok }
    None => ActionResult::Error(format!("algorithm {op} unsupported in core")),
  }
}
fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }
fn url_encode(s: &str) -> String {
  let mut out = String::new();
  for b in s.bytes() {
    if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { out.push(b as char); }
    else { out.push_str(&format!("%{b:02X}")); }
  }
  out
}
fn url_decode(s: &str) -> String {
  let b = s.as_bytes(); let mut out = Vec::new(); let mut i = 0;
  while i < b.len() {
    if b[i] == b'%' && i + 2 < b.len() {
      if let (Some(h), Some(l)) = (hexval(b[i+1]), hexval(b[i+2])) { out.push(h*16+l); i += 3; continue; }
    }
    out.push(b[i]); i += 1;
  }
  String::from_utf8_lossy(&out).into_owned()
}
fn hexval(b: u8) -> Option<u8> { match b { b'0'..=b'9' => Some(b-b'0'), b'a'..=b'f' => Some(b-b'a'+10), b'A'..=b'F' => Some(b-b'A'+10), _ => None } }

fn explorer(op: &str, arg: &str) {
  match op.to_ascii_lowercase().as_str() {
    "recyclebin" => {
      let mut flags = 0u32;
      if arg.contains("noconfirmation") { flags |= 0x00000001; }
      if arg.contains("noprogressui") { flags |= 0x00000002; }
      unsafe { w::SHEmptyRecycleBin(0, std::ptr::null(), flags); }
    }
    "turnoffmonitor" => { unsafe { w::SendMessageW(0xFFFF, w::WM_SYSCOMMAND, w::SC_MONITORPOWER, 2); } }
    "toggledesktopicons" => {
      unsafe {
        let h = w::FindWindowW(w::wide("Progman").as_ptr(), std::ptr::null());
        let def = w::FindWindowExW(h, 0, w::wide("SHELLDLL_DefView").as_ptr(), std::ptr::null());
        let list = w::FindWindowExW(def, 0, w::wide("SysListView32").as_ptr(), std::ptr::null());
        if list != 0 { w::PostMessageW(list, 0x111, 0x7402, 0); }
      }
    }
    _ => {}
  }
}
fn brightness(op: &str) {
  let _ = op; // 通过 WMI/Gamma 调节由 UI 调用；核心预留
}

fn reg_set(path: &str, name: &str, value: &str) {
  let root = if path.starts_with("HKEY_CURRENT_USER") || path.starts_with("HKCU") { w::HKEY_CURRENT_USER }
    else if path.starts_with("HKEY_LOCAL_MACHINE") || path.starts_with("HKLM") { w::HKEY_LOCAL_MACHINE }
    else if path.starts_with("HKEY_CLASSES_ROOT") || path.starts_with("HKCR") { w::HKEY_CLASSES_ROOT }
    else if path.starts_with("HKEY_USERS") || path.starts_with("HKU") { w::HKEY_USERS }
    else { w::HKEY_CURRENT_CONFIG };
  let sub = path.split_once('\\').map(|(_, s)| s).unwrap_or(path);
  let mut hkey: isize = 0;
  unsafe {
    if w::RegOpenKeyExW(root, w::wide(sub).as_ptr(), 0, w::KEY_WRITE, &mut hkey) != 0 { return; }
    if value.is_empty() {
      w::RegDeleteValueW(hkey, w::wide(name).as_ptr());
    } else if let Ok(v) = value.parse::<u32>() {
      let vbytes = v.to_le_bytes();
      w::RegSetValueExW(hkey, w::wide(name).as_ptr(), 0, w::REG_DWORD, vbytes.as_ptr(), 4);
    } else {
      let v = w::wide(value);
      w::RegSetValueExW(hkey, w::wide(name).as_ptr(), 0, w::REG_SZ, v.as_ptr() as *const u8, (v.len()*2) as u32);
    }
    w::RegCloseKey(hkey);
  }
}
