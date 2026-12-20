//! 引擎：忠实复刻原版 MouseInc 钩子状态机（低层钩子零阻塞 + PostMessage 延迟执行）。
//! 规格来源：docs/RE/main.md
use crate::{actions, config::Config, recognizer, winapi as w};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicPtr, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

pub const WM_TRAYICON: u32 = w::WM_APP + 101;
pub const WM_RELOAD_CFG: u32 = w::WM_APP + 102;
pub const WM_EXEC_DEFERRED: u32 = w::WM_APP + 103;
pub const WM_SHOW_CLIPMENU: u32 = w::WM_APP + 104;
pub const WM_SHOW_ADD_GESTURE: u32 = w::WM_APP + 105;
pub const WM_CHECK_IME_STATUS: u32 = w::WM_APP + 106;
pub const WM_RENDER_TRACE: u32 = w::WM_APP + 107;
pub const WM_UPDATE_CAPSLOCK: u32 = w::WM_APP + 108;
pub const TIMER_CAPS_UNLOCK: usize = 9101;
pub const TIMER_CHECK_IME: usize = 9102;
pub const ID_TRAY_PAUSE: usize = 1001;
pub const ID_TRAY_SETTINGS: usize = 1002;
pub const ID_TRAY_RELOAD: usize = 1003;
pub const ID_TRAY_AUTORUN: usize = 1004;
pub const ID_TRAY_MANUAL: usize = 1005;
pub const ID_TRAY_UPDATE: usize = 1006;
pub const ID_TRAY_ABOUT: usize = 1007;
pub const ID_TRAY_EXIT: usize = 1008;
pub const ID_CLIP_BASE: usize = 2000;
pub const HOTKEY_BASE: i32 = 4000;

static CONFIG: OnceLock<Mutex<Config>> = OnceLock::new();
static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static MOUSE_HOOK: AtomicIsize = AtomicIsize::new(0);
static KBD_HOOK: AtomicIsize = AtomicIsize::new(0);
static RUNNING: AtomicBool = AtomicBool::new(false);
/// 子类化前的原始窗口过程（用于未处理消息转发）
static ORIG_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static HOOK_TID: AtomicI32 = AtomicI32::new(0);
pub static PAUSED: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct GestureState {
  rbutton_down: bool, gesture_active: bool, wheel_switched: bool, trace_render_pending: bool,
  start_pt: w::POINT, down_tick: u64, last_move_tick: u64, target_hwnd: w::HWND,
  points: Vec<w::POINT>,
  start_geom: w::POINT, end_geom: w::POINT, rect: w::RECT, has_rect: bool,
  lbutton_down: bool, lbutton_start: w::POINT, lbutton_tick: u64, fast_paste_triggered: bool,
  alt_mbutton_down: bool, alt_mbutton_dragged: bool, alt_drag_hwnd: w::HWND,
  alt_drag_start_pt: w::POINT, alt_drag_start_rc: w::RECT,
  active_corner: i32, injecting_rbutton: bool, tempstr: String, last_ctrl_c_tick: u64,
  hidden_tray: Vec<w::HWND>, pending_actions: Option<Value>, pending_target: w::HWND,
  brightness: i32, target_exe: String, last_preview_tick: u64,
}

static STATE: std::sync::LazyLock<Mutex<GestureState>> = std::sync::LazyLock::new(|| Mutex::new(GestureState::new_const()));

impl GestureState {
  const fn new_const() -> Self {
    Self {
      rbutton_down: false, gesture_active: false, wheel_switched: false, trace_render_pending: false,
      start_pt: w::POINT { x: 0, y: 0 }, down_tick: 0, last_move_tick: 0, target_hwnd: 0,
      points: Vec::new(), start_geom: w::POINT { x: 0, y: 0 }, end_geom: w::POINT { x: 0, y: 0 },
      rect: w::RECT { left: 0, top: 0, right: 0, bottom: 0 }, has_rect: false,
      lbutton_down: false, lbutton_start: w::POINT { x: 0, y: 0 }, lbutton_tick: 0,
      fast_paste_triggered: false, alt_mbutton_down: false, alt_mbutton_dragged: false,
      alt_drag_hwnd: 0, alt_drag_start_pt: w::POINT { x: 0, y: 0 },
      alt_drag_start_rc: w::RECT { left: 0, top: 0, right: 0, bottom: 0 },
      active_corner: -1, injecting_rbutton: false, tempstr: String::new(),
      last_ctrl_c_tick: 0, hidden_tray: Vec::new(), pending_actions: None, pending_target: 0,
      brightness: 100, target_exe: String::new(), last_preview_tick: 0,
    }
  }
}

pub fn cfg() -> std::sync::MutexGuard<'static, Config> {
  CONFIG.get_or_init(|| Mutex::new(Config::default())).lock().unwrap()
}
pub fn with_config<T>(f: impl FnOnce(&Config) -> T) -> Option<T> {
  CONFIG.get().map(|m| f(&m.lock().unwrap()))
}
pub fn set_config(c: Config) {
  let slot = CONFIG.get_or_init(|| Mutex::new(c.clone()));
  *slot.lock().unwrap() = c;
  refresh_hot_cfg();
}

/// 低层钩子热路径用的配置快照（无锁读取，避免鼠标移动时每秒上千次 Mutex 加锁）。
/// 配置只在 reload/保存时变化，故用 AtomicPtr 指向一份不可变快照；更新时替换指针。
#[derive(Clone, Copy)]
struct HotCfg {
  gs_open: bool, wheel_switch: bool, start_dist: i32, timeout: u64,
  fast_paste: bool, alt_drag: bool, wheel_alt: bool, auto_clip: bool,
  quick_jump: bool, wheel_edge_open: bool, hot_corner_open: bool,
}
impl HotCfg {
  const fn default_() -> Self {
    Self { gs_open: true, wheel_switch: true, start_dist: 16, timeout: 1000,
      fast_paste: true, alt_drag: true, wheel_alt: true, auto_clip: false,
      quick_jump: false, wheel_edge_open: true, hot_corner_open: false }
  }
}
static HOT_CFG: AtomicPtr<HotCfg> = AtomicPtr::new(std::ptr::null_mut());
/// 旧的快照指针集中保留（包一层 usize 以满足 Send），等进程退出前不释放（reload 极少、
/// 每份仅几十字节），避免与正在读的钩子线程产生释放竞态。
static HOT_CFG_OLD: Mutex<Vec<usize>> = Mutex::new(Vec::new());

#[inline]
fn hot() -> HotCfg {
  let p = HOT_CFG.load(Ordering::Acquire);
  if p.is_null() { HotCfg::default_() } else { unsafe { *p } }
}

