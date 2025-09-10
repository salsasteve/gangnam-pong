use bevy::prelude::*;
use bevy::ui::UiSystem;
use rand::Rng;

const MARGIN: Val = Val::Px(12.);
const ROWS: i32 = 5;
const COLS: i32 = 6;

// A tuple struct for our question data
struct QuestionData(&'static str, fn(i32) -> bool);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Number Munchers".to_string(),
                ..Default::default()
            }),
            ..Default::default()
        }))
        .init_state::<Screen>()
        .add_systems(Startup, |mut next_state: ResMut<NextState<Screen>>| {
            next_state.set(Screen::Gameplay);
        })
        .add_event::<GenerateLevelEvent>()
        // 2. Insert resources
        // --- Let's add a bank of questions ---
        .insert_resource(QuestionBank {
            questions: vec![
                QuestionData("What numbers are divisible by 3?", |n| n % 3 == 0),
                QuestionData("What numbers are even?", |n| n % 2 == 0),
                QuestionData("What numbers are prime?", |n| is_prime(n)),
                QuestionData("What numbers are greater than 50?", |n| n > 50),
            ],
        })
        .insert_resource(PlayerPosition {
            row: ROWS / 2, // Start in the middle
            col: COLS / 2,
        })
        .insert_resource(NextQuestionIndex(0))
        .insert_resource(CurrentQuestion::default())
        // .add_systems(Startup, (setup_camera_and_resources, spawn_layout))
        // .add_systems(
        //     Startup,
        //     (setup_camera_and_resources, trigger_level_generation),
        // )
        // // The core game loop systems run on Update
        // .add_systems(Update, (level_manager, spawn_level_ui))
        // .run();
        .add_systems(
            OnEnter(Screen::Gameplay),
            (setup_camera, trigger_level_generation, spawn_player),
        )
        // Move the system back to Update
        .add_systems(
            Update,
            (
                level_manager,
                spawn_level_ui.after(level_manager),
                regenerate_level_on_input,
                player_movement,
                // The original ordering was correct, the logic inside was wrong
                sync_player_transform
                    .after(player_movement)
                    .after(UiSystem::Layout),
            )
                .run_if(in_state(Screen::Gameplay)),
        )
        // No longer need PostUpdate
        .run();
}

#[derive(Component)]
struct GameCell {
    value: i32,
}

#[derive(Component)]
struct UiRoot;

#[derive(Resource)]
struct CurrentQuestion {
    text: String,
    validation_logic: fn(i32) -> bool,
}

impl Default for CurrentQuestion {
    fn default() -> Self {
        fn always_true(_: i32) -> bool {
            true
        } // Example default function
        Self {
            text: String::new(),
            validation_logic: always_true,
        }
    }
}

#[derive(Component)]
struct QuestionText;

#[derive(Resource)]
struct GameRules {
    divisor: i32,
}

#[derive(Resource)]
struct QuestionBank {
    questions: Vec<QuestionData>,
}

#[derive(Resource)]
struct NextQuestionIndex(usize);

#[derive(Event)]
struct GenerateLevelEvent;

// A component for the grid cells, storing their position and value
#[derive(Component)]
pub struct GridCell {
    row: i32,
    col: i32,
    value: i32,
}

// A resource to track the player's logical position
#[derive(Resource)]
pub struct PlayerPosition {
    row: i32,
    col: i32,
}

// A component to mark the player entity
#[derive(Component)]
pub struct Player;

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera {
            // A higher order renders later. The UI camera is at order 0.
            order: 1,
            ..default()
        },
        Camera2d,
        Transform::default(),
        GlobalTransform::default(),
    ));
}

fn trigger_level_generation(mut event_writer: EventWriter<GenerateLevelEvent>) {
    event_writer.write(GenerateLevelEvent);
}

fn regenerate_level_on_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut event_writer: EventWriter<GenerateLevelEvent>,
) {
    if keyboard_input.just_pressed(KeyCode::Space) {
        println!("Spacebar pressed! Generating new level.");
        event_writer.write(GenerateLevelEvent);
    }
}

