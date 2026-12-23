use serde::{Deserialize, Serialize};
#[derive(
    Debug,
    Serialize,
    Deserialize,
    PartialEq,
    Eq,
    Hash,
    Clone,
    Copy,
    strum::Display,
    strum::EnumString,
)]
#[strum(ascii_case_insensitive)]
pub enum Region {
    US,
    EU,
    KR,
    TW,
    CN,
}

impl Region {
    pub fn supported_locales(self) -> &'static [crate::locale::Locale] {
        use crate::locale::Locale::*;
        match self {
            Self::US => &[en_US, es_MX, pt_BR],
            Self::EU => &[en_GB, de_DE, es_ES, fr_FR, it_IT, ru_RU],
            Self::KR => &[ko_KR],
            Self::TW => &[zh_TW],
            Self::CN => &[zh_CN],
        }
    }

    pub fn default_locale(self) -> crate::locale::Locale {
        self.supported_locales()[0]
    }
}