fn refresh_hot_cfg() {
  let hc = with_config(|c| {
    let mg = c.raw.get("MouseGesture");
    let gb = |k: &str, d: bool| mg.and_then(|x| x.get(k)).and_then(Value::as_bool).unwrap_or(d);
    let gi = |k: &str, d: i64| mg.and_then(|x| x.get(k)).and_then(Value::as_i64).unwrap_or(d);
    HotCfg {
      gs_open: gb("Open", true),
      wheel_switch: gb("WheelSwitch", true),
      start_dist: gi("StartDistance", 16) as i32,
      timeout: gi("Timeout", 1000) as u64,
      fast_paste: c.get_bool("FastPaste", true),
      alt_drag: c.get_bool("AltDrag", true),
      wheel_alt: c.get_bool("WheelAltControl", true),
      auto_clip: c.get_bool("AutoClip", false),
      quick_jump: c.get_bool("QuickJump", false),
      wheel_edge_open: c.raw.get("WheelEdge").and_then(|x| x.get("Open")).and_then(Value::as_bool).unwrap_or(true),
      hot_corner_open: c.raw.get("HotCorner").and_then(|x| x.get("Open")).and_then(Value::as_bool).unwrap_or(false),
    }
  }).unwrap_or(HotCfg::default_());
  let boxed = Box::into_raw(Box::new(hc));
  let old = HOT_CFG.swap(boxed, Ordering::AcqRel);
  if !old.is_null() { HOT_CFG_OLD.lock().unwrap().push(old as usize); }
  // IME 状态轮询仅在需要（显示输入法提示或大写锁定 LED）时开启，否则停掉定时器。
  update_ime_timer();
}
pub fn main_hwnd() -> w::HWND { MAIN_HWND.load(Ordering::SeqCst) }
pub fn is_paused() -> bool { PAUSED.load(Ordering::SeqCst) }
pub fn pause(v: bool) { set_paused(v); }
pub fn set_paused(v: bool) { PAUSED.store(v, Ordering::SeqCst); }
/// 判断动作列表的首个动作是否为 internal pause（暂停键本身，暂停态下也要能响应以恢复）。
fn first_action_is_pause(a: &Value) -> bool {
  let first = match a.as_array() {
    Some(list) => list.first().cloned(),
    None => Some(a.clone()),
  };
  let Some(cmd) = first else { return false; };
  let arr = match cmd.as_array() { Some(x) => x, None => return false };
  let ty = arr.first().and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
  let op = arr.get(1).and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
  ty == "internal" && op == "pause"
}
pub fn tempstr() -> String { STATE.lock().unwrap().tempstr.clone() }
pub fn set_tempstr(s: String) { STATE.lock().unwrap().tempstr = s; }
pub fn hidden_tray_hide(h: w::HWND) { STATE.lock().unwrap().hidden_tray.push(h); }
pub fn hidden_tray_show_all() -> bool {
  let mut st = STATE.lock().unwrap();
  if st.hidden_tray.is_empty() { return false; }
  for &h in st.hidden_tray.iter() { unsafe { if w::IsWindow(h) != 0 { w::ShowWindow(h, w::SW_SHOW); w::SetForegroundWindow(h); } } }
  st.hidden_tray.clear();
  true
}
pub fn trace_points() -> (Vec<w::POINT>, bool) {
  let st = STATE.lock().unwrap();
  (st.points.clone(), st.rbutton_down && st.gesture_active)
}
pub fn trace_render_clear() { STATE.lock().unwrap().trace_render_pending = false; }
pub fn gesture_rect() -> (w::RECT, bool) { let st = STATE.lock().unwrap(); (st.rect, st.has_rect) }
pub fn gesture_endpoints() -> (w::POINT, w::POINT) { let st = STATE.lock().unwrap(); (st.start_geom, st.end_geom) }

fn now_ms() -> u64 {
  use std::time::{SystemTime, UNIX_EPOCH};
  SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn queue_actions(a: Value, target: w::HWND) {
  let hwnd = MAIN_HWND.load(Ordering::SeqCst);
  {
    let mut st = STATE.lock().unwrap();
    st.pending_actions = Some(a);
    st.pending_target = target;
  }
  if hwnd != 0 { unsafe { w::PostMessageW(hwnd, WM_EXEC_DEFERRED, 0, 0); } }
}

pub fn execute_deferred() {
  let (a, target) = { let mut st = STATE.lock().unwrap(); (st.pending_actions.take(), st.pending_target) };
  if let Some(v) = a { execute_json(v, target); }
}

pub fn execute_json(v: Value, target: w::HWND) {
  let c = cfg().clone();
  log_start(&format!("exec: target={target} json={v}"));
  let list = match v.as_array() {
    Some(a) => a.clone(),
    None => vec![v],
  };
  let (pts, rect, has_rect) = { let st = STATE.lock().unwrap(); (st.points.clone(), st.rect, st.has_rect) };
  log_start(&format!("exec: {} actions", list.len()));
  actions::execute_list(&c, &list, target, &pts, rect, has_rect);
  log_start("exec: done");
}

pub fn start() -> Result<(), ()> {
  if RUNNING.swap(true, Ordering::SeqCst) { return Ok(()); }

  // 诊断日志（写到 exe 同目录 core.log）
  let log = |msg: &str| {
    if let Ok(exe) = std::env::current_exe() {
      if let Some(dir) = exe.parent() {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("core.log")) {
          let _ = writeln!(f, "{} {}", now_ms(), msg);
        }
      }
    }
  };
  log("start: begin");

  HOOK_TID.store(unsafe { w::GetCurrentThreadId() } as i32, Ordering::SeqCst);

  let hwnd = create_main_window();
  log(&format!("start: main_hwnd={hwnd}"));
  if hwnd == 0 { RUNNING.store(false, Ordering::SeqCst); return Err(()); }
  MAIN_HWND.store(hwnd, Ordering::SeqCst);

  crate::osd::init();
  log("start: osd init done");
  crate::darkmode::init();
  log("start: darkmode init done");
  crate::tray::update_icon();
  log("start: tray done");

  // WH_MOUSE_LL / WH_KEYBOARD_LL 需要提供本模块句柄（DLL 场景下 GetModuleHandleW(null) 返回宿主 exe）
  let hmod = module_handle();
  let mh = unsafe { w::SetWindowsHookExW(w::WH_MOUSE_LL, Some(mouse_proc), hmod, 0) };
  let kh = unsafe { w::SetWindowsHookExW(w::WH_KEYBOARD_LL, Some(kbd_proc), hmod, 0) };
  log(&format!("start: hooks mouse={mh} kbd={kh} err={}", unsafe { w::GetLastError() }));
  MOUSE_HOOK.store(mh, Ordering::SeqCst);
  KBD_HOOK.store(kh, Ordering::SeqCst);
  if mh == 0 {
    RUNNING.store(false, Ordering::SeqCst);
    return Err(());
  }

  register_hotkeys();
  log("start: hotkeys done");
  // 配置快照（无锁热路径）+ 按需 IME 轮询（仅 ShowIme/CapsLockLed 开启时才起定时器）
  refresh_hot_cfg();

  log("start: entering message loop");
  let mut msg = w::MSG::default();
  loop {
    let r = unsafe { w::GetMessageW(&mut msg, 0, 0, 0) };
    if r == 0 || r == -1 { break; }
    unsafe { w::TranslateMessage(&msg); w::DispatchMessageW(&mut msg); }
  }
  log("start: message loop exited");
  Ok(())
}

