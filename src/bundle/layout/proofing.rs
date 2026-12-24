use language_tags::LanguageTag;
use serde::de::IgnoredAny;
use serde::{Deserialize, Deserializer, Serialize};

const PACKAGE_PREFIX: &str = "main/proofing-";

/// The deprecated `config` keys that name a speller. Only older versions of
/// kbdgen use them.
// [spec:kbdgen:req:layout.proofing.speller-keys+3]
pub const SPELLER_KEYS: [&str; 2] = ["spellerPackageKey", "spellerPath"];

/// A section of a layout file that has a [`SPELLER_KEYS`] key.
pub struct SpellerSection<'a> {
    /// Its path, such as `iOS.config`.
    pub path: &'a str,
    pub has_proofing_package: bool,
}

/// The one warning about the [`SPELLER_KEYS`] of a layout file, given all
/// its sections that have them; none when none has.
// [spec:kbdgen:req:layout.proofing.speller-keys+3]
pub fn speller_keys_warning(sections: &[SpellerSection]) -> Option<String> {
    let without_package: Vec<&str> = sections
        .iter()
        .filter(|section| !section.has_proofing_package)
        .map(|section| section.path)
        .collect();
    if sections.is_empty() {
        None
    } else if without_package.is_empty() {
        Some("spellerPackageKey and spellerPath are deprecated and ignored; delete them once no older kbdgen reads this layout".to_owned())
    } else {
        Some(format!(
            "spellerPackageKey and spellerPath are deprecated and ignored; without a proofingPackage in {}, the keyboard gets no speller there: write `proofingPackage: main/proofing-<language>`, named as the language's lang-* repository, and `proofingTag: <tag>`, named as the bundle in that package, such as main/proofing-sme and se for North Sámi",
            without_package.join(" and ")
        ))
    }
}

pub const PACKAGE_WITHOUT_TAG: &str = "proofingPackage needs a proofingTag, the bundle in that package, such as se in main/proofing-sme";

pub const TAG_WITHOUT_PACKAGE: &str = "proofingTag needs a proofingPackage, the package that holds the bundle, such as main/proofing-sme for se";

/// The Pahkat package holding a language's proofing bundles, which a mobile
/// keyboard installs. It is named as the language's `lang-*` repository.
// [spec:kbdgen:def:layout.proofing+2]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProofingPackage(String);

impl TryFrom<String> for ProofingPackage {
    type Error = String;

    fn try_from(id: String) -> Result<Self, String> {
        // The repositories are named with three-letter codes, so main/proofing-se
        // is the bundle's tag written where the package's name goes.
        let is_repository_name = id.strip_prefix(PACKAGE_PREFIX).is_some_and(|name| {
            name.split('-').next().is_some_and(|code| code.len() == 3)
                && LanguageTag::parse(name).is_ok_and(|parsed| parsed.as_str() == name)
        });
        if is_repository_name {
            Ok(ProofingPackage(id))
        } else {
            Err(format!(
                "{id:?} is not a proofing package; write main/proofing-<language>, named as the language's lang-* repository, such as main/proofing-sme for lang-sme"
            ))
        }
    }
}

impl From<ProofingPackage> for String {
    fn from(package: ProofingPackage) -> String {
        package.0
    }
}

/// The name of a bundle in a proofing package: the language tag of its
/// speller, such as `se` or `crk-Cans`.
// [spec:kbdgen:req:layout.proofing.tag+1]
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
                "{tag:?} is not the tag of a proofing bundle; write one such as se or crk-Cans"
            ))
        }
    }
}

impl From<ProofingTag> for String {
    fn from(tag: ProofingTag) -> String {
        tag.0
    }
}

/// The proofing bundle a mobile keyboard spells with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proofing {
    package: ProofingPackage,
    tag: ProofingTag,
}

impl Proofing {
    pub fn package_id(&self) -> String {
        self.package.0.clone()
    }

