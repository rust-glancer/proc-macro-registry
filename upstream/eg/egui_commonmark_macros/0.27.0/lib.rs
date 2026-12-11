use egui::{InnerResponse, Ui};
use egui_commonmark::{CommonMarkCache, commonmark};

pub fn inline(ui: &mut Ui, cache: &mut CommonMarkCache) -> InnerResponse<()> {
    commonmark!(ui, cache, "# Title")
}

pub fn file(ui: &mut Ui, cache: &mut CommonMarkCache) -> InnerResponse<()> {
    egui_commonmark_macros::commonmark_str!(ui, cache, "guide.md")
}
