//! A generic `monospace` or `ui-monospace` in a `Family::Named` CSS list stands for the
//! installed families `Family::SystemMono` takes, so a list whose named fonts are all missing
//! still shapes with a monospace font rather than the sans.

use parley::FontFamilyName;

use crate::named_list;

/// Whether `Family::Named`'s `list` names the generic `monospace` or `ui-monospace`.
pub(crate) fn names_generic_mono(list: &str) -> bool {
    named_list(list).iter().any(is_generic_mono)
}

/// `Family::Named`'s families, with a generic `monospace` or `ui-monospace` in a CSS list
/// standing for `system_mono`, the installed families `Family::SystemMono` takes.
pub(crate) fn named_families<'a>(list: &'a str, system_mono: &'a [String]) -> Vec<FontFamilyName<'a>> {
    named_list(list)
        .into_iter()
        .flat_map(|f| if is_generic_mono(&f) { system_mono.iter().map(|name| FontFamilyName::named(name)).collect() } else { vec![f] })
        .collect()
}

fn is_generic_mono(f: &FontFamilyName<'_>) -> bool {
    matches!(f, FontFamilyName::Generic(parley::GenericFamily::Monospace | parley::GenericFamily::UiMonospace))
}

#[cfg(test)]
#[path = "fork_generic_mono_tests.rs"]
mod fork_tests;
