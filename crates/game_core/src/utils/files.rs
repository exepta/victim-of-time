use std::path::{Path, PathBuf};
use bevy::prelude::*;
use crate::system::io::character_io::CharacterScan;

pub fn get_program_root(scan: &mut ResMut<CharacterScan>) -> PathBuf {
    let mut root = match std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        Some(path) => path,
        None => {
            let msg = "Failed to resolve program root via current_exe()".to_string();
            error!("{}", msg);
            scan.errors.push(msg);
            return PathBuf::new();
        }
    };

    for _ in 0..5 {
        let has_assets = root.join("assets").exists();
        let has_cargo = root.join("Cargo.toml").exists();

        if has_assets || has_cargo {
            return root;
        }

        if let Some(parent) = root.parent() {
            root = parent.to_path_buf();
        } else {
            break;
        }
    }

    let msg = format!(
        "Could not locate project root from {:?}. Expected to find 'assets/' or 'Cargo.toml'.",
        root
    );
    error!("{}", msg);
    scan.errors.push(msg);

    root
}