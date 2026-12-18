//! 动作执行器：按原版 actions.hpp 规格逐条复刻。
use crate::{config::Config, engine, winapi as w};
use serde_json::Value;
use std::ffi::c_void;

pub fn execute_list(cfg: &Config, list: &[Value], target: w::HWND, gesture_pts: &[w::POINT],
                    gesture_rect: w::RECT, has_rect: bool) {
  let mut target = target;
  for cmd in list {
    if let Some(arr) = cmd.as_array() {
      if arr.is_empty() { continue; }
      let parts: Vec<String> = arr.iter().filter_map(|v| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
      }).collect();
      if parts.is_empty() { continue; }
      execute_one(cfg, &parts, &mut target, gesture_pts, gesture_rect, has_rect);
    }
  }
}

fn resolve_root(mut target: w::HWND) -> w::HWND {
  unsafe {
    if target == 0 || w::IsWindow(target) == 0 { target = w::GetForegroundWindow(); }
    let root = w::GetAncestor(target, w::GA_ROOT);
    if root != 0 { root } else { target }
  }
}

fn execute_one(cfg: &Config, parts: &[String], target: &mut w::HWND,
               gesture_pts: &[w::POINT], gesture_rect: w::RECT, has_rect: bool) {
  let ty = parts[0].to_ascii_lowercase();
  let a1 = parts.get(1).map(|s| s.as_str()).unwrap_or("");
  let a2 = parts.get(2).map(|s| s.as_str()).unwrap_or("");
  let a3 = parts.get(3).map(|s| s.as_str()).unwrap_or("");
  let root = resolve_root(*target);

  match ty.as_str() {
    "sendkeys" => {
      if !a2.eq_ignore_ascii_case("noactivate") && root != unsafe { w::GetForegroundWindow() } {
        unsafe { w::SetForegroundWindow(root); std::thread::sleep(std::time::Duration::from_millis(15)); }
      }
      send_key_chord(cfg, a1, 0);
    }
    "sendkeydown" => send_key_chord(cfg, a1, 1),
    "sendkeyup" => send_key_chord(cfg, a1, 2),
    "sendclick" => send_click(a1),
    "mousemove" => {
      let (sx, sy) = engine::gesture_endpoints();
      let cx = resolve_coord(a1, sx.x, sy.x);
      let cy = resolve_coord(a2, sx.y, sy.y);
      unsafe { w::SetCursorPos(cx, cy); }
    }
    "activate" => unsafe { w::SetForegroundWindow(root); },
    "postmessage" => {
      let m = parse_u32_base0(a1); let wp = parse_u64_base0(a2); let lp = parse_u64_base0(a3);
      unsafe { w::PostMessageW(*target, m, wp as usize, lp as isize); }
    }
    "sendmessage" => {
      let m = parse_u32_base0(a1); let wp = parse_u64_base0(a2); let lp = parse_u64_base0(a3);
      let mut out: usize = 0;
      unsafe { w::SendMessageTimeoutW(*target, m, wp as usize, lp as isize, w::SMTO_ABORTIFHUNG, 1000, &mut out); }
    }
    "setclipboard" => {
      let text = expand(cfg, a1, root, false);
      set_clipboard(&text);
    }
    "getclipboard" => match a1.to_ascii_lowercase().as_str() {
      "stick" => crate::snapshot::stick_from_clipboard(),
      "tofile" => crate::snapshot::clipboard_to_file(),
      "ocr" => crate::ocr::from_clipboard(),
      _ => {}
    },
    "execute" | "execute2" => {
      let raw = expand(cfg, a1, root, true);
      let is_exec = ty == "execute";
      let admin = is_exec && a2.to_ascii_lowercase().contains("admin");
      let wait_p = is_exec && a2.to_ascii_lowercase().contains("wait");
      let hide_w = is_exec && a2.to_ascii_lowercase().contains("hide");
      exec_program(&raw, admin, wait_p, hide_w);
    }
    "window" => window_op(&a1.to_ascii_lowercase(), root),
    "internal" => internal(cfg, &a1.to_ascii_lowercase(), a2, a3, root),
    "algorithm" => algorithm(cfg, &a1.to_ascii_lowercase(), if a2.is_empty() { "%clipboard%" } else { a2 }, root),
    "explorer" => explorer(cfg, &a1.to_ascii_lowercase(), a2, root),
    "setbrightness" => engine::adjust_brightness(&a1),
    "regset" => reg_set(a1, a2, a3),
    "screenshot" | "snapshot" | "screenshothq" => {
      crate::snapshot::screenshot_action(cfg, &ty, a1, a2, *target, gesture_rect, has_rect);
    }
    _ => {}
  }
  let _ = gesture_pts;
}

