use msv::{
    extract::{apps, brew, cargo, counts, dedupe_apps, npm},
    hardware,
};
use shared::{ItemCategory, ItemSource};
use std::{fs, path::PathBuf};

fn fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    fs::read_to_string(path).unwrap()
}

#[test]
fn brew_formulae_use_latest_version_and_classify_languages() {
    let items = brew::parse_formulae(&fixture("brew_versions.txt"));
    assert_eq!(items.len(), 7);

    let git = items.iter().find(|i| i.name == "git").unwrap();
    assert_eq!(git.version.as_deref(), Some("2.46.0"));
    assert_eq!(git.category, ItemCategory::CliTool);
    assert_eq!(git.source, ItemSource::Brew);

    let language_names: Vec<_> = items
        .iter()
        .filter(|i| i.category == ItemCategory::Language)
        .map(|i| i.name.as_str())
        .collect();
    assert_eq!(language_names, ["node", "python@3.12", "rust"]);
}

#[test]
fn brew_casks_are_gui_apps() {
    let items = brew::parse_casks(&fixture("cask_versions.txt"));
    assert_eq!(items.len(), 2);
    assert!(items
        .iter()
        .all(|i| i.category == ItemCategory::GuiApp && i.source == ItemSource::Cask));
}

#[test]
fn npm_skips_bundled_packages() {
    let items = npm::parse(&fixture("npm_ls.json"));
    let names: Vec<_> = items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["pnpm", "typescript"]);
    assert_eq!(items[1].version.as_deref(), Some("5.7.2"));
    assert!(items.iter().all(|i| i.source == ItemSource::Npm));
}

#[test]
fn npm_ignores_malformed_output() {
    assert!(npm::parse("not json").is_empty());
    assert!(npm::parse("{}").is_empty());
}

#[test]
fn cargo_list_ignores_binaries_and_path_suffix() {
    let items = cargo::parse(&fixture("cargo_list.txt"));
    let parsed: Vec<_> = items
        .iter()
        .map(|i| (i.name.as_str(), i.version.as_deref().unwrap()))
        .collect();
    assert_eq!(
        parsed,
        [
            ("cargo-edit", "0.13.0"),
            ("ripgrep", "14.1.1"),
            ("sqlx-cli", "0.8.2")
        ]
    );
}

#[test]
fn info_plist_prefers_display_name() {
    let bytes = fixture("Info.plist");
    let item = apps::parse_info_plist(
        bytes.as_bytes(),
        "Visual Studio Code",
        "/Applications/Visual Studio Code.app",
    )
    .unwrap();
    assert_eq!(item.name, "Visual Studio Code");
    assert_eq!(item.version.as_deref(), Some("1.95.3"));
    assert_eq!(item.category, ItemCategory::GuiApp);
    assert_eq!(item.source, ItemSource::App);
    assert_eq!(
        item.install_path.as_deref(),
        Some("/Applications/Visual Studio Code.app")
    );
}

#[test]
fn info_plist_falls_back_to_folder_name() {
    let xml = r#"<?xml version="1.0"?><plist version="1.0"><dict>
        <key>CFBundleShortVersionString</key><string>2.0</string></dict></plist>"#;
    let item = apps::parse_info_plist(xml.as_bytes(), "Tool", "/Applications/Tool.app").unwrap();
    assert_eq!(item.name, "Tool");
    assert!(apps::parse_info_plist(b"garbage", "Tool", "/x").is_none());
}

#[test]
fn app_duplicating_a_cask_is_dropped() {
    let mut items = brew::parse_casks(&fixture("cask_versions.txt"));
    let plist = fixture("Info.plist");
    items.push(apps::parse_info_plist(plist.as_bytes(), "Code", "/Applications/Code.app").unwrap());
    items.push(
        apps::parse_info_plist(plist.as_bytes(), "Code", "/Applications/Code.app")
            .map(|mut i| {
                i.name = "Preview".into();
                i
            })
            .unwrap(),
    );

    let deduped = dedupe_apps(items);
    let apps: Vec<_> = deduped
        .iter()
        .filter(|i| i.source == ItemSource::App)
        .map(|i| i.name.as_str())
        .collect();
    assert_eq!(apps, ["Preview"]);
    assert_eq!(deduped.len(), 3);
}

#[test]
fn counts_group_by_category() {
    let mut items = brew::parse_formulae(&fixture("brew_versions.txt"));
    items.extend(brew::parse_casks(&fixture("cask_versions.txt")));
    let counts = counts(&items);
    assert_eq!(counts[&ItemCategory::CliTool], 4);
    assert_eq!(counts[&ItemCategory::Language], 3);
    assert_eq!(counts[&ItemCategory::GuiApp], 2);
}

#[test]
fn hardware_parsers() {
    assert_eq!(hardware::parse_ram_gb("17179869184\n"), Some(16));
    assert_eq!(hardware::parse_ram_gb("abc"), None);
    assert_eq!(
        hardware::parse_os_version("15.1\n").as_deref(),
        Some("macOS 15.1")
    );
    assert_eq!(hardware::parse_os_version("  "), None);
    assert_eq!(
        hardware::parse_chip("Apple M3 Pro\n").as_deref(),
        Some("Apple M3 Pro")
    );
}
