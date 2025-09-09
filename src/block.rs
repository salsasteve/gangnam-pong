use bevy::prelude::*;

use crate::common::{Position, Shape};

pub struct BlockPlugin;

impl Plugin for BlockPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_blocks);
    }
}

// --- Constants for our blocks ---
// Define the size of a single block
const BLOCK_SIZE: Vec2 = Vec2::new(100., 100.);
// Define the gap between each block
const GAP_BETWEEN_BLOCKS: f32 = 10.;
// Define how many rows and columns of blocks to spawn
const N_ROWS: i32 = 5;
const N_COLS: i32 = 5;

#[derive(Component)]
#[require(
    Position,
    Shape = Shape(BLOCK_SIZE),
)]
// Renamed the component from Ball to Block for clarity
pub struct Block;

// Renamed the function from spawn_ball to spawn_blocks
fn spawn_blocks(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    println!("Spawning blocks...");

    // Calculate the total size of the grid of blocks
    let total_width = N_COLS as f32 * (BLOCK_SIZE.x + GAP_BETWEEN_BLOCKS) - GAP_BETWEEN_BLOCKS;
    let total_height = N_ROWS as f32 * (BLOCK_SIZE.y + GAP_BETWEEN_BLOCKS) - GAP_BETWEEN_BLOCKS;
    // Calculate the bottom-left corner of the grid to center it
    let bottom_left = Vec2::new(-total_width / 2.0, -total_height / 2.0);

    // --- Create a mesh and material for all blocks to share ---
    let shape = Rectangle::new(BLOCK_SIZE.x, BLOCK_SIZE.y);

    let block_mesh: Handle<Mesh> = meshes.add(shape);

    // --- Loop to spawn multiple blocks in a grid ---
    for row in 0..N_ROWS {
        for col in 0..N_COLS {
            // Calculate the position for each block
            let bottom_left_of_block = bottom_left
                + Vec2::new(
                    col as f32 * (BLOCK_SIZE.x + GAP_BETWEEN_BLOCKS),
                    row as f32 * (BLOCK_SIZE.y + GAP_BETWEEN_BLOCKS),
                );
            println!("Block position: {:?}", bottom_left_of_block);
            let color = Color::srgb(
                0.2 + 0.1 * row as f32,
                0.6 + 0.05 * col as f32,
                0.8 - 0.1 * row as f32,
            );
            let block_material = materials.add(color);
            let block_center_position = bottom_left_of_block + BLOCK_SIZE / 2.0;
            println!("Block center position: {:?}", block_center_position);

            // Spawn a block entity
            commands.spawn((
                Block,
                Mesh2d(block_mesh.clone()),
                MeshMaterial2d(block_material),
                Position(block_center_position),
            ));
        }
    }
}
