use super::check_any_scheme;
use crate::{Cx, Env, Runtime, el};

#[test]
fn open_uri_takes_any_scheme_natively_and_still_refuses_malformed_links() {
    assert_eq!(check_any_scheme(" FILE:///tmp/a%20b.md ").as_deref(), Ok("file:///tmp/a%20b.md"));
    assert_eq!(check_any_scheme("ssh://host/repo").as_deref(), Ok("ssh://host/repo"));
    assert_eq!(check_any_scheme("magnet:?xt=urn:btih:abc").as_deref(), Ok("magnet:?xt=urn:btih:abc"));
    assert_eq!(check_any_scheme("https://example.com").as_deref(), Ok("https://example.com"));
    for bad in ["", "file:", "file:///a b", "https://", "example.com", "1x:y", "file:///%ZZ"] {
        assert!(check_any_scheme(bad).is_err(), "{bad:?}");
    }
    let mut rt = Runtime::new((), |_: &(), _: &mut Cx<()>| el(), (10.0, 10.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.update(|_, tx| tx.open_uri("file:///tmp/notes.md").unwrap());
    rt.frame(0.0);
    assert_eq!(rt.take_url_requests(), ["file:///tmp/notes.md"]);
}
