use std::path::Path;

use anyhow::{Context, Result};
use async_trait::async_trait;

use crate::{
    build::{BuildStep, TEMPLATE_BRANCH, clone_template},
    bundle::KbdgenBundle,
};

use super::{REPOSITORY_FOLDER, ensure_success};

const REPOSITORY_URL: &str = "https://github.com/divvun/giellakbd-ios.git";

pub struct CloneGiellaKbd;

// [spec:kbdgen:req:ios.build-chain+6]
#[async_trait(?Send)]
impl BuildStep for CloneGiellaKbd {
    async fn build(&self, _bundle: &KbdgenBundle, output_path: &Path) -> Result<()> {
        tracing::info!(
            "Cloning {REPOSITORY_URL} at {TEMPLATE_BRANCH} into {}",
            output_path.join(REPOSITORY_FOLDER).display()
        );
        let output = clone_template(REPOSITORY_URL, output_path, REPOSITORY_FOLDER)
            .output()
            .context("`git` could not be started")?;
        ensure_success(&format!("git clone {REPOSITORY_URL}"), &output)
    }
}