fn level_manager(
    mut events: EventReader<GenerateLevelEvent>,
    mut question: ResMut<CurrentQuestion>,
    bank: Res<QuestionBank>,
    mut next_index: ResMut<NextQuestionIndex>,
) {
    // Only run if the event was sent
    if events.is_empty() {
        return;
    }
    events.clear();

    // Get the next question from the bank
    let question_data = &bank.questions[next_index.0];
    question.text = question_data.0.to_string();
    question.validation_logic = question_data.1;

    // Move to the next question, looping back to the start if needed
    next_index.0 = (next_index.0 + 1) % bank.questions.len();
}

fn spawn_level_ui(
    mut commands: Commands,
    mut events: EventReader<GenerateLevelEvent>,
    asset_server: Res<AssetServer>,
    question: Res<CurrentQuestion>,
    // Query to find and despawn the old UI
    ui_root_query: Query<Entity, With<UiRoot>>,
) {
    // This system only runs if a GenerateLevelEvent was sent
    if events.is_empty() {
        return;
    }
    events.clear(); // Consume the events

    // Despawn the old UI before creating the new one
    for entity in ui_root_query.iter() {
        commands.entity(entity).despawn();
    }

    spawn_layout(commands, asset_server, question);
}

fn spawn_layout(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    question: Res<CurrentQuestion>,
) {
    let font = asset_server.load("fonts/MonofurNerdFont-Bold.ttf");

    commands
        .spawn((
            UiRoot,
            StateScoped(Screen::Gameplay),
            Node {
                // fill the entire window
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(MARGIN),
                row_gap: MARGIN,
                ..Default::default()
            },
            BackgroundColor(Color::BLACK),
        ))
        .with_children(|builder| {
            // spawn the key
            question_header_builder(builder, font.clone(), &question.text);

            game_grid_builder(builder, font.clone());
        });

    // let shape = Rectangle::new(50.0, 50.0);
    // let block_mesh: Handle<Mesh> = meshes.add(shape);
    // let bg_material: Handle<ColorMaterial> = materials.add(ColorMaterial::from(Color::DARK_GRAY));

    // commands.spawn((
    //     Block,
    //     GridCell { row, col }, // <-- ADD THIS LINE
    //     Mesh2d(block_mesh.clone()),
    //     MeshMaterial2d(block_material),
    //     Position(block_center_position),
    //     Transform::from_translation(block_center_position.extend(0.0)),
    //     StateScoped(Screen::Gameplay),
    // ));
}

/// The game's main screen states.
#[derive(States, Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
#[states(scoped_entities)]
pub enum Screen {
    #[default]
    Splash,
    Title,
    Loading,
    Gameplay,
}

pub fn player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut player_pos: ResMut<PlayerPosition>,
) {
    if keyboard_input.just_pressed(KeyCode::ArrowUp) {
        player_pos.row -= 1; // DECREASE row to go up
    }
    if keyboard_input.just_pressed(KeyCode::ArrowDown) {
        player_pos.row += 1; // INCREASE row to go down
    }
    if keyboard_input.just_pressed(KeyCode::ArrowLeft) {
        player_pos.col -= 1;
    }
    if keyboard_input.just_pressed(KeyCode::ArrowRight) {
        player_pos.col += 1;
    }

    // Clamp the position to stay within the grid bounds
    player_pos.row = player_pos.row.clamp(0, ROWS - 1);
    player_pos.col = player_pos.col.clamp(0, COLS - 1);
}

pub fn sync_player_transform(
    camera_query: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    player_pos: Res<PlayerPosition>,
    mut player_query: Query<&mut Transform, With<Player>>,
    cells_query: Query<(&GridCell, &GlobalTransform), Without<Player>>,
) {
    // Use .get_single() to avoid panicking if the camera isn't ready on the first frame
    if let Ok((camera, camera_transform)) = camera_query.get_single() {
        for (cell, cell_global_transform) in &cells_query {
            if cell.row == player_pos.row && cell.col == player_pos.col {
                if let Ok(mut player_transform) = player_query.get_single_mut() {
                    let ui_position = cell_global_transform.translation().truncate();

                    // Use `if let Some(...)` which is the correct return type
                    if let Ok(world_position) =
                        camera.viewport_to_world_2d(camera_transform, ui_position)
                    {
                        player_transform.translation.x = world_position.x;
                        player_transform.translation.y = world_position.y;
                        player_transform.translation.z = 1.0;
                        player_transform.scale = Vec3::ONE;
                    }
                }
                break;
            }
        }
    }
}

