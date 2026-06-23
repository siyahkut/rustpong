use bevy::{
    diagnostic::{Diagnostic, DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    render::{
        render_asset::RenderAssetUsages,
        render_resource::{Extent3d, TextureDimension, TextureFormat},
    },
};
use std::time::{SystemTime, UNIX_EPOCH};

const WINDOW_WIDTH: f32 = 1280.0;
const WINDOW_HEIGHT: f32 = 720.0;

const PADDLE_SPEED: f32 = 500.0;
const COMPUTER_PADDLE_MIN_SPEED: f32 = 230.0;
const COMPUTER_PADDLE_MAX_SPEED: f32 = 410.0;
const COMPUTER_DEAD_ZONE: f32 = 18.0;
const COMPUTER_TRACKING_ERROR: f32 = 34.0;
const BALL_SPEED: f32 = 540.0;
const BALL_MAX_SPEED: f32 = 900.0;
const BALL_SPEEDUP_ON_HIT: f32 = 1.045;

const PADDLE_WIDTH: f32 = 20.0;
const PADDLE_HEIGHT: f32 = 120.0;
const HUMAN_COLOR: Color = Color::srgb(0.0, 0.45, 0.7);
const COMPUTER_COLOR: Color = Color::srgb(0.9, 0.62, 0.0);

const BALL_SIZE: f32 = 32.0;
const MIDDLE_PLAYER_WIDTH: f32 = 28.0;
const MIDDLE_PLAYER_HEIGHT: f32 = 82.0;
const MIDDLE_PLAYER_BASE_SPEED: f32 = 120.0;
const MIDDLE_PLAYER_NEAR_SPEED_BONUS: f32 = 360.0;
const MIDDLE_PLAYER_SPEED_DISTANCE: f32 = 520.0;
const MIDDLE_PLAYER_MAX_SCALE: f32 = 1.35;
const MAX_MIDDLE_PLAYERS_PER_SIDE: usize = 3;
const TREASURE_COUNT: usize = 1;
const TREASURE_SIZE: f32 = 44.0;
const TREASURE_ARM_THICKNESS: f32 = 14.0;
const CLOCK_SLOWDOWN: f32 = 0.72;
const BEHIND_HIT_SLOWDOWN: f32 = 0.45;
const BEHIND_MIN_SPEED: f32 = 300.0;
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
struct Treasure;

#[derive(Component, Clone, Copy)]
enum TreasureKind {
    Plus,
    Minus,
    Clock,
}

#[derive(Component)]
struct Ball {
    velocity: Vec2,
}

#[derive(Resource, Default)]
struct LastHit {
    player: PlayerOwner,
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum MiddleSpawnSide {
    Human,
    Computer,
}

impl MiddleSpawnSide {
    fn opponent(self) -> Self {
        match self {
            MiddleSpawnSide::Human => MiddleSpawnSide::Computer,
            MiddleSpawnSide::Computer => MiddleSpawnSide::Human,
        }
    }
}

#[derive(Clone, Copy, Default)]
enum PlayerOwner {
    #[default]
    Human,
    Computer,
}

fn main() {
    App::new()
        .insert_resource(Score::default())
        .insert_resource(LastHit::default())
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
                reset_game,
                (
                    paddle_movement,
                    computer_paddle_movement,
                    middle_player_movement,
                    ball_movement,
                    ball_collision,
                    update_score_text,
                    update_fps_text,
                ),
            )
                .chain(),
        )
        .run();
}

