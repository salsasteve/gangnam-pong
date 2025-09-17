use bevy::prelude::*;

use avian2d::prelude::*;

pub struct BallPlugin;

impl Plugin for BallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_ball);
        app.add_systems(Update, maintain_constant_ball_speed);
    }
}

const BALL_RADIUS: f32 = 10.;
const BALL_SPEED: f32 = 500.;

#[derive(Component)]
pub struct Ball;

fn spawn_ball(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    debug!("Spawning ball...");

    let ball: Circle = Circle::new(BALL_RADIUS).into();
    let color = Color::srgb(1., 0., 0.);

    let mesh: Handle<Mesh> = meshes.add(ball);
    let material = materials.add(color);

    commands.spawn((
        Ball,
        RigidBody::Dynamic,
        Collider::circle(BALL_RADIUS),
        CollidingEntities::default(),
        Mesh2d(mesh),
        MeshMaterial2d(material),
        Friction::ZERO.with_combine_rule(CoefficientCombine::Min),
        Mass(1.),
        Restitution::new(1.0).with_combine_rule(CoefficientCombine::Max),
        LinearVelocity(Vec2::new(100.0, -100.0)),
    ));
}

fn maintain_constant_ball_speed(mut query: Query<&mut LinearVelocity, With<Ball>>) {
    if let Ok(mut linear_velocity) = query.single_mut() {
        linear_velocity.0 = linear_velocity.normalize_or_zero() * BALL_SPEED;
    }
}