fn resolve_coord(token: &str, start: i32, end: i32) -> i32 {
  match token.to_ascii_lowercase().as_str() {
    "start_x" | "start_y" => start,
    "end_x" | "end_y" => end,
    "" => { let mut p = w::POINT::default(); unsafe { w::GetCursorPos(&mut p); } p.x },
    t => t.parse::<i32>().unwrap_or(0),
  }
}

fn parse_u32_base0(s: &str) -> u32 {
  let t = s.trim();
  if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
    u32::from_str_radix(h, 16).unwrap_or(0)
  } else { t.parse::<u32>().unwrap_or(0) }
}
fn parse_u64_base0(s: &str) -> u64 {
  let t = s.trim();
  if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
    u64::from_str_radix(h, 16).unwrap_or(0)
  } else { t.parse::<u64>().unwrap_or(0) }
}

/// 键名 → VK（含原版拼写错误兼容）
pub fn vk_from_name(token: &str) -> (u16, bool) {
  let t = token.trim().to_ascii_lowercase();
  let ext = matches!(t.as_str(),
    "up"|"down"|"left"|"right"|"insert"|"ins"|"delete"|"del"|"home"|"end"|"pgup"|"pageup"|"pgdn"|"pagedown"|"win"|"lwin"|"rwin");
  let table: &[(&str, u16)] = &[
    ("ctrl", 0x11), ("control", 0x11), ("crtl", 0x11),
    ("lctrl", 0xA2), ("lcontrol", 0xA2), ("rctrl", 0xA3), ("rcontrol", 0xA3),
    ("shift", 0x10), ("shfit", 0x10), ("lshift", 0xA0), ("rshift", 0xA1),
    ("alt", 0x12), ("lalt", 0xA4), ("ralt", 0xA5),
    ("win", 0x5B), ("lwin", 0x5B), ("rwin", 0x5C),
    ("esc", 0x1B), ("escape", 0x1B), ("enter", 0x0D), ("return", 0x0D),
    ("space", 0x20), ("tab", 0x09), ("backspace", 0x08),
    ("back", 0xA6), ("browserback", 0xA6), ("forward", 0xA7), ("browserforward", 0xA7),
    ("refresh", 0xA8), ("browserrefresh", 0xA8),
    ("up", 0x26), ("down", 0x28), ("left", 0x25), ("right", 0x27),
    ("home", 0x24), ("end", 0x23), ("pgup", 0x21), ("pageup", 0x21), ("pgdn", 0x22), ("pagedown", 0x22),
    ("insert", 0x2D), ("ins", 0x2D), ("delete", 0x2E), ("del", 0x2E),
    ("prtsc", 0x2C), ("printscreen", 0x2C),
    ("capslock", 0x14), ("numlock", 0x90), ("scroll", 0x91), ("scrolllock", 0x91),
    ("pause", 0x13), ("break", 0x13),
    ("volumemute", 0xAD), ("volumedown", 0xAE), ("volumeup", 0xAF),
    ("medianext", 0xB0), ("mediaprev", 0xB1), ("mediaplaypause", 0xB3),
    ("plus", 0xBB), ("minus", 0xBD),
  ];
  for (n, vk) in table { if *n == t { return (*vk, ext); } }
  if t.len() == 5 && t.starts_with("num ") {
    if let Ok(n) = t[4..].parse::<u16>() { if n <= 9 { return (0x60 + n, false); } }
  }
  if t.len() == 4 && t.starts_with("num") {
    if let Ok(n) = t[3..].parse::<u16>() { if n <= 9 { return (0x60 + n, false); } }
  }
  if t.len() == 1 {
    let c = t.as_bytes()[0];
    if c.is_ascii_lowercase() { return ((c - b'a' + b'A') as u16, false); }
    if c.is_ascii_digit() { return (c as u16, false); }
  }
  if let Some(f) = t.strip_prefix('f') {
    if let Ok(n) = f.parse::<u16>() { if (1..=24).contains(&n) { return (0x70 + n - 1, false); } }
  }
  (0, false)
}

