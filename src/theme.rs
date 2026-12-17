//! Shared look and feel: palette, typography, cards and small custom widgets.

use egui::{
    Align2, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, Response, Sense, Shape,
    Stroke, StrokeKind, Ui, Vec2,
};

/// Colours of the window. The dark palette is the default; a light one is offered in Settings.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    pub card_hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub green: Color32,
    pub green_soft: Color32,
    pub red: Color32,
    pub red_soft: Color32,
    pub amber: Color32,
    pub amber_soft: Color32,
    pub blue: Color32,
    pub blue_soft: Color32,
    pub navy: Color32,
    pub track: Color32,
    pub white: Color32,
    pub black: Color32,
}

impl Palette {
    pub fn dark() -> Self {
        // Sampled from the reference pictures: a navy outer frame, a lighter
        // blue-grey content surface and the product's green accent.
        Self {
            bg: Color32::from_rgb(26, 31, 41),
            sidebar: Color32::from_rgb(32, 37, 48),
            card: Color32::from_rgb(58, 65, 82),
            // Hover and the accent colours are the exact design tokens from
            // gui_resources/default_av/mainVars.json (surface-state-a #4A5060,
            // critical #EE4466, premium #FFAA22, brand #33AAEE).
            card_hover: Color32::from_rgb(74, 80, 96),
            border: Color32::from_rgb(74, 82, 101),
            text: Color32::from_rgb(242, 243, 245),
            muted: Color32::from_rgb(179, 183, 192),
            faint: Color32::from_rgb(139, 144, 160),
            green: Color32::from_rgb(68, 204, 136),
            green_soft: Color32::from_rgb(30, 58, 46),
            red: Color32::from_rgb(238, 68, 102),
            red_soft: Color32::from_rgb(63, 35, 38),
            amber: Color32::from_rgb(255, 170, 34),
            amber_soft: Color32::from_rgb(62, 51, 32),
            blue: Color32::from_rgb(51, 170, 238),
            blue_soft: Color32::from_rgb(30, 50, 71),
            navy: Color32::from_rgb(14, 26, 43),
            track: Color32::from_rgb(43, 50, 66),
            white: Color32::from_rgb(255, 255, 255),
            black: Color32::from_rgb(0, 0, 0),
        }
    }

    pub fn light() -> Self {
        Self {
            bg: Color32::from_rgb(244, 247, 250),
            sidebar: Color32::from_rgb(233, 238, 244),
            card: Color32::from_rgb(255, 255, 255),
            card_hover: Color32::from_rgb(247, 250, 252),
            border: Color32::from_rgb(216, 224, 234),
            text: Color32::from_rgb(23, 32, 46),
            muted: Color32::from_rgb(92, 105, 124),
            faint: Color32::from_rgb(138, 150, 168),
            green: Color32::from_rgb(0, 158, 76),
            green_soft: Color32::from_rgb(222, 245, 232),
            red: Color32::from_rgb(200, 44, 50),
            red_soft: Color32::from_rgb(252, 229, 230),
            amber: Color32::from_rgb(183, 120, 18),
            amber_soft: Color32::from_rgb(252, 240, 218),
            blue: Color32::from_rgb(36, 104, 200),
            blue_soft: Color32::from_rgb(226, 238, 253),
            navy: Color32::from_rgb(0, 97, 137),
            track: Color32::from_rgb(226, 232, 240),
            white: Color32::from_rgb(255, 255, 255),
            black: Color32::from_rgb(0, 0, 0),
        }
    }
}

pub fn setup_style(ctx: &egui::Context, p: &Palette, light: bool) {
    let theme = if light { egui::Theme::Light } else { egui::Theme::Dark };
    ctx.set_theme(theme);
    ctx.style_mut_of(theme, |style| {
        style.visuals = if light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        style.visuals.panel_fill = p.bg;
        style.visuals.window_fill = p.card;
        style.visuals.extreme_bg_color = p.track;
        style.visuals.override_text_color = Some(p.text);
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.muted);
        style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text);
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, p.text);
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
        style.visuals.selection.bg_fill = p.green.gamma_multiply(0.35);
        style.visuals.selection.stroke = Stroke::new(1.0, p.green);
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 7.0);
        style
            .text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(13.5));
        style
            .text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(13.5));
        style
            .text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(11.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(21.0));
    });
}