/// 取本模块（DLL）句柄，供低层钩子使用
pub fn module_handle_pub() -> w::HINSTANCE { module_handle() }
fn module_handle() -> w::HINSTANCE {
  unsafe {
    // 用一个本模块内的函数地址反查模块
    let addr = module_handle as usize as *const u16;
    let mut hmod: w::HMODULE = 0;
    if w::GetModuleHandleExW(0x00000004 /*GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS*/ | 0x00000002 /*UNCHANGED_REFCOUNT*/,
      addr, &mut hmod) != 0 {
      return hmod;
    }
    w::GetModuleHandleW(std::ptr::null())
  }
}

pub fn stop() {
  let mh = MOUSE_HOOK.swap(0, Ordering::SeqCst);
  let kh = KBD_HOOK.swap(0, Ordering::SeqCst);
  unsafe {
    if mh != 0 { w::UnhookWindowsHookEx(mh); }
    if kh != 0 { w::UnhookWindowsHookEx(kh); }
  }
  restore_brightness();
  { let _ = hidden_tray_show_all(); }
  if RUNNING.swap(false, Ordering::SeqCst) {
    let tid = HOOK_TID.load(Ordering::SeqCst);
    if tid != 0 { unsafe { w::PostThreadMessageW(tid as u32, w::WM_QUIT, 0, 0); } }
  }
}

fn create_main_window() -> w::HWND {
  // 使用系统内置窗口类 "STATIC" + 预定义窗口过程，避免跨模块 WNDPROC 指针问题。
  // 消息通过 WndProc 子类化注入（SetWindowLongPtrW 替换 GWLP_WNDPROC）。
  unsafe {
    let cls = w::wide("STATIC");
    let title = w::wide("MouseInc");
    let hinst = w::GetModuleHandleW(std::ptr::null());
    w::SetLastError(0);
    let hwnd = w::CreateWindowExW(
      0,
      cls.as_ptr(),
      title.as_ptr(),
      w::WS_POPUP,
      0, 0, 128, 128,
      0, 0,
      hinst,
      std::ptr::null_mut(),
    );
    log_start(&format!("create_main_window: STATIC hwnd={hwnd} err={}", w::GetLastError()));
    if hwnd == 0 { return 0; }

    // 子类化：把窗口过程换成我们的（在 DLL 里，但通过 SetWindowLongPtr 设置，
    // Win32 允许子类化任何窗口，调用时由系统分发）
    unsafe extern "system" fn subclass_proc(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
      crate::engine::main_wndproc(h, msg, wp, lp)
    }
    w::SetLastError(0);
    let old = w::SetWindowLongPtrW(hwnd, w::GWLP_WNDPROC, subclass_proc as usize as isize);
    ORIG_WNDPROC.store(old, Ordering::SeqCst);
    log_start(&format!("create_main_window: subclass old={old} err={}", w::GetLastError()));
    hwnd
  }
}

/// 启动期/运行期诊断日志（写到 exe 同目录 core.log）
pub fn log_diag(msg: &str) {
  if let Ok(exe) = std::env::current_exe() {
    if let Some(dir) = exe.parent() {
      use std::io::Write;
      if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("core.log")) {
        let _ = writeln!(f, "{} {}", now_ms(), msg);
      }
    }
  }
}
/// 热路径（低层钩子）日志默认关闭，避免每次右键/移动都同步写盘拖慢输入。
/// 设 MI_DEBUG=1 可开启用于排障。
fn debug_on() -> bool {
  static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
  *ON.get_or_init(|| std::env::var("MI_DEBUG").map(|v| v == "1").unwrap_or(false))
}
#[inline]
fn log_start(msg: &str) { if debug_on() { log_diag(msg); } }

fn hwnd_class(hwnd: w::HWND) -> String {
  if hwnd == 0 { return String::new(); }
  let mut buf = [0u16; 96];
  let n = unsafe { w::GetClassNameW(hwnd, buf.as_mut_ptr(), 96) };
  if n <= 0 { return String::new(); }
  String::from_utf16_lossy(&buf[..n as usize])
}

pub unsafe fn main_wndproc(h: w::HWND, msg: u32, wp: usize, lp: isize) -> isize {
  match msg {
    WM_EXEC_DEFERRED => { execute_deferred(); 0 }
    WM_RENDER_TRACE => {
      // 原版行为：先复位 flags 再渲染，否则只画第一帧
      STATE.lock().unwrap().trace_render_pending = false;
      crate::osd::render_trace();
      0
    }
    WM_UPDATE_CAPSLOCK | WM_CHECK_IME_STATUS => { crate::osd::update_ime_and_caps(false); 0 }
    WM_SHOW_CLIPMENU => { crate::clipmenu::show(); 0 }
    WM_SHOW_ADD_GESTURE => { crate::addgesture::show_last(); 0 }
    WM_TRAYICON => {
      if lp as u32 == w::WM_RBUTTONUP { crate::tray::show_menu(); }
      else if lp as u32 == w::WM_LBUTTONDBLCLK { crate::notify::open_settings(); }
      0
    }
    w::WM_MEASUREITEM => {
      let mis = lp as *mut w::MEASUREITEMSTRUCT;
      if !mis.is_null() && (*mis).CtlType == w::ODT_MENU {
        let data = (*mis).itemData as *const crate::tray::MenuItem;
        if !data.is_null() {
          let (iw, ih) = crate::tray::measure_item(h, &*data);
          (*mis).itemWidth = iw;
          (*mis).itemHeight = ih;
          return 1;
        }
      }
      0
    }
    w::WM_DRAWITEM => {
      let dis = lp as *mut w::DRAWITEMSTRUCT;
      if !dis.is_null() && (*dis).CtlType == w::ODT_MENU {
        let data = (*dis).itemData as *const crate::tray::MenuItem;
        if !data.is_null() {
          crate::tray::draw_item(h, &*dis, &*data);
          return 1;
        }
      }
      0
    }
    w::WM_COMMAND => {
      match wp & 0xFFFF {
        ID_TRAY_PAUSE => { set_paused(!is_paused()); crate::tray::update_icon(); }
        ID_TRAY_RELOAD => { reload_config(); }
        // 托盘"退出"：通知 C# 宿主统一退出进程（只 PostQuitMessage 只会停掉本消息循环，
        // WinUI 的 UI 线程仍在，进程不会真正结束）。
        ID_TRAY_EXIT => { crate::notify::exit_app(); }
        ID_TRAY_SETTINGS => { crate::notify::open_settings(); }
        ID_TRAY_AUTORUN => { crate::miscextra::toggle_autorun(); crate::tray::update_icon(); }
        ID_TRAY_MANUAL => { crate::actions::open_url("https://docs.shuax.com/MouseInc/"); }
        _ => {}
      }
      0
    }
    w::WM_TIMER => {
      match wp {
        TIMER_CHECK_IME => { crate::osd::update_ime_and_caps(false); }
        TIMER_CAPS_UNLOCK => {
          w::KillTimer(h, TIMER_CAPS_UNLOCK);
          if crate::osd::caps_lock_on() { crate::osd::send_caps_toggle(); }
        }
        _ => {}
      }
      0
    }
    w::WM_HOTKEY => {
      let idx = wp as i32 - HOTKEY_BASE;
      if idx >= 0 {
        if let Some(list) = with_config(|c| c.raw.get("Hotkeys").and_then(Value::as_array).cloned()).flatten() {
          if let Some(item) = list.get(idx as usize) {
            if item.get("Valid").and_then(Value::as_bool).unwrap_or(true) {
              if let Some(a) = item.get("Actions").cloned() {
                if !is_paused() {
                  let fg = w::GetForegroundWindow();
                  execute_json(a, fg);
                } else if first_action_is_pause(&a) {
                  // 暂停时其它热键一律不响应，但「internal pause」这个暂停键本身必须能把引擎恢复（原版行为）
                  set_paused(false);
                  crate::tray::update_icon();
                }
              }
            }
          }
        }
      }
      0
    }
    w::WM_SETTINGCHANGE | w::WM_THEMECHANGED | w::WM_SYSCOLORCHANGE => {
      crate::darkmode::refresh();
      let orig = ORIG_WNDPROC.load(Ordering::SeqCst);
      if orig != 0 { w::CallWindowProcW(orig, h, msg, wp, lp) } else { w::DefWindowProcW(h, msg, wp, lp) }
    }
    w::WM_DESTROY => { w::PostQuitMessage(0); 0 }
    _ => {
      let orig = ORIG_WNDPROC.load(Ordering::SeqCst);
      if orig != 0 { w::CallWindowProcW(orig, h, msg, wp, lp) } else { w::DefWindowProcW(h, msg, wp, lp) }
    }
  }
}

