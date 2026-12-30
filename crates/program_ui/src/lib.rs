pub(crate) mod components;
pub mod top_level_logic;
pub mod top_level_ui;
pub(crate) mod viewports;
pub(crate) mod world_render;

use crate::top_level_logic::logic_delegate;
use crate::top_level_ui::ui_delegate;
use crate::world_render::init_shader;
use crossbeam_channel::{Receiver, Sender};
use eframe::emath::vec2;
use eframe::epaint::text::{FontData, FontDefinitions};
use eframe::epaint::{CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke};
use eframe::{CreationContext, Frame, NativeOptions, Renderer};
use egui::{
    ColorImage, Context, ImageSource, TextureHandle, TextureOptions, Theme, Ui, Visuals,
    include_image,
};
use egui_toast::{Toast, ToastKind, ToastOptions, Toasts};
use log::{error, info, warn};
use program_core::app_data::{DEFAULT_TILESET, SavedData};
use program_core::asset_path;
use program_core::commands::{Command, Event};
use program_core::tileset::fallback::get_fallback_tileset;
use program_core::tileset::tile_config::TILE_CONFIG_FILE_NAME;
use program_core::tileset::tilesheet::Tileset;
use program_core::toast::ToastMessage;
use program_io::format::Load;
use program_io::tileset::reader::TileConfigReader;
use std::collections::VecDeque;
use std::fs::File;
use std::path::PathBuf;
use std::sync::Arc;

pub const ICON: &'static [u8] = include_bytes!(asset_path!("/app_icon/256x256.png"));
pub const UNIFONT_DATA: &'static [u8] = include_bytes!(asset_path!("fonts/unifont.ttf"));
pub const UNIFONT_NAME: &'static str = "unifont";
pub const PROGRAM_NAME: &'static str = "CDDA Map Editor";

/// A completely transparent image that is used to move the text inside buttons to the right because
/// there's no easy way to do this.
pub const TRANSPARENT_SPACER_IMAGE: ImageSource =
    include_image!(asset_path!("icons/transparent-12x12.png"));

pub mod colors {
    use eframe::epaint::Color32;
    pub const LIGHT: Color32 = Color32::from_rgb(0x28, 0x28, 0x28);
    pub const LIGHT_BLUE: Color32 = Color32::from_rgb(0x32, 0x55, 0x8A);
    pub const DARKEST_BLUE: Color32 = Color32::from_rgb(0x1E, 0x29, 0x42);
    pub const DELETE: Color32 = Color32::from_rgb(0xCA, 0x33, 0x36);
    pub const LIGHT_DELETE: Color32 = Color32::from_rgb(0xED, 0x4E, 0x51);
    pub const LIGHTEST: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
    pub const DISABLED: Color32 = Color32::from_rgb(0x86, 0x85, 0x85);
    pub const DARKER: Color32 = Color32::from_rgb(0x0F, 0x0F, 0x0F);
    pub const DARK: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x1E);
    pub const DARK_BLUE: Color32 = Color32::from_rgb(0x23, 0x41, 0x6E);
    pub const SELECTED: Color32 = Color32::from_rgb(0x3B, 0x8B, 0xF3);
    pub const ACCENT_HI: Color32 = Color32::from_rgb(0x3B, 0xBE, 0xFC);
    pub const GRID: Color32 = Color32::from_rgb(0x28, 0x28, 0x28);
    pub const TEXT: Color32 = Color32::from_rgb(0xE6, 0xE6, 0xE6);
    pub const TEXT_DIM: Color32 = Color32::from_rgb(0x67, 0x67, 0x67);
}

pub fn init(cc: &CreationContext, ui_state: &UiState) {
    init_theme(&cc.egui_ctx);
    init_i18n();
    init_shader(cc, ui_state);
    egui_extras::install_image_loaders(&cc.egui_ctx);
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
}

pub fn get_native_options() -> NativeOptions {
    let mut options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_icon(eframe::icon_data::from_png_bytes(ICON).expect("Failed to load icon"))
            .with_resizable(true),
        centered: true,
        renderer: Renderer::Wgpu,
        ..Default::default()
    };

    // egui_wgpu caps `max_texture_dimension_2d` at 8192 by default. CDDA tileset
    // atlases can be taller (MSX++ UnDeadPeople `normal_items.png` is 512x14912),
    // which panics on upload with "Dimension Y value ... exceeds the limit of 8192".
    // Request whatever the adapter actually supports (usually 16384 on D3D12/Vulkan).
    #[cfg(feature = "set_max_texture_dimensions")]
    if let egui_wgpu::WgpuSetup::CreateNew(create_new) = &mut options.wgpu_options.wgpu_setup {
        create_new.device_descriptor = Arc::new(|adapter| {
            use egui_wgpu::wgpu::{Backend, DeviceDescriptor, Limits};

            let base = if adapter.get_info().backend == Backend::Gl {
                Limits::downlevel_webgl2_defaults()
            } else {
                Limits::default()
            };

            let max_2d = adapter.limits().max_texture_dimension_2d;
            info!("adapter max_texture_dimension_2d = {max_2d}");

            DeviceDescriptor {
                label: Some("egui wgpu device"),
                required_limits: Limits {
                    max_texture_dimension_2d: max_2d,
                    ..base
                },
                ..Default::default()
            }
        });
    }

    options
}

