pub mod components;
pub mod top_level_logic;
pub mod top_level_ui;
mod world_render;

use crate::world_render::init_shader;
use eframe::emath::vec2;
use eframe::epaint::text::{FontData, FontDefinitions};
use eframe::epaint::{Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke};
use eframe::{CreationContext, NativeOptions, Renderer};
use egui::{ImageSource, Theme, Visuals, include_image};
use egui_toast::{Toast, ToastKind, ToastOptions, Toasts};
use program_core::asset_path;
use std::sync::Arc;

pub const ICON: &'static [u8] = include_bytes!(asset_path!("/app_icon/256x256.png"));
pub const UNIFONT_DATA: &'static [u8] = include_bytes!(asset_path!("fonts/unifont.ttf"));
pub const UNIFONT_NAME: &'static str = "unifont";
pub const PROGRAM_NAME: &'static str = "CDDA Map Editor";

/// A completely transparent image that is used to move the text inside buttons to the right because
/// there's no easy way to do this.
pub const TRANSPARENT_SPACER_IMAGE: ImageSource =
    include_image!(asset_path!("icons/transparent-12x12.png"));

pub mod colors;

pub fn init(cc: &CreationContext) {
    init_theme(&cc.egui_ctx);
    init_i18n();
    init_shader(cc);
}

fn init_i18n() {
    let en = include_str!(asset_path!("translations/en-US.properties"));
    egui_i18n::load_translations_from_text("en-US", en).expect("Translations to be valid");
    egui_i18n::set_language("en-US");
    egui_i18n::set_fallback("en-US");
}

fn init_theme(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(Theme::Dark);
    ctx.style_mut_of(Theme::Dark, apply_dark);
    ctx.style_mut_of(Theme::Light, apply_light);
}

pub fn get_native_options() -> NativeOptions {
    NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_icon(eframe::icon_data::from_png_bytes(ICON).expect("Failed to load icon"))
            .with_resizable(true),
        centered: true,
        renderer: Renderer::Wgpu,
        ..Default::default()
    }
}

pub(crate) fn show_not_implemented_toast(toasts: &mut Toasts) {
    toasts.add(
        Toast::new()
            .kind(ToastKind::Warning)
            .options(ToastOptions::default().duration_in_seconds(2.))
            .text("Not Implemented"),
    );
}

fn apply_light(style: &mut egui::Style) {
    let mut v = Visuals::light();

    // --- make it flat/sharp like ImGui (these are egui's Material-isms)
    v.window_corner_radius = CornerRadius::ZERO;
    v.menu_corner_radius = CornerRadius::ZERO;
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.collapsing_header_frame = false; // TreeNode: label only
    v.indent_has_left_vline = false; // no tree lines
    v.slider_trailing_fill = false; // SliderFloat look
    v.window_stroke = Stroke::new(1.0, colors::light::GRID);

    // --- palette
    v.window_fill = colors::light::DARK;
    v.panel_fill = colors::light::DARKER;
    v.extreme_bg_color = colors::light::DARKER; // TextEdit/code bg  (FrameBg)
    v.text_edit_bg_color = Some(colors::light::DARKER);
    v.faint_bg_color = colors::light::GRID; // separators, hover rows, stripes
    v.hyperlink_color = colors::light::ACCENT_HI;
    v.weak_text_color = Some(colors::light::TEXT_DIM);

    // --- the 5 interaction states == Button / ButtonHovered / ButtonActive …
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::ZERO;
        w.fg_stroke = Stroke::new(1.0, colors::light::TEXT);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, colors::light::GRID); // separators

    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.hovered.weak_bg_fill = colors::light::LIGHT_BLUE;
    v.widgets.active.weak_bg_fill = colors::light::SELECTED;
    v.widgets.open.weak_bg_fill = colors::light::DARK_BLUE; // open menus

    v.widgets.inactive.bg_fill = colors::light::DARK; // framed buttons
    v.widgets.hovered.bg_fill = colors::light::DARK_BLUE;
    v.widgets.active.bg_fill = colors::light::SELECTED;
    v.selection.bg_fill = colors::light::DARK_BLUE; // Header
    v.selection.stroke = Stroke::new(1.0, colors::light::SELECTED);

    // Remove the outline and expansion on hover
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.bg_stroke = Stroke::NONE;
    v.widgets.hovered.expansion = 0.0;
    v.widgets.active.expansion = 0.0;

    style.visuals = v;

    // --- density == FramePadding / ItemSpacing
    let s = &mut style.spacing;
    s.item_spacing = vec2(4.0, 4.0);
    s.button_padding = vec2(6.0, 3.0);
    s.window_margin = Margin::same(6);
    s.menu_margin = Margin::same(4);
    s.interact_size = vec2(16.0, 16.0);
    s.slider_width = 120.0;
    s.combo_width = 100.0;
    s.indent = 16.0;
    s.scroll.bar_width = 10.0;

    // --- hover behaviour == HoverDelaySeconds
    style.interaction.interact_radius = 2.0;
    style.interaction.tooltip_delay = 0.5;
    style.interaction.show_tooltips_only_when_still = true;

    // --- Unifont everywhere (your current look)
    style.override_font_id = Some(FontId {
        size: 13.0,
        family: FontFamily::Monospace,
    });
}

