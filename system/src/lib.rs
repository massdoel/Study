pub mod content;
pub mod pages;

/// Base path situs. Dev server memakai "/", GitHub Pages memakai "/<nama-repo>/".
/// Atur lewat environment variable BASE_PATH (harus diawali dan diakhiri "/").
pub fn base_path() -> String {
    std::env::var("BASE_PATH").unwrap_or_else(|_| "/".to_string())
}
