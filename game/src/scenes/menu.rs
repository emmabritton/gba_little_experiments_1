use crate::palettes::PaletteKind;
use crate::scenes::SceneAction;
use crate::scenes::help::HelpMode;
use crate::sound_controller::{Bgm, SoundController};
use agb::display::tiled::RegularBackground;
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::{Vector2D, vec2};
use agb::input::{Button, ButtonController};
use agb_eb_ext::gfx::ShowTag;
use agb_eb_ext::prelude::{ButtonHighlight, create_filled_bg, create_full_filled_bg};
use resources::{bg_menu, sprites_menu};

const Y: i32 = 76;
const BUTTON_CF: Vector2D<i32> = vec2(12, Y);
const BUTTON_LM: Vector2D<i32> = vec2(88, Y);
const BUTTON_BJ: Vector2D<i32> = vec2(164, Y);

const POS_BGM: Vector2D<i32> = vec2(33, 148);
const POS_SFX: Vector2D<i32> = vec2(60, 148);

static BUTTONS: [Vector2D<i32>; 3] = [BUTTON_CF, BUTTON_LM, BUTTON_BJ];

const SCROLL_SPEED: u8 = 1;

pub struct MenuState {
    bg_logo: RegularBackground,
    bg_fill: RegularBackground,
    bg_pattern: RegularBackground,
    scroll_timer: u8,
    selected: u8,
    highlight: ButtonHighlight,
    bgm: bool,
    sfx: bool,
}

impl MenuState {
    pub fn new() -> Self {
        Self {
            bg_logo: create_filled_bg(&bg_menu::logo, Priority::P1),
            bg_fill: create_filled_bg(&bg_menu::fill, Priority::P3),
            bg_pattern: create_full_filled_bg(&bg_menu::pattern, Priority::P2),
            scroll_timer: SCROLL_SPEED,
            selected: 0,
            highlight: ButtonHighlight::new(BUTTON_CF),
            bgm: true,
            sfx: true,
        }
    }
}

impl MenuState {
    pub fn init(&mut self, frame: &mut GraphicsFrame, sound_controller: &mut SoundController) {
        PaletteKind::Menu.update(frame);
        sound_controller.play_bgm(Bgm::Menu);
    }

    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) -> Option<SceneAction> {
        if button_controller.is_just_pressed(Button::Left) {
            if self.selected > 0 {
                self.selected -= 1;
            } else {
                self.selected = 2;
            }
            self.highlight.set_target(BUTTONS[self.selected as usize]);
        } else if button_controller.is_just_pressed(Button::Right) {
            if self.selected < 2 {
                self.selected += 1;
            } else {
                self.selected = 0;
            }
            self.highlight.set_target(BUTTONS[self.selected as usize]);
        } else if button_controller.is_just_pressed(Button::A) {
            match self.selected {
                0 => return Some(SceneAction::Help(HelpMode::Crownfall)),
                1 => return Some(SceneAction::Help(HelpMode::QuickEvents)),
                2 => return Some(SceneAction::Help(HelpMode::Blackjack)),
                _ => panic!("Invalid menu state selected (help): {}", self.selected),
            }
        } else if button_controller.is_just_pressed(Button::Start) {
            match self.selected {
                0 => return Some(SceneAction::SetupCrownfall),
                1 => return Some(SceneAction::QuickEvents),
                2 => return Some(SceneAction::Blackjack),
                _ => panic!("Invalid menu state selected (play): {}", self.selected),
            }
        } else if button_controller.is_just_pressed(Button::Select) {
            if self.bgm {
                self.bgm = false;
            } else if self.sfx {
                self.sfx = false;
            } else {
                self.sfx = true;
                self.bgm = true;
            }
            sound_controller.set_enabled(self.sfx, self.bgm);
            if self.bgm {
                sound_controller.play_bgm(Bgm::Menu);
            }
        }

        if self.scroll_timer > 0 {
            self.scroll_timer -= 1;
        } else {
            self.bg_pattern
                .set_scroll_pos(self.bg_pattern.scroll_pos() + vec2(1, -1));
            if self.bg_pattern.scroll_pos().x > 100 {
                self.bg_pattern.set_scroll_pos(vec2(0, 0));
            }
            self.scroll_timer = SCROLL_SPEED;
        }

        self.highlight.update();

        None
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg_logo.show(frame);
        self.bg_fill.show(frame);
        self.bg_pattern.show(frame);

        sprites_menu::MENU_SELECTOR.show(0, self.highlight.pos(), frame);

        sprites_menu::MENU_CF.show(if self.selected == 0 { 0 } else { 1 }, BUTTON_CF, frame);
        sprites_menu::MENU_LM.show(if self.selected == 1 { 0 } else { 1 }, BUTTON_LM, frame);
        sprites_menu::MENU_BJ.show(if self.selected == 2 { 0 } else { 1 }, BUTTON_BJ, frame);

        sprites_menu::MENU_BGM.show(if self.bgm { 0 } else { 1 }, POS_BGM, frame);
        sprites_menu::MENU_SFX.show(if self.sfx { 0 } else { 1 }, POS_SFX, frame);
    }
}
