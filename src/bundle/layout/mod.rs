use indexmap::IndexMap;
use language_tags::LanguageTag;
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};
use serde_json::Value;

use android::AndroidKbdLayer;
use chrome::ChromeOsKbdLayer;
use ios::IOsKbdLayer;
use macos::MacOsKbdLayer;
use proofing::MobileConfig;
use windows::WindowsKbdLayer;

use crate::util::split_keys;

pub mod android;
pub mod chrome;
pub mod ios;
pub mod macos;
pub mod proofing;
pub mod windows;

// [spec:kbdgen:def:layout.transforms+1]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Transform {
    End(String),
    More(IndexMap<String, Transform>),
}

// [spec:kbdgen:def:layout.schema+1]
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    pub language_tag: LanguageTag,

    pub display_names: IndexMap<LanguageTag, String>,

    pub decimal: Option<String>,

    pub windows: Option<WindowsTarget>,
    #[serde(rename = "chromeOS")]
    pub chrome_os: Option<ChromeOsTarget>,
    #[serde(rename = "macOS")]
    pub mac_os: Option<MacOsTarget>,
    #[serde(rename = "iOS")]
    pub i_os: Option<IOsTarget>,
    pub android: Option<AndroidTarget>,

    #[serde(default, deserialize_with = "from_mapped_sequence")]
    pub longpress: Option<IndexMap<String, Vec<String>>>,

    #[serde(default, deserialize_with = "from_nested_sequence")]
    pub transforms: Option<IndexMap<String, Transform>>,

    pub key_names: Option<KeyNames>,
}

impl Layout {
    pub fn autonym(&self) -> &str {
        let language: LanguageTag = self
            .language_tag
            .primary_language()
            .parse()
            .expect("a tag's primary language subtag is a tag");
        self.display_names
            .get(&language)
            .expect("loading rejects layouts without an autonym (bundle.layouts.autonym)")
    }
}

