//! OCR：截图 PNG 交给 C# 宿主的 Windows.Media.Ocr（WinRT 离线识别）。
//! 原版 v2.13.4 的有道在线接口 http://aidemo.youdao.com/ocrapi1 已失效（返回 401 not login），
//! 改为宿主回调：Rust 传 PNG 字节 → C# 识别 → mi_ocr_result / mi_ocr_error 回调。
use crate::engine;
use crate::winapi as w;
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

static OCR_CB: AtomicUsize = AtomicUsize::new(0);

pub fn set_callback(cb: usize) { OCR_CB.store(cb, Ordering::SeqCst); }

/// 从 HBITMAP 提取图像并识别（内部负责释放 hbm）
pub fn from_bitmap(hbm: w::HBITMAP) {
  let png = crate::gdiplus::hbitmap_to_png(hbm);
  unsafe { w::DeleteObject(hbm); }
  let Some(bytes) = png else {
    engine::log_diag("ocr: png encode failed");
    crate::osd::show_banner("MouseInc [OCR]", "截图编码失败", 2800);
    return;
  };
  engine::log_diag(&format!("ocr: png bytes={}", bytes.len()));
  let cb = OCR_CB.load(Ordering::SeqCst);
  if cb == 0 {
    engine::log_diag("ocr: no host callback registered");
    crate::osd::show_banner("MouseInc [OCR]", "OCR 引擎不可用", 2800);
    return;
  }
  let f: extern "C" fn(*const u8, usize) = unsafe { std::mem::transmute(cb) };
  f(bytes.as_ptr(), bytes.len());
}

/// 字符是否属于中日韩文字/标点/全角区（用于判断字间空格是否该删除）
fn is_cjk(c: char) -> bool {
  matches!(c as u32,
    0x3000..=0x303F |   // CJK 符号和标点
    0x3040..=0x30FF |   // 平假名/片假名
    0x3400..=0x4DBF |   // 扩展 A
    0x4E00..=0x9FFF |   // 基本汉字
    0xF900..=0xFAFF |   // 兼容汉字
    0xFF00..=0xFFEF |   // 半角/全角形式
    0x20000..=0x2FA1F   // 扩展 B 及以后
  )
}

fn is_space(c: char) -> bool {
  c == ' ' || c == '\u{3000}' || c == '\u{00A0}'
}

/// Windows.Media.Ocr 会把每个中文字当成独立「词」用空格分隔，导致「快 速 开 关」。
/// 仅删除汉字/中文标点之间的空格，保留英文单词间空格与换行。
pub fn normalize_ocr(s: &str) -> String {
  let unified = s.replace("\r\n", "\n").replace('\r', "\n");
  let mut out = String::with_capacity(unified.len());
  for (li, line) in unified.split('\n').enumerate() {
    if li > 0 { out.push('\n'); }
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut buf = String::with_capacity(chars.len());
    for i in 0..n {
      let c = chars[i];
      if is_space(c) {
        let prev = if i > 0 { Some(chars[i - 1]) } else { None };
        let next = if i + 1 < n { Some(chars[i + 1]) } else { None };
        if let (Some(p), Some(nx)) = (prev, next) {
          if is_cjk(p) && is_cjk(nx) { continue; }
        }
      }
      buf.push(c);
    }
    out.push_str(buf.trim());
  }
  out
}

/// C# 宿主识别结果（空字符串表示未识别到文字）
pub fn finish(text: String) {
  let t = normalize_ocr(&text);
  if t.is_empty() {
    engine::log_diag("ocr: result empty");
    crate::osd::show_banner("MouseInc [OCR]", "未识别到文字", 2800);
    return;
  }
  engine::log_diag(&format!("ocr: result chars={}", t.chars().count()));
  crate::actions::set_clipboard(&t);
  crate::osd::show_banner("MouseInc [OCR]", "OCR 结果已复制到剪贴板", 2200);
}

pub fn fail(msg: &str) {
  engine::log_diag(&format!("ocr: failed: {}", msg));
  crate::osd::show_banner("MouseInc [OCR]", "OCR 识别失败", 2800);
}

/// 从剪贴板位图识别
pub fn from_clipboard() {
  const CF_BITMAP: u32 = 2;
  unsafe {
    if w::OpenClipboard(0) == 0 { return; }
    let h = w::GetClipboardData(CF_BITMAP);
    if h == 0 { w::CloseClipboard(); return; }
    let src = h as w::HBITMAP;
    let (wd, ht) = {
      #[repr(C)] struct BITMAP { t: i32, w: i32, h: i32, wb: i32, p: u16, b: u16, bits: *mut c_void }
      let mut bm: BITMAP = std::mem::zeroed();
      w::GetObjectW(src, std::mem::size_of::<BITMAP>() as i32, &mut bm as *mut _ as *mut c_void);
      (bm.w, bm.h)
    };
    if wd <= 0 || ht <= 0 { w::CloseClipboard(); return; }
    let screen = w::GetDC(0);
    let mem = w::CreateCompatibleDC(screen);
    let copy = w::CreateCompatibleBitmap(screen, wd, ht);
    let old = w::SelectObject(mem, copy);
    let sm = w::CreateCompatibleDC(screen);
    let sold = w::SelectObject(sm, src);
    w::BitBlt(mem, 0, 0, wd, ht, sm, 0, 0, 0x00CC0020);
    w::SelectObject(sm, sold); w::DeleteDC(sm);
    w::SelectObject(mem, old); w::DeleteDC(mem); w::ReleaseDC(0, screen);
    w::CloseClipboard();
    from_bitmap(copy);
  }
}
