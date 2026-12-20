//! 截图 / 区域截取 / 贴图 / 画中画 / 二维码。
use crate::config::Config;
use crate::engine;
use crate::winapi as w;
use std::sync::Mutex;

// 贴图窗口不再使用阴影边距（主人反馈蓝框难看，已改为纯图片显示）

struct SelectState {
  start: w::POINT, end: w::POINT, dragging: bool, accepted: bool,
  screen_bmp: w::HBITMAP,
}
static SEL: Mutex<Option<Box<SelectState>>> = Mutex::new(None);

pub fn screenshot_action(cfg: &Config, kind: &str, mode: &str, flags: &str, target: w::HWND,
                         gesture_rect: w::RECT, has_rect: bool) {
  let mode = mode.to_ascii_lowercase();
  let draw_cursor = flags.to_ascii_lowercase().contains("drawcursor");
  let rc = match kind {
    "snapshot" => match select_region() { Some(r) => r, None => return },
    "screenshothq" => {
      unsafe {
        let root = w::GetAncestor(w::GetForegroundWindow(), w::GA_ROOT);
        let mut r = w::RECT::default();
        if root == 0 || w::GetWindowRect(root, &mut r) == 0 { return; }
        r
      }
    }
    _ => {
      let wd = gesture_rect.right - gesture_rect.left;
      let ht = gesture_rect.bottom - gesture_rect.top;
      if has_rect && wd >= 16 && ht >= 16 { gesture_rect } else {
        unsafe {
          let root = w::GetAncestor(target, w::GA_ROOT);
          let mut r = w::RECT::default();
          if root == 0 || w::GetWindowRect(root, &mut r) == 0 { return; }
          r
        }
      }
    }
  };
  if rc.right - rc.left < 4 || rc.bottom - rc.top < 4 { return; }

  // 关键：手势轨迹 / 预览文字是我们自己的全屏分层窗口，截屏用 CAPTUREBLT 会把它一起截进去
  // （逆时针画方贴图时会看到手势线）。截屏前先隐藏轨迹，并等 1~2 个合成帧确保从屏幕消失。
  // 仅在基于手势框截取（has_rect）或贴图/OCR 等需要干净画面时隐藏，普通截图也一并隐藏更稳妥。
  crate::osd::hide_trace();
  std::thread::sleep(std::time::Duration::from_millis(40));

  if mode == "pip" { create_pip(rc); return; }
  let Some(hbm) = capture(rc, draw_cursor) else { return; };
  match mode.as_str() {
    "stick" | "reference" => create_stick(hbm, rc.left, rc.top),
    "tofile" => save_bitmap_dialog(hbm),
    "ocr" => { crate::engine::log_diag(&format!("snapshot: ocr rect={},{} {}x{}", rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top)); crate::ocr::from_bitmap(hbm); }
    // SetClipboardData 成功后位图所有权归系统，不能再 DeleteObject（否则剪贴板里是悬空位图，
    // 跨进程粘贴取不到图）。to_clipboard 返回是否成功；仅失败（系统未接管）时才释放 hbm 防泄漏。
    _ => {
      if !to_clipboard(hbm) { delete_bitmap(hbm); crate::engine::log_diag("snapshot: to_clipboard failed"); }
      else { crate::osd::show_banner("MouseInc", "Screenshot copied to clipboard", 2000); }
    }
  }
  let _ = cfg;
}

fn delete_bitmap(h: w::HBITMAP) { unsafe { w::DeleteObject(h); } }

