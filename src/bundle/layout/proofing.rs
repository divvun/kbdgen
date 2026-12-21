use language_tags::LanguageTag;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const PACKAGE_PREFIX: &str = "main/proofing-";

/// The `config` keys that named a speller before `proofingPackage`.
pub const SPELLER_KEYS: [&str; 2] = ["spellerPackageKey", "spellerPath"];

/// The advice every error about a [`SPELLER_KEYS`] key gives.
pub const SPELLER_KEY_FIX: &str = "write `proofingPackage: main/proofing-<tag>` in place of spellerPackageKey and spellerPath, with the tag of the language's proofing package, such as main/proofing-se for North Sámi";

/// The Pahkat package holding a language's proofing bundle, which a mobile
/// keyboard installs and spells with.
// [spec:kbdgen:def:layout.proofing]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProofingPackage {
    tag: String,
}

impl ProofingPackage {
    pub fn id(&self) -> String {
        format!("{PACKAGE_PREFIX}{}", self.tag)
    }

    /// The proofing bundle's path in the installed package.
    pub fn bundle_path(&self) -> String {
        format!("share/divvun/proofing/{}.drb", self.tag)
    }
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
        package.id()
    }
}

/// The first [`SPELLER_KEYS`] key in the `config` of a v3 layout's `iOS` or
/// `android` section, by its path.
// [spec:kbdgen:req:layout.proofing.speller-keys]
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

    // [spec:kbdgen:def:layout.proofing/test]
    #[test]
    fn the_bundle_path_follows_from_the_package() -> Result<()> {
        struct Derived {
            id: String,
            bundle_path: String,
        }
        fn derive() -> Derived {
            let package = ProofingPackage::try_from("main/proofing-et-x-plamk".to_owned()).unwrap();
            Derived {
                id: package.id(),
                bundle_path: package.bundle_path(),
            }
        }
        fn check(Derived { id, bundle_path }: Derived) -> Result<()> {
            ensure!(id == "main/proofing-et-x-plamk", "{id}");
            ensure!(
                bundle_path == "share/divvun/proofing/et-x-plamk.drb",
                "{bundle_path}"
            );
            Ok(())
        }
        check(derive())
    }

    // [spec:kbdgen:def:layout.proofing/test]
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
}
