mod ball;
mod block;
mod common;
mod environment;
mod paddle;
mod score;
mod ui;

use bevy::prelude::*;

use ball::BallPlugin;
use block::BlockPlugin;
use common::CommonPlugin;
use environment::EnvironmentPlugin;
use paddle::PaddlePlugin;
use score::ScorePlugin;
use ui::UiPlugin;

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, Transform::from_xyz(0., 0., 0.)));
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(BallPlugin)
        .add_plugins(CommonPlugin)
        .add_plugins(EnvironmentPlugin)
        .add_plugins(PaddlePlugin)
        .add_plugins(UiPlugin)
        .add_plugins(ScorePlugin)
        .add_plugins(BlockPlugin)
        .add_systems(Startup, (spawn_camera,))
        .run();
}
