//! 内嵌 WAVE 音效播放（PlaySound SND_MEMORY|SND_ASYNC）。
use crate::winapi as w;

#[link(name = "winmm")]
extern "system" { fn PlaySoundW(p: *const u16, h: w::HMODULE, f: u32) -> i32; }

const SND_MEMORY: u32 = 0x0004;
const SND_ASYNC: u32 = 0x0001;
const SND_NODEFAULT: u32 = 0x0002;

/// index: 0..4 → KEY0..KEY4
pub fn play_key(index: i32) {
  let idx = if index < 0 { 0 } else if index > 4 { index % 5 } else { index };
  play_resource(&format!("KEY{idx}"));
}

/// index: 0..1 → VOLUME0..VOLUME1
pub fn play_volume(index: i32) {
  let idx = if index < 0 { 0 } else if index > 1 { index % 2 } else { index };
  play_resource(&format!("VOLUME{idx}"));
}

fn play_resource(name: &str) {
  // 若 exe 同目录有 wav 文件则播放文件；否则静默（原生嵌入资源需 .rc 编译，这里用外部文件兜底）
  let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|x| x.to_path_buf()));
  if let Some(d) = dir {
    let p = d.join(format!("{name}.wav"));
    if p.exists() {
      let wide = w::wide(&p.to_string_lossy());
      unsafe { PlaySoundW(wide.as_ptr(), 0, SND_ASYNC | SND_NODEFAULT); }
    }
  }
}