fn create_metallic_ball_texture(mut images: ResMut<Assets<Image>>) -> Handle<Image> {
    let tex_size = 128u32;
    let radius = (tex_size / 2) as f32 - 2.0;
    let center = tex_size as f32 / 2.0;
    let mut data = vec![0u8; (tex_size * tex_size * 4) as usize];

    for y in 0..tex_size {
        for x in 0..tex_size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let i = ((y * tex_size + x) * 4) as usize;

            if dist > radius {
                data[i + 3] = 0;
                continue;
            }

            let nx = dx / radius;
            let ny = dy / radius;
            let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();

            let lx = -0.4f32;
            let ly = -0.7f32;
            let lz = 0.6f32;
            let ln = (lx * lx + ly * ly + lz * lz).sqrt();
            let lx = lx / ln;
            let ly = ly / ln;
            let lz = lz / ln;

            let diff = (nx * lx + ny * ly + nz * lz).max(0.0);

            let hx = lx;
            let hy = ly;
            let hz = lz + 1.0;
            let hn = (hx * hx + hy * hy + hz * hz).sqrt();
            let (hx, hy, hz) = (hx / hn, hy / hn, hz / hn);
            let ndoth = (nx * hx + ny * hy + nz * hz).max(0.0);
            let spec = ndoth.powf(48.0);

            let norm = dist / radius;
            let edge = 1.0 - norm * 0.35;
            let light = (diff * 0.6 + 0.15) * edge + spec * 0.9;

            // Chrome metalik: hafif mavi-gri ton
            let r = ((180.0 * light) as u8).min(255);
            let g = ((195.0 * light) as u8).min(255);
            let b = ((215.0 * light) as u8).min(255);

            data[i] = r;
            data[i + 1] = g;
            data[i + 2] = b;
            data[i + 3] = 255;
        }
    }

    let image = Image::new(
        Extent3d { width: tex_size, height: tex_size, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );

    images.add(image)
}