/// A rounded panel with a border.
pub fn card(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui)) -> Response {
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        })
        .response
}

pub fn card_padded(ui: &mut Ui, p: &Palette, pad: i8, add: impl FnOnce(&mut Ui)) -> Response {
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(pad))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        })
        .response
}

pub fn heading(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(20.0)
            .strong()
            .color(p.text),
    );
}

pub fn section(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(2.0);
    ui.label(
        egui::RichText::new(text.to_uppercase())
            .size(10.5)
            .strong()
            .color(p.faint),
    );
}

pub fn muted(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(egui::RichText::new(text).size(12.5).color(p.muted));
}

pub fn pill(ui: &mut Ui, _p: &Palette, text: &str, fg: Color32, bg: Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(11.0), fg);
    let size = galley.size() + Vec2::new(14.0, 5.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(7), bg);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, fg);
}

pub fn progress(ui: &mut Ui, p: &Palette, fraction: f32, color: Color32, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let radius = CornerRadius::same((height / 2.0) as u8);
    ui.painter().rect_filled(rect, radius, p.track);
    let f = fraction.clamp(0.0, 1.0);
    if f > 0.0 {
        let w = (rect.width() * f).max(height);
        let fill = Rect::from_min_size(rect.min, Vec2::new(w.min(rect.width()), rect.height()));
        ui.painter().rect_filled(fill, radius, color);
    }
}

pub fn toggle(ui: &mut Ui, p: &Palette, on: &mut bool) -> Response {
    let size = Vec2::new(42.0, 23.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let track_color = lerp_color(p.track, p.green, t);
    ui.painter()
        .rect_filled(rect, CornerRadius::same(12), track_color);
    let r = 8.5;
    let x = egui::lerp((rect.left() + r + 3.0)..=(rect.right() - r - 3.0), t);
    ui.painter()
        .circle_filled(Pos2::new(x, rect.center().y), r, Color32::WHITE);
    resp
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgba_premultiplied(
        l(a.r(), b.r()),
        l(a.g(), b.g()),
        l(a.b(), b.b()),
        l(a.a(), b.a()),
    )
}

/// Primary call-to-action button, drawn by hand so it matches the palette.
pub fn primary_button(ui: &mut Ui, p: &Palette, text: &str, icon_kind: Option<Icon>) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::proportional(13.5),
        Color32::from_rgb(4, 18, 10),
    );
    let h = 36.0;
    let w = galley.size().x + 34.0 + if icon_kind.is_some() { 22.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let fill = if resp.hovered() {
        p.green.gamma_multiply(1.1)
    } else {
        p.green
    };
    ui.painter().rect_filled(rect, CornerRadius::same(9), fill);
    let mut tx = rect.center().x - galley.size().x / 2.0;
    if let Some(ic) = icon_kind {
        let ir = Rect::from_center_size(
            Pos2::new(rect.left() + 20.0, rect.center().y),
            Vec2::splat(16.0),
        );
        icon(ui, ir, ic, Color32::from_rgb(4, 18, 10));
        tx += 8.0;
    };
    ui.painter().galley(
        Pos2::new(tx, rect.center().y - galley.size().y / 2.0),
        galley,
        Color32::from_rgb(4, 18, 10),
    );
    resp
}

/// Quiet outlined button.
pub fn ghost_button(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(13.0), p.text);
    let w = galley.size().x + 26.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    let fill = if resp.hovered() { p.card_hover } else { Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, CornerRadius::same(9), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        p.text,
    );
    resp
}

pub fn danger_button(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(13.0), p.red);
    let w = galley.size().x + 26.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    let fill = if resp.hovered() { p.red_soft } else { Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, CornerRadius::same(9), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0, p.red.gamma_multiply(0.6)),
        StrokeKind::Inside,
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, p.red);
    resp
}

