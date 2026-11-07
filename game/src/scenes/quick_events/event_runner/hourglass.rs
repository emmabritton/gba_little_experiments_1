use crate::scenes::quick_events::event_runner::verb::LETTER_DURATION;
use agb::display::tiled::RegularBackground;
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::{Vector2D, vec2};
use agb_eb_ext::prelude::{ShowTag, create_filled_bg};
use resources::{bg_event, sprites_event};

pub const EVENT_DURATION: u8 = 240;
const STEP: u8 = EVENT_DURATION / 17;

const TOP_POS: Vector2D<i32> = vec2(207, 32);
const BOTTOM_POS: Vector2D<i32> = vec2(211, 89);
const FALLING_RESET: u8 = 10;
const FALLING_MAX: u8 = 16;

pub struct Hourglass {
    bg: RegularBackground,
    time_remaining: u8,
    sprite_timer: u8,
    pub visible: bool,
    sand_sprite: u8,
    grain: u8,
}

impl Hourglass {
    pub fn new() -> Hourglass {
        Hourglass {
            bg: create_filled_bg(&bg_event::hourglass, Priority::P0),
            time_remaining: EVENT_DURATION.saturating_add(LETTER_DURATION),
            visible: false,
            sand_sprite: 0,
            grain: 0,
            sprite_timer: 0,
        }
    }

    pub fn is_finished(&self) -> bool {
        self.time_remaining == 0
    }

    pub fn update(&mut self) {
        self.time_remaining = self.time_remaining.saturating_sub(1);
            self.sprite_timer += 1;
            if self.sprite_timer >= STEP {
                self.sprite_timer = 0;
                inc_and_clamp(&mut self.sand_sprite);
            }
            inc_and_loop(&mut self.grain);
            if self.grain >= FALLING_MAX {
                self.grain = FALLING_RESET;
            }
        self.visible = self.time_remaining <= EVENT_DURATION;
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        if self.visible {
            self.bg.show(frame);
            if self.sand_sprite < 15 {
                sprites_event::HOURGLASS_FALLING.show(
                    self.grain as usize,
                    BOTTOM_POS,
                    frame,
                );
            }
            sprites_event::HOURGLASS_BUILDUP.show(self.sand_sprite as usize, BOTTOM_POS, frame);
            sprites_event::SANDGLASS_EMPTYING.show(self.sand_sprite as usize, TOP_POS, frame);
            sprites_event::EVENT_HOURGLASS_3.show(0, vec2(188, 32), frame);
            sprites_event::EVENT_HOURGLASS_2.show(0, vec2(188, 96), frame);
        }
    }
}

#[inline]
fn inc_and_clamp(num: &mut u8) {
    *num += 1;
    if *num > 15 {
        *num = 15;
    }
}

#[inline]
fn inc_and_loop(num: &mut u8) {
    *num += 1;
    if *num > 15 {
        *num = 10;
    }
}
