pub mod v_ram_sys;
pub mod config;
pub mod states;
pub mod debug;
pub mod io;

use bevy::prelude::*;
use crate::system::io::IoAppModule;

pub struct SystemModule;

impl Plugin for SystemModule {
    
    #[coverage(off)]
    fn build(&self, app: &mut App) {
        app.add_plugins(IoAppModule);
    }
}