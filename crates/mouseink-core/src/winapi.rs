#![allow(non_snake_case, non_camel_case_types, dead_code)]
//! 最小手工 Win32 声明，避免依赖 windows-sys 版本 API 差异。
use core::ffi::c_void;

pub type HWND = isize;
pub type HHOOK = isize;
pub type HINSTANCE = isize;
pub type HMODULE = isize;
pub type HDC = isize;
pub type HGDIOBJ = isize;
pub type HPEN = isize;
pub type HBRUSH = isize;
pub type HBITMAP = isize;
pub type HCURSOR = isize;
pub type HICON = isize;
pub type LRESULT = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type ATOM = u16;
pub type HOOKPROC = Option<unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT>;
pub type WNDPROC = Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>;

#[repr(C)] #[derive(Clone, Copy, Default, Debug)] pub struct POINT { pub x: i32, pub y: i32 }
#[repr(C)] #[derive(Clone, Copy, Default, Debug)] pub struct RECT { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
#[repr(C)] #[derive(Clone, Copy)] pub struct MONITORINFO {
  pub cbSize: u32, pub rcMonitor: RECT, pub rcWork: RECT, pub dwFlags: u32,
}
impl Default for MONITORINFO {
  fn default() -> Self { Self { cbSize: std::mem::size_of::<MONITORINFO>() as u32,
    rcMonitor: RECT::default(), rcWork: RECT::default(), dwFlags: 0 } }
}

#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct MSG { pub hwnd: HWND, pub message: u32, pub wParam: WPARAM, pub lParam: LPARAM, pub time: u32, pub pt: POINT, pub lPrivate: u32 }

#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct LOGFONTW {
  pub lfHeight: i32, pub lfWidth: i32, pub lfEscapement: i32, pub lfOrientation: i32,
  pub lfWeight: i32, pub lfItalic: u8, pub lfUnderline: u8, pub lfStrikeOut: u8,
  pub lfCharSet: u8, pub lfOutPrecision: u8, pub lfClipPrecision: u8, pub lfQuality: u8,
  pub lfPitchAndFamily: u8, pub lfFaceName: [u16; 32],
}
#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct SIZEL { pub cx: i32, pub cy: i32 }
#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct BITMAPINFOHEADER {
  pub biSize: u32, pub biWidth: i32, pub biHeight: i32, pub biPlanes: u16, pub biBitCount: u16,
  pub biCompression: u32, pub biSizeImage: u32, pub biXPelsPerMeter: i32, pub biYPelsPerMeter: i32,
  pub biClrUsed: u32, pub biClrImportant: u32,
}
#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct BITMAPINFO { pub bmiHeader: BITMAPINFOHEADER, pub bmiColors: [u32; 3] }
#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct BLENDFUNCTION { pub BlendOp: u8, pub BlendFlags: u8, pub SourceConstantAlpha: u8, pub AlphaFormat: u8 }
#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct CURSORINFO { pub cbSize: u32, pub flags: u32, pub hCursor: HCURSOR, pub ptScreenPos: POINT }
#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct KBDLLHOOKSTRUCT { pub vkCode: u32, pub scanCode: u32, pub flags: u32, pub time: u32, pub dwExtraInfo: usize }
#[repr(C)]
pub struct DWM_THUMBNAIL_PROPERTIES {
  pub dwFlags: u32, pub rcDestination: RECT, pub rcSource: RECT,
  pub opacity: u8, pub fVisible: i32, pub fSourceClientAreaOnly: i32,
}
impl Default for DWM_THUMBNAIL_PROPERTIES {
  fn default() -> Self { Self { dwFlags: 0, rcDestination: RECT::default(), rcSource: RECT::default(),
    opacity: 255, fVisible: 1, fSourceClientAreaOnly: 0 } }
}
#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct MSLLHOOKSTRUCT { pub pt: POINT, pub mouseData: u32, pub flags: u32, pub time: u32, pub dwExtraInfo: usize }

/// 菜单信息（SetMenuInfo）
#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct MENUINFO {
  pub cbSize: u32, pub fMask: u32, pub dwStyle: u32, pub cyMax: u32,
  pub hbrBack: isize, pub dwContextHelpID: u32, pub dwMenuData: isize,
}

/// 自绘菜单：测量消息结构（WM_MEASUREITEM）
#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct MEASUREITEMSTRUCT {
  pub CtlType: u32, pub CtlID: u32, pub itemID: u32,
  pub itemWidth: u32, pub itemHeight: u32, pub itemData: usize,
}