/// 解析热键字符串 → (modifiers, vk)
pub fn parse_hotkey(keys: &str) -> (u32, u16) {
  let mut mods = 0u32;
  let mut vk = 0u16;
  for tok in keys.split('+') {
    let t = tok.trim().to_ascii_lowercase();
    match t.as_str() {
      "ctrl" | "control" => mods |= w::MOD_CONTROL,
      "alt" => mods |= w::MOD_ALT,
      "shift" => mods |= w::MOD_SHIFT,
      "win" => mods |= w::MOD_WIN,
      _ => { let (v, _) = vk_from_name(&t); if v != 0 { vk = v; } }
    }
  }
  (mods, vk)
}

fn send_input_key(vk: u16, ext: bool, up: bool) {
  let mut inp = w::INPUT::key(w::KEYBDINPUT {
    wVk: vk, wScan: 0,
    dwFlags: (if up { w::KEYEVENTF_KEYUP } else { 0 }) | (if ext { w::KEYEVENTF_EXTENDEDKEY } else { 0 }),
    time: 0, dwExtraInfo: 0,
  });
  unsafe { w::SendInput(1, &mut inp, std::mem::size_of::<w::INPUT>() as i32); }
}

/// mode: 0=按下+抬起 1=只按下 2=只抬起
fn send_key_chord(cfg: &Config, chord: &str, mode: i32) {
  let toks: Vec<(u16, bool)> = chord.split('+').filter_map(|t| {
    let (vk, ext) = vk_from_name(t);
    if vk == 0 { None } else { Some((vk, ext)) }
  }).collect();
  if toks.is_empty() { return; }
  // 音量音
  let has_volume = toks.iter().any(|(vk, _)| matches!(*vk, 0xAD|0xAE|0xAF));
  if has_volume && cfg.get_bool("VolumeControlSound", true) {
    crate::sound::play_volume(cfg.get_int("VolumeSoundIndex", 0));
  }
  match mode {
    1 => for (vk, ext) in &toks { send_input_key(*vk, *ext, false); },
    2 => for (vk, ext) in toks.iter().rev() { send_input_key(*vk, *ext, true); },
    _ => {
      for (vk, ext) in &toks { send_input_key(*vk, *ext, false); }
      for (vk, ext) in toks.iter().rev() { send_input_key(*vk, *ext, true); }
    }
  }
}

fn send_click(which: &str) {
  let t = which.to_ascii_lowercase();
  let (down, up, xdata) = match t.as_str() {
    "right" => (w::MOUSEEVENTF_RIGHTDOWN, w::MOUSEEVENTF_RIGHTUP, 0u32),
    "middle" => (w::MOUSEEVENTF_MIDDLEDOWN, w::MOUSEEVENTF_MIDDLEUP, 0),
    "x1" => (0x0080, 0x0100, 1),
    "x2" => (0x0080, 0x0100, 2),
    _ => (w::MOUSEEVENTF_LEFTDOWN, w::MOUSEEVENTF_LEFTUP, 0),
  };
  for (flags, data) in [(down, xdata), (up, xdata)] {
    let mut inp = w::INPUT::mouse(w::MOUSEINPUT { dwFlags: flags, mouseData: data, ..Default::default() });
    unsafe { w::SendInput(1, &mut inp, std::mem::size_of::<w::INPUT>() as i32); }
  }
}

