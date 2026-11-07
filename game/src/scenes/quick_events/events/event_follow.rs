use crate::palettes::PaletteKind;
use crate::scenes::quick_events::EventSceneAction;
use crate::sound_controller::SoundController;
use agb::display::object::Tag;
use agb::display::tiled::RegularBackground;
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::{Num, Rect, Vector2D, num, vec2};
use agb::input::ButtonController;
use agb_eb_ext::prelude::{Direction, ShowTag, create_filled_bg};
use core::ops::{Add, Sub};
use resources::{bg_event, sprites_event};

type Precise = Num<i32, 12>;

const PLAYER_SPEED: Precise = num!(2);
const ENEMY_SPEED: Precise = num!(1);
const DIAGONAL_SCALE: Precise = num!(0.707);
const TARGET_SIZE: Precise = num!(16);
const PLAYER_SIZE: Precise = num!(8);

const ARENA_MIN: Vector2D<Precise> = vec2(num!(10), num!(10));
const ARENA_MAX: Vector2D<Precise> = vec2(num!(200), num!(145));

struct Player {
    tag: &'static Tag,
    pos: Vector2D<Precise>,
    facing: Direction,
}

impl Player {
    fn new() -> Player {
        Player {
            tag: &sprites_event::EVENT_FOLLOW_PLAYER,
            pos: vec2(num!(100), num!(64)),
            facing: Direction::Right,
        }
    }

    fn show(&self, frame: &mut GraphicsFrame) {
        match self.facing {
            Direction::Up => {
                self.tag.show(0, self.pos.trunc(), frame);
            }
            Direction::Down => {
                self.tag.show(1, self.pos.trunc(), frame);
            }
            Direction::Left => {
                self.tag.show(2, self.pos.trunc(), frame);
            }
            Direction::Right => {
                self.tag.show(3, self.pos.trunc(), frame);
            }
        }
    }
}

pub struct EventFollowState {
    bg: RegularBackground,
    player: Player,
    target_pos: Vector2D<Precise>,
    on_target: bool,
}

impl EventFollowState {
    pub fn new() -> Self {
        Self {
            bg: create_filled_bg(&bg_event::avoid, Priority::P1),
            player: Player::new(),
            target_pos: vec2(num!(180), num!(80)),
            on_target: false,
        }
    }
}

impl EventFollowState {
    pub fn init(&mut self, frame: &mut GraphicsFrame, sound_controller: &mut SoundController) {
        PaletteKind::Events.update(frame);
    }

    pub fn has_failed(&self) -> bool {
        !self.on_target
    }

    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) -> Option<EventSceneAction> {
        if let Some(dir) = Direction::from_input(button_controller) {
            self.player.facing = dir;
            match dir {
                Direction::Up => {
                    self.player.pos.y = self
                        .player
                        .pos
                        .y
                        .sub(PLAYER_SPEED)
                        .clamp(ARENA_MIN.y, ARENA_MAX.y);
                }
                Direction::Down => {
                    self.player.pos.y = self
                        .player
                        .pos
                        .y
                        .add(PLAYER_SPEED)
                        .clamp(ARENA_MIN.y, ARENA_MAX.y);
                }
                Direction::Left => {
                    self.player.pos.x = self
                        .player
                        .pos
                        .x
                        .sub(PLAYER_SPEED)
                        .clamp(ARENA_MIN.x, ARENA_MAX.x);
                }
                Direction::Right => {
                    self.player.pos.x = self
                        .player
                        .pos
                        .x
                        .add(PLAYER_SPEED)
                        .clamp(ARENA_MIN.x, ARENA_MAX.x);
                }
            }
        }

        self.flee_from_player();

        let target_rect = Rect::new(self.target_pos, vec2(num!(17), num!(17)));
        let player_rect = Rect::new(self.player.pos, vec2(num!(10), num!(10)));
        self.on_target = target_rect.touches(player_rect);

        None
    }

    fn flee_from_player(&mut self) {
        let half_target = TARGET_SIZE / 2;
        let half_player = PLAYER_SIZE / 2;
        let delta = (self.target_pos + vec2(half_target, half_target))
            - (self.player.pos + vec2(half_player, half_player));
        let abs_x = delta.x.abs();
        let abs_y = delta.y.abs();

        if abs_x == num!(0) && abs_y == num!(0) {
            return;
        }

        let sign = |v: Precise| -> Precise { if v < num!(0) { num!(-1) } else { num!(1) } };

        let step = if abs_x > abs_y * 2 {
            vec2(sign(delta.x) * ENEMY_SPEED, num!(0))
        } else if abs_y > abs_x * 2 {
            vec2(num!(0), sign(delta.y) * ENEMY_SPEED)
        } else {
            let diagonal = ENEMY_SPEED * DIAGONAL_SCALE;
            vec2(sign(delta.x) * diagonal, sign(delta.y) * diagonal)
        };

        let target_max = ARENA_MAX - vec2(TARGET_SIZE, TARGET_SIZE);
        self.target_pos = vec2(
            (self.target_pos.x + step.x).clamp(ARENA_MIN.x, target_max.x),
            (self.target_pos.y + step.y).clamp(ARENA_MIN.y, target_max.y),
        );
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg.show(frame);
        self.player.show(frame);

        if self.on_target {
            &sprites_event::EVENT_FOLLOW_VALID
        } else {
            &sprites_event::EVENT_FOLLOW_INVALID
        }
        .show(0, self.target_pos.trunc(), frame);
    }
}
