//! The Option dead key AppKit is handling, so handlers hear it before the input method composes it.

use rune_objc::app_kit::{NSApplication, NSEventModifierFlags, NSEventType};
use rune_objc::foundation::NSThread;

/// The key AppKit is handling when it is an Option dead key, such as ⌥E on a US layout: its
/// physical key, the modifiers it carries (the window hears them only after the input method) and
/// the character it types alone. While the input method is on, the window reports such a press
/// only as the composition it opens.
#[allow(unsafe_code)]
#[doc(hidden)] pub fn dead_key_press() -> Option<(crate::PhysicalKeyCode, crate::Mods, Option<char>)> {
    if !NSThread::is_main_thread() { return None; }
    // SAFETY: `NSThread::is_main_thread()` confirmed the main thread above.
    let app = unsafe { NSApplication::shared_application() };
    let event = app.current_event().filter(|e| e.event_type() == NSEventType::KeyDown)?;
    let flags = event.modifier_flags();
    let option_only = flags.contains(NSEventModifierFlags::Option)
        && !flags.contains(NSEventModifierFlags::Command)
        && !flags.contains(NSEventModifierFlags::Control);
    let types_nothing = event.characters().is_some_and(|c| c.is_empty());
    if !option_only || !types_nothing { return None; }
    let winit::keyboard::PhysicalKey::Code(key) = winit::platform::scancode::from_macos_scancode(event.key_code().into()) else { return None };
    let base = event.characters_ignoring_modifiers().and_then(|s| s.to_string_utf8().chars().next());
    let mods = crate::Mods { alt: true, shift: flags.contains(NSEventModifierFlags::Shift), ..crate::Mods::default() };
    Some((key, mods, base))
}