fn setup(mut commands: Commands, images: ResMut<Assets<Image>>) {
    commands.spawn(Camera2d);

    spawn_borders(&mut commands);

    // Sol raket
    commands.spawn((
        Sprite::from_color(HUMAN_COLOR, Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT)),
        Transform::from_xyz(-550.0, 0.0, 0.0),
        Paddle { player: 1 },
        HumanPaddle,
    ));

    // Sağ raket (bilgisayar)
    commands.spawn((
        Sprite::from_color(COMPUTER_COLOR, Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT)),
        Transform::from_xyz(550.0, 0.0, 0.0),
        Paddle { player: 2 },
        ComputerPaddle,
    ));

    // Top
    let ball_texture = create_metallic_ball_texture(images);
    commands.spawn((
        Sprite {
            image: ball_texture,
            custom_size: Some(Vec2::splat(BALL_SIZE)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
        Ball {
            velocity: Vec2::new(BALL_SPEED, BALL_SPEED),
        },
    ));

    spawn_treasures(&mut commands);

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

fn spawn_treasures(commands: &mut Commands) {
    let mut rng = SimpleRng::from_time();

    for _ in 0..TREASURE_COUNT {
        spawn_treasure(&mut rng, commands);
    }
}

fn spawn_treasure(rng: &mut SimpleRng, commands: &mut Commands) {
    let x = rng.range(-120.0, 120.0);
    let y = rng.range(-240.0, 240.0);
    let kind = random_treasure_kind(rng);
    let color = match kind {
        TreasureKind::Plus => Color::srgb(1.0, 0.92, 0.25),
        TreasureKind::Minus => Color::srgb(1.0, 0.45, 0.25),
        TreasureKind::Clock => Color::srgb(0.55, 0.85, 1.0),
    };

    commands
        .spawn((Transform::from_xyz(x, y, 0.0), Treasure, kind))
        .with_children(|parent| {
            match kind {
                TreasureKind::Plus => {
                    parent.spawn((
                        Sprite::from_color(color, Vec2::new(TREASURE_SIZE, TREASURE_ARM_THICKNESS)),
                        Transform::from_xyz(0.0, 0.0, 0.0),
                    ));
                    parent.spawn((
                        Sprite::from_color(color, Vec2::new(TREASURE_ARM_THICKNESS, TREASURE_SIZE)),
                        Transform::from_xyz(0.0, 0.0, 0.0),
                    ));
                }
                TreasureKind::Minus => {
                    parent.spawn((
                        Sprite::from_color(color, Vec2::new(TREASURE_SIZE, TREASURE_ARM_THICKNESS)),
                        Transform::from_xyz(0.0, 0.0, 0.0),
                    ));
                }
                TreasureKind::Clock => {
                    parent.spawn((
                        Sprite::from_color(color, Vec2::new(TREASURE_SIZE, TREASURE_SIZE)),
                        Transform::from_xyz(0.0, 0.0, 0.0),
                    ));
                    parent.spawn((
                        Sprite::from_color(
                            Color::BLACK,
                            Vec2::new(TREASURE_ARM_THICKNESS * 0.45, TREASURE_SIZE * 0.35),
                        ),
                        Transform::from_xyz(0.0, TREASURE_SIZE * 0.12, 1.0),
                    ));
                    parent.spawn((
                        Sprite::from_color(
                            Color::BLACK,
                            Vec2::new(TREASURE_SIZE * 0.28, TREASURE_ARM_THICKNESS * 0.45),
                        ),
                        Transform::from_xyz(TREASURE_SIZE * 0.12, 0.0, 1.0),
                    ));
                }
            }
        });
}

fn random_treasure_kind(rng: &mut SimpleRng) -> TreasureKind {
    let roll = rng.next_f32();

    if roll < 0.5 {
        TreasureKind::Plus
    } else if roll < 0.78 {
        TreasureKind::Minus
    } else {
        TreasureKind::Clock
    }
}

fn spawn_middle_player(commands: &mut Commands, side: MiddleSpawnSide) {
    let mut rng = SimpleRng::from_time();

    spawn_middle_player_with(&mut rng, commands, side);
}

fn spawn_middle_player_with(rng: &mut SimpleRng, commands: &mut Commands, side: MiddleSpawnSide) {
    let mut x = match side {
        MiddleSpawnSide::Human => rng.range(80.0, 320.0),
        MiddleSpawnSide::Computer => rng.range(-320.0, -80.0),
    };
    let mut y = rng.range(-220.0, 220.0);

    if x.abs() < 80.0 && y.abs() < 80.0 {
        x += 140.0 * if x >= 0.0 { 1.0 } else { -1.0 };
        y += 90.0 * if y >= 0.0 { 1.0 } else { -1.0 };
    }

    commands.spawn((
        Sprite::from_color(
            middle_player_color(x, 0.0),
            Vec2::new(MIDDLE_PLAYER_WIDTH, MIDDLE_PLAYER_HEIGHT),
        ),
        Transform::from_xyz(x, y, 0.0),
        MiddlePlayer,
    ));
}

fn middle_player_color(x: f32, closeness: f32) -> Color {
    let glow = 0.25 * closeness;

    if x > 0.0 {
        Color::srgb(
            (0.0 + glow).min(1.0),
            (0.45 + glow).min(1.0),
            (0.7 + glow).min(1.0),
        )
    } else {
        Color::srgb(
            (0.9 + glow).min(1.0),
            (0.62 + glow).min(1.0),
            (0.0 + glow).min(1.0),
        )
    }
}

fn middle_player_side(x: f32) -> MiddleSpawnSide {
    if x > 0.0 {
        MiddleSpawnSide::Human
    } else {
        MiddleSpawnSide::Computer
    }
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
        Query<(&Transform, &Ball), Without<Paddle>>,
        Query<&mut Transform, (With<ComputerPaddle>, Without<HumanPaddle>)>,
    )>,
) {
    let (target_y, speed) = {
        let ball_query = queries.p0();
        let (ball_transform, ball) = ball_query.single().unwrap();
        let approach =
            ((ball_transform.translation.x + WINDOW_WIDTH / 2.0) / WINDOW_WIDTH).clamp(0.0, 1.0);
        let speed = COMPUTER_PADDLE_MIN_SPEED
            + (COMPUTER_PADDLE_MAX_SPEED - COMPUTER_PADDLE_MIN_SPEED) * approach;
        let tracking_error = COMPUTER_TRACKING_ERROR
            * (ball_transform.translation.x * 0.013 + ball_transform.translation.y * 0.021).sin();

        (
            ball_transform.translation.y + tracking_error,
            speed.min(ball.velocity.length() * 0.68),
        )
    };
    let mut paddle_query = queries.p1();
    let mut paddle_transform = paddle_query.single_mut().unwrap();

    let distance = target_y - paddle_transform.translation.y;

    if distance.abs() > COMPUTER_DEAD_ZONE {
        let max_step = speed * time.delta_secs();
        paddle_transform.translation.y += distance.clamp(-max_step, max_step);
    }

    let limit = WINDOW_HEIGHT / 2.0 - PADDLE_HEIGHT / 2.0;
    paddle_transform.translation.y = paddle_transform.translation.y.clamp(-limit, limit);
}

fn middle_player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut queries: ParamSet<(
        Query<&Transform, With<Ball>>,
        Query<(&mut Transform, &mut Sprite), With<MiddlePlayer>>,
    )>,
) {
    let ball_position = {
        let ball_query = queries.p0();
        ball_query.single().unwrap().translation.truncate()
    };

    let mut human_direction = 0.0;
    if keyboard.pressed(KeyCode::KeyW) {
        human_direction += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        human_direction -= 1.0;
    }

    let delta = time.delta_secs();
    let limit = WINDOW_HEIGHT / 2.0 - MIDDLE_PLAYER_HEIGHT / 2.0;
    let mut middle_player_query = queries.p1();

    for (mut transform, mut sprite) in &mut middle_player_query {
        let distance_to_ball = transform.translation.truncate().distance(ball_position);
        let closeness = 1.0 - (distance_to_ball / MIDDLE_PLAYER_SPEED_DISTANCE).clamp(0.0, 1.0);
        let speed = MIDDLE_PLAYER_BASE_SPEED + MIDDLE_PLAYER_NEAR_SPEED_BONUS * closeness;

        if transform.translation.x > 0.0 {
            transform.translation.y += human_direction * speed * delta;
        } else {
            let distance_y = ball_position.y - transform.translation.y;
            let max_step = speed * delta;
            transform.translation.y += distance_y.clamp(-max_step, max_step);
        }

        transform.translation.y = transform.translation.y.clamp(-limit, limit);
        transform.scale = Vec3::splat(1.0 + (MIDDLE_PLAYER_MAX_SCALE - 1.0) * closeness);
        sprite.color = middle_player_color(transform.translation.x, closeness);
    }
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
    mut queries: ParamSet<(
        Query<(&mut Ball, &mut Transform), With<Ball>>,
        Query<&mut Transform, With<Paddle>>,
        Query<Entity, With<Treasure>>,
    )>,
    mut commands: Commands,
) {
    if !keyboard.just_pressed(KeyCode::KeyR) {
        return;
    }

    score.player = 0;
    score.computer = 0;

    {
        let mut ball_query = queries.p0();
        let (mut ball, mut ball_transform) = ball_query.single_mut().unwrap();
        ball_transform.translation = Vec3::ZERO;
        ball.velocity = Vec2::new(BALL_SPEED, BALL_SPEED);
    }

    let mut paddle_query = queries.p1();
    for mut paddle_transform in &mut paddle_query {
        paddle_transform.translation.y = 0.0;
    }

    {
        let treasure_query = queries.p2();
        respawn_treasure(&mut commands, treasure_query.iter());
    }
}

