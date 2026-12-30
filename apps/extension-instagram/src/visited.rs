const ORIGIN: &str = "https://www.instagram.com";

/// The path of an Instagram page without query and fragment, which may hold
/// private data. `None` for every other address.
pub fn page_path(url: &str) -> Option<&str> {
    let path = url.strip_prefix(ORIGIN)?;
    let path = path.split(['?', '#']).next()?;
    path.starts_with('/').then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_path_of_instagram_pages() {
        for (url, path) in [
            ("https://www.instagram.com/", Some("/")),
            (
                "https://www.instagram.com/p/abc/?token=x#y",
                Some("/p/abc/"),
            ),
            ("https://www.instagram.com/#x", Some("/")),
            ("https://www.instagram.com.example.org/p/", None),
            ("https://www.instagram.com@example.org/", None),
            ("https://example.org/p/abc/", None),
        ] {
            assert_eq!(page_path(url), path, "{url}");
        }
    }
}
