//! OSD 覆盖层：手势轨迹 / 通知横幅 / 输入法提示 / 大写锁定（分层窗口 + GDI 绘制）。
use crate::engine;
use crate::winapi as w;
use serde_json::Value;
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use std::sync::Mutex;

static H_TRACE: AtomicIsize = AtomicIsize::new(0);
static H_BANNER: AtomicIsize = AtomicIsize::new(0);
static H_IME: AtomicIsize = AtomicIsize::new(0);
static H_CAPS: AtomicIsize = AtomicIsize::new(0);
static TRACE_COLOR: Mutex<u32> = Mutex::new(0x004275E4);
/// 常驻轨迹画布（避免每帧分配 10MB DIB + 全屏扫 alpha）
static TRACE_SURF: Mutex<Option<Surface>> = Mutex::new(None);
/// 上一帧绘制区域（下一帧只清这一块）
static TRACE_DIRTY: Mutex<Option<(i32, i32, i32, i32)>> = Mutex::new(None);
static BANNER_TEXT: Mutex<(String, String, u32)> = Mutex::new((String::new(), String::new(), 0));
static IME_TEXT: Mutex<String> = Mutex::new(String::new());
static CAPS_TEXT: Mutex<String> = Mutex::new(String::new());
static TRACE_LABEL: Mutex<(String, bool)> = Mutex::new((String::new(), false));
static LAST_CAPS: Mutex<bool> = Mutex::new(false);
static LAST_ZH: Mutex<i32> = Mutex::new(-1);
static TRACE_FRAMES: AtomicUsize = AtomicUsize::new(0);

const TIMER_BANNER: usize = 9001;
const TIMER_IME_HIDE: usize = 9002;
const TIMER_CAPS_HIDE: usize = 9003;
const TIMER_IME_FOLLOW: usize = 9010;
const TIMER_CAPS_FOLLOW: usize = 9011;

fn log_osd(msg: &str) {
  if let Ok(exe) = std::env::current_exe() {
    if let Some(dir) = exe.parent() {
      use std::io::Write;
      if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("core.log")) {
        let _ = writeln!(f, "OSD {}", msg);
      }
    }
  }
}

fn rgb_parts(hex: &str) -> (u8, u8, u8) {
  let h = hex.trim_start_matches('#');
  if h.len() != 6 { return (228, 117, 66); }
  (u8::from_str_radix(&h[0..2], 16).unwrap_or(228),
   u8::from_str_radix(&h[2..4], 16).unwrap_or(117),
   u8::from_str_radix(&h[4..6], 16).unwrap_or(66))
}

pub fn init() {
  unsafe {
    let full = virtual_screen();
    H_TRACE.store(create_layer("MouseIncTrace", full.0, full.1, full.2, full.3, trace_wndproc), Ordering::SeqCst);
    H_BANNER.store(create_layer("MouseIncBanner", 0, 0, 400, 100, banner_wndproc), Ordering::SeqCst);
    H_IME.store(create_layer("MouseIncImeTip", 0, 0, 80, 48, ime_wndproc), Ordering::SeqCst);
    H_CAPS.store(create_layer("MouseIncCapsLed", 0, 0, 160, 48, caps_wndproc), Ordering::SeqCst);
    H_BRIGHT.store(create_layer("MouseIncBrightOsd", 0, 0, 360, 86, bright_wndproc), Ordering::SeqCst);
  }
}

fn virtual_screen() -> (i32, i32, i32, i32) {
  unsafe {
    (w::GetSystemMetrics(w::SM_XVIRTUALSCREEN), w::GetSystemMetrics(w::SM_YVIRTUALSCREEN),
     w::GetSystemMetrics(w::SM_CXVIRTUALSCREEN).max(1), w::GetSystemMetrics(w::SM_CYVIRTUALSCREEN).max(1))
  }
}

// ============ 分层窗口基础 ============

struct Surface { hdc: w::HDC, hbmp: w::HBITMAP, old: w::HGDIOBJ, bits: *mut u32, w: i32, h: i32 }
unsafe impl Send for Surface {}

fn make_surface(hwnd: w::HWND, wd: i32, ht: i32) -> Option<Surface> {
  unsafe {
    let screen = w::GetDC(0);
    let hdc = w::CreateCompatibleDC(screen);
    let bmi = w::BITMAPINFO {
      bmiHeader: w::BITMAPINFOHEADER {
        biSize: std::mem::size_of::<w::BITMAPINFOHEADER>() as u32,
        biWidth: wd, biHeight: -ht, biPlanes: 1, biBitCount: 32,
        biCompression: 0, biSizeImage: (wd*ht*4) as u32, ..Default::default()
      },
      bmiColors: [0; 3],
    };
    let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
    let hbmp = w::CreateDIBSection(hdc, &bmi, 0, &mut bits, 0, 0);
    if hbmp == 0 { w::DeleteDC(hdc); w::ReleaseDC(0, screen); return None; }
    let old = w::SelectObject(hdc, hbmp);
    // 清为全透明
    std::ptr::write_bytes(bits as *mut u8, 0, (wd*ht*4) as usize);
    w::ReleaseDC(0, screen);
    Some(Surface { hdc, hbmp, old, bits: bits as *mut u32, w: wd, h: ht })
  }
}

