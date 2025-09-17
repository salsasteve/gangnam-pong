mod ball;
mod environment;
mod paddle;
mod score;
mod ui;

use avian2d::prelude::*;
use bevy::{prelude::*, window::WindowResolution};

use ball::BallPlugin;
use environment::EnvironmentPlugin;
use paddle::PaddlePlugin;
use score::ScorePlugin;
use ui::UiPlugin;

const WINDOW_WIDTH: f32 = 1280.;
const WINDOW_HEIGHT: f32 = 720.;

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, Transform::from_xyz(0., 0., 0.)));
}

fn main() {
    let mut app = App::new();
        app.add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(WINDOW_WIDTH, WINDOW_HEIGHT),
                resizable: false,
                ..Default::default()
            }),
            ..Default::default()
        }),
        PhysicsPlugins::default(),
    ));
        app.add_plugins(BallPlugin)
        .add_plugins(EnvironmentPlugin)
        .add_plugins(PaddlePlugin)
        .add_plugins(UiPlugin)
        .add_plugins(ScorePlugin)
        .add_systems(Startup, (spawn_camera,))
        .run();
}
