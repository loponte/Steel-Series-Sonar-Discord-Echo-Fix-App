//! Finding the latest release without the GitHub API (which is rate limited to 60 requests per
//! hour per IP): every release publishes `SHA256SUMS.txt`, whose lines name the installer, so
//! one download of `releases/latest/download/SHA256SUMS.txt` gives the version and the hash.
//! URLs are always built from [`RELEASES`], never taken from downloaded data.

use super::version::Version;

const RELEASES: &str = "https://github.com/loponte/Steel-Series-Sonar-Discord-Echo-Fix-App/releases";
const PREFIX: &str = "SonarDiscordFix-Setup-";
const SUFFIX: &str = ".exe";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub installer_name: String,
    /// Lower-case hex SHA-256 of the installer, from the release's `SHA256SUMS.txt`.
    pub sha256: String,
}

/// Where the latest release's checksum file lives (GitHub redirects to the newest release).
pub fn sums_url() -> String {
    format!("{RELEASES}/latest/download/SHA256SUMS.txt")
}

/// The installer of exactly this release (stable even if a newer release appears meanwhile).
pub fn installer_url(rel: &Release) -> String {
    format!("{RELEASES}/download/v{}/{}", rel.version, rel.installer_name)
}

/// The installer listed in a `SHA256SUMS.txt` (`<hash>  <name>` per line), if any.
pub fn parse_sums(text: &str) -> Option<Release> {
    text.lines().find_map(|line| {
        let (hash, name) = line.split_once(char::is_whitespace)?;
        let name = name.trim().trim_start_matches('*');
        let version = Version::parse(name.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?)?;
        let valid = hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit());
        valid.then(|| Release { version, installer_name: name.to_string(), sha256: hash.to_lowercase() })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_version_and_hash_from_the_checksum_file() {
        let (a, b) = ("ab".repeat(32), "CD".repeat(32));
        let text = format!("{b}  SonarDiscordFix.exe\n{a}  SonarDiscordFix-Setup-3.10.2.exe\n");
        let rel = parse_sums(&text).unwrap();
        assert_eq!(rel.version, Version(3, 10, 2));
        assert_eq!(rel.installer_name, "SonarDiscordFix-Setup-3.10.2.exe");
        assert_eq!(rel.sha256, a);
        assert_eq!(
            installer_url(&rel),
            "https://github.com/loponte/Steel-Series-Sonar-Discord-Echo-Fix-App/releases/download/v3.10.2/SonarDiscordFix-Setup-3.10.2.exe"
        );
        assert!(sums_url().ends_with("/releases/latest/download/SHA256SUMS.txt"));
    }

    #[test]
    fn accepts_the_binary_mode_marker_of_sha256sum() {
        let text = format!("{}  *SonarDiscordFix-Setup-3.1.0.exe\n", "ef".repeat(32));
        assert_eq!(parse_sums(&text).unwrap().version, Version(3, 1, 0));
    }

    #[test]
    fn rejects_files_without_a_valid_installer_line() {
        assert!(parse_sums("").is_none());
        assert!(parse_sums("not a checksum file").is_none());
        let short = "abc  SonarDiscordFix-Setup-3.1.0.exe";
        assert!(parse_sums(short).is_none(), "hash must be 64 hex characters");
        let bad_name = format!("{}  SonarDiscordFix-Setup-latest.exe", "ab".repeat(32));
        assert!(parse_sums(&bad_name).is_none());
        let other = format!("{}  Other-Setup-3.1.0.exe", "ab".repeat(32));
        assert!(parse_sums(&other).is_none());
    }
}
