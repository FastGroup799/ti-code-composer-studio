//! Static build info for Ti Code Composer Studio.

pub const BUILD_VERSION: &str  = "v3.0.6";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "e6aad87f7adf";
pub const BUILD_TIMESTAMP: u64 = 1735983298;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ti Code Composer Studio", BUILD_VERSION, BUILD_CHANNEL)
}
