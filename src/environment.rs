use bevy::prelude::*;

use avian2d::prelude::*;

pub struct EnvironmentPlugin;

impl Plugin for EnvironmentPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_gutters);
    }
}

pub const GUTTER_HEIGHT: f32 = 20.;

#[derive(Component)]
struct Gutter;

fn spawn_gutters(mut commands: Commands, window: Query<&Window>) {
    if let Ok(window) = window.single() {
        let window_width = window.resolution.width();
        let window_height = window.resolution.height();

        let top_gutter_y = window_height / 2. - GUTTER_HEIGHT / 2.;
        debug!("Top gutter y: {}", top_gutter_y);
        let bottom_gutter_y = -window_height / 2. + GUTTER_HEIGHT / 2.;
        debug!("Bottom gutter y: {}", bottom_gutter_y);
        let left_gutter_x = -window_width / 2. + GUTTER_HEIGHT / 2.;
        debug!("Left gutter x: {}", left_gutter_x);
        let right_gutter_x = window_width / 2. - GUTTER_HEIGHT / 2.;
        debug!("Right gutter x: {}", right_gutter_x);

        let shape = Rectangle::from_size(Vec2::new(window_width, GUTTER_HEIGHT));

        let bottom_gutter_sprite = Sprite {
            color: Color::BLACK,
            custom_size: Some(Vec2::new(window_width, GUTTER_HEIGHT)),
            ..default()
        };
        let top_gutter_sprite = Sprite {
            color: Color::BLACK,
            custom_size: Some(Vec2::new(window_width, GUTTER_HEIGHT)),
            ..default()
        };

        commands.spawn((
            Gutter,
            top_gutter_sprite,
            Transform::from_xyz(0., top_gutter_y, 0.),
            Visibility::default(),
            RigidBody::Static,
            Collider::rectangle(shape.size().x, shape.size().y),
        ));
        debug!("Spawning top gutter at y: {}", top_gutter_y);

        commands.spawn((
            Gutter,
            bottom_gutter_sprite,
            Transform::from_xyz(0., bottom_gutter_y, 0.),
            Visibility::default(),
            RigidBody::Static,
            Collider::rectangle(shape.size().x, shape.size().y),
        ));
        debug!("Spawning bottom gutter at y: {}", bottom_gutter_y);
    }
}
