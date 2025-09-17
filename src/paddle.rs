use avian2d::{math::Scalar, prelude::*};
use bevy::prelude::*;

use crate::ball::Ball;

pub struct PaddlePlugin;

impl Plugin for PaddlePlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<MovementAction>();
        app.add_systems(Startup, spawn_paddles);
        app.add_systems(Update, (keyboard_input, movement, ai_movement));
    }
}

#[derive(Component)]
struct Paddle;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Ai;

const PADDLE_SPEED: f32 = 500.;
const PADDLE_WIDTH: f32 = 10.;
const PADDLE_HEIGHT: f32 = 50.;

fn spawn_paddles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window: Query<&Window>,
) {
    debug!("Spawning paddles...");

    if let Ok(window) = window.single() {
        let window_width = window.resolution.width();
        let padding = 50.;
        let right_paddle_x = window_width / 2. - padding;
        let left_paddle_x = -window_width / 2. + padding;

        let shape = Rectangle::new(PADDLE_WIDTH, PADDLE_HEIGHT);

        let mesh = meshes.add(shape);
        let player_color = materials.add(Color::srgb(0., 1., 0.));
        let ai_color = materials.add(Color::srgb(0., 0., 1.));

        commands.spawn((
            Player,
            Paddle,
            RigidBody::Dynamic,
            LockedAxes::ROTATION_LOCKED.lock_translation_x(),
            Collider::rectangle(PADDLE_WIDTH, PADDLE_HEIGHT),
            Mesh2d(mesh.clone()),
            MeshMaterial2d(player_color.clone()),
            Friction::ZERO.with_combine_rule(CoefficientCombine::Min),
            Mass(1000.),
            Transform::from_xyz(right_paddle_x, 0., 0.),
            LinearVelocity(Vec2::ZERO),
            PaddleSpeed(PADDLE_SPEED),
        ));
        debug!("Spawning player paddle at x: {}", right_paddle_x);

        commands.spawn((
            Ai,
            Paddle,
            RigidBody::Dynamic,
            LockedAxes::ROTATION_LOCKED.lock_translation_x(),
            Collider::rectangle(PADDLE_WIDTH, PADDLE_HEIGHT),
            Mesh2d(mesh.clone()),
            MeshMaterial2d(ai_color.clone()),
            Friction::ZERO.with_combine_rule(CoefficientCombine::Min),
            Mass(1000.),
            Transform::from_xyz(left_paddle_x, 0., 0.),
            LinearVelocity(Vec2::ZERO),
            PaddleSpeed(PADDLE_SPEED),
        ));
        debug!("Spawning AI paddle at x: {}", left_paddle_x);
    }
}

/// An event sent for a movement input action.
#[derive(Event)]
pub enum MovementAction {
    Move(Scalar),
}

#[derive(Component)]
pub struct PaddleSpeed(f32);

/// Sends [`MovementAction`] events based on keyboard input.
fn keyboard_input(
    mut movement_event_writer: EventWriter<MovementAction>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    let up = keyboard_input.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]);
    let down = keyboard_input.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]);

    // Calculate direction: -1 for down, 1 for up, 0 for no movement
    let vertical = up as i8 - down as i8;
    let direction = vertical as Scalar;

    // ALWAYS write the event, even if the direction is 0.0
    movement_event_writer.write(MovementAction::Move(direction));
}

fn movement(
    mut movement_event_reader: EventReader<MovementAction>,
    mut controllers: Query<(&PaddleSpeed, &mut LinearVelocity), With<Player>>,
) {
    // There will always be an event now, so we can iterate through them.
    // .last() is still good practice to only act on the most recent input.
    for event in movement_event_reader.read() {
        for (speed, mut linear_velocity) in &mut controllers {
            let MovementAction::Move(direction) = event;
            linear_velocity.y = *direction * speed.0;
        }
    }
}

fn ai_movement(
    mut ai_paddle: Query<(&PaddleSpeed, &mut LinearVelocity, &Transform), With<Ai>>,
    ball: Query<&Transform, (With<Ball>, Without<Ai>)>,
) {
    if let Ok(ball_transform) = ball.single() {
        for (speed, mut linear_velocity, ai_transform) in &mut ai_paddle {
            let direction = if ball_transform.translation.y > ai_transform.translation.y + PADDLE_HEIGHT / 4. {
                1.0
            } else if ball_transform.translation.y < ai_transform.translation.y - PADDLE_HEIGHT / 4. {
                -1.0
            } else {
                0.0
            };
            linear_velocity.y = direction * speed.0;
        }
    }
}
