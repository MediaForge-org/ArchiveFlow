use af_browser_tests::Chromium;

#[test]
#[ignore = "needs Chromium"]
fn tracks_page_changes_of_the_single_page_app() {
    let chromium = Chromium::start(|_| {});
    chromium.expect_status("last-page", "Noch keine geöffnet");

    let tab = chromium.open_instagram("/someone/?token=secret");
    chromium.expect_status("last-page", "/someone/");

    tab.evaluate("history.pushState(null, '', '/p/abc/?token=secret')", false)
        .unwrap();
    chromium.expect_status("last-page", "/p/abc/");

    tab.evaluate("history.back()", false).unwrap();
    chromium.expect_status("last-page", "/someone/");
    chromium.expect_status("desktop", "Nicht eingerichtet");
}
