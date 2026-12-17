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

/// C# 宿主识别结果（空字符串表示未识别到文字）
pub fn finish(text: String) {
  let t = text.trim().to_string();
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
