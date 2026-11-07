use crate::palettes::PaletteKind;
use crate::scenes::SceneAction;
use crate::sound_controller::{Bgm, SoundController, SoundEffect};
use agb::display::tiled::{RegularBackground, RegularBackgroundSize, TileFormat};
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::{Vector2D, vec2};
use agb::input::{Button, ButtonController};
use agb_eb_ext::backgrounds::create_filled_bg;
use agb_eb_ext::direction::Direction;
use agb_eb_ext::gfx::ShowTag;
use eb_crownfall_engine::ai::*;
use eb_crownfall_engine::{CrownfallBoardVariant, CrownfallRules};
use gba_agb_font_renderer::prelude::TextRenderer;
use gba_agb_font_renderer::{TextAlign, TextFormat, TextOverflow};
use resources::{FONT_WHITE, bg_crownfall, sprites_crownfall};

const ROW_1: i32 = 70;
const ROW_2: i32 = 84;
const ROW_3: i32 = 98;
const ROW_4: i32 = 112;

const LAMP_1: i32 = 74;
const LAMP_2: i32 = 88;
const LAMP_3: i32 = 102;
const LAMP_4: i32 = 116;

const DIFF_X: i32 = 13;
const PERSON_X: i32 = 92;
const SIZE_X: i32 = 171;
const LAMP_DIFF_X: i32 = 7;
const LAMP_PERSON_X: i32 = 86;
const LAMP_SIZE_X: i32 = 165;

static DIFF_VALUES: [CrownfallDifficulty; 4] = [
    CrownfallDifficulty::Easy,
    CrownfallDifficulty::Medium,
    CrownfallDifficulty::Hard,
    CrownfallDifficulty::VeryHard,
];
static PERSON_VALUES: [CrownfallPersonality; 3] = [
    CrownfallPersonality::Defensive,
    CrownfallPersonality::Balanced,
    CrownfallPersonality::Aggressive,
];
static SIZE_VALUES: [CrownfallBoardVariant; 3] = [
    CrownfallBoardVariant::Mini,
    CrownfallBoardVariant::Normal,
    CrownfallBoardVariant::Grand,
];

static DIFF_POS: [Vector2D<i32>; 4] = [
    vec2(DIFF_X, ROW_1),
    vec2(DIFF_X, ROW_2),
    vec2(DIFF_X, ROW_3),
    vec2(DIFF_X, ROW_4),
];
static PERSON_POS: [Vector2D<i32>; 3] = [
    vec2(PERSON_X, ROW_1),
    vec2(PERSON_X, ROW_2),
    vec2(PERSON_X, ROW_3),
];
static SIZE_POS: [Vector2D<i32>; 3] = [
    vec2(SIZE_X, ROW_1),
    vec2(SIZE_X, ROW_2),
    vec2(SIZE_X, ROW_3),
];

static DIFF_TEXT_POS: [Vector2D<i32>; 4] = [
    vec2(DIFF_X + 1, ROW_1 + 2),
    vec2(DIFF_X + 1, ROW_2 + 2),
    vec2(DIFF_X + 1, ROW_3 + 2),
    vec2(DIFF_X + 1, ROW_4 + 2),
];
static PERSON_TEXT_POS: [Vector2D<i32>; 3] = [
    vec2(PERSON_X + 1, ROW_1 + 2),
    vec2(PERSON_X + 1, ROW_2 + 2),
    vec2(PERSON_X + 1, ROW_3 + 2),
];
static SIZE_TEXT_POS: [Vector2D<i32>; 3] = [
    vec2(SIZE_X + 1, ROW_1 + 2),
    vec2(SIZE_X + 1, ROW_2 + 2),
    vec2(SIZE_X + 1, ROW_3 + 2),
];

static DIFF_LIGHTS: [Vector2D<i32>; 4] = [
    vec2(LAMP_DIFF_X, LAMP_1),
    vec2(LAMP_DIFF_X, LAMP_2),
    vec2(LAMP_DIFF_X, LAMP_3),
    vec2(LAMP_DIFF_X, LAMP_4),
];
static PERSON_LIGHTS: [Vector2D<i32>; 3] = [
    vec2(LAMP_PERSON_X, LAMP_1),
    vec2(LAMP_PERSON_X, LAMP_2),
    vec2(LAMP_PERSON_X, LAMP_3),
];
static SIZE_LIGHTS: [Vector2D<i32>; 3] = [
    vec2(LAMP_SIZE_X, LAMP_1),
    vec2(LAMP_SIZE_X, LAMP_2),
    vec2(LAMP_SIZE_X, LAMP_3),
];

static FORMAT: TextFormat = TextFormat::new(TextOverflow::Nothing, TextAlign::Left, (110, 1));

pub struct CrownfallMenuState {
    bg: RegularBackground,
    bg_text: RegularBackground,
    diff_idx: usize,
    person_idx: usize,
    size_idx: usize,
    cursor: Vector2D<usize>,
}

