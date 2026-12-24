use tunebirch_testkit::spellings_outside;

/// A URL scheme tested by prefix, in the substring both spellings share.
const RAW_SCHEME_TEST: &str = "starts_with(\"http";

/// Nobody. The pin lives outside the tree it walks, so it is not among the candidates either.
const SCHEME_EXEMPT: [(&str, usize); 0] = [];

/// Four sites tested a scheme by prefix — a station's website field, its logo URL, a `.pls`/`.m3u`
/// line and an import line — and two admitted a bare `http://`, which names no host; on the import
/// path that became a row. [`super::http_url`] is the one parse now, and only a corpus walk can
/// see a fifth copy: a prefix test reads as ordinary code and is wrong only on input nobody types
/// by hand.
#[test]
fn nothing_tests_a_url_scheme_by_prefix() {
    let raw = spellings_outside(RAW_SCHEME_TEST, &SCHEME_EXEMPT);

    assert!(
        raw.is_empty(),
        "{raw:?} test a URL's scheme by prefix — use `services::net::http_url`, whose parse also \
         rejects a scheme naming no host"
    );
}
