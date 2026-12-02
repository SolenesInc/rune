//! The platform a run acts as when no window decides it: `RUNE_PLATFORM`, else a test
//! harness's default, else the host. A suite then gives the same result on every machine.

use crate::KeyPlatform;

#[cfg(not(target_arch = "wasm32"))]
static PLATFORM: std::sync::OnceLock<KeyPlatform> = std::sync::OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn settled(host: fn() -> KeyPlatform) -> KeyPlatform {
    *PLATFORM.get_or_init(|| named_by_env().unwrap_or_else(host))
}

#[cfg(not(target_arch = "wasm32"))]
fn named_by_env() -> Option<KeyPlatform> {
    match std::env::var("RUNE_PLATFORM").as_deref() {
        Ok("mac") => Some(KeyPlatform::Mac),
        Ok("linux") => Some(KeyPlatform::Linux),
        Ok(other) => panic!("RUNE_PLATFORM is {other:?}; expected mac or linux"),
        Err(_) => None,
    }
}

impl KeyPlatform {
    /// Makes `platform` this process's platform unless `RUNE_PLATFORM` names one, so a test
    /// harness acts as one platform on every machine while `cargo run` keeps the host's. Call it
    /// before anything asks [`KeyPlatform::current`]; it panics when an earlier read settled on
    /// another platform.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_default(platform: Self) {
        let named = named_by_env();
        let current = *PLATFORM.get_or_init(|| named.unwrap_or(platform));
        assert!(
            named.is_some() || current == platform,
            "KeyPlatform::current() was read as {current:?} before KeyPlatform::set_default({platform:?})"
        );
    }
}