fn capture(rc: w::RECT, draw_cursor: bool) -> Option<w::HBITMAP> {
  let wd = rc.right - rc.left; let ht = rc.bottom - rc.top;
  unsafe {
    let screen = w::GetDC(0);
    let mem = w::CreateCompatibleDC(screen);
    let bmp = w::CreateCompatibleBitmap(screen, wd, ht);
    let old = w::SelectObject(mem, bmp);
    w::BitBlt(mem, 0, 0, wd, ht, screen, rc.left, rc.top, 0x00CC0020 | 0x40000000);
    if draw_cursor {
      let mut ci = w::CURSORINFO { cbSize: std::mem::size_of::<w::CURSORINFO>() as u32, ..Default::default() };
      if w::GetCursorInfo(&mut ci) != 0 && (ci.flags & 1) != 0 {
        w::DrawIconEx(mem, ci.ptScreenPos.x - rc.left, ci.ptScreenPos.y - rc.top, ci.hCursor, 0, 0, 0, 0, 3);
      }
    }
    w::SelectObject(mem, old);
    w::DeleteDC(mem);
    w::ReleaseDC(0, screen);
    Some(bmp)
  }
}

/// 把位图放入剪贴板；成功返回 true（此后位图所有权归系统，调用方不得再释放）。
/// 剪贴板可能被其它进程/本进程其它线程瞬时占用（OpenClipboard 成功但 SetClipboardData 报 1418），
/// 用「整套 Open→Empty→Set」重试几次以避开竞争；全部失败返回 false（所有权仍在调用方）。
fn to_clipboard(hbm: w::HBITMAP) -> bool {
  const CF_BITMAP: u32 = 2;
  unsafe {
    for _ in 0..10 {
      if w::OpenClipboard(0) == 0 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        continue;
      }
      w::EmptyClipboard();
      let set = w::SetClipboardData(CF_BITMAP, hbm as isize);
      w::CloseClipboard();
      if set != 0 { return true; }
      std::thread::sleep(std::time::Duration::from_millis(20));
    }
    false
  }
}

fn save_bitmap_dialog(hbm: w::HBITMAP) {
  // 原版：GDI+ 编码 PNG，默认名 MouseInc_Screenshot.png，弹保存对话框
  crate::gdiplus::save_png_dialog(hbm, "MouseInc_Screenshot.png");
  delete_bitmap(hbm);
}

// ---------- 区域选择 ----------
fn select_region() -> Option<w::RECT> {
  unsafe {
    let vx = w::GetSystemMetrics(w::SM_XVIRTUALSCREEN);
    let vy = w::GetSystemMetrics(w::SM_YVIRTUALSCREEN);
    let vw = w::GetSystemMetrics(w::SM_CXVIRTUALSCREEN).max(1);
    let vh = w::GetSystemMetrics(w::SM_CYVIRTUALSCREEN).max(1);
    let full = w::RECT { left: vx, top: vy, right: vx + vw, bottom: vy + vh };
    let screen_bmp = capture(full, false)?;

    let cls = w::wide("MouseIncRegionSelector");
    let wc = w::WNDCLASSEXW {
      cbSize: std::mem::size_of::<w::WNDCLASSEXW>() as u32,
      style: 0, lpfnWndProc: Some(sel_proc), cbClsExtra: 0, cbWndExtra: 0,
      hInstance: crate::engine::module_handle_pub(),
      hIcon: 0, hCursor: w::LoadCursorW(0, 32515), hbrBackground: 0,
      lpszMenuName: std::ptr::null(), lpszClassName: cls.as_ptr(), hIconSm: 0,
    };
    w::RegisterClassExW(&wc);
    let empty_title = w::wide("");
    let hwnd = w::CreateWindowExW(w::WS_EX_TOPMOST | w::WS_EX_TOOLWINDOW, cls.as_ptr(), empty_title.as_ptr(),
      w::WS_POPUP | w::WS_VISIBLE, vx, vy, vw, vh, 0, 0, 0, std::ptr::null_mut());
    if hwnd == 0 { w::DeleteObject(screen_bmp); return None; }
    *SEL.lock().unwrap() = Some(Box::new(SelectState {
      start: w::POINT { x: 0, y: 0 }, end: w::POINT { x: 0, y: 0 }, dragging: false, accepted: false, screen_bmp
    }));
    let mut msg = w::MSG::default();
    while w::IsWindow(hwnd) != 0 && w::GetMessageW(&mut msg, 0, 0, 0) > 0 {
      w::TranslateMessage(&msg); w::DispatchMessageW(&msg);
    }
    let st = SEL.lock().unwrap().take();
    if let Some(s) = st {
      w::DeleteObject(s.screen_bmp);
      if s.accepted {
        let (x1, x2) = if s.start.x < s.end.x { (s.start.x, s.end.x) } else { (s.end.x, s.start.x) };
        let (y1, y2) = if s.start.y < s.end.y { (s.start.y, s.end.y) } else { (s.end.y, s.start.y) };
        if x2 - x1 >= 5 && y2 - y1 >= 5 {
          return Some(w::RECT { left: x1, top: y1, right: x2, bottom: y2 });
        }
      }
    }
    None
  }
}