fn ball_collision(
    mut commands: Commands,
    mut score: ResMut<Score>,
    mut last_hit: ResMut<LastHit>,
    mut ball_query: Query<(&mut Ball, &mut Transform), With<Ball>>,
    paddle_query: Query<(&Paddle, &Transform), Without<Ball>>,
    middle_player_query: Query<(Entity, &Transform), (With<MiddlePlayer>, Without<Ball>)>,
    treasure_query: Query<(Entity, &Transform, &TreasureKind), (With<Treasure>, Without<Ball>)>,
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
    for (paddle, paddle_transform) in &paddle_query {
        let did_hit = bounce_ball_from_body(
            &mut ball,
            &mut ball_transform,
            paddle_transform,
            Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT),
        );

        if did_hit {
            last_hit.player = if paddle.player == 1 {
                PlayerOwner::Human
            } else {
                PlayerOwner::Computer
            };
            aim_ball_at_opponent(&mut ball, last_hit.player);
        }
    }

    for (_, middle_player_transform) in &middle_player_query {
        let mx = middle_player_transform.translation.x;
        let s = middle_player_transform.scale.x;
        let bx = ball_transform.translation.x;
        let from_behind = (mx < 0.0 && bx > mx) || (mx > 0.0 && bx < mx);

        let did_hit = bounce_ball_from_body(
            &mut ball,
            &mut ball_transform,
            middle_player_transform,
            Vec2::new(MIDDLE_PLAYER_WIDTH * s, MIDDLE_PLAYER_HEIGHT * s),
        );

        if did_hit {
            let owner = match middle_player_side(mx) {
                MiddleSpawnSide::Human => PlayerOwner::Human,
                MiddleSpawnSide::Computer => PlayerOwner::Computer,
            };

            last_hit.player = owner;
            aim_ball_at_opponent(&mut ball, owner);

            if from_behind {
                ball.velocity = (ball.velocity * BEHIND_HIT_SLOWDOWN)
                    .clamp_length_min(BEHIND_MIN_SPEED);
            }
        }
    }

    for (treasure_entity, treasure_transform, treasure_kind) in &treasure_query {
        let did_hit = bounce_ball_from_body(
            &mut ball,
            &mut ball_transform,
            treasure_transform,
            Vec2::splat(TREASURE_SIZE),
        );

        if did_hit {
            let side = match last_hit.player {
                PlayerOwner::Human => MiddleSpawnSide::Human,
                PlayerOwner::Computer => MiddleSpawnSide::Computer,
            };

            commands.entity(treasure_entity).despawn();

            match *treasure_kind {
                TreasureKind::Plus => {
                    let side_piece_count = middle_player_query
                        .iter()
                        .filter(|(_, transform)| middle_player_side(transform.translation.x) == side)
                        .count();

                    if side_piece_count < MAX_MIDDLE_PLAYERS_PER_SIDE {
                        spawn_middle_player(&mut commands, side);
                    }
                }
                TreasureKind::Minus => {
                    let target_side = side.opponent();
                    if let Some((entity, _)) = middle_player_query
                        .iter()
                        .find(|(_, transform)| middle_player_side(transform.translation.x) == target_side)
                    {
                        commands.entity(entity).despawn();
                    }
                }
                TreasureKind::Clock => {
                    slow_down_ball(&mut ball);
                }
            }

            let mut rng = SimpleRng::from_time();
            spawn_treasure(&mut rng, &mut commands);
        }
    }

    // Sayı olduysa resetle
    let mut did_score = false;

    if ball_transform.translation.x > WINDOW_WIDTH / 2.0 {
        score.player += 1;
        ball_transform.translation = Vec3::ZERO;
        ball.velocity = Vec2::new(-BALL_SPEED, BALL_SPEED);
        did_score = true;
    } else if ball_transform.translation.x < -WINDOW_WIDTH / 2.0 {
        score.computer += 1;
        ball_transform.translation = Vec3::ZERO;
        ball.velocity = Vec2::new(BALL_SPEED, BALL_SPEED);
        did_score = true;
    }

    if did_score {
        respawn_treasure(
            &mut commands,
            treasure_query
                .iter()
                .map(|(treasure_entity, _, _)| treasure_entity),
        );
    }
}