pub(crate) fn show_not_implemented_toast(toasts: &mut Toasts) {
    toasts.add(
        Toast::new()
            .kind(ToastKind::Warning)
            .options(ToastOptions::default().duration_in_seconds(2.))
            .text("Not Implemented"),
    );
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
    v.window_stroke = Stroke::new(1.0, colors::GRID);

    // --- palette
    v.window_fill = colors::DARK;
    v.panel_fill = colors::DARKER;
    v.extreme_bg_color = colors::DARKER; // TextEdit/code bg  (FrameBg)
    v.text_edit_bg_color = Some(colors::DARKER);
    v.faint_bg_color = colors::GRID; // separators, hover rows, stripes
    v.hyperlink_color = colors::ACCENT_HI;
    v.weak_text_color = Some(colors::TEXT_DIM);

    // --- the 5 interaction states == Button / ButtonHovered / ButtonActive …
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::ZERO;
        w.fg_stroke = Stroke::new(1.0, colors::TEXT);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, colors::GRID); // separators

    v.widgets.inactive.weak_bg_fill = colors::DARKEST_BLUE;
    v.widgets.hovered.weak_bg_fill = colors::LIGHT_BLUE;
    v.widgets.active.weak_bg_fill = colors::SELECTED;
    v.widgets.open.weak_bg_fill = colors::DARK_BLUE; // open menus

    v.widgets.inactive.bg_fill = colors::DARK; // framed buttons
    v.widgets.hovered.bg_fill = colors::DARK_BLUE;
    v.widgets.active.bg_fill = colors::SELECTED;
    v.selection.bg_fill = colors::DARK_BLUE; // Header
    v.selection.stroke = Stroke::new(1.0, colors::SELECTED);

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

/// Flags that are reset every frame
/// Used to set some state in logic to be later displayed in the ui
#[derive(Debug, Default)]
struct PerFrameFlags {}

impl PerFrameFlags {
    pub fn reset(&mut self) {}
}

pub struct UiState {
    cdda_data_loaded: bool,
    should_show_welcome_window: bool,
    is_grid_visible: bool,
    per_frame_flags: PerFrameFlags,

    selectable_tilesets: Vec<String>,
    selected_tileset: String,
    fallback_tileset: Tileset,
    loaded_tileset: Option<Tileset>,

    command_tx: Sender<Command>,
    event_rx: Receiver<Event>,

    cdda_path: Option<PathBuf>,
    toast_queue: VecDeque<ToastMessage>,
    welcome_bg_texture_handle: TextureHandle,
}

impl UiState {
    pub fn new(
        cc: &CreationContext,
        saved_data: &mut SavedData,
        command_tx: Sender<Command>,
        event_rx: Receiver<Event>,
    ) -> Self {
        let img = image::load_from_memory(include_bytes!(asset_path!("showcase-ultica.png")))
            .expect("Failed to decode embedded image")
            .to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color_image = ColorImage::from_rgba_unmultiplied(size, img.as_raw());

        let bg_texture =
            cc.egui_ctx
                .load_texture("showcase-ultica", color_image, TextureOptions::default());

        info!("Getting fallback tileset");
        let fallback_tileset = get_fallback_tileset();

        let tileset: Option<Tileset> = match &saved_data.config.selected_tileset {
            Some(t) => match &saved_data.config.cdda_path {
                Some(p) => {
                    let path = p.join("gfx").join(t).join(TILE_CONFIG_FILE_NAME);

                    match File::open(path.clone()) {
                        Ok(mut f) => {
                            info!("Getting selected tileset");
                            let mut reader = TileConfigReader::new(&mut f);
                            let tile_config = reader.load().unwrap();
                            Some(Tileset::new(t, tile_config))
                        },
                        Err(e) => {
                            error!(
                                "Failed to open {} file at {} due to error: {}",
                                TILE_CONFIG_FILE_NAME,
                                path.display(),
                                e
                            );
                            None
                        },
                    }
                },
                None => {
                    warn!(
                        "`selected_tileset` cannot be set without the `cdda_path` also being set; Setting the selected tileset to default"
                    );
                    saved_data.config.selected_tileset = None;
                    None
                },
            },
            None => None,
        };

        Self {
            selectable_tilesets: Vec::new(),
            should_show_welcome_window: true,
            cdda_data_loaded: false,
            command_tx,
            event_rx,
            cdda_path: saved_data.config.cdda_path.clone(),
            toast_queue: Default::default(),
            welcome_bg_texture_handle: bg_texture,
            is_grid_visible: true,
            per_frame_flags: PerFrameFlags::default(),
            selected_tileset: DEFAULT_TILESET.to_string(),
            fallback_tileset,
            loaded_tileset: tileset,
        }
    }

    pub fn set_should_show_welcome_window(&mut self, should_show_welcome: bool) {
        self.should_show_welcome_window = should_show_welcome;
    }
}

impl eframe::App for UiState {
    fn logic(&mut self, ctx: &Context, frame: &mut Frame) {
        // Delegate function in program_ui
        logic_delegate(self, ctx);
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        // Delegate function in program_ui
        ui_delegate(self, ui, frame);
    }
}