unsafe extern "system" fn sel_proc(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
  match msg {
    w::WM_LBUTTONDOWN => {
      if let Some(s) = SEL.lock().unwrap().as_mut() {
        s.dragging = true;
        let mut pt = w::POINT::default(); w::GetCursorPos(&mut pt);
        s.start = pt; s.end = pt;
      }
      w::SetCapture(h);
      w::InvalidateRect(h, std::ptr::null(), 0);
      0
    }
    w::WM_MOUSEMOVE => {
      let dragging = SEL.lock().unwrap().as_ref().map(|s| s.dragging).unwrap_or(false);
      if dragging {
        if let Some(s) = SEL.lock().unwrap().as_mut() {
          let mut pt = w::POINT::default(); w::GetCursorPos(&mut pt);
          s.end = pt;
        }
        w::InvalidateRect(h, std::ptr::null(), 0);
      }
      0
    }
    w::WM_LBUTTONUP => {
      if let Some(s) = SEL.lock().unwrap().as_mut() { s.dragging = false; s.accepted = true; }
      w::ReleaseCapture();
      w::DestroyWindow(h);
      0
    }
    w::WM_RBUTTONUP | w::WM_KEYDOWN => {
      if msg == w::WM_KEYDOWN && wp != w::VK_ESCAPE as usize { return w::DefWindowProcW(h, msg, wp, lp); }
      if let Some(s) = SEL.lock().unwrap().as_mut() { s.accepted = false; }
      w::DestroyWindow(h);
      0
    }
    w::WM_PAINT => {
      let mut ps: w::PAINTSTRUCT = std::mem::zeroed();
      let hdc = w::BeginPaint(h, &mut ps);
      let (bmp, sx, sy, ex, ey) = {
        let g = SEL.lock().unwrap();
        match g.as_ref() {
          Some(s) => (s.screen_bmp, s.start.x, s.start.y, s.end.x, s.end.y),
          None => (0, 0, 0, 0, 0),
        }
      };
      if bmp != 0 {
        let vx = w::GetSystemMetrics(w::SM_XVIRTUALSCREEN);
        let vy = w::GetSystemMetrics(w::SM_YVIRTUALSCREEN);
        let vw = w::GetSystemMetrics(w::SM_CXVIRTUALSCREEN).max(1);
        let vh = w::GetSystemMetrics(w::SM_CYVIRTUALSCREEN).max(1);
        let mem = w::CreateCompatibleDC(hdc);
        let old = w::SelectObject(mem, bmp);
        w::BitBlt(hdc, 0, 0, vw, vh, mem, 0, 0, 0x00CC0020);
        w::SelectObject(mem, old); w::DeleteDC(mem);
        let pen = w::CreatePen(w::PS_SOLID, 2, 0x004275E4);
        let oldp = w::SelectObject(hdc, pen);
        w::Rectangle(hdc, sx - vx, sy - vy, ex - vx, ey - vy);
        w::SelectObject(hdc, oldp); w::DeleteObject(pen);
      }
      w::EndPaint(h, &ps);
      0
    }
    w::WM_CLOSE => { w::DestroyWindow(h); 0 }
    _ => w::DefWindowProcW(h, msg, wp, lp),
  }
}

