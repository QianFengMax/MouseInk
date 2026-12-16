//! 本地设置服务（原版用本地 HTTP + Vue 界面）。当前实现端口固定 0 = 未启用，
//! 设置界面由 WinUI3 原生提供；保留该模块以兼容 %port% 变量与 Internal Settings。
use std::sync::atomic::{AtomicU16, Ordering};

static PORT: AtomicU16 = AtomicU16::new(0);

pub fn port() -> u16 { PORT.load(Ordering::SeqCst) }
pub fn set_port(p: u16) { PORT.store(p, Ordering::SeqCst); }
