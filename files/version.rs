//! Static build info for Audio Ease 360 Pan Suite.

pub const BUILD_VERSION: &str  = "v2.0.13";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "b18c672fcd3e";
pub const BUILD_TIMESTAMP: u64 = 1712475654;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Audio Ease 360 Pan Suite", BUILD_VERSION, BUILD_CHANNEL)
}