pub fn reload_config() {
  let c = Config::load_or_default();
  set_config(c);
  register_hotkeys();
  crate::tray::update_icon();
  crate::osd::update_ime_and_caps(true);
}

/// 只有确实需要监控输入法/大写锁定时才开启 100ms 轮询定时器，否则关闭，避免无谓 CPU 唤醒。
pub fn update_ime_timer() {
  let hwnd = MAIN_HWND.load(Ordering::SeqCst);
  if hwnd == 0 { return; }
  let need = with_config(|c| c.get_bool("ShowIme", false) || c.get_bool("CapsLockLed", false)).unwrap_or(false);
  unsafe {
    if need { w::SetTimer(hwnd, TIMER_CHECK_IME, 100, std::ptr::null_mut()); }
    else { w::KillTimer(hwnd, TIMER_CHECK_IME); }
  }
}

fn register_hotkeys() {
  let hwnd = MAIN_HWND.load(Ordering::SeqCst);
  unsafe { for i in 0..128 { w::UnregisterHotKey(hwnd, HOTKEY_BASE + i); } }
  if let Some(list) = with_config(|c| c.raw.get("Hotkeys").and_then(Value::as_array).cloned()).flatten() {
    for (i, item) in list.iter().enumerate().take(128) {
      let keys = item.get("Keys").and_then(Value::as_str).unwrap_or("");
      if keys.is_empty() { continue; }
      let (mods, vk) = actions::parse_hotkey(keys);
      if vk != 0 { unsafe { w::RegisterHotKey(hwnd, HOTKEY_BASE + i as i32, mods | w::MOD_NOREPEAT, vk as u32); } }
    }
  }
}

pub fn is_window_fullscreen(hwnd: w::HWND) -> bool {
  unsafe {
    let root = w::GetAncestor(hwnd, w::GA_ROOT);
    if root == 0 { return false; }
    let mut cls = [0u16; 64];
    w::GetClassNameW(root, cls.as_mut_ptr(), 64);
    let n = w::lstrlenW(cls.as_ptr()) as usize;
    let name = String::from_utf16_lossy(&cls[..n]);
    if name == "Progman" || name == "WorkerW" { return false; }
    let mut rc = w::RECT::default();
    if w::GetWindowRect(root, &mut rc) == 0 { return false; }
    let mon = w::MonitorFromWindow(root, w::MONITOR_DEFAULTTONEAREST);
    let mut mi = w::MONITORINFO::default();
    if w::GetMonitorInfoW(mon, &mut mi) == 0 { return false; }
    rc.left <= mi.rcMonitor.left && rc.top <= mi.rcMonitor.top
      && rc.right >= mi.rcMonitor.right && rc.bottom >= mi.rcMonitor.bottom
  }
}

pub fn window_exe_name(hwnd: w::HWND) -> String {
  unsafe {
    let mut pid: u32 = 0;
    w::GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 { return String::new(); }
    let h = w::OpenProcess(0x1000, 0, pid);
    if h == 0 { return String::new(); }
    let mut buf = [0u16; 1024];
    let mut size = buf.len() as u32;
    let ok = w::QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut size);
    w::CloseHandle(h);
    if ok == 0 { return String::new(); }
    let path = String::from_utf16_lossy(&buf[..size as usize]);
    path.rsplit('\\').next().unwrap_or("").to_ascii_lowercase()
  }
}

pub fn should_bypass_target(hwnd: w::HWND) -> bool {
  let exe = window_exe_name(hwnd);
  should_bypass_with_exe(hwnd, &exe)
}

fn should_bypass_with_exe(hwnd: w::HWND, exe: &str) -> bool {
  if is_paused() { return true; }
  let excluded = with_config(|c| {
    c.raw.get("Excludes").and_then(Value::as_array).map(|a| {
      a.iter().filter_map(Value::as_str).any(|x| x.eq_ignore_ascii_case(exe))
    }).unwrap_or(false)
  }).unwrap_or(false);
  if excluded { return true; }
  let ignore_fs = with_config(|c| c.get_bool("IgnoreFullScreen", true)).unwrap_or(true);
  ignore_fs && is_window_fullscreen(hwnd)
}

/// Windows 外壳窗口（任务栏/开始菜单/托盘溢出等）：右键直接放行，不拦截不重放，保证原生零延迟。
fn is_shell_surface_class(cls: &str) -> bool {
  // 仅任务栏/托盘溢出等真正的系统外壳区域；不放行普通 UWP 窗口（手势仍应可用）。
  matches!(cls,
    "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "TopLevelWindowForOverflowXamlIsland"
    | "NotifyIconOverflowWindow" | "ForegroundStaging")
}

