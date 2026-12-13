use std::path::Path;

use gpui::TestAppContext;
use settings::KeymapFile;
use workspace::AppState;

// `load_default_keymap` unwraps `KeymapFile::load_asset`, which fails if any binding names an
// action that isn't registered, so a stale binding crashes Zed at startup. Other tests only load
// the current platform's default keymap; this one checks every bundled keymap on every platform,
// which matters when removing crates takes their actions away.
#[gpui::test]
fn test_all_bundled_keymaps_load(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let app_state = AppState::test(cx);
        theme_settings::init(theme::LoadThemes::JustBase, cx);
        client::init(&app_state.client, cx);
        workspace::init(app_state, cx);
        onboarding::init(cx);
    });

    let keymaps_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/keymaps");
    let mut asset_paths = Vec::new();
    collect_keymap_asset_paths(&keymaps_dir, "keymaps", &mut asset_paths);
    asset_paths.sort();
    for expected in [
        "keymaps/default-linux.json",
        "keymaps/default-macos.json",
        "keymaps/vim.json",
    ] {
        assert!(
            asset_paths.iter().any(|path| path == expected),
            "{expected} not found in {}",
            keymaps_dir.display()
        );
    }

    let failures = cx.update(|cx| {
        asset_paths
            .iter()
            .filter_map(|path| {
                KeymapFile::load_asset(path, None, cx)
                    .err()
                    .map(|error| format!("{error:#}"))
            })
            .collect::<Vec<_>>()
    });
    assert!(
        failures.is_empty(),
        "{} bundled keymap(s) failed to load:\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}

fn collect_keymap_asset_paths(dir: &Path, asset_prefix: &str, asset_paths: &mut Vec<String>) {
    let entries =
        std::fs::read_dir(dir).unwrap_or_else(|error| panic!("reading {}: {error}", dir.display()));
    for entry in entries {
        let entry = entry.expect("reading keymaps directory entry");
        let file_name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if path.is_dir() {
            collect_keymap_asset_paths(&path, &format!("{asset_prefix}/{file_name}"), asset_paths);
        } else if file_name.ends_with(".json") {
            asset_paths.push(format!("{asset_prefix}/{file_name}"));
        }
    }
}
