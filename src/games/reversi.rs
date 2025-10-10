use bevy::prelude::*;
use bevy::sprite::MaterialMesh2dBundle;
use bevy::window::PrimaryWindow;

use crate::{AppState, SharedAssets};

pub struct ReversiPlugin;

const SIZE: usize = 8;
const CELL: f32 = 70.0;
const PADDING: f32 = 25.0;
const BASE_CONNECT4_DIAMETER: f32 = 72.0; // circle mesh diameter (2 * radius 36)

const INITIAL_PIECES: &[(usize, usize, Player)] = &[
    (SIZE / 2 - 1, SIZE / 2 - 1, Player::White),
    (SIZE / 2, SIZE / 2, Player::White),
    (SIZE / 2 - 1, SIZE / 2, Player::Black),
    (SIZE / 2, SIZE / 2 - 1, Player::Black),
];

#[derive(Component)]
struct ReversiEntity;

#[derive(Component)]
struct ReversiUiText;

#[derive(Component)]
struct ReversiPiece;

#[derive(Component)]
struct ValidMoveMarker;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Player {
    Black,
    White,
}

impl Player {
    fn other(self) -> Self {
        match self {
            Player::Black => Player::White,
            Player::White => Player::Black,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Player::Black => "Black",
            Player::White => "White",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Empty,
    Occupied(Player),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Playing,
    Finished(Option<Player>),
}

#[derive(Resource)]
struct ReversiBoard {
    cells: [[Cell; SIZE]; SIZE],
    entity_map: [[Option<Entity>; SIZE]; SIZE],
    current: Player,
    phase: Phase,
    pass_message: Option<Player>,
    valid_moves_cache: Vec<(usize, usize)>,
}

impl ReversiBoard {
    fn new() -> Self {
        let mut board = Self {
            cells: [[Cell::Empty; SIZE]; SIZE],
            entity_map: [[None; SIZE]; SIZE],
            current: Player::Black,
            phase: Phase::Playing,
            pass_message: None,
            valid_moves_cache: Vec::new(),
        };

        for &(row, col, player) in INITIAL_PIECES {
            board.cells[row][col] = Cell::Occupied(player);
        }

        board
    }
}

impl Plugin for ReversiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Reversi), setup_reversi)
            .add_systems(OnExit(AppState::Reversi), cleanup_reversi)
            .add_systems(
                Update,
                (update_ui_text, handle_input, reset_on_r).run_if(in_state(AppState::Reversi)),
            );
    }
}

fn setup_reversi(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    shared: Res<SharedAssets>,
) {
    let mut board = ReversiBoard::new();

    let width = SIZE as f32 * CELL + 2.0 * PADDING;
    let height = SIZE as f32 * CELL + 2.0 * PADDING;
    let board_mesh = meshes.add(Mesh::from(bevy::math::primitives::Rectangle::new(
        width, height,
    )));

    commands.spawn((
        MaterialMesh2dBundle {
            mesh: board_mesh.into(),
            material: shared.reversi_dark_square_mat.clone(),
            ..default()
        },
        ReversiEntity,
    ));

    let inner_width = SIZE as f32 * CELL;
    let inner_height = SIZE as f32 * CELL;
    let start_x = -inner_width / 2.0 + CELL / 2.0;
    let start_y = -inner_height / 2.0 + CELL / 2.0;

    for row in 0..SIZE {
        for col in 0..SIZE {
            let x = start_x + col as f32 * CELL;
            let y = start_y + row as f32 * CELL;
            let mat = if (row + col) % 2 == 0 {
                shared.reversi_light_square_mat.clone()
            } else {
                shared.reversi_dark_square_mat.clone()
            };
            commands.spawn((
                MaterialMesh2dBundle {
                    mesh: shared.quad_mesh.clone().into(),
                    material: mat,
                    transform: Transform::from_xyz(x, y, 1.0)
                        .with_scale(Vec3::new(CELL, CELL, 1.0)),
                    ..default()
                },
                ReversiEntity,
            ));
        }
    }

    spawn_initial_pieces(&mut commands, &shared, &mut board);

    commands.spawn((
        TextBundle::from_section(
            "hope4 — Reversi — Black's turn",
            TextStyle {
                font_size: 28.0,
                color: Color::WHITE,
                ..default()
            },
        )
        .with_text_justify(JustifyText::Center)
        .with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Percent(50.0),
            ..default()
        }),
        ReversiEntity,
        ReversiUiText,
    ));

    commands.insert_resource(board);
}

fn cleanup_reversi(mut commands: Commands, q: Query<Entity, With<ReversiEntity>>) {
    for entity in &q {
        commands.entity(entity).despawn_recursive();
    }
    commands.remove_resource::<ReversiBoard>();
}

