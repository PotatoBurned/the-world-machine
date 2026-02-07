use bevy::{
    input::mouse::{AccumulatedMouseMotion},
    prelude::*,
};
pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera);
        app.add_systems(Update, control_camera);
    }
}

#[derive(Component)]
#[require(Camera3d)]
struct FreeCamera;

//struct TopDownCamera;

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        FreeCamera,
        Camera3d::default(),
        Transform::from_xyz(0.0, 1.0, 0.0).looking_to(Vec3::X, Vec3::Y),
    ));
}

fn control_camera(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mouse_motion: ResMut<AccumulatedMouseMotion>,
    mut query: Query<&mut Transform, With<FreeCamera>>,
) {
    let mut transform = query.single_mut().expect("More than one free camera!!!");
    let current_transform = *transform;

    if keyboard_input.pressed(KeyCode::KeyW) {
        transform.translation += current_transform.forward().as_vec3();
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        transform.translation -= current_transform.forward().as_vec3();
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        transform.translation -= current_transform.right().as_vec3();
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        transform.translation += current_transform.right().as_vec3();
    }
    if keyboard_input.pressed(KeyCode::Space) {
        transform.translation += Vec3::Y;
    }
    if keyboard_input.pressed(KeyCode::ShiftLeft) {
        transform.translation -= Vec3::Y;
    }
    if mouse_motion.delta != Vec2::ZERO {
        transform.rotate_axis(
            Dir3::new(current_transform.down().normalize()).expect("Not valid direction!!"),
            mouse_motion.delta.x / 300.0,
        );
        transform.rotate_axis(
            Dir3::new(current_transform.left().normalize()).expect("Not valid direction!!"),
            mouse_motion.delta.y / 300.0,
        );
    }
}
