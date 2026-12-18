use crate::scenes::quick_events::EventSceneAction;
use agb::display::object::Object;
use agb::display::tiled::RegularBackground;
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::vec2;
use agb_eb_ext::prelude::create_filled_bg;
use arrayvec::ArrayVec;
use resources::{bg_event, sprites_event};

const HOURGLASS_X: [i32; 4] = [14, 74, 134, 194];
const INTACT_OFFSET: i32 = 7;
const HOURGLASS_Y: i32 = 80;
const BROKEN_Y: i32 = 93;

const TIME_BETWEEN: u8 = 108;

pub struct PrepareState {
    bg: RegularBackground,
    objects: ArrayVec<Object, 12>,
    countdown: u8,
}

impl PrepareState {
    pub fn new(lives: u8) -> Self {
        Self {
            bg: create_filled_bg(&bg_event::lives, Priority::P1),
            objects: build_hourglasses(lives),
            countdown: TIME_BETWEEN,
        }
    }
}

impl PrepareState {
    pub fn init(&mut self) {}

    pub fn update(&mut self) -> Option<EventSceneAction> {
        if self.countdown > 0 {
            self.countdown -= 1;
        } else {
            return Some(EventSceneAction::NextEvent);
        }
        None
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg.show(frame);
        self.objects.iter().for_each(|o| o.show(frame));
    }
}

fn build_hourglasses(lives: u8) -> ArrayVec<Object, 12> {
    let mut list = ArrayVec::new();

    for i in 0..=3 {
        if lives > i {
            for j in 0..=2 {
                let mut obj = Object::new(sprites_event::QE_LIVES_HOURGLASS.sprite(j as usize));
                let pos = vec2(
                    HOURGLASS_X[i as usize] + INTACT_OFFSET,
                    HOURGLASS_Y + (j * 32),
                );
                obj.set_pos(pos);
                list.push(obj);
            }
        } else {
            for j in 0..=1 {
                let mut obj = Object::new(sprites_event::QE_LIVES_BROKEN.sprite(j as usize));
                let pos = vec2(HOURGLASS_X[i as usize], BROKEN_Y + (j * 32));
                obj.set_pos(pos);
                list.push(obj);
            }
        }
    }

    list
}
