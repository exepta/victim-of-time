mod init_service;

use bevy::prelude::*;
use crate::character::init_service::CharacterInitService;

pub struct CharacterServices;

impl Plugin for CharacterServices {

    #[coverage(off)]
    fn build(&self, app: &mut App) {
        app.add_plugins(CharacterInitService);
    }
}