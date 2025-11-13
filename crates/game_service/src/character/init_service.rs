use std::fs;
use std::path::PathBuf;
use bevy::prelude::*;
use game_core::system::io::character_io::{CharacterDirInfo, CharacterScan};
use game_core::system::states::AppState;
use game_core::utils::files::get_program_root;

pub struct CharacterInitService;

impl Plugin for CharacterInitService {

    #[coverage(off)]
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::AppInit), scan_character_assets);
    }
}

fn scan_character_assets(mut scan: ResMut<CharacterScan>) {
    let path = get_program_root(&mut scan);
    let characters_dir = path.join("assets").join("models").join("characters");

    if !characters_dir.exists() {
        let msg = format!(
            "Characters directory not found: {}",
            characters_dir.display()
        );
        error!("{}", msg);
        scan.errors.push(msg);
        return;
    }

    if !characters_dir.is_dir() {
        let msg = format!(
            "Path exists but is not a directory: {}",
            characters_dir.display()
        );
        error!("{}", msg);
        scan.errors.push(msg);
        return;
    }

    let read_dir = match fs::read_dir(&characters_dir) {
        Ok(rd) => rd,
        Err(e) => {
            let msg = format!(
                "Failed to read directory {}: {}",
                characters_dir.display(),
                e
            );
            error!("{}", msg);
            scan.errors.push(msg);
            return;
        }
    };

    for entry in read_dir.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let Some(dir_name_os) = path.file_name() else {
            continue;
        };
        let name = dir_name_os.to_string_lossy().to_string();

        let data_json_path = path.join("data.json");
        let data_json = if data_json_path.is_file() {
            Some(data_json_path)
        } else {
            None
        };

        let mut glb_path: Option<PathBuf> = None;
        if let Ok(dir_iter) = fs::read_dir(&path) {
            for f in dir_iter.flatten() {
                let p = f.path();
                if p.is_file() && p.extension().map(|e| e == "glb").unwrap_or(false) {
                    glb_path = Some(p);
                    break;
                }
            }
        }

        if data_json.is_none() {
            let msg = format!(
                "Missing data.json in character folder: {}",
                path.display()
            );
            error!("{}", msg);
            scan.errors.push(msg);
        }
        if glb_path.is_none() {
            let msg = format!(
                "Missing .glb file in character folder: {}",
                path.display()
            );
            error!("{}", msg);
            scan.errors.push(msg);
        }

        scan.characters.push(CharacterDirInfo {
            name,
            dir: path,
            data_json,
            glb_path,
        });
    }

    debug!(
        "Character scan complete: {} folders, {} errors",
        scan.characters.len(),
        scan.errors.len()
    );
    if !scan.errors.is_empty() {
        debug!("Character scan errors:\n- {}", scan.errors.join("\n- "));
    }
}