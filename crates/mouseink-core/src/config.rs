//! 配置模型：与 MouseInc.MouseInc.json 完全兼容（serde 旁路未知字段）。
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct MouseGestureConfig {
  #[serde(default = "yes")] pub open: bool,
  #[serde(default = "yes")] pub wheel_switch: bool,
  #[serde(default = "d10")] pub start_distance: i32,
  #[serde(default = "d1000")] pub timeout: u64,
  #[serde(default)] pub restore_event: bool,
  #[serde(default)] pub add_mode: bool,
  #[serde(default = "fail_color")] pub fail_color: String,
  #[serde(default = "draw_color")] pub draw_color: String,
  #[serde(default = "yes")] pub draw_result: bool,
  #[serde(default = "yes")] pub draw_trace: bool,
  #[serde(default = "d3")] pub trace_width: i32,
  #[serde(default = "yes")] pub trace_arrow: bool,
  #[serde(default = "d50")] pub sensitive: i32,
  #[serde(default = "d16")] pub font_size: i32,
  #[serde(default = "d8")] pub offset: i32,
}
fn yes() -> bool { true }
fn d10() -> i32 { 16 }  // 手势起始距离默认 16px（避免右键轻碰误触发）
fn d1000() -> u64 { 1000 }
fn d3() -> i32 { 3 }
fn d50() -> i32 { 50 }
fn d16() -> i32 { 26 }  // 原版 FontSize 默认 26
fn d8() -> i32 { 150 }  // 原版 Offset 默认 150
fn fail_color() -> String { "#CAD0D3".into() }
fn draw_color() -> String { "#E47542".into() }

impl Default for MouseGestureConfig {
  fn default() -> Self {
    Self { open: true, wheel_switch: true, start_distance: 16, timeout: 1000,
      restore_event: false, add_mode: false, fail_color: fail_color(), draw_color: draw_color(),
      draw_result: true, draw_trace: true, trace_width: 3, trace_arrow: true,
      sensitive: 50, font_size: 26, offset: 150 }
  }
}

/// 配置使用原版 PascalCase 字段；保留原始 Value 以支持未知字段与按程序覆盖。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
  #[serde(default = "Value::default")] pub raw: Value,
}

impl Default for Config {
  fn default() -> Self { Self { raw: default_config_json() } }
}

impl Config {
  pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { Self::from_json_str(s) }
  pub fn from_json_str(s: &str) -> Result<Self, serde_json::Error> {
    let mut v: Value = serde_json::from_str(s)?;
    if !v.is_object() { v = json!({}); }
    merge_defaults(&mut v);
    repair_structural(&mut v);
    Ok(Self { raw: v })
  }
  pub fn to_json_string(&self) -> String { serde_json::to_string_pretty(&self.raw).unwrap_or_else(|_| "{}".into()) }
  pub fn get(&self, key: &str) -> Option<&Value> { self.raw.get(key) }
  pub fn set_path(&mut self, path: &[&str], value: Value) {
    let mut node = &mut self.raw;
    for p in path.iter().take(path.len().saturating_sub(1)) {
      let obj = node.as_object_mut().unwrap_or_else(|| panic!("config path not object: {p}"));
      let e = obj.entry(p.to_string()).or_insert_with(|| json!({}));
      if !e.is_object() { *e = json!({}); }
      node = e;
    }
    if let Some(last) = path.last() {
      node.as_object_mut().unwrap().insert(last.to_string(), value);
    }
  }
  pub fn get_int(&self, key: &str, default: i32) -> i32 {
    self.raw.get(key).and_then(Value::as_i64).map(|v| v as i32).unwrap_or(default)
  }
  pub fn get_bool(&self, key: &str, default: bool) -> bool {
    self.raw.get(key).and_then(Value::as_bool).unwrap_or(default)
  }
  pub fn gesture(&self) -> MouseGestureConfig {
    match self.raw.get("MouseGesture") {
      Some(v) => serde_json::from_value(v.clone()).unwrap_or_default(),
      None => MouseGestureConfig::default(),
    }
  }
  /// 保存路径：优先 exe 同目录（绿色模式），否则 %APPDATA%\MouseInk
  pub fn file_path() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let beside = exe.parent().map(|p| p.join("MouseInc.json"));
    if let Some(p) = beside {
      if p.exists() { return p; }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
      let dir = PathBuf::from(appdata).join("MouseInk");
      let _ = std::fs::create_dir_all(&dir);
      return dir.join("MouseInc.json");
    }
    PathBuf::from("MouseInc.json")
  }
  pub fn load_or_default() -> Self {
    let path = Self::file_path();
    match std::fs::read_to_string(&path) {
      Ok(s) if !s.trim().is_empty() => Self::from_json_str(&s).unwrap_or_else(|_| {
        let d = Self::default(); let _ = d.save(); d
      }),
      _ => { let d = Self::default(); let _ = d.save(); d }
    }
  }
  pub fn save(&self) -> std::io::Result<()> {
    std::fs::write(Self::file_path(), self.to_json_string())
  }
  /// 按进程名查找自定义配置覆盖（MatchCustom）
  pub fn custom_for(&self, exe: &str) -> Option<&Value> {
    let lower = exe.to_ascii_lowercase();
    let arr = self.raw.get("MatchCustom")?.as_array()?;
    for group in arr {
      let matches = group.get("Match")?.as_array()?;
      if matches.iter().filter_map(Value::as_str).any(|m| {
        let m = m.to_ascii_lowercase();
        lower == m || lower.ends_with(&m)
      }) {
        return group.get("Config");
      }
    }
    None
  }
}

fn merge_defaults(v: &mut Value) {
  let obj = v.as_object_mut().unwrap();
  for (k, val) in default_config_json().as_object().unwrap() {
    obj.entry(k.clone()).or_insert_with(|| val.clone());
  }
}

/// 按默认配置的「形状」纠正结构性键的类型（仅修容器类型，不覆盖用户标量值）。
/// 旧版设置界面曾把 WheelEdge/HotCorner 对象误存成数组，导致边缘滚动/触发角失效，这里自动修复。
fn repair_structural(v: &mut Value) {
  let def = default_config_json();
  repair_shape(v, &def);
}

fn repair_shape(cur: &mut Value, def: &Value) {
  match def {
    Value::Object(dob) => {
      if !cur.is_object() {
        // 期望对象却是数组/标量：整体用默认对象替换
        *cur = Value::Object(dob.clone());
        return;
      }
      let co = cur.as_object_mut().unwrap();
      for (k, dv) in dob {
        match co.get_mut(k) {
          Some(cv) => repair_shape(cv, dv),
          None => { co.insert(k.clone(), dv.clone()); }
        }
      }
    }
    Value::Array(darr) => {
      if !cur.is_array() { *cur = Value::Array(darr.clone()); }
    }
    _ => {}
  }
}

/// 原版 MouseInc 完整默认配置（来自 REA 逆向样本 res/DEFAULT.json）
pub fn default_config_json() -> Value {
  static RAW: &str = include_str!("../res/DEFAULT.json");
  serde_json::from_str(RAW).unwrap_or_else(|_| json!({}))
}
