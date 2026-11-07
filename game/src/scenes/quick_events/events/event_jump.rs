use crate::Precise;
use crate::palettes::PaletteKind;
use crate::sound_controller::SoundController;
use agb::display::object::Object;
use agb::display::tiled::RegularBackground;
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::{Rect, Vector2D, num, vec2};
use agb::input::{Button, ButtonController};
use agb_eb_ext::prelude::{ShowTag, create_filled_bg};
use resources::{bg_event, sprites_event};

const FLOOR_Y: Precise = num!(120);
const JUMP_FRAME_COUNT: u8 = 17;
const JUMP_VERT_PX_PER_FRAME: Precise = num!(2.5);
const JUMP_HORZ_PX_PER_FRAME: Precise = num!(1.5);
const OBSTACLE_PX_PER_FRAME: i32 = 2;

#[derive(Debug, Clone, Copy)]
pub enum JumpVariant {
    Normal,
    Long,
    High,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum JumpState {
    Standing,
    Airborne { timer: u8, dx: Precise },
}

struct Player {
    pos: Vector2D<Precise>,
    state: JumpState,
}

impl Player {
    fn new() -> Player {
        Player {
            pos: vec2(num!(40), FLOOR_Y),
            state: JumpState::Standing,
        }
    }
}

struct Obstacle {
    parts: [(Object, Vector2D<i32>); 2],
    size: Vector2D<i32>,
    pos: Vector2D<i32>,
}

impl Obstacle {
    fn new(variant: JumpVariant) -> Obstacle {
        let (tag, second_offset, size) = match variant {
            JumpVariant::Normal => (&sprites_event::EVENT_JUMP_BALL, vec2(0, 0), vec2(16, 14)),
            JumpVariant::Long => (&sprites_event::EVENT_JUMP_LONG, vec2(16, 0), vec2(32, 14)),
            JumpVariant::High => (&sprites_event::EVENT_JUMP_TALL, vec2(0, 12), vec2(13, 24)),
        };
        let mut first = Object::new(tag.sprite(0));
        let mut second = Object::new(tag.sprite(0));
        match variant {
            JumpVariant::Normal => {}
            JumpVariant::Long => {
                second.set_hflip(true);
            }
            JumpVariant::High => {
                first.set_vflip(true);
            }
        }
        let mut obs = Obstacle {
            parts: [(first, vec2(0, 0)), (second, second_offset)],
            size,
            pos: vec2(0, 0),
        };
        obs.move_to(vec2(300, FLOOR_Y.trunc()));
        obs
    }

    fn move_to(&mut self, pos: Vector2D<i32>) {
        self.pos = pos;
        for (obj, offset) in &mut self.parts {
            obj.set_pos(pos + *offset);
        }
    }

    fn travel(&mut self) {
        let pos = self.pos - vec2(OBSTACLE_PX_PER_FRAME, 0);
        self.move_to(pos);
    }

    fn show(&self, frame: &mut GraphicsFrame) {
        for (obj, _) in &self.parts {
            obj.show(frame);
        }
    }
}

pub struct EventJumpState {
    bg: RegularBackground,
    player: Player,
    obstacle: Obstacle,
    has_failed: bool,
}

impl EventJumpState {
    pub fn new(variant: JumpVariant) -> Self {
        Self {
            bg: create_filled_bg(&bg_event::jump, Priority::P1),
            player: Player::new(),
            obstacle: Obstacle::new(variant),
            has_failed: false,
        }
    }
}

impl EventJumpState {
    pub fn init(&mut self, frame: &mut GraphicsFrame, sound_controller: &mut SoundController) {
        PaletteKind::Events.update(frame);
    }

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

        match self.player.state {
            JumpState::Standing => {
                if button_controller.is_just_pressed(Button::A) {
                    let dx = Precise::new(button_controller.x_tri() as i32) * JUMP_HORZ_PX_PER_FRAME;
                    self.player.state = JumpState::Airborne { timer: 0, dx };
                }
            }
            JumpState::Airborne { timer, dx } => {
                let dy = if timer < JUMP_FRAME_COUNT {
                    -JUMP_VERT_PX_PER_FRAME
                } else {
                    JUMP_VERT_PX_PER_FRAME
                };
                self.player.pos = constrain(self.player.pos + vec2(dx, dy));
                let timer = timer + 1;
                self.player.state = if timer < 2 * JUMP_FRAME_COUNT {
                    JumpState::Airborne { timer, dx }
                } else {
                    JumpState::Standing
                };
            }
        }

        self.obstacle.travel();

        let obs_rect = Rect::new(self.obstacle.pos, self.obstacle.size);
        let player_rect = Rect::new(self.player.pos.trunc(), vec2(12, 15));
        if obs_rect.overlapping_rect(player_rect).is_some() {
            self.has_failed = true;
        }
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        sprites_event::EVENT_JUMP_PLAYER.show(0, self.player.pos.trunc(), frame);
        self.obstacle.show(frame);
        self.bg.show(frame);
    }
}

fn constrain(mut pos: Vector2D<Precise>) -> Vector2D<Precise> {
    if pos.x < num!(2) {
        pos.x = num!(2);
    } else if pos.x > num!(220) {
        pos.x = num!(220);
    }

    if pos.y > FLOOR_Y {
        pos.y = FLOOR_Y;
    }

    pos
}
