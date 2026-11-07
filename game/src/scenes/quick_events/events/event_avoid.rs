use crate::sound_controller::SoundController;
use agb::display::object::{AffineMatrixObject, AffineMode, ObjectAffine, Sprite};
use agb::display::tiled::RegularBackground;
use agb::display::{AffineMatrix, GraphicsFrame, Priority};
use agb::fixnum::{Num, Vector2D, num, vec2};
use agb::input::{Button, ButtonController};
use agb::rng::RandomNumberGenerator;
use agb_eb_ext::prelude::create_filled_bg;
use agb_eb_ext::rng::next_range;
use resources::{bg_event, sprites_event};
use crate::Precise;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvoidVariant {
    Random,
    Chase,
}

const PLAYER_SPEED_FWD: Precise = num!(1.4);
const PLAYER_SPEED_TURN: Precise = num!(0.01);
const ENEMY_SPEED_FWD: Precise = num!(1.1);
const ENEMY_SPEED_TURN: Precise = num!(0.007);

const ARENA_MIN: Vector2D<Precise> = vec2(num!(10), num!(10));
const ARENA_MAX: Vector2D<Precise> = vec2(num!(202), num!(145));
const ARENA_CENTRE: Vector2D<Precise> = vec2(num!(117), num!(77));
/// Distance from the arena edge inside which a wandering enemy turns back towards the centre
const WANDER_MARGIN: Precise = num!(24);
/// How long (in frames) a wandering enemy holds one steering choice before picking another
const WANDER_TURN_MIN_FRAMES: u16 = 20;
const WANDER_TURN_MAX_FRAMES: u16 = 60;

const HULL: [Vector2D<Precise>; 3] = [
    vec2(num!(0), num!(-8)),
    vec2(num!(-8), num!(10)),
    vec2(num!(8), num!(10)),
];

struct Actor {
    sprite: &'static Sprite,
    pos: Vector2D<Precise>,
    angle: Precise,
}

impl Actor {
    fn new_player() -> Actor {
        Actor {
            sprite: sprites_event::EVENT_AVOID_PLAYER.sprite(0),
            pos: vec2(num!(64), num!(60)),
            angle: num!(0.5),
        }
    }

    fn new_enemy() -> Actor {
        Actor {
            sprite: sprites_event::EVENT_AVOID_ENEMY.sprite(0),
            pos: vec2(num!(128), num!(80)),
            angle: num!(0),
        }
    }

    /// Unit vector the actor is facing (angle 0 faces up the screen)
    fn forward(&self) -> Vector2D<Precise> {
        vec2(-self.angle.sin(), -self.angle.cos())
    }

    fn move_forward(&mut self, speed: Precise) {
        self.pos += self.forward() * speed;
        self.pos = vec2(
            self.pos.x.clamp(ARENA_MIN.x, ARENA_MAX.x),
            self.pos.y.clamp(ARENA_MIN.y, ARENA_MAX.y),
        );
    }

    /// Turn by up to `speed` so that the actor faces `target`
    fn steer_towards(&mut self, target: Vector2D<Precise>, speed: Precise) {
        let fwd = self.forward();
        let to_target = target - self.pos;
        // Sign of the 2D cross product tells which side of our heading the target is on
        let cross = fwd.x * to_target.y - fwd.y * to_target.x;
        if cross > num!(0) {
            self.angle -= speed;
        } else if cross < num!(0) {
            self.angle += speed;
        }
    }

    fn hull(&self) -> [Vector2D<Precise>; 3] {
        let (sin, cos) = (self.angle.sin(), self.angle.cos());
        HULL.map(|v| self.pos + vec2(v.x * cos + v.y * sin, v.y * cos - v.x * sin))
    }

    fn show(&self, frame: &mut GraphicsFrame) {
        let matrix = AffineMatrixObject::new(
            AffineMatrix::from_rotation(self.angle)
                * AffineMatrix::from_scale(vec2(num!(3), num!(3))),
        );
        ObjectAffine::new(self.sprite, matrix, AffineMode::Affine)
            .set_pos(self.pos.trunc() - vec2(32, 32))
            .show(frame);
    }
}

