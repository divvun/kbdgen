use language_tags::LanguageTag;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const PACKAGE_PREFIX: &str = "main/proofing-";

/// The `config` keys that named a speller before `proofingPackage`.
pub const SPELLER_KEYS: [&str; 2] = ["spellerPackageKey", "spellerPath"];

/// The advice every error about a [`SPELLER_KEYS`] key gives.
pub const SPELLER_KEY_FIX: &str = "write `proofingPackage: main/proofing-<tag>` in place of spellerPackageKey and spellerPath, with the tag of the language's proofing package, such as main/proofing-se for North Sámi, and add `proofingTag` for a variant in it, such as crk-Cans";

pub const TAG_WITHOUT_PACKAGE: &str =
    "proofingTag needs a proofingPackage: it names one of the bundles in that package";

/// The Pahkat package holding a language's proofing bundles, which a mobile
/// keyboard installs.
// [spec:kbdgen:def:layout.proofing+1]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProofingPackage {
    tag: String,
}

impl TryFrom<String> for ProofingPackage {
    type Error = String;

    fn try_from(id: String) -> Result<Self, String> {
        // Package ids are case-sensitive, so only the tag's normalised form
        // can name a package.
        id.strip_prefix(PACKAGE_PREFIX)
            .filter(|tag| LanguageTag::parse(tag).is_ok_and(|parsed| parsed.as_str() == *tag))
            .map(|tag| ProofingPackage {
                tag: tag.to_owned(),
            })
            .ok_or_else(|| {
                format!(
                    "{id:?} is not a proofing package; write main/proofing-<tag>, such as main/proofing-se"
                )
            })
    }
}

impl From<ProofingPackage> for String {
    fn from(package: ProofingPackage) -> String {
        format!("{PACKAGE_PREFIX}{}", package.tag)
    }
}

/// The tag of a variant's bundle in a proofing package, such as `crk-Cans`.
// [spec:kbdgen:req:layout.proofing.tag]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProofingTag(String);

impl TryFrom<String> for ProofingTag {
    type Error = String;

    fn try_from(tag: String) -> Result<Self, String> {
        // Bundle names are case-sensitive on phones, so the tag has to be
        // normalised, except for its private-use part: normalising lowercases
        // that, while bundles have capitals there (fkv-x-Jok).
        let public = tag.split("-x-").next().unwrap_or_default();
        if LanguageTag::parse(&tag).is_ok_and(|parsed| parsed.as_str().starts_with(public)) {
            Ok(ProofingTag(tag))
        } else {
            Err(format!(
                "{tag:?} is not the tag of a proofing bundle; write one such as crk-Cans"
            ))
        }
    }
}

impl From<ProofingTag> for String {
    fn from(tag: ProofingTag) -> String {
        tag.0
    }
}

/// The proofing bundle a mobile keyboard spells with: the package's own, or
/// the variant in it that `tag` names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proofing {
    package: ProofingPackage,
    tag: Option<ProofingTag>,
}

impl Proofing {
    pub fn package_id(&self) -> String {
        self.package.clone().into()
    }

    /// The bundle's path in the installed package.
    // [spec:kbdgen:def:layout.proofing+1]
    // [spec:kbdgen:req:layout.proofing.tag]
    pub fn bundle_path(&self) -> String {
        let tag = self.tag.as_ref().map_or(&self.package.tag, |tag| &tag.0);
        format!("share/divvun/proofing/{tag}.drb")
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MobileConfigKeys {
    proofing_package: Option<ProofingPackage>,
    proofing_tag: Option<ProofingTag>,
}

/// The `config` of a layout's `iOS` or `android` section.
// [spec:kbdgen:req:layout.schema.targets+2]
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(try_from = "MobileConfigKeys", into = "MobileConfigKeys")]
pub struct MobileConfig {
    pub proofing: Option<Proofing>,
}

// [spec:kbdgen:req:layout.proofing.tag]
impl TryFrom<MobileConfigKeys> for MobileConfig {
    type Error = &'static str;

    fn try_from(keys: MobileConfigKeys) -> Result<Self, &'static str> {
        let proofing = match (keys.proofing_package, keys.proofing_tag) {
            (Some(package), tag) => Some(Proofing { package, tag }),
            (None, Some(_)) => return Err(TAG_WITHOUT_PACKAGE),
            (None, None) => None,
        };
        Ok(MobileConfig { proofing })
    }
}

