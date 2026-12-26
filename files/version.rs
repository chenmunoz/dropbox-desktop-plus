//! Static build info for Dropbox Desktop Plus.

pub const BUILD_VERSION: &str  = "v3.1.7";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "123dbb0c83e3";
pub const BUILD_TIMESTAMP: u64 = 1789032113;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Dropbox Desktop Plus", BUILD_VERSION, BUILD_CHANNEL)
}