enum EnemyBrain {
    Chase,
    Wander {
        rng: RandomNumberGenerator,
        turn_dir: i8,
        frames_left: u16,
    },
}

impl EnemyBrain {
    fn new(variant: AvoidVariant, rng: RandomNumberGenerator) -> Self {
        match variant {
            AvoidVariant::Chase => EnemyBrain::Chase,
            AvoidVariant::Random => EnemyBrain::Wander {
                rng,
                turn_dir: 0,
                frames_left: 0,
            },
        }
    }

    fn update(&mut self, enemy: &mut Actor, player: &Actor) {
        match self {
            EnemyBrain::Chase => enemy.steer_towards(player.pos, ENEMY_SPEED_TURN),
            EnemyBrain::Wander {
                rng,
                turn_dir,
                frames_left,
            } => {
                if *frames_left == 0 {
                    *turn_dir = next_range(rng, -1i8..=1);
                    *frames_left = next_range(rng, WANDER_TURN_MIN_FRAMES..=WANDER_TURN_MAX_FRAMES);
                }
                *frames_left -= 1;

                let near_edge = enemy.pos.x < ARENA_MIN.x + WANDER_MARGIN
                    || enemy.pos.x > ARENA_MAX.x - WANDER_MARGIN
                    || enemy.pos.y < ARENA_MIN.y + WANDER_MARGIN
                    || enemy.pos.y > ARENA_MAX.y - WANDER_MARGIN;
                if near_edge {
                    enemy.steer_towards(ARENA_CENTRE, ENEMY_SPEED_TURN * 2);
                } else {
                    enemy.angle += ENEMY_SPEED_TURN * (*turn_dir as i32);
                }
            }
        }
        enemy.move_forward(ENEMY_SPEED_FWD);
    }
}

pub struct EventAvoidState {
    bg: RegularBackground,
    player: Actor,
    enemy: Actor,
    enemy_brain: EnemyBrain,
    has_failed: bool,
}

impl EventAvoidState {
    pub fn new(variant: AvoidVariant, rng: RandomNumberGenerator) -> Self {
        Self {
            bg: create_filled_bg(&bg_event::avoid, Priority::P1),
            player: Actor::new_player(),
            enemy: Actor::new_enemy(),
            enemy_brain: EnemyBrain::new(variant, rng),
            has_failed: false,
        }
    }
}

impl EventAvoidState {
    pub fn has_failed(&self) -> bool {
        self.has_failed
    }

    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) {
        if self.has_failed {
            return;
        }

        if button_controller.is_pressed(Button::Right) {
            self.player.angle -= PLAYER_SPEED_TURN;
        } else if button_controller.is_pressed(Button::Left) {
            self.player.angle += PLAYER_SPEED_TURN;
        }
        self.player.move_forward(PLAYER_SPEED_FWD);

        self.enemy_brain.update(&mut self.enemy, &self.player);

        if hulls_touch(&self.player.hull(), &self.enemy.hull()) {
            self.has_failed = true;
        }
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg.show(frame);
        self.player.show(frame);
        self.enemy.show(frame);
    }
}

fn hulls_touch(a: &[Vector2D<Precise>; 3], b: &[Vector2D<Precise>; 3]) -> bool {
    !has_separating_axis(a, b) && !has_separating_axis(b, a)
}

fn has_separating_axis(a: &[Vector2D<Precise>; 3], b: &[Vector2D<Precise>; 3]) -> bool {
    [(0, 1), (1, 2), (2, 0)].into_iter().any(|(i, j)| {
        let edge = a[j] - a[i];
        let axis = vec2(-edge.y, edge.x);
        let (a_min, a_max) = project(a, axis);
        let (b_min, b_max) = project(b, axis);
        a_max < b_min || b_max < a_min
    })
}

fn project(points: &[Vector2D<Precise>; 3], axis: Vector2D<Precise>) -> (Precise, Precise) {
    let mut min = points[0].dot(axis);
    let mut max = min;
    for p in &points[1..] {
        let d = p.dot(axis);
        min = min.min(d);
        max = max.max(d);
    }
    (min, max)
}
