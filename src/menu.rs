use bevy::prelude::*;

use crate::AppState;

pub struct MenuPlugin;

#[derive(Component)]
struct MenuEntity;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), setup_menu)
            .add_systems(OnExit(AppState::Menu), cleanup_menu)
            .add_systems(Update, handle_menu_input.run_if(in_state(AppState::Menu)));
    }
}

fn setup_menu(mut commands: Commands) {
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    ..default()
                },
                background_color: BackgroundColor(Color::rgba(0.0, 0.0, 0.0, 0.35)),
                ..default()
            },
            MenuEntity,
        ))
        .with_children(|parent| {
            parent.spawn((
                TextBundle::from_section(
                    "hope4",
                    TextStyle {
                        font_size: 48.0,
                        color: Color::WHITE,
                        ..default()
                    },
                ),
                MenuEntity,
            ));

            parent.spawn((
                TextBundle::from_sections([TextSection::new(
                    "Press 1 for Connect 4\nPress 2 for Reversi",
                    TextStyle {
                        font_size: 28.0,
                        color: Color::rgb(0.9, 0.9, 0.9),
                        ..default()
                    },
                )])
                .with_text_justify(JustifyText::Center),
                MenuEntity,
            ));

            parent.spawn((
                TextBundle::from_section(
                    "Press Esc anytime to return here",
                    TextStyle {
                        font_size: 20.0,
                        color: Color::rgb(0.8, 0.8, 0.8),
                        ..default()
                    },
                ),
                MenuEntity,
            ));
        });
}

fn handle_menu_input(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<AppState>>) {
    if keys.just_pressed(KeyCode::Digit1) || keys.just_pressed(KeyCode::Numpad1) {
        next_state.set(AppState::Connect4);
    } else if keys.just_pressed(KeyCode::Digit2) || keys.just_pressed(KeyCode::Numpad2) {
        next_state.set(AppState::Reversi);
    }
}

fn cleanup_menu(mut commands: Commands, q: Query<Entity, With<MenuEntity>>) {
    for entity in &q {
        commands.entity(entity).despawn_recursive();
    }
}
