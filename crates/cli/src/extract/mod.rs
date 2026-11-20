pub mod apps;
pub mod brew;
pub mod cargo;
pub mod npm;

use shared::{ItemCategory, ItemSource, SoftwareItem};
use std::collections::{BTreeMap, HashSet};

fn normalize(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Casks also show up as `.app` bundles; keep the cask entry and drop the duplicate.
pub fn dedupe_apps(items: Vec<SoftwareItem>) -> Vec<SoftwareItem> {
    let casks: HashSet<String> = items
        .iter()
        .filter(|i| i.source == ItemSource::Cask)
        .map(|i| normalize(&i.name))
        .collect();
    items
        .into_iter()
        .filter(|i| i.source != ItemSource::App || !casks.contains(&normalize(&i.name)))
        .collect()
}

pub fn counts(items: &[SoftwareItem]) -> BTreeMap<ItemCategory, usize> {
    let mut counts = BTreeMap::new();
    for item in items {
        *counts.entry(item.category).or_insert(0) += 1;
    }
    counts
}

pub fn collect() -> Vec<SoftwareItem> {
    let mut items = brew::formulae();
    items.extend(brew::casks());
    items.extend(npm::extract());
    items.extend(cargo::extract());
    items.extend(apps::extract());
    dedupe_apps(items)
}
