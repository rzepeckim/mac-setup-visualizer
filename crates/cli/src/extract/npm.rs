use serde::Deserialize;
use shared::{ItemCategory, ItemSource, SoftwareItem};
use std::collections::BTreeMap;

// Shipped with node itself, not installed by the user.
const BUNDLED: &[&str] = &["npm", "corepack"];

#[derive(Deserialize)]
struct NpmLs {
    #[serde(default)]
    dependencies: BTreeMap<String, Package>,
}

#[derive(Deserialize)]
struct Package {
    version: Option<String>,
}

/// Parses `npm ls -g --depth=0 --json`; malformed output yields no items.
pub fn parse(output: &str) -> Vec<SoftwareItem> {
    let Ok(listing) = serde_json::from_str::<NpmLs>(output) else {
        return Vec::new();
    };
    listing
        .dependencies
        .into_iter()
        .filter(|(name, _)| !BUNDLED.contains(&name.as_str()))
        .map(|(name, package)| SoftwareItem {
            name,
            category: ItemCategory::CliTool,
            source: ItemSource::Npm,
            version: package.version,
            install_path: None,
        })
        .collect()
}

pub fn extract() -> Vec<SoftwareItem> {
    // npm exits non-zero on extraneous/missing peers but still prints the tree.
    std::process::Command::new("npm")
        .args(["ls", "-g", "--depth=0", "--json"])
        .output()
        .ok()
        .map(|o| parse(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}
