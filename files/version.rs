//! Static build info for Google Meet Chrome Pwa.

pub const BUILD_VERSION: &str  = "v3.0.12";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "eeaaa2c3789f";
pub const BUILD_TIMESTAMP: u64 = 1749319326;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Google Meet Chrome Pwa", BUILD_VERSION, BUILD_CHANNEL)
}
