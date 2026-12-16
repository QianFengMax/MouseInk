//! 复制增强右键菜单（原版 show_clipboard_popup_menu）。
use crate::engine;
use crate::winapi as w;
use serde_json::Value;

pub fn show() {
  let menu_def = engine::with_config(|c| c.raw.get("ClipboardManager").and_then(|x| x.get("Menu")).cloned())
    .flatten();
  let Some(items) = menu_def.and_then(|v| v.as_array().cloned()) else { return; };
  if items.is_empty() { return; }
  let hwnd = engine::main_hwnd();
  if hwnd == 0 { return; }
  unsafe {
    let root = w::CreatePopupMenu();
    let mut idx: usize = 0;
    let actioned: std::sync::Arc<std::sync::Mutex<Option<Value>>> = Default::default();
    // 由于菜单项需要在回调后执行，收集 id→actions
    let mut map: Vec<(usize, Value)> = Vec::new();
    let sep = w::wide("");
    let mut sub: isize = 0;
    for item in &items {
      let name = item.get("Name").and_then(Value::as_str).unwrap_or("");
      let acts = item.get("Actions").and_then(Value::as_array).cloned().unwrap_or_default();
      let valid = item.get("Valid").and_then(Value::as_bool).unwrap_or(true);
      if acts.is_empty() && name.is_empty() {
        // 分隔线
        w::AppendMenuW(root, w::MF_SEPARATOR, 0, sep.as_ptr());
      } else if acts.is_empty() {
        // 分组标题：创建子菜单
        if sub != 0 { let tw = w::wide(name); w::AppendMenuW(root, w::MF_POPUP, sub as usize, tw.as_ptr()); }
        let tw = w::wide(name);
        sub = w::CreatePopupMenu();
        w::AppendMenuW(sub, w::MF_STRING, 0, tw.as_ptr());
      } else if valid {
        idx += 1;
        let id = engine::ID_CLIP_BASE + idx;
        let tw = w::wide(name);
        if sub != 0 { w::AppendMenuW(sub, w::MF_STRING, id, tw.as_ptr()); }
        else { w::AppendMenuW(root, w::MF_STRING, id, tw.as_ptr()); }
        map.push((id, Value::Array(acts)));
      }
    }
    if sub != 0 { let tw = w::wide(""); w::AppendMenuW(root, w::MF_POPUP, sub as usize, tw.as_ptr()); }
    let mut pt = w::POINT::default();
    w::GetCursorPos(&mut pt);
    w::SetForegroundWindow(hwnd);
    let cmd = w::TrackPopupMenu(root, w::TPM_RETURNCMD | w::TPM_NONOTIFY | w::TPM_RIGHTBUTTON,
      pt.x, pt.y, 0, hwnd, std::ptr::null());
    w::DestroyMenu(root);
    if cmd > 0 {
      for (id, acts) in map {
        if id == cmd as usize {
          engine::queue_actions(acts, w::GetForegroundWindow());
          break;
        }
      }
    }
    let _ = actioned;
  }
}
