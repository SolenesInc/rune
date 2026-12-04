//! A test harness's `KeyPlatform::set_default` holds on every host unless `RUNE_PLATFORM` names a
//! platform, and a read before it panics instead of acting as another platform.
#![allow(unsafe_code)]
use rune::KeyPlatform;

#[test]
fn fork_a_default_holds_and_a_later_different_one_panics() {
    unsafe { std::env::remove_var("RUNE_PLATFORM") };
    let other = if cfg!(target_os = "macos") { KeyPlatform::Linux } else { KeyPlatform::Mac };
    KeyPlatform::set_default(other);
    KeyPlatform::set_default(other);
    assert_eq!(KeyPlatform::current(), other, "the default beats the host");
    let host = if other == KeyPlatform::Mac { KeyPlatform::Linux } else { KeyPlatform::Mac };
    let refused = std::panic::catch_unwind(|| KeyPlatform::set_default(host));
    assert!(refused.is_err(), "a default after the platform settled on another one panics");
}