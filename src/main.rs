use bevy::prelude::*;

const WINDOW_WIDTH: f32 = 1280.0;
const WINDOW_HEIGHT: f32 = 720.0;

const PADDLE_SPEED: f32 = 500.0;
const BALL_SPEED: f32 = 400.0;

const PADDLE_WIDTH: f32 = 20.0;
const PADDLE_HEIGHT: f32 = 120.0;

const BALL_SIZE: f32 = 20.0;

#[derive(Component)]
struct Paddle {
    player: u8,
}

#[derive(Component)]
struct Ball {
    velocity: Vec2,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Rust Pong".into(),
                resolution: (WINDOW_WIDTH, WINDOW_HEIGHT).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, (paddle_movement, ball_movement, ball_collision))
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    // Sol raket
    commands.spawn((
        Sprite::from_color(Color::WHITE, Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT)),
        Transform::from_xyz(-550.0, 0.0, 0.0),
        Paddle { player: 1 },
    ));

    // Sağ raket
    commands.spawn((
        Sprite::from_color(Color::WHITE, Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT)),
        Transform::from_xyz(550.0, 0.0, 0.0),
        Paddle { player: 2 },
    ));

    // Top
    commands.spawn((
        Sprite::from_color(Color::srgb(1.0, 1.0, 0.0), Vec2::splat(BALL_SIZE)),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Ball {
            velocity: Vec2::new(BALL_SPEED, BALL_SPEED),
        },
    ));
}

fn paddle_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&Paddle, &mut Transform)>,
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

fn ball_movement(time: Res<Time>, mut query: Query<(&mut Transform, &Ball)>) {
    for (mut transform, ball) in &mut query {
        transform.translation.x += ball.velocity.x * time.delta_secs();

        transform.translation.y += ball.velocity.y * time.delta_secs();
    }
}

fn ball_collision(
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
    if ball_transform.translation.x.abs() > WINDOW_WIDTH / 2.0 {
        ball_transform.translation = Vec3::ZERO;
        ball.velocity.x *= -1.0;
    }
}
