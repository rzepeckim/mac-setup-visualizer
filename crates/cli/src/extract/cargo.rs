use crate::process::run;
use shared::{ItemCategory, ItemSource, SoftwareItem};

/// Parses `cargo install --list`: crate headers are unindented (`name v1.2.3:`),
/// the binaries below them are indented and ignored.
pub fn parse(output: &str) -> Vec<SoftwareItem> {
    output
        .lines()
        .filter(|line| !line.starts_with(char::is_whitespace))
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let name = parts.next()?.to_string();
            let version = parts
                .next()?
                .trim_end_matches(':')
                .trim_start_matches('v')
                .to_string();
            Some(SoftwareItem {
                name,
                category: ItemCategory::CliTool,
                source: ItemSource::Cargo,
                version: Some(version),
                install_path: None,
            })
        })
        .collect()
}

pub fn extract() -> Vec<SoftwareItem> {
    run("cargo", &["install", "--list"])
        .map(|o| parse(&o))
        .unwrap_or_default()
}