fn window_op(op: &str, root: w::HWND) {
  unsafe {
    match op {
      "close" => { w::PostMessageW(root, w::WM_SYSCOMMAND, w::SC_CLOSE, 0); }
      "closesimilar" => {
        let mut cls = [0u16; 256];
        w::GetClassNameW(root, cls.as_mut_ptr(), 256);
        let target_cls = String::from_utf16_lossy(&cls[..w::lstrlenW(cls.as_ptr()) as usize]);
        let mut list: Vec<w::HWND> = Vec::new();
        unsafe extern "system" fn cb(h: w::HWND, lp: isize) -> i32 {
          let out = &mut *(lp as *mut Vec<w::HWND>);
          out.push(h); 1
        }
        w::EnumWindows(Some(cb), &mut list as *mut _ as isize);
        for h in list {
          if w::IsWindowVisible(h) == 0 { continue; }
          let mut c2 = [0u16; 256];
          w::GetClassNameW(h, c2.as_mut_ptr(), 256);
          let n = String::from_utf16_lossy(&c2[..w::lstrlenW(c2.as_ptr()) as usize]);
          if n == target_cls { w::PostMessageW(h, w::WM_SYSCOMMAND, w::SC_CLOSE, 0); }
        }
      }
      "maximize" => {
        if w::IsZoomed(root) != 0 { w::ShowWindow(root, w::SW_RESTORE); } else { w::ShowWindow(root, w::SW_MAXIMIZE); }
      }
      "minimize" => { w::ShowWindow(root, w::SW_MINIMIZE); }
      "center" => {
        let mut rc = w::RECT::default();
        w::GetWindowRect(root, &mut rc);
        let sw = w::GetSystemMetrics(w::SM_CXSCREEN);
        let sh = w::GetSystemMetrics(w::SM_CYSCREEN);
        let cw = rc.right - rc.left; let ch = rc.bottom - rc.top;
        w::SetWindowPos(root, 0, (sw-cw)/2, (sh-ch)/2, 0, 0, w::SWP_NOSIZE | w::SWP_NOZORDER);
      }
      "top" => {
        let ex = w::GetWindowLongW(root, -20) as u32;
        let new_hwnd = if ex & 0x00000008 != 0 { w::HWND_NOTOPMOST } else { w::HWND_TOPMOST };
        w::SetWindowPos(root, new_hwnd, 0, 0, 0, 0, w::SWP_NOMOVE | w::SWP_NOSIZE);
      }
      "hidetray" => { if w::IsWindowVisible(root) != 0 { w::ShowWindow(root, w::SW_HIDE); engine::hidden_tray_hide(root); } }
      "showtray" => { engine::hidden_tray_show_all(); }
      "toggletray" => {
        if !engine::hidden_tray_show_all() {
          if w::IsWindowVisible(root) != 0 { w::ShowWindow(root, w::SW_HIDE); engine::hidden_tray_hide(root); }
        }
      }
      _ => {}
    }
  }
}

