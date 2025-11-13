pub mod character_io;

use bevy::prelude::*;
use crate::system::io::character_io::CharacterScan;

pub struct IoAppModule;

impl Plugin for IoAppModule {
    
    #[coverage(off)]
    fn build(&self, app: &mut App) {
        app.init_resource::<CharacterScan>();
    }
}