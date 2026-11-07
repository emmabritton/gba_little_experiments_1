use crate::PALETTE_FONT;
use crate::scenes::help::{
    CHARS_PER_UPDATE, FORMAT_BOTH, FORMAT_NONE, FORMAT_ONE, FRAMES_PER_UPDATE, INSET_IMAGE_WIDTH,
    Row,
};
use agb::display::tile_data::TileData;
use agb::display::tiled::RegularBackground;
use agb::fixnum::{Vector2D, vec2};
use gba_agb_font_renderer::prelude::{AgbFont, TextRenderer, TypewriterRenderer};
use resources::{FONT_HELP_BODY, FONT_WHITE};

pub struct RowRenderer {
    pub typewriter_renderer: Option<TypewriterRenderer>,
    pub parked_renderer: Option<TextRenderer>,
    image_progress: u8,
    row: &'static Row,
    y: i32,
    done: (bool, bool),
}

impl RowRenderer {
    pub fn new(y: i32, row: &'static Row, text_renderer: TextRenderer) -> Self {
        let mut typewriter_renderer = match row {
            Row::Image { .. } => None,
            Row::Trailing(txt, _) => {
                let mut renderer =
                    TypewriterRenderer::new(CHARS_PER_UPDATE, FRAMES_PER_UPDATE, &FORMAT_ONE);
                renderer.load_text(txt, vec2(8, y));
                Some(renderer)
            }
            Row::Leading(_, txt) => {
                let mut renderer =
                    TypewriterRenderer::new(CHARS_PER_UPDATE, FRAMES_PER_UPDATE, &FORMAT_ONE);
                renderer.load_text(txt, vec2(80, y));
                Some(renderer)
            }
            Row::Both(_, txt, _) => {
                let mut renderer =
                    TypewriterRenderer::new(CHARS_PER_UPDATE, FRAMES_PER_UPDATE, &FORMAT_BOTH);
                renderer.load_text(txt, vec2(80, y));
                Some(renderer)
            }
            Row::Text(txt) => {
                let mut renderer =
                    TypewriterRenderer::new(CHARS_PER_UPDATE, FRAMES_PER_UPDATE, &FORMAT_NONE);
                renderer.load_text(txt, vec2(8, y));
                Some(renderer)
            }
        };

        let mut parked_renderer = None;
        match typewriter_renderer.as_mut() {
            Some(renderer) => *renderer.renderer_mut() = text_renderer,
            None => parked_renderer = Some(text_renderer),
        }

        Self {
            typewriter_renderer,
            parked_renderer,
            image_progress: 0,
            row,
            y,
            done: (false, false),
        }
    }
}

impl RowRenderer {
    pub fn is_complete(&self) -> bool {
        self.done.0 && self.done.1
    }

    pub fn take_text_renderer(&mut self) -> TextRenderer {
        match self.typewriter_renderer.as_mut() {
            Some(renderer) => core::mem::take(renderer.renderer_mut()),
            None => self.parked_renderer.take().unwrap_or_default(),
        }
    }

    pub fn height(&self) -> i32 {
        let text_height = match self.typewriter_renderer.as_ref() {
            Some(renderer) => renderer.cursor().y - self.y + FONT_WHITE.glyph_height() as i32,
            None => 0,
        };
        let image_height = match self.row {
            Row::Image { size, .. } => tiles_to_px(size.1),
            Row::Leading(img, _) | Row::Trailing(_, img) => tiles_to_px(img.height),
            Row::Both(left, _, right) => tiles_to_px(left.height.max(right.height)),
            Row::Text(_) => 0,
        };
        text_height.max(image_height)
    }

    pub fn update(&mut self, bg_image: &mut RegularBackground, bg_text: &mut RegularBackground) {
        if self.is_complete() {
            return;
        }

        if let Some(renderer) = self.typewriter_renderer.as_mut() {
            renderer.update();
            renderer.draw(&FONT_HELP_BODY, bg_text, PALETTE_FONT);
            self.done.0 = renderer.is_complete();
        }
        self.image_progress = self.image_progress.saturating_add(1);
        self.done.1 = match self.row {
            Row::Image {
                tile_data,
                tile_idx,
                size,
            } => {
                let x = (30 - size.0) >> 1;
                update_image(
                    self.image_progress,
                    *size,
                    size.0 + size.1,
                    tile_data,
                    bg_image,
                    *tile_idx,
                    vec2(x as i32, self.y >> 3),
                )
            }
            Row::Leading(img, _) => update_image(
                self.image_progress,
                (INSET_IMAGE_WIDTH, img.height),
                INSET_IMAGE_WIDTH + img.height,
                img.tile_data,
                bg_image,
                img.tile_idx,
                vec2(1, self.y >> 3),
            ),
            Row::Trailing(_, img) => update_image(
                self.image_progress,
                (INSET_IMAGE_WIDTH, img.height),
                INSET_IMAGE_WIDTH + img.height,
                img.tile_data,
                bg_image,
                img.tile_idx,
                vec2(21, self.y >> 3),
            ),
            Row::Both(left_img, _, right_img) => {
                let left_done = update_image(
                    self.image_progress,
                    (INSET_IMAGE_WIDTH, left_img.height),
                    INSET_IMAGE_WIDTH + left_img.height,
                    left_img.tile_data,
                    bg_image,
                    left_img.tile_idx,
                    vec2(1, self.y >> 3),
                );
                let right_done = update_image(
                    self.image_progress,
                    (INSET_IMAGE_WIDTH, right_img.height),
                    INSET_IMAGE_WIDTH + right_img.height,
                    right_img.tile_data,
                    bg_image,
                    right_img.tile_idx,
                    vec2(21, self.y >> 3),
                );
                left_done && right_done
            }
            Row::Text(_) => true,
        };
    }
}

fn tiles_to_px(tiles: u8) -> i32 {
    (tiles as i32) << 3
}

fn update_image(
    progress: u8,
    size: (u8, u8),
    target: u8,
    tile_data: &TileData,
    bg: &mut RegularBackground,
    tile_idx: usize,
    tile_pos: Vector2D<i32>,
) -> bool {
    if progress < target {
        if progress == 0 {
            return false;
        }
        let (width, height) = (size.0 as i32, size.1 as i32);
        let diagonal = progress as i32 - 1;
        let first_y = (diagonal - (width - 1)).max(0);
        let last_y = diagonal.min(height - 1);
        let mut y = first_y;
        while y <= last_y {
            let x = diagonal - y;
            let idx = tile_idx + (y * width + x) as usize;
            bg.set_tile(
                tile_pos + vec2(x, y),
                &tile_data.tiles,
                tile_data.tile_settings[idx],
            );
            y += 1;
        }

        return false;
    }
    true
}
