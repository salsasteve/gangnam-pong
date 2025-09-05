use bevy::prelude::*;

pub struct CommonPlugin;

impl Plugin for CommonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, project_positions);
    }
}

// Movable entities will have a position
#[derive(Component, Default, Deref, DerefMut)]
pub struct Position(pub Vec2);

// Entities with velocity move over time
#[derive(Component, Default, Deref, DerefMut)]
pub struct Velocity(pub Vec2);

// Entities with a shape have a size
#[derive(Component, Default, Deref, DerefMut)]
pub struct Shape(pub Vec2);

fn project_positions(
    // Give me all transforms and positions from entities
    // that contain both
    mut positionables: Query<(&mut Transform, &Position)>,
) {
    // Our position is `Vec2` but a translation is `Vec3`
    // so we extend our `Vec2` into one by adding a `z`
    // value of 0
    for (mut transform, position) in &mut positionables {
        transform.translation = position.0.extend(0.);
    }
}
