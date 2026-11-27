use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, rotate_car)
        .run();
}

#[derive(Component)]
struct Car;

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
  commands.spawn((
    SceneRoot(asset_server.load("2023_aston_martin_dbx707.glb#Scene0")),

    Transform::from_xyz(0.0, 0.0, 0.0)
        .with_scale(Vec3::splat(100.0)),
        Car,
    ));
    
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-6.0, 2.5, 6.0)
        .looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y)
    ));

    commands.spawn((
        PointLight {
            intensity: 100000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));
}

fn rotate_car(
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Car>>,
) {
    for mut transform in &mut query {
        transform.rotate_y(time.delta_secs() * 0.5);
    }
}
