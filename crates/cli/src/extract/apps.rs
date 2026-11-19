use serde::Deserialize;
use shared::{ItemCategory, ItemSource, SoftwareItem};
use std::{fs, path::Path};

#[derive(Deserialize)]
struct InfoPlist {
    #[serde(rename = "CFBundleDisplayName")]
    display_name: Option<String>,
    #[serde(rename = "CFBundleName")]
    name: Option<String>,
    #[serde(rename = "CFBundleShortVersionString")]
    version: Option<String>,
}

/// Parses an `Info.plist` (XML or binary). `fallback_name` is the `.app` folder
/// name, used when the plist carries no display name.
pub fn parse_info_plist(bytes: &[u8], fallback_name: &str, path: &str) -> Option<SoftwareItem> {
    let info: InfoPlist = plist::from_bytes(bytes).ok()?;
    let name = info
        .display_name
        .or(info.name)
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| fallback_name.to_string());
    Some(SoftwareItem {
        name,
        category: ItemCategory::GuiApp,
        source: ItemSource::App,
        version: info.version,
        install_path: Some(path.to_string()),
    })
}

fn scan_dir(dir: &Path) -> Vec<SoftwareItem> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "app"))
        .filter_map(|app| {
            let bytes = fs::read(app.join("Contents/Info.plist")).ok()?;
            let fallback = app.file_stem()?.to_string_lossy().into_owned();
            parse_info_plist(&bytes, &fallback, &app.to_string_lossy())
        })
        .collect()
}

pub fn extract() -> Vec<SoftwareItem> {
    let mut items = scan_dir(Path::new("/Applications"));
    if let Some(home) = std::env::var_os("HOME") {
        items.extend(scan_dir(&Path::new(&home).join("Applications")));
    }
    items.sort_by(|a, b| a.name.cmp(&b.name));
    items
}
