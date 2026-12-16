//! OCR：按原版 v2.13.4 实现 —— 有道在线 OCR 接口（http://aidemo.youdao.com/ocrapi1）。
//! 反编译确认：原版使用 WININET + application/x-www-form-urlencoded，Referer 为 ocrdemo。
use crate::winapi as w;
use std::ffi::c_void;

const OCR_ENDPOINT: &str = "http://aidemo.youdao.com/ocrapi1";

// ---- WININET ----
#[link(name = "wininet")]
extern "system" {
  fn InternetOpenW(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> *mut c_void;
  fn InternetConnectW(h: *mut c_void, host: *const u16, port: u16, user: *const u16, pass: *const u16, service: u32, flags: u32, ctx: usize) -> *mut c_void;
  fn HttpOpenRequestW(h: *mut c_void, verb: *const u16, path: *const u16, version: *const u16,
    referrer: *const u16, accept_types: *const *const u16, flags: u32, ctx: usize) -> *mut c_void;
  fn HttpSendRequestW(h: *mut c_void, headers: *const u16, headers_len: u32, optional: *mut c_void, optional_len: u32) -> i32;
  fn InternetReadFile(h: *mut c_void, buf: *mut u8, to_read: u32, read: *mut u32) -> i32;
  fn InternetCloseHandle(h: *mut c_void) -> i32;
  fn HttpQueryInfoW(h: *mut c_void, info_level: u32, buf: *mut c_void, buf_len: *mut u32, index: *mut u32) -> i32;
}

const INTERNET_OPEN_TYPE_PRECONFIG: u32 = 0;
const INTERNET_SERVICE_HTTP: u32 = 3;
const INTERNET_FLAG_RELOAD: u32 = 0x80000000;
const INTERNET_FLAG_NO_CACHE_WRITE: u32 = 0x04000000;
const INTERNET_FLAG_KEEP_CONNECTION: u32 = 0x00400000;

/// 从 HBITMAP 提取图像并识别
pub fn from_bitmap(hbm: w::HBITMAP) {
  // 原版：位图 → PNG → 有道 OCR。这里先转 PNG 再上传。
  let png = crate::gdiplus::hbitmap_to_png(hbm);
  unsafe { w::DeleteObject(hbm); }
  let Some(bytes) = png else {
    crate::osd::show_banner("MouseInc [OCR]", "截图编码失败", 2800);
    return;
  };
  let b64 = {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(&bytes)
  };
  run_ocr(&b64);
}

/// 从剪贴板位图识别
pub fn from_clipboard() {
  const CF_BITMAP: u32 = 2;
  unsafe {
    if w::OpenClipboard(0) == 0 { return; }
    let h = w::GetClipboardData(CF_BITMAP);
    if h == 0 { w::CloseClipboard(); return; }
    let src = h as w::HBITMAP;
    // 克隆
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

fn run_ocr(base64_png: &str) -> bool {
  let body = format!("image={}&langType=zh&detectType=1001&line=1", url_encode(base64_png));
  let resp = post_form(OCR_ENDPOINT, &body, Some("http://aidemo.youdao.com/ocrdemo"));
  let Some(resp) = resp else {
    crate::osd::show_banner("MouseInc [OCR]", "OCR 请求失败", 2800);
    return false;
  };
  // 解析 {"errorCode":"0","Result":{"text":"..."}}
  let text = extract_text(&resp);
  if text.is_empty() {
    crate::osd::show_banner("MouseInc [OCR]", "未识别到文字", 2800);
    return false;
  }
  crate::actions::set_clipboard(&text);
  crate::osd::show_banner("MouseInc [OCR]", "OCR 结果已复制到剪贴板", 2200);
  true
}

/// 从 JSON 响应中抽取 Result.text（简易解析，避免引入完整 JSON 依赖）
fn extract_text(json: &str) -> String {
  if let Ok(v) = serde_json::from_str::<serde_json::Value>(json) {
    if let Some(t) = v.get("Result").and_then(|r| r.get("text")).and_then(|t| t.as_str()) {
      return t.to_string();
    }
    if let Some(t) = v.get("result").and_then(|r| r.get("text")).and_then(|t| t.as_str()) {
      return t.to_string();
    }
  }
  String::new()
}

fn url_encode(s: &str) -> String {
  let mut out = String::new();
  for b in s.bytes() {
    if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' || b == b'~' {
      out.push(b as char);
    } else {
      out.push_str(&format!("%{b:02X}"));
    }
  }
  out
}

/// HTTP POST（application/x-www-form-urlencoded）
fn post_form(url: &str, body: &str, referer: Option<&str>) -> Option<String> {
  unsafe {
    let agent = w::wide("MouseInc/2.13.4");
    let hinternet = InternetOpenW(agent.as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG,
      std::ptr::null(), std::ptr::null(), 0);
    if hinternet.is_null() { return None; }

    // 解析 host / path
    let rest = url.strip_prefix("http://").or_else(|| url.strip_prefix("https://")).unwrap_or(url);
    let (host, path) = match rest.find('/') {
      Some(i) => (&rest[..i], &rest[i..]),
      None => (rest, "/"),
    };
    let host_w = w::wide(host);
    let path_w = w::wide(path);
    let hconn = InternetConnectW(hinternet, host_w.as_ptr(), 80,
      std::ptr::null(), std::ptr::null(), INTERNET_SERVICE_HTTP, 0, 0);
    if hconn.is_null() { InternetCloseHandle(hinternet); return None; }

    let verb = w::wide("POST");
    let version = w::wide("HTTP/1.1");
    let referer_w = referer.map(|r| w::wide(r));
    let hreq = HttpOpenRequestW(hconn, verb.as_ptr(), path_w.as_ptr(), version.as_ptr(),
      referer_w.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
      std::ptr::null(), INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE | INTERNET_FLAG_KEEP_CONNECTION, 0);
    if hreq.is_null() {
      InternetCloseHandle(hconn); InternetCloseHandle(hinternet); return None;
    }
    let headers = w::wide("Content-Type: application/x-www-form-urlencoded; charset=UTF-8\r\n");
    let mut body_bytes = body.as_bytes().to_vec();
    let ok = HttpSendRequestW(hreq, headers.as_ptr(), headers.len() as u32 - 1,
      body_bytes.as_mut_ptr() as *mut c_void, body_bytes.len() as u32);
    if ok == 0 {
      InternetCloseHandle(hreq); InternetCloseHandle(hconn); InternetCloseHandle(hinternet);
      return None;
    }
    // 读响应
    let mut out = Vec::new();
    let mut buf = vec![0u8; 8192];
    loop {
      let mut read: u32 = 0;
      if InternetReadFile(hreq, buf.as_mut_ptr(), buf.len() as u32, &mut read) == 0 || read == 0 { break; }
      out.extend_from_slice(&buf[..read as usize]);
      if out.len() > 4 * 1024 * 1024 { break; }
    }
    InternetCloseHandle(hreq); InternetCloseHandle(hconn); InternetCloseHandle(hinternet);
    Some(String::from_utf8_lossy(&out).into_owned())
  }
}
