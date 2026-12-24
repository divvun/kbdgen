use std::path::{Path, PathBuf};
use std::process::Command;

use async_trait::async_trait;

use crate::bundle::KbdgenBundle;
use anyhow::Result;

pub mod android;
pub mod chromeos;
pub mod diag;
pub mod ios;
pub mod linux;
pub mod macos;
pub mod migration;
pub mod output;
pub mod windows;

/// The branch of giellakbd-ios and giellakbd-android whose app spells with
/// proofing packages. Older versions of kbdgen clone `main`, whose app reads
/// `.bhfst` spellers.
const TEMPLATE_BRANCH: &str = "proofing-bundles";

// [spec:kbdgen:req:ios.build-chain+6]
// [spec:kbdgen:req:android.dependencies+3]
fn clone_template(url: &str, output_path: &Path, folder: &str) -> Command {
    let mut git = Command::new("git");
    git.args(["clone", "--branch", TEMPLATE_BRANCH, url, folder])
        .current_dir(output_path);
    git
}

// [spec:kbdgen:sem:pipeline.steps+3]
#[async_trait(?Send)]
pub trait BuildSteps {
    fn new(bundle: KbdgenBundle, output_path: PathBuf) -> Self
    where
        Self: Sized;

    fn steps(&self) -> &[Box<dyn BuildStep>];
    fn bundle(&self) -> &KbdgenBundle;
    fn output_path(&self) -> &Path;

    async fn build_full(&self) -> Result<()> {
        for step in self.steps() {
            step.build(self.bundle(), self.output_path()).await?;
        }

        Ok(())
    }
}

#[async_trait(?Send)]
pub trait BuildStep {
    async fn build(&self, bundle: &KbdgenBundle, output_path: &Path) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, ensure};

    use super::*;

    // [spec:kbdgen:req:ios.build-chain+6/test]
    // [spec:kbdgen:req:android.dependencies+3/test]
    #[test]
    fn templates_are_cloned_from_the_proofing_branch() -> Result<()> {
        fn cloned_branch() -> Result<String> {
            let root = tempfile::tempdir()?;
            let git = |args: &[&str]| -> Result<String> {
                let output = Command::new("git")
                    .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
                    .args(["-c", "commit.gpgsign=false"])
                    .args(args)
                    .current_dir(root.path())
                    .output()?;
                ensure!(output.status.success(), "git {args:?}: {output:?}");
                Ok(String::from_utf8(output.stdout)?.trim().to_owned())
            };
            git(&["init", "--quiet", "--initial-branch=main", "template"])?;
            let commit = ["commit", "--quiet", "--allow-empty", "--message=app"];
            git(&[&["-C", "template"], commit.as_slice()].concat())?;
            git(&["-C", "template", "branch", "proofing-bundles"])?;

            let url = root.path().join("template");
            let url = url.to_str().context("the path is not UTF-8")?;
            let clone = clone_template(url, root.path(), "repo").output()?;
            ensure!(clone.status.success(), "{clone:?}");
            git(&["-C", "repo", "branch", "--show-current"])
        }
        fn check(branch: Result<String>) -> Result<()> {
            let branch = branch.context("the template was not cloned")?;
            ensure!(branch == "proofing-bundles", "{branch}");
            Ok(())
        }
        check(cloned_branch())
    }
}