impl CrownfallMenuState {
    pub fn new() -> Self {
        let diff_idx = 1;
        let person_idx = 1;
        let size_idx = 1;
        let bg = create_filled_bg(&bg_crownfall::menu, Priority::P3);

        let mut bg_text = RegularBackground::new(
            Priority::P0,
            RegularBackgroundSize::Background32x32,
            TileFormat::FourBpp,
        );
        let mut renderer = TextRenderer::default();
        renderer.draw_text(
            b"Easy",
            &FONT_WHITE,
            &mut bg_text,
            DIFF_TEXT_POS[0],
            &FORMAT,
        );
        renderer.draw_text(
            b"Medium",
            &FONT_WHITE,
            &mut bg_text,
            DIFF_TEXT_POS[1],
            &FORMAT,
        );
        renderer.draw_text(
            b"Hard",
            &FONT_WHITE,
            &mut bg_text,
            DIFF_TEXT_POS[2],
            &FORMAT,
        );
        renderer.draw_text(
            b"Very Hard",
            &FONT_WHITE,
            &mut bg_text,
            DIFF_TEXT_POS[3],
            &FORMAT,
        );

        renderer.draw_text(
            b"Defensive",
            &FONT_WHITE,
            &mut bg_text,
            PERSON_TEXT_POS[0],
            &FORMAT,
        );
        renderer.draw_text(
            b"Balanced",
            &FONT_WHITE,
            &mut bg_text,
            PERSON_TEXT_POS[1],
            &FORMAT,
        );
        renderer.draw_text(
            b"Aggressive",
            &FONT_WHITE,
            &mut bg_text,
            PERSON_TEXT_POS[2],
            &FORMAT,
        );

        renderer.draw_text(
            b"Mini",
            &FONT_WHITE,
            &mut bg_text,
            SIZE_TEXT_POS[0],
            &FORMAT,
        );
        renderer.draw_text(
            b"Standard",
            &FONT_WHITE,
            &mut bg_text,
            SIZE_TEXT_POS[1],
            &FORMAT,
        );
        renderer.draw_text(
            b"Grand",
            &FONT_WHITE,
            &mut bg_text,
            SIZE_TEXT_POS[2],
            &FORMAT,
        );

        Self {
            bg,
            bg_text,
            diff_idx,
            person_idx,
            size_idx,
            cursor: Vector2D::new(0, 0),
        }
    }
}

impl CrownfallMenuState {
    pub fn init(&self, frame: &mut GraphicsFrame, sound_controller: &mut SoundController) {
        PaletteKind::Crownfall.update(frame);
        sound_controller.play_bgm(Bgm::Crownfall);
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg.show(frame);
        self.bg_text.show(frame);

        let y = 0;
        sprites_crownfall::CROWNFALL_LOGO.show(0, vec2(50, y), frame);
        sprites_crownfall::CROWNFALL_LOGO.show(1, vec2(114, y), frame);

        let pos = match self.cursor.x {
            0 => DIFF_POS[self.cursor.y],
            1 => PERSON_POS[self.cursor.y],
            2 => SIZE_POS[self.cursor.y],
            _ => panic!("invalid cursor position {:?}", self.cursor),
        };

        for i in 0..2 {
            sprites_crownfall::LONG_SELECTOR.show(i, pos + vec2((i as i32) * 32 - 1, 0), frame);
        }

        sprites_crownfall::MENU_LAMP.show(0, DIFF_LIGHTS[self.diff_idx], frame);
        sprites_crownfall::MENU_LAMP.show(0, PERSON_LIGHTS[self.person_idx], frame);
        sprites_crownfall::MENU_LAMP.show(0, SIZE_LIGHTS[self.size_idx], frame);
    }

    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) -> Option<SceneAction> {
        if button_controller.is_just_pressed(Button::Start) {
            sound_controller.play_sfx(SoundEffect::CrownfallCursorSelect);
            return Some(SceneAction::Crownfall(
                CrownfallRules {
                    board: SIZE_VALUES[self.size_idx],
                    ..CrownfallRules::standard()
                },
                DIFF_VALUES[self.diff_idx],
                PERSON_VALUES[self.person_idx],
            ));
        } else if button_controller.is_just_pressed(Button::B) {
            sound_controller.play_sfx(SoundEffect::CrownfallCursorCancel);
            return Some(SceneAction::Menu);
        }

        if button_controller.is_just_pressed(Button::A) {
            sound_controller.play_sfx(SoundEffect::CrownfallCursorSelect);
            match self.cursor.x {
                0 => self.diff_idx = self.cursor.y,
                1 => self.person_idx = self.cursor.y,
                _ => self.size_idx = self.cursor.y,
            }
        }

        if let Some(dir) = Direction::from_recent_input(button_controller) {
            sound_controller.play_sfx(SoundEffect::CrownfallCursorMove);

            match dir {
                Direction::Left => {
                    self.cursor.x = self.cursor.x.saturating_sub(1);
                    self.clamp_cursor_y();
                }
                Direction::Right => {
                    self.cursor.x = (self.cursor.x + 1).min(2);
                    self.clamp_cursor_y();
                }
                Direction::Up | Direction::Down => self.move_cursor(dir == Direction::Down),
            }
        }

        None
    }

    fn column_len(&self) -> usize {
        match self.cursor.x {
            0 => DIFF_VALUES.len(),
            1 => PERSON_VALUES.len(),
            _ => SIZE_VALUES.len(),
        }
    }

    fn clamp_cursor_y(&mut self) {
        let len = self.column_len();
        if self.cursor.y >= len {
            self.cursor.y = len - 1;
        }
    }

    fn move_cursor(&mut self, forward: bool) {
        let len = self.column_len();

        self.cursor.y = if forward {
            if self.cursor.y + 1 == len {
                0
            } else {
                self.cursor.y + 1
            }
        } else if self.cursor.y == 0 {
            len - 1
        } else {
            self.cursor.y - 1
        };
    }
}
