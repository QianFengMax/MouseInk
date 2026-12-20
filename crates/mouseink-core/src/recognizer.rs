//! 手势识别：忠实还原原版 MouseInc 算法（方向链 + 归一化 + DTW 双重匹配）。
//! 参考 REA 逆向源码 gesture_recognizer.hpp。
use crate::ffi::MiPoint;
use serde_json::Value;

pub struct Recognition { pub sign: String, pub confidence: f64 }
impl Recognition {
  pub fn name(&self) -> String { self.sign.clone() }
}

#[derive(Clone, Copy, Debug)]
struct P { x: f64, y: f64 }

fn dist(a: P, b: P) -> f64 { ((a.x-b.x).powi(2) + (a.y-b.y).powi(2)).sqrt() }

fn path_length(pts: &[P]) -> f64 {
  let mut d = 0.0;
  for w in pts.windows(2) { d += dist(w[0], w[1]); }
  d
}

/// 重采样到 n 个点（与原版 resample 一致）
fn resample(pts: &[P], n: usize) -> Vec<P> {
  if pts.is_empty() { return Vec::new(); }
  if pts.len() == 1 { return vec![pts[0]; n]; }
  let total = path_length(pts);
  if total < 1e-5 { return vec![pts[0]; n]; }
  let interval = total / (n as f64 - 1.0);
  let mut d_acc = 0.0;
  let mut src: Vec<P> = pts.to_vec();
  let mut out: Vec<P> = Vec::with_capacity(n);
  out.push(src[0]);
  let mut i = 1;
  while i < src.len() {
    let d = dist(src[i], src[i-1]);
    if d_acc + d >= interval && d > 1e-6 {
      let t = (interval - d_acc) / d;
      let q = P { x: src[i-1].x + t*(src[i].x-src[i-1].x), y: src[i-1].y + t*(src[i].y-src[i-1].y) };
      out.push(q);
      src.insert(i, q);
      d_acc = 0.0;
      if out.len() == n - 1 { break; }
    } else {
      d_acc += d;
    }
    i += 1;
  }
  while out.len() < n { out.push(*pts.last().unwrap()); }
  out
}

/// 归一化到 0..100 网格（原版 normalize_100：细长手势按长边、扁的按各自轴）
fn normalize_100(pts: &[P]) -> Vec<P> {
  if pts.is_empty() { return Vec::new(); }
  let mut min_x = pts[0].x; let mut max_x = pts[0].x;
  let mut min_y = pts[0].y; let mut max_y = pts[0].y;
  for p in pts {
    if p.x < min_x { min_x = p.x; } if p.x > max_x { max_x = p.x; }
    if p.y < min_y { min_y = p.y; } if p.y > max_y { max_y = p.y; }
  }
  let w = max_x - min_x;
  let h = max_y - min_y;
  let span = w.max(h).max(1.0);
  pts.iter().map(|p| {
    let nx = if w / span < 0.28 { (p.x - min_x) / span * 100.0 } else { (p.x - min_x) / w.max(1.0) * 100.0 };
    let ny = if h / span < 0.28 { (p.y - min_y) / span * 100.0 } else { (p.y - min_y) / h.max(1.0) * 100.0 };
    P { x: nx, y: ny }
  }).collect()
}

/// DTW 距离（带窗口，比原版略放宽）
fn dtw_distance(a: &[P], b: &[P]) -> f64 {
  let n = a.len(); let m = b.len();
  if n == 0 || m == 0 { return 1e18; }
  let mut dp = vec![1e18f64; (n+1)*(m+1)];
  dp[0] = 0.0;
  let window = (n as i64 - m as i64).unsigned_abs() as usize + 6;
  for i in 1..=n {
    let j_start = if i > window { i - window } else { 1 };
    let j_end = (i + window).min(m);
    for j in j_start..=j_end {
      let cost = dist(a[i-1], b[j-1]);
      let prev = dp[(i-1)*(m+1)+j].min(dp[i*(m+1)+(j-1)]).min(dp[(i-1)*(m+1)+(j-1)]);
      dp[i*(m+1)+j] = cost + prev;
    }
  }
  dp[n*(m+1)+m] / (n.max(m) as f64)
}

fn angle_seg(angle: f64) -> &'static str {
  if angle >= -45.0 && angle < 45.0 { "RIGHT" }
  else if angle >= 45.0 && angle < 135.0 { "DOWN" }
  else if angle >= -135.0 && angle < -45.0 { "UP" }
  else { "LEFT" }
}

