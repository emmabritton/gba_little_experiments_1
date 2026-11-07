use crate::scenes::help::row_renderer::RowRenderer;
use crate::scenes::help::{FORMAT_PAGE, FORMAT_TITLE, HelpMode, HelpPage, PAGE_START_Y, ROW_GAP};
use agb::display::tiled::RegularBackground;
use agb::fixnum::vec2;
use alloc::format;
use gba_agb_font_renderer::prelude::TextRenderer;
use resources::FONT_WHITE;

pub struct PageRenderer {
    mode: HelpMode,
    page_num: u8,
    page: &'static HelpPage,
    current_row: u8,
    next_y: i32,
    row_renderer: RowRenderer,
    first_render: bool,
}

impl PageRenderer {
    pub fn new(mode: HelpMode, page: &'static HelpPage, page_num: u8) -> Self {
        Self {
            mode,
            page,
            current_row: 0,
            next_y: PAGE_START_Y,
            row_renderer: RowRenderer::new(PAGE_START_Y, &page.rows[0], TextRenderer::default()),
            first_render: true,
            page_num,
        }
    }

    pub fn change_page(&mut self, page: &'static HelpPage, page_num: u8) {
        self.page = page;
        self.page_num = page_num;
        self.next_y = PAGE_START_Y;
        self.first_render = true;
        self.current_row = 0;
        let mut renderer = self.row_renderer.take_text_renderer();
        renderer.reset(false);
        self.row_renderer = RowRenderer::new(PAGE_START_Y, &page.rows[0], renderer);
    }

    pub fn update(&mut self, bg_text: &mut RegularBackground, bg_image: &mut RegularBackground) {
        if self.first_render {
            self.first_render = false;
            if let Some(typewriter) = &mut self.row_renderer.typewriter_renderer {
                draw_page_title(typewriter.renderer_mut(), bg_text, self.page_num, self.mode);
            } else if let Some(typewriter) = &mut self.row_renderer.parked_renderer {
                draw_page_title(typewriter, bg_text, self.page_num, self.mode);
            }
        }

        let was_complete = self.row_renderer.is_complete();
        self.row_renderer.update(bg_image, bg_text);
        if self.row_renderer.is_complete() && !was_complete {
            self.next_y += self.row_renderer.height() + ROW_GAP;
        }
        let rows = self.page.rows;
        if self.row_renderer.is_complete() && ((self.current_row as usize + 1) < rows.len()) {
            self.current_row += 1;
            let text_renderer = self.row_renderer.take_text_renderer();
            self.row_renderer =
                RowRenderer::new(self.next_y, &rows[self.current_row as usize], text_renderer);
        }
    }
}

fn draw_page_title(
    text_renderer: &mut TextRenderer,
    bg_text: &mut RegularBackground,
    page_num: u8,
    mode: HelpMode,
) {
    text_renderer.draw_text(
        mode.title(),
        &FONT_WHITE,
        bg_text,
        vec2(4, 4),
        &FORMAT_TITLE,
    );
    text_renderer.draw_text(
        format!("Page {}/{}", page_num, mode.pages().len()).as_bytes(),
        &FONT_WHITE,
        bg_text,
        vec2(176, 4),
        &FORMAT_PAGE,
    );
}