fn push_surface_raw(hwnd: w::HWND, s: &Surface, x: i32, y: i32) {
  unsafe {
    let pt_dst = w::POINT { x, y };
    let sz = (((s.h as isize) << 32) | (s.w as isize & 0xFFFFFFFF)) as isize;
    let pt_src = w::POINT { x: 0, y: 0 };
    let blend = w::BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
    w::UpdateLayeredWindow(hwnd, 0, &pt_dst, &sz, s.hdc, &pt_src, 0, &blend, w::LWA_ALPHA);
  }
}

fn push_surface(hwnd: w::HWND, s: &Surface, x: i32, y: i32) {
  // GDI 绘制后 alpha 全 0：按亮度补 alpha
  let n = (s.w * s.h) as usize;
  unsafe {
    for i in 0..n {
      let px = *s.bits.add(i);
      if px & 0x00FFFFFF != 0 {
        *s.bits.add(i) = px | 0xFF000000;
      }
    }
  }
  push_surface_raw(hwnd, s, x, y);
}

/// 把 DIB 中指定矩形清为全透明（避免每帧清整屏）。
fn clear_rect(s: &Surface, rc: (i32, i32, i32, i32)) {
  let x0 = rc.0.clamp(0, s.w); let y0 = rc.1.clamp(0, s.h);
  let x1 = rc.2.clamp(0, s.w); let y1 = rc.3.clamp(0, s.h);
  if x1 <= x0 || y1 <= y0 { return; }
  unsafe {
    for y in y0..y1 {
      let off = (y * s.w + x0) as usize;
      std::ptr::write_bytes(s.bits.add(off), 0, (x1 - x0) as usize * 4);
    }
  }
}

/// 只给指定矩形内的非黑像素补 alpha（轨迹面积极小，避免全屏 240 万像素扫描）。
fn alpha_rect(s: &Surface, rc: (i32, i32, i32, i32)) {
  let x0 = rc.0.clamp(0, s.w); let y0 = rc.1.clamp(0, s.h);
  let x1 = rc.2.clamp(0, s.w); let y1 = rc.3.clamp(0, s.h);
  if x1 <= x0 || y1 <= y0 { return; }
  unsafe {
    for y in y0..y1 {
      for x in x0..x1 {
        let p = s.bits.add((y * s.w + x) as usize);
        let px = *p;
        if px & 0x00FFFFFF != 0 { *p = px | 0xFF000000; }
      }
    }
  }
}

fn free_surface(s: Surface) {
  unsafe { w::SelectObject(s.hdc, s.old); w::DeleteObject(s.hbmp); w::DeleteDC(s.hdc); }
}

fn create_layer(cls: &str, x: i32, y: i32, wd: i32, ht: i32,
                proc_: unsafe extern "system" fn(w::HWND, u32, usize, isize) -> isize) -> w::HWND {
  unsafe {
    // 全部 wide() 绑定到具名变量，避免临时 Vec 释放后成为悬垂指针
    let cls_w = w::wide(cls);
    let title_w = w::wide(cls);
    let hinst = crate::engine::module_handle_pub();
    let wc = w::WNDCLASSEXW {
      cbSize: std::mem::size_of::<w::WNDCLASSEXW>() as u32,
      style: 0, lpfnWndProc: Some(proc_), cbClsExtra: 0, cbWndExtra: 0,
      hInstance: hinst,
      hIcon: 0, hCursor: 0, hbrBackground: 0, lpszMenuName: std::ptr::null(),
      lpszClassName: cls_w.as_ptr(), hIconSm: 0,
    };
    w::RegisterClassExW(&wc);
    w::CreateWindowExW(
      w::WS_EX_LAYERED | w::WS_EX_TRANSPARENT | w::WS_EX_TOPMOST | w::WS_EX_TOOLWINDOW | w::WS_EX_NOACTIVATE,
      cls_w.as_ptr(), title_w.as_ptr(), w::WS_POPUP, x, y, wd, ht, 0, 0,
      0, std::ptr::null_mut())
  }
}

// ============ 手势轨迹 ============

pub fn reset_gesture_color() {
  let (rand, draw) = engine::with_config(|c| {
    let mg = c.raw.get("MouseGesture");
    (mg.and_then(|x| x.get("RandColor")).and_then(Value::as_bool).unwrap_or(false),
     mg.and_then(|x| x.get("DrawColor")).and_then(Value::as_str).unwrap_or("#E47542").to_string())
  }).unwrap_or((false, "#E47542".into()));
  // COLORREF = 0x00BBGGRR（GDI 颜色字节序是 BGR，不能按 0xRRGGBB 打包）
  let c = if rand {
    let r = (pseudo_rand() % 180 + 50) as u32;
    let g = (pseudo_rand() % 180 + 50) as u32;
    let b = (pseudo_rand() % 180 + 50) as u32;
    r | (g << 8) | (b << 16)
  } else {
    let (r, g, b) = rgb_parts(&draw);
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
  };
  *TRACE_COLOR.lock().unwrap() = c;
}

fn pseudo_rand() -> u32 {
  use std::time::{SystemTime, UNIX_EPOCH};
  (SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(12345) >> 3) & 0xFFFF
}

