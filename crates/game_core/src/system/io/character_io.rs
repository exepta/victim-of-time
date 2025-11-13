use std::path::PathBuf;
use bevy::prelude::*;

#[derive(Debug, Clone)]
pub struct CharacterDirInfo {
    /// Folder name (last path segment).
    pub name: String,
    /// Absolute path to the character directory.
    pub dir: PathBuf,
    /// Path to data.json if found.
    pub data_json: Option<PathBuf>,
    /// Path to the first .glb file found (top-level in the character dir).
    pub glb_path: Option<PathBuf>,
}

#[derive(Resource, Default)]
pub struct CharacterScan {
    pub characters: Vec<CharacterDirInfo>,
    pub errors: Vec<String>,
}