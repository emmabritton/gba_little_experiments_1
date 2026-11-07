mod bj;
mod cf;
mod page_renderer;
mod qe;
mod row_renderer;

use crate::GbaStr;
use crate::palettes::PaletteKind;
use crate::scenes::SceneAction;
use crate::scenes::help::bj::HELP_BJ;
use crate::scenes::help::cf::HELP_CF;
use crate::scenes::help::page_renderer::PageRenderer;
use crate::scenes::help::qe::HELP_QE;
use crate::sound_controller::{Bgm, SoundController, SoundEffect};
use agb::display::tile_data::TileData;
use agb::display::tiled::RegularBackground;
use agb::display::{GraphicsFrame, Priority};
use agb::input::{Button, ButtonController};
use agb_eb_ext::prelude::{create_filled_bg, create_text_bg};
use gba_agb_font_renderer::{TextAlign, TextFormat, TextOverflow};
use resources::bg_help_cf;

const CHARS_PER_UPDATE: u8 = 4;
const FRAMES_PER_UPDATE: u8 = 1;
const INSET_IMAGE_WIDTH: u8 = 8; //tiles
const PAGE_START_Y: i32 = 20;
const ROW_GAP: i32 = 8;

static FORMAT_NONE: TextFormat =
    TextFormat::new(TextOverflow::Wrap(220, true), TextAlign::Left, (1, 1));
static FORMAT_ONE: TextFormat =
    TextFormat::new(TextOverflow::Wrap(156, true), TextAlign::Left, (1, 1));
static FORMAT_BOTH: TextFormat =
    TextFormat::new(TextOverflow::Wrap(60, true), TextAlign::Left, (1, 1));

static FORMAT_TITLE: TextFormat = TextFormat::new(TextOverflow::Nothing, TextAlign::Left, (1, 1));
static FORMAT_PAGE: TextFormat =
    TextFormat::new(TextOverflow::Nothing, TextAlign::Right(60), (1, 1));

struct InsetImage {
    tile_data: &'static TileData,
    tile_idx: usize,
    height: u8,
}

enum Row {
    Image {
        tile_data: &'static TileData,
        tile_idx: usize,
        size: (u8, u8),
    },
    Leading(InsetImage, GbaStr),
    Trailing(GbaStr, InsetImage),
    Both(InsetImage, GbaStr, InsetImage),
    Text(GbaStr),
}

struct HelpPage {
    rows: &'static [Row],
}

#[derive(Debug, Copy, Clone)]
pub enum HelpMode {
    Crownfall,
    QuickEvents,
    Blackjack,
}

impl HelpMode {
    const fn pages(self) -> &'static [HelpPage] {
        match self {
            HelpMode::Crownfall => &HELP_CF,
            HelpMode::QuickEvents => &HELP_QE,
            HelpMode::Blackjack => &HELP_BJ,
        }
    }

    const fn title(self) -> GbaStr {
        match self {
            HelpMode::Crownfall => b"Crownfall",
            HelpMode::QuickEvents => b"Quick Events",
            HelpMode::Blackjack => b"Blackjack",
        }
    }

    const fn page_bg(self) -> &'static TileData {
        match self {
            HelpMode::Crownfall => &bg_help_cf::page,
            HelpMode::QuickEvents => &bg_help_cf::page,
            HelpMode::Blackjack => &bg_help_cf::page,
        }
    }

    fn set_palette(self, frame: &mut GraphicsFrame) {
        match self {
            HelpMode::Crownfall => PaletteKind::HelpCf.update(frame),
            HelpMode::QuickEvents => PaletteKind::HelpCf.update(frame),
            HelpMode::Blackjack => PaletteKind::HelpCf.update(frame),
        }
    }
}

pub struct HelpState {
    mode: HelpMode,
    bg_page: RegularBackground,
    bg_image: RegularBackground,
    bg_text: RegularBackground,
    page_renderer: PageRenderer,
    current_page: u8,
}

impl HelpState {
    pub fn new(mode: HelpMode) -> Self {
        Self {
            bg_page: create_filled_bg(mode.page_bg(), Priority::P3),
            bg_text: create_text_bg(),
            bg_image: create_text_bg(),
            mode,
            page_renderer: PageRenderer::new(mode, &mode.pages()[0], 1),
            current_page: 0,
        }
    }
}

impl HelpState {
    pub fn init(&mut self, frame: &mut GraphicsFrame, sound_controller: &mut SoundController) {
        self.mode.set_palette(frame);
        sound_controller.play_bgm(Bgm::Help);
    }

    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) -> Option<SceneAction> {
        if button_controller.is_just_pressed(Button::Left) {
            if self.current_page > 0 {
                self.current_page -= 1;
                self.bg_image = create_text_bg();
                self.page_renderer.change_page(
                    &self.mode.pages()[self.current_page as usize],
                    self.current_page + 1,
                );
                sound_controller.play_sfx(SoundEffect::HelpPageChange);
            }
        } else if button_controller.is_just_pressed(Button::Right) {
            if (self.current_page as usize) < self.mode.pages().len() - 1 {
                self.current_page += 1;
                self.bg_image = create_text_bg();
                self.page_renderer.change_page(
                    &self.mode.pages()[self.current_page as usize],
                    self.current_page + 1,
                );
                sound_controller.play_sfx(SoundEffect::HelpPageChange);
            }
        } else if button_controller.is_just_pressed(Button::B) {
            sound_controller.play_sfx(SoundEffect::CrownfallCursorCancel);
            return Some(SceneAction::Menu);
        }
        self.page_renderer
            .update(&mut self.bg_text, &mut self.bg_image);
        None
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg_image.show(frame);
        self.bg_text.show(frame);
        self.bg_page.show(frame);
    }
}