/// 手势 Sign 转成可读中文名，用于绘制过程中的文字预览。
fn gesture_display_name(sign: &str) -> String {
  let part = |p: &str| -> String {
    match p {
      "UP" => "上".into(), "DOWN" => "下".into(), "LEFT" => "左".into(), "RIGHT" => "右".into(),
      "/ UP" => "右上".into(), "\\ DOWN" => "右下".into(), "/ DOWN" => "左下".into(), "\\ UP" => "左上".into(),
      "SQUARE" => "方形".into(), "SQUARE 2" => "方形(反向)".into(),
      "WheelSwitchUp" => "滚轮切换↑".into(), "WheelSwitchDown" => "滚轮切换↓".into(),
      other => other.to_string(),
    }
  };
  if sign.contains('-') {
    sign.split('-').map(part).collect::<Vec<_>>().join(" → ")
  } else { part(sign) }
}

fn recognize_points(points: &[w::POINT], target_exe: &str) -> (recognizer::Recognition, bool, bool) {
  let mi_pts: Vec<crate::ffi::MiPoint> = points.iter().map(|p| crate::ffi::MiPoint { x: p.x, y: p.y }).collect();
  let (sens, sd, gestures, draw_result) = with_config(|c| {
    let mg = c.raw.get("MouseGesture");
    (
      mg.and_then(|g| g.get("Sensitive")).and_then(Value::as_i64).unwrap_or(50) as i32,
      mg.and_then(|g| g.get("StartDistance")).and_then(Value::as_i64).unwrap_or(16) as i32,
      c.raw.get("Gestures").cloned().unwrap_or(Value::Array(vec![])),
      mg.and_then(|g| g.get("DrawResult")).and_then(Value::as_bool).unwrap_or(true),
    )
  }).unwrap_or((50, 16, Value::Array(vec![]), true));
  let rec = recognizer::recognize_with_templates(&mi_pts, sens, sd, &gestures);
  let matched = if rec.sign.is_empty() { false } else { crate::matchrule::find(&rec.sign, target_exe).is_some() };
  (rec, matched, draw_result)
}

fn detect_screen_edge(pt: w::POINT) -> i32 {
  unsafe {
    // 多屏下只有主显示器（Primary）边缘可触发边缘滚动；副屏边缘不触发。
    let mon = w::MonitorFromPoint(pt, w::MONITOR_DEFAULTTONEAREST);
    if mon == 0 { return -1; }
    let mut mi = w::MONITORINFO::default();
    if w::GetMonitorInfoW(mon, &mut mi) == 0 { return -1; }
    const MONITORINFOF_PRIMARY: u32 = 0x1;
    if mi.dwFlags & MONITORINFOF_PRIMARY == 0 { return -1; }
    // 用该主显示器的实际矩形边界判断边缘（支持主屏非 0,0 起点或多屏拼接）
    let l = mi.rcMonitor.left; let t = mi.rcMonitor.top;
    let r = mi.rcMonitor.right; let b = mi.rcMonitor.bottom;
    if pt.x <= l + 2 { 0 } else if pt.x >= r - 3 { 1 } else if pt.y <= t + 2 { 2 } else if pt.y >= b - 3 { 3 } else { -1 }
  }
}

fn detect_screen_corner(pt: w::POINT) -> i32 {
  unsafe {
    // 与边缘滚动一致：仅主显示器四角可触发，副屏不触发。
    let mon = w::MonitorFromPoint(pt, w::MONITOR_DEFAULTTONEAREST);
    if mon == 0 { return -1; }
    let mut mi = w::MONITORINFO::default();
    if w::GetMonitorInfoW(mon, &mut mi) == 0 { return -1; }
    const MONITORINFOF_PRIMARY: u32 = 0x1;
    if mi.dwFlags & MONITORINFOF_PRIMARY == 0 { return -1; }
    let x1 = mi.rcMonitor.left; let y1 = mi.rcMonitor.top;
    let x2 = mi.rcMonitor.right; let y2 = mi.rcMonitor.bottom;
    let l = pt.x <= x1 + 2; let r = pt.x >= x2 - 3; let t = pt.y <= y1 + 2; let b = pt.y >= y2 - 3;
    if l && t { 0 } else if r && t { 1 } else if l && b { 2 } else if r && b { 3 } else { -1 }
  }
}

fn record_gesture_geometry(pts: &[w::POINT]) {
  if pts.is_empty() { return; }
  let mut st = STATE.lock().unwrap();
  st.start_geom = pts[0];
  st.end_geom = *pts.last().unwrap();
  let mut minx = i32::MAX; let mut miny = i32::MAX; let mut maxx = i32::MIN; let mut maxy = i32::MIN;
  for p in pts { minx = minx.min(p.x); miny = miny.min(p.y); maxx = maxx.max(p.x); maxy = maxy.max(p.y); }
  st.rect = w::RECT { left: minx, top: miny, right: maxx, bottom: maxy };
  st.has_rect = true;
}