fn internal(cfg: &Config, op: &str, a2: &str, a3: &str, root: w::HWND) {
  match op {
    "exit" => unsafe { w::PostQuitMessage(0); }
    "pause" => { engine::set_paused(!engine::is_paused()); crate::tray::update_icon(); }
    "icon" => crate::tray::toggle_icon(),
    "clipboardmenu" => crate::clipmenu::show(),
    "reload" => engine::reload_config(),
    "settings" => crate::notify::open_settings(),
    "delay" => { let ms = a2.trim().parse::<u64>().unwrap_or(0); std::thread::sleep(std::time::Duration::from_millis(ms)); }
    "showtips" | "print" => {
      let (title, text) = if op == "print" || a3.is_empty() {
        ("MouseInc".to_string(), expand(cfg, if a2.is_empty() { a3 } else { a2 }, root, false))
      } else {
        (expand(cfg, a2, root, false), expand(cfg, a3, root, false))
      };
      crate::osd::show_banner(&title, &text, 3000);
    }
    "tempstr" => {
      let old = get_clipboard();
      if root != unsafe { w::GetForegroundWindow() } {
        unsafe { w::SetForegroundWindow(root); std::thread::sleep(std::time::Duration::from_millis(15)); }
      }
      send_key_chord(cfg, "Ctrl+C", 0);
      std::thread::sleep(std::time::Duration::from_millis(65));
      let s = get_clipboard();
      engine::set_tempstr(s);
      if !old.is_empty() { set_clipboard(&old); }
    }
    "config" => {
      if a2.is_empty() || a3.is_empty() { return; }
      if let Ok(v) = serde_json::from_str::<Value>(a3) {
        let mut c = cfg.clone();
        let path: Vec<&str> = a2.splitn(2, '.').collect();
        if path.len() == 2 { c.set_path(&[path[0], path[1]], v); } else { c.set_path(&[path[0]], v); }
        let _ = c.save();
        engine::reload_config();
      }
    }
    "exclude" => {
      let exe = engine::window_exe_name(root);
      let msg = format!("Exclude {exe} ?");
      let wide = w::wide(&msg); let cap = w::wide("MouseInc");
      let r = unsafe { w::MessageBoxW(0, wide.as_ptr(), cap.as_ptr(), 0x00000004 | 0x00000020 | 0x00040000) };
      if r == 6 {
        let mut c = cfg.clone();
        if let Some(arr) = c.raw.get_mut("Excludes").and_then(Value::as_array_mut) {
          arr.push(Value::String(exe));
          let _ = c.save();
        }
      }
    }
    _ => {}
  }
}

fn algorithm(cfg: &Config, op: &str, arg: &str, root: w::HWND) {
  use base64::Engine;
  let input = expand(cfg, arg, root, false);
  let data = input.as_bytes();
  match op {
    "cyberchef" => {
      let b64 = base64::engine::general_purpose::STANDARD.encode(data);
      open_url(&format!("https://gchq.github.io/CyberChef/#input={}", url_encode(&b64)));
    }
    "qrcode" => {
      crate::snapshot::show_qrcode(&url_encode(&input));
    }
    "b64decode" => {
      if let Ok(v) = base64::engine::general_purpose::STANDARD.decode(&input) {
        let s = String::from_utf8_lossy(&v).into_owned();
        set_clipboard(&s);
        crate::osd::show_banner("MouseInc", "Copied to clipboard", 2200);
      }
    }
    "b64encode" => { set_clipboard(&base64::engine::general_purpose::STANDARD.encode(data)); crate::osd::show_banner("MouseInc", "Copied to clipboard", 2200); }
    "urlencode" => set_clipboard(&url_encode(&input)),
    "urldecode" => set_clipboard(&url_decode(&input)),
    "md5" => { use md5::Digest; set_clipboard(&hex(&md5::Md5::digest(data))); }
    "sha1" => { use sha1::Digest; set_clipboard(&hex(&sha1::Sha1::digest(data))); }
    "sha256" => { use sha2::Digest; set_clipboard(&hex(&sha2::Sha256::digest(data))); }
    _ => {}
  }
}

fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

pub fn url_encode(s: &str) -> String {
  let mut out = String::new();
  for b in s.bytes() {
    if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' || b == b'~' { out.push(b as char); }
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
    if b[i] == b'+' { out.push(b' '); i += 1; continue; }
    out.push(b[i]); i += 1;
  }
  String::from_utf8_lossy(&out).into_owned()
}
fn hexval(b: u8) -> Option<u8> { match b { b'0'..=b'9' => Some(b-b'0'), b'a'..=b'f' => Some(b-b'a'+10), b'A'..=b'F' => Some(b-b'A'+10), _ => None } }

