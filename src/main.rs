use bevy::prelude::*;
use bevy::sprite::MaterialMesh2dBundle;
use bevy::window::PrimaryWindow;

const COLS: usize = 7;
const ROWS: usize = 6;
const CELL: f32 = 90.0; // cell size in world units
const PADDING: f32 = 20.0; // extra padding around the board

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

#[derive(Resource)]
struct Board {
    cells: [[Cell; COLS]; ROWS], // row 0 is bottom
    current: Player,
    phase: Phase,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Playing,
    Won(Player),
    Draw,
}

#[derive(Component)]
struct Piece;

// Visual effects
#[derive(Component)]
struct FallingPiece {
    target_y: f32,
    speed: f32,
}

#[derive(Component)]
struct Ghost {
    /// Lifetime remaining (seconds)
    ttl: f32,
    /// Total lifetime for fade computation
    total: f32,
    /// Material handle for per-entity fading
    mat: Handle<ColorMaterial>,
}

#[derive(Component)]
struct WinMarker;

#[derive(Resource)]
struct PieceAssets {
    circle_mesh: Handle<Mesh>,
    board_rect_mesh: Handle<Mesh>,
    red_mat: Handle<ColorMaterial>,
    yellow_mat: Handle<ColorMaterial>,
    slot_mat: Handle<ColorMaterial>,
    grid_mat: Handle<ColorMaterial>,
}

#[derive(Component)]
struct UiTurnText;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "hope4".into(),
                resolution: (COLS as f32 * CELL + 2.0 * PADDING, ROWS as f32 * CELL + 2.0 * PADDING)
                    .into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(Board {
            cells: [[Cell::Empty; COLS]; ROWS],
            current: Player::Red,
            phase: Phase::Playing,
        })
        // Ensure assets are created before the scene uses them
        .add_systems(Startup, (setup_assets, setup_scene).chain())
        .add_systems(
            Update,
            (
                update_ui_text,
                input_place_piece,
                update_falling_pieces,
                update_ghosts,
                reset_on_r,
            ),
        )
        .run();
}

fn setup_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    use bevy::math::primitives::{Circle, Rectangle};

    let circle = Mesh::from(Circle::new(CELL * 0.4));
    let rect = Mesh::from(Rectangle::new(
        COLS as f32 * CELL + 2.0 * PADDING,
        ROWS as f32 * CELL + 2.0 * PADDING,
    ));

    let circle_mesh = meshes.add(circle);
    let board_rect_mesh = meshes.add(rect);

    let red_mat = materials.add(Color::rgb(0.85, 0.15, 0.15));
    let yellow_mat = materials.add(Color::rgb(0.9, 0.85, 0.2));
    let slot_mat = materials.add(Color::rgb(0.95, 0.95, 0.98));
    let grid_mat = materials.add(Color::rgb(0.2, 0.35, 0.8));

    commands.insert_resource(PieceAssets {
        circle_mesh,
        board_rect_mesh,
        red_mat,
        yellow_mat,
        slot_mat,
        grid_mat,
    });
}

