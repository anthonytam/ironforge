use serde::{Deserialize, Serialize};
#[allow(non_camel_case_types)]
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Hash, Clone, Copy, strum::Display)]
pub enum Locale {
    en_US,
    es_MX,
    pt_BR,
    en_GB,
    es_ES,
    fr_FR,
    ru_RU,
    de_DE,
    pt_PT,
    it_IT,
    ko_KR,
    zh_TW,
    zh_CN,
}
