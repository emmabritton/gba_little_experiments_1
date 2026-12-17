use crate::sound_controller::SoundController;
use agb::display::tiled::RegularBackground;
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::{Vector2D, vec2};
use agb::input::{Button, ButtonController};
use agb_eb_ext::prelude::{ShowTag, create_filled_bg};
use resources::{bg_event, sprites_event};

const PLAYER_START_X: i32 = 4;
const PLAYER_Y: i32 = 116;
const STAGE_CLOSED: u8 = 0;
const STAGE_PARTIAL1: u8 = 1;
const STAGE_PARTIAL2: u8 = 2;
const STAGE_OPEN: u8 = 3;
const STAGE_FAILED: u8 = 4;
const EYE_POS: Vector2D<i32> = vec2(88, 39);

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum SneakVariant {
    Normal,
    Hard,
}

impl SneakVariant {
    fn time_for_next_stage(self, current_stage: u8) -> u8 {
        match self {
            SneakVariant::Normal => match current_stage {
                STAGE_OPEN => 20,
                STAGE_CLOSED => 60,
                _ => 24,
            },
            SneakVariant::Hard => match current_stage {
                STAGE_OPEN => 30,
                STAGE_CLOSED => 30,
                _ => 16,
            },
        }
    }
}

struct Eye {
    stage: u8,
    opening: bool,
    time_to_next_stage: u8,
    variant: SneakVariant,
}

impl Eye {
    fn new(variant: SneakVariant) -> Eye {
        Eye {
            stage: 0,
            opening: true,
            time_to_next_stage: 20,
            variant,
        }
    }

    fn update(&mut self) {
        if self.time_to_next_stage > 0 {
            self.time_to_next_stage -= 1;
        } else {
            self.update_stage();
            self.time_to_next_stage = self.variant.time_for_next_stage(self.stage);
        }
    }

    fn update_stage(&mut self) {
        if self.opening {
            if self.stage == STAGE_OPEN {
                self.opening = false;
                self.stage = STAGE_PARTIAL2;
            } else {
                self.stage += 1;
            }
        } else {
            if self.stage == STAGE_CLOSED {
                self.opening = true;
                self.stage = STAGE_PARTIAL1;
            } else {
                self.stage -= 1;
            }
        }
    }

    fn set_has_failed(&mut self) {
        self.stage = STAGE_FAILED;
    }

    fn show(&self, frame: &mut GraphicsFrame) {
        sprites_event::EVENT_SNEAK_EYE.show(self.stage as usize, EYE_POS, frame);
    }
}

struct Player {
    position: Vector2D<i32>,
    frame: u8,
    frame_timer: u8,
}

impl Player {
    fn new() -> Player {
        Player {
            frame: 0,
            position: vec2(PLAYER_START_X, PLAYER_Y),
            frame_timer: 0,
        }
    }

    fn advance(&mut self) {
        if self.frame == 0 {
            self.frame = 1;
        }
        self.frame_timer += 1;
        if self.frame_timer > 10 {
            self.frame += 1;
            if self.frame > 2 {
                self.frame = 1;
            }
            self.frame_timer = 0;
        }
        self.position.x += 2;
    }

    fn still(&mut self) {
        self.frame = 0;
    }

    fn show(&self, frame: &mut GraphicsFrame) {
        sprites_event::EVENT_SNEAK_PLAYER.show(self.frame as usize, self.position, frame);
    }
}

pub struct EventSneakState {
    bg: RegularBackground,
    eye: Eye,
    player: Player,
    has_failed: bool,
}

impl EventSneakState {
    pub fn new(variant: SneakVariant) -> Self {
        Self {
            bg: create_filled_bg(&bg_event::sneak, Priority::P1),
            eye: Eye::new(variant),
            player: Player::new(),
            has_failed: false,
        }
    }
}

impl EventSneakState {
    pub fn has_failed(&self) -> bool {
        self.has_failed || self.player.position.x < 200
    }

    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController
    ) {
        if self.has_failed {
            return;
        }

        if button_controller.is_pressed(Button::Right) {
            self.player.advance();
            if self.eye.stage == STAGE_OPEN {
                self.has_failed = true;
                self.eye.set_has_failed();
                return;
            }
        } else {
            self.player.still();
        }

        self.eye.update();
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg.show(frame);
        self.eye.show(frame);
        self.player.show(frame);
    }
}