// ---------- 贴图（Stick） ----------
//
// 修自上一版的问题：
//  1) 闪退：原用 32 位 SetWindowLongW 存状态指针，64 位下被截断；且 WM_DESTROY 释放后
//     迟到的 WM_MOUSEWHEEL 仍访问旧指针。改用 SetWindowLongPtrW，销毁时置空并摘除登记。
//  2) 卡顿：原滚轮每帧 CreateDIBSection + 全图像素扫描。改为缓存 DIB 表面，
//     仅缩放导致尺寸变化时重建；内容用 StretchBlt 直接画，只对内容区补 alpha。
//  3) 蓝线框：原用 CreateSolidBrush(0x00550000)+Rectangle 当"阴影"，成了深蓝描边。
//     现在窗口不留边距、不画阴影/边框，只有图片本身。
//  4) stick_from_clipboard 里两处 CreateCompatibleDC 泄漏。
struct StickState {
  hbm: w::HBITMAP, // 源位图（所有权归本结构）
  scale: f64,
  dib: w::HBITMAP, // 渲染缓存
  mem: w::HDC,
  old: w::HGDIOBJ,
  bits: *mut u32,
  w: i32, h: i32,
}

static STICKS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

unsafe fn bitmap_width(h: w::HBITMAP) -> i32 { let mut b = (0i32, 0i32); get_bitmap(h, &mut b); b.0 }
unsafe fn bitmap_height(h: w::HBITMAP) -> i32 { let mut b = (0i32, 0i32); get_bitmap(h, &mut b); b.1 }
unsafe fn get_bitmap(h: w::HBITMAP, out: &mut (i32, i32)) {
  #[repr(C)] struct BITMAP { bmType: i32, bmWidth: i32, bmHeight: i32, bmWidthBytes: i32, bmPlanes: u16, bmBitsPixel: u16, bmBits: *mut core::ffi::c_void }
  let mut bm: BITMAP = std::mem::zeroed();
  w::GetObjectW(h, std::mem::size_of::<BITMAP>() as i32, &mut bm as *mut _ as *mut core::ffi::c_void);
  out.0 = bm.bmWidth; out.1 = bm.bmHeight;
}

unsafe fn stick_free_cache(st: &mut StickState) {
  if st.mem != 0 {
    if st.old != 0 { w::SelectObject(st.mem, st.old); }
    w::DeleteDC(st.mem);
    st.mem = 0; st.old = 0;
  }
  if st.dib != 0 { w::DeleteObject(st.dib); st.dib = 0; }
  st.bits = std::ptr::null_mut();
  st.w = 0; st.h = 0;
}

fn create_stick(hbm: w::HBITMAP, x: i32, y: i32) {
  unsafe {
    let wd = bitmap_width(hbm); let ht = bitmap_height(hbm);
    if wd <= 0 || ht <= 0 { delete_bitmap(hbm); return; }
    let cls = w::wide("MouseIncStickWnd");
    let wc = w::WNDCLASSEXW {
      cbSize: std::mem::size_of::<w::WNDCLASSEXW>() as u32,
      style: 2, lpfnWndProc: Some(stick_proc), cbClsExtra: 0, cbWndExtra: 0,
      hInstance: crate::engine::module_handle_pub(),
      hIcon: 0, hCursor: w::LoadCursorW(0, 32646), hbrBackground: 0,
      lpszMenuName: std::ptr::null(), lpszClassName: cls.as_ptr(), hIconSm: 0,
    };
    w::RegisterClassExW(&wc);
    let empty_title = w::wide("");
    let hwnd = w::CreateWindowExW(w::WS_EX_LAYERED | w::WS_EX_TOPMOST | w::WS_EX_TOOLWINDOW,
      cls.as_ptr(), empty_title.as_ptr(), w::WS_POPUP | w::WS_VISIBLE,
      x, y, wd, ht, 0, 0, 0, std::ptr::null_mut());
    if hwnd == 0 { delete_bitmap(hbm); return; }
    let st = Box::into_raw(Box::new(StickState {
      hbm, scale: 1.0, dib: 0, mem: 0, old: 0, bits: std::ptr::null_mut(), w: 0, h: 0,
    }));
    w::SetWindowLongPtrW(hwnd, -21, st as isize);
    STICKS.lock().unwrap().push(hwnd as usize);
    render_stick(hwnd, st);
  }
}

