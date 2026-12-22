//! Static build info for U He More Feedback Machine 2065.

pub const BUILD_VERSION: &str  = "v4.0.1";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "8b141f79b5de";
pub const BUILD_TIMESTAMP: u64 = 1779319472;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "U He More Feedback Machine 2065", BUILD_VERSION, BUILD_CHANNEL)
}
