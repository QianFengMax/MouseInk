//! GDI+ 封装：HBITMAP → PNG 字节 / 文件，保存对话框。原版用 GDI+ 编码 PNG。
use crate::winapi as w;
use std::ffi::c_void;
use std::sync::OnceLock;

#[repr(C)]
struct GdiplusStartupInput {
  GdiplusVersion: u32,
  DebugEventCallback: *mut c_void,
  SuppressBackgroundThread: i32,
  SuppressExternalCodecs: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ImageCodecInfo {
  Clsid: [u8; 16],
  FormatID: [u8; 16],
  CodecName: *const u16,
  DllName: *const u16,
  FormatDescription: *const u16,
  FilenameExtension: *const u16,
  MimeType: *const u16,
  Flags: u32,
  Version: u32,
  SigCount: u32,
  SigSize: u32,
  SigPattern: *const u8,
  SigMask: *const u8,
}

#[repr(C)]
struct OpenFileNameW {
  lStructSize: u32, hwndOwner: isize, hInstance: isize,
  lpstrFilter: *const u16, lpstrCustomFilter: *const u16, nMaxCustFilter: u32, nFilterIndex: u32,
  lpstrFile: *mut u16, nMaxFile: u32, lpstrFileTitle: *mut u16, nMaxFileTitle: u32,
  lpstrInitialDir: *const u16, lpstrTitle: *const u16, Flags: u32,
  nFileOffset: u16, nFileExtension: u16, lpstrDefExt: *const u16,
  lCustData: isize, lpfnHook: *const c_void, lpTemplateName: *const u16,
  pvReserved: *mut c_void, dwReserved: u32, FlagsEx: u32,
}

#[link(name = "gdiplus")]
extern "system" {
  #[link_name = "GdiplusStartup"]
  fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> i32;
  #[link_name = "GdipCreateBitmapFromHBITMAP"]
  fn GdipCreateBitmapFromHBITMAP(hbm: isize, hpal: *mut c_void, bitmap: *mut *mut c_void) -> i32;
  #[link_name = "GdipGetImageEncodersSize"]
  fn GdipGetImageEncodersSize(num: *mut u32, size: *mut u32) -> i32;
  #[link_name = "GdipGetImageEncoders"]
  fn GdipGetImageEncoders(num: u32, size: u32, enc: *mut ImageCodecInfo) -> i32;
  #[link_name = "GdipSaveImageToStream"]
  fn GdipSaveImageToStream(image: *mut c_void, stream: *mut c_void, clsid: *const [u8; 16], encoderParams: *const c_void) -> i32;
  #[link_name = "GdipDisposeImage"]
  fn GdipDisposeImage(image: *mut c_void) -> i32;
}

#[link(name = "ole32")]
extern "system" {
  fn CreateStreamOnHGlobal(hglob: isize, delete_on_release: i32, stream: *mut *mut c_void) -> i32;
  fn GetHGlobalFromStream(stream: *mut c_void, hglob: *mut isize) -> i32;
}

#[link(name = "comdlg32")]
extern "system" {
  fn GetSaveFileNameW(ofn: *mut OpenFileNameW) -> i32;
}

static GDIP_TOKEN: OnceLock<usize> = OnceLock::new();

/// 幂等初始化 GDI+
pub fn ensure_init() {
  GDIP_TOKEN.get_or_init(|| unsafe {
    let input = GdiplusStartupInput {
      GdiplusVersion: 1,
      DebugEventCallback: std::ptr::null_mut(),
      SuppressBackgroundThread: 0,
      SuppressExternalCodecs: 0,
    };
    let mut token: usize = 0;
    GdiplusStartup(&mut token, &input, std::ptr::null_mut());
    token
  });
}

/// 取 PNG 编码器 CLSID
unsafe fn png_codec() -> Option<[u8; 16]> {
  let mut num: u32 = 0;
  let mut size: u32 = 0;
  if GdipGetImageEncodersSize(&mut num, &mut size) != 0 || size == 0 {
    crate::engine::log_diag(&format!("gdiplus: GetImageEncodersSize failed num={num} size={size}"));
    return None;
  }
  let mut buf = vec![0u8; size as usize];
  if GdipGetImageEncoders(num, size, buf.as_mut_ptr() as *mut ImageCodecInfo) != 0 {
    crate::engine::log_diag("gdiplus: GetImageEncoders failed");
    return None;
  }
  let infos = buf.as_ptr() as *const ImageCodecInfo;
  for i in 0..num as usize {
    let info = &*infos.add(i);
    if cstr16(info.MimeType) == "image/png" {
      crate::engine::log_diag(&format!("gdiplus: png encoder clsid={:02X?}", &info.Clsid[..]));
      return Some(info.Clsid);
    }
  }
  crate::engine::log_diag("gdiplus: png encoder not found");
  None
}

unsafe fn cstr16(p: *const u16) -> String {
  if p.is_null() { return String::new(); }
  let mut n = 0usize;
  while *p.add(n) != 0 && n < 512 { n += 1; }
  String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
}

/// HBITMAP → PNG 字节
pub fn hbitmap_to_png(hbm: w::HBITMAP) -> Option<Vec<u8>> {
  ensure_init();
  unsafe {
    let mut gpbmp: *mut c_void = std::ptr::null_mut();
    // 原生签名：GdipCreateBitmapFromHBITMAP(HBITMAP hbm, HPALETTE hpal, GpBitmap** bitmap)
    let rc = GdipCreateBitmapFromHBITMAP(hbm, std::ptr::null_mut(), &mut gpbmp);
    if rc != 0 || gpbmp.is_null() {
      crate::engine::log_diag(&format!("gdiplus: GdipCreateBitmapFromHBITMAP rc={rc} bmp=0x{:X}", gpbmp as usize));
      return None;
    }
    let clsid = match png_codec() {
      Some(c) => c,
      None => { GdipDisposeImage(gpbmp); return None; }
    };
    let mut stream: *mut c_void = std::ptr::null_mut();
    if CreateStreamOnHGlobal(0, 1, &mut stream) != 0 || stream.is_null() {
      GdipDisposeImage(gpbmp); return None;
    }
    let st = GdipSaveImageToStream(gpbmp, stream, &clsid, std::ptr::null());
    GdipDisposeImage(gpbmp);
    if st != 0 {
      crate::engine::log_diag(&format!("gdiplus: GdipSaveImageToStream rc={st}"));
      return None;
    }
    let mut hglobal: isize = 0;
    if GetHGlobalFromStream(stream, &mut hglobal) != 0 || hglobal == 0 {
      crate::engine::log_diag("gdiplus: GetHGlobalFromStream failed");
      return None;
    }
    let ptr = w::GlobalLock(hglobal) as *const u8;
    if ptr.is_null() { return None; }
    let total = w::GlobalSize(hglobal) as usize;
    if total == 0 { w::GlobalUnlock(hglobal); return None; }
    let bytes = std::slice::from_raw_parts(ptr, total).to_vec();
    w::GlobalUnlock(hglobal);
    Some(bytes)
  }
}

/// 保存 PNG（无对话框）
pub fn save_png(hbm: w::HBITMAP, path: &std::path::Path) -> bool {
  match hbitmap_to_png(hbm) {
    Some(b) => std::fs::write(path, b).is_ok(),
    None => false,
  }
}

/// 弹保存对话框并写 PNG
pub fn save_png_dialog(hbm: w::HBITMAP, default_name: &str) -> Option<String> {
  unsafe {
    let filter = w::wide("PNG 图片 (*.png)\0*.png\0所有文件 (*.*)\0*.*\0\0");
    let title = w::wide("保存截图");
    let def_ext = w::wide("png");
    let mut file_buf = [0u16; 1024];
    let name_w = w::wide(default_name);
    let n = name_w.len().min(1023);
    file_buf[..n].copy_from_slice(&name_w[..n]);
    let mut ofn = OpenFileNameW {
      lStructSize: std::mem::size_of::<OpenFileNameW>() as u32,
      hwndOwner: crate::engine::main_hwnd(),
      hInstance: 0,
      lpstrFilter: filter.as_ptr(),
      lpstrCustomFilter: std::ptr::null(),
      nMaxCustFilter: 0,
      nFilterIndex: 1,
      lpstrFile: file_buf.as_mut_ptr(),
      nMaxFile: 1024,
      lpstrFileTitle: std::ptr::null_mut(),
      nMaxFileTitle: 0,
      lpstrInitialDir: std::ptr::null(),
      lpstrTitle: title.as_ptr(),
      Flags: 0x00000002 | 0x00000008 | 0x00080000, // OVERWRITEPROMPT|PATHMUSTEXIST|NOCHANGEDIR
      nFileOffset: 0,
      nFileExtension: 0,
      lpstrDefExt: def_ext.as_ptr(),
      lCustData: 0,
      lpfnHook: std::ptr::null(),
      lpTemplateName: std::ptr::null(),
      pvReserved: std::ptr::null_mut(),
      dwReserved: 0,
      FlagsEx: 0,
    };
    if GetSaveFileNameW(&mut ofn) != 0 {
      let len = w::lstrlenW(file_buf.as_ptr()) as usize;
      let path = String::from_utf16_lossy(&file_buf[..len]);
      if save_png(hbm, std::path::Path::new(&path)) {
        crate::osd::show_banner("MouseInc", &format!("已保存 {path}"), 2200);
        return Some(path);
      }
      crate::osd::show_banner("MouseInc", "保存失败", 2200);
    }
    None
  }
}
