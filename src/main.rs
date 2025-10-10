mod games;
mod menu;

use bevy::prelude::*;

use games::connect4::Connect4Plugin;
use games::reversi::ReversiPlugin;
use menu::MenuPlugin;

const WINDOW_WIDTH: f32 = 900.0;
const WINDOW_HEIGHT: f32 = 720.0;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
pub enum AppState {
    #[default]
    Menu,
    Connect4,
    Reversi,
}

#[derive(Resource)]
pub struct SharedAssets {
    pub circle_mesh: Handle<Mesh>,
    pub quad_mesh: Handle<Mesh>,
    pub connect4_red_mat: Handle<ColorMaterial>,
    pub connect4_yellow_mat: Handle<ColorMaterial>,
    pub connect4_slot_mat: Handle<ColorMaterial>,
    pub connect4_grid_mat: Handle<ColorMaterial>,
    pub connect4_highlight_mat: Handle<ColorMaterial>,
    pub reversi_dark_square_mat: Handle<ColorMaterial>,
    pub reversi_light_square_mat: Handle<ColorMaterial>,
    pub reversi_hint_mat: Handle<ColorMaterial>,
    pub reversi_black_mat: Handle<ColorMaterial>,
    pub reversi_white_mat: Handle<ColorMaterial>,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "hope4".into(),
                resolution: (WINDOW_WIDTH, WINDOW_HEIGHT).into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::rgb(0.05, 0.05, 0.08)))
        .init_state::<AppState>()
        .add_systems(Startup, (setup_camera, setup_shared_assets))
        .add_plugins(MenuPlugin)
        .add_plugins(Connect4Plugin)
        .add_plugins(ReversiPlugin)
        .add_systems(
            Update,
            escape_to_menu
                .run_if(in_state(AppState::Connect4).or_else(in_state(AppState::Reversi))),
        )
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2dBundle::default());
}

fn setup_shared_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    use bevy::math::primitives::{Circle, Rectangle};

    let circle_mesh = meshes.add(Mesh::from(Circle::new(36.0)));
    let quad_mesh = meshes.add(Mesh::from(Rectangle::new(1.0, 1.0)));

    let connect4_red_mat = materials.add(Color::rgb(0.85, 0.15, 0.15));
    let connect4_yellow_mat = materials.add(Color::rgb(0.9, 0.85, 0.2));
    let connect4_slot_mat = materials.add(Color::rgb(0.95, 0.95, 0.98));
    let connect4_grid_mat = materials.add(Color::rgb(0.2, 0.35, 0.8));
    let connect4_highlight_mat = materials.add(Color::rgba(1.0, 1.0, 1.0, 0.5));

    let reversi_dark_square_mat = materials.add(Color::rgb(0.07, 0.35, 0.15));
    let reversi_light_square_mat = materials.add(Color::rgb(0.11, 0.45, 0.21));
    let reversi_hint_mat = materials.add(Color::rgba(0.95, 0.95, 0.2, 0.35));
    let reversi_black_mat = materials.add(Color::rgb(0.05, 0.05, 0.05));
    let reversi_white_mat = materials.add(Color::rgb(0.92, 0.92, 0.92));

    commands.insert_resource(SharedAssets {
        circle_mesh,
        quad_mesh,
        connect4_red_mat,
        connect4_yellow_mat,
        connect4_slot_mat,
        connect4_grid_mat,
        connect4_highlight_mat,
        reversi_dark_square_mat,
        reversi_light_square_mat,
        reversi_hint_mat,
        reversi_black_mat,
        reversi_white_mat,
    });
}

fn escape_to_menu(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<AppState>>) {
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::Menu);
    }
}
