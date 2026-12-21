use std::{
    collections::HashMap,
    path::Path,
    process::{Command, Stdio},
    sync::Arc,
};

use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;

use crate::{
    build::{
        BuildStep,
        ios::{IosProjectExt, ensure_success, ios_target, keyboard_name, pbxproj::Pbxproj},
    },
    bundle::{KbdgenBundle, target::iOS},
};

const REPOSITORY: &str = "repo";

const FASTLANE_JOBS: usize = 12;

pub struct BuildXcarchive;

/// What `xcodebuild` builds: the workspace, which `pod install` writes, or
/// the project itself when the app takes every dependency as a Swift
/// package.
// [spec:kbdgen:req:ios.build-chain+5]
fn build_container(repository_path: &Path) -> [&'static str; 2] {
    if repository_path.join("GiellaKeyboard.xcworkspace").exists() {
        ["-workspace", "GiellaKeyboard.xcworkspace"]
    } else {
        ["-project", "GiellaKeyboard.xcodeproj"]
    }
}

fn xcodebuild_archive(repository_path: &Path, archive_path: &Path, team_id: &str) -> Result<()> {
    tracing::info!("Archiving {}", archive_path.display());
    let mut xcodebuild = Command::new("xcodebuild")
        .current_dir(repository_path)
        .args(["archive", "-archivePath"])
        .arg(archive_path)
        .args(build_container(repository_path))
        .args([
            "-configuration",
            "Release",
            "-scheme",
            "HostingApp",
            "-destination",
            "generic/platform=iOS",
        ])
        .arg("-jobs")
        .arg(num_cpus::get().to_string())
        .arg(format!("DEVELOPMENT_TEAM={team_id}"))
        .stdout(Stdio::piped())
        .spawn()
        .context("`xcodebuild` could not be started; install Xcode")?;
    let log = xcodebuild
        .stdout
        .take()
        .expect("xcodebuild's stdout is piped");

    // Every streamed tool writes to stderr, keeping kbdgen's stdout for
    // results (`ios.build-chain`).
    let beautified = Command::new("xcbeautify")
        .stdin(log)
        .stdout(std::io::stderr())
        .status();
    let status = xcodebuild.wait().context("wait for `xcodebuild archive`")?;
    let beautified = beautified
        .context("`xcbeautify` could not be started; install it with `brew install xcbeautify`")?;
    if !status.success() {
        bail!("`xcodebuild archive` failed with {status}; its log is above");
    }
    if !beautified.success() {
        bail!("`xcbeautify` failed with {beautified}");
    }
    Ok(())
}

fn xcodebuild_export_ipa(
    repository_path: &Path,
    archive_path: &Path,
    ipa_path: &Path,
    plist_path: &Path,
) -> Result<()> {
    tracing::info!("Exporting {}", ipa_path.display());
    let status = Command::new("xcodebuild")
        .current_dir(repository_path)
        .args(["-exportArchive", "-archivePath"])
        .arg(archive_path)
        .arg("-exportPath")
        .arg(ipa_path)
        .arg("-exportOptionsPlist")
        .arg(plist_path)
        .stdout(std::io::stderr())
        .status()
        .context("`xcodebuild` could not be started; install Xcode")?;
    if !status.success() {
        bail!("`xcodebuild -exportArchive` failed with {status}; its log is above");
    }
    Ok(())
}

// [spec:kbdgen:req:ios.build-chain+5]
#[async_trait(?Send)]
impl BuildStep for BuildXcarchive {
    async fn build(&self, bundle: &KbdgenBundle, output_path: &Path) -> Result<()> {
        let target = ios_target(bundle)?;
        let team_id = target
            .team_id
            .as_deref()
            .context("targets/ios.yaml has no teamId")?;
        let repository_path = output_path.join(REPOSITORY);

        let archive_path = output_path.join(format!("{}.xcarchive", target.package_id));
        let ipa_path = output_path.join("ipa");
        let plist_path = repository_path.join("opts.plist");

        xcodebuild_archive(&repository_path, &archive_path, team_id)?;
        xcodebuild_export_ipa(&repository_path, &archive_path, &ipa_path, &plist_path)
    }
}

pub fn fastlane_env(ios_target: &iOS) -> HashMap<&'static str, String> {
    [
        ("MATCH_GIT_URL", &ios_target.match_git_url),
        ("MATCH_PASSWORD", &ios_target.match_password),
        ("FASTLANE_USER", &ios_target.fastlane_user),
        ("PRODUCE_USERNAME", &ios_target.fastlane_user),
        ("FASTLANE_PASSWORD", &ios_target.fastlane_password),
        ("APP_STORE_KEY_JSON", &ios_target.app_store_key_json),
    ]
    .into_iter()
    .filter_map(|(name, value)| Some((name, value.clone()?)))
    .collect()
}