// [spec:kbdgen:req:layout.schema.targets+2]
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsTarget {
    pub config: Option<WindowsConfig>,
    pub primary: WindowsPrimaryPlatform,
    pub dead_keys: Option<IndexMap<WindowsKbdLayer, Vec<String>>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsPrimaryPlatform {
    pub layers: IndexMap<WindowsKbdLayer, String>,
}

// [spec:kbdgen:req:layout.schema.targets+2]
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeOsTarget {
    pub config: Option<ChromeConfig>,
    pub primary: ChromeOsPrimaryPlatform,
    pub dead_keys: Option<IndexMap<ChromeOsKbdLayer, Vec<String>>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeOsPrimaryPlatform {
    pub layers: IndexMap<ChromeOsKbdLayer, String>,
}

// [spec:kbdgen:req:layout.schema.targets+2]
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MacOsTarget {
    pub primary: MacOsPrimaryPlatform,
    pub dead_keys: Option<IndexMap<MacOsKbdLayer, Vec<String>>>,
    #[serde(default)]
    pub space: IndexMap<MacOsKbdLayer, String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MacOsPrimaryPlatform {
    pub layers: IndexMap<MacOsKbdLayer, String>,
}

// [spec:kbdgen:req:layout.schema.targets+2]
#[derive(Debug, Serialize, Deserialize)]
pub struct IOsTarget {
    #[serde(default)]
    pub config: MobileConfig,
    pub primary: Option<IOsPlatform>,
    #[serde(rename = "iPad-9in")]
    pub i_pad_9in: Option<IOsPlatform>,
    #[serde(rename = "iPad-12in")]
    pub i_pad_12in: Option<IOsPlatform>,
    #[serde(rename = "deadKeys")]
    pub dead_keys: Option<IndexMap<IOsKbdLayer, Vec<String>>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct IOsPlatform {
    pub layers: IndexMap<IOsKbdLayer, String>,
}

// [spec:kbdgen:req:layout.schema.targets+2]
#[derive(Debug, Serialize, Deserialize)]
pub struct AndroidTarget {
    pub config: Option<MobileConfig>,
    pub primary: AndroidPlatform,
    #[serde(rename = "tablet-600")]
    pub tablet_600: AndroidPlatform,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AndroidPlatform {
    pub layers: IndexMap<AndroidKbdLayer, String>,
}

// [spec:kbdgen:def:layout.schema+1]
fn from_mapped_sequence<'de, D>(
    deserializer: D,
) -> Result<Option<IndexMap<String, Vec<String>>>, D::Error>
where
    D: Deserializer<'de>,
{
    let map: IndexMap<String, String> = Deserialize::deserialize(deserializer)?;

    Ok(Some(
        map.into_iter()
            .map(|(key, value)| (key, split_keys(&value)))
            .collect(),
    ))
}

fn from_nested_sequence<'de, D>(
    deserializer: D,
) -> Result<Option<IndexMap<String, Transform>>, D::Error>
where
    D: Deserializer<'de>,
{
    let transform_map: IndexMap<String, Value> = Deserialize::deserialize(deserializer)?;
    transform_map
        .into_iter()
        .map(|(key, value)| Ok((key, process_transform(value)?)))
        .collect::<Result<IndexMap<String, Transform>, &str>>()
        .map(Some)
        .map_err(D::Error::custom)
}

// [spec:kbdgen:def:layout.transforms+1]
fn process_transform(value: Value) -> Result<Transform, &'static str> {
    match value {
        Value::String(output) => Ok(Transform::End(output)),
        Value::Object(mapping) => mapping
            .into_iter()
            .map(|(key, value)| Ok((key, process_transform(value)?)))
            .collect::<Result<_, _>>()
            .map(Transform::More),
        _ => Err("transform outputs must be strings or maps of further transforms; quote digits"),
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KeyNames {
    pub space: String,
    pub r#return: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WindowsConfig {
    pub locale: Option<LanguageTag>,
    pub id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeConfig {
    pub locale: Option<LanguageTag>,
    pub xkb_layout: Option<String>,
}

#[cfg(test)]
mod tests {
    use anyhow::ensure;

    use super::*;
    use crate::bundle::{Error, KbdgenBundle, fixture, read_kbdgen_bundle};

    const AUTONYM: &str = "displayNames:\n  se: Davvisámegiella\n";

    fn load(yaml: &str) -> Result<KbdgenBundle, Error> {
        let root = tempfile::tempdir().unwrap();
        let path = fixture::write_bundle(
            root.path(),
            "sme",
            &[("se", &format!("{AUTONYM}{yaml}"))],
            &[],
            &[],
        );
        read_kbdgen_bundle(&path)
    }

    fn layout(yaml: &str) -> Layout {
        let bundle = load(yaml).unwrap();
        bundle.layouts.0.into_values().next().unwrap()
    }

    fn assert_yaml_error(yaml: &str) {
        assert!(
            matches!(load(yaml), Err(Error::Yaml(..))),
            "expected a YAML error for:\n{yaml}"
        );
    }

    fn leaf(transform: &Transform) -> &str {
        match transform {
            Transform::End(output) => output,
            Transform::More(_) => panic!("expected a leaf, got {transform:?}"),
        }
    }

    fn branch(transform: &Transform) -> &IndexMap<String, Transform> {
        match transform {
            Transform::More(children) => children,
            Transform::End(_) => panic!("expected a branch, got {transform:?}"),
        }
    }

    // [spec:kbdgen:def:layout.schema+1/test]
    #[test]
    fn absent_optional_fields_stay_absent() {
        let layout = layout("unknownField: [1, 2]\n");

        assert_eq!(layout.language_tag.as_str(), "se");
        assert_eq!(layout.decimal, None);
        assert!(layout.windows.is_none());
        assert!(layout.chrome_os.is_none());
        assert!(layout.mac_os.is_none());
        assert!(layout.i_os.is_none());
        assert!(layout.android.is_none());
        assert!(layout.longpress.is_none());
        assert!(layout.transforms.is_none());
        assert!(layout.key_names.is_none());
    }

    // [spec:kbdgen:def:layout.schema+1/test]
    #[test]
    fn display_names_are_required_and_case_normalised() {
        let root = tempfile::tempdir().unwrap();
        let path =
            fixture::write_bundle(root.path(), "sme", &[("se", "decimal: \",\"\n")], &[], &[]);
        assert!(matches!(read_kbdgen_bundle(&path), Err(Error::Yaml(..))));

        let root = tempfile::tempdir().unwrap();
        let path = fixture::write_bundle(
            root.path(),
            "sme",
            &[(
                "se",
                "displayNames:\n  SE: Davvisámegiella\n  EN-gb: Northern Sami\n",
            )],
            &[],
            &[],
        );
        let bundle = read_kbdgen_bundle(&path).unwrap();
        let keys: Vec<String> = bundle
            .layouts
            .values()
            .next()
            .unwrap()
            .display_names
            .keys()
            .map(LanguageTag::to_string)
            .collect();
        assert_eq!(keys, ["se", "en-GB"]);
    }

    // [spec:kbdgen:def:layout.schema+1/test]
    #[test]
    fn unquoted_numbers_are_not_strings() {
        assert_yaml_error("decimal: 1\n");
        assert_yaml_error("keyNames:\n  space: 1\n  return: Enter\n");
        assert_yaml_error("longpress:\n  a: 1\n");
    }

    // [spec:kbdgen:def:layout.schema+1/test]
    // [spec:kbdgen:def:layout.transforms+1/test]
    #[test]
    fn yaml_1_1_booleans_are_yaml_strings() {
        let root = tempfile::tempdir().unwrap();
        let path = fixture::write_bundle(
            root.path(),
            "sme",
            &[(
                "se",
                "displayNames:\n  se: Davvisámegiella\n  no: Nordsamisk\nkeyNames:\n  space: on\n  return: off\ntransforms:\n  '`':\n    n: ǹ\n    y: ỳ\n",
            )],
            &[],
            &[],
        );
        let layout = read_kbdgen_bundle(&path)
            .unwrap()
            .layouts
            .0
            .into_values()
            .next()
            .unwrap();

        let names: Vec<String> = layout.display_names.keys().map(|t| t.to_string()).collect();
        assert_eq!(names, ["se", "no"]);
        let key_names = layout.key_names.unwrap();
        assert_eq!(
            (key_names.space.as_str(), key_names.r#return.as_str()),
            ("on", "off")
        );
        let transforms = layout.transforms.unwrap();
        let inputs: Vec<&str> = branch(&transforms["`"])
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(inputs, ["n", "y"]);
        assert_yaml_error("keyNames:\n  space: true\n  return: Enter\n");
    }

    // [spec:kbdgen:req:layout.schema.targets+2/test]
    #[test]
    fn empty_blocks_read_as_empty() {
        let layout = layout(
            "iOS:\n  config:\n  deadKeys:\n    default:\nmacOS:\n  primary:\n    layers:\n  space: ~\n",
        );

        let i_os = layout.i_os.unwrap();
        assert!(i_os.config.proofing.is_none());
        assert!(i_os.dead_keys.unwrap()[&ios::IOsKbdLayer::Default].is_empty());
        let mac_os = layout.mac_os.unwrap();
        assert!(mac_os.primary.layers.is_empty() && mac_os.space.is_empty());
        assert_yaml_error("macOS:\n  primary: [default]\n");
    }

    // [spec:kbdgen:def:layout.schema+1/test]
    #[test]
    fn key_names_require_space_and_return() {
        assert_yaml_error("keyNames:\n  space: Space\n");
        assert_yaml_error("keyNames:\n  return: Enter\n");

        let names = layout("keyNames:\n  space: Space\n  return: Enter\n")
            .key_names
            .unwrap();
        assert_eq!(
            (names.space.as_str(), names.r#return.as_str()),
            ("Space", "Enter")
        );
    }

    // [spec:kbdgen:def:layout.schema+1/test]
    #[test]
    fn longpress_splits_on_whitespace_in_order() {
        let longpress =
            layout("longpress:\n  o: \"ó  ò\\tô\\nö\"\n  a: á\n  e: \"\"\n  s: '\\u{20} ŝ'\n")
                .longpress
                .unwrap();

        let entries: Vec<(&str, Vec<&str>)> = longpress
            .iter()
            .map(|(k, v)| (k.as_str(), v.iter().map(String::as_str).collect()))
            .collect();
        assert_eq!(
            entries,
            [
                ("o", vec!["ó", "ò", "ô", "ö"]),
                ("a", vec!["á"]),
                ("e", vec![]),
                ("s", vec!["\\u{20}", "ŝ"]),
            ]
        );
    }

    // [spec:kbdgen:def:layout.schema+1/test]
    #[test]
    fn loader_keeps_escapes_verbatim() {
        let layout = layout(
            "keyNames:\n  space: '\\u{20}'\n  return: '\\u{21B5}'\nwindows:\n  primary:\n    layers:\n      default: '\\u{E1} b'\n  deadKeys:\n    default: ['\\u{B4}']\ntransforms:\n  '\\u{B4}':\n    a: '\\u{E1}'\n",
        );

        let names = layout.key_names.unwrap();
        assert_eq!(names.space, "\\u{20}");
        assert_eq!(names.r#return, "\\u{21B5}");
        let windows = layout.windows.unwrap();
        assert_eq!(
            windows.primary.layers[&windows::WindowsKbdLayer::Default],
            "\\u{E1} b"
        );
        assert_eq!(
            windows.dead_keys.unwrap()[&windows::WindowsKbdLayer::Default],
            ["\\u{B4}"]
        );
        let transforms = layout.transforms.unwrap();
        assert_eq!(leaf(&branch(&transforms["\\u{B4}"])["a"]), "\\u{E1}");
    }

    // [spec:kbdgen:req:layout.schema.targets+2/test]
    #[test]
    fn target_layers_keep_yaml_order() {
        let layout = layout(
            "windows:\n  config:\n    locale: se-fi\n    id: SE01\n  primary:\n    layers:\n      shift: B\n      default: b\n      caps+shift: c\n      alt+caps: d\n      ctrl: e\nmacOS:\n  primary:\n    layers:\n      cmd+alt+shift: x\n      default: y\n  space:\n    default: ' '\nchromeOS:\n  config:\n    xkbLayout: fi\n  primary:\n    layers:\n      alt+shift: z\n      default: w\niOS:\n  iPad-9in:\n    layers:\n      symbols-2: s\n      default: d\nandroid:\n  primary:\n    layers:\n      shift: Q\n      default: q\n  tablet-600:\n    layers:\n      default: q\n",
        );

        let windows = layout.windows.unwrap();
        let config = windows.config.unwrap();
        assert_eq!(config.locale.unwrap().as_str(), "se-FI");
        assert_eq!(config.id.as_deref(), Some("SE01"));
        use windows::WindowsKbdLayer as W;
        let windows_layers: Vec<_> = windows.primary.layers.keys().collect();
        assert_eq!(
            windows_layers,
            [
                &W::Shift,
                &W::Default,
                &W::CapsAndShift,
                &W::AltAndCaps,
                &W::Ctrl
            ]
        );
        assert!(windows.dead_keys.is_none());

        let mac_os = layout.mac_os.unwrap();
        assert_eq!(mac_os.primary.layers.len(), 2);
        assert_eq!(mac_os.primary.layers.values().next().unwrap(), "x");
        assert_eq!(mac_os.space.len(), 1);

        let chrome_os = layout.chrome_os.unwrap();
        assert_eq!(chrome_os.config.unwrap().xkb_layout.as_deref(), Some("fi"));
        assert_eq!(chrome_os.primary.layers.values().next().unwrap(), "z");

        let i_os = layout.i_os.unwrap();
        assert!(i_os.primary.is_none());
        assert!(i_os.i_pad_12in.is_none());
        assert!(i_os.config.proofing.is_none());
        let ipad: Vec<String> = i_os.i_pad_9in.unwrap().layers.into_values().collect();
        assert_eq!(ipad, ["s", "d"]);

        let android = layout.android.unwrap();
        assert_eq!(android.primary.layers.values().next().unwrap(), "Q");
        assert_eq!(android.tablet_600.layers.len(), 1);
    }

    fn touch_config(section: &str, config: &str) -> String {
        format!(
            "{section}:\n  config:\n{config}  primary:\n    layers:\n      default: a\n  tablet-600:\n    layers:\n      default: a\n"
        )
    }

    // [spec:kbdgen:def:layout.proofing+2/test]
    // [spec:kbdgen:req:layout.schema.targets+2/test]
    #[test]
    fn ios_and_android_each_name_a_proofing_package() -> anyhow::Result<()> {
        struct Paths {
            ios: Option<String>,
            android: Option<String>,
            commented_out: Option<String>,
        }
        fn read() -> Paths {
            let ios = touch_config(
                "iOS",
                "    proofingPackage: main/proofing-crk\n    proofingTag: crk-Cans\n",
            );
            let android = touch_config(
                "android",
                "    proofingPackage: main/proofing-sme\n    proofingTag: se\n",
            );
            let both = layout(&(ios + &android));
            let commented_out = layout(&touch_config(
                "iOS",
                "#    proofingPackage: main/proofing-sme\n",
            ));

            let path_in = |config: MobileConfig| Some(config.proofing?.bundle_path());
            Paths {
                ios: path_in(both.i_os.unwrap().config),
                android: path_in(both.android.unwrap().config.unwrap()),
                commented_out: path_in(commented_out.i_os.unwrap().config),
            }
        }
        fn check(
            Paths {
                ios,
                android,
                commented_out,
            }: Paths,
        ) -> anyhow::Result<()> {
            ensure!(
                ios.as_deref() == Some("share/divvun/proofing/crk-Cans.drb"),
                "{ios:?}"
            );
            ensure!(
                android.as_deref() == Some("share/divvun/proofing/se.drb"),
                "{android:?}"
            );
            ensure!(commented_out.is_none(), "{commented_out:?}");
            Ok(())
        }
        check(read())
    }

    // [spec:kbdgen:def:layout.proofing+2/test]
    // [spec:kbdgen:req:layout.proofing.tag+1/test]
    #[test]
    fn other_proofing_package_values_fail_loading() -> anyhow::Result<()> {
        fn errors() -> Vec<String> {
            [
                "proofingPackage: main/proofing-se\n    proofingTag: se",
                "proofingPackage: main/proofing-sme",
                "proofingPackage: main/proofing-crk\n    proofingTag: ../crk",
                "proofingTag: crk-Cans",
            ]
            .into_iter()
            .flat_map(|config| ["iOS", "android"].map(|section| (section, config)))
            .map(|(section, config)| {
                match load(&touch_config(section, &format!("    {config}\n"))) {
                    Err(Error::Yaml(path, error)) if path.ends_with("layouts/se.yaml") => {
                        error.to_string()
                    }
                    other => panic!("{section}, {config}: expected a YAML error, got {other:?}"),
                }
            })
            .collect()
        }
        fn check(errors: Vec<String>) -> anyhow::Result<()> {
            let expected: Vec<String> = [
                ".proofingPackage: \"main/proofing-se\" is not a proofing package; write main/proofing-<language>, named as the language's lang-* repository, such as main/proofing-sme for lang-sme",
                ": proofingPackage needs a proofingTag, the bundle in that package, such as se in main/proofing-sme",
                ".proofingTag: \"../crk\" is not the tag of a proofing bundle; write one such as se or crk-Cans",
                ": proofingTag needs a proofingPackage, the package that holds the bundle, such as main/proofing-sme for se",
            ]
            .into_iter()
            .flat_map(|error| ["iOS", "android"].map(|section| format!("{section}.config{error}")))
            .collect();
            ensure!(errors == expected, "{errors:#?}");
            Ok(())
        }
        check(errors())
    }

    const SPELLER: &str = "    spellerPackageKey: https://example.com/speller-smj?platform=mobile\n    spellerPath: smj.bhfst\n";
    const PROOFING: &str = "    proofingPackage: main/proofing-sme\n    proofingTag: se\n";

    // [spec:kbdgen:req:layout.proofing.speller-keys+3/test]
    #[test]
    fn speller_keys_are_accepted_and_never_used() -> anyhow::Result<()> {
        fn bundle_paths() -> Vec<Option<String>> {
            [
                &format!("{SPELLER}{PROOFING}"),
                &format!("{PROOFING}{SPELLER}"),
                SPELLER,
                "    spellerPackageKey: https://example.com/speller-sme\n",
                "    spellerPath: se.bhfst\n",
                "    spellerPackageKey:\n    spellerPath:\n",
                "    spellerPackageKey: 1\n    spellerPath: [{a: 1.5}, true]\n",
            ]
            .iter()
            .flat_map(|config| {
                let ios = layout(&touch_config("iOS", config)).i_os.unwrap().config;
                let android = layout(&touch_config("android", config)).android.unwrap();
                [ios, android.config.unwrap()]
            })
            .map(|config| Some(config.proofing?.bundle_path()))
            .collect()
        }
        fn check(paths: Vec<Option<String>>) -> anyhow::Result<()> {
            let (both_pairs, speller_only) = paths.split_at(4);
            ensure!(
                both_pairs
                    .iter()
                    .all(|path| path.as_deref() == Some("share/divvun/proofing/se.drb")),
                "{both_pairs:?}"
            );
            ensure!(speller_only.iter().all(Option::is_none), "{speller_only:?}");
            ensure!(speller_only.len() == 10, "{speller_only:?}");
            Ok(())
        }
        check(bundle_paths())
    }

    // [spec:kbdgen:req:layout.proofing.speller-keys+3/test]
    #[test]
    fn phone_targets_warn_once_about_speller_keys() -> anyhow::Result<()> {
        fn warnings() -> Vec<(&'static str, Vec<String>)> {
            let root = tempfile::tempdir().unwrap();
            let layouts = [
                ("se", format!("{SPELLER}{PROOFING}"), SPELLER.to_owned()),
                ("sma", PROOFING.to_owned(), PROOFING.to_owned()),
                ("smj", "    spellerPath:\n".to_owned(), String::new()),
            ]
            .map(|(tag, ios, android)| {
                let yaml = touch_config("iOS", &ios) + &touch_config("android", &android);
                (tag, format!("displayNames:\n  {tag}: x\n{yaml}"))
            });
            let layouts = layouts.each_ref().map(|(tag, yaml)| (*tag, yaml.as_str()));
            let path = fixture::write_bundle(root.path(), "phones", &layouts, &[], &[]);
            let bundle = read_kbdgen_bundle(&path).unwrap();
            ["ios", "android", "windows", "macos", "chromeos", "linux"]
                .map(|target| (target, bundle.speller_keys_warnings(target)))
                .into()
        }
        fn check(warnings: Vec<(&'static str, Vec<String>)>) -> anyhow::Result<()> {
            let ignored = "spellerPackageKey and spellerPath are deprecated and ignored";
            let no_speller = |section: &str| {
                format!(
                    "{ignored}; without a proofingPackage in {section}, the keyboard gets no speller there: write `proofingPackage: main/proofing-<language>`, named as the language's lang-* repository, and `proofingTag: <tag>`, named as the bundle in that package, such as main/proofing-sme and se for North Sámi"
                )
            };
            let expected = [
                (
                    "ios",
                    vec![
                        format!(
                            "se: {ignored}; delete them once no older kbdgen reads this layout"
                        ),
                        format!("smj: {}", no_speller("iOS.config")),
                    ],
                ),
                (
                    "android",
                    vec![format!("se: {}", no_speller("android.config"))],
                ),
                ("windows", vec![]),
                ("macos", vec![]),
                ("chromeos", vec![]),
                ("linux", vec![]),
            ];
            ensure!(warnings == expected, "{warnings:#?}");
            Ok(())
        }
        check(warnings())
    }

    // [spec:kbdgen:req:layout.schema.targets+2/test]
    #[test]
    fn unknown_layer_names_are_errors() {
        for section in [
            "windows:\n  primary:\n    layers:\n      cmd: x\n",
            "chromeOS:\n  primary:\n    layers:\n      alt+caps: x\n",
            "macOS:\n  primary:\n    layers:\n      symbols-1: x\n",
            "iOS:\n  primary:\n    layers:\n      ctrl: x\n",
            "android:\n  primary:\n    layers:\n      caps: x\n  tablet-600:\n    layers:\n      default: x\n",
        ] {
            assert_yaml_error(section);
        }
    }

    // [spec:kbdgen:req:layout.schema.targets+2/test]
    #[test]
    fn required_platforms_must_be_present() {
        for section in [
            "windows:\n  config:\n    id: X\n",
            "chromeOS: {}\n",
            "macOS: {}\n",
            "android:\n  primary:\n    layers:\n      default: x\n",
            "android:\n  tablet-600:\n    layers:\n      default: x\n",
        ] {
            assert_yaml_error(section);
        }

        let i_os = layout("iOS: {}\n").i_os.unwrap();
        assert!(i_os.primary.is_none() && i_os.i_pad_9in.is_none() && i_os.i_pad_12in.is_none());
    }

    // [spec:kbdgen:def:layout.transforms+1/test]
    #[test]
    fn transforms_form_ordered_leaf_and_branch_tree() {
        let transforms = layout(
            "transforms:\n  '´':\n    e: é\n    ' ': '´'\n    a: á\n  '^': ê\n  '¨':\n    '~':\n      o: ṏ\n",
        )
        .transforms
        .unwrap();

        let keys: Vec<&str> = transforms.keys().map(String::as_str).collect();
        assert_eq!(keys, ["´", "^", "¨"]);
        let acute = branch(&transforms["´"]);
        let children: Vec<(&str, &str)> =
            acute.iter().map(|(k, v)| (k.as_str(), leaf(v))).collect();
        assert_eq!(children, [("e", "é"), (" ", "´"), ("a", "á")]);
        assert_eq!(leaf(&transforms["^"]), "ê");
        assert_eq!(leaf(&branch(&branch(&transforms["¨"])["~"])["o"]), "ṏ");
    }

    // [spec:kbdgen:def:layout.transforms+1/test]
    #[test]
    fn non_string_top_level_transform_key_is_error() {
        assert_yaml_error("transforms:\n  1:\n    a: b\n");
    }

    // [spec:kbdgen:def:layout.transforms+1/test]
    #[test]
    fn non_string_nested_transform_key_is_error() {
        assert_yaml_error("transforms:\n  '´':\n    1: x\n");
    }

    // [spec:kbdgen:def:layout.transforms+1/test]
    #[test]
    fn non_string_transform_values_are_errors() {
        for value in ["1", "true", "~", "[a, b]"] {
            assert_yaml_error(&format!("transforms:\n  '´':\n    a: {value}\n"));
        }
    }
}
