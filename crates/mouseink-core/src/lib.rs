#![allow(non_snake_case)]
//! MouseInk Core 动态库入口。
pub mod actions;
pub mod config;
pub mod engine;
pub mod ffi;
pub mod recognizer;
#[cfg(windows)]
pub mod winapi;
