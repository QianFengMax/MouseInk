//! OCR：调用 Windows.Media.Ocr（本地离线）。
//! 完整实现需 COM/WinRT 绑定；当前提供占位：从位图生成 PNG 后走简化路径。

use crate::winapi as w;

pub fn from_bitmap(hbm: w::HBITMAP) {
  unsafe { w::DeleteObject(hbm); }
  crate::osd::show_banner("MouseInc", "OCR 需要 WinRT 绑定（待补齐）", 2200);
}

pub fn from_clipboard() {
  crate::osd::show_banner("MouseInc", "OCR 需要 WinRT 绑定（待补齐）", 2200);
}