/// 方向链识别：把轨迹切成方向段并拼接成 Sign（原版 classify_direction_chain）
pub fn classify_direction_chain(points: &[MiPoint]) -> String {
  if points.len() < 2 { return String::new(); }
  let raw: Vec<P> = points.iter().map(|p| P { x: p.x as f64, y: p.y as f64 }).collect();
  let mut dirs: Vec<&str> = Vec::new();
  let mut anchor = raw[0];
  for i in 1..raw.len() {
    let dx = raw[i].x - anchor.x;
    let dy = raw[i].y - anchor.y;
    if (dx*dx + dy*dy).sqrt() < 24.0 { continue; }
    let angle = dy.atan2(dx) * 180.0 / std::f64::consts::PI;
    let mut seg = "";
    if dirs.is_empty() && i + 3 >= raw.len() {
      // 单段斜线特判
      if angle >= -67.5 && angle < -22.5 { seg = "/ UP"; }
      else if angle >= 22.5 && angle < 67.5 { seg = "\\ DOWN"; }
      else if angle >= 112.5 && angle < 157.5 { seg = "/ DOWN"; }
      else if angle >= -157.5 && angle < -112.5 { seg = "\\ UP"; }
    }
    let seg_final = if seg.is_empty() { angle_seg(angle) } else { seg };
    if dirs.last().map_or(true, |l| *l != seg_final) { dirs.push(seg_final); }
    anchor = raw[i];
  }
  if dirs.is_empty() { return String::new(); }
  if dirs.len() == 1 {
    let last = raw[raw.len()-1];
    let ddx = last.x - raw[0].x;
    let ddy = last.y - raw[0].y;
    if (ddx*ddx+ddy*ddy).sqrt() < 6.0 { return String::new(); }
    let angle = ddy.atan2(ddx) * 180.0 / std::f64::consts::PI;
    if angle >= -65.0 && angle < -25.0 { return "/ UP".into(); }
    if angle >= 25.0 && angle < 65.0 { return "\\ DOWN".into(); }
    if angle >= 115.0 && angle < 155.0 { return "/ DOWN".into(); }
    if angle >= -155.0 && angle < -115.0 { return "\\ UP".into(); }
    return dirs[0].to_string();
  }
  if dirs.len() <= 3 {
    let mut joined = dirs[0].to_string();
    for d in dirs.iter().skip(1) {
      if d.contains(' ') { continue; }
      joined.push('-'); joined.push_str(d);
    }
    return joined;
  }
  if dirs.len() == 4 {
    let d = &dirs;
    if d[0]=="DOWN" && d[1]=="RIGHT" && d[2]=="UP" && d[3]=="LEFT" { return "SQUARE".into(); }
    if d[0]=="DOWN" && d[1]=="LEFT" && d[2]=="UP" && d[3]=="RIGHT" { return "SQUARE 2".into(); }
  }
  String::new()
}

/// 主识别入口。gestures 为配置中的模板数组 [{Sign, Data}]。
pub fn recognize_with_templates(points: &[MiPoint], sensitive: i32, start_distance: i32, gestures: &Value) -> Recognition {
  if points.len() < 2 { return Recognition { sign: String::new(), confidence: 0.0 }; }
  let user_pts: Vec<P> = points.iter().map(|p| P { x: p.x as f64, y: p.y as f64 }).collect();
  if path_length(&user_pts) < start_distance.max(5) as f64 {
    return Recognition { sign: String::new(), confidence: 0.0 };
  }

  let dir_sign = classify_direction_chain(points);
  const N: usize = 32;
  let user_norm = normalize_100(&resample(&user_pts, N));

  let mut best_sign = String::new();
  let mut best_score = f64::INFINITY;
  if let Some(arr) = gestures.as_array() {
    for tmpl in arr {
      let sign = tmpl.get("Sign").and_then(Value::as_str).unwrap_or("");
      let data = tmpl.get("Data").and_then(Value::as_array);
      if sign.is_empty() { continue; }
      let Some(data) = data else { continue; };
      let mut tpts: Vec<P> = Vec::new();
      let nums: Vec<f64> = data.iter().filter_map(|v| v.as_f64()).collect();
      let mut i = 0;
      while i + 1 < nums.len() { tpts.push(P { x: nums[i], y: nums[i+1] }); i += 2; }
      if tpts.len() < 2 { continue; }
      let tmpl_norm = normalize_100(&resample(&tpts, N));
      if tmpl_norm.len() != user_norm.len() { continue; }
      let mut sum_e = 0.0;
      for k in 0..N { sum_e += dist(user_norm[k], tmpl_norm[k]); }
      let avg_e = sum_e / N as f64;
      let dtw = dtw_distance(&user_norm, &tmpl_norm);
      let combined = avg_e * 0.55 + dtw * 0.45;
      if combined < best_score { best_score = combined; best_sign = sign.to_string(); }
    }
  }

  let threshold = 22.0 + (100.0 - sensitive.clamp(0,100) as f64) * 0.28;
  // 方向链命中模板则以方向链为准
  if !dir_sign.is_empty() {
    if let Some(arr) = gestures.as_array() {
      for tmpl in arr {
        if tmpl.get("Sign").and_then(Value::as_str) == Some(dir_sign.as_str()) && best_score > 16.0 {
          return Recognition { sign: dir_sign, confidence: 1.0 };
        }
      }
    }
  }
  if best_score <= threshold {
    let conf = (1.0 - best_score / threshold).max(0.0).min(1.0);
    Recognition { sign: best_sign, confidence: conf }
  } else if !dir_sign.is_empty() {
    Recognition { sign: dir_sign, confidence: 0.5 }
  } else {
    Recognition { sign: String::new(), confidence: 0.0 }
  }
}
