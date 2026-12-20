//! Rustyvtuber: a cute, native PNGTuber application.
//!
//! Core logic (`audio`, `avatar`, `config`) has no dependency on the GUI.
//! `rendering` and `ui` are the only modules that touch egui.

pub mod app;
pub mod audio;
pub mod avatar;
pub mod config;
pub mod input;
pub mod platform;
pub mod rendering;
pub mod state;
pub mod ui;
