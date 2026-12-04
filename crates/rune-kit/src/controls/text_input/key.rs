//! The key each field gives the editor inside it.

use super::{TextArea, TextField, TextInput};

impl TextInput {
    /// The key of the editor inside, `"input"` unless set: what `Tx::focused` reports while it has
    /// focus and what `Tx::focus` takes, so an app with several fields tells them apart.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }
}

impl TextArea {
    /// The key of the editor inside, `"input"` unless set: what `Tx::focused` reports while it has
    /// focus and what `Tx::focus` takes, so an app with several fields tells them apart.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }
}

impl TextField {
    /// The key of the editor inside, `"input"` unless set: what `Tx::focused` reports while it has
    /// focus and what `Tx::focus` takes, so an app with several fields tells them apart.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }
}

#[cfg(test)]
#[path = "fork_key_tests.rs"]
mod fork_tests;
