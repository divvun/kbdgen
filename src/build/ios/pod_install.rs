use std::{ffi::OsString, path::Path, process::Command};

use anyhow::{Context, Result, bail};
use async_trait::async_trait;

use crate::{build::BuildStep, bundle::KbdgenBundle};

use super::REPOSITORY_FOLDER;

pub struct PodInstall;

// [spec:kbdgen:req:ios.build-chain+5]
#[async_trait(?Send)]
impl BuildStep for PodInstall {
    async fn build(&self, _bundle: &KbdgenBundle, output_path: &Path) -> Result<()> {
        let path = output_path.join(REPOSITORY_FOLDER);
        if !path.join("Podfile").exists() {
            tracing::info!("{} has no Podfile; skipping pod install", path.display());
            return Ok(());
        }
        let mut project_directory = OsString::from("--project-directory=");
        project_directory.push(&path);

        tracing::info!("Running pod install in {}", path.display());
        let status = Command::new("pod")
            .args(["install", "--repo-update"])
            .arg(project_directory)
            .stdout(std::io::stderr())
            .status()
            .context("`pod` could not be started; install CocoaPods")?;
        if !status.success() {
            bail!("`pod install` failed with {status}; its output is above");
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // [spec:kbdgen:req:ios.build-chain+5/test]
    #[tokio::test]
    async fn a_template_without_pods_needs_no_install() -> Result<()> {
        async fn install() -> Result<()> {
            let output = tempfile::tempdir()?;
            std::fs::create_dir(output.path().join(REPOSITORY_FOLDER))?;
            let bundle = KbdgenBundle::new_test("test".to_string(), Default::default());
            PodInstall.build(&bundle, output.path()).await
        }
        fn check(installed: Result<()>) -> Result<()> {
            installed.context("a directory without a Podfile")?;
            Ok(())
        }
        check(install().await)
    }
}
