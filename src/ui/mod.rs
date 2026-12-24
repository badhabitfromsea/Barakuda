pub mod hud;
pub mod left_panel;
pub mod right_panel;
pub mod top_bar;

use three_d::egui::{
    self, Align2, Color32, CornerRadius, FontId, Margin, Pos2, Rect, RichText, Sense, Shadow,
    Stroke, StrokeKind, Ui, Vec2,
};

// Neo-Brutalism Design Tokens
pub const BLACK: Color32 = Color32::from_rgb(17, 17, 17);
pub const CREAM: Color32 = Color32::from_rgb(255, 248, 231);
pub const WHITE: Color32 = Color32::from_rgb(255, 255, 255);
pub const YELLOW: Color32 = Color32::from_rgb(255, 230, 0);
pub const CYAN: Color32 = Color32::from_rgb(0, 229, 255);
pub const LIME: Color32 = Color32::from_rgb(130, 255, 50);
pub const CORAL: Color32 = Color32::from_rgb(255, 71, 87);
pub const MAGENTA: Color32 = Color32::from_rgb(255, 92, 168);
pub const ORANGE: Color32 = Color32::from_rgb(255, 145, 0);
pub const VIOLET: Color32 = Color32::from_rgb(192, 132, 252);
pub const SLATE: Color32 = Color32::from_rgb(226, 232, 240);

pub const BORDER_WIDTH: f32 = 2.5;
pub const SHADOW_OFFSET: Vec2 = Vec2::new(4.0, 4.0);

/// Apply global Neo-Brutalism visuals to `egui`.
pub fn apply_neo_brutalism_theme(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();

    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.window_margin = Margin::same(10);
    style.spacing.interact_size = Vec2::new(36.0, 26.0);
    style.spacing.slider_width = 120.0;

    let mut visuals = egui::Visuals::light();
    visuals.dark_mode = false;
    visuals.override_text_color = Some(BLACK);
    visuals.panel_fill = CREAM;
    visuals.window_fill = CREAM;
    visuals.extreme_bg_color = WHITE;
    visuals.faint_bg_color = Color32::from_rgb(245, 238, 220);
    visuals.code_bg_color = YELLOW;
    visuals.window_corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;
    visuals.window_stroke = Stroke::new(BORDER_WIDTH, BLACK);
    visuals.window_shadow = Shadow {
        offset: [4, 4],
        blur: 0,
        spread: 0,
        color: BLACK,
    };
    visuals.popup_shadow = Shadow {
        offset: [4, 4],
        blur: 0,
        spread: 0,
        color: BLACK,
    };
    visuals.selection.bg_fill = YELLOW;
    visuals.selection.stroke = Stroke::new(2.0_f32, BLACK);

    let set_widget = |w: &mut egui::style::WidgetVisuals, bg: Color32, stroke_w: f32| {
        w.bg_fill = bg;
        w.weak_bg_fill = bg;
        w.bg_stroke = Stroke::new(stroke_w, BLACK);
        w.fg_stroke = Stroke::new(1.8_f32, BLACK);
        w.corner_radius = CornerRadius::ZERO;
        w.expansion = 0.0;
    };

    set_widget(&mut visuals.widgets.noninteractive, CREAM, 1.5);
    set_widget(&mut visuals.widgets.inactive, WHITE, 2.0);
    set_widget(&mut visuals.widgets.hovered, YELLOW, 2.5);
    set_widget(&mut visuals.widgets.active, CYAN, 2.5);
    set_widget(&mut visuals.widgets.open, YELLOW, 2.5);

    style.visuals = visuals;
    ctx.set_global_style(style);
}

/// Crisp bold-styled Neo-Brutalism button with hard black border and hard offset shadow (no blur).
pub fn neo_button(ui: &mut Ui, label: &str, fill: Color32, min_size: Vec2) -> egui::Response {
    let text = RichText::new(label).strong().size(12.5).color(BLACK);
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        FontId::proportional(12.5),
        BLACK,
    );
    let desired = Vec2::new(
        (galley.size().x + 22.0).max(min_size.x),
        (galley.size().y + 12.0).max(min_size.y),
    );
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let press_shift = if response.is_pointer_button_down_on() {
            Vec2::new(2.0, 2.0)
        } else if response.hovered() {
            Vec2::new(-1.0, -1.0)
        } else {
            Vec2::ZERO
        };

        let shadow_rect = rect.translate(SHADOW_OFFSET);
        ui.painter().rect_filled(shadow_rect, CornerRadius::ZERO, BLACK);

        let face_rect = rect.translate(press_shift);
        let bg = if response.hovered() {
            lighten(fill, 18)
        } else {
            fill
        };
        ui.painter().rect_filled(face_rect, CornerRadius::ZERO, bg);
        ui.painter().rect_stroke(
            face_rect,
            CornerRadius::ZERO,
            Stroke::new(BORDER_WIDTH, BLACK),
            StrokeKind::Inside,
        );
        // Double-draw slightly offset for punchy bold Neo-Brutalism look.
        let center = face_rect.center();
        let _ = text;
        ui.painter().text(
            center,
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(12.5),
            BLACK,
        );
        ui.painter().text(
            center + Vec2::new(0.55, 0.0),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(12.5),
            BLACK,
        );
    }

    response
}

/// Hard-bordered Neo-Brutalism card container with zero-blur drop shadow.
pub fn neo_card(ui: &mut Ui, fill: Color32, add_contents: impl FnOnce(&mut Ui)) {
    let inner_margin = Margin::same(9);
    let frame = egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(BORDER_WIDTH, BLACK))
        .corner_radius(CornerRadius::ZERO)
        .inner_margin(inner_margin)
        .shadow(Shadow {
            offset: [4, 4],
            blur: 0,
            spread: 0,
            color: BLACK,
        });
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        add_contents(ui);
    });
}

/// Small solid badge with sharp black outline.
pub fn neo_badge(ui: &mut Ui, text: &str, fill: Color32) {
    let frame = egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(2.0_f32, BLACK))
        .corner_radius(CornerRadius::ZERO)
        .inner_margin(Margin::symmetric(7, 3));
    frame.show(ui, |ui| {
        ui.label(RichText::new(text).strong().size(10.5).color(BLACK));
    });
}

/// Section header stripe inside side panels.
pub fn neo_section_header(ui: &mut Ui, title: &str, fill: Color32) {
    let desired = Vec2::new(ui.available_width(), 24.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect_filled(rect.translate(Vec2::new(2.0, 2.0)), CornerRadius::ZERO, BLACK);
        ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::ZERO,
            Stroke::new(2.0_f32, BLACK),
            StrokeKind::Inside,
        );
        let pos = Pos2::new(rect.left() + 8.0, rect.center().y);
        ui.painter()
            .text(pos, Align2::LEFT_CENTER, title, FontId::proportional(12.0), BLACK);
        ui.painter().text(
            pos + Vec2::new(0.5, 0.0),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(12.0),
            BLACK,
        );
    }
    ui.add_space(2.0);
}

pub fn draw_color_swatch(ui: &mut Ui, rgb: [u8; 3], size: Vec2) -> Rect {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
        ui.painter().rect_stroke(
            rect,
            CornerRadius::ZERO,
            Stroke::new(2.0_f32, BLACK),
            StrokeKind::Inside,
        );
    }
    rect
}

fn lighten(c: Color32, delta: u8) -> Color32 {
    Color32::from_rgb(
        c.r().saturating_add(delta),
        c.g().saturating_add(delta),
        c.b().saturating_add(delta),
    )
}
