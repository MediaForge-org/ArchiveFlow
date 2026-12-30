//! A real Chromium with the release build of the extension and a temporary
//! profile.
//!
//! Instagram is replaced by a local page. Name resolution is off, so a request
//! that is not intercepted fails instead of reaching the real site.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

use headless_chrome::browser::tab::RequestPausedDecision;
use headless_chrome::protocol::cdp::Fetch::{
    events::RequestPausedEvent, FulfillRequest, HeaderEntry, RequestPattern,
};
use headless_chrome::{Browser, LaunchOptions, Tab};
use tempfile::TempDir;

/// Must match `EXTENSION_IDS` in apps/desktop.
pub const EXTENSION_ID: &str = "edkaninpkkfelihjdnonkcnclgofijid";
const PATIENCE: Duration = Duration::from_secs(15);

pub fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub struct Chromium {
    browser: Browser,
    status: Arc<Tab>,
    /// Temporary folder that replaces the user's data folder.
    home: TempDir,
}

impl Chromium {
    /// `prepare` may fill the browser profile before the start.
    pub fn start(prepare: impl FnOnce(&Path)) -> Self {
        let home = tempfile::tempdir().unwrap();
        let profile = home.path().join("profile");
        std::fs::create_dir(&profile).unwrap();
        prepare(&profile);

        let extension = workspace().join("apps/extension-instagram/dist/production");
        assert!(extension.is_dir(), "run `cargo xtask browser-tests`");
        let environment = HashMap::from([(
            "XDG_DATA_HOME".to_string(),
            home.path().display().to_string(),
        )]);
        let options = LaunchOptions {
            path: std::env::var_os("CHROMIUM").map(PathBuf::from),
            sandbox: false,
            user_data_dir: Some(profile),
            extensions: vec![extension.as_os_str()],
            args: vec![OsStr::new("--host-resolver-rules=MAP * ~NOTFOUND")],
            ignore_default_args: vec![OsStr::new("--disable-extensions")],
            process_envs: Some(environment),
            idle_browser_timeout: Duration::from_secs(120),
            ..Default::default()
        };
        let browser = Browser::new(options).expect("set CHROMIUM to the path of a Chromium");
        let status = browser.new_tab().unwrap();
        Self {
            browser,
            status,
            home,
        }
    }

    pub fn home(&self) -> &Path {
        self.home.path()
    }

    /// Opens a tab in which every Instagram address shows a local page.
    pub fn open_instagram(&self, path: &str) -> Arc<Tab> {
        let tab = self.browser.new_tab().unwrap();
        let pattern = RequestPattern {
            url_pattern: Some("https://www.instagram.com/*".to_string()),
            resource_Type: None,
            request_stage: None,
        };
        tab.enable_fetch(Some(&[pattern]), None).unwrap();
        tab.enable_request_interception(Arc::new(|_, _, event: RequestPausedEvent| {
            RequestPausedDecision::Fulfill(local_page(event.params.request_id))
        }))
        .unwrap();
        tab.navigate_to(&format!("https://www.instagram.com{path}"))
            .and_then(|tab| tab.wait_until_navigated())
            .unwrap();
        assert_eq!(tab.get_title().unwrap(), "Lokale Testseite");
        tab
    }

    /// Reloads the status page until the element `id` shows `text`.
    pub fn expect_status(&self, id: &str, text: &str) {
        let url = format!("chrome-extension://{EXTENSION_ID}/options.html");
        let started = Instant::now();
        loop {
            let shown = self.read(&url, id);
            if shown.as_deref().is_ok_and(|shown| shown.contains(text)) {
                return;
            }
            assert!(
                started.elapsed() < PATIENCE,
                "#{id} should show {text:?}, last result: {shown:?}, page: {:?}",
                self.status
                    .evaluate("document.body.innerText", false)
                    .map(|page| page.value)
            );
            sleep(Duration::from_millis(200));
        }
    }

    fn read(&self, url: &str, id: &str) -> Result<String, String> {
        let selector = format!("#details:not([hidden]) #{id}");
        self.status
            .navigate_to(url)
            .and_then(|tab| tab.wait_until_navigated())
            .and_then(|tab| {
                tab.wait_for_element_with_custom_timeout(&selector, Duration::from_secs(6))
            })
            .and_then(|element| element.get_inner_text())
            .map_err(|error| error.to_string())
    }
}

fn local_page(request_id: String) -> FulfillRequest {
    FulfillRequest {
        request_id,
        response_code: 200,
        response_headers: Some(vec![HeaderEntry {
            name: "Content-Type".to_string(),
            value: "text/html".to_string(),
        }]),
        binary_response_headers: None,
        // <title>Lokale Testseite</title>
        body: Some("PHRpdGxlPkxva2FsZSBUZXN0c2VpdGU8L3RpdGxlPg==".to_string()),
        response_phrase: None,
    }
}
