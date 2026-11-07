use crate::palettes::PaletteKind;
use crate::sound_controller::SoundController;
use agb::display::tiled::RegularBackground;
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::{Num, Vector2D, num, vec2};
use agb::input::{Button, ButtonController};
use agb::rng::RandomNumberGenerator;
use agb_eb_ext::prelude::{ShowTag, create_filled_bg};
use agb_eb_ext::rng::next_in;
use resources::{bg_event, sprites_event};
use crate::Precise;

const START: Vector2D<Precise> = vec2(num!(23), num!(86));
const END: Vector2D<Precise> = vec2(num!(183), num!(86));

const BASE_SPEED: Precise = num!(2.4);
const HALF_SPAN: Precise = num!(80);
const INV_HALF_SPAN: Precise = num!(0.0125);
const CURVE_MIN_SCALE: Precise = num!(0.5);
const CURVE_RANGE_SCALE: Precise = num!(1.5);
const SLOPE_FAST_SCALE: Precise = num!(1.8);
const SLOPE_SLOW_SCALE: Precise = num!(0.7);
const TAP_TOLERANCE: Precise = num!(6);

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum StopVariant {
    Flat,
    Curve,
    Slope,
}

pub struct EventStopState {
    bg: RegularBackground,
    variant: StopVariant,
    target_pos: Vector2D<Precise>,
    moving_right: bool,
    poker_pos: Vector2D<Precise>,
    stopped: bool,
}

impl EventStopState {
    pub fn new(variant: StopVariant, mut rng: RandomNumberGenerator) -> Self {
        let x = next_in(&mut rng, 120) + 60;
        Self {
            bg: create_filled_bg(&bg_event::tat, Priority::P1),
            variant,
            target_pos: START,
            moving_right: true,
            poker_pos: vec2(Precise::new(x as i32), num!(66)),
            stopped: false,
        }
    }
}

impl EventStopState {
    pub fn init(&mut self, frame: &mut GraphicsFrame, sound_controller: &mut SoundController) {
        PaletteKind::Events.update(frame);
    }

    pub fn has_failed(&self) -> bool {
        let distance = (self.target_pos.x - self.poker_pos.x).abs();
        distance <= TAP_TOLERANCE
    }

    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) {
        if self.stopped {
            return;
        }

        self.move_target();

        if button_controller.is_just_pressed(Button::A) {
            self.stopped = true;
        }
    }

    fn target_speed(&self) -> Precise {
        match self.variant {
            StopVariant::Flat => BASE_SPEED,
            StopVariant::Curve => {
                let centre_x = START.x + HALF_SPAN;
                let from_centre =
                    ((self.target_pos.x - centre_x).abs() * INV_HALF_SPAN).clamp(num!(0), num!(1));
                BASE_SPEED * (CURVE_MIN_SCALE + CURVE_RANGE_SCALE * from_centre)
            }
            StopVariant::Slope => {
                if self.moving_right {
                    BASE_SPEED * SLOPE_FAST_SCALE
                } else {
                    BASE_SPEED * SLOPE_SLOW_SCALE
                }
            }
        }
    }

    fn move_target(&mut self) {
        let speed = self.target_speed();
        if self.moving_right {
            self.target_pos.x += speed;
            if self.target_pos.x >= END.x {
                self.target_pos.x = END.x;
                self.moving_right = false;
            }
        } else {
            self.target_pos.x -= speed;
            if self.target_pos.x <= START.x {
                self.target_pos.x = START.x;
                self.moving_right = true;
            }
        }
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg.show(frame);
        let mut poker_pos = self.poker_pos.trunc();
        if self.stopped {
            poker_pos += vec2(0, 8);
        }
        sprites_event::EVENT_TAT_POKER.show(0, poker_pos, frame);
        sprites_event::EVENT_TAT_MOVER.show(0, self.target_pos.trunc(), frame);
    }
}