/// 占位符展开（顺序严格按原版）
pub fn expand(cfg: &Config, input: &str, target: w::HWND, auto_url_encode: bool) -> String {
  let is_http = auto_url_encode && (input.starts_with("http://") || input.starts_with("https://"));
  let enc = |s: String| -> String { if is_http { url_encode(&s) } else { s } };
  let mut out = input.to_string();
  out = out.replace("%clipboard%", &enc(get_clipboard()));
  out = out.replace("%tempstr%", &enc(engine::tempstr()));
  let appdir = std::env::current_exe().ok().and_then(|p| p.parent().map(|x| format!("{}{}", x.to_string_lossy(), std::path::MAIN_SEPARATOR))).unwrap_or_default();
  out = out.replace("%appdir%", &appdir);
  let (full, fname, pid) = unsafe {
    let mut pid: u32 = 0;
    w::GetWindowThreadProcessId(target, &mut pid);
    let h = w::OpenProcess(0x1000, 0, pid);
    let mut buf = [0u16; 1024]; let mut size = buf.len() as u32;
    let mut full = String::new(); let mut fname = String::new();
    if h != 0 {
      if w::QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut size) != 0 {
        full = String::from_utf16_lossy(&buf[..size as usize]);
        fname = full.rsplit('\\').next().unwrap_or("").to_string();
      }
      w::CloseHandle(h);
    }
    (full, fname, pid)
  };
  out = out.replace("%filepath%", &full);
  out = out.replace("%fullpath%", &full);
  out = out.replace("%filename%", &fname);
  out = out.replace("%pid%", &pid.to_string());
  out = out.replace("%port%", "0"); // 原生窗口实现，无本地 HTTP 端口
  let _ = cfg;
  // 环境变量
  let wide = w::wide(&out);
  let mut buf = [0u16; 4096];
  let n = unsafe { w::ExpandEnvironmentStringsW(wide.as_ptr(), buf.as_mut_ptr(), 4096) };
  if n > 0 && (n as usize) <= 4096 {
    return String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1)]);
  }
  out
}

fn exec_program(raw: &str, admin: bool, wait_p: bool, hide_w: bool) {
  let (file, params) = split_command(raw);
  let verb = if admin { "runas" } else { "open" };
  let show = if hide_w { w::SW_HIDE } else { w::SW_SHOWNORMAL };
  let verb_w = w::wide(verb); let file_w = w::wide(&file); let params_w = w::wide(&params);
  unsafe {
    let mut sei: w::SHELLEXECUTEINFOW = std::mem::zeroed();
    sei.cbSize = std::mem::size_of::<w::SHELLEXECUTEINFOW>() as u32;
    sei.fMask = w::SEE_MASK_NOCLOSEPROCESS;
    sei.lpVerb = verb_w.as_ptr();
    sei.lpFile = file_w.as_ptr();
    sei.lpParameters = params_w.as_ptr();
    sei.nShow = show;
    if w::ShellExecuteExW(&mut sei) != 0 {
      if wait_p && sei.hProcess != 0 {
        w::WaitForSingleObject(sei.hProcess, w::INFINITE);
        w::CloseHandle(sei.hProcess);
      }
    }
  }
}

fn split_command(s: &str) -> (String, String) {
  let s = s.trim();
  if let Some(rest) = s.strip_prefix('"') {
    if let Some(i) = rest.find('"') { return (rest[..i].to_string(), rest[i+1..].trim().to_string()); }
  }
  if let Some(i) = s.find(' ') { (s[..i].to_string(), s[i+1..].to_string()) } else { (s.to_string(), String::new()) }
}