/// 自绘菜单：绘制消息结构（WM_DRAWITEM）
#[repr(C)] #[derive(Clone, Copy, Default)]
pub struct DRAWITEMSTRUCT {
  pub CtlType: u32, pub CtlID: u32, pub itemID: u32,
  pub itemAction: u32, pub itemState: u32,
  pub hwndItem: HWND, pub hDC: HDC, pub rcItem: RECT, pub itemData: usize,
}

#[repr(C)] pub struct PAINTSTRUCT {
  pub hdc: HDC, pub fErase: i32, pub rcPaint: RECT,
  pub fRestore: i32, pub fIncUpdate: i32, pub rgbReserved: [u8; 32],
}

#[repr(C)]
pub struct WNDCLASSEXW {
  pub cbSize: u32, pub style: u32, pub lpfnWndProc: WNDPROC,
  pub cbClsExtra: i32, pub cbWndExtra: i32, pub hInstance: HINSTANCE,
  pub hIcon: HICON, pub hCursor: HCURSOR, pub hbrBackground: isize,
  pub lpszMenuName: *const u16, pub lpszClassName: *const u16, pub hIconSm: HICON,
}

#[repr(C)] #[derive(Clone, Copy, Default)] pub struct MOUSEINPUT {
  pub dx: i32, pub dy: i32, pub mouseData: u32, pub dwFlags: u32,
  pub time: u32, pub dwExtraInfo: usize,
}
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct KEYBDINPUT {
  pub wVk: u16, pub wScan: u16, pub dwFlags: u32, pub time: u32, pub dwExtraInfo: usize,
}
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct HARDWAREINPUT {
  pub uMsg: u32, pub wParamL: u16, pub wParamH: u16,
}
#[repr(C)] pub union INPUT_UNION { pub mi: MOUSEINPUT, pub ki: KEYBDINPUT, pub hi: HARDWAREINPUT }
#[repr(C)] pub struct INPUT { pub r#type: u32, pub u: INPUT_UNION }
impl INPUT {
  pub fn mouse(m: MOUSEINPUT) -> Self { Self { r#type: INPUT_MOUSE, u: INPUT_UNION { mi: m } } }
  pub fn key(k: KEYBDINPUT) -> Self { Self { r#type: INPUT_KEYBOARD, u: INPUT_UNION { ki: k } } }
}

#[repr(C)]
pub struct SHELLEXECUTEINFOW {
  pub cbSize: u32, pub fMask: u32, pub hwnd: HWND,
  pub lpVerb: *const u16, pub lpFile: *const u16, pub lpParameters: *const u16,
  pub lpDirectory: *const u16, pub nShow: i32, pub hInstApp: isize,
  pub lpIDList: *mut c_void, pub lpClass: *const u16, pub hKeyClass: isize,
  pub dwHotKey: u32, pub hIcon: isize, pub hProcess: isize,
}

pub const WH_MOUSE_LL: i32 = 14;
pub const HC_ACTION: i32 = 0;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_RBUTTONDBLCLK: u32 = 0x0206;
pub const WM_MBUTTONDOWN: u32 = 0x0207;
pub const WM_MBUTTONUP: u32 = 0x0208;
pub const WM_XBUTTONDOWN: u32 = 0x020B;
pub const WM_XBUTTONUP: u32 = 0x020C;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_SYSKEYUP: u32 = 0x0105;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_CREATE: u32 = 0x0001;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_QUIT: u32 = 0x0012;
pub const WM_NCLBUTTONDOWN: u32 = 0x00A1;
pub const WM_SYSCOMMAND: u32 = 0x0112;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_LBUTTONDOWN_NC: u32 = 0x00A1;

pub const INPUT_MOUSE: u32 = 0;
pub const INPUT_KEYBOARD: u32 = 1;
pub const MOUSEEVENTF_MOVE: u32 = 0x0001;
pub const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
pub const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
pub const MOUSEEVENTF_RIGHTDOWN: u32 = 0x0008;
pub const MOUSEEVENTF_RIGHTUP: u32 = 0x0010;
pub const MOUSEEVENTF_MIDDLEDOWN: u32 = 0x0020;
pub const MOUSEEVENTF_MIDDLEUP: u32 = 0x0040;
pub const MOUSEEVENTF_WHEEL: u32 = 0x0800;
pub const MOUSEEVENTF_ABSOLUTE: u32 = 0x8000;
pub const KEYEVENTF_EXTENDEDKEY: u32 = 0x0001;
pub const KEYEVENTF_KEYUP: u32 = 0x0002;

pub const VK_SHIFT: u16 = 0x10;
pub const VK_CONTROL: u16 = 0x11;
pub const VK_MENU: u16 = 0x12;
pub const VK_CAPITAL: u16 = 0x14;
pub const VK_ESCAPE: u16 = 0x1B;
pub const VK_SPACE: u16 = 0x20;
pub const VK_PRIOR: u16 = 0x21;
pub const VK_NEXT: u16 = 0x22;
pub const VK_END: u16 = 0x23;
pub const VK_HOME: u16 = 0x24;
pub const VK_LEFT: u16 = 0x25;
pub const VK_UP: u16 = 0x26;
pub const VK_RIGHT: u16 = 0x27;
pub const VK_DOWN: u16 = 0x28;
pub const VK_INSERT: u16 = 0x2D;
pub const VK_DELETE: u16 = 0x2E;
pub const VK_LWIN: u16 = 0x5B;
pub const VK_RWIN: u16 = 0x5C;
pub const VK_APPS: u16 = 0x5D;
pub const VK_SNAPSHOT: u16 = 0x2C;
pub const VK_TAB: u16 = 0x09;
pub const VK_RETURN: u16 = 0x0D;
pub const VK_BACK: u16 = 0x08;
pub const VK_F1: u16 = 0x70;
pub const VK_F4: u16 = 0x73;
pub const VK_F5: u16 = 0x74;
pub const VK_F12: u16 = 0x7B;
pub const VK_VOLUME_MUTE: u16 = 0xAD;
pub const VK_VOLUME_DOWN: u16 = 0xAE;
pub const VK_VOLUME_UP: u16 = 0xAF;
pub const VK_MEDIA_NEXT_TRACK: u16 = 0xB0;
pub const VK_MEDIA_PREV_TRACK: u16 = 0xB1;
pub const VK_MEDIA_PLAY_PAUSE: u16 = 0xB3;

pub const GA_ROOT: u32 = 2;
pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
pub const LLMHF_INJECTED: u32 = 0x00000001;
pub const LLKHF_INJECTED: u32 = 0x00000010;
pub const LLKHF_EXTENDED: u32 = 0x00000001;
pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;
pub const MOD_NOREPEAT: u32 = 0x4000;
pub const WM_APP: u32 = 0x8000;
pub const WM_SETTINGCHANGE: u32 = 0x001A;
pub const WM_THEMECHANGED: u32 = 0x031A;
pub const WM_SYSCOLORCHANGE: u32 = 0x0015;
pub const WM_MBUTTONDOWN_NC: u32 = 0x00A7;
pub const WM_MOUSEMOVE_NC: u32 = 0x00A0;
pub const GA_ROOTOWNER: u32 = 3;
pub const SM_CXSMICON: i32 = 49;
pub const SM_CYSMICON: i32 = 50;
pub const GCLP_HICON: i32 = -14;
pub const WM_NCCALCSIZE: u32 = 0x0083;
pub const WM_INITMENUPOPUP: u32 = 0x0117;
pub const WM_ENTERIDLE: u32 = 0x0121;
// MENUINFO
pub const MIM_BACKGROUND: u32 = 0x00000002;
pub const MIM_STYLE: u32 = 0x00000010;
pub const MNS_NOCHECK: u32 = 0x80000000;
pub const TPM_RETURNCMD: u32 = 0x0100;
pub const TPM_NONOTIFY: u32 = 0x0080;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const MF_SEPARATOR: u32 = 0x00000800;
pub const MF_POPUP: u32 = 0x00000010;
pub const MF_CHECKED: u32 = 0x00000008;
pub const MF_STRING: u32 = 0x00000000;
pub const MF_OWNERDRAW: u32 = 0x00000100;
pub const MF_GRAYED: u32 = 0x00000001;
pub const MF_DISABLED: u32 = 0x00000002;
pub const MF_UNCHECKED: u32 = 0x00000000;
// 自绘消息
pub const WM_DRAWITEM: u32 = 0x002B;
pub const WM_MEASUREITEM: u32 = 0x002C;
pub const ODT_MENU: u32 = 1;
pub const ODA_DRAWENTIRE: u32 = 0x0001;
pub const ODA_SELECT: u32 = 0x0002;
pub const ODS_SELECTED: u32 = 0x0001;
pub const ODS_GRAYED: u32 = 0x0002;
pub const ODS_DISABLED: u32 = 0x0004;
pub const ODS_CHECKED: u32 = 0x0008;
// DrawTextW 格式
pub const DT_LEFT: u32 = 0x0000;
pub const DT_CENTER: u32 = 0x0001;
pub const DT_RIGHT: u32 = 0x0002;
pub const DT_VCENTER: u32 = 0x0004;
pub const DT_SINGLELINE: u32 = 0x0020;
// 系统颜色
pub const COLOR_MENU: i32 = 4;
pub const COLOR_MENUTEXT: i32 = 7;
pub const COLOR_HIGHLIGHT: i32 = 13;
pub const COLOR_HIGHLIGHTTEXT: i32 = 14;
pub const COLOR_GRAYTEXT: i32 = 17;
pub const LOGPIXELSY: i32 = 90;
pub const WM_IME_CONTROL: u32 = 0x0283;
pub const IMC_GETCONVERSIONMODE: usize = 0x0001;
pub const INVALID_HANDLE_VALUE: isize = -1;
pub const SMTO_ABORTIFHUNG: u32 = 0x0002;
pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const SPI_GETWORKAREA: u32 = 0x0030;
pub const WH_KEYBOARD_LL: i32 = 13;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_NCHITTEST: u32 = 0x0084;
pub const WM_NCRBUTTONUP: u32 = 0x00A5;
pub const WM_NCLBUTTONDBLCLK: u32 = 0x00A3;
pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
pub const WS_VISIBLE: u32 = 0x10000000;
pub const WS_EX_TOPMOST: u32 = 0x00000008;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const GWL_EXSTYLE: i32 = -20;
pub const GWLP_USERDATA: i32 = -21;
pub const GWLP_WNDPROC: i32 = -4;
pub const SPI_GETWORKAREA_DUP: u32 = 0;
pub const BITMAP_INFO_DEFAULT: (i32, i32) = (0, 0);
pub const SPI_SETDESKWALLPAPER: u32 = 0x0014;

pub const WS_POPUP: u32 = 0x80000000;
pub const WS_EX_LAYERED: u32 = 0x00080000;
pub const WS_EX_TRANSPARENT: u32 = 0x00000020;
pub const WS_EX_TOOLWINDOW: u32 = 0x00000080;
pub const WS_EX_NOACTIVATE: u32 = 0x08000000;
pub const LWA_COLORKEY: u32 = 0x00000001;
pub const LWA_ALPHA: u32 = 0x00000002;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOW: i32 = 5;
pub const SW_MINIMIZE: i32 = 6;
pub const SW_RESTORE: i32 = 9;
pub const SW_MAXIMIZE: i32 = 3;
pub const HWND_TOPMOST: isize = -1;
pub const HWND_NOTOPMOST: isize = -2;
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_SHOWWINDOW: u32 = 0x0040;
pub const SWP_FRAMECHANGED: u32 = 0x0020;

pub const PS_SOLID: i32 = 0;
pub const TRANSPARENT: i32 = 1;
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SM_XVIRTUALSCREEN: i32 = 76;
pub const SM_YVIRTUALSCREEN: i32 = 77;
pub const SM_CXVIRTUALSCREEN: i32 = 78;
pub const SM_CYVIRTUALSCREEN: i32 = 79;
pub const SC_CLOSE: usize = 0xF060;
pub const SC_MAXIMIZE: usize = 0xF030;
pub const SC_MINIMIZE: usize = 0xF020;
pub const SC_RESTORE: usize = 0xF120;
pub const SC_MONITORPOWER: usize = 0xF170;
pub const HTCAPTION: usize = 2;
pub const CF_UNICODETEXT: u32 = 13;
pub const GMEM_MOVEABLE: u32 = 0x0002;
pub const SEE_MASK_NOCLOSEPROCESS: u32 = 0x00000040;
pub const INFINITE: u32 = 0xFFFFFFFF;
pub const HKEY_CURRENT_USER: isize = 0x80000001u32 as i32 as isize;
pub const HKEY_LOCAL_MACHINE: isize = 0x80000002u32 as i32 as isize;
pub const HKEY_CLASSES_ROOT: isize = 0x80000000u32 as i32 as isize;
pub const HKEY_USERS: isize = 0x80000003u32 as i32 as isize;
pub const HKEY_CURRENT_CONFIG: isize = 0x80000005u32 as i32 as isize;
pub const KEY_READ: u32 = 0x20019;
pub const KEY_WRITE: u32 = 0x20006;
pub const REG_SZ: u32 = 1;
pub const REG_DWORD: u32 = 4;

/// 便捷：像素高负值 + 字重
pub fn CreateFontW_manual(px: i32, weight: i32) -> HGDIOBJ {
  let face = wide("Microsoft YaHei UI");
  unsafe { CreateFontW(px, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 4, 0, face.as_ptr()) }
}
pub fn CreateFontIndirectW_manual(lf: *const u8) -> HGDIOBJ {
  unsafe { CreateFontIndirectW(lf as *const LOGFONTW) }
}

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
pub fn rgb(hex: &str) -> u32 {
  let h = hex.trim_start_matches('#');
  if h.len() != 6 { return 0xE47542; }
  let r = u32::from_str_radix(&h[0..2], 16).unwrap_or(228);
  let g = u32::from_str_radix(&h[2..4], 16).unwrap_or(117);
  let b = u32::from_str_radix(&h[4..6], 16).unwrap_or(66);
  (b << 16) | (g << 8) | r // COLORREF = 0x00BBGGRR
}

#[link(name = "user32")]
extern "system" {
  pub fn SetWindowsHookExW(idHook: i32, lpfn: HOOKPROC, hMod: HINSTANCE, dwThreadId: u32) -> HHOOK;
  pub fn UnhookWindowsHookEx(hhk: HHOOK) -> i32;
  pub fn CallNextHookEx(hhk: HHOOK, nCode: i32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
  pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, fMin: u32, fMax: u32) -> i32;
  pub fn PeekMessageW(lpMsg: *mut MSG, hWnd: HWND, fMin: u32, fMax: u32, wRemoveMsg: u32) -> i32;
  pub fn TranslateMessage(lpMsg: *const MSG) -> i32;
  pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
  pub fn PostThreadMessageW(idThread: u32, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> i32;
  pub fn PostQuitMessage(nExitCode: i32);
  pub fn PostMessageW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> i32;
  pub fn SendMessageW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
  pub fn DefWindowProcW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
  pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
  pub fn CreateWindowExW(dwExStyle: u32, lpClassName: *const u16, lpWindowName: *const u16,
    dwStyle: u32, x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: isize, inst: HINSTANCE, param: *mut c_void) -> HWND;
  pub fn DestroyWindow(hWnd: HWND) -> i32;
  pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> i32;
  pub fn SetLayeredWindowAttributes(hWnd: HWND, crKey: u32, bAlpha: u8, dwFlags: u32) -> i32;
  pub fn SetWindowPos(hWnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
  pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> i32;
  pub fn MoveWindow(hWnd: HWND, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
  pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, erase: i32) -> i32;
  pub fn UpdateWindow(hWnd: HWND) -> i32;
  pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
  pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> i32;
  pub fn GetDC(hWnd: HWND) -> HDC;
  pub fn ReleaseDC(hWnd: HWND, hdc: HDC) -> i32;
  pub fn GetCursorPos(lpPoint: *mut POINT) -> i32;
  pub fn SetCursorPos(x: i32, y: i32) -> i32;
  pub fn SendInput(nInputs: u32, pInputs: *const INPUT, cbSize: i32) -> u32;
  pub fn GetForegroundWindow() -> HWND;
  pub fn SetForegroundWindow(hWnd: HWND) -> i32;
  pub fn GetWindowThreadProcessId(hWnd: HWND, pid: *mut u32) -> u32;
  pub fn GetWindowTextW(hWnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
  pub fn GetDlgItem(hDlg: HWND, nIDDlgItem: i32) -> HWND;
  pub fn GetWindowTextLengthW(hWnd: HWND) -> i32;
  pub fn GetClassNameW(hWnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
  pub fn EnumWindows(lpEnumFunc: Option<unsafe extern "system" fn(HWND, LPARAM) -> i32>, lParam: LPARAM) -> i32;
  pub fn EnumThreadWindows(dwThreadId: u32, lpfn: Option<unsafe extern "system" fn(HWND, LPARAM) -> i32>, lParam: LPARAM) -> i32;
  pub fn GetCurrentThreadId() -> u32;
  pub fn SetMenuInfo(hMenu: isize, lpcmi: *const MENUINFO) -> i32;
  pub fn IsWindowVisible(hWnd: HWND) -> i32;
  pub fn GetSystemMetrics(nIndex: i32) -> i32;
  pub fn LoadCursorW(hInst: HINSTANCE, lpCursorName: isize) -> HCURSOR;
  pub fn GetAsyncKeyState(vKey: i32) -> i16;
  pub fn GetKeyState(vKey: i32) -> i16;
  pub fn MapVirtualKeyW(uCode: u32, uMapType: u32) -> u32;
  pub fn VkKeyScanW(ch: u16) -> i16;
  pub fn OpenClipboard(hWnd: HWND) -> i32;
  pub fn CloseClipboard() -> i32;
  pub fn EmptyClipboard() -> i32;
  pub fn SetClipboardData(uFormat: u32, hMem: isize) -> isize;
  pub fn GetClipboardData(uFormat: u32) -> isize;
  pub fn RegisterHotKey(hWnd: HWND, id: i32, fsModifiers: u32, vk: u32) -> i32;
  pub fn UnregisterHotKey(hWnd: HWND, id: i32) -> i32;
  pub fn SHAppBarMessage(dwMessage: u32, pData: *mut c_void) -> usize;
  pub fn SendMessageTimeoutW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM, fuFlags: u32, uTimeout: u32, lpdwResult: *mut usize) -> LRESULT;
  pub fn UpdateLayeredWindow(hWnd: HWND, hdcDst: HDC, pptDst: *const POINT, psize: *const isize,
    hdcSrc: HDC, pptSrc: *const POINT, crKey: u32, pblend: *const BLENDFUNCTION, dwFlags: u32) -> i32;
  pub fn SetCapture(hWnd: HWND) -> HWND;
  pub fn ReleaseCapture() -> i32;
  pub fn GetCursorInfo(pci: *mut CURSORINFO) -> i32;
  pub fn DrawIconEx(hdc: HDC, x: i32, y: i32, hIcon: HICON, cx: i32, cy: i32, istepIfAniCur: u32, hbrFlickerFreeDraw: HBRUSH, diFlags: u32) -> i32;
  pub fn CreatePopupMenu() -> isize;
  pub fn AppendMenuW(hMenu: isize, uFlags: u32, uIDNewItem: usize, lpNewItem: *const u16) -> i32;
  pub fn TrackPopupMenu(hMenu: isize, uFlags: u32, x: i32, y: i32, nReserved: i32, hWnd: HWND, prcRect: *const RECT) -> i32;
  pub fn DestroyMenu(hMenu: isize) -> i32;
  pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
  pub fn LoadImageW(hInst: HINSTANCE, name: *const u16, type_: u32, cx: i32, cy: i32, fuLoad: u32) -> isize;
  pub fn DestroyIcon(hIcon: HICON) -> i32;
  pub fn GetClassLongW(hWnd: HWND, nIndex: i32) -> u32;
  pub fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: u32) -> i32;
  pub fn RegisterWindowMessageW(lpString: *const u16) -> u32;
  pub fn GetAncestor(hwnd: HWND, gaFlags: u32) -> HWND;
  pub fn IsWindow(hWnd: HWND) -> i32;
  pub fn GetWindowDC(hWnd: HWND) -> HDC;
  pub fn ScreenToClient(hWnd: HWND, lpPoint: *mut POINT) -> i32;
  pub fn ClientToScreen(hWnd: HWND, lpPoint: *mut POINT) -> i32;
  pub fn GetMonitorInfoW(hMonitor: isize, lpmi: *mut MONITORINFO) -> i32;
  pub fn MonitorFromWindow(hwnd: HWND, dwFlags: u32) -> isize;
  pub fn MonitorFromPoint(pt: POINT, dwFlags: u32) -> isize;
  pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: u32, lpTimerFunc: *mut c_void) -> usize;
  pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> i32;
  pub fn IsZoomed(hWnd: HWND) -> i32;
  pub fn IsIconic(hWnd: HWND) -> i32;
  pub fn SetWindowTextW(hWnd: HWND, lpString: *const u16) -> i32;
  pub fn GetKeyNameTextW(lParam: i32, lpString: *mut u16, cchSize: i32) -> i32;
  pub fn SystemParametersInfoW(uiAction: u32, uiParam: u32, pvParam: *mut c_void, fWinIni: u32) -> i32;
  pub fn WindowFromPoint(Point: POINT) -> HWND;
  pub fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
  pub fn FindWindowExW(parent: HWND, childAfter: HWND, lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
  pub fn GetWindowLongW(hWnd: HWND, nIndex: i32) -> i32;
  pub fn SetWindowLongW(hWnd: HWND, nIndex: i32, dwNewLong: i32) -> i32;
  pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: i32) -> isize;
  pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
  pub fn CallWindowProcW(lpPrevWndFunc: isize, hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
  pub fn GetWindow(hWnd: HWND, uCmd: u32) -> HWND;
  pub fn BringWindowToTop(hWnd: HWND) -> i32;
  pub fn EnumChildWindows(hWndParent: HWND, lpEnumFunc: Option<unsafe extern "system" fn(HWND, LPARAM) -> i32>, lParam: LPARAM) -> i32;
  pub fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
  pub fn DrawTextW(hdc: HDC, lpchText: *const u16, cchText: i32, lprc: *mut RECT, format: u32) -> i32;
  pub fn GetSysColor(nIndex: i32) -> u32;
  pub fn GetSysColorBrush(nIndex: i32) -> HBRUSH;
}

#[link(name = "kernel32")]
extern "system" {
  pub fn GetCurrentThreadId() -> u32;
  pub fn GetModuleHandleW(lpModuleName: *const u16) -> HMODULE;
  pub fn GetModuleHandleExW(dwFlags: u32, lpModuleName: *const u16, phModule: *mut HMODULE) -> i32;
  pub fn LoadLibraryW(lpLibFileName: *const u16) -> HMODULE;
  pub fn GetProcAddress(hModule: HMODULE, lpProcName: *const u8) -> isize;
  pub fn GlobalAlloc(uFlags: u32, dwBytes: usize) -> isize;
  pub fn GlobalLock(hMem: isize) -> *mut c_void;
  pub fn GlobalUnlock(hMem: isize) -> i32;
  pub fn GlobalSize(hMem: isize) -> usize;
  pub fn lstrlenW(lpString: *const u16) -> i32;
  pub fn GetModuleFileNameW(hModule: HMODULE, lpFilename: *mut u16, nSize: u32) -> u32;
  pub fn ExpandEnvironmentStringsW(lpSrc: *const u16, lpDst: *mut u16, nSize: u32) -> u32;
  pub fn CreateMutexW(lpMutexAttributes: *mut c_void, bInitialOwner: i32, lpName: *const u16) -> isize;
  pub fn GetEnvironmentVariableW(lpName: *const u16, lpBuffer: *mut u16, nSize: u32) -> u32;
  pub fn WaitForSingleObject(hHandle: isize, dwMilliseconds: u32) -> u32;
  pub fn CloseHandle(hObject: isize) -> i32;
  pub fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> isize;
  pub fn QueryFullProcessImageNameW(hProcess: isize, dwFlags: u32, lpExeName: *mut u16, lpdwSize: *mut u32) -> i32;
  pub fn GetLastError() -> u32;
  pub fn SetLastError(dwErrorCode: u32);
}

#[link(name = "gdi32")]
extern "system" {
  pub fn CreatePen(iStyle: i32, iWidth: i32, crColor: u32) -> HPEN;
  pub fn CreateSolidBrush(crColor: u32) -> HBRUSH;
  pub fn DeleteObject(hObject: HGDIOBJ) -> i32;
  pub fn SelectObject(hdc: HDC, hgdiobj: HGDIOBJ) -> HGDIOBJ;
  pub fn MoveToEx(hdc: HDC, x: i32, y: i32, lpPoint: *mut POINT) -> i32;
  pub fn LineTo(hdc: HDC, x: i32, y: i32) -> i32;
  pub fn SetROP2(hdc: HDC, iRopMode: i32) -> i32;
  pub fn SetTextColor(hdc: HDC, crColor: u32) -> u32;
  pub fn SetBkMode(hdc: HDC, iBkMode: i32) -> i32;
  pub fn GetTextExtentPoint32W(hdc: HDC, lpString: *const u16, c: i32, lpSize: *mut SIZEL) -> i32;
  pub fn TextOutW(hdc: HDC, x: i32, y: i32, lpString: *const u16, nCount: i32) -> i32;
  pub fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> i32;
  pub fn Rectangle(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> i32;
  pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
  pub fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP;
  pub fn DeleteDC(hdc: HDC) -> i32;
  pub fn StretchBlt(hdcDst: HDC, x: i32, y: i32, cx: i32, cy: i32, hdcSrc: HDC, x1: i32, y1: i32, cx1: i32, cy1: i32, rop: u32) -> i32;
  pub fn GetObjectW(h: HGDIOBJ, c: i32, pv: *mut c_void) -> i32;
  pub fn BitBlt(hdcDst: HDC, x: i32, y: i32, cx: i32, cy: i32, hdcSrc: HDC, x1: i32, y1: i32, rop: u32) -> i32;
  pub fn CreateDIBSection(hdc: HDC, pbmi: *const BITMAPINFO, usage: u32, ppvBits: *mut *mut c_void, hSection: isize, offset: u32) -> HBITMAP;
  pub fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> isize;
  // 注意：不使用 SetDeviceGammaRamp（伽马调节），亮度统一走 WMI 硬件亮度（见 C# BrightnessService）。
  pub fn CreateFontIndirectW(lf: *const LOGFONTW) -> HGDIOBJ;
  pub fn CreateFontW(cHeight: i32, cWidth: i32, cEscapement: i32, cOrientation: i32, cWeight: i32,
    bItalic: u32, bUnderline: u32, bStrikeOut: u32, iCharSet: u32, iOutPrecision: u32,
    iClipPrecision: u32, iQuality: u32, iPitchAndFamily: u32, pszFaceName: *const u16) -> HGDIOBJ;

  pub fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
  pub fn ShellExecuteW(hWnd: HWND, lpOperation: *const u16, lpFile: *const u16,
    lpParameters: *const u16, lpDirectory: *const u16, nShowCmd: i32) -> isize;
  pub fn ShellExecuteExW(lpExecInfo: *mut SHELLEXECUTEINFOW) -> i32;
  #[link_name = "SHEmptyRecycleBinW"]
  #[link_name = "SHEmptyRecycleBinW"]
  pub fn SHEmptyRecycleBin(hwnd: HWND, pszPath: *const u16, dwFlags: u32) -> i32;
  pub fn SHOpenFolderAndSelectItems(pidlFolder: *const c_void, cidl: u32, apidl: *const *const c_void, dwFlags: u32) -> i32;
  pub fn ILCreateFromPathW(pszPath: *const u16) -> *mut c_void;
  pub fn ILFree(pidl: *mut c_void);
  pub fn CommandLineToArgvW(lpCmdLine: *const u16, pNumArgs: *mut i32) -> *mut *mut u16;
}

#[link(name = "dwmapi")]
extern "system" {
  pub fn DwmRegisterThumbnail(dest: HWND, src: HWND, phThumbnailId: *mut isize) -> i32;
  pub fn DwmUpdateThumbnailProperties(hThumbnailId: isize, ptnProperties: *const DWM_THUMBNAIL_PROPERTIES) -> i32;
  pub fn DwmUnregisterThumbnail(hThumbnailId: isize) -> i32;
}

#[link(name = "winmm")]
extern "system" {
  pub fn PlaySoundW(pszSound: *const u16, hmod: HMODULE, fdwSound: u32) -> i32;
}

#[link(name = "imm32")]
extern "system" {
  pub fn ImmGetDefaultIMEWnd(hWnd: HWND) -> HWND;
}

#[link(name = "advapi32")]
extern "system" {
  pub fn RegOpenKeyExW(hKey: isize, lpSubKey: *const u16, ulOptions: u32, samDesired: u32, phkResult: *mut isize) -> i32;
  pub fn RegSetValueExW(hKey: isize, lpValueName: *const u16, reserved: u32, dwType: u32, lpData: *const u8, cbData: u32) -> i32;
  pub fn RegDeleteValueW(hKey: isize, lpValueName: *const u16) -> i32;
  pub fn RegQueryValueExW(hKey: isize, lpValueName: *const u16, lpReserved: *mut u32, lpType: *mut u32, lpData: *mut u8, lpcbData: *mut u32) -> i32;
  pub fn RegCreateKeyExW(hKey: isize, lpSubKey: *const u16, reserved: u32, lpClass: *const u16, dwOptions: u32, samDesired: u32, lpSecurityAttributes: *mut c_void, phkResult: *mut isize, lpdwDisposition: *mut u32) -> i32;
  pub fn RegCloseKey(hKey: isize) -> i32;
}
