use bevy::{
    diagnostic::{Diagnostic, DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};

const WINDOW_WIDTH: f32 = 1280.0;
const WINDOW_HEIGHT: f32 = 720.0;

const PADDLE_SPEED: f32 = 500.0;
const COMPUTER_PADDLE_SPEED: f32 = 430.0;
const COMPUTER_DEAD_ZONE: f32 = 8.0;
const BALL_SPEED: f32 = 400.0;

const PADDLE_WIDTH: f32 = 20.0;
const PADDLE_HEIGHT: f32 = 120.0;

const BALL_SIZE: f32 = 20.0;

#[derive(Component)]
struct Paddle {
    player: u8,
}

#[derive(Component)]
struct HumanPaddle;

#[derive(Component)]
struct ComputerPaddle;

#[derive(Component)]
struct Ball {
    velocity: Vec2,
}

#[derive(Resource, Default)]
struct Score {
    player: u32,
    computer: u32,
}

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct FpsText;

fn main() {
    App::new()
        .insert_resource(Score::default())
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Rust Pong".into(),
                    resolution: (WINDOW_WIDTH, WINDOW_HEIGHT).into(),
                    ..default()
                }),
                ..default()
            }),
            FrameTimeDiagnosticsPlugin::default(),
        ))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                paddle_movement,
                computer_paddle_movement,
                ball_movement,
                ball_collision,
                update_score_text,
                update_fps_text,
            ),
        )
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    // Sol raket
    commands.spawn((
        Sprite::from_color(Color::WHITE, Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT)),
        Transform::from_xyz(-550.0, 0.0, 0.0),
        Paddle { player: 1 },
        HumanPaddle,
    ));

    // Sağ raket (bilgisayar)
    commands.spawn((
        Sprite::from_color(Color::WHITE, Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT)),
        Transform::from_xyz(550.0, 0.0, 0.0),
        Paddle { player: 2 },
        ComputerPaddle,
    ));

    // Top
    commands.spawn((
        Sprite::from_color(Color::srgb(1.0, 1.0, 0.0), Vec2::splat(BALL_SIZE)),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Ball {
            velocity: Vec2::new(BALL_SPEED, BALL_SPEED),
        },
    ));

    commands.spawn((
        Text::new("0 - 0"),
        TextFont {
            font_size: 48.0,
            ..default()
        },
        TextColor(Color::WHITE),
        TextLayout::new_with_justify(JustifyText::Center),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(16.0),
            left: Val::Px(0.0),
            width: Val::Percent(100.0),
            ..default()
        },
        ScoreText,
    ));

    commands.spawn((
        Text::new("FPS: --"),
        TextFont {
            font_size: 22.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            ..default()
        },
        FpsText,
    ));
}

fn paddle_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&Paddle, &mut Transform), (With<HumanPaddle>, Without<ComputerPaddle>)>,
) {
    for (paddle, mut transform) in &mut query {
        let mut direction = 0.0;

        match paddle.player {
            1 => {
                if keyboard.pressed(KeyCode::KeyW) {
                    direction += 1.0;
                }
                if keyboard.pressed(KeyCode::KeyS) {
                    direction -= 1.0;
                }
            }
            2 => {
                if keyboard.pressed(KeyCode::ArrowUp) {
                    direction += 1.0;
                }
                if keyboard.pressed(KeyCode::ArrowDown) {
                    direction -= 1.0;
                }
            }
            _ => {}
        }

        transform.translation.y += direction * PADDLE_SPEED * time.delta_secs();

        let limit = WINDOW_HEIGHT / 2.0 - PADDLE_HEIGHT / 2.0;

        transform.translation.y = transform.translation.y.clamp(-limit, limit);
    }
}

fn computer_paddle_movement(
    time: Res<Time>,
    mut queries: ParamSet<(
        Query<&Transform, (With<Ball>, Without<Paddle>)>,
        Query<&mut Transform, (With<ComputerPaddle>, Without<HumanPaddle>)>,
    )>,
) {
    let ball_y = {
        let ball_query = queries.p0();
        let ball_transform = ball_query.single().unwrap();
        ball_transform.translation.y
    };
    let mut paddle_query = queries.p1();
    let mut paddle_transform = paddle_query.single_mut().unwrap();

    let distance = ball_y - paddle_transform.translation.y;

    if distance.abs() > COMPUTER_DEAD_ZONE {
        let max_step = COMPUTER_PADDLE_SPEED * time.delta_secs();
        paddle_transform.translation.y += distance.clamp(-max_step, max_step);
    }

    let limit = WINDOW_HEIGHT / 2.0 - PADDLE_HEIGHT / 2.0;
    paddle_transform.translation.y = paddle_transform.translation.y.clamp(-limit, limit);
}

fn ball_movement(time: Res<Time>, mut query: Query<(&mut Transform, &Ball)>) {
    for (mut transform, ball) in &mut query {
        transform.translation.x += ball.velocity.x * time.delta_secs();

        transform.translation.y += ball.velocity.y * time.delta_secs();
    }
}

fn ball_collision(
    mut score: ResMut<Score>,
    mut ball_query: Query<(&mut Ball, &mut Transform), Without<Paddle>>,
    paddle_query: Query<&Transform, (With<Paddle>, Without<Ball>)>,
) {
    let (mut ball, mut ball_transform) = ball_query.single_mut().unwrap();

    // Üst-alt duvar
    let top = WINDOW_HEIGHT / 2.0;
    let bottom = -WINDOW_HEIGHT / 2.0;

    if ball_transform.translation.y + BALL_SIZE / 2.0 > top
        || ball_transform.translation.y - BALL_SIZE / 2.0 < bottom
    {
        ball.velocity.y *= -1.0;
    }

    // Raket çarpışmaları
    for paddle_transform in &paddle_query {
        let dx = (ball_transform.translation.x - paddle_transform.translation.x).abs();

        let dy = (ball_transform.translation.y - paddle_transform.translation.y).abs();

        if dx < (PADDLE_WIDTH + BALL_SIZE) / 2.0 && dy < (PADDLE_HEIGHT + BALL_SIZE) / 2.0 {
            ball.velocity.x *= -1.0;
        }
    }

    // Sayı olduysa resetle
    if ball_transform.translation.x > WINDOW_WIDTH / 2.0 {
        score.player += 1;
        ball_transform.translation = Vec3::ZERO;
        ball.velocity.x *= -1.0;
    } else if ball_transform.translation.x < -WINDOW_WIDTH / 2.0 {
        score.computer += 1;
        ball_transform.translation = Vec3::ZERO;
        ball.velocity.x *= -1.0;
    }
}

fn update_score_text(score: Res<Score>, mut query: Query<&mut Text, With<ScoreText>>) {
    if !score.is_changed() {
        return;
    }

    for mut text in &mut query {
        text.0 = format!("{} - {}", score.player, score.computer);
    }
}

fn update_fps_text(diagnostics: Res<DiagnosticsStore>, mut query: Query<&mut Text, With<FpsText>>) {
    let Some(fps) = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(Diagnostic::smoothed)
    else {
        return;
    };

    for mut text in &mut query {
        text.0 = format!("FPS: {fps:.0}");
    }
}