unsafe fn stick_state(h: w::HWND) -> *mut StickState {
  w::GetWindowLongPtrW(h, -21) as *mut StickState
}

/// 仅当尺寸变化时重建 DIB，缩放之外的调用直接复用缓存。
unsafe fn ensure_surface(st: &mut StickState, tw: i32, th: i32) -> bool {
  if st.dib != 0 && st.w == tw && st.h == th && !st.bits.is_null() { return true; }
  stick_free_cache(st);
  let screen = w::GetDC(0);
  if screen == 0 { return false; }
  let bmi = w::BITMAPINFO {
    bmiHeader: w::BITMAPINFOHEADER {
      biSize: std::mem::size_of::<w::BITMAPINFOHEADER>() as u32,
      biWidth: tw, biHeight: -th, biPlanes: 1, biBitCount: 32, biCompression: 0,
      biSizeImage: (tw * th * 4) as u32, ..Default::default()
    }, bmiColors: [0; 3],
  };
  let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
  let dib = w::CreateDIBSection(screen, &bmi, 0, &mut bits, 0, 0);
  let mem = w::CreateCompatibleDC(screen);
  w::ReleaseDC(0, screen);
  if dib == 0 || mem == 0 || bits.is_null() {
    if dib != 0 { w::DeleteObject(dib); }
    if mem != 0 { w::DeleteDC(mem); }
    return false;
  }
  let old = w::SelectObject(mem, dib);
  st.dib = dib; st.mem = mem; st.old = old; st.bits = bits as *mut u32;
  st.w = tw; st.h = th;
  true
}

unsafe fn render_stick(h: w::HWND, stp: *mut StickState) {
  if stp.is_null() { return; }
  let st = &mut *stp;
  let bw = bitmap_width(st.hbm); let bh = bitmap_height(st.hbm);
  if bw <= 0 || bh <= 0 { return; }
  let iw = ((bw as f64 * st.scale) as i32).max(1);
  let ih = ((bh as f64 * st.scale) as i32).max(1);
  if !ensure_surface(st, iw, ih) { return; }

  // 清成透明（本帧开始时清一次，紧接 StretchBlt 铺满整块内容区）
  std::ptr::write_bytes(st.bits as *mut u8, 0, (iw * ih * 4) as usize);

  // 位图内容（缩放后铺满整个窗口）
  let src = w::CreateCompatibleDC(st.mem);
  let old2 = w::SelectObject(src, st.hbm);
  w::StretchBlt(st.mem, 0, 0, iw, ih, src, 0, 0, bw, bh, 0x00CC0020);
  w::SelectObject(src, old2);
  w::DeleteDC(src);

  // 内容区不透明（整块就是内容，一次线性扫描）
  let px = st.bits;
  let total = (iw * ih) as usize;
  for i in 0..total { *px.add(i) |= 0xFF00_0000; }

  let mut r = w::RECT::default();
  w::GetWindowRect(h, &mut r);
  let dst = w::POINT { x: r.left, y: r.top };
  let sz = (((ih as isize) << 32) | (iw as isize & 0xFFFF_FFFF)) as isize;
  let psrc = w::POINT { x: 0, y: 0 };
  let blend = w::BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
  w::UpdateLayeredWindow(h, 0, &dst, &sz, st.mem, &psrc, 0, &blend, w::LWA_ALPHA);
  w::SetWindowPos(h, w::HWND_TOPMOST, r.left, r.top, iw, ih, w::SWP_NOACTIVATE);
}