/// Clickable feature tile used on the Overview page.
pub fn tile(
    ui: &mut Ui,
    p: &Palette,
    icon_kind: Icon,
    title: &str,
    subtitle: &str,
    badge: Option<(&str, Color32, Color32)>,
) -> Response {
    let width = ui.available_width();
    let height = 86.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let bg = if resp.hovered() { p.card_hover } else { p.card };
    ui.painter().rect_filled(rect, CornerRadius::same(13), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(13),
        Stroke::new(1.0, if resp.hovered() { p.border.gamma_multiply(1.6) } else { p.border }),
        StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 30.0, rect.center().y),
        Vec2::splat(22.0),
    );
    icon(ui, icon_rect, icon_kind, p.green);
    let text_left = rect.left() + 54.0;
    ui.painter().text(
        Pos2::new(text_left, rect.top() + 28.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.5),
        p.text,
    );
    ui.painter().text(
        Pos2::new(text_left, rect.top() + 46.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(11.5),
        p.muted,
    );
    if let Some((text, fg, bgc)) = badge {
        let galley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), FontId::proportional(10.5), fg);
        let size = galley.size() + Vec2::new(12.0, 4.0);
        let brect = Rect::from_min_size(
            Pos2::new(rect.right() - size.x - 14.0, rect.center().y - size.y / 2.0),
            size,
        );
        ui.painter().rect_filled(brect, CornerRadius::same(6), bgc);
        ui.painter().galley(
            brect.center() - galley.size() / 2.0,
            galley,
            fg,
        );
    }
    resp
}

/// Small text link in the accent colour, used for "OPEN" and "EXPLORE".
pub fn link_button(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::proportional(10.5),
        p.green,
    );
    let (rect, resp) = ui.allocate_exact_size(galley.size() + Vec2::new(12.0, 6.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(5), p.green.gamma_multiply(0.14));
    }
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, p.green);
    resp
}

/// Tall clickable tile for a protection area (Computer, Web & Email, ...).
pub fn category_tile(
    ui: &mut Ui,
    p: &Palette,
    icon_kind: Icon,
    title: &str,
    status: &str,
    fg: Color32,
    bg: Color32,
    badge: Option<&str>,
) -> Response {
    let width = ui.available_width();
    let height = 142.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let fill = if resp.hovered() {
        p.card_hover.gamma_multiply(1.06)
    } else {
        p.card_hover
    };
    ui.painter().rect_filled(rect, CornerRadius::same(12), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(
            1.0,
            if resp.hovered() {
                p.border.gamma_multiply(1.5)
            } else {
                p.border
            },
        ),
        StrokeKind::Inside,
    );
    let circle = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + 44.0),
        Vec2::splat(60.0),
    );
    ui.painter().circle_filled(circle.center(), 30.0, p.track);
    icon(ui, circle.shrink(17.0), icon_kind, p.text);
    ui.painter().text(
        Pos2::new(rect.center().x, rect.top() + 94.0),
        Align2::CENTER_CENTER,
        title,
        FontId::proportional(12.5),
        p.text,
    );
    let galley = ui
        .painter()
        .layout_no_wrap(status.to_owned(), FontId::proportional(10.5), fg);
    let size = galley.size() + Vec2::new(14.0, 5.0);
    let pill_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + 120.0),
        size,
    );
    ui.painter().rect_filled(pill_rect, CornerRadius::same(7), bg);
    ui.painter()
        .galley(pill_rect.center() - galley.size() / 2.0, galley, fg);
    if let Some(text) = badge {
        let bgalley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), FontId::proportional(9.5), p.bg);
        let bsize = bgalley.size() + Vec2::new(10.0, 3.0);
        let brect = Rect::from_min_size(
            Pos2::new(rect.right() - bsize.x - 10.0, rect.top() + 10.0),
            bsize,
        );
        ui.painter().rect_filled(brect, CornerRadius::same(6), p.green);
        ui.painter()
            .galley(brect.center() - bgalley.size() / 2.0, bgalley, p.bg);
    }
    resp
}

/// Settings row with a title, a small description and a toggle on the right.
pub fn toggle_row(
    ui: &mut Ui,
    p: &Palette,
    title: &str,
    desc: &str,
    on: &mut bool,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(title).size(13.5).color(p.text));
            ui.label(egui::RichText::new(desc).size(11.5).color(p.muted));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if toggle(ui, p, on).changed() {
                changed = true;
            }
        });
    });
    changed
}

pub fn divider(ui: &mut Ui, p: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.border);
}

