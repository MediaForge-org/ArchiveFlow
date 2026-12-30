//! Keeps the fixtures consistent until the parsers use them.

use std::fs;
use std::path::Path;

use serde_json::Value;

fn fixture(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/instagram")
        .join(format!("{name}.json"));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn every_kind_of_content_has_a_fixture() {
    let account = &fixture("profile")["data"]["user"]["id"];
    let highlight = "highlight:18000000000000001";
    for (item, media_type, product_type) in [
        (&fixture("post-image")["items"][0], 1, "feed"),
        (&fixture("reel")["items"][0], 2, "clips"),
        (&fixture("carousel")["items"][0], 8, "carousel_container"),
        (
            &fixture("story")["reels"]["1000000001"]["items"][0],
            1,
            "story",
        ),
        (
            &fixture("highlight")["reels"][highlight]["items"][0],
            1,
            "story",
        ),
        (&fixture("saved")["items"][0]["media"], 1, "feed"),
    ] {
        assert_eq!(item["media_type"], media_type, "{product_type}");
        assert_eq!(item["product_type"], product_type);
        assert_eq!(&item["user"]["pk"], account);
        assert!(item["taken_at"].is_u64());
    }
    let carousel = &fixture("carousel")["items"][0];
    let media = carousel["carousel_media"].as_array().unwrap();
    assert_eq!(carousel["carousel_media_count"], media.len());
    assert_eq!(fixture("following")["users"].as_array().unwrap().len(), 2);
}

#[test]
fn every_failure_has_a_fixture() {
    for name in ["login-required", "rate-limited", "not-found"] {
        assert_eq!(fixture(&format!("error-{name}"))["status"], "fail");
    }
    assert!(fixture("error-malformed")["items"][0]["taken_at"].is_string());
}
