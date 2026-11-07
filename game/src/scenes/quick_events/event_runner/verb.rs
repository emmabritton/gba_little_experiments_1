use crate::Precise;
use agb::display::GraphicsFrame;
use agb::display::object::Sprite;
use agb::fixnum::{Vector2D, vec2};
use agb_eb_ext::prelude::ShowSprite;
use arrayvec::ArrayVec;
use resources::sprites_event;

pub const LETTER_DURATION: u8 = 30;
const TOTAL_DURATION: u8 = 42;

const SCREEN_WIDTH: i32 = 240;
const SCREEN_HEIGHT: i32 = 160;
const LETTER_SIZE: i32 = 16;
const PRECISE_SHIFT: u32 = 12;
const ARC_SPREAD: i32 = 8;
const ARC_HEIGHT: i32 = 6;

#[derive(Debug, Clone, Copy)]
pub enum Verb {
    Avoid,
    Jump,
    Dodge,
    Sneak,
    Stop,
    Follow,
}

impl Verb {
    fn word(self) -> &'static str {
        match self {
            Verb::Avoid => "Avoid",
            Verb::Jump => "Jump",
            Verb::Dodge => "Dodge",
            Verb::Sneak => "Sneak",
            Verb::Stop => "Stop",
            Verb::Follow => "Follow",
        }
    }

    fn build_letters(self) -> ArrayVec<VerbLetter, 10> {
        let word = self.word();
        let count = word.len() as i32 + 1; // +1 for '!'
        let target_y = (SCREEN_HEIGHT - LETTER_SIZE) >> 1;
        let first_x = (SCREEN_WIDTH - count * LETTER_SIZE) >> 1;

        let mut list = ArrayVec::new();
        for (i, c) in word.chars().chain(core::iter::once('!')).enumerate() {
            let i = i as i32;
            let sprite = match c {
                'A'..='Z' => sprites_event::VERB_UPPER.sprite((c as u8 - b'A') as usize),
                'a'..='z' => sprites_event::VERB_LOWER.sprite((c as u8 - b'a') as usize),
                _ => sprites_event::VERB_EXCLAMATION.sprite(0),
            };

            let centre_offset = (i << 1) - (count - 1);
            let target_x = first_x + i * LETTER_SIZE;
            let start_x = target_x + centre_offset * ARC_SPREAD;
            let start_y = -LETTER_SIZE - ((count - 1) - centre_offset.abs()) * ARC_HEIGHT;

            let frames_shift = if i == 0 { 3 } else { 4 }; // 8 or 16 frames
            list.push(VerbLetter {
                sprite,
                pos: vec2(Precise::new(start_x), Precise::new(start_y)),
                per_frame_delta: vec2(
                    per_frame(target_x - start_x, frames_shift),
                    per_frame(target_y - start_y, frames_shift),
                ),
                delta_frames_remaining: 1 << frames_shift,
            });
        }

        list
    }
}

fn per_frame(distance: i32, frames_shift: u32) -> Precise {
    Precise::from_raw(distance << (PRECISE_SHIFT - frames_shift))
}

struct VerbLetter {
    sprite: &'static Sprite,
    pos: Vector2D<Precise>,
    per_frame_delta: Vector2D<Precise>,
    delta_frames_remaining: u8,
}

pub struct VerbDisplay {
    letters: ArrayVec<VerbLetter, 10>,
    frames_remaining: u8,
}

impl VerbDisplay {
    pub fn new(verb: Verb) -> Self {
        let letters = verb.build_letters();
        VerbDisplay {
            letters,
            frames_remaining: TOTAL_DURATION,
        }
    }

    pub fn is_word_assembled(&self) -> bool {
        self.frames_remaining < (TOTAL_DURATION - LETTER_DURATION)
    }

    pub fn is_complete(&self) -> bool {
        self.frames_remaining == 0
    }

    pub fn update(&mut self) {
        self.frames_remaining = self.frames_remaining.saturating_sub(1);
        for letter in &mut self.letters {
            if letter.delta_frames_remaining > 0 {
                letter.delta_frames_remaining -= 1;
                letter.pos += letter.per_frame_delta;
            }
        }
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        if self.frames_remaining > 0 {
            for letter in &self.letters {
                letter.sprite.show(letter.pos.trunc(), frame);
            }
        }
    }
}
