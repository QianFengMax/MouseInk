//! 手势规则匹配（原版 find(sign, exe)：先 MatchCustom 再 MatchGlobal）。
use crate::config::Config;
use crate::engine;
use serde_json::Value;

pub fn find(sign: &str, exe: &str) -> Option<Value> {
  if sign.is_empty() { return None; }
  let mut ignore_global = false;
  if let Some(list) = engine::with_config(|c: &Config| c.raw.get("MatchCustom").and_then(Value::as_array).cloned()).flatten() {
    for grp in list {
      // 组级开关：Valid=false 的整组规则跳过（含其 IgnoreGlobal 也不生效）
      if !grp.get("Valid").and_then(Value::as_bool).unwrap_or(true) { continue; }
      let matches = grp.get("Match").or_else(|| grp.get("match_exes"));
      let matched = matches.and_then(Value::as_array).map(|a| {
        a.iter().filter_map(Value::as_str).any(|m| m.eq_ignore_ascii_case(exe) || exe.ends_with(&format!(".{}", m.to_ascii_lowercase())) || m.eq_ignore_ascii_case(&format!("{exe}")))
      }).unwrap_or(false);
      if !matched { continue; }
      if grp.get("IgnoreGlobal").or_else(|| grp.get("ignore_global")).and_then(Value::as_bool).unwrap_or(false) {
        ignore_global = true;
      }
      let key = if grp.get("List").is_some() { "List" } else { "list" };
      if let Some(items) = grp.get(key).and_then(Value::as_array) {
        for item in items {
          if item.get("Valid").and_then(Value::as_bool).unwrap_or(true)
            && item.get("Sign").and_then(Value::as_str) == Some(sign) {
            return item.get("Actions").cloned();
          }
        }
      }
    }
  }
  if ignore_global { return None; }
  if let Some(list) = engine::with_config(|c: &Config| c.raw.get("MatchGlobal").and_then(Value::as_array).cloned()).flatten() {
    for item in list {
      if item.get("Valid").and_then(Value::as_bool).unwrap_or(true)
        && item.get("Sign").and_then(Value::as_str) == Some(sign) {
        return item.get("Actions").cloned();
      }
    }
  }
  None
}