fn setup_scene(mut commands: Commands, assets: Res<PieceAssets>) {
    // Camera
    commands.spawn(Camera2dBundle::default());

    // Grid background rectangle
    let width = COLS as f32 * CELL;
    let height = ROWS as f32 * CELL;

    commands.spawn((
        MaterialMesh2dBundle {
            mesh: assets.board_rect_mesh.clone().into(),
            material: assets.grid_mat.clone(),
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            ..default()
        },
    ));

    // Slot markers (visual holes)
    let start_x = -width / 2.0 + CELL / 2.0;
    let start_y = -height / 2.0 + CELL / 2.0;
    for row in 0..ROWS {
        for col in 0..COLS {
            let x = start_x + col as f32 * CELL;
            let y = start_y + row as f32 * CELL;
            commands.spawn((
                MaterialMesh2dBundle {
                    mesh: assets.circle_mesh.clone().into(),
                    material: assets.slot_mat.clone(),
                    transform: Transform::from_xyz(x, y, 1.0),
                    ..default()
                },
            ));
        }
    }

    // UI text
    commands.spawn((
        TextBundle::from_section(
            "hope4 — Red's turn",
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
        UiTurnText,
    ));
}

fn update_ui_text(board: Res<Board>, mut q_text: Query<&mut Text, With<UiTurnText>>) {
    if let Ok(mut text) = q_text.get_single_mut() {
        text.sections[0].value = match board.phase {
            Phase::Playing => match board.current {
                Player::Red => "hope4 — Red's turn".to_string(),
                Player::Yellow => "hope4 — Yellow's turn".to_string(),
            },
            Phase::Won(p) => match p {
                Player::Red => "Red wins! Press R to reset".to_string(),
                Player::Yellow => "Yellow wins! Press R to reset".to_string(),
            },
            Phase::Draw => "Draw. Press R to reset".to_string(),
        };
    }
}

fn input_place_piece(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut board: ResMut<Board>,
    mut commands: Commands,
    assets: Res<PieceAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    if board.phase != Phase::Playing {
        return;
    }
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }

    let window = if let Ok(w) = windows.get_single() { w } else { return };
    let cursor = if let Some(p) = window.cursor_position() { p } else { return };
    let (camera, cam_transform) = if let Ok(ct) = camera_q.get_single() { ct } else { return };
    let Some(world) = camera.viewport_to_world_2d(cam_transform, cursor) else { return };

    let width = COLS as f32 * CELL;
    let height = ROWS as f32 * CELL;
    let min_x = -width / 2.0;
    let max_x = width / 2.0;
    let min_y = -height / 2.0;
    let max_y = height / 2.0;

    // Must click inside board x-range; y doesn't matter for choosing column
    if world.x < min_x || world.x > max_x || world.y < min_y - CELL || world.y > max_y + CELL {
        return;
    }

    let col = ((world.x - min_x) / CELL).floor() as i32;
    if col < 0 || col >= COLS as i32 {
        return;
    }
    let col = col as usize;

    // Find the lowest empty row in this column
    let mut target_row: Option<usize> = None;
    for r in 0..ROWS {
        if matches!(board.cells[r][col], Cell::Empty) {
            target_row = Some(r);
            break;
        }
    }
    let Some(row) = target_row else { return }; // column full

    // Spawn a brief "wavefunction" ghost column effect
    spawn_ghost_column(&mut commands, &mut materials, &assets, row, col, board.current);

    // Place the piece (with a small falling animation)
    board.cells[row][col] = Cell::Occupied(board.current);
    spawn_piece_falling(&mut commands, &assets, row, col, board.current);

    // Check end conditions
    if let Some(winners) = winning_line(&board.cells, row, col, board.current) {
        // Spawn visible markers over the four-in-a-row
        spawn_win_markers(&mut commands, &mut materials, &assets, &winners);
        board.phase = Phase::Won(board.current);
        return;
    }
    if is_board_full(&board.cells) {
        board.phase = Phase::Draw;
        return;
    }

    // Next player's turn
    board.current = board.current.other();
}

fn reset_on_r(
    keys: Res<ButtonInput<KeyCode>>,
    mut board: ResMut<Board>,
    mut commands: Commands,
    pieces: Query<Entity, With<Piece>>,
    ghosts: Query<Entity, With<Ghost>>,
    winners: Query<Entity, With<WinMarker>>,
) {
    if !keys.just_pressed(KeyCode::KeyR) {
        return;
    }
    for e in pieces.iter() {
        commands.entity(e).despawn_recursive();
    }
    for e in ghosts.iter() {
        commands.entity(e).despawn_recursive();
    }
    for e in winners.iter() {
        commands.entity(e).despawn_recursive();
    }
    *board = Board {
        cells: [[Cell::Empty; COLS]; ROWS],
        current: Player::Red,
        phase: Phase::Playing,
    };
}

fn spawn_piece_falling(
    commands: &mut Commands,
    assets: &PieceAssets,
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

    let mat = match player {
        Player::Red => assets.red_mat.clone(),
        Player::Yellow => assets.yellow_mat.clone(),
    };

    // Start slightly above the top of the board and fall to target
    let start_above_y = height / 2.0 + CELL; // one cell above top edge

    commands.spawn((
        MaterialMesh2dBundle {
            mesh: assets.circle_mesh.clone().into(),
            material: mat,
            transform: Transform::from_xyz(x, start_above_y, 2.0),
            ..default()
        },
        Piece,
        FallingPiece {
            target_y: y,
            speed: 900.0, // world units per second
        },
    ));
}

