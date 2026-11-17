use crate::process::run;
use shared::{ItemCategory, ItemSource, SoftwareItem};

const LANGUAGES: &[&str] = &[
    "node", "python", "rust", "go", "ruby", "openjdk", "php", "perl", "lua", "elixir", "erlang",
    "deno", "bun", "swift", "kotlin", "scala", "zig", "dart",
];

fn classify_formula(name: &str) -> ItemCategory {
    let base = name.split('@').next().unwrap_or(name);
    if LANGUAGES.contains(&base) {
        ItemCategory::Language
    } else {
        ItemCategory::CliTool
    }
}

/// Parses `brew list --versions` output: `name 1.2.3 [older versions...]`.
fn parse_versions(output: &str) -> Vec<(String, Option<String>)> {
    output
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let name = parts.next()?.to_string();
            Some((name, parts.last().map(String::from)))
        })
        .collect()
}

pub fn parse_formulae(output: &str) -> Vec<SoftwareItem> {
    parse_versions(output)
        .into_iter()
        .map(|(name, version)| SoftwareItem {
            category: classify_formula(&name),
            source: ItemSource::Brew,
            name,
            version,
            install_path: None,
        })
        .collect()
}

pub fn parse_casks(output: &str) -> Vec<SoftwareItem> {
    parse_versions(output)
        .into_iter()
        .map(|(name, version)| SoftwareItem {
            category: ItemCategory::GuiApp,
            source: ItemSource::Cask,
            name,
            version,
            install_path: None,
        })
        .collect()
}

pub fn formulae() -> Vec<SoftwareItem> {
    run("brew", &["list", "--formula", "--versions"])
        .map(|o| parse_formulae(&o))
        .unwrap_or_default()
}

pub fn casks() -> Vec<SoftwareItem> {
    run("brew", &["list", "--cask", "--versions"])
        .map(|o| parse_casks(&o))
        .unwrap_or_default()
}
