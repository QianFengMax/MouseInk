//! 引擎：低级鼠标钩子、手势状态机、轨迹窗口、动作匹配与分发。
use crate::{actions, config::Config, ffi::{self, MiPoint}, recognizer, winapi as w};
use serde_json::Value;
use std::ffi::CString;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};

static CONFIG: OnceLock<Mutex<Config>> = OnceLock::new();
static HOOK: AtomicIsize = AtomicIsize::new(0);
static TRACE_HWND: AtomicIsize = AtomicIsize::new(0);
static HOOK_THREAD_ID: AtomicI32 = AtomicI32::new(0);
static RUNNING: AtomicBool = AtomicBool::new(false);
static TRACE: std::sync::LazyLock<Mutex<TraceState>> = std::sync::LazyLock::new(|| Mutex::new(TraceState::new()));

#[derive(Clone)]
struct TraceState {
  active: bool,
  started: std::time::Instant,
  points: Vec<w::POINT>,
  moving: bool,
}
impl TraceState {
  fn new() -> Self { Self { active: false, started: std::time::Instant::now(), points: Vec::new(), moving: false } }
}

fn cfg() -> std::sync::MutexGuard<'static, Config> {
  CONFIG.get_or_init(|| Mutex::new(Config::default())).lock().unwrap()
}
pub fn set_config(c: Config) {
  let slot = CONFIG.get_or_init(|| Mutex::new(c.clone()));
  *slot.lock().unwrap() = c;
}
pub fn with_config<T>(f: impl FnOnce(&Config) -> T) -> Option<T> {
  CONFIG.get().map(|m| f(&m.lock().unwrap()))
}
pub fn pause(v: bool) { actions::PAUSED.store(v, Ordering::SeqCst); }

pub fn start() -> Result<(), ()> {
  if RUNNING.swap(true, Ordering::SeqCst) { return Ok(()); }
  let hwnd = create_trace_window();
  TRACE_HWND.store(hwnd, Ordering::SeqCst);
  HOOK_THREAD_ID.store(unsafe { w::GetCurrentThreadId() } as i32, Ordering::SeqCst);
  let h = unsafe { w::SetWindowsHookExW(w::WH_MOUSE_LL, Some(mouse_proc), w::GetModuleHandleW(std::ptr::null()), 0) };
  if h == 0 { RUNNING.store(false, Ordering::SeqCst); return Err(()); }
  HOOK.store(h, Ordering::SeqCst);
  let mut msg = w::MSG::default();
  while unsafe { w::GetMessageW(&mut msg, 0, 0, 0) } > 0 {
    unsafe { w::TranslateMessage(&msg); w::DispatchMessageW(&msg); }
  }
  Ok(())
}

