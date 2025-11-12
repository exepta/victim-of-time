use bevy::prelude::*;

pub struct GameWorldCameraPlugin;

impl Plugin for GameWorldCameraPlugin {
    #[coverage(off)]
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_dummy);
    }
}

fn create_dummy(mut commands: Commands) {
    commands.spawn(Camera3d::default());
}