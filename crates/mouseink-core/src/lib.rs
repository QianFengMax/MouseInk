#![allow(non_snake_case, non_camel_case_types, dead_code, unused_variables, unused_unsafe)]
//! MouseInk Core —— WinUI3 + Rust 重写的 MouseInc，忠实复刻原版行为。
pub mod actions;
pub mod addgesture;
pub mod clipmenu;
pub mod config;
mod darkmode;
pub mod engine;
pub mod ffi;
pub mod gdiplus;
pub mod matchrule;
pub mod miscextra;
pub mod notify;
pub mod ocr;
pub mod osd;
pub mod recognizer;
pub mod snapshot;
pub mod sound;
pub mod tray;
pub mod winapi;
