use bevy::{
    diagnostic::{Diagnostic, DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};
use std::time::{SystemTime, UNIX_EPOCH};

const WINDOW_WIDTH: f32 = 1280.0;
const WINDOW_HEIGHT: f32 = 720.0;

const PADDLE_SPEED: f32 = 500.0;
const COMPUTER_PADDLE_SPEED: f32 = 430.0;
const COMPUTER_DEAD_ZONE: f32 = 8.0;
const BALL_SPEED: f32 = 400.0;

const PADDLE_WIDTH: f32 = 20.0;
const PADDLE_HEIGHT: f32 = 120.0;

const BALL_SIZE: f32 = 20.0;
const MIDDLE_PLAYER_COUNT: usize = 2;
const MIDDLE_PLAYER_WIDTH: f32 = 28.0;
const MIDDLE_PLAYER_HEIGHT: f32 = 82.0;
const BORDER_THICKNESS: f32 = 4.0;

#[derive(Component)]
struct Paddle {
    player: u8,
}

#[derive(Component)]
struct HumanPaddle;

#[derive(Component)]
struct ComputerPaddle;

#[derive(Component)]
struct MiddlePlayer;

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
                reset_game,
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

    spawn_borders(&mut commands);

    // Sol raket
    commands.spawn((
        Sprite::from_color(
            Color::srgb(0.15, 0.9, 0.45),
            Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT),
        ),
        Transform::from_xyz(-550.0, 0.0, 0.0),
        Paddle { player: 1 },
        HumanPaddle,
    ));

    // Sağ raket (bilgisayar)
    commands.spawn((
        Sprite::from_color(
            Color::srgb(1.0, 0.25, 0.35),
            Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT),
        ),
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

    spawn_middle_players(&mut commands);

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

fn spawn_borders(commands: &mut Commands) {
    let color = Color::srgb(0.35, 0.35, 0.35);
    let half_width = WINDOW_WIDTH / 2.0;
    let half_height = WINDOW_HEIGHT / 2.0;

    commands.spawn((
        Sprite::from_color(color, Vec2::new(WINDOW_WIDTH, BORDER_THICKNESS)),
        Transform::from_xyz(0.0, half_height, 0.0),
    ));

    commands.spawn((
        Sprite::from_color(color, Vec2::new(WINDOW_WIDTH, BORDER_THICKNESS)),
        Transform::from_xyz(0.0, -half_height, 0.0),
    ));

    commands.spawn((
        Sprite::from_color(color, Vec2::new(BORDER_THICKNESS, WINDOW_HEIGHT)),
        Transform::from_xyz(-half_width, 0.0, 0.0),
    ));

    commands.spawn((
        Sprite::from_color(color, Vec2::new(BORDER_THICKNESS, WINDOW_HEIGHT)),
        Transform::from_xyz(half_width, 0.0, 0.0),
    ));
}

fn spawn_middle_players(commands: &mut Commands) {
    let mut rng = SimpleRng::from_time();

    for index in 0..MIDDLE_PLAYER_COUNT {
        let color = if index % 2 == 0 {
            Color::srgb(0.2, 0.85, 1.0)
        } else {
            Color::srgb(1.0, 0.35, 0.45)
        };

        spawn_middle_player_with(&mut rng, commands, color);
    }
}

fn spawn_middle_player(commands: &mut Commands) {
    let mut rng = SimpleRng::from_time();
    let color = if rng.next_f32() > 0.5 {
        Color::srgb(0.2, 0.85, 1.0)
    } else {
        Color::srgb(1.0, 0.35, 0.45)
    };

    spawn_middle_player_with(&mut rng, commands, color);
}

fn spawn_middle_player_with(rng: &mut SimpleRng, commands: &mut Commands, color: Color) {
    let mut x = rng.range(-320.0, 320.0);
    let mut y = rng.range(-220.0, 220.0);

    if x.abs() < 80.0 && y.abs() < 80.0 {
        x += 140.0 * if x >= 0.0 { 1.0 } else { -1.0 };
        y += 90.0 * if y >= 0.0 { 1.0 } else { -1.0 };
    }

    commands.spawn((
        Sprite::from_color(color, Vec2::new(MIDDLE_PLAYER_WIDTH, MIDDLE_PLAYER_HEIGHT)),
        Transform::from_xyz(x, y, 0.0),
        MiddlePlayer,
    ));
}

struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn from_time() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos() as u64)
            .unwrap_or(0x5eed);

        Self { state: seed }
    }

    fn next_f32(&mut self) -> f32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;

        (self.state as f64 / u64::MAX as f64) as f32
    }

    fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_f32()
    }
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

