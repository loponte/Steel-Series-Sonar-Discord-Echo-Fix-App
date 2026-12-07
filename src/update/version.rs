//! Minimal `major.minor.patch` versions (tags look like `v3.1.0`).

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    /// Parses `3.1.0` or `v3.1.0`; ignores a pre-release/build suffix (`3.1.0-rc1`).
    pub fn parse(s: &str) -> Option<Self> {
        let core = s.trim().trim_start_matches('v').split(['-', '+']).next()?;
        let mut it = core.split('.');
        let v = Version(it.next()?.parse().ok()?, it.next()?.parse().ok()?, it.next()?.parse().ok()?);
        it.next().is_none().then_some(v)
    }

    pub fn current() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).expect("Cargo version is major.minor.patch")
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tags_and_versions() {
        assert_eq!(Version::parse("v3.1.0"), Some(Version(3, 1, 0)));
        assert_eq!(Version::parse("3.10.2"), Some(Version(3, 10, 2)));
        assert_eq!(Version::parse("v3.1.0-rc1"), Some(Version(3, 1, 0)));
        assert_eq!(Version::parse("3.1"), None);
        assert_eq!(Version::parse("3.1.0.1"), None);
        assert_eq!(Version::parse("latest"), None);
    }

    #[test]
    fn compares_numerically_not_textually() {
        assert!(Version(3, 10, 0) > Version(3, 9, 9));
        assert!(Version(4, 0, 0) > Version(3, 99, 99));
        assert!(Version(3, 0, 1) > Version(3, 0, 0));
        assert_eq!(Version::current().to_string(), env!("CARGO_PKG_VERSION"));
    }
}