    /// The bundle's path in the installed package.
    // [spec:kbdgen:def:layout.proofing+2]
    pub fn bundle_path(&self) -> String {
        format!("share/divvun/proofing/{}.drb", self.tag.0)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MobileConfigKeys {
    proofing_package: Option<ProofingPackage>,
    proofing_tag: Option<ProofingTag>,
    #[serde(default, deserialize_with = "is_present", skip_serializing)]
    speller_package_key: bool,
    #[serde(default, deserialize_with = "is_present", skip_serializing)]
    speller_path: bool,
}

/// Reads a key as `true`, whatever its value.
// [spec:kbdgen:req:layout.proofing.speller-keys+3]
fn is_present<'de, D: Deserializer<'de>>(value: D) -> Result<bool, D::Error> {
    IgnoredAny::deserialize(value).map(|_| true)
}

/// The `config` of a layout's `iOS` or `android` section.
// [spec:kbdgen:req:layout.schema.targets+2]
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(try_from = "MobileConfigKeys", into = "MobileConfigKeys")]
pub struct MobileConfig {
    pub proofing: Option<Proofing>,
    pub has_speller_keys: bool,
}

// [spec:kbdgen:req:layout.proofing.tag+1]
impl TryFrom<MobileConfigKeys> for MobileConfig {
    type Error = &'static str;

    fn try_from(keys: MobileConfigKeys) -> Result<Self, &'static str> {
        let proofing = match (keys.proofing_package, keys.proofing_tag) {
            (Some(package), Some(tag)) => Some(Proofing { package, tag }),
            (Some(_), None) => return Err(PACKAGE_WITHOUT_TAG),
            (None, Some(_)) => return Err(TAG_WITHOUT_PACKAGE),
            (None, None) => None,
        };
        Ok(MobileConfig {
            proofing,
            has_speller_keys: keys.speller_package_key || keys.speller_path,
        })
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
            proofing_tag,
            speller_package_key: false,
            speller_path: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use anyhow::{Result, ensure};

    use super::*;

    // [spec:kbdgen:def:layout.proofing+2/test]
    // [spec:kbdgen:req:layout.proofing.tag+1/test]
    #[test]
    fn the_bundle_path_follows_from_the_keys() -> Result<()> {
        fn bundles() -> Vec<(String, String)> {
            [
                ("main/proofing-sme", "se"),
                ("main/proofing-est-x-utee", "et-x-utee"),
                ("main/proofing-crk", "crk-Cans"),
                ("main/proofing-fkv", "fkv-x-Jok"),
            ]
            .map(|(package, tag)| {
                let proofing = Proofing {
                    package: ProofingPackage::try_from(package.to_owned()).unwrap(),
                    tag: ProofingTag::try_from(tag.to_owned()).unwrap(),
                };
                (proofing.package_id(), proofing.bundle_path())
            })
            .into()
        }
        fn check(bundles: Vec<(String, String)>) -> Result<()> {
            let expected = [
                ("main/proofing-sme", "se.drb"),
                ("main/proofing-est-x-utee", "et-x-utee.drb"),
                ("main/proofing-crk", "crk-Cans.drb"),
                ("main/proofing-fkv", "fkv-x-Jok.drb"),
            ]
            .map(|(package, file)| (package.into(), format!("share/divvun/proofing/{file}")));
            ensure!(bundles == expected, "{bundles:#?}");
            Ok(())
        }
        check(bundles())
    }

    // [spec:kbdgen:def:layout.proofing+2/test]
    #[test]
    fn only_repository_names_name_a_package() -> Result<()> {
        fn accepted() -> Vec<String> {
            [
                "main/proofing-sme",
                "main/proofing-est-x-utee",
                "",
                "sme",
                "proofing-sme",
                "main/proofing-",
                "main/proofing-se",
                "main/proofing-SME",
                "main/proofing-lang-sme",
                "main/proofing-../sme",
                "main/speller-sme",
                "https://pahkat.uit.no/main/packages/speller-sme",
            ]
            .into_iter()
            .filter_map(|id| ProofingPackage::try_from(id.to_owned()).ok())
            .map(String::from)
            .collect()
        }
        fn check(accepted: Vec<String>) -> Result<()> {
            ensure!(
                accepted == ["main/proofing-sme", "main/proofing-est-x-utee"],
                "{accepted:?}"
            );
            Ok(())
        }
        check(accepted())
    }

    // [spec:kbdgen:req:layout.proofing.tag+1/test]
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
