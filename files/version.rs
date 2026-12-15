//! Static build info for Toontrack Rock Foundry Sdx.

pub const BUILD_VERSION: &str  = "v2.4.12";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "d140fc211e35";
pub const BUILD_TIMESTAMP: u64 = 1758169263;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Toontrack Rock Foundry Sdx", BUILD_VERSION, BUILD_CHANNEL)
}