unsafe extern "system" fn stick_proc(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
  let stp = stick_state(h);
  match msg {
    w::WM_NCHITTEST => w::HTCAPTION as isize, // 整窗可拖动
    w::WM_RBUTTONUP | w::WM_NCRBUTTONUP | w::WM_NCLBUTTONDBLCLK => { w::DestroyWindow(h); 0 }
    w::WM_MOUSEWHEEL => {
      if !stp.is_null() {
        // 注意：WM_MOUSEWHEEL 的滚轮增量在 wParam 的高字（lParam 是鼠标屏幕坐标）。
        // 之前误从 lParam 取，读到的是鼠标 Y 坐标（恒为正）→ 永远判定为上滚、只放大。
        let delta = (((wp as u32) >> 16) as u16 as i16) as i32;
        let st = &mut *stp;
        st.scale = (st.scale + if delta > 0 { 0.1 } else { -0.1 }).clamp(0.2, 4.0);
        render_stick(h, stp);
      }
      0
    }
    w::WM_KEYDOWN => {
      if wp == w::VK_ESCAPE as usize { w::DestroyWindow(h); }
      0
    }
    w::WM_DESTROY => {
      if !stp.is_null() {
        w::SetWindowLongPtrW(h, -21, 0);
        let mut b = Box::from_raw(stp);
        stick_free_cache(&mut b);
        delete_bitmap(b.hbm);
      }
      if let Ok(mut v) = STICKS.lock() { v.retain(|&x| x != h as usize); }
      0
    }
    _ => w::DefWindowProcW(h, msg, wp, lp),
  }
}
struct PipState { thumb: isize, src: w::HWND, scale: f64 }
fn create_pip(rc: w::RECT) {
  unsafe {
    let src = w::GetAncestor(w::WindowFromPoint(w::POINT { x: (rc.left+rc.right)/2, y: (rc.top+rc.bottom)/2 }), w::GA_ROOT);
    if src == 0 { return; }
    let cls = w::wide("MouseIncPipWnd");
    let wc = w::WNDCLASSEXW {
      cbSize: std::mem::size_of::<w::WNDCLASSEXW>() as u32,
      style: 2, lpfnWndProc: Some(pip_proc), cbClsExtra: 0, cbWndExtra: 0,
      hInstance: crate::engine::module_handle_pub(),
      hIcon: 0, hCursor: w::LoadCursorW(0, 32646), hbrBackground: 4,
      lpszMenuName: std::ptr::null(), lpszClassName: cls.as_ptr(), hIconSm: 0,
    };
    w::RegisterClassExW(&wc);
    let wd = rc.right - rc.left; let ht = rc.bottom - rc.top;
    let empty_title = w::wide("");
    let hwnd = w::CreateWindowExW(w::WS_EX_TOPMOST | w::WS_EX_TOOLWINDOW, cls.as_ptr(), empty_title.as_ptr(),
      w::WS_POPUP | w::WS_VISIBLE, rc.left, rc.top, wd, ht, 0, 0,
      0, std::ptr::null_mut());
    if hwnd == 0 { return; }
    let mut thumb: isize = 0;
    if w::DwmRegisterThumbnail(hwnd, src, &mut thumb) != 0 { w::DestroyWindow(hwnd); return; }
    let mut src_rc = w::RECT::default();
    w::GetWindowRect(src, &mut src_rc);
    let props = w::DWM_THUMBNAIL_PROPERTIES {
      dwFlags: 0x1 | 0x2 | 0x4 | 0x8,
      rcDestination: w::RECT { left: 0, top: 0, right: wd, bottom: ht },
      rcSource: w::RECT { left: rc.left - src_rc.left, top: rc.top - src_rc.top, right: rc.right - src_rc.left, bottom: rc.bottom - src_rc.top },
      opacity: 255, fVisible: 1, fSourceClientAreaOnly: 0,
    };
    w::DwmUpdateThumbnailProperties(thumb, &props);
    let st = Box::into_raw(Box::new(PipState { thumb, src, scale: 1.0 }));
    // 必须用 64 位的 SetWindowLongPtrW 存指针：SetWindowLongW 会把 64 位指针截断成 32 位，
    // WM_DESTROY 时 Box::from_raw 解引用被截断的野指针 → 崩溃（贴图窗口已修过同类问题）。
    w::SetWindowLongPtrW(hwnd, w::GWLP_USERDATA, st as isize);
  }
}

