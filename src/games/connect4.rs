use bevy::prelude::*;
use bevy::sprite::MaterialMesh2dBundle;
use bevy::window::PrimaryWindow;

use crate::{AppState, SharedAssets};

pub struct Connect4Plugin;

const COLS: usize = 7;
const ROWS: usize = 6;
const CELL: f32 = 90.0;
const PADDING: f32 = 20.0;

#[derive(Component)]
struct Connect4Entity;

#[derive(Component)]
struct Connect4UiText;

#[derive(Component)]
struct Connect4Piece;

#[derive(Component)]
struct FallingPiece {
    target_y: f32,
    speed: f32,
}

#[derive(Component)]
struct Connect4Ghost {
    ttl: f32,
    total: f32,
    mat: Handle<ColorMaterial>,
}

#[derive(Component)]
struct Connect4WinMarker;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Player {
    Red,
    Yellow,
}

impl Player {
    fn other(self) -> Self {
        match self {
            Player::Red => Player::Yellow,
            Player::Yellow => Player::Red,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cell {
    Empty,
    Occupied(Player),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Playing,
    Won(Player),
    Draw,
}

#[derive(Resource)]
struct Connect4Board {
    cells: [[Cell; COLS]; ROWS],
    current: Player,
    phase: Phase,
}

impl Connect4Board {
    fn new() -> Self {
        Self {
            cells: [[Cell::Empty; COLS]; ROWS],
            current: Player::Red,
            phase: Phase::Playing,
        }
    }
}

impl Plugin for Connect4Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Connect4), setup_connect4)
            .add_systems(OnExit(AppState::Connect4), cleanup_connect4)
            .add_systems(
                Update,
                (
                    update_ui_text,
                    input_place_piece,
                    update_falling_pieces,
                    update_ghosts,
                    reset_on_r,
                )
                    .run_if(in_state(AppState::Connect4)),
            );
    }
}