pub fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    println!("--- DEBUG: Forcing player spawn at screen center ---");
    let player_shape = Rectangle::new(40.0, 40.0);
    let player_mesh = meshes.add(player_shape);
    let player_material = materials.add(Color::srgb(0.9, 0.9, 0.1)); // Yellow

    commands.spawn((
        Player,
        Mesh2d(player_mesh),
        MeshMaterial2d(player_material),
        Transform::from_scale(Vec3::splat(0.0)),
        // -------------------------
        GlobalTransform::default(),
        Visibility::default(),
        StateScoped(Screen::Gameplay),
    ));
    println!("--- DEBUG: Player entity should now exist at (0,0,999) ---");
}

// pub fn spawn_player(
//     mut commands: Commands,
//     mut meshes: ResMut<Assets<Mesh>>,
//     mut materials: ResMut<Assets<ColorMaterial>>,
// ) {
//     // Create a square mesh for the player
//     let player_shape = Rectangle::new(40.0, 40.0); // Slightly smaller
//     let player_mesh = meshes.add(player_shape);
//     // Give the player a distinct color
//     let player_material = materials.add(Color::srgb(0.9, 0.9, 0.1)); // Yellow

//     commands.spawn((
//         Player, // Tag the entity as a player
//         Mesh2d(player_mesh),
//         MeshMaterial2d(player_material),
//         Transform::from_scale(Vec3::splat(0.0)),
//         GlobalTransform::default(), // Good practice to include this
//         Visibility::default(),     // And this for visibility
//         StateScoped(Screen::Gameplay),
//     ));
// }

fn game_grid_builder(builder: &mut ChildSpawnerCommands, font: Handle<Font>) {
    builder
        .spawn(Node {
            flex_grow: 1.0,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            flex_direction: FlexDirection::Column,
            row_gap: MARGIN,
            ..default()
        })
        .with_children(|builder| {
            // spawn one child node for each combination of `AlignItems` and `JustifyContent`

            for row_index in 0..ROWS {
                create_grid_row(builder, font.clone(), row_index);
            }
        });
}

fn create_grid_row(builder: &mut ChildSpawnerCommands, font: Handle<Font>, row_index: i32) {
    builder
        .spawn(Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            flex_direction: FlexDirection::Row,
            column_gap: MARGIN,
            ..Default::default()
        })
        .with_children(|builder| {
            for column_index in 0..COLS {
                spawn_child_node(builder, font.clone(), row_index, column_index);
            }
        });
}

fn question_header_builder(builder: &mut ChildSpawnerCommands, font: Handle<Font>, text: &str) {
    builder
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            ..default()
        })
        .with_children(|builder| {
            spawn_nested_text_bundle(
                builder,
                font.clone(),
                text, // This will be the questions
            );
        });
}

fn spawn_child_node(
    builder: &mut ChildSpawnerCommands,
    font: Handle<Font>,
    row_index: i32,
    column_index: i32,
) {
    let mut rng = rand::rng();
    let random_value = rng.random_range(0..100);

    builder
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
            BackgroundColor(Color::srgb(0.25, 0.25, 0.25)),
            GridCell {
                row: row_index,
                col: column_index,
                value: random_value,
            },
        ))
        .with_children(|builder| {
            let text = format!("{}", random_value);
            spawn_nested_text_bundle(
                builder,
                font.clone(),
                &text, // This will be the answers or wrong answers
            );
        });
}

fn spawn_nested_text_bundle(builder: &mut ChildSpawnerCommands, font: Handle<Font>, text: &str) {
    builder.spawn((
        Text::new(text),
        TextFont { font, ..default() },
        TextColor::WHITE,
        QuestionText,
    ));
}

fn is_prime(n: i32) -> bool {
    if n <= 1 {
        return false;
    }
    for a in 2..=(n as f32).sqrt() as i32 {
        if n % a == 0 {
            return false;
        }
    }
    true
}
