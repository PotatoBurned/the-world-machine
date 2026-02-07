use bevy::prelude::*;

mod camera;
mod scenes;

pub struct RenderingPlugin;
impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(camera::CameraPlugin);
        app.add_plugins(scenes::ScenesPlugin);
    }
}
