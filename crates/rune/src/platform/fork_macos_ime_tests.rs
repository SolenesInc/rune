//! The vendored winit's macOS input method state machine, with its tests: text the Character
//! Viewer or the emoji picker inserts outside `keyDown:`, with nothing marked, is committed.

#[allow(dead_code)]
#[path = "../../../../vendor/winit/src/platform_impl/macos_ime.rs"]
mod winit_macos_ime;
