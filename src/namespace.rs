//! WoW namespace families. The transport qualifies each one with the client region.
use crate::region::Region;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Namespace {
    Static,
    Dynamic,
    Profile,
}

impl AsRef<str> for Namespace {
    fn as_ref(&self) -> &str {
        match self {
            Self::Static => "static",
            Self::Dynamic => "dynamic",
            Self::Profile => "profile",
        }
    }
}

impl Namespace {
    pub fn for_region(self, region: Region) -> String {
        qualify(self.as_ref(), region)
    }
}

pub(crate) fn qualify(base: &str, region: Region) -> String {
    format!("{base}-{region}").to_ascii_lowercase()
}
