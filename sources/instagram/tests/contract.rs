use af_source_instagram::InstagramAdapter;
use af_source_testkit::contract::{verify, Subject};

/// Without capabilities the suite checks that every call reports
/// "unsupported". The first declared capability makes `expected` mandatory.
#[test]
fn fulfills_the_source_contract() {
    verify(&Subject {
        adapter: Box::new(|_| Box::new(InstagramAdapter::default())),
        expected: None,
    });
}