impl From<MobileConfig> for MobileConfigKeys {
    fn from(config: MobileConfig) -> Self {
        let (proofing_package, proofing_tag) = config
            .proofing
            .map(|proofing| (proofing.package, proofing.tag))
            .unzip();
        MobileConfigKeys {
            proofing_package,
            proofing_tag: proofing_tag.flatten(),
        }
    }
}

/// The first [`SPELLER_KEYS`] key in the `config` of a v3 layout's `iOS` or
/// `android` section, by its path.
// [spec:kbdgen:req:layout.proofing.speller-keys+1]
pub fn speller_key(layout: &Value) -> Option<String> {
    ["iOS", "android"].into_iter().find_map(|section| {
        let config = layout.get(section)?.get("config")?;
        SPELLER_KEYS
            .into_iter()
            .find(|key| config.get(key).is_some())
            .map(|key| format!("{section}.config.{key}"))
    })
}

#[cfg(test)]
mod tests {
    use anyhow::{Result, ensure};

    use super::*;

    // [spec:kbdgen:def:layout.proofing+1/test]
    // [spec:kbdgen:req:layout.proofing.tag/test]
    #[test]
    fn the_bundle_path_follows_from_the_keys() -> Result<()> {
        fn bundles() -> Vec<(String, String)> {
            [
                ("main/proofing-et-x-plamk", None),
                ("main/proofing-crk", Some("crk-Cans")),
                ("main/proofing-crk", Some("crk-x-macron")),
                ("main/proofing-fkv", Some("fkv-x-Jok")),
            ]
            .map(|(package, tag)| {
                let proofing = Proofing {
                    package: ProofingPackage::try_from(package.to_owned()).unwrap(),
                    tag: tag.map(|tag| ProofingTag::try_from(tag.to_owned()).unwrap()),
                };
                (proofing.package_id(), proofing.bundle_path())
            })
            .into()
        }
        fn check(bundles: Vec<(String, String)>) -> Result<()> {
            let expected = [
                ("main/proofing-et-x-plamk", "et-x-plamk.drb"),
                ("main/proofing-crk", "crk-Cans.drb"),
                ("main/proofing-crk", "crk-x-macron.drb"),
                ("main/proofing-fkv", "fkv-x-Jok.drb"),
            ]
            .map(|(package, file)| (package.into(), format!("share/divvun/proofing/{file}")));
            ensure!(bundles == expected, "{bundles:#?}");
            Ok(())
        }
        check(bundles())
    }

    // [spec:kbdgen:def:layout.proofing+1/test]
    #[test]
    fn only_normalised_tags_name_a_package() -> Result<()> {
        fn accepted() -> Vec<String> {
            [
                "main/proofing-se",
                "",
                "se",
                "proofing-se",
                "main/proofing-",
                "main/proofing-SE",
                "main/proofing-../se",
                "main/speller-se",
                "https://pahkat.uit.no/main/packages/speller-sme",
            ]
            .into_iter()
            .filter_map(|id| ProofingPackage::try_from(id.to_owned()).ok())
            .map(String::from)
            .collect()
        }
        fn check(accepted: Vec<String>) -> Result<()> {
            ensure!(accepted == ["main/proofing-se"], "{accepted:?}");
            Ok(())
        }
        check(accepted())
    }

    // [spec:kbdgen:req:layout.proofing.tag/test]
    #[test]
    fn a_proofing_tag_is_a_plain_tag() -> Result<()> {
        fn accepted() -> Vec<String> {
            [
                "crk-Cans",
                "nn-Runr",
                "fkv-x-Jok",
                "",
                ".",
                "..",
                "../crk",
                "crk/../../se",
                "/etc/crk",
                "crk\\Cans",
                "crk-Cans.drb",
                "crk-Cans\0",
                "crk-cans",
                "CRK-Cans",
                "crk-x-predict_morphs",
                "main/proofing-crk",
            ]
            .into_iter()
            .filter_map(|tag| ProofingTag::try_from(tag.to_owned()).ok())
            .map(String::from)
            .collect()
        }
        fn check(accepted: Vec<String>) -> Result<()> {
            ensure!(
                accepted == ["crk-Cans", "nn-Runr", "fkv-x-Jok"],
                "{accepted:?}"
            );
            Ok(())
        }
        check(accepted())
    }
}