unsafe extern "system" fn mouse_proc(code: i32, wp: usize, lp: isize) -> isize {
  let hook = MOUSE_HOOK.load(Ordering::SeqCst);
  if code != w::HC_ACTION { return w::CallNextHookEx(hook, code, wp, lp); }
  let m = &*(lp as *const w::MSLLHOOKSTRUCT);
  let msg = wp as u32;
  let (injecting, paused) = { let st = STATE.lock().unwrap(); (st.injecting_rbutton, is_paused()) };
  // 注入事件默认过滤（原版行为）。设 MI_ALLOW_INJECTED=1 可放行以便自测。
  let allow_injected = std::env::var("MI_ALLOW_INJECTED").map(|v| v == "1").unwrap_or(false);
  if injecting || ((m.flags & w::LLMHF_INJECTED) != 0 && !allow_injected) {
    return w::CallNextHookEx(hook, code, wp, lp);
  }
  if paused { return w::CallNextHookEx(hook, code, wp, lp); }

  // 热路径：一次无锁拷贝出全部开关（原为多次 Mutex 加锁，鼠标移动时造成抖动）
  let hc = hot();
  let (gs_open, wheel_switch, start_dist, timeout) = (hc.gs_open, hc.wheel_switch, hc.start_dist, hc.timeout);
  let (fast_paste, alt_drag, wheel_alt, auto_clip, quick_jump, wheel_edge_open, hot_corner_open)
    = (hc.fast_paste, hc.alt_drag, hc.wheel_alt, hc.auto_clip, hc.quick_jump, hc.wheel_edge_open, hc.hot_corner_open);

  let alt_raw = w::GetAsyncKeyState(w::VK_MENU as i32);
  let alt_held = (alt_raw & 0x8000u16 as i16) != 0;
  let pt = m.pt;

  if msg == w::WM_LBUTTONDOWN {
    { let mut st = STATE.lock().unwrap(); st.lbutton_down = true; st.lbutton_start = pt; st.lbutton_tick = now_ms(); }
    if quick_jump {
      let root = w::GetAncestor(w::WindowFromPoint(pt), w::GA_ROOT);
      if root != 0 { crate::miscextra::try_quick_jump(root); }
    }
  } else if msg == w::WM_LBUTTONUP {
    let (was_down, start, tick, fp) = {
      let mut st = STATE.lock().unwrap();
      let wd = st.lbutton_down; st.lbutton_down = false;
      (wd, st.lbutton_start, st.lbutton_tick, st.fast_paste_triggered)
    };
    if auto_clip && was_down && !fp {
      let dx = (pt.x - start.x) as f64; let dy = (pt.y - start.y) as f64;
      if (dx*dx + dy*dy).sqrt() > 25.0 && now_ms() - tick > 120 {
        queue_actions(serde_json::json!([["SendKeys","Ctrl+C","NOACTIVATE"]]), w::GetForegroundWindow());
      }
    }
    STATE.lock().unwrap().fast_paste_triggered = false;
  }

  if fast_paste {
    let lb = STATE.lock().unwrap().lbutton_down;
    if lb && msg == w::WM_RBUTTONDOWN {
      let root = w::GetAncestor(w::WindowFromPoint(pt), w::GA_ROOT);
      if !should_bypass_target(root) {
        STATE.lock().unwrap().fast_paste_triggered = true;
        queue_actions(serde_json::json!([["SendKeys","Ctrl+V","NOACTIVATE"]]), root);
        return 1;
      }
    }
    if msg == w::WM_RBUTTONUP && STATE.lock().unwrap().fast_paste_triggered {
      STATE.lock().unwrap().fast_paste_triggered = false;
      return 1;
    }
  }

  if alt_held && (alt_drag || wheel_alt) {
    if msg == w::WM_MBUTTONDOWN {
      let root = w::GetAncestor(w::WindowFromPoint(pt), w::GA_ROOT);
      if !should_bypass_target(root) {
        let mut st = STATE.lock().unwrap();
        st.alt_mbutton_down = true; st.alt_mbutton_dragged = false;
        st.alt_drag_hwnd = root; st.alt_drag_start_pt = pt;
        let mut rc = w::RECT::default();
        w::GetWindowRect(root, &mut rc);
        st.alt_drag_start_rc = rc;
        return 1;
      }
    }
    if msg == w::WM_MOUSEWHEEL && wheel_alt {
      let delta = ((m.mouseData >> 16) as i16) as i32;
      let key = if delta > 0 { "VolumeUp" } else { "VolumeDown" };
      log_start(&format!("wheel: handled by Alt+Wheel (alt_raw=0x{:04X}) -> {}", alt_raw as u16, key));
      queue_actions(serde_json::json!([["SendKeys", key]]), w::GetForegroundWindow());
      return 1;
    }
  }
  {
    let (down, hwnd, start_pt, start_rc) = {
      let st = STATE.lock().unwrap();
      (st.alt_mbutton_down, st.alt_drag_hwnd, st.alt_drag_start_pt, st.alt_drag_start_rc)
    };
    if down {
      if msg == w::WM_MOUSEMOVE {
        let dx = pt.x - start_pt.x; let dy = pt.y - start_pt.y;
        let (dist, dragged) = { let st = STATE.lock().unwrap(); (((dx*dx+dy*dy) as f64).sqrt(), st.alt_mbutton_dragged) };
        if !dragged && dist >= 4.0 { STATE.lock().unwrap().alt_mbutton_dragged = true; }
        let dragged_now = STATE.lock().unwrap().alt_mbutton_dragged;
        if dragged_now && alt_drag && hwnd != 0 && w::IsZoomed(hwnd) == 0 {
          w::SetWindowPos(hwnd, 0, start_rc.left + dx, start_rc.top + dy, 0, 0,
            w::SWP_NOSIZE | w::SWP_NOZORDER | w::SWP_NOACTIVATE);
        }
      } else if msg == w::WM_MBUTTONUP {
        let dragged = STATE.lock().unwrap().alt_mbutton_dragged;
        if !dragged && wheel_alt {
          queue_actions(serde_json::json!([["SendKeys", "VolumeMute"]]), w::GetForegroundWindow());
        }
        let mut st = STATE.lock().unwrap();
        st.alt_mbutton_down = false; st.alt_mbutton_dragged = false; st.alt_drag_hwnd = 0;
        return 1;
      }
    }
  }

  if gs_open {
    if msg == w::WM_RBUTTONDOWN {
      let root = w::GetAncestor(w::WindowFromPoint(pt), w::GA_ROOT);
      let cls = hwnd_class(root);
      // 任务栏/开始菜单等系统外壳：直接放行原生右键，避免"吞下再重放"带来的延迟。
      if is_shell_surface_class(&cls) {
        return w::CallNextHookEx(hook, code, wp, lp);
      }
      let exe = window_exe_name(root);
      let bypass = should_bypass_with_exe(root, &exe);
      log_start(&format!("mouse: RBUTTONDOWN pt=({},{}) root=0x{:X} cls={} exe={} bypass={}",
        pt.x, pt.y, root, cls, exe, bypass));
      if !bypass {
        // 开始新手势：清掉上一次残留的轨迹/预览文字
        crate::osd::hide_trace();
        crate::osd::set_trace_label("", false);
        let mut st = STATE.lock().unwrap();
        st.rbutton_down = true; st.gesture_active = false; st.wheel_switched = false;
        st.trace_render_pending = false;
        st.down_tick = now_ms(); st.last_move_tick = st.down_tick; st.last_preview_tick = 0;
        st.start_pt = pt; st.target_hwnd = root; st.target_exe = exe;
        st.points.clear(); st.points.push(pt);
        drop(st);
        crate::osd::reset_gesture_color();
        log_start("mouse: RBUTTONDOWN start");
        return 1;
      }
    } else if msg == w::WM_MOUSEMOVE {
      let mut preview: Option<(Vec<w::POINT>, String)> = None;
      let mut need_post = false;
      {
        let mut st = STATE.lock().unwrap();
        if st.rbutton_down {
          if !st.gesture_active {
            let dx = pt.x - st.start_pt.x; let dy = pt.y - st.start_pt.y;
            if (dx*dx+dy*dy) as f64 >= (start_dist as f64) * (start_dist as f64) {
              st.gesture_active = true;
              st.last_preview_tick = 0;
            }
          }
          if st.gesture_active {
            let now = now_ms();
            st.last_move_tick = now;
            let need_push = match st.points.last() {
              None => true,
              Some(last) => { let dx = pt.x - last.x; let dy = pt.y - last.y; ((dx*dx+dy*dy) as f64).sqrt() >= 3.0 }
            };
            if need_push { st.points.push(pt); }
            // 轨迹实时识别（节流 50ms），更新预览文字
            if need_push && st.points.len() >= 2 && now.saturating_sub(st.last_preview_tick) >= 50 {
              st.last_preview_tick = now;
              preview = Some((st.points.clone(), st.target_exe.clone()));
            }
            if !st.trace_render_pending {
              st.trace_render_pending = true;
              need_post = true;
            }
          }
        }
      }
      if let Some((pts, exe)) = preview {
        // 预览只用方向链（极轻量，不做 DTW），避免低层钩子线程出现延迟
        let draw_result = with_config(|c| c.raw.get("MouseGesture")
          .and_then(|g| g.get("DrawResult")).and_then(Value::as_bool).unwrap_or(true)).unwrap_or(true);
        if draw_result {
          let mi_pts: Vec<crate::ffi::MiPoint> = pts.iter().map(|p| crate::ffi::MiPoint { x: p.x, y: p.y }).collect();
          let sign = recognizer::classify_direction_chain(&mi_pts);
          if sign.is_empty() {
            crate::osd::set_trace_label("", false);
          } else {
            let matched = crate::matchrule::find(&sign, &exe).is_some();
            crate::osd::set_trace_label(&gesture_display_name(&sign), matched);
          }
        }
      }
      if need_post {
        let hwnd = MAIN_HWND.load(Ordering::SeqCst);
        if hwnd != 0 { w::PostMessageW(hwnd, WM_RENDER_TRACE, 0, 0); }
      }
    } else if msg == w::WM_MOUSEWHEEL && wheel_switch {
      let (down, active, target) = { let st = STATE.lock().unwrap(); (st.rbutton_down, st.gesture_active, st.target_hwnd) };
      if down && active {
        let delta = ((m.mouseData >> 16) as i16) as i32;
        let sign = if delta > 0 { "WheelSwitchUp" } else { "WheelSwitchDown" };
        let exe = window_exe_name(target);
        if let Some(rule) = crate::matchrule::find(sign, &exe) {
          STATE.lock().unwrap().wheel_switched = true;
          queue_actions(rule, target);
          return 1;
        }
      }
    } else if msg == w::WM_RBUTTONUP {
      let (down, active, wheel_sw, points, target, target_exe, last_move) = {
        let mut st = STATE.lock().unwrap();
        let r = (st.rbutton_down, st.gesture_active, st.wheel_switched, st.points.clone(),
                 st.target_hwnd, st.target_exe.clone(), st.last_move_tick);
        st.rbutton_down = false; st.gesture_active = false; st.trace_render_pending = false;
        r
      };
      if down {
        if wheel_sw {
          crate::osd::hide_trace();
          STATE.lock().unwrap().wheel_switched = false;
          return 1;
        }
        if active {
          log_start(&format!("mouse: RBUTTONUP active pts={}", points.len()));
          let idle = now_ms().saturating_sub(last_move);
          let mut keep_result = false;
          if timeout == 0 || idle <= timeout {
            record_gesture_geometry(&points);
            let add_mode = with_config(|c| c.raw.get("MouseGesture").and_then(|g| g.get("AddMode"))
              .and_then(Value::as_bool).unwrap_or(false)).unwrap_or(false);
            if add_mode {
              crate::osd::hide_trace();
              crate::addgesture::show(&points);
            } else {
              let (rec, matched, draw_result) = recognize_points(&points, &target_exe);
              log_start(&format!("mouse: recognize sign={:?} conf={:.2}", rec.sign, rec.confidence));
              if !rec.sign.is_empty() {
                if let Some(rule) = crate::matchrule::find(&rec.sign, &target_exe) { queue_actions(rule, target); }
                log_start(&format!("mouse: gesture {} matched={} in {}", rec.sign, matched, target_exe));
                if draw_result {
                  let name = gesture_display_name(&rec.sign);
                  if !name.is_empty() {
                    // 结束时短暂保留轨迹 + 结果文字（DrawResult），700ms 后自动隐藏
                    crate::osd::set_trace_label(&name, matched);
                    let hwnd = MAIN_HWND.load(Ordering::SeqCst);
                    if hwnd != 0 {
                      w::PostMessageW(hwnd, WM_RENDER_TRACE, 0, 0);
                      crate::osd::schedule_trace_hide(700);
                      keep_result = true;
                    }
                  }
                }
              }
              if !keep_result { crate::osd::hide_trace(); }
            }
          } else {
            crate::osd::hide_trace();
          }
          return 1;
        }
        crate::osd::hide_trace();
        { STATE.lock().unwrap().injecting_rbutton = true; }
        let mut d = w::INPUT::mouse(w::MOUSEINPUT { dwFlags: w::MOUSEEVENTF_RIGHTDOWN, ..Default::default() });
        let mut u = w::INPUT::mouse(w::MOUSEINPUT { dwFlags: w::MOUSEEVENTF_RIGHTUP, ..Default::default() });
        w::SendInput(1, &mut d, std::mem::size_of::<w::INPUT>() as i32);
        w::SendInput(1, &mut u, std::mem::size_of::<w::INPUT>() as i32);
        STATE.lock().unwrap().injecting_rbutton = false;
        return 1;
      }
    }
  }

  if wheel_edge_open && (msg == w::WM_MOUSEWHEEL || msg == w::WM_MBUTTONDOWN) {
    let edge = detect_screen_edge(pt);
    if edge >= 0 {
      let side_key = match edge { 0 => "Left", 1 => "Right", 2 => "Top", _ => "Bottom" };
      let (valid, rule) = with_config(|c| {
        let s = c.raw.get("WheelEdge").and_then(|x| x.get(side_key));
        let v = s.and_then(|x| x.get("Valid")).and_then(Value::as_bool).unwrap_or(false);
        let key = if msg == w::WM_MOUSEWHEEL {
          let delta = ((m.mouseData >> 16) as i16) as i32;
          if delta > 0 { "UpActions" } else { "DownActions" }
        } else { "PressActions" };
        (v, s.and_then(|x| x.get(key)).cloned())
      }).unwrap_or((false, None));
      if valid {
        if let Some(a) = rule {
          if let Some(arr) = a.as_array() {
            if !arr.is_empty() {
              let root = w::GetAncestor(w::WindowFromPoint(pt), w::GA_ROOT);
              log_start(&format!("wheel: handled by WheelEdge side={} rule={}", side_key, a));
              queue_actions(a, root);
              return 1;
            }
          }
        }
      }
    }
  }

  if hot_corner_open && msg == w::WM_MOUSEMOVE {
    let corner = detect_screen_corner(pt);
    if corner >= 0 {
      let (changed, rule) = {
        let mut st = STATE.lock().unwrap();
        let changed = st.active_corner != corner;
        st.active_corner = corner;
        let key = match corner { 0 => "TopLeft", 1 => "TopRight", 2 => "BottomLeft", _ => "BottomRight" };
        let r = with_config(|c| {
          let s = c.raw.get("HotCorner").and_then(|x| x.get(key));
          let v = s.and_then(|x| x.get("Valid")).and_then(Value::as_bool).unwrap_or(false);
          if v { s.and_then(|x| x.get("Actions")).cloned() } else { None }
        }).unwrap_or(None);
        (changed, r)
      };
      if changed { if let Some(a) = rule { queue_actions(a, w::GetForegroundWindow()); } }
    } else { STATE.lock().unwrap().active_corner = -1; }
  }

  w::CallNextHookEx(hook, code, wp, lp)
}