/// Circular gauge used for the protection score.
pub fn ring(
    ui: &mut Ui,
    p: &Palette,
    diameter: f32,
    fraction: f32,
    color: Color32,
    big: &str,
    small: &str,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
    let center = rect.center();
    let radius = diameter / 2.0 - 7.0;
    arc(ui, center, radius, 0.0, 360.0, 9.0, p.track);
    arc(
        ui,
        center,
        radius,
        -90.0,
        -90.0 + 360.0 * fraction.clamp(0.0, 1.0),
        9.0,
        color,
    );
    ui.painter().text(
        center - Vec2::new(0.0, 10.0),
        Align2::CENTER_CENTER,
        big,
        FontId::proportional(38.0),
        p.text,
    );
    ui.painter().text(
        center + Vec2::new(0.0, 22.0),
        Align2::CENTER_CENTER,
        small,
        FontId::proportional(11.5),
        p.muted,
    );
}

fn arc(
    ui: &Ui,
    center: Pos2,
    radius: f32,
    start_deg: f32,
    end_deg: f32,
    width: f32,
    color: Color32,
) {
    let steps = (((end_deg - start_deg).abs() / 4.0).ceil() as usize).max(2);
    let mut points = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let a = (start_deg + (end_deg - start_deg) * i as f32 / steps as f32).to_radians();
        points.push(center + Vec2::new(a.cos() * radius, a.sin() * radius));
    }
    ui.painter().add(Shape::line(points, Stroke::new(width, color)));
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Overview,
    Scan,
    Shield,
    Firewall,
    Lock,
    Speed,
    Box,
    Bell,
    Gear,
    Globe,
    Update,
    Broom,
    Check,
    Alert,
    Close,
    ChevronRight,
    File,
    App,
    Driver,
    Sparkle,
    Eye,
    Key,
    Mail,
    Camera,
    Folder,
    Person,
    Wifi,
    Virus,
    Monitor,
    Menu,
}

