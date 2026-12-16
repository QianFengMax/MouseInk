//! 手势添加（AddMode）——最小实现：直接把当前手势写入配置并提示。
use crate::engine;
use crate::winapi as w;
use serde_json::Value;
use std::sync::Mutex;

static LAST_POINTS: Mutex<Vec<w::POINT>> = Mutex::new(Vec::new());

pub fn show(points: &[w::POINT]) {
  *LAST_POINTS.lock().unwrap() = points.to_vec();
  show_last();
}

pub fn show_last() {
  let pts = LAST_POINTS.lock().unwrap().clone();
  if pts.len() < 2 {
    crate::osd::show_banner("MouseInc", "手势太短，未能记录", 2200);
    return;
  }
  // 归一化到 0..100（与原版 encode_to_template_data 一致：重采样 16 点）
  let data = encode_template(&pts);
  let sign = format!("Custom{}", data.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(""));
  let mut cfg = engine::cfg().clone();
  if let Some(arr) = cfg.raw.get_mut("Gestures").and_then(Value::as_array_mut) {
    arr.push(serde_json::json!({ "Sign": sign, "Data": data }));
  }
  let _ = cfg.save();
  engine::set_config(cfg);
  crate::osd::show_banner("MouseInc", "手势已添加", 2200);
}

fn encode_template(pts: &[w::POINT]) -> Vec<i32> {
  let n = 16usize;
  let mut minx = i32::MAX; let mut maxx = i32::MIN; let mut miny = i32::MAX; let mut maxy = i32::MIN;
  for p in pts { minx = minx.min(p.x); maxx = maxx.max(p.x); miny = miny.min(p.y); maxy = maxy.max(p.y); }
  let wdt = (maxx - minx).max(1); let hgt = (maxy - miny).max(1);
  let span = wdt.max(hgt).max(1) as f64;
  // 均匀采样
  let mut out = Vec::new();
  for i in 0..n {
    let idx = (i * (pts.len() - 1)) / (n - 1);
    let p = pts[idx];
    let nx = (p.x - minx) as f64 / span * 100.0;
    let ny = (p.y - miny) as f64 / span * 100.0;
    out.push(nx.round().clamp(0.0, 100.0) as i32);
    out.push(ny.round().clamp(0.0, 100.0) as i32);
  }
  out
}