unsafe extern "system" fn kbd_proc(code: i32, wp: usize, lp: isize) -> isize {
  let hook = KBD_HOOK.load(Ordering::SeqCst);
  if code != w::HC_ACTION { return w::CallNextHookEx(hook, code, wp, lp); }
  let k = &*(lp as *const w::KBDLLHOOKSTRUCT);
  if (k.flags & w::LLKHF_INJECTED) != 0 || is_paused() { return w::CallNextHookEx(hook, code, wp, lp); }
  let msg = wp as u32;
  let vk = k.vkCode;

  if msg == w::WM_KEYDOWN || msg == w::WM_SYSKEYDOWN {
    let (key_sound, key_idx, clip_open) = with_config(|c| (
      c.get_bool("KeySound", false), c.get_int("KeySoundIndex", 0),
      c.raw.get("ClipboardManager").and_then(|x| x.get("Open")).and_then(Value::as_bool).unwrap_or(false)))
      .unwrap_or((false, 0, false));
    if key_sound { crate::sound::play_key(key_idx); }

    if vk == 'C' as u32 && (w::GetAsyncKeyState(w::VK_CONTROL as i32) & 0x8000u16 as i16) != 0 && clip_open {
      let now = now_ms();
      let mut st = STATE.lock().unwrap();
      if now.saturating_sub(st.last_ctrl_c_tick) <= 450 {
        st.last_ctrl_c_tick = 0;
        drop(st);
        let hwnd = MAIN_HWND.load(Ordering::SeqCst);
        if hwnd != 0 { w::PostMessageW(hwnd, WM_SHOW_CLIPMENU, 0, 0); }
      } else { st.last_ctrl_c_tick = now; }
    }

    let (kc_open, ignore_single, fade) = with_config(|c| {
      let kc = c.raw.get("Keycast");
      (kc.and_then(|x| x.get("Open")).and_then(Value::as_bool).unwrap_or(false),
       kc.and_then(|x| x.get("IgnoreSingle")).and_then(Value::as_bool).unwrap_or(false),
       kc.and_then(|x| x.get("Fade")).and_then(Value::as_i64).unwrap_or(5))
    }).unwrap_or((false, false, 5));
    if kc_open {
      let is_mod = matches!(vk as u16,
        w::VK_CONTROL | w::VK_SHIFT | w::VK_MENU | w::VK_LWIN | w::VK_RWIN
        | 0xA0 | 0xA1 | 0xA2 | 0xA3 | 0xA4 | 0xA5);
      if !is_mod {
        let has_mod = (w::GetAsyncKeyState(w::VK_CONTROL as i32) & 0x8000u16 as i16) != 0
          || (w::GetAsyncKeyState(w::VK_SHIFT as i32) & 0x8000u16 as i16) != 0
          || (w::GetAsyncKeyState(w::VK_MENU as i32) & 0x8000u16 as i16) != 0
          || (w::GetAsyncKeyState(w::VK_LWIN as i32) & 0x8000u16 as i16) != 0
          || (w::GetAsyncKeyState(w::VK_RWIN as i32) & 0x8000u16 as i16) != 0;
        if !ignore_single || has_mod {
          let chord = crate::osd::key_chord_text(vk as u16, k.scanCode as u16, (k.flags & w::LLKHF_EXTENDED) != 0);
          crate::osd::show_keycast(&chord, (fade.max(1) as u32) * 400);
        }
      }
    }

    if vk == w::VK_CAPITAL as u32 {
      let hwnd = MAIN_HWND.load(Ordering::SeqCst);
      if hwnd != 0 { w::PostMessageW(hwnd, WM_UPDATE_CAPSLOCK, 0, 0); }
    } else if vk == w::VK_ESCAPE as u32 {
      let caps_unlock = with_config(|c| c.get_bool("CapsUnlock", false)).unwrap_or(false);
      if caps_unlock && crate::osd::caps_lock_on() {
        crate::osd::send_caps_toggle();
        let hwnd = MAIN_HWND.load(Ordering::SeqCst);
        if hwnd != 0 { w::PostMessageW(hwnd, WM_UPDATE_CAPSLOCK, 0, 0); }
      }
    }
  } else if msg == w::WM_KEYUP || msg == w::WM_SYSKEYUP {
    if vk == w::VK_CAPITAL as u32 {
      let hwnd = MAIN_HWND.load(Ordering::SeqCst);
      if hwnd != 0 { w::PostMessageW(hwnd, WM_UPDATE_CAPSLOCK, 0, 0); }
    }
  }
  w::CallNextHookEx(hook, code, wp, lp)
}