fn reset_game(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut score: ResMut<Score>,
    mut ball_query: Query<(&mut Ball, &mut Transform), With<Ball>>,
    mut human_paddle_query: Query<&mut Transform, (With<HumanPaddle>, Without<ComputerPaddle>)>,
    mut computer_paddle_query: Query<&mut Transform, (With<ComputerPaddle>, Without<HumanPaddle>)>,
) {
    if !keyboard.just_pressed(KeyCode::KeyR) {
        return;
    }

    score.player = 0;
    score.computer = 0;

    let (mut ball, mut ball_transform) = ball_query.single_mut().unwrap();
    ball_transform.translation = Vec3::ZERO;
    ball.velocity = Vec2::new(BALL_SPEED, BALL_SPEED);

    let mut human_paddle_transform = human_paddle_query.single_mut().unwrap();
    human_paddle_transform.translation.y = 0.0;

    let mut computer_paddle_transform = computer_paddle_query.single_mut().unwrap();
    computer_paddle_transform.translation.y = 0.0;
}

fn ball_collision(
    mut commands: Commands,
    mut score: ResMut<Score>,
    mut ball_query: Query<(&mut Ball, &mut Transform), With<Ball>>,
    paddle_query: Query<&Transform, (With<Paddle>, Without<Ball>)>,
    middle_player_query: Query<(Entity, &Transform), (With<MiddlePlayer>, Without<Ball>)>,
) {
    let (mut ball, mut ball_transform) = ball_query.single_mut().unwrap();

    // Üst-alt duvar
    let top = WINDOW_HEIGHT / 2.0 - BALL_SIZE / 2.0;
    let bottom = -WINDOW_HEIGHT / 2.0 + BALL_SIZE / 2.0;

    if ball_transform.translation.y > top {
        ball_transform.translation.y = top;
        if ball.velocity.y > 0.0 {
            ball.velocity.y *= -1.0;
        }
    } else if ball_transform.translation.y < bottom {
        ball_transform.translation.y = bottom;
        if ball.velocity.y < 0.0 {
            ball.velocity.y *= -1.0;
        }
    }

    // Raket çarpışmaları
    for paddle_transform in &paddle_query {
        bounce_ball_from_body(
            &mut ball,
            &mut ball_transform,
            paddle_transform,
            Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT),
        );
    }

    for (middle_player_entity, middle_player_transform) in &middle_player_query {
        let did_hit = bounce_ball_from_body(
            &mut ball,
            &mut ball_transform,
            middle_player_transform,
            Vec2::new(MIDDLE_PLAYER_WIDTH, MIDDLE_PLAYER_HEIGHT),
        );

        if did_hit {
            commands.entity(middle_player_entity).despawn();
            spawn_middle_player(&mut commands);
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

fn bounce_ball_from_body(
    ball: &mut Ball,
    ball_transform: &mut Transform,
    body_transform: &Transform,
    body_size: Vec2,
) -> bool {
    let offset = ball_transform.translation - body_transform.translation;
    let overlap_x = (body_size.x + BALL_SIZE) / 2.0 - offset.x.abs();
    let overlap_y = (body_size.y + BALL_SIZE) / 2.0 - offset.y.abs();

    if overlap_x <= 0.0 || overlap_y <= 0.0 {
        return false;
    }

    if overlap_x < overlap_y {
        let direction = if offset.x >= 0.0 { 1.0 } else { -1.0 };
        ball_transform.translation.x += overlap_x * direction;

        if ball.velocity.x.signum() != direction {
            ball.velocity.x *= -1.0;
        }
    } else {
        let direction = if offset.y >= 0.0 { 1.0 } else { -1.0 };
        ball_transform.translation.y += overlap_y * direction;

        if ball.velocity.y.signum() != direction {
            ball.velocity.y *= -1.0;
        }
    }

    true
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