fn update_ui_text(board: Res<ReversiBoard>, mut q_text: Query<&mut Text, With<ReversiUiText>>) {
    if let Ok(mut text) = q_text.get_single_mut() {
        let mut black = 0;
        let mut white = 0;
        for row in 0..SIZE {
            for col in 0..SIZE {
                match board.cells[row][col] {
                    Cell::Occupied(Player::Black) => black += 1,
                    Cell::Occupied(Player::White) => white += 1,
                    _ => {}
                }
            }
        }

        text.sections[0].value = match board.phase {
            Phase::Playing => {
                if let Some(passed) = board.pass_message {
                    format!(
                        "Reversi — {} passes. {}'s turn — Black: {} White: {}",
                        passed.name(),
                        board.current.name(),
                        black,
                        white
                    )
                } else {
                    format!(
                        "hope4 — Reversi — {}'s turn — Black: {} White: {}",
                        board.current.name(),
                        black,
                        white
                    )
                }
            }
            Phase::Finished(winner) => match winner {
                Some(player) => format!(
                    "Reversi — {} wins! (Black: {} White: {}) Press R to reset or Esc for menu",
                    player.name(),
                    black,
                    white
                ),
                None => format!(
                    "Reversi — Draw (Black: {} White: {}). Press R to reset or Esc for menu",
                    black, white
                ),
            },
        };
    }
}

fn handle_input(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut board: ResMut<ReversiBoard>,
    shared: Res<SharedAssets>,
    markers: Query<Entity, With<ValidMoveMarker>>,
) {
    if board.phase != Phase::Playing {
        return;
    }

    let valid_moves = collect_valid_moves(&board.cells, board.current);
    if valid_moves.is_empty() {
        let other_moves = collect_valid_moves(&board.cells, board.current.other());
        if other_moves.is_empty() {
            finish_game(&mut board);
            clear_markers(&mut commands, &markers, &mut board);
            return;
        }
        board.pass_message = Some(board.current);
        board.current = board.current.other();
        maybe_update_markers(&mut commands, &shared, &markers, &mut board, &other_moves);
        return;
    } else {
        board.pass_message = None;
        maybe_update_markers(&mut commands, &shared, &markers, &mut board, &valid_moves);
    }

    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }

    let window = if let Ok(w) = windows.get_single() {
        w
    } else {
        return;
    };
    let cursor = if let Some(p) = window.cursor_position() {
        p
    } else {
        return;
    };
    let (camera, cam_transform) = if let Ok(ct) = camera_q.get_single() {
        ct
    } else {
        return;
    };
    let Some(world) = camera.viewport_to_world_2d(cam_transform, cursor) else {
        return;
    };

    let width = SIZE as f32 * CELL;
    let height = SIZE as f32 * CELL;
    let min_x = -width / 2.0;
    let max_x = width / 2.0;
    let min_y = -height / 2.0;
    let max_y = height / 2.0;

    if world.x < min_x || world.x > max_x || world.y < min_y || world.y > max_y {
        return;
    }

    let col = ((world.x - min_x) / CELL).floor() as i32;
    let row = ((world.y - min_y) / CELL).floor() as i32;
    if col < 0 || col >= SIZE as i32 || row < 0 || row >= SIZE as i32 {
        return;
    }
    let (row, col) = (row as usize, col as usize);

    if !valid_moves.contains(&(row, col)) {
        return;
    }

    let flips = discs_to_flip(&board.cells, row, col, board.current);
    board.cells[row][col] = Cell::Occupied(board.current);
    let entity = spawn_piece(&mut commands, &shared, row, col, board.current);
    board.entity_map[row][col] = Some(entity);

    for (fr, fc) in flips {
        board.cells[fr][fc] = Cell::Occupied(board.current);
        if let Some(piece_entity) = board.entity_map[fr][fc] {
            let material = match board.current {
                Player::Black => shared.reversi_black_mat.clone(),
                Player::White => shared.reversi_white_mat.clone(),
            };
            commands.entity(piece_entity).insert(material);
        }
    }

    board.current = board.current.other();
    board.pass_message = None;

    loop {
        let next_moves = collect_valid_moves(&board.cells, board.current);
        if !next_moves.is_empty() {
            maybe_update_markers(&mut commands, &shared, &markers, &mut board, &next_moves);
            break;
        }

        let opponent_moves = collect_valid_moves(&board.cells, board.current.other());
        if opponent_moves.is_empty() {
            finish_game(&mut board);
            clear_markers(&mut commands, &markers, &mut board);
            break;
        } else {
            board.pass_message = Some(board.current);
            board.current = board.current.other();
        }
    }
}

fn reset_on_r(
    keys: Res<ButtonInput<KeyCode>>,
    mut board: ResMut<ReversiBoard>,
    mut commands: Commands,
    shared: Res<SharedAssets>,
    pieces: Query<Entity, With<ReversiPiece>>,
    markers: Query<Entity, With<ValidMoveMarker>>,
) {
    if !keys.just_pressed(KeyCode::KeyR) {
        return;
    }

    for entity in &pieces {
        commands.entity(entity).despawn_recursive();
    }

    clear_markers(&mut commands, &markers, &mut board);

    *board = ReversiBoard::new();
    spawn_initial_pieces(&mut commands, &shared, &mut board);

    let moves = collect_valid_moves(&board.cells, board.current);
    maybe_update_markers(&mut commands, &shared, &markers, &mut board, &moves);
}

