use crate::sound_controller::SoundController;
use agb::display::object::{AffineMatrixObject, AffineMode, ObjectAffine, Sprite};
use agb::display::tiled::RegularBackground;
use agb::display::{AffineMatrix, GraphicsFrame, Priority};
use agb::fixnum::{Num, Vector2D, num, vec2};
use agb::input::{Button, ButtonController};
use agb::rng::RandomNumberGenerator;
use agb_eb_ext::prelude::{create_filled_bg, Direction, RandomRange};
use agb_eb_ext::rng::next_range;
use arrayvec::ArrayVec;
use resources::{bg_event, sprites_event};
use crate::Precise;

const FALL_SPEED: Precise = num!(1);
const FALL_HARD_SPEED: Precise = num!(1.3);
const FALL_HORI_SPEED: Precise = num!(0.3);
const PLAYER_SPEED: Precise = num!(2);
const FALL_FLOOR: Precise = num!(140);

struct Faller {
    pos: Vector2D<Precise>,
    delta: Vector2D<Precise>,
}

impl Faller {
    pub fn new(pos: Vector2D<Precise>, delta: Vector2D<Precise>) -> Self {
        Self { pos, delta }
    }
}

impl Faller {
    pub fn update(&mut self) {

    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        if self.pos.y > num!(-16) {

        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatchVariant {
    Easy,
    Medium,
    Hard,
}

pub struct Player {
    pos: Vector2D<Precise>,
    caught_count: u8
}

pub struct EventCatchState {
    bg: RegularBackground,
    fallers: ArrayVec<Faller, 2>,
}

impl EventCatchState {
    pub fn new(variant: CatchVariant, mut rng: RandomNumberGenerator) -> Self {
        let mut fallers = ArrayVec::new();
        match variant {
            CatchVariant::Easy =>  {
                let x= (40..200).random(&mut rng);
                let y= (-30..-60).random(&mut rng);
                fallers.push(
                    Faller::new(
                        vec2(Precise::from_raw(x), Precise::from_raw(y)),
                        vec2(num!(0), FALL_SPEED),
                    )
                );
            }
            CatchVariant::Medium => {
                let x= (40..200).random(&mut rng);
                let y= (-30..-60).random(&mut rng);
                fallers.push(
                    Faller::new(
                        vec2(Precise::from_raw(x), Precise::from_raw(y)),
                        vec2(num!(0), FALL_SPEED),
                    )
                );
                let x= (40..200).random(&mut rng);
                let y= (-80..-120).random(&mut rng);
                fallers.push(
                    Faller::new(
                        vec2(Precise::from_raw(x), Precise::from_raw(y)),
                        vec2(FALL_HORI_SPEED, FALL_SPEED),
                    )
                );
            }
            CatchVariant::Hard => {
                let x= (40..200).random(&mut rng);
                let y= (-30..-60).random(&mut rng);
                fallers.push(
                    Faller::new(
                        vec2(Precise::from_raw(x), Precise::from_raw(y)),
                        vec2(FALL_HORI_SPEED, FALL_HARD_SPEED),
                    )
                );
                let x= (40..200).random(&mut rng);
                let y= (-90..-120).random(&mut rng);
                fallers.push(
                    Faller::new(
                        vec2(Precise::from_raw(x), Precise::from_raw(y)),
                        vec2(FALL_HORI_SPEED, FALL_HARD_SPEED),
                    )
                );
            }
        }

        Self {
            bg: create_filled_bg(&bg_event::avoid, Priority::P1),
            fallers,
        }
    }
}

impl EventCatchState {
    pub fn has_failed(&self) -> bool {
        !self.fallers.is_empty()
    }

    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) {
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
