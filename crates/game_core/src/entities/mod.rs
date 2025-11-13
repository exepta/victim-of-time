pub mod camera;
pub mod character;
mod enemies;

use bevy::prelude::*;
use serde::Deserialize;

#[derive(Reflect, Deserialize, Debug, Default, Clone)]
pub struct Entity {
    #[serde(alias = "localizedName")]
    pub localized_name: String,
    pub name: String
}
