//! $1 Unistroke 手势识别器（Wobbrock 算法），返回 sign 与置信度。
use crate::ffi::MiPoint;

const N: usize = 64;
const SQUARE: f64 = 250.0;
const HALF_DIAGONAL: f64 = 176.77669529663687; // 125.0 * sqrt(2)

pub struct Recognition { pub sign: String, pub confidence: f64 }
impl Recognition {
  pub fn name(&self) -> String { self.sign.clone() }
}

fn dist(a: (f64,f64), b: (f64,f64)) -> f64 { ((a.0-b.0).powi(2) + (a.1-b.1).powi(2)).sqrt() }
fn path_length(pts: &[(f64,f64)]) -> f64 {
  let mut d = 0.0;
  for w in pts.windows(2) { d += dist(w[0], w[1]); }
  d
}
fn resample(mut pts: Vec<(f64,f64)>, n: usize) -> Vec<(f64,f64)> {
  let interval = path_length(&pts) / (n as f64 - 1.0);
  if interval <= 0.0 { return vec![pts[0]; n]; }
  let mut out = Vec::with_capacity(n + 1);
  out.push(pts[0]);
  let mut d = 0.0;
  let mut i = 1usize;
  while i < pts.len() && out.len() < n {
    let step = dist(pts[i-1], pts[i]);
    if d + step >= interval {
      let t = (interval - d) / step;
      let q = (pts[i-1].0 + t * (pts[i].0 - pts[i-1].0),
               pts[i-1].1 + t * (pts[i].1 - pts[i-1].1));
      out.push(q);
      pts.insert(i, q);
      d = 0.0;
    } else {
      d += step;
    }
    i += 1;
  }
  while out.len() < n { out.push(*pts.last().unwrap()); }
  out.truncate(n);
  out
}
fn centroid(pts: &[(f64,f64)]) -> (f64,f64) {
  let n = pts.len() as f64;
  if n == 0.0 { return (0.0, 0.0); }
  (pts.iter().map(|p| p.0).sum::<f64>()/n, pts.iter().map(|p| p.1).sum::<f64>()/n)
}
fn rotate_by(pts: &[(f64,f64)], radians: f64) -> Vec<(f64,f64)> {
  let c = centroid(pts);
  let (s, co) = (radians.sin(), radians.cos());
  pts.iter().map(|&(x,y)| {
    let (x1,y1) = (x - c.0, y - c.1);
    (x1*co - y1*s + c.0, x1*s + y1*co + c.1)
  }).collect()
}
fn scale_to_square(pts: &[(f64,f64)]) -> Vec<(f64,f64)> {
  let xs: Vec<f64> = pts.iter().map(|p| p.0).collect();
  let ys: Vec<f64> = pts.iter().map(|p| p.1).collect();
  let minx = xs.iter().cloned().fold(f64::INFINITY, f64::min);
  let maxx = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
  let miny = ys.iter().cloned().fold(f64::INFINITY, f64::min);
  let maxy = ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
  let size = (maxx-minx).max(maxy-miny);
  if size == 0.0 { return pts.to_vec(); }
  let c = centroid(pts);
  pts.iter().map(|&(x,y)| ((x-c.0)*SQUARE/size, (y-c.1)*SQUARE/size)).collect()
}
fn translate_to_origin(pts: &[(f64,f64)]) -> Vec<(f64,f64)> {
  let c = centroid(pts);
  pts.iter().map(|&(x,y)| (x - c.0, y - c.1)).collect()
}
fn preprocess(pts: &[(f64,f64)]) -> Vec<(f64,f64)> {
  let r = resample(pts.to_vec(), N);
  let c = centroid(&r);
  let indicative = -(c.1 - r[0].1).atan2(c.0 - r[0].0);
  let rotated = rotate_by(&r, indicative);
  translate_to_origin(&scale_to_square(&rotated))
}
fn template(name: &str) -> Vec<(f64,f64)> {
  let line = |x2: f64, y2: f64| -> Vec<(f64,f64)> {
    (0..N).map(|i| { let t = i as f64 / (N-1) as f64; (t*x2, t*y2) }).collect()
  };
  // 两段折线：先到 p1 再到 p2
  let poly = |pts: &[(f64,f64)]| -> Vec<(f64,f64)> {
    let half = N / 2;
    let mut out = Vec::with_capacity(N);
    for i in 0..half { let t = i as f64 / (half-1).max(1) as f64; out.push((pts[0].0*t, pts[0].1*t)); }
    let p1 = pts[0];
    for i in 0..(N-half) { let t = i as f64 / ((N-half)-1).max(1) as f64;
      out.push((p1.0 + (pts[1].0-p1.0)*t, p1.1 + (pts[1].1-p1.1)*t)); }
    out
  };
  match name {
    "UP"    => line(0.0, -100.0),
    "DOWN"  => line(0.0, 100.0),
    "LEFT"  => line(-100.0, 0.0),
    "RIGHT" => line(100.0, 0.0),
    "UP_LEFT"   => line(-100.0, -100.0),
    "UP_RIGHT"  => line(100.0, -100.0),
    "DOWN_LEFT" => line(-100.0, 100.0),
    "DOWN_RIGHT"=> line(100.0, 100.0),
    // L 形：先竖直再水平（大写 L 的书写方向：下 → 右）
    "L_DOWN_RIGHT" => poly(&[(0.0, 100.0), (100.0, 0.0)]),
    "L_RIGHT_DOWN" => poly(&[(100.0, 0.0), (0.0, 100.0)]),
    "L_UP_RIGHT"   => poly(&[(0.0, -100.0), (100.0, 0.0)]),
    "L_RIGHT_UP"   => poly(&[(100.0, 0.0), (0.0, -100.0)]),
    _ => line(0.0, -100.0),
  }
}
fn min_distance(a: &[(f64,f64)], b: &[(f64,f64)]) -> f64 {
  a.iter().zip(b.iter()).map(|(p,q)| dist(*p,*q)).sum::<f64>() / a.len() as f64
}

