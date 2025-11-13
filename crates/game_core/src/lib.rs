#![feature(coverage_attribute)]

pub mod system;
pub mod utils;
pub mod entities;

use bevy::prelude::*;
use crate::system::debug::debug_info::DebugInfoModule;
use crate::system::SystemModule;

pub struct GameCorePlugin;

impl Plugin for GameCorePlugin {

    #[coverage(off)]
    fn build(&self, app: &mut App) {
        app.add_plugins((SystemModule, DebugInfoModule));
    }
}