pub fn render_trace() {
  let hwnd = H_TRACE.load(Ordering::SeqCst);
  if hwnd == 0 { return; }
  let (points, active) = engine::trace_points();
  let frame = TRACE_FRAMES.fetch_add(1, Ordering::SeqCst);
  if frame == 0 { log_osd(&format!("trace: first render pts={} active={}", points.len(), active)); }
  if points.len() < 2 { return; }
  let (sw, sy, vw, vh) = virtual_screen();
  let (draw_trace, width, arrow, draw_result, font_size, offset, fail_color) = engine::with_config(|c| {
    let mg = c.raw.get("MouseGesture");
    let gb = |k: &str, d: bool| mg.and_then(|x| x.get(k)).and_then(Value::as_bool).unwrap_or(d);
    let gi = |k: &str, d: i64| mg.and_then(|x| x.get(k)).and_then(Value::as_i64).unwrap_or(d);
    (gb("DrawTrace", true), gi("TraceWidth", 3).max(1) as i32, gb("TraceArrow", true),
     gb("DrawResult", true), gi("FontSize", 26) as i32, gi("Offset", 150) as i32,
     mg.and_then(|x| x.get("FailColor")).and_then(Value::as_str).unwrap_or("#CAD0D3").to_string())
  }).unwrap_or((true, 3, true, true, 26, 150, "#CAD0D3".into()));

  if !draw_trace && !draw_result { return; }

  // 常驻画布：尺寸不变就复用
  let mut guard = TRACE_SURF.lock().unwrap();
  let need_new = match guard.as_ref() { Some(s) => s.w != vw || s.h != vh, None => true };
  if need_new {
    if let Some(old) = guard.take() { free_surface(old); }
    *TRACE_DIRTY.lock().unwrap() = None;
    match make_surface(hwnd, vw, vh) {
      Some(s) => { *guard = Some(s); }
      None => return,
    }
  }
  let s = guard.as_ref().unwrap();

  // 先清上一帧脏区
  if let Some(prev) = TRACE_DIRTY.lock().unwrap().take() { clear_rect(s, prev); }

  let mut dirty: Option<(i32, i32, i32, i32)> = None;
  let mut grow = |rc: (i32, i32, i32, i32)| {
    dirty = Some(match dirty {
      Some(d) => (d.0.min(rc.0), d.1.min(rc.1), d.2.max(rc.2), d.3.max(rc.3)),
      None => rc,
    });
  };

  unsafe {
    if draw_trace {
      let color = *TRACE_COLOR.lock().unwrap();
      let pen = w::CreatePen(w::PS_SOLID, width, color);
      let old_pen = w::SelectObject(s.hdc, pen);
      let line_pad = width + 2;
      let arrow_pad = (6.0 * width as f64).max(10.0) as i32 + width + 3;
      for pair in points.windows(2) {
        let x0 = pair[0].x - sw; let y0 = pair[0].y - sy;
        let x1 = pair[1].x - sw; let y1 = pair[1].y - sy;
        w::MoveToEx(s.hdc, x0, y0, std::ptr::null_mut());
        w::LineTo(s.hdc, x1, y1);
        grow((x0.min(x1) - line_pad, y0.min(y1) - line_pad,
              x0.max(x1) + line_pad, y0.max(y1) + line_pad));
      }
      if arrow && points.len() >= 3 {
        let a = points[points.len()-3]; let b = points[points.len()-1];
        let ax = a.x - sw; let ay = a.y - sy; let bx = b.x - sw; let by = b.y - sy;
        draw_arrow(s.hdc, ax, ay, bx, by, width, color);
        grow((bx.min(ax) - arrow_pad, by.min(ay) - arrow_pad,
              bx.max(ax) + arrow_pad, by.max(ay) + arrow_pad));
      }
      w::SelectObject(s.hdc, old_pen);
      w::DeleteObject(pen);
    }
    if draw_result {
      let (label, matched) = TRACE_LABEL.lock().unwrap().clone();
      if !label.is_empty() {
        // TRACE_COLOR 是 COLORREF(0x00BBGGRR)
        let (cr, cg, cb) = if matched {
          let c = *TRACE_COLOR.lock().unwrap();
          ((c & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, ((c >> 16) & 0xFF) as u8)
        } else { rgb_parts(&fail_color) };
        let em = (font_size.max(14) as f64 * 1.45) as i32;
        // 结果文字：主屏水平居中、距底 Offset
        let cx = w::GetSystemMetrics(w::SM_CXSCREEN) / 2;
        let screen_bottom = w::GetSystemMetrics(w::SM_CYSCREEN);
        let cy = (screen_bottom - offset.clamp(30, (vh - 60).max(30))).max(0) - sy;
        draw_outlined_text(s.hdc, &label, cx, cy, em,
          (cr as u32) | ((cg as u32) << 8) | ((cb as u32) << 16));
        grow((0, cy - 8, vw, cy + em + 14));
      }
    }
    let _ = active;
  }

  if let Some(d) = dirty {
    alpha_rect(s, d);
    *TRACE_DIRTY.lock().unwrap() = Some(d);
  }
  // 关键：先显形并确保 TOPMOST 置顶，再 UpdateLayeredWindow 提交像素（隐藏状态下先提交在部分窗口之上不刷新）
  let vis_before = unsafe { w::IsWindowVisible(hwnd) } != 0;
  unsafe {
    if !vis_before {
      w::ShowWindow(hwnd, w::SW_SHOWNOACTIVATE);
      w::SetWindowPos(hwnd, w::HWND_TOPMOST, sw, sy, vw, vh, w::SWP_NOACTIVATE | w::SWP_SHOWWINDOW);
    }
  }
  push_surface_raw(hwnd, s, sw, sy);
  drop(guard);
  if frame == 0 || !vis_before {
    let fg = unsafe { w::GetForegroundWindow() };
    let mut rc = w::RECT::default();
    unsafe { w::GetWindowRect(hwnd, &mut rc); }
    let prev = unsafe { w::GetWindow(hwnd, 3) }; // GW_HWNDPREV
    let ex = unsafe { w::GetWindowLongPtrW(hwnd, w::GWL_EXSTYLE) };
    log_osd(&format!("trace: shown frame={} pts={} vis_before={} vis_after={} rect={},{} {}x{} fg=0x{:X} prev=0x{:X} ex=0x{:X}",
      frame, points.len(), vis_before, unsafe { w::IsWindowVisible(hwnd) != 0 },
      rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top, fg, prev, ex));
  }
}

fn draw_arrow(hdc: w::HDC, ax: i32, ay: i32, bx: i32, by: i32, width: i32, color: u32) {
  unsafe {
    let dx = (bx - ax) as f64; let dy = (by - ay) as f64;
    let len = (dx*dx + dy*dy).sqrt();
    if len < 1.0 { return; }
    let ux = dx / len; let uy = dy / len;
    let size = (6.0 * width as f64).max(10.0);
    let px = -uy; let py = ux;
    let tipx = bx as f64; let tipy = by as f64;
    let p1x = (tipx - ux*size + px*size*0.6) as i32;
    let p1y = (tipy - uy*size + py*size*0.6) as i32;
    let p2x = (tipx - ux*size - px*size*0.6) as i32;
    let p2y = (tipy - uy*size - py*size*0.6) as i32;
    let pen = w::CreatePen(w::PS_SOLID, width, color);
    let old = w::SelectObject(hdc, pen);
    w::MoveToEx(hdc, p1x, p1y, std::ptr::null_mut());
    w::LineTo(hdc, tipx as i32, tipy as i32);
    w::MoveToEx(hdc, p2x, p2y, std::ptr::null_mut());
    w::LineTo(hdc, tipx as i32, tipy as i32);
    w::SelectObject(hdc, old);
    w::DeleteObject(pen);
  }
}

/// 白字 + 彩色描边（原版效果：先描边后白字）
fn draw_outlined_text(hdc: w::HDC, text: &str, cx: i32, cy: i32, em: i32, stroke: u32) {
  let wide = w::wide(text);
  unsafe {
    let font = w::CreateFontW_manual(-em, 700);
    let old = w::SelectObject(hdc, font);
    w::SetBkMode(hdc, w::TRANSPARENT);
    let len = w::lstrlenW(wide.as_ptr());
    // 先量宽，使文字水平居中
    let mut sz = w::SIZEL::default();
    w::GetTextExtentPoint32W(hdc, wide.as_ptr(), len, &mut sz);
    let ox = cx - sz.cx / 2;
    w::SetTextColor(hdc, stroke);
    for (dx, dy) in [(-3,0),(3,0),(0,-3),(0,3),(-2,-2),(2,-2),(-2,2),(2,2)] {
      w::TextOutW(hdc, ox + dx, cy + dy, wide.as_ptr(), len);
    }
    w::SetTextColor(hdc, 0x00FFFFFF);
    w::TextOutW(hdc, ox, cy, wide.as_ptr(), len);
    w::SelectObject(hdc, old);
    w::DeleteObject(font);
  }
}

fn text_size_mw(text: &str, px: i32) -> (i32, i32) {
  // 粗略估算：中文字宽 ≈ px，ASCII ≈ px*0.55
  let mut wpx = 0f64;
  for ch in text.chars() {
    let c = ch as u32;
    wpx += if c >= 0x2E80 { px as f64 } else { px as f64 * 0.55 };
  }
  (wpx.ceil() as i32, (px as f64 * 1.4).ceil() as i32)
}

/// 圆角矩形 pill
fn draw_pill(hdc: w::HDC, x: i32, y: i32, cw: i32, ch: i32, radius: i32, color: u32) {
  unsafe {
    let brush = w::CreateSolidBrush(color);
    let rgn = w::CreateRoundRectRgn(x, y, x + cw + 1, y + ch + 1, radius, radius);
    // 用 Ellipse/Rectangle 组合简化：直接填充圆角区
    w::SelectObject(hdc, brush);
    let pen = w::CreatePen(w::PS_SOLID, 1, color);
    let oldp = w::SelectObject(hdc, pen);
    w::Ellipse(hdc, x, y, x + radius*2, y + radius*2);
    w::Rectangle(hdc, x + radius, y, x + cw - radius, y + ch);
    w::Rectangle(hdc, x, y + radius, x + cw, y + ch - radius);
    w::SelectObject(hdc, oldp);
    w::SelectObject(hdc, brush);
    w::DeleteObject(pen);
    w::DeleteObject(brush);
    let _ = rgn;
  }
}

// ============ 通知横幅 ============

pub fn show_banner(title: &str, text: &str, duration_ms: u32) {
  let hwnd = H_BANNER.load(Ordering::SeqCst);
  if hwnd == 0 { return; }
  *BANNER_TEXT.lock().unwrap() = (title.to_string(), text.to_string(), duration_ms);
  let (tw, th) = text_size_mw(title, 15);
  let (bw, bh) = text_size_mw(text, 14);
  let wndw = ((tw.max(bw) + 36) as i32).clamp(220, 390);
  let wndh = ((th + bh + 28) as i32).clamp(68, 160);
  unsafe {
    let mut wa = w::RECT::default();
    w::SystemParametersInfoW(w::SPI_GETWORKAREA, 0, (&mut wa as *mut w::RECT) as *mut core::ffi::c_void, 0);
    let x = wa.right - wndw - 10;
    let y = wa.bottom - wndh - 10;
    w::SetWindowPos(hwnd, w::HWND_TOPMOST, x, y, wndw, wndh, w::SWP_NOACTIVATE);
    draw_banner(hwnd, wndw, wndh);
    w::ShowWindow(hwnd, w::SW_SHOWNOACTIVATE);
    w::SetTimer(hwnd, TIMER_BANNER, duration_ms.max(400), std::ptr::null_mut());
  }
}

fn draw_banner(hwnd: w::HWND, wndw: i32, wndh: i32) {
  let (title, text, _) = BANNER_TEXT.lock().unwrap().clone();
  let Some(s) = make_surface(hwnd, wndw, wndh) else { return; };
  unsafe {
    // 背景卡片 + 边框
    w::SetBkMode(s.hdc, w::TRANSPARENT);
    let bg = w::CreateSolidBrush(0x001F1F1F);
    let old = w::SelectObject(s.hdc, bg);
    w::Rectangle(s.hdc, 0, 0, wndw + 1, wndh + 1);
    w::SelectObject(s.hdc, old);
    w::DeleteObject(bg);
  }
  unsafe {
    let font_t = w::CreateFontW_manual(-15, 700);
    let font_b = w::CreateFontW_manual(-14, 400);
    let old = w::SelectObject(s.hdc, font_t);
    w::SetTextColor(s.hdc, 0x00FFFFFF);
    let t = w::wide(&title);
    w::TextOutW(s.hdc, 16, 11, t.as_ptr(), w::lstrlenW(t.as_ptr()));
    w::SelectObject(s.hdc, font_b);
    w::SetTextColor(s.hdc, 0x00D7D7D7);
    let b = w::wide(&text);
    w::TextOutW(s.hdc, 16, 32, b.as_ptr(), w::lstrlenW(b.as_ptr()));
    w::SelectObject(s.hdc, old);
    w::DeleteObject(font_t); w::DeleteObject(font_b);
  }
  // 边框
  push_surface(hwnd, &s, 0, 0);
  free_surface(s);
}

unsafe extern "system" fn banner_wndproc(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
  match msg {
    w::WM_TIMER if wp == TIMER_BANNER => { w::KillTimer(h, TIMER_BANNER); w::ShowWindow(h, w::SW_HIDE); 0 }
    w::WM_CLOSE => 0,
    _ => w::DefWindowProcW(h, msg, wp, lp),
  }
}

// ============ 按键回显 ============

pub fn key_chord_text(vk: u16, scan: u16, extended: bool) -> String {
  let mut s = String::new();
  unsafe {
    if (w::GetAsyncKeyState(w::VK_CONTROL as i32) & 0x8000u16 as i16) != 0 { s.push_str("Ctrl + "); }
    if (w::GetAsyncKeyState(w::VK_MENU as i32) & 0x8000u16 as i16) != 0 { s.push_str("Alt + "); }
    if (w::GetAsyncKeyState(w::VK_SHIFT as i32) & 0x8000u16 as i16) != 0 { s.push_str("Shift + "); }
    if (w::GetAsyncKeyState(w::VK_LWIN as i32) & 0x8000u16 as i16) != 0
      || (w::GetAsyncKeyState(w::VK_RWIN as i32) & 0x8000u16 as i16) != 0 { s.push_str("Win + "); }
  }
  let mut name = [0u16; 64];
  let lparam = ((scan as i32) << 16) | (if extended { 1 << 24 } else { 0 });
  let n = unsafe { w::GetKeyNameTextW(lparam, name.as_mut_ptr(), 64) };
  if n > 0 { s.push_str(&String::from_utf16_lossy(&name[..n as usize])); }
  else { s.push_str(&format!("VK{}", vk)); }
  s
}

pub fn show_keycast(chord: &str, duration_ms: u32) {
  let hwnd = H_BANNER.load(Ordering::SeqCst);
  if hwnd == 0 { return; }
  let (kc_x, kc_y, fs, bg, tc, sc, fade) = engine::with_config(|c| {
    let k = c.raw.get("Keycast");
    let gi = |key: &str, d: i64| k.and_then(|x| x.get(key)).and_then(Value::as_i64).unwrap_or(d) as i32;
    let gs = |key: &str, d: &str| k.and_then(|x| x.get(key)).and_then(Value::as_str).unwrap_or(d).to_string();
    (gi("X", 40), gi("Y", 84), gi("FontSize", 24), gs("BackgroundColor", "#353535"),
     gs("TextColor", "#FFFFFF"), gs("TextShadowColor", "#141414"), gi("Fade", 5))
  }).unwrap_or((40, 84, 24, "#353535".into(), "#FFFFFF".into(), "#141414".into(), 5));
  let _ = fade;
  let (tw, th) = text_size_mw(chord, fs);
  let wndw = (tw + 36).clamp(80, 900);
  let wndh = (th + 22).clamp(40, 180);
  unsafe {
    let sw = w::GetSystemMetrics(w::SM_CXSCREEN);
    let sh = w::GetSystemMetrics(w::SM_CYSCREEN);
    let x = (sw * kc_x.clamp(5, 95) / 100) - wndw / 2;
    let y = (sh * kc_y.clamp(5, 95) / 100) - wndh / 2;
    w::SetWindowPos(hwnd, w::HWND_TOPMOST, x, y, wndw, wndh, w::SWP_NOACTIVATE);
    let Some(s) = make_surface(hwnd, wndw, wndh) else { return; };
    let (br, bg_, bb) = rgb_parts(&bg);
    draw_pill(s.hdc, 0, 0, wndw, wndh, 10, (br as u32)|((bg_ as u32)<<8)|((bb as u32)<<16));
    let font = w::CreateFontW_manual(-fs, 700);
    let old = w::SelectObject(s.hdc, font);
    w::SetBkMode(s.hdc, w::TRANSPARENT);
    let wtext = w::wide(chord);
    let (cr, cg, cb2) = rgb_parts(&tc);
    let (sr, sg, sb) = rgb_parts(&sc);
    w::SetTextColor(s.hdc, (sr as u32)|((sg as u32)<<8)|((sb as u32)<<16));
    w::TextOutW(s.hdc, 18 + 2, (wndh - th)/2 + 2, wtext.as_ptr(), w::lstrlenW(wtext.as_ptr()));
    w::SetTextColor(s.hdc, (cr as u32)|((cg as u32)<<8)|((cb2 as u32)<<16));
    w::TextOutW(s.hdc, 18, (wndh - th)/2, wtext.as_ptr(), w::lstrlenW(wtext.as_ptr()));
    w::SelectObject(s.hdc, old); w::DeleteObject(font);
    push_surface(hwnd, &s, 0, 0);
    free_surface(s);
    w::ShowWindow(hwnd, w::SW_SHOWNOACTIVATE);
    w::SetTimer(hwnd, TIMER_BANNER, duration_ms.max(400), std::ptr::null_mut());
  }
}

// ============ IME / CapsLock ============

pub fn caps_lock_on() -> bool { unsafe { (w::GetKeyState(w::VK_CAPITAL as i32) & 1) != 0 } }

pub fn send_caps_toggle() {
  for up in [false, true] {
    let mut inp = w::INPUT::key(w::KEYBDINPUT {
      wVk: w::VK_CAPITAL, wScan: 0,
      dwFlags: if up { w::KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: 0,
    });
    unsafe { w::SendInput(1, &mut inp, std::mem::size_of::<w::INPUT>() as i32); }
  }
}

pub fn update_ime_and_caps(silent_init: bool) {
  if engine::is_paused() { return; }
  let caps = caps_lock_on();
  let (caps_enabled, caps_unlock, show_ime) = engine::with_config(|c| (
    c.get_bool("CapsLockLed", false), c.get_bool("CapsUnlock", false), c.get_bool("ShowIme", false)))
    .unwrap_or((false, false, false));
  let mut last = LAST_CAPS.lock().unwrap();
  let changed = *last != caps;
  *last = caps;
  if changed || silent_init {
    if caps_enabled && changed && !silent_init { show_caps_led(); }
    if caps && caps_unlock {
      let hwnd = engine::main_hwnd();
      unsafe { if hwnd != 0 { w::SetTimer(hwnd, crate::engine::TIMER_CAPS_UNLOCK, 30000, std::ptr::null_mut()); } }
    } else {
      let hwnd = engine::main_hwnd();
      unsafe { if hwnd != 0 { w::KillTimer(hwnd, crate::engine::TIMER_CAPS_UNLOCK); } }
    }
  }
  if show_ime {
    unsafe {
      let fg = w::GetForegroundWindow();
      let ime = w::ImmGetDefaultIMEWnd(fg);
      if ime != 0 {
        let mut out: usize = 0;
        let ok = w::SendMessageTimeoutW(ime, w::WM_IME_CONTROL, w::IMC_GETCONVERSIONMODE, 0, w::SMTO_ABORTIFHUNG, 60, &mut out);
        if ok != 0 {
          let zh = if (out & 1) != 0 { 1 } else { 0 };
          let mut lz = LAST_ZH.lock().unwrap();
          if *lz != zh {
            let first = *lz == -1;
            *lz = zh;
            if !first || silent_init { drop(lz); show_ime_tip(if zh == 1 { "中" } else { "英" }); }
          }
        }
      }
    }
  }
}

fn show_caps_led() {
  let hwnd = H_CAPS.load(Ordering::SeqCst);
  if hwnd == 0 { return; }
  let on = caps_lock_on();
  *CAPS_TEXT.lock().unwrap() = if on { "A".into() } else { "a".into() };
  unsafe {
    let mut pt = w::POINT::default(); w::GetCursorPos(&mut pt);
    let offset = 16;
    w::SetWindowPos(hwnd, w::HWND_TOPMOST, pt.x + 16, pt.y + offset, 46, 34, w::SWP_NOACTIVATE);
    let Some(s) = make_surface(hwnd, 46, 34) else { return; };
    draw_pill(s.hdc, 0, 0, 46, 34, 8, 0x00E47542);
    let font = w::CreateFontW_manual(-16, 700);
    let old = w::SelectObject(s.hdc, font);
    w::SetBkMode(s.hdc, w::TRANSPARENT);
    w::SetTextColor(s.hdc, 0x00FFFFFF);
    let t = w::wide(if on { "A" } else { "a" });
    w::TextOutW(s.hdc, 16, 8, t.as_ptr(), w::lstrlenW(t.as_ptr()));
    w::SelectObject(s.hdc, old); w::DeleteObject(font);
    push_surface(hwnd, &s, pt.x + 16, pt.y + offset);
    free_surface(s);
    w::ShowWindow(hwnd, w::SW_SHOWNOACTIVATE);
    w::SetWindowPos(hwnd, w::HWND_TOPMOST, pt.x + 16, pt.y + offset, 46, 34, w::SWP_NOACTIVATE | w::SWP_SHOWWINDOW);
    w::SetTimer(hwnd, TIMER_CAPS_HIDE, 950, std::ptr::null_mut());
    w::SetTimer(hwnd, TIMER_CAPS_FOLLOW, 16, std::ptr::null_mut());
  }
}

fn show_ime_tip(text: &str) {
  let hwnd = H_IME.load(Ordering::SeqCst);
  if hwnd == 0 { return; }
  *IME_TEXT.lock().unwrap() = text.to_string();
  unsafe {
    let mut pt = w::POINT::default(); w::GetCursorPos(&mut pt);
    let Some(s) = make_surface(hwnd, 46, 34) else { return; };
    draw_pill(s.hdc, 0, 0, 46, 34, 8, 0x00E47542);
    let font = w::CreateFontW_manual(-16, 700);
    let old = w::SelectObject(s.hdc, font);
    w::SetBkMode(s.hdc, w::TRANSPARENT);
    w::SetTextColor(s.hdc, 0x00FFFFFF);
    let t = w::wide(text);
    w::TextOutW(s.hdc, 14, 8, t.as_ptr(), w::lstrlenW(t.as_ptr()));
    w::SelectObject(s.hdc, old); w::DeleteObject(font);
    push_surface(hwnd, &s, pt.x + 16, pt.y + 16);
    free_surface(s);
    w::SetWindowPos(hwnd, w::HWND_TOPMOST, pt.x + 16, pt.y + 16, 46, 34, w::SWP_NOACTIVATE | w::SWP_SHOWWINDOW);
    w::SetTimer(hwnd, TIMER_IME_HIDE, 950, std::ptr::null_mut());
    w::SetTimer(hwnd, TIMER_IME_FOLLOW, 16, std::ptr::null_mut());
  }
}

pub fn hide_trace() {
  let hwnd = H_TRACE.load(Ordering::SeqCst);
  if hwnd == 0 { return; }
  let vis = unsafe { w::IsWindowVisible(hwnd) } != 0;
  let frames = TRACE_FRAMES.swap(0, Ordering::SeqCst);
  unsafe { w::ShowWindow(hwnd, w::SW_HIDE); }
  log_osd(&format!("trace: hide vis={} frames={}", vis, frames));
}

pub fn set_trace_label(label: &str, matched: bool) {
  *TRACE_LABEL.lock().unwrap() = (label.to_string(), matched);
}

unsafe extern "system" fn trace_wndproc(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
  match msg {
    w::WM_CLOSE => 0,
    _ => w::DefWindowProcW(h, msg, wp, lp),
  }
}
unsafe extern "system" fn ime_wndproc(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
  match msg {
    w::WM_TIMER if wp == TIMER_IME_HIDE => { w::KillTimer(h, TIMER_IME_HIDE); w::KillTimer(h, TIMER_IME_FOLLOW); w::ShowWindow(h, w::SW_HIDE); 0 }
    w::WM_TIMER if wp == TIMER_IME_FOLLOW => {
      let mut pt = w::POINT::default(); w::GetCursorPos(&mut pt);
      w::SetWindowPos(h, w::HWND_TOPMOST, pt.x + 16, pt.y + 16, 46, 34, w::SWP_NOACTIVATE);
      0
    }
    w::WM_CLOSE => 0,
    _ => w::DefWindowProcW(h, msg, wp, lp),
  }
}
unsafe extern "system" fn caps_wndproc(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
  match msg {
    w::WM_TIMER if wp == TIMER_CAPS_HIDE => { w::KillTimer(h, TIMER_CAPS_HIDE); w::KillTimer(h, TIMER_CAPS_FOLLOW); w::ShowWindow(h, w::SW_HIDE); 0 }
    w::WM_TIMER if wp == TIMER_CAPS_FOLLOW => {
      let mut pt = w::POINT::default(); w::GetCursorPos(&mut pt);
      w::SetWindowPos(h, w::HWND_TOPMOST, pt.x + 16, pt.y + 16, 46, 34, w::SWP_NOACTIVATE);
      0
    }
    w::WM_CLOSE => 0,
    _ => w::DefWindowProcW(h, msg, wp, lp),
  }
}

// ============ 亮度提示（仿系统音量 OSD）============

static H_BRIGHT: AtomicIsize = AtomicIsize::new(0);
static BRIGHT_VALUE: Mutex<i32> = Mutex::new(0);
const TIMER_BRIGHT_HIDE: usize = 9004;

/// 显示亮度提示：圆角深色卡片 + 太阳图标 + 进度条 + 百分比，样式贴近系统音量 OSD。
pub fn show_brightness_osd(percent: i32) {
  let hwnd = H_BRIGHT.load(Ordering::SeqCst);
  if hwnd == 0 { return; }
  *BRIGHT_VALUE.lock().unwrap() = percent.clamp(0, 100);
  unsafe {
    let dpi = {
      let hdc = w::GetDC(0);
      let d = if hdc != 0 { w::GetDeviceCaps(hdc, w::LOGPIXELSY) } else { 96 };
      if hdc != 0 { w::ReleaseDC(0, hdc); }
      if d > 0 { d } else { 96 }
    };
    let sc = |v: i32| (v * dpi + 48) / 96;
    let wd = sc(360);
    let ht = sc(86);
    let mut wa = w::RECT::default();
    w::SystemParametersInfoW(w::SPI_GETWORKAREA, 0, (&mut wa as *mut w::RECT) as *mut core::ffi::c_void, 0);
    // 与系统音量 OSD 类似：水平居中、靠下
    let x = wa.left + (wa.right - wa.left - wd) / 2;
    let y = wa.bottom - ht - sc(64);
    w::SetWindowPos(hwnd, w::HWND_TOPMOST, x, y, wd, ht, w::SWP_NOACTIVATE);
    draw_brightness(hwnd, wd, ht, dpi);
    w::ShowWindow(hwnd, w::SW_SHOWNOACTIVATE);
    w::SetTimer(hwnd, TIMER_BRIGHT_HIDE, 1200, std::ptr::null_mut());
  }
}

fn draw_brightness(hwnd: w::HWND, wd: i32, ht: i32, dpi: i32) {
  let pct = *BRIGHT_VALUE.lock().unwrap();
  let sc = |v: i32| (v * dpi + 48) / 96;
  unsafe {
    let Some(surf) = make_surface(hwnd, wd, ht) else { return; };
    let hdc = surf.hdc;
    // 卡片底色
    let card = w::CreateSolidBrush(0x002B2B2B);
    let oldb = w::SelectObject(hdc, card);
    w::Rectangle(hdc, 0, 0, wd + 1, ht + 1);
    w::SelectObject(hdc, oldb);
    w::DeleteObject(card);

    // 太阳图标（圆 + 8 根射线）
    let cx = sc(38); let cy = ht / 2; let r = sc(9);
    let sun = w::CreateSolidBrush(0x00EAEAEA);
    let old2 = w::SelectObject(hdc, sun);
    w::Ellipse(hdc, cx - r, cy - r, cx + r, cy + r);
    let pen = w::CreatePen(w::PS_SOLID, sc(2).max(1), 0x00EAEAEA);
    let oldp = w::SelectObject(hdc, pen);
    for i in 0..8 {
      let ang = (i as f64) * std::f64::consts::PI / 4.0;
      let r1 = (r as f64) + sc(4) as f64;
      let r2 = (r as f64) + sc(9) as f64;
      let x1 = cx as f64 + r1 * ang.cos();
      let y1 = cy as f64 + r1 * ang.sin();
      let x2 = cx as f64 + r2 * ang.cos();
      let y2 = cy as f64 + r2 * ang.sin();
      w::MoveToEx(hdc, x1 as i32, y1 as i32, std::ptr::null_mut());
      w::LineTo(hdc, x2 as i32, y2 as i32);
    }
    w::SelectObject(hdc, oldp);
    w::SelectObject(hdc, old2);
    w::DeleteObject(pen);
    w::DeleteObject(sun);

    // 进度条
    let bar_x = sc(72);
    let bar_w = wd - bar_x - sc(78);
    let bar_h = sc(8);
    let bar_y = (ht - bar_h) / 2;
    let track = w::CreateSolidBrush(0x00555555);
    let old3 = w::SelectObject(hdc, track);
    w::Rectangle(hdc, bar_x, bar_y, bar_x + bar_w, bar_y + bar_h);
    w::SelectObject(hdc, old3);
    w::DeleteObject(track);

    let fill_w = (bar_w as i64 * pct as i64 / 100) as i32;
    if fill_w > 0 {
      let fill = w::CreateSolidBrush(0x00EAEAEA);
      let old4 = w::SelectObject(hdc, fill);
      w::Rectangle(hdc, bar_x, bar_y, bar_x + fill_w, bar_y + bar_h);
      w::SelectObject(hdc, old4);
      w::DeleteObject(fill);
    }

    // 百分比数字
    let font = w::CreateFontW_manual(-sc(22), 600);
    let oldf = w::SelectObject(hdc, font);
    w::SetBkMode(hdc, w::TRANSPARENT);
    w::SetTextColor(hdc, 0x00FFFFFF);
    let txt = w::wide(&format!("{}", pct));
    let n = (txt.len() as i32 - 1).max(0);
    let mut sz = w::SIZEL::default();
    w::GetTextExtentPoint32W(hdc, txt.as_ptr(), n, &mut sz);
    let tx = wd - sc(22) - sz.cx;
    w::TextOutW(hdc, tx, (ht - sz.cy) / 2, txt.as_ptr(), n);
    w::SelectObject(hdc, oldf);
    w::DeleteObject(font);

    push_surface(hwnd, &surf, 0, 0);
    let rgn = w::CreateRoundRectRgn(0, 0, wd + 1, ht + 1, sc(16), sc(16));
    w::SetWindowRgn(hwnd, rgn, 1);
  }
}

unsafe extern "system" fn bright_wndproc(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
  match msg {
    w::WM_TIMER if wp == TIMER_BRIGHT_HIDE => {
      unsafe { w::KillTimer(h, TIMER_BRIGHT_HIDE); w::ShowWindow(h, w::SW_HIDE); }
      0
    }
    _ => unsafe { w::DefWindowProcW(h, msg, wp, lp) },
  }
}