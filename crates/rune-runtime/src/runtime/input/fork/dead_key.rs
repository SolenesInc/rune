//! An Option dead key heard by handlers before the input method composes it (`Key::Dead`).
use super::*;
use crate::edit::Ime;
use crate::{Key, KeyEvent, Mods, PhysicalInput, PhysicalKeyCode};

impl RuntimeCore {
    /// Queues a dead key's press with `preedit`, the composition it opens, behind it: a handler
    /// that takes the press leaves no accent anywhere, and otherwise the accent composes.
    #[doc(hidden)] pub fn dead_key(&mut self, app: &mut dyn AppDriver, key: PhysicalKeyCode, mods: Mods, base: Option<char>, preedit: Ime) {
        let accent = match &preedit {
            Ime::Preedit(text, ..) if !self.composing(app) => text.chars().next(),
            _ => None,
        };
        let Some(accent) = accent else { return self.ime(preedit) };
        let press = PhysicalInput::Key { key, mods, pressed: true, repeat: false, text: None, consumed_mods: Mods::default() };
        self.physical_then(app, press, Some(KeyEvent { key: Key::Dead(accent), mods }), base, Some(Unhandled::Compose(preedit)));
    }
}

impl<S: 'static> Runtime<S> {
    /// Sends a press of an Option dead key, such as ⌥E on a US Mac, as the window does while the
    /// input method is on: handlers hear [`Key::Dead`](crate::Key::Dead) first, and `preedit`,
    /// the composition the press opens, reaches the focused field only when none takes it.
    /// `base` is the character the key types alone.
    pub fn dead_key(&mut self, key: PhysicalKeyCode, mods: Mods, base: Option<char>, preedit: Ime) {
        crate::runtime::hooks::register_edit();
        self.with_scoped_driver(|core, driver| core.dead_key(driver, key, mods, base, preedit));
    }
}
