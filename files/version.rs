//! Static build info for Arturia Delay Brigade.

pub const BUILD_VERSION: &str  = "v2.5.14";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "d5b9fe4626c5";
pub const BUILD_TIMESTAMP: u64 = 1762542403;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Arturia Delay Brigade", BUILD_VERSION, BUILD_CHANNEL)
}
