//! Static build info for Waves Vocal Rider.

pub const BUILD_VERSION: &str  = "v2.6.2";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "bd1a7a7b98c0";
pub const BUILD_TIMESTAMP: u64 = 1705226874;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Vocal Rider", BUILD_VERSION, BUILD_CHANNEL)
}
