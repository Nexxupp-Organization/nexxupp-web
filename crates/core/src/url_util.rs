//! Shared URL helpers for routing and OAuth return_to.

/// Rebuild path + query for navigation / `return_to` (Leptos `search` may omit `?`).
pub fn path_with_search(path: &str, search: &str) -> String {
    if search.is_empty() {
        path.to_string()
    } else if search.starts_with('?') {
        format!("{path}{search}")
    } else {
        format!("{path}?{search}")
    }
}

/// Remove one query parameter (e.g. `prompt=login` must not survive the auth round-trip).
pub fn strip_query_param(url: &str, key: &str) -> String {
    let Some((base, query)) = url.split_once('?') else {
        return url.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| pair.split('=').next() != Some(key))
        .collect();
    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_with_search_formats() {
        assert_eq!(path_with_search("/auth", ""), "/auth");
        assert_eq!(path_with_search("/auth", "?a=1"), "/auth?a=1");
        assert_eq!(path_with_search("/auth", "a=1"), "/auth?a=1");
    }

    #[test]
    fn strip_query_param_removes_key() {
        assert_eq!(
            strip_query_param("/oauth/authorize?prompt=login&state=x", "prompt"),
            "/oauth/authorize?state=x"
        );
        assert_eq!(
            strip_query_param("/oauth/authorize?prompt=login", "prompt"),
            "/oauth/authorize"
        );
        assert_eq!(
            strip_query_param("/oauth/authorize", "prompt"),
            "/oauth/authorize"
        );
    }
}