fn spawn_initial_pieces(commands: &mut Commands, shared: &SharedAssets, board: &mut ReversiBoard) {
    for &(row, col, player) in INITIAL_PIECES {
        let entity = spawn_piece(commands, shared, row, col, player);
        board.entity_map[row][col] = Some(entity);
    }
}

fn spawn_piece(
    commands: &mut Commands,
    shared: &SharedAssets,
    row: usize,
    col: usize,
    player: Player,
) -> Entity {
    let width = SIZE as f32 * CELL;
    let height = SIZE as f32 * CELL;
    let start_x = -width / 2.0 + CELL / 2.0;
    let start_y = -height / 2.0 + CELL / 2.0;
    let x = start_x + col as f32 * CELL;
    let y = start_y + row as f32 * CELL;

    let material = match player {
        Player::Black => shared.reversi_black_mat.clone(),
        Player::White => shared.reversi_white_mat.clone(),
    };

    let scale = (CELL * 0.8) / BASE_CONNECT4_DIAMETER;

    commands
        .spawn((
            MaterialMesh2dBundle {
                mesh: shared.circle_mesh.clone().into(),
                material,
                transform: Transform::from_xyz(x, y, 2.0).with_scale(Vec3::splat(scale)),
                ..default()
            },
            ReversiEntity,
            ReversiPiece,
        ))
        .id()
}

fn maybe_update_markers(
    commands: &mut Commands,
    shared: &SharedAssets,
    markers: &Query<Entity, With<ValidMoveMarker>>,
    board: &mut ReversiBoard,
    moves: &[(usize, usize)],
) {
    let mut sorted_new = moves.to_vec();
    sorted_new.sort();
    if sorted_new == board.valid_moves_cache {
        return;
    }
    board.valid_moves_cache = sorted_new;

    despawn_markers(commands, markers);

    let width = SIZE as f32 * CELL;
    let height = SIZE as f32 * CELL;
    let start_x = -width / 2.0 + CELL / 2.0;
    let start_y = -height / 2.0 + CELL / 2.0;

    for &(row, col) in moves {
        let x = start_x + col as f32 * CELL;
        let y = start_y + row as f32 * CELL;
        commands.spawn((
            MaterialMesh2dBundle {
                mesh: shared.circle_mesh.clone().into(),
                material: shared.reversi_hint_mat.clone(),
                transform: Transform::from_xyz(x, y, 1.5).with_scale(Vec3::splat(0.35)),
                ..default()
            },
            ReversiEntity,
            ValidMoveMarker,
        ));
    }
}

fn clear_markers(
    commands: &mut Commands,
    markers: &Query<Entity, With<ValidMoveMarker>>,
    board: &mut ReversiBoard,
) {
    board.valid_moves_cache.clear();
    despawn_markers(commands, markers);
}

fn despawn_markers(commands: &mut Commands, markers: &Query<Entity, With<ValidMoveMarker>>) {
    for entity in markers.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

fn collect_valid_moves(cells: &[[Cell; SIZE]; SIZE], player: Player) -> Vec<(usize, usize)> {
    let mut moves = Vec::new();
    for row in 0..SIZE {
        for col in 0..SIZE {
            if matches!(cells[row][col], Cell::Empty) {
                if !discs_to_flip(cells, row, col, player).is_empty() {
                    moves.push((row, col));
                }
            }
        }
    }
    moves
}

fn discs_to_flip(
    cells: &[[Cell; SIZE]; SIZE],
    row: usize,
    col: usize,
    player: Player,
) -> Vec<(usize, usize)> {
    if !matches!(cells[row][col], Cell::Empty) {
        return Vec::new();
    }
    let mut flips = Vec::new();
    for (dr, dc) in [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ] {
        let mut path = Vec::new();
        let mut r = row as i32 + dr;
        let mut c = col as i32 + dc;
        let mut saw_opponent = false;

        while r >= 0 && r < SIZE as i32 && c >= 0 && c < SIZE as i32 {
            match cells[r as usize][c as usize] {
                Cell::Occupied(p) if p == player.other() => {
                    saw_opponent = true;
                    path.push((r as usize, c as usize));
                }
                Cell::Occupied(p) if p == player => {
                    if saw_opponent {
                        flips.extend(path);
                    }
                    break;
                }
                _ => break,
            }
            r += dr;
            c += dc;
        }
    }
    flips
}

fn finish_game(board: &mut ReversiBoard) {
    let mut black = 0;
    let mut white = 0;
    for row in 0..SIZE {
        for col in 0..SIZE {
            match board.cells[row][col] {
                Cell::Occupied(Player::Black) => black += 1,
                Cell::Occupied(Player::White) => white += 1,
                _ => {}
            }
        }
    }
    board.phase = match black.cmp(&white) {
        std::cmp::Ordering::Greater => Phase::Finished(Some(Player::Black)),
        std::cmp::Ordering::Less => Phase::Finished(Some(Player::White)),
        std::cmp::Ordering::Equal => Phase::Finished(None),
    };
    board.pass_message = None;
}