pub async fn fastlane(
    dir: &Path,
    env: &HashMap<&'static str, String>,
    args: &[&str],
) -> Result<()> {
    let command = format!("fastlane {}", args.join(" "));
    tracing::debug!("Running {command}");
    let output = tokio::process::Command::new("fastlane")
        .current_dir(dir)
        .envs(env)
        .args(args)
        .output()
        .await
        .context("`fastlane` could not be started; install it with `brew install fastlane`")?;
    tracing::trace!(
        "Output of {command}:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    ensure_success(&command, &output)
}

pub struct FastlaneProvisioning;

#[derive(Debug, Clone, Serialize)]
struct Plist {
    #[serde(rename = "teamID")]
    team_id: String,
    method: String,
    #[serde(rename = "provisioningProfiles")]
    provisioning_profiles: IndexMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
struct ProvisioningProfile {
    #[serde(rename = "UUID")]
    uuid: String,
    #[serde(rename = "Name")]
    name: String,
}

async fn load_provisioning_profile(
    repository_path: &Path,
    id: &str,
) -> Result<ProvisioningProfile> {
    let profile = format!("{id}.mobileprovision");
    let output = tokio::process::Command::new("security")
        .args(["cms", "-D", "-i", &profile])
        .current_dir(repository_path)
        .output()
        .await
        .context("`security` could not be started")?;
    ensure_success(&format!("security cms -D -i {profile}"), &output)?;
    plist::from_bytes(&output.stdout).with_context(|| format!("parse {profile}"))
}

/// Signs `target_name` with `code_sign_id` and `profile`. The identity has
/// to be set here, on each target: as an `xcodebuild` argument it would also
/// apply to the targets of Swift packages, which are signed automatically,
/// and Xcode refuses to archive a package's resource bundle given both.
// [spec:kbdgen:req:ios.build-chain+5]
fn set_signing(
    pbxproj: &mut Pbxproj,
    target_name: &str,
    code_sign_id: &str,
    profile: &ProvisioningProfile,
) -> Result<()> {
    for (key, value) in [
        ("CODE_SIGN_IDENTITY", code_sign_id),
        ("CODE_SIGN_IDENTITY[sdk=iphoneos*]", code_sign_id),
        ("PROVISIONING_PROFILE", &profile.uuid),
        ("PROVISIONING_PROFILE_SPECIFIER", &profile.name),
    ] {
        pbxproj.set_build_setting(target_name, key, value)?;
    }
    Ok(())
}

// [spec:kbdgen:req:ios.build-chain+5]
async fn embed_profiles(
    bundle: &KbdgenBundle,
    target: &iOS,
    team_id: &str,
    code_sign_id: &str,
    repository_path: &Path,
) -> Result<()> {
    let pbxproj_path = repository_path.join("GiellaKeyboard.xcodeproj/project.pbxproj");
    let mut pbxproj = Pbxproj::from_path(&pbxproj_path)?;

    let mut plist = Plist {
        team_id: team_id.to_string(),
        method: "app-store".to_string(),
        provisioning_profiles: Default::default(),
    };

    for id in bundle.all_pkg_ids()? {
        let target_name = if id == target.package_id {
            "HostingApp"
        } else {
            keyboard_name(&id)
        };
        let profile = load_provisioning_profile(repository_path, &id).await?;
        tracing::debug!("Using profile {} ({}) for {id}", profile.name, profile.uuid);

        set_signing(&mut pbxproj, target_name, code_sign_id, &profile)?;
        plist.provisioning_profiles.insert(id, profile.uuid);
    }

    tracing::debug!("Writing {}", pbxproj_path.display());
    std::fs::write(&pbxproj_path, pbxproj.to_pbxproj_string())
        .with_context(|| format!("write {}", pbxproj_path.display()))?;
    let opts_path = repository_path.join("opts.plist");
    tracing::debug!("Writing {}", opts_path.display());
    plist::to_file_xml(&opts_path, &plist).with_context(|| format!("write {}", opts_path.display()))
}

// [spec:kbdgen:req:ios.build-chain+5]
#[async_trait(?Send)]
impl BuildStep for FastlaneProvisioning {
    async fn build(&self, bundle: &KbdgenBundle, output_path: &Path) -> Result<()> {
        let target = ios_target(bundle)?;
        let api_key_path = target
            .app_store_key_json
            .as_deref()
            .context("targets/ios.yaml has no appStoreKeyJson")?;
        let team_id = target
            .team_id
            .as_deref()
            .context("targets/ios.yaml has no teamId")?;
        let code_sign_id = target
            .code_sign_id
            .as_deref()
            .context("targets/ios.yaml has no codeSignId")?;
        let repository_path = output_path.join(REPOSITORY);
        let ids = bundle.all_pkg_ids()?;

        let env = fastlane_env(target);
        tracing::trace!(
            "Fastlane environment sets {}",
            env.keys().copied().collect::<Vec<_>>().join(", ")
        );

        tracing::info!(
            "Downloading signing certificates and provisioning profiles for {} package ids",
            ids.len()
        );
        tracing::debug!("Package ids: {}", ids.join(", "));

        download_profiles(&repository_path, &env, &ids, team_id, api_key_path).await?;

        tracing::info!("Downloaded all signing certificates and provisioning profiles");
        embed_profiles(bundle, target, team_id, code_sign_id, &repository_path).await
    }
}

// [spec:kbdgen:req:ios.build-chain+5]
async fn download_profiles(
    repository_path: &Path,
    env: &HashMap<&'static str, String>,
    ids: &[String],
    team_id: &str,
    api_key_path: &str,
) -> Result<()> {
    let api_key_arg = format!("--api_key_path={api_key_path}");
    fastlane(
        repository_path,
        env,
        &[
            "match",
            "appstore",
            &format!("--app_identifier={}", ids.join(",")),
            &api_key_arg,
        ],
    )
    .await?;

    let runs = ids.iter().map(|id| {
        [
            "sigh",
            "-a",
            id,
            "-b",
            team_id,
            "-z",
            "-q",
            &format!("{id}.mobileprovision"),
            &api_key_arg,
        ]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>()
    });

    let jobs = Arc::new(Semaphore::new(FASTLANE_JOBS));
    let tasks: Vec<_> = runs
        .map(|args| {
            let jobs = jobs.clone();
            let repository_path = repository_path.to_path_buf();
            let env = env.clone();
            tokio::spawn(async move {
                let _job = jobs
                    .acquire_owned()
                    .await
                    .expect("the semaphore is never closed");
                let args: Vec<&str> = args.iter().map(String::as_str).collect();
                fastlane(&repository_path, &env, &args).await
            })
        })
        .collect();
    for task in tasks {
        task.await.context("a fastlane task panicked")??;
    }

    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use std::{fs, os::unix::fs::PermissionsExt};

    use anyhow::ensure;

    use super::*;
    use crate::build::ios::pbxproj::Object;

    fn fake_fastlane() -> (tempfile::TempDir, HashMap<&'static str, String>) {
        let dir = tempfile::Builder::new()
            .prefix("kbdgen signing ")
            .tempdir()
            .unwrap();
        let executable = dir.path().join("fastlane");
        fs::write(
            &executable,
            r#"#!/bin/sh
case "$1" in
  match)
    printf 'match\n' >> match-runs
    printf '%s\n' "$@" > match.args
    if [ "${FAIL_MATCH:-}" = 1 ]; then
      printf 'fatal: repository connection reset\n'
      printf '[!] Error cloning certificates repo\n' >&2
      exit 1
    fi
    : > match.complete
    ;;
  sigh)
    [ -f match.complete ] || exit 9
    printf '%s\n' "$@" > "$3.args"
    if [ "${FAIL_SIGH:-}" = 1 ]; then
      printf 'profile download failed\n' >&2
      exit 1
    fi
    ;;
  *) exit 10 ;;
esac
"#,
        )
        .unwrap();
        fs::set_permissions(executable, fs::Permissions::from_mode(0o755)).unwrap();
        let env = HashMap::from([("PATH", dir.path().to_str().unwrap().to_owned())]);
        (dir, env)
    }

    // [spec:kbdgen:req:ios.build-chain+5/test]
    #[test]
    fn the_project_is_archived_without_a_workspace() -> Result<()> {
        struct Containers {
            without_workspace: [&'static str; 2],
            with_workspace: [&'static str; 2],
        }
        fn choose() -> Containers {
            let repository = tempfile::tempdir().unwrap();
            let without_workspace = build_container(repository.path());
            fs::create_dir(repository.path().join("GiellaKeyboard.xcworkspace")).unwrap();
            Containers {
                without_workspace,
                with_workspace: build_container(repository.path()),
            }
        }
        fn check(
            Containers {
                without_workspace,
                with_workspace,
            }: Containers,
        ) -> Result<()> {
            ensure!(
                without_workspace == ["-project", "GiellaKeyboard.xcodeproj"],
                "{without_workspace:?}"
            );
            ensure!(
                with_workspace == ["-workspace", "GiellaKeyboard.xcworkspace"],
                "{with_workspace:?}"
            );
            Ok(())
        }
        check(choose())
    }

    // [spec:kbdgen:req:ios.build-chain+5/test]
    #[test]
    fn signing_is_set_on_the_target() -> Result<()> {
        fn signed_settings() -> Vec<(String, String)> {
            let mut pbxproj: Pbxproj = serde_json::from_value(serde_json::json!({
                "archiveVersion": "1",
                "objectVersion": "54",
                "classes": {},
                "rootObject": "P",
                "objects": {
                    "T": {
                        "isa": "PBXNativeTarget",
                        "name": "se",
                        "productName": "Keyboard",
                        "buildConfigurationList": "L",
                        "buildPhases": [],
                        "buildRules": [],
                        "dependencies": [],
                    },
                    "L": {
                        "isa": "XCConfigurationList",
                        "buildConfigurations": ["C"],
                        "defaultConfigurationIsVisible": "0",
                        "defaultConfigurationName": "Release",
                    },
                    "C": {
                        "isa": "XCBuildConfiguration",
                        "name": "Release",
                        "buildSettings": {
                            "CODE_SIGN_IDENTITY": "Apple Development",
                            "CODE_SIGN_IDENTITY[sdk=iphoneos*]": "iPhone Developer",
                            "CODE_SIGN_STYLE": "Manual",
                        },
                    },
                },
            }))
            .unwrap();
            let profile = ProvisioningProfile {
                uuid: "0-1".to_string(),
                name: "match AppStore se".to_string(),
            };
            set_signing(&mut pbxproj, "se", "Apple Distribution: X", &profile).unwrap();
            pbxproj
                .objects
                .into_values()
                .find_map(|object| match object {
                    Object::BuildConfiguration(configuration) => Some(configuration.build_settings),
                    _ => None,
                })
                .unwrap()
                .into_iter()
                .map(|(key, value)| (key, value.as_str().unwrap().to_string()))
                .collect()
        }
        fn check(settings: Vec<(String, String)>) -> Result<()> {
            let expected = [
                ("CODE_SIGN_IDENTITY", "Apple Distribution: X"),
                ("CODE_SIGN_IDENTITY[sdk=iphoneos*]", "Apple Distribution: X"),
                ("CODE_SIGN_STYLE", "Manual"),
                ("PROVISIONING_PROFILE", "0-1"),
                ("PROVISIONING_PROFILE_SPECIFIER", "match AppStore se"),
            ];
            ensure!(
                settings == expected.map(|(key, value)| (key.into(), value.into())),
                "{settings:?}"
            );
            Ok(())
        }
        check(signed_settings())
    }

    // [spec:kbdgen:req:ios.build-chain+5/test]
    #[tokio::test]
    async fn match_fetches_all_ids_once_before_profile_downloads() {
        let (dir, env) = fake_fastlane();
        let ids: Vec<_> = (0..41)
            .map(|i| format!("com.example.keyboard{i}"))
            .collect();
        download_profiles(dir.path(), &env, &ids, "TEAM", "key with spaces.json")
            .await
            .unwrap();

        assert_eq!(
            fs::read_to_string(dir.path().join("match-runs")).unwrap(),
            "match\n"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("match.args")).unwrap(),
            format!(
                "match\nappstore\n--app_identifier={}\n--api_key_path=key with spaces.json\n",
                ids.join(",")
            )
        );
        for id in ids {
            assert_eq!(
                fs::read_to_string(dir.path().join(format!("{id}.args"))).unwrap(),
                format!(
                    "sigh\n-a\n{id}\n-b\nTEAM\n-z\n-q\n{id}.mobileprovision\n--api_key_path=key with spaces.json\n"
                )
            );
        }
    }

    // [spec:kbdgen:req:ios.build-chain+5/test]
    #[tokio::test]
    async fn failed_match_reports_both_streams_and_starts_no_profile_downloads() {
        let (dir, mut env) = fake_fastlane();
        env.insert("FAIL_MATCH", "1".into());
        let ids = vec![
            "com.example.keyboard".into(),
            "com.example.keyboard.se".into(),
        ];
        let error = download_profiles(dir.path(), &env, &ids, "TEAM", "key.json")
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("fastlane match appstore"), "{error}");
        assert!(
            error.contains("stdout:\nfatal: repository connection reset"),
            "{error}"
        );
        assert!(
            error.contains("stderr:\n[!] Error cloning certificates repo"),
            "{error}"
        );
        for id in ids {
            assert!(!dir.path().join(format!("{id}.args")).exists());
        }
    }

    // [spec:kbdgen:req:ios.build-chain+5/test]
    #[tokio::test]
    async fn failed_profile_download_fails_provisioning() {
        let (dir, mut env) = fake_fastlane();
        env.insert("FAIL_SIGH", "1".into());
        let error = download_profiles(
            dir.path(),
            &env,
            &["com.example.keyboard".into()],
            "TEAM",
            "key.json",
        )
        .await
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("fastlane sigh -a com.example.keyboard"),
            "{error}"
        );
        assert!(
            error.contains("stderr:\nprofile download failed"),
            "{error}"
        );
    }
}