pub fn stop() {
  let h = HOOK.swap(0, Ordering::SeqCst);
  if h != 0 { unsafe { w::UnhookWindowsHookEx(h); } }
  let hwnd = TRACE_HWND.swap(0, Ordering::SeqCst);
  if hwnd != 0 { unsafe { w::DestroyWindow(hwnd); } }
  if RUNNING.swap(false, Ordering::SeqCst) {
    let tid = HOOK_THREAD_ID.load(Ordering::SeqCst);
    if tid != 0 { unsafe { w::PostThreadMessageW(tid as u32, w::WM_QUIT, 0, 0); } }
  }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: usize, lparam: isize) -> isize {
  let hook = HOOK.load(Ordering::SeqCst);
  if code != w::HC_ACTION { return w::CallNextHookEx(hook, code, wparam, lparam); }
  let m = &*(lparam as *const w::MSLLHOOKSTRUCT);
  let msg = wparam as u32;
  let mut intercept = false;

  // 在锁外读取配置快照，避免回调中重入死锁
  let (enabled, wheel_switch, start_distance, timeout, sensitive, restore) = {
    let c = cfg();
    let mg = c.raw.get("MouseGesture");
    let get_bool = |k: &str, d: bool| mg.and_then(|x| x.get(k)).and_then(Value::as_bool).unwrap_or(d);
    let get_i64 = |k: &str, d: i64| mg.and_then(|x| x.get(k)).and_then(Value::as_i64).unwrap_or(d);
    (get_bool("Open", true), get_bool("WheelSwitch", true),
     get_i64("StartDistance", 10) as i32, get_i64("Timeout", 1000) as u64,
     get_i64("Sensitive", 50) as i32, get_bool("RestoreEvent", false))
  };
  let _ = sensitive;

  if !actions::PAUSED.load(Ordering::SeqCst) && enabled {
    match msg {
      w::WM_RBUTTONDOWN => {
        let mut st = TRACE.lock().unwrap();
        st.active = true; st.started = std::time::Instant::now();
        st.points.clear(); st.points.push(m.pt); st.moving = false;
        if let Some(cb) = ffi::callbacks().and_then(|c| c.on_gesture_started) { unsafe { cb(); } }
      }
      w::WM_MOUSEMOVE => {
        let mut st = TRACE.lock().unwrap();
        if !st.active { drop(st); return w::CallNextHookEx(hook, code, wparam, lparam); }
        let last = st.points.last().copied().unwrap_or(m.pt);
        if (m.pt.x - last.x).abs() + (m.pt.y - last.y).abs() >= 2 { st.points.push(m.pt); }
        if !st.moving {
          let first = st.points.first().copied().unwrap_or(m.pt);
          if (m.pt.x - first.x).abs() + (m.pt.y - first.y).abs() >= start_distance { st.moving = true; }
        }
        if st.moving && st.started.elapsed().as_millis() > timeout as u128 {
          st.active = false; st.points.clear();
          if let Some(cb) = ffi::callbacks().and_then(|c| c.on_gesture_failed) { unsafe { cb(); } }
        } else { show_trace(&st); }
      }
      w::WM_MOUSEWHEEL if wheel_switch => {
        let st = TRACE.lock().unwrap();
        if st.active && st.moving {
          let delta = ((m.mouseData >> 16) as i16) as i32;
          let sign = if delta > 0 { "WheelSwitchUp" } else { "WheelSwitchDown" };
          let snapshot = st.clone();
          let cfg_snapshot = cfg().clone();
          drop(st);
          resolve_and_execute(&cfg_snapshot, sign, &snapshot.points);
          let mut s = TRACE.lock().unwrap();
          s.active = false; s.points.clear(); s.moving = false;
          intercept = true;
        }
      }
      w::WM_RBUTTONUP => {
        let snapshot = { let st = TRACE.lock().unwrap(); st.clone() };
        if snapshot.active {
          if snapshot.moving && snapshot.points.len() >= 3 {
            let pts: Vec<MiPoint> = snapshot.points.iter().map(|p| MiPoint { x: p.x, y: p.y }).collect();
            let (gestures_v, start_dist) = {
              let c = cfg();
              (c.raw.get("Gestures").cloned().unwrap_or(Value::Array(Vec::new())),
               c.raw.get("MouseGesture").and_then(|g| g.get("StartDistance"))
                 .and_then(Value::as_i64).unwrap_or(10) as i32)
            };
            let rec = recognizer::recognize_with_templates(&pts, sensitive, start_dist, &gestures_v);
            if rec.sign.is_empty() {
              if let Some(cb) = ffi::callbacks().and_then(|c| c.on_gesture_failed) { unsafe { cb(); } }
            } else {
              let cfg_snapshot = cfg().clone();
              resolve_and_execute(&cfg_snapshot, &rec.sign, &snapshot.points);
            }
          }
          let mut s = TRACE.lock().unwrap();
          s.active = false; s.points.clear(); s.moving = false;
          hide_trace();
          intercept = restore;
        }
      }
      _ => {}
    }
  }
  if intercept { 0 } else { w::CallNextHookEx(hook, code, wparam, lparam) }
}

fn resolve_and_execute(c: &Config, sign: &str, points: &[w::POINT]) {
  let mut found = None;
  if let Some(list) = c.raw.get("MatchGlobal").and_then(Value::as_array) {
    for item in list {
      if item.get("Sign").and_then(Value::as_str) == Some(sign)
        && item.get("Valid").and_then(Value::as_bool).unwrap_or(true) {
        found = item.get("Actions").cloned(); break;
      }
    }
  }
  if let Some(a) = found { execute_json_with(c, &a, points); }
  if let Some(cb) = ffi::callbacks().and_then(|c| c.on_gesture_recognized) {
    let s = CString::new(sign).unwrap_or_default();
    unsafe { cb(s.as_ptr(), s.as_ptr()); }
  }
}

pub fn execute_json(v: &Value) {
  let points = { TRACE.lock().unwrap().points.clone() };
  let c = cfg().clone();
  execute_json_with(&c, v, &points);
}
fn execute_json_with(c: &Config, v: &Value, points: &[w::POINT]) {
  let arr = v.as_array().cloned().unwrap_or_else(|| vec![v.clone()]);
  for res in actions::execute_batch(c, &arr, points) {
    match res {
      actions::ActionResult::Internal(s) => if let Some(cb) = ffi::callbacks().and_then(|c| c.on_internal) {
        let cs = CString::new(s).unwrap_or_default(); unsafe { cb(cs.as_ptr()); }
      },
      actions::ActionResult::Capture(s) => if let Some(cb) = ffi::callbacks().and_then(|c| c.on_capture) {
        let cs = CString::new(s).unwrap_or_default(); unsafe { cb(cs.as_ptr()); }
      },
      actions::ActionResult::Error(s) => if let Some(cb) = ffi::callbacks().and_then(|c| c.on_error) {
        let cs = CString::new(s.clone()).unwrap_or_default(); unsafe { cb(2, cs.as_ptr()); }
      },
      _ => {}
    }
  }
}

