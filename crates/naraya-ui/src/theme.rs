//! Token warna dan gaya visual NARAYA STUDIO, mengacu pada baseline PC Dreamina Marketing Studio.
//! Nilai warna tetap dapat disempurnakan bila ada pengukuran viewport tambahan (D-07).
use eframe::egui::{self, Color32, Rounding, Stroke};

pub const PAGE_BG: Color32 = Color32::from_rgb(0x0d, 0x0d, 0x0f);
pub const SIDEBAR_BG: Color32 = Color32::from_rgb(0x13, 0x13, 0x16);
pub const PANEL_BG: Color32 = Color32::from_rgb(0x1b, 0x1b, 0x1f);
pub const PANEL_BORDER: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x30);
pub const TILE_BG: Color32 = Color32::from_rgb(0x26, 0x26, 0x2b);
pub const TILE_BORDER: Color32 = Color32::from_rgb(0x34, 0x34, 0x3b);
pub const INPUT_BG: Color32 = Color32::from_rgb(0x14, 0x14, 0x17);
pub const GENERATE_ACTIVE_BG: Color32 = Color32::from_rgb(0xf4, 0xf4, 0xf6);
pub const GENERATE_ACTIVE_TEXT: Color32 = Color32::from_rgb(0x11, 0x11, 0x13);
pub const GENERATE_DISABLED_BG: Color32 = Color32::from_rgb(0x36, 0x36, 0x3c);
pub const NAV_ACTIVE_BG: Color32 = Color32::from_rgb(0x23, 0x23, 0x29);
pub const TEXT_STRONG: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0xac, 0xac, 0xb4);
pub const TEXT_HINT: Color32 = Color32::from_rgb(0x63, 0x63, 0x6b);
pub const ACCENT_WARN: Color32 = Color32::from_rgb(0xe5, 0xa9, 0x4e);

pub fn apply(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = PAGE_BG;
    v.window_fill = PANEL_BG;
    v.extreme_bg_color = INPUT_BG;
    v.widgets.noninteractive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.rounding = Rounding::same(8.0);
    v.widgets.hovered.rounding = Rounding::same(8.0);
    v.widgets.active.rounding = Rounding::same(8.0);
    ctx.set_visuals(v);
}