fn apply_dark(style: &mut egui::Style) {
    let mut v = Visuals::dark();

    // --- make it flat/sharp like ImGui (these are egui's Material-isms)
    v.window_corner_radius = CornerRadius::ZERO;
    v.menu_corner_radius = CornerRadius::ZERO;
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.collapsing_header_frame = false; // TreeNode: label only
    v.indent_has_left_vline = false; // no tree lines
    v.slider_trailing_fill = false; // SliderFloat look
    v.window_stroke = Stroke::new(1.0, colors::dark::GRID);

    // --- palette
    v.window_fill = colors::dark::DARK;
    v.panel_fill = colors::dark::DARKER;
    v.extreme_bg_color = colors::dark::DARKER; // TextEdit/code bg  (FrameBg)
    v.text_edit_bg_color = Some(colors::dark::DARKER);
    v.faint_bg_color = colors::dark::GRID; // separators, hover rows, stripes
    v.hyperlink_color = colors::dark::ACCENT_HI;
    v.weak_text_color = Some(colors::dark::TEXT_DIM);

    // --- the 5 interaction states == Button / ButtonHovered / ButtonActive …
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::ZERO;
        w.fg_stroke = Stroke::new(1.0, colors::dark::TEXT);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, colors::dark::GRID); // separators

    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.hovered.weak_bg_fill = colors::dark::LIGHT_BLUE;
    v.widgets.active.weak_bg_fill = colors::dark::SELECTED;
    v.widgets.open.weak_bg_fill = colors::dark::DARK_BLUE; // open menus

    v.widgets.inactive.bg_fill = colors::dark::DARK; // framed buttons
    v.widgets.hovered.bg_fill = colors::dark::DARK_BLUE;
    v.widgets.active.bg_fill = colors::dark::SELECTED;
    v.selection.bg_fill = colors::dark::DARK_BLUE; // Header
    v.selection.stroke = Stroke::new(1.0, colors::dark::SELECTED);

    // Remove the outline and expansion on hover
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.bg_stroke = Stroke::NONE;
    v.widgets.hovered.expansion = 0.0;
    v.widgets.active.expansion = 0.0;

    style.visuals = v;

    // --- density == FramePadding / ItemSpacing
    let s = &mut style.spacing;
    s.item_spacing = vec2(4.0, 4.0);
    s.button_padding = vec2(6.0, 3.0);
    s.window_margin = Margin::same(6);
    s.menu_margin = Margin::same(4);
    s.interact_size = vec2(16.0, 16.0);
    s.slider_width = 120.0;
    s.combo_width = 100.0;
    s.indent = 16.0;
    s.scroll.bar_width = 10.0;

    // --- hover behaviour == HoverDelaySeconds
    style.interaction.interact_radius = 2.0;
    style.interaction.tooltip_delay = 0.5;
    style.interaction.show_tooltips_only_when_still = true;

    // --- Unifont everywhere (your current look)
    style.override_font_id = Some(FontId {
        size: 13.0,
        family: FontFamily::Monospace,
    });
}

fn fonts() -> FontDefinitions {
    let mut font_definitions = FontDefinitions::default();
    let unifont = FontData::from_static(UNIFONT_DATA);

    font_definitions
        .font_data
        .insert(UNIFONT_NAME.into(), Arc::new(unifont));
    for fam in [FontFamily::Monospace, FontFamily::Proportional] {
        if let Some(list) = font_definitions.families.get_mut(&fam) {
            list.insert(0, UNIFONT_NAME.into());
        }
    }
    font_definitions
}