fn spawn_ghost_column(
    commands: &mut Commands,
    materials: &mut Assets<ColorMaterial>,
    assets: &PieceAssets,
    target_row: usize,
    col: usize,
    player: Player,
) {
    let width = COLS as f32 * CELL;
    let height = ROWS as f32 * CELL;
    let start_x = -width / 2.0 + CELL / 2.0;
    let start_y = -height / 2.0 + CELL / 2.0;
    let x = start_x + col as f32 * CELL;

    // Ghosts from target_row up to the top visualize "superposition"
    // Fade faster the farther from the target row.
    for r in target_row..ROWS {
        let y = start_y + r as f32 * CELL;

        let base = match player {
            Player::Red => Color::rgba(0.85, 0.15, 0.15, 0.0),
            Player::Yellow => Color::rgba(0.9, 0.85, 0.2, 0.0),
        };
        let mat = materials.add(base);

        // total lifetime between 0.15s..0.35s, longer for target row
        let dist = (r - target_row) as f32;
        let total = 0.15 + (0.2 - (dist * 0.03)).max(0.05);

        commands.spawn((
            MaterialMesh2dBundle {
                mesh: assets.circle_mesh.clone().into(),
                material: mat.clone(),
                transform: Transform::from_xyz(x, y, 1.5),
                ..default()
            },
            Ghost { ttl: total, total, mat },
        ));
    }
}

fn update_falling_pieces(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Transform, &mut FallingPiece)>,
) {
    for (e, mut transform, mut falling) in q.iter_mut() {
        let dy = falling.speed * time.delta_seconds();
        if falling.speed <= 0.0 || transform.translation.y - falling.target_y <= dy {
            transform.translation.y = falling.target_y;
            // Remove the component; piece is settled.
            commands.entity(e).remove::<FallingPiece>();
        } else {
            transform.translation.y -= dy;
        }
    }
}

fn update_ghosts(
    time: Res<Time>,
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut q: Query<(Entity, &mut Ghost)>,
) {
    for (e, mut ghost) in q.iter_mut() {
        let dt = time.delta_seconds();
        if ghost.ttl <= 0.0 {
            commands.entity(e).despawn_recursive();
            continue;
        }
        ghost.ttl -= dt;
        let t = (1.0 - (ghost.ttl / ghost.total)).clamp(0.0, 1.0);
        let alpha = (1.0 - t) * 0.55; // fade out from ~0.55 to 0
        if let Some(mat) = materials.get_mut(&ghost.mat) {
            let mut c = mat.color;
            c.set_a(alpha);
            mat.color = c;
        }
        if ghost.ttl <= 0.0 {
            commands.entity(e).despawn_recursive();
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

    // Directions: (dr, dc)
    const DIRS: [(i32, i32); 4] = [
        (0, 1),  // horizontal
        (1, 0),  // vertical
        (1, 1),  // diag down-right
        (1, -1), // diag down-left
    ];

    for (dr, dc) in DIRS {
        // Walk backward to the start of the contiguous run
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

        // Collect the full run forward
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
            // Find index of (row,col) within run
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
    materials: &mut Assets<ColorMaterial>,
    assets: &PieceAssets,
    winners: &[(usize, usize); 4],
) {
    let width = COLS as f32 * CELL;
    let height = ROWS as f32 * CELL;
    let start_x = -width / 2.0 + CELL / 2.0;
    let start_y = -height / 2.0 + CELL / 2.0;

    // Bright highlight material (semi-transparent white)
    let mat = materials.add(Color::rgba(1.0, 1.0, 1.0, 0.5));

    for &(r, c) in winners.iter() {
        let x = start_x + c as f32 * CELL;
        let y = start_y + r as f32 * CELL;
        commands.spawn((
            MaterialMesh2dBundle {
                mesh: assets.circle_mesh.clone().into(),
                material: mat.clone(),
                transform: Transform::from_xyz(x, y, 3.0).with_scale(Vec3::splat(1.15)),
                ..default()
            },
            WinMarker,
        ));
    }
}
