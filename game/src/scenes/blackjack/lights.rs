use agb::display::GraphicsFrame;
use agb::display::object::{Sprite, Tag};
use agb::fixnum::{Vector2D, vec2};
use agb_eb_ext::gfx::{ShowSprite, ShowTag};
use resources::sprites_blackjack;

//frames between each chase step
const CHASE_SPEED: u8 = 12;
//frames between each all-flash toggle
const ALL_FLASH_SPEED: u8 = 20;

static LIGHTS: [Vector2D<i32>; 44] = [
    //top
    vec2(64, 4),
    vec2(70, 5),
    vec2(76, 5),
    vec2(82, 5),
    vec2(88, 7),
    vec2(94, 9),
    vec2(100, 9),
    vec2(106, 9),
    vec2(112, 7),
    vec2(118, 6),
    vec2(124, 5),
    vec2(130, 5),
    vec2(136, 7),
    vec2(142, 9),
    vec2(148, 7),
    vec2(154, 5),
    vec2(160, 5),
    vec2(166, 5),
    vec2(172, 5),
    //right
    vec2(176, 9),
    vec2(176, 15),
    vec2(176, 21),
    vec2(174, 27),
    //bottom
    vec2(168, 29),
    vec2(162, 29),
    vec2(156, 29),
    vec2(150, 30),
    vec2(144, 31),
    vec2(138, 33),
    vec2(132, 34),
    vec2(126, 34),
    vec2(120, 33),
    vec2(114, 31),
    vec2(108, 31),
    vec2(102, 30),
    vec2(96, 29),
    vec2(90, 28),
    vec2(84, 29),
    vec2(78, 29),
    vec2(72, 27),
    vec2(66, 27),
    //left
    vec2(62, 22),
    vec2(62, 16),
    vec2(62, 10),
];

//8x8, actual 2x2 top left
static LIGHT: &Sprite = sprites_blackjack::BJ_LIGHT.sprite(0);

//2 64x32
static ALL_LIGHTS: &Tag = &sprites_blackjack::BJ_ALL_LIGHTS;

const ALL_LIGHT_POS: Vector2D<i32> = vec2(58, 4);

#[derive(Clone, Copy)]
pub enum LightState {
    Off,
    //in chase mode every 3rd light is lit starting from the value
    Chase {
        first_light: usize,
        frames_to_update: u8,
    },
    AllFlash {
        currently_on: bool,
        frames_to_swap: u8,
    },
}

impl LightState {
    pub fn chase() -> LightState {
        LightState::Chase {
            first_light: 0,
            frames_to_update: 0,
        }
    }

    pub fn flashing() -> LightState {
        LightState::AllFlash {
            currently_on: true,
            frames_to_swap: 0,
        }
    }
}

impl LightState {
    pub fn show(&self, frame: &mut GraphicsFrame) {
        match self {
            LightState::Off => {}
            LightState::Chase { first_light, .. } => {
                for (i, pos) in LIGHTS.iter().enumerate() {
                    if (i + first_light) % 3 == 0 {
                        LIGHT.show(*pos, frame);
                    }
                }
            }
            LightState::AllFlash { currently_on, .. } => {
                if *currently_on {
                    show_all_lights(frame);
                }
            }
        }
    }

    pub fn update(&mut self) {
        match self {
            LightState::Off => {}
            LightState::Chase {
                first_light,
                frames_to_update,
            } => {
                *frames_to_update += 1;
                if *frames_to_update >= CHASE_SPEED {
                    *frames_to_update = 0;
                    *first_light = (*first_light + 2) % 3;
                }
            }
            LightState::AllFlash {
                currently_on,
                frames_to_swap,
            } => {
                if *frames_to_swap == 0 {
                    *currently_on = !*currently_on;
                    *frames_to_swap = ALL_FLASH_SPEED;
                } else {
                    *frames_to_swap -= 1;
                }
            }
        }
    }
}

fn show_all_lights(frame: &mut GraphicsFrame) {
    ALL_LIGHTS.show(0, ALL_LIGHT_POS, frame);
    ALL_LIGHTS.show(1, ALL_LIGHT_POS + vec2(64, 0), frame);
}