fn show_trace(st: &TraceState) {
  if st.points.len() < 2 { return; }
  let hwnd = TRACE_HWND.load(Ordering::SeqCst);
  if hwnd == 0 { return; }
  let (draw, width, color) = {
    let c = cfg();
    let mg = c.raw.get("MouseGesture");
    (mg.and_then(|x| x.get("DrawTrace")).and_then(Value::as_bool).unwrap_or(true),
     mg.and_then(|x| x.get("TraceWidth")).and_then(Value::as_i64).unwrap_or(3) as i32,
     w::rgb(mg.and_then(|x| x.get("DrawColor")).and_then(Value::as_str).unwrap_or("#E47542")))
  };
  if !draw { return; }
  unsafe {
    let hdc = w::GetDC(hwnd);
    let sx = w::GetSystemMetrics(w::SM_XVIRTUALSCREEN);
    let sy = w::GetSystemMetrics(w::SM_YVIRTUALSCREEN);
    let pen = w::CreatePen(w::PS_SOLID, width, color);
    let old = w::SelectObject(hdc, pen);
    for pair in st.points.windows(2) {
      w::MoveToEx(hdc, pair[0].x - sx, pair[0].y - sy, std::ptr::null_mut());
      w::LineTo(hdc, pair[1].x - sx, pair[1].y - sy);
    }
    w::SelectObject(hdc, old);
    w::DeleteObject(pen);
    w::ReleaseDC(hwnd, hdc);
  }
}
fn hide_trace() {
  let hwnd = TRACE_HWND.load(Ordering::SeqCst);
  if hwnd != 0 { unsafe { w::InvalidateRect(hwnd, std::ptr::null(), 1); } }
}

unsafe extern "system" fn trace_wndproc(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
  match msg {
    w::WM_PAINT => {
      let mut ps: w::PAINTSTRUCT = std::mem::zeroed();
      let hdc = w::BeginPaint(h, &mut ps);
      // 用透明背景清除：填充整屏透明色键
      w::SetROP2(hdc, 2 /* R2_WHITE */);
      w::EndPaint(h, &ps);
      0
    }
    w::WM_DESTROY => 0,
    _ => w::DefWindowProcW(h, msg, wp, lp),
  }
}

fn create_trace_window() -> w::HWND {
  unsafe {
    let sw = w::GetSystemMetrics(w::SM_CXVIRTUALSCREEN);
    let sh = w::GetSystemMetrics(w::SM_CYVIRTUALSCREEN);
    let sx = w::GetSystemMetrics(w::SM_XVIRTUALSCREEN);
    let sy = w::GetSystemMetrics(w::SM_YVIRTUALSCREEN);
    let cls = w::wide("MouseInkTrace");
    let wc = w::WNDCLASSEXW {
      cbSize: std::mem::size_of::<w::WNDCLASSEXW>() as u32,
      style: 0, lpfnWndProc: Some(trace_wndproc), cbClsExtra: 0, cbWndExtra: 0,
      hInstance: w::GetModuleHandleW(std::ptr::null()),
      hIcon: 0, hCursor: 0, hbrBackground: 0, lpszMenuName: std::ptr::null(),
      lpszClassName: cls.as_ptr(), hIconSm: 0,
    };
    w::RegisterClassExW(&wc);
    let hwnd = w::CreateWindowExW(
      w::WS_EX_LAYERED | w::WS_EX_TRANSPARENT | w::WS_EX_TOOLWINDOW | w::WS_EX_NOACTIVATE,
      w::wide("MouseInkTrace").as_ptr(), w::wide("").as_ptr(), w::WS_POPUP,
      sx, sy, sw, sh, 0, 0, w::GetModuleHandleW(std::ptr::null()), std::ptr::null_mut());
    if hwnd != 0 {
      // 色键 0x000000 (黑) 全透明，仅绘制线条可见；不透明度用 LWA_ALPHA
      w::SetLayeredWindowAttributes(hwnd, 0x000000, 255, w::LWA_COLORKEY | w::LWA_ALPHA);
      w::ShowWindow(hwnd, w::SW_SHOW);
    }
    hwnd
  }
}