pub fn open_url(url: &str) {
  let op = w::wide("open"); let u = w::wide(url);
  unsafe { w::ShellExecuteW(0, op.as_ptr(), u.as_ptr(), std::ptr::null(), std::ptr::null(), w::SW_SHOWNORMAL); }
}

fn explorer(cfg: &Config, op: &str, arg: &str, root: w::HWND) {
  unsafe {
    match op {
      "select" => {
        let p = expand(cfg, if arg.is_empty() { "%fullpath%" } else { arg }, root, false);
        let pw = w::wide(&p);
        let pidl = w::ILCreateFromPathW(pw.as_ptr());
        if !pidl.is_null() {
          let arr = [pidl as *const c_void];
          w::SHOpenFolderAndSelectItems(pidl, 1, arr.as_ptr(), 0);
          w::ILFree(pidl);
        }
      }
      "recyclebin" => {
        let mut flags = 0u32;
        if arg.to_ascii_lowercase().contains("noconfirmation") { flags |= 0x00000001; }
        if arg.to_ascii_lowercase().contains("noprogressui") { flags |= 0x00000002; }
        w::SHEmptyRecycleBin(0, std::ptr::null(), flags);
      }
      "turnoffmonitor" => { w::SendMessageW(0xFFFF, w::WM_SYSCOMMAND, w::SC_MONITORPOWER, 2); }
      "toggledesktopicons" => {
        let progman_cls = w::wide("Progman");
        let progman = w::FindWindowW(progman_cls.as_ptr(), std::ptr::null());
        let defview_cls = w::wide("SHELLDLL_DefView");
        let mut def = w::FindWindowExW(progman, 0, defview_cls.as_ptr(), std::ptr::null());
        if def == 0 {
          let mut found: Vec<w::HWND> = Vec::new();
          unsafe extern "system" fn cb(h: w::HWND, lp: isize) -> i32 {
            let out = &mut *(lp as *mut Vec<w::HWND>);
            let dview = w::wide("SHELLDLL_DefView");
            let d = w::FindWindowExW(h, 0, dview.as_ptr(), std::ptr::null());
            if d != 0 { out.push(d); }
            1
          }
          w::EnumWindows(Some(cb), &mut found as *mut _ as isize);
          if let Some(&d) = found.first() { def = d; }
        }
        if def != 0 { w::SendMessageW(def, w::WM_COMMAND, 0x7402, 0); }
      }
      _ => {}
    }
  }
}

fn reg_set(path: &str, name: &str, data: &str) {
  let (root, sub) = match path.split_once('\\') {
    Some((r, s)) => (r.to_ascii_lowercase(), s.to_string()),
    None => return,
  };
  let hk = match root.as_str() {
    "hklm" | "hkey_local_machine" => w::HKEY_LOCAL_MACHINE,
    "hkcr" | "hkey_classes_root" => w::HKEY_CLASSES_ROOT,
    "hku" | "hkey_users" => w::HKEY_USERS,
    "hkcc" | "hkey_current_config" => w::HKEY_CURRENT_CONFIG,
    _ => w::HKEY_CURRENT_USER,
  };
  unsafe {
    let mut hkey: isize = 0;
    let sub_w = w::wide(&sub);
    if w::RegCreateKeyExW(hk, sub_w.as_ptr(), 0, std::ptr::null(), 0, w::KEY_WRITE, std::ptr::null_mut(), &mut hkey, std::ptr::null_mut()) != 0 { return; }
    let name_w = w::wide(name);
    if data.is_empty() {
      w::RegDeleteValueW(hkey, name_w.as_ptr());
    } else {
      // w::wide 已附带结尾 NUL，字节数直接用 len*2（多写会带出堆垃圾字节）
      let d = w::wide(data);
      w::RegSetValueExW(hkey, name_w.as_ptr(), 0, w::REG_SZ, d.as_ptr() as *const u8, (d.len() * 2) as u32);
    }
    w::RegCloseKey(hkey);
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