unsafe extern "system" fn pip_proc(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
  let stp = w::GetWindowLongPtrW(h, w::GWLP_USERDATA) as *mut PipState;
  match msg {
    w::WM_NCHITTEST => 2,
    w::WM_RBUTTONUP | w::WM_NCRBUTTONUP | w::WM_NCLBUTTONDBLCLK => { w::DestroyWindow(h); 0 }
    w::WM_DESTROY => {
      if !stp.is_null() { let b = Box::from_raw(stp); w::DwmUnregisterThumbnail(b.thumb); }
      0
    }
    _ => w::DefWindowProcW(h, msg, wp, lp),
  }
}

pub fn stick_from_clipboard() {
  const CF_BITMAP: u32 = 2;
  unsafe {
    if w::OpenClipboard(0) == 0 { return; }
    let h = w::GetClipboardData(CF_BITMAP);
    if h != 0 {
      // 复制一份再开窗口
      let src_bmp = h as w::HBITMAP;
      let wd = bitmap_width(src_bmp); let ht = bitmap_height(src_bmp);
      let screen = w::GetDC(0);
      let mem = w::CreateCompatibleDC(screen);
      let copy = w::CreateCompatibleBitmap(screen, wd, ht);
      let old = w::SelectObject(mem, copy);
      // 直接克隆（原来这里多建了一个 CreateCompatibleDC 且未释放，已删除）
      let src_mem = w::CreateCompatibleDC(screen);
      let sold = w::SelectObject(src_mem, src_bmp);
      w::BitBlt(mem, 0, 0, wd, ht, src_mem, 0, 0, 0x00CC0020);
      w::SelectObject(src_mem, sold); w::DeleteDC(src_mem);
      w::SelectObject(mem, old); w::DeleteDC(mem); w::ReleaseDC(0, screen);
      let mut pt = w::POINT::default(); w::GetCursorPos(&mut pt);
      create_stick(copy, pt.x - wd/2, pt.y - ht/2);
    }
    w::CloseClipboard();
  }
}

pub fn clipboard_to_file() {
  const CF_BITMAP: u32 = 2;
  unsafe {
    if w::OpenClipboard(0) == 0 { return; }
    let h = w::GetClipboardData(CF_BITMAP);
    if h == 0 { w::CloseClipboard(); return; }
    let src_bmp = h as w::HBITMAP;
    let wd = bitmap_width(src_bmp);
    let ht = bitmap_height(src_bmp);
    if wd <= 0 || ht <= 0 { w::CloseClipboard(); return; }
    let screen = w::GetDC(0);
    let mem = w::CreateCompatibleDC(screen);
    let copy = w::CreateCompatibleBitmap(screen, wd, ht);
    let old = w::SelectObject(mem, copy);
    let src_mem = w::CreateCompatibleDC(screen);
    let sold = w::SelectObject(src_mem, src_bmp);
    w::BitBlt(mem, 0, 0, wd, ht, src_mem, 0, 0, 0x00CC0020);
    w::SelectObject(src_mem, sold);
    w::DeleteDC(src_mem);
    w::SelectObject(mem, old);
    w::DeleteDC(mem);
    w::ReleaseDC(0, screen);
    w::CloseClipboard();
    crate::gdiplus::save_png_dialog(copy, "MouseInc_Snapshot.png");
    delete_bitmap(copy);
  }
}

pub fn show_qrcode(encoded: &str) {
  let url = format!("https://api.qrserver.com/v1/create-qr-code/?margin=10&size=260x260&data={encoded}");
  crate::actions::open_url(&url);
}