/// Hand-drawn vector icons so the app needs no image assets.
pub fn icon(ui: &Ui, rect: Rect, kind: Icon, color: Color32) {
    let painter = ui.painter();
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let u = s / 2.0;
    let stroke = Stroke::new((s * 0.085).clamp(1.2, 2.0), color);
    let pt = |x: f32, y: f32| c + Vec2::new(x * u, y * u);
    match kind {
        Icon::Overview => {
            for (x, y) in [(-0.62, -0.62), (0.12, -0.62), (-0.62, 0.12), (0.12, 0.12)] {
                painter.rect_stroke(
                    Rect::from_min_size(pt(x, y), Vec2::splat(0.5 * u)),
                    CornerRadius::same(2),
                    stroke,
                    StrokeKind::Inside,
                );
            }
        }
        Icon::Scan => {
            painter.circle_stroke(pt(-0.12, -0.12), 0.42 * u, stroke);
            painter.line_segment([pt(0.2, 0.2), pt(0.6, 0.6)], stroke);
        }
        Icon::Shield => {
            let points = vec![
                pt(0.0, -0.7),
                pt(0.62, -0.42),
                pt(0.62, 0.06),
                pt(0.0, 0.72),
                pt(-0.62, 0.06),
                pt(-0.62, -0.42),
            ];
            painter.add(Shape::closed_line(points, stroke));
            painter.add(Shape::line(
                vec![pt(-0.24, 0.02), pt(-0.04, 0.22), pt(0.32, -0.2)],
                stroke,
            ));
        }
        Icon::Firewall => {
            for row in 0..3 {
                let y = -0.55 + row as f32 * 0.42;
                let shift = if row % 2 == 0 { -0.25 } else { 0.25 };
                painter.line_segment([pt(-0.7, y), pt(0.7, y)], stroke);
                for k in 0..3 {
                    let x = -0.7 + k as f32 * 0.62 + shift;
                    if x > -0.68 && x < 0.68 {
                        painter.line_segment([pt(x, y), pt(x, y + 0.42)], stroke);
                    }
                }
            }
            painter.line_segment([pt(-0.7, 0.71), pt(0.7, 0.71)], stroke);
            painter.line_segment([pt(-0.7, -0.55), pt(-0.7, 0.71)], stroke);
            painter.line_segment([pt(0.7, -0.55), pt(0.7, 0.71)], stroke);
        }
        Icon::Lock => {
            let body = Rect::from_center_size(pt(0.0, 0.22), Vec2::new(1.0 * u, 0.78 * u));
            painter.rect_stroke(body, CornerRadius::same(3), stroke, StrokeKind::Inside);
            let mut shackle = Vec::new();
            for i in 0..=12 {
                let a = std::f32::consts::PI + std::f32::consts::PI * i as f32 / 12.0;
                shackle.push(pt(0.0, -0.2) + Vec2::new(a.cos() * 0.32 * u, a.sin() * 0.32 * u));
            }
            painter.add(Shape::line(shackle, stroke));
            painter.circle_filled(pt(0.0, 0.18), 0.09 * u, color);
            painter.line_segment([pt(0.0, 0.24), pt(0.0, 0.42)], stroke);
        }
        Icon::Speed => {
            let mut pts = Vec::new();
            for i in 0..=20 {
                let a = (160.0 + 220.0 * i as f32 / 20.0).to_radians();
                pts.push(pt(a.cos() * 0.62, a.sin() * 0.62));
            }
            painter.add(Shape::line(pts, stroke));
            painter.line_segment([pt(0.0, 0.05), pt(0.32, -0.36)], stroke);
            painter.circle_filled(pt(0.0, 0.05), 0.1 * u, color);
        }
        Icon::Box => {
            painter.rect_stroke(
                Rect::from_center_size(pt(0.0, 0.14), Vec2::new(1.05 * u, 0.74 * u)),
                CornerRadius::same(2),
                stroke,
                StrokeKind::Inside,
            );
            painter.line_segment([pt(-0.52, -0.24), pt(0.52, -0.24)], stroke);
            painter.line_segment([pt(-0.3, -0.24), pt(-0.24, -0.42)], stroke);
            painter.line_segment([pt(0.3, -0.24), pt(0.24, -0.42)], stroke);
            painter.line_segment([pt(-0.2, 0.0), pt(0.2, 0.0)], stroke);
        }
        Icon::Bell => {
            let mut dome = Vec::new();
            for i in 0..=12 {
                let a = std::f32::consts::PI + std::f32::consts::PI * i as f32 / 12.0;
                dome.push(pt(0.0, 0.05) + Vec2::new(a.cos() * 0.45 * u, (a.sin() * 0.45).max(-0.3) * u));
            }
            painter.add(Shape::line(dome, stroke));
            painter.line_segment([pt(-0.45, 0.05), pt(-0.45, 0.35)], stroke);
            painter.line_segment([pt(0.45, 0.05), pt(0.45, 0.35)], stroke);
            painter.line_segment([pt(-0.62, 0.42), pt(0.62, 0.42)], stroke);
            painter.circle_filled(pt(0.0, 0.6), 0.1 * u, color);
            painter.circle_filled(pt(0.0, -0.5), 0.08 * u, color);
        }
        Icon::Gear => {
            painter.circle_stroke(c, 0.3 * u, stroke);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let dir = Vec2::new(a.cos(), a.sin());
                painter.line_segment([c + dir * 0.45 * u, c + dir * 0.66 * u], stroke);
            }
        }
        Icon::Globe => {
            painter.circle_stroke(c, 0.62 * u, stroke);
            painter.add(Shape::line(
                vec![pt(-0.62, 0.0), pt(0.62, 0.0)],
                stroke,
            ));
            let mut meridian = Vec::new();
            for i in 0..=16 {
                let a = -std::f32::consts::FRAC_PI_2
                    + std::f32::consts::PI * i as f32 / 16.0;
                meridian.push(pt(a.sin() * 0.62, a.cos() * 0.62));
            }
            painter.add(Shape::line(meridian, stroke));
        }
        Icon::Update => {
            painter.line_segment([pt(0.0, -0.55), pt(0.0, 0.35)], stroke);
            painter.add(Shape::line(
                vec![pt(-0.26, 0.1), pt(0.0, 0.37), pt(0.26, 0.1)],
                stroke,
            ));
            painter.add(Shape::line(
                vec![pt(-0.55, 0.5), pt(0.55, 0.5)],
                stroke,
            ));
        }
        Icon::Broom => {
            painter.line_segment([pt(-0.1, -0.6), pt(0.1, 0.1)], stroke);
            painter.add(Shape::line(
                vec![
                    pt(-0.35, 0.1),
                    pt(0.4, 0.1),
                    pt(0.55, 0.62),
                    pt(-0.5, 0.62),
                ],
                stroke,
            ));
            painter.line_segment([pt(-0.28, 0.24), pt(-0.34, 0.52)], stroke);
            painter.line_segment([pt(-0.02, 0.24), pt(-0.02, 0.52)], stroke);
            painter.line_segment([pt(0.24, 0.24), pt(0.32, 0.52)], stroke);
        }
        Icon::Check => {
            painter.add(Shape::line(
                vec![pt(-0.5, 0.02), pt(-0.15, 0.38), pt(0.55, -0.38)],
                stroke,
            ));
        }
        Icon::Alert => {
            painter.add(Shape::closed_line(
                vec![pt(0.0, -0.65), pt(0.68, 0.55), pt(-0.68, 0.55)],
                stroke,
            ));
            painter.line_segment([pt(0.0, -0.2), pt(0.0, 0.15)], stroke);
            painter.circle_filled(pt(0.0, 0.37), 0.08 * u, color);
        }
        Icon::Close => {
            painter.line_segment([pt(-0.4, -0.4), pt(0.4, 0.4)], stroke);
            painter.line_segment([pt(0.4, -0.4), pt(-0.4, 0.4)], stroke);
        }
        Icon::ChevronRight => {
            painter.add(Shape::line(
                vec![pt(-0.2, -0.4), pt(0.24, 0.0), pt(-0.2, 0.4)],
                stroke,
            ));
        }
        Icon::File => {
            painter.rect_stroke(
                Rect::from_center_size(pt(0.0, 0.08), Vec2::new(0.75 * u, 1.0 * u)),
                CornerRadius::same(2),
                stroke,
                StrokeKind::Inside,
            );
            painter.line_segment([pt(-0.2, -0.15), pt(0.2, -0.15)], stroke);
            painter.line_segment([pt(-0.2, 0.12), pt(0.2, 0.12)], stroke);
            painter.line_segment([pt(-0.2, 0.39), pt(0.05, 0.39)], stroke);
        }
        Icon::App => {
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(1.0 * u)),
                CornerRadius::same(6),
                stroke,
                StrokeKind::Inside,
            );
            painter.circle_filled(pt(-0.22, -0.2), 0.1 * u, color);
            painter.circle_filled(pt(0.22, 0.22), 0.1 * u, color);
            painter.line_segment([pt(-0.15, 0.25), pt(0.15, -0.1)], stroke);
        }
        Icon::Driver => {
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(0.75 * u)),
                CornerRadius::same(2),
                stroke,
                StrokeKind::Inside,
            );
            for i in 0..3 {
                let o = -0.25 + i as f32 * 0.25;
                painter.line_segment([pt(o, -0.55), pt(o, -0.38)], stroke);
                painter.line_segment([pt(o, 0.38), pt(o, 0.55)], stroke);
                painter.line_segment([pt(-0.55, o), pt(-0.38, o)], stroke);
                painter.line_segment([pt(0.38, o), pt(0.55, o)], stroke);
            }
        }
        Icon::Sparkle => {
            painter.add(Shape::closed_line(
                vec![
                    pt(0.0, -0.7),
                    pt(0.16, -0.16),
                    pt(0.7, 0.0),
                    pt(0.16, 0.16),
                    pt(0.0, 0.7),
                    pt(-0.16, 0.16),
                    pt(-0.7, 0.0),
                    pt(-0.16, -0.16),
                ],
                stroke,
            ));
        }
        Icon::Eye => {
            let mut top = Vec::new();
            let mut bottom = Vec::new();
            for i in 0..=12 {
                let x = -0.7 + 1.4 * i as f32 / 12.0;
                let y = 0.35 * (1.0 - (x / 0.7).powi(2));
                top.push(pt(x, -y));
                bottom.push(pt(x, y));
            }
            painter.add(Shape::line(top, stroke));
            painter.add(Shape::line(bottom, stroke));
            painter.circle_filled(c, 0.18 * u, color);
        }
        Icon::Key => {
            painter.circle_stroke(pt(-0.3, -0.25), 0.22 * u, stroke);
            painter.line_segment([pt(-0.12, -0.07), pt(0.5, 0.55)], stroke);
            painter.line_segment([pt(0.28, 0.33), pt(0.42, 0.19)], stroke);
            painter.line_segment([pt(0.4, 0.45), pt(0.54, 0.31)], stroke);
        }
        Icon::Mail => {
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::new(1.1 * u, 0.8 * u)),
                CornerRadius::same(2),
                stroke,
                StrokeKind::Inside,
            );
            painter.add(Shape::line(
                vec![pt(-0.55, -0.4), pt(0.0, 0.05), pt(0.55, -0.4)],
                stroke,
            ));
        }
        Icon::Camera => {
            painter.rect_stroke(
                Rect::from_center_size(pt(0.0, 0.1), Vec2::new(1.1 * u, 0.75 * u)),
                CornerRadius::same(3),
                stroke,
                StrokeKind::Inside,
            );
            painter.circle_stroke(pt(0.0, 0.1), 0.24 * u, stroke);
            painter.line_segment([pt(-0.25, -0.3), pt(-0.1, -0.5)], stroke);
            painter.line_segment([pt(0.25, -0.3), pt(0.1, -0.5)], stroke);
            painter.line_segment([pt(-0.1, -0.5), pt(0.1, -0.5)], stroke);
        }
        Icon::Folder => {
            painter.add(Shape::closed_line(
                vec![
                    pt(-0.65, -0.35),
                    pt(-0.1, -0.35),
                    pt(0.05, -0.15),
                    pt(0.65, -0.15),
                    pt(0.65, 0.5),
                    pt(-0.65, 0.5),
                ],
                stroke,
            ));
        }
        Icon::Person => {
            painter.circle_stroke(pt(0.0, -0.32), 0.24 * u, stroke);
            let mut shoulders = Vec::new();
            for i in 0..=12 {
                let a = std::f32::consts::PI + std::f32::consts::PI * i as f32 / 12.0;
                shoulders.push(pt(0.0, 0.32) + Vec2::new(a.cos() * 0.52 * u, a.sin() * 0.42 * u));
            }
            painter.add(Shape::line(shoulders, stroke));
        }
        Icon::Wifi => {
            for (i, r) in [0.25f32, 0.45, 0.65].iter().enumerate() {
                let mut pts = Vec::new();
                for k in 0..=12 {
                    let a = (-140.0 + 100.0 * k as f32 / 12.0).to_radians();
                    pts.push(pt(a.cos() * r, a.sin() * r + 0.35));
                }
                painter.add(Shape::line(pts, Stroke::new(stroke.width * (1.0 - i as f32 * 0.15), color)));
            }
            painter.circle_filled(pt(0.0, 0.42), 0.09 * u, color);
        }
        Icon::Virus => {
            painter.circle_stroke(c, 0.4 * u, stroke);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let dir = Vec2::new(a.cos(), a.sin());
                painter.line_segment([c + dir * 0.4 * u, c + dir * 0.68 * u], stroke);
                painter.circle_filled(c + dir * 0.68 * u, 0.07 * u, color);
            }
            painter.circle_filled(pt(-0.14, -0.1), 0.07 * u, color);
            painter.circle_filled(pt(0.14, 0.12), 0.07 * u, color);
        }
        Icon::Monitor => {
            painter.rect_stroke(
                Rect::from_center_size(pt(0.0, -0.1), Vec2::new(1.18 * u, 0.78 * u)),
                CornerRadius::same(2),
                stroke,
                StrokeKind::Inside,
            );
            painter.line_segment([pt(0.0, 0.29), pt(0.0, 0.5)], stroke);
            painter.line_segment([pt(-0.32, 0.56), pt(0.32, 0.56)], stroke);
            painter.line_segment([pt(-0.18, -0.1), pt(0.18, -0.1)], stroke);
        }
        Icon::Menu => {
            for y in [-0.45, 0.0, 0.45] {
                painter.line_segment([pt(-0.6, y), pt(0.6, y)], stroke);
            }
        }
    }
}