fn respawn_treasure(commands: &mut Commands, treasure_entities: impl Iterator<Item = Entity>) {
    for entity in treasure_entities {
        commands.entity(entity).despawn();
    }

    let mut rng = SimpleRng::from_time();
    spawn_treasure(&mut rng, commands);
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
            speed_up_ball(ball);
        }
    } else {
        let direction = if offset.y >= 0.0 { 1.0 } else { -1.0 };
        ball_transform.translation.y += overlap_y * direction;

        if ball.velocity.y.signum() != direction {
            ball.velocity.y *= -1.0;
            speed_up_ball(ball);
        }
    }

    // Köşeye yakın vuruşlarda top o yöne hafif yönelsin
    let corner_strength = overlap_x.min(overlap_y) / overlap_x.max(overlap_y);
    if corner_strength > 0.15 {
        ball.velocity.x += offset.x.signum() * corner_strength * 45.0;
        ball.velocity.y += offset.y.signum() * corner_strength * 45.0;
    }

    true
}

fn speed_up_ball(ball: &mut Ball) {
    let speed = ball.velocity.length();

    if speed > 0.0 && speed < BALL_MAX_SPEED {
        ball.velocity = (ball.velocity * BALL_SPEEDUP_ON_HIT).clamp_length_max(BALL_MAX_SPEED);
    }
}

fn slow_down_ball(ball: &mut Ball) {
    let speed = ball.velocity.length();

    if speed > BALL_SPEED {
        ball.velocity = (ball.velocity * CLOCK_SLOWDOWN).clamp_length_min(BALL_SPEED);
    }
}

fn aim_ball_at_opponent(ball: &mut Ball, owner: PlayerOwner) {
    let x_speed = ball.velocity.x.abs().max(BALL_SPEED * 0.55);

    ball.velocity.x = match owner {
        PlayerOwner::Human => x_speed,
        PlayerOwner::Computer => -x_speed,
    };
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