/// 亮度回调（宿主 C# 用 WMI 调整真实硬件亮度）。不使用伽马调节。
static BRIGHT_CB: AtomicUsize = AtomicUsize::new(0);

pub fn set_brightness_callback(cb: usize) { BRIGHT_CB.store(cb, Ordering::SeqCst); }

/// 宿主回报当前屏幕亮度，用于同步缓存（避免用硬编码 100 当起点）。
pub fn sync_brightness(current: i32) {
  if (0..=100).contains(&current) {
    STATE.lock().unwrap().brightness = current;
  }
}

/// 宿主真的把亮度调好了：同步缓存并提示。
pub fn brightness_applied(current: i32) {
  if (0..=100).contains(&current) {
    STATE.lock().unwrap().brightness = current;
    // 复用已有横幅（与"OCR 结果已复制"等提示同一通道），不自绘新的 OSD 组件
    crate::osd::show_banner("MouseInc", &format!("亮度 {current}%"), 900);
  }
}

pub fn adjust_brightness(dir: &str) {
  // 逻辑：up = +5，down = -5，其它（DEFAULT）= 100，clamp [0,100]
  // 关键：目标值立刻写回缓存（乐观更新），否则连续快速滚动时每次都基于旧值算出同一个目标，
  // 表现为"滚很多下亮度只变一格"。
  let target = {
    let mut st = STATE.lock().unwrap();
    let v = match dir.to_ascii_lowercase().as_str() {
      "up" => (st.brightness + 5).clamp(0, 100),
      "down" => (st.brightness - 5).clamp(0, 100),
      _ => 100,
    };
    st.brightness = v;
    v
  };
  let cb = BRIGHT_CB.load(Ordering::SeqCst);
  if cb == 0 {
    log_start("brightness: no host callback registered");
    return;
  }
  let f: extern "C" fn(i32) = unsafe { std::mem::transmute(cb) };
  f(target);
}

/// 停止时把亮度恢复到 100（仅在曾改动过时）
fn restore_brightness() {
  let changed = { let mut st = STATE.lock().unwrap(); if st.brightness != 100 { st.brightness = 100; true } else { false } };
  if changed {
    let cb = BRIGHT_CB.load(Ordering::SeqCst);
    if cb != 0 { let f: extern "C" fn(i32) = unsafe { std::mem::transmute(cb) }; f(100); }
  }
}