// ------------------------------------------------------------------- brand mark

/// The product emblem: a green outlined shield with a check mark on a dark
/// navy tile. The shield-and-check motif comes from the icon the person
/// attached; the deep navy rounded square with a soft light from the top left
/// comes from the other one. It is our own artwork, drawn with plain shapes so
/// the app needs no image assets.
pub fn brand_mark(ui: &Ui, rect: Rect, _p: &Palette) {
    let painter = ui.painter();
    let s = rect.width().min(rect.height());
    let c = rect.center();
    if s < 6.0 {
        return;
    }

    // Navy tile with rounded corners, lit from the upper left.
    let square = Rect::from_center_size(c, Vec2::splat(s));
    let radius = CornerRadius::same((s * 0.23) as u8);
    painter.rect_filled(square, radius, Color32::from_rgb(20, 29, 48));
    painter.add(radial_blob(
        c + Vec2::new(-s * 0.2, -s * 0.32),
        Vec2::new(s * 0.85, s * 0.68),
        Color32::from_rgba_premultiplied(44, 61, 96, 120),
    ));
    painter.add(radial_blob(
        c + Vec2::new(s * 0.16, s * 0.42),
        Vec2::new(s * 0.8, s * 0.45),
        Color32::from_rgba_premultiplied(2, 6, 14, 140),
    ));
    painter.rect_stroke(
        square.shrink(0.5),
        radius,
        Stroke::new(1.0, Color32::from_rgba_premultiplied(120, 152, 208, 34)),
        StrokeKind::Inside,
    );

    // Shield, drawn as a green outline with a check mark inside.
    let half_w = s * 0.24;
    let top = c.y - s * 0.30;
    let bottom = c.y + s * 0.32;
    let light = Color32::from_rgb(92, 228, 148);
    let deep = Color32::from_rgb(18, 158, 84);
    let shield = shield_outline(c.x, top, bottom, half_w);
    let stroke_w = (s * 0.065).max(1.2);
    let span = (bottom - top).max(1e-3);
    for i in 0..shield.len() {
        let a = shield[i];
        let b = shield[(i + 1) % shield.len()];
        let t = (((a.y + b.y) * 0.5 - top) / span).clamp(0.0, 1.0);
        painter.line_segment([a, b], Stroke::new(stroke_w, lerp_color(light, deep, t)));
    }

    // Check mark, green like the outline.
    let ink = lerp_color(light, deep, 0.35);
    let w = (s * 0.075).max(1.5);
    let check = [
        c + Vec2::new(-half_w * 0.42, s * 0.015),
        c + Vec2::new(-half_w * 0.06, s * 0.14),
        c + Vec2::new(half_w * 0.52, -s * 0.13),
    ];
    painter.line_segment([check[0], check[1]], Stroke::new(w, ink));
    painter.line_segment([check[1], check[2]], Stroke::new(w, ink));
    painter.circle_filled(check[1], w * 0.5, ink);
}

