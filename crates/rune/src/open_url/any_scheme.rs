//! `Tx::open_uri`: a link of any scheme, opened natively by whatever handles it.

use super::{Link, OpenUrlError, check};

/// `check` for `Tx::open_uri`: natively any scheme, since the system decides what opens it;
/// on web only the schemes `check` allows, as a page can't hand others to the system safely.
pub(crate) fn check_any_scheme(url: &str) -> Result<String, OpenUrlError> {
    match check(url) {
        Err(OpenUrlError::UnsupportedScheme(_)) if !cfg!(target_arch = "wasm32") => {
            let url = url.trim();
            let (scheme, rest) = url.split_once(':').ok_or(OpenUrlError::Invalid)?;
            if rest.is_empty() { return Err(OpenUrlError::Invalid); }
            Ok(format!("{}:{rest}", scheme.to_ascii_lowercase()))
        }
        checked => checked,
    }
}

impl crate::Tx {
    /// `open_url` for a link of any scheme, such as a `file:` URL or `ssh:`, which the system
    /// opens with whatever handles it. Malformed links are still refused. On web it allows only
    /// what `open_url` does. Headless runs record it with the others.
    pub fn open_uri(&mut self, uri: &str) -> Result<(), OpenUrlError> {
        let url = check_any_scheme(uri)?;
        self.cold_mut().open_urls.push(Link { url, same_tab: false, opened: None });
        Ok(())
    }
}

#[cfg(test)]
#[path = "fork_any_scheme_tests.rs"]
mod fork_tests;