fn setup_connect4(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    shared: Res<SharedAssets>,
) {
    commands.insert_resource(Connect4Board::new());

    let width = COLS as f32 * CELL + 2.0 * PADDING;
    let height = ROWS as f32 * CELL + 2.0 * PADDING;
    let board_mesh = meshes.add(Mesh::from(bevy::math::primitives::Rectangle::new(
        width, height,
    )));

    commands.spawn((
        MaterialMesh2dBundle {
            mesh: board_mesh.into(),
            material: shared.connect4_grid_mat.clone(),
            ..default()
        },
        Connect4Entity,
    ));

    let inner_width = COLS as f32 * CELL;
    let inner_height = ROWS as f32 * CELL;
    let start_x = -inner_width / 2.0 + CELL / 2.0;
    let start_y = -inner_height / 2.0 + CELL / 2.0;

    for row in 0..ROWS {
        for col in 0..COLS {
            let x = start_x + col as f32 * CELL;
            let y = start_y + row as f32 * CELL;
            commands.spawn((
                MaterialMesh2dBundle {
                    mesh: shared.circle_mesh.clone().into(),
                    material: shared.connect4_slot_mat.clone(),
                    transform: Transform::from_xyz(x, y, 1.0),
                    ..default()
                },
                Connect4Entity,
            ));
        }
    }

    commands.spawn((
        TextBundle::from_section(
            "hope4 — Connect 4 — Red's turn",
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
        Connect4Entity,
        Connect4UiText,
    ));
}

fn cleanup_connect4(mut commands: Commands, q: Query<Entity, With<Connect4Entity>>) {
    for entity in &q {
        commands.entity(entity).despawn_recursive();
    }
    commands.remove_resource::<Connect4Board>();
}

fn update_ui_text(board: Res<Connect4Board>, mut q_text: Query<&mut Text, With<Connect4UiText>>) {
    if let Ok(mut text) = q_text.get_single_mut() {
        text.sections[0].value = match board.phase {
            Phase::Playing => match board.current {
                Player::Red => "hope4 — Connect 4 — Red's turn".to_string(),
                Player::Yellow => "hope4 — Connect 4 — Yellow's turn".to_string(),
            },
            Phase::Won(p) => match p {
                Player::Red => "Connect 4 — Red wins! Press R to reset or Esc for menu".to_string(),
                Player::Yellow => {
                    "Connect 4 — Yellow wins! Press R to reset or Esc for menu".to_string()
                }
            },
            Phase::Draw => "Connect 4 — Draw. Press R to reset or Esc for menu".to_string(),
        };
    }
}

fn input_place_piece(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut board: ResMut<Connect4Board>,
    mut commands: Commands,
    shared: Res<SharedAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    if board.phase != Phase::Playing {
        return;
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

    let width = COLS as f32 * CELL;
    let height = ROWS as f32 * CELL;
    let min_x = -width / 2.0;
    let max_x = width / 2.0;
    let min_y = -height / 2.0;
    let max_y = height / 2.0;

    if world.x < min_x || world.x > max_x || world.y < min_y - CELL || world.y > max_y + CELL {
        return;
    }

    let col = ((world.x - min_x) / CELL).floor() as i32;
    if col < 0 || col >= COLS as i32 {
        return;
    }
    let col = col as usize;

    let mut target_row: Option<usize> = None;
    for r in 0..ROWS {
        if matches!(board.cells[r][col], Cell::Empty) {
            target_row = Some(r);
            break;
        }
    }
    let Some(row) = target_row else { return };

    spawn_ghost_column(
        &mut commands,
        &mut materials,
        &shared,
        row,
        col,
        board.current,
    );

    board.cells[row][col] = Cell::Occupied(board.current);
    spawn_piece_falling(&mut commands, &shared, row, col, board.current);

    if let Some(winners) = winning_line(&board.cells, row, col, board.current) {
        spawn_win_markers(&mut commands, &shared, &winners);
        board.phase = Phase::Won(board.current);
        return;
    }
    if is_board_full(&board.cells) {
        board.phase = Phase::Draw;
        return;
    }

    board.current = board.current.other();
}

fn reset_on_r(
    keys: Res<ButtonInput<KeyCode>>,
    mut board: ResMut<Connect4Board>,
    mut commands: Commands,
    pieces: Query<Entity, With<Connect4Piece>>,
    ghosts: Query<Entity, With<Connect4Ghost>>,
    winners: Query<Entity, With<Connect4WinMarker>>,
) {
    if !keys.just_pressed(KeyCode::KeyR) {
        return;
    }
    for e in &pieces {
        commands.entity(e).despawn_recursive();
    }
    for e in &ghosts {
        commands.entity(e).despawn_recursive();
    }
    for e in &winners {
        commands.entity(e).despawn_recursive();
    }
    *board = Connect4Board::new();
}

fn spawn_piece_falling(
    commands: &mut Commands,
    shared: &SharedAssets,
    row: usize,
    col: usize,
    player: Player,
) {
    let width = COLS as f32 * CELL;
    let height = ROWS as f32 * CELL;
    let start_x = -width / 2.0 + CELL / 2.0;
    let start_y = -height / 2.0 + CELL / 2.0;
    let x = start_x + col as f32 * CELL;
    let y = start_y + row as f32 * CELL;

    let material = match player {
        Player::Red => shared.connect4_red_mat.clone(),
        Player::Yellow => shared.connect4_yellow_mat.clone(),
    };

    let start_above_y = height / 2.0 + CELL;

    commands.spawn((
        MaterialMesh2dBundle {
            mesh: shared.circle_mesh.clone().into(),
            material,
            transform: Transform::from_xyz(x, start_above_y, 2.0),
            ..default()
        },
        Connect4Entity,
        Connect4Piece,
        FallingPiece {
            target_y: y,
            speed: 900.0,
        },
    ));
}

fn spawn_ghost_column(
    commands: &mut Commands,
    materials: &mut Assets<ColorMaterial>,
    shared: &SharedAssets,
    target_row: usize,
    col: usize,
    player: Player,
) {
    let width = COLS as f32 * CELL;
    let height = ROWS as f32 * CELL;
    let start_x = -width / 2.0 + CELL / 2.0;
    let start_y = -height / 2.0 + CELL / 2.0;
    let x = start_x + col as f32 * CELL;

    for r in target_row..ROWS {
        let y = start_y + r as f32 * CELL;

        let base = match player {
            Player::Red => Color::rgba(0.85, 0.15, 0.15, 0.0),
            Player::Yellow => Color::rgba(0.9, 0.85, 0.2, 0.0),
        };
        let mat = materials.add(base);

        let dist = (r - target_row) as f32;
        let total = 0.15 + (0.2 - (dist * 0.03)).max(0.05);

        commands.spawn((
            MaterialMesh2dBundle {
                mesh: shared.circle_mesh.clone().into(),
                material: mat.clone(),
                transform: Transform::from_xyz(x, y, 1.5),
                ..default()
            },
            Connect4Entity,
            Connect4Ghost {
                ttl: total,
                total,
                mat,
            },
        ));
    }
}

fn update_falling_pieces(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Transform, &FallingPiece)>,
) {
    for (entity, mut transform, falling) in &mut q {
        let dy = falling.speed * time.delta_seconds();
        if falling.speed <= 0.0 || transform.translation.y - falling.target_y <= dy {
            transform.translation.y = falling.target_y;
            commands.entity(entity).remove::<FallingPiece>();
        } else {
            transform.translation.y -= dy;
        }
    }
}

fn update_ghosts(
    time: Res<Time>,
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut q: Query<(Entity, &mut Connect4Ghost)>,
) {
    for (entity, mut ghost) in &mut q {
        let dt = time.delta_seconds();
        if ghost.ttl <= 0.0 {
            commands.entity(entity).despawn_recursive();
            continue;
        }
        ghost.ttl -= dt;
        let t = (1.0 - (ghost.ttl / ghost.total)).clamp(0.0, 1.0);
        let alpha = (1.0 - t) * 0.55;
        if let Some(mat) = materials.get_mut(&ghost.mat) {
            let mut color = mat.color;
            color.set_a(alpha);
            mat.color = color;
        }
        if ghost.ttl <= 0.0 {
            commands.entity(entity).despawn_recursive();
        }
    }
}

fn is_board_full(cells: &[[Cell; COLS]; ROWS]) -> bool {
    for r in 0..ROWS {
        for c in 0..COLS {
            if matches!(cells[r][c], Cell::Empty) {
                return false;
            }
        }
    }
    true
}

fn winning_line(
    cells: &[[Cell; COLS]; ROWS],
    row: usize,
    col: usize,
    player: Player,
) -> Option<[(usize, usize); 4]> {
    let target = Cell::Occupied(player);

    const DIRS: [(i32, i32); 4] = [(0, 1), (1, 0), (1, 1), (1, -1)];

    for (dr, dc) in DIRS {
        let mut sr = row as i32;
        let mut sc = col as i32;
        while sr - dr >= 0
            && sr - dr < ROWS as i32
            && sc - dc >= 0
            && sc - dc < COLS as i32
            && cells[(sr - dr) as usize][(sc - dc) as usize] == target
        {
            sr -= dr;
            sc -= dc;
        }

        let mut run: Vec<(usize, usize)> = Vec::new();
        let mut r = sr;
        let mut c = sc;
        while r >= 0
            && r < ROWS as i32
            && c >= 0
            && c < COLS as i32
            && cells[r as usize][c as usize] == target
        {
            run.push((r as usize, c as usize));
            r += dr;
            c += dc;
        }

        if run.len() >= 4 {
            let idx = run
                .iter()
                .position(|&(rr, cc)| rr == row && cc == col)
                .unwrap_or(0);
            let mut start = idx.saturating_sub(3);
            if start + 4 > run.len() {
                start = run.len() - 4;
            }
            let slice = &run[start..start + 4];
            return Some([slice[0], slice[1], slice[2], slice[3]]);
        }
    }
    None
}

fn spawn_win_markers(
    commands: &mut Commands,
    shared: &SharedAssets,
    winners: &[(usize, usize); 4],
) {
    let width = COLS as f32 * CELL;
    let height = ROWS as f32 * CELL;
    let start_x = -width / 2.0 + CELL / 2.0;
    let start_y = -height / 2.0 + CELL / 2.0;

    let highlight = shared.connect4_highlight_mat.clone();

    for &(r, c) in winners.iter() {
        let x = start_x + c as f32 * CELL;
        let y = start_y + r as f32 * CELL;
        commands.spawn((
            MaterialMesh2dBundle {
                mesh: shared.circle_mesh.clone().into(),
                material: highlight.clone(),
                transform: Transform::from_xyz(x, y, 3.0).with_scale(Vec3::splat(1.15)),
                ..default()
            },
            Connect4Entity,
            Connect4WinMarker,
        ));
    }
}