/// 识别主入口。sensitive 0-100 越大越宽松（影响通过阈值）。
pub fn recognize(points: &[MiPoint], sensitive: i32) -> Recognition {
  if points.len() < 3 { return Recognition { sign: String::new(), confidence: 0.0 }; }
  let pts: Vec<(f64,f64)> = points.iter().map(|p| (p.x as f64, p.y as f64)).collect();

  // 1) 基本四方向：用整体位移向量判定（$1 的旋转对齐对纯直线会失效，故单列）
  let first = pts[0];
  let last = *pts.last().unwrap();
  let dx = last.0 - first.0;
  let dy = last.1 - first.1;
  let straightness = {
    // 轨迹总长度 vs 首尾直线距离，接近 1 说明是直线手势
    let total = path_length(&pts);
    let chord = (dx*dx + dy*dy).sqrt();
    if total <= 0.0 { 0.0 } else { chord / total }
  };

  if straightness > 0.80 {
    // 直线手势：按主方向归类
    let (sign, aligned) = if dx.abs() >= dy.abs() {
      if dx > 0.0 { ("RIGHT", dx.abs()) } else { ("LEFT", dx.abs()) }
    } else {
      if dy > 0.0 { ("DOWN", dy.abs()) } else { ("UP", dy.abs()) }
    };
    let chord = (dx*dx + dy*dy).sqrt();
    let confidence = if chord <= 0.0 { 0.0 } else { (aligned / chord).max(0.0).min(1.0) };
    let threshold = 0.55 - (sensitive.clamp(0,100) as f64 / 100.0) * 0.25;
    if confidence < threshold { return Recognition { sign: String::new(), confidence }; }
    return Recognition { sign: sign.to_string(), confidence };
  }

  // 2) 非直线手势：$1 算法匹配已注册模板（模板来自配置中的 Gestures，这里用内置常见形状）
  let cand = preprocess(&pts);
  let mut best = (String::new(), f64::INFINITY);
  for name in ["UP","DOWN","LEFT","RIGHT","UP_LEFT","UP_RIGHT","DOWN_LEFT","DOWN_RIGHT","L_DOWN_RIGHT","L_RIGHT_DOWN","L_UP_RIGHT","L_RIGHT_UP"] {
    let tmpl = preprocess(&template(name));
    let d = min_distance(&cand, &tmpl);
    if d < best.1 { best = (name.to_string(), d); }
  }
  let confidence = (1.0 - best.1 / HALF_DIAGONAL).max(0.0).min(1.0);
  let threshold = 0.55 - (sensitive.clamp(0,100) as f64 / 100.0) * 0.25;
  if confidence < threshold { Recognition { sign: String::new(), confidence } }
  else { Recognition { sign: best.0, confidence } }
}
