#![feature(coverage_attribute)]

mod character;

use bevy::prelude::*;
use crate::character::CharacterServices;

pub struct GameServicePlugin;

impl Plugin for GameServicePlugin {

    #[coverage(off)]
    fn build(&self, app: &mut App) {
        app.add_plugins(CharacterServices);
    }
}