/// Points around a shield: straight shoulders at the top, sides that curve
/// into a point at the bottom. Starts at the top right and runs clockwise.
fn shield_outline(cx: f32, top: f32, bottom: f32, half_w: f32) -> Vec<Pos2> {
    let steps = 12;
    let shoulder = 0.42;
    let width = |t: f32| {
        if t <= shoulder {
            half_w
        } else {
            let u = (t - shoulder) / (1.0 - shoulder);
            half_w * (1.0 - u * u).max(0.0).sqrt()
        }
    };
    let mut pts = Vec::with_capacity(steps * 2);
    // Right side, from the top corner down to the bottom point.
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        pts.push(Pos2::new(cx + width(t), top + (bottom - top) * t));
    }
    // Left side, back up (the bottom point and the top corner are shared).
    for i in (1..steps).rev() {
        let t = i as f32 / steps as f32;
        pts.push(Pos2::new(cx - width(t), top + (bottom - top) * t));
    }
    pts
}

/// Soft elliptical blob fading from `color` in the middle to transparent.
fn radial_blob(center: Pos2, radii: Vec2, color: Color32) -> Shape {
    let mut mesh = egui::Mesh::default();
    let clear = Color32::from_rgba_premultiplied(0, 0, 0, 0);
    mesh.colored_vertex(center, color);
    let segments = 40;
    for i in 0..=segments {
        let a = std::f32::consts::TAU * i as f32 / segments as f32;
        mesh.colored_vertex(center + Vec2::new(a.cos() * radii.x, a.sin() * radii.y), clear);
    }
    for i in 1..=segments as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    Shape::mesh(mesh)
}

