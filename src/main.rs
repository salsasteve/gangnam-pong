mod ball;
mod common;
mod environment;
mod paddle;
mod score;
mod ui;

use bevy::prelude::*;

use ball::BallPlugin;
use common::{Position, Velocity};

use crate::common::CommonPlugin;
use crate::environment::EnvironmentPlugin;
use crate::paddle::PaddlePlugin;
use crate::score::ScorePlugin;
use crate::ui::UiPlugin;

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
        .add_systems(Startup, (spawn_camera,))
        .run();
}
