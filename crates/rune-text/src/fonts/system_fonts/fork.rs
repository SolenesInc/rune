/// Forgets the files the system matched for each script, so the next fallback for a script asks
/// again: a test that waits on the off-thread lookup gets one whatever the process laid out before.
#[doc(hidden)]
pub fn forget_script_matches_for_test() {
    #[cfg(all(unix, not(target_vendor = "apple"), not(target_os = "android")))]
    super::fontconfig::forget_script_paths();
}
