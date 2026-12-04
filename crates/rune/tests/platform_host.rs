//! With no `RUNE_PLATFORM`, an app acts as the host it runs on.
#![allow(unsafe_code)]
use rune::KeyPlatform;

#[test]
fn fork_with_no_variable_the_platform_is_the_host() {
    unsafe { std::env::remove_var("RUNE_PLATFORM") };
    let host = if cfg!(target_os = "macos") { KeyPlatform::Mac } else { KeyPlatform::Linux };
    assert_eq!(KeyPlatform::current(), host);
}