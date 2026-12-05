use crate::{icones::*, tema::*};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};
// ───────────────────────────── Widgets (estilo GTK4 / Libadwaita) ─────────────────────────────
pub(crate) fn tw(ui: &Ui, text: &str, size: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_string(), FontId::proportional(size), Color32::BLACK)
        .size()
        .x
}

/// Fundo de um botão plano: transparente em repouso, cinzento suave no hover/premido.
pub(crate) fn hover_bg(p: &egui::Painter, resp: &Response, rect: Rect) {
    if resp.is_pointer_button_down_on() {
        p.rect_filled(rect, 7.0, Color32::from_black_alpha(0x22));
    } else if resp.hovered() {
        p.rect_filled(rect, 7.0, Color32::from_black_alpha(0x12));
    }
}
pub(crate) fn big_btn(ui: &mut Ui, icon: Icon, label: &str, arrow: bool) -> Response {
    let font = FontId::proportional(12.0);
    let lines: Vec<&str> = label.split('\n').collect();
    let tw_max = lines
        .iter()
        .map(|l| tw(ui, l, 12.0))
        .fold(0.0_f32, f32::max);
    let w = (tw_max + 16.0 + if arrow { 10.0 } else { 0.0 }).max(54.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 66.0), Sense::click());
    let p = ui.painter();
    hover_bg(p, &resp, rect);
    draw_icon(
        p,
        Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + 21.0),
            Vec2::splat(28.0),
        ),
        icon,
    );
    for (i, l) in lines.iter().enumerate() {
        p.text(
            Pos2::new(rect.center().x, rect.top() + 41.0 + 12.0 * i as f32),
            Align2::CENTER_TOP,
            *l,
            font.clone(),
            TEXT,
        );
    }
    if arrow {
        let last = lines.last().copied().unwrap_or("");
        let lw = tw(ui, last, 12.0);
        let y = rect.top() + 47.0 + 12.0 * (lines.len() - 1) as f32;
        down_arrow(
            ui.painter(),
            Pos2::new(rect.center().x + lw / 2.0 + 6.0, y),
            MUTED,
        );
    }
    resp
}
pub(crate) fn small_btn(ui: &mut Ui, icon: Icon, label: &str, arrow: bool) -> Response {
    let tw_ = if label.is_empty() {
        0.0
    } else {
        tw(ui, label, 12.0) + 6.0
    };
    let w = 26.0 + tw_ + if arrow { 12.0 } else { 4.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::click());
    let p = ui.painter();
    hover_bg(p, &resp, rect);
    draw_icon(
        p,
        Rect::from_center_size(
            Pos2::new(rect.left() + 13.0, rect.center().y),
            Vec2::splat(16.0),
        ),
        icon,
    );
    if !label.is_empty() {
        p.text(
            Pos2::new(rect.left() + 26.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(12.0),
            TEXT,
        );
    }
    if arrow {
        down_arrow(p, Pos2::new(rect.right() - 8.0, rect.center().y), MUTED);
    }
    resp
}
pub(crate) fn group(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    let inner = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
            add(ui);
        });
        let w = ui.min_rect().width().max(tw(ui, title, 11.0) + 8.0);
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            title,
            FontId::proportional(11.0),
            GROUP_TXT,
        );
    });
    let r = inner.response.rect;
    let x = r.right() + 5.0;
    ui.painter().line_segment(
        [Pos2::new(x, r.top() + 6.0), Pos2::new(x, r.bottom() - 4.0)],
        Stroke::new(1.0_f32, GROUP_SEP),
    );
    ui.add_space(10.0);
}
#[derive(Clone, Copy)]
pub(crate) enum TabStyle {
    File,
    Normal,
    Context,
}
/// Botão do seletor de vistas: pílula plana; o ativo tem fundo azul suave.
/// `File` é uma ação sugerida (azul sólido).
pub(crate) fn ribbon_tab(ui: &mut Ui, label: &str, selected: bool, style: TabStyle) -> Response {
    let extra = match style {
        TabStyle::File => 30.0,
        TabStyle::Context => 36.0,
        TabStyle::Normal => 26.0,
    };
    let w = tw(ui, label, 13.0) + extra;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click());
    let p = ui.painter();
    let font = FontId::proportional(13.0);
    match style {
        TabStyle::File => {
            let fill = if resp.is_pointer_button_down_on() {
                ACCENT_DARK
            } else if resp.hovered() || selected {
                ACCENT_HOVER
            } else {
                ACCENT
            };
            p.rect_filled(rect, 7.0, fill);
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                font,
                Color32::WHITE,
            );
        }
        _ => {
            if selected {
                p.rect_filled(
                    rect,
                    7.0,
                    if resp.hovered() {
                        ACCENT_TINT_HOVER
                    } else {
                        ACCENT_TINT
                    },
                );
            } else if resp.hovered() {
                p.rect_filled(rect, 7.0, Color32::from_black_alpha(0x12));
            }
            let mut cx = rect.center().x;
            if matches!(style, TabStyle::Context) {
                p.circle_filled(
                    Pos2::new(rect.left() + 14.0, rect.center().y),
                    3.0,
                    C_ORANGE,
                );
                cx += 5.0;
            }
            p.text(
                Pos2::new(cx, rect.center().y),
                Align2::CENTER_CENTER,
                label,
                font,
                if selected { ACCENT_DARK } else { TEXT },
            );
        }
    }
    resp
}
pub(crate) fn nav_arrow(ui: &mut Ui, kind: u8) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(22.0, 18.0), Sense::click());
    let p = ui.painter();
    hover_bg(p, &resp, rect);
    let c = rect.center();
    let col = MUTED;
    let h = 4.5;
    let left = |cx: f32| {
        tri(
            p,
            [
                Pos2::new(cx + 3.0, c.y - h),
                Pos2::new(cx + 3.0, c.y + h),
                Pos2::new(cx - 3.0, c.y),
            ],
            col,
        )
    };
    let right = |cx: f32| {
        tri(
            p,
            [
                Pos2::new(cx - 3.0, c.y - h),
                Pos2::new(cx - 3.0, c.y + h),
                Pos2::new(cx + 3.0, c.y),
            ],
            col,
        )
    };
    let bar = |cx: f32| {
        p.line_segment(
            [Pos2::new(cx, c.y - h), Pos2::new(cx, c.y + h)],
            Stroke::new(1.5_f32, col),
        )
    };
    match kind {
        0 => {
            bar(c.x - 4.5);
            left(c.x + 1.0);
        }
        1 => left(c.x),
        2 => right(c.x),
        3 => {
            right(c.x - 1.0);
            bar(c.x + 4.5);
        }
        _ => {
            right(c.x - 4.0);
            p.text(
                Pos2::new(c.x + 5.0, c.y + 1.0),
                Align2::CENTER_CENTER,
                "*",
                FontId::proportional(13.0),
                col,
            );
        }
    }
    resp
}
/// Cartão clicável (estilo `.card` do Libadwaita).
pub(crate) fn card(ui: &mut Ui, icon: Icon, title: &str, desc: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(440.0, 62.0), Sense::click());
    let p = ui.painter();
    let fill = if resp.is_pointer_button_down_on() {
        rgb(0xEBEBED)
    } else if resp.hovered() {
        rgb(0xF4F4F6)
    } else {
        VIEW_BG
    };
    p.rect_filled(rect, 10.0, fill);
    p.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, BORDER));
    draw_icon(
        p,
        Rect::from_center_size(
            Pos2::new(rect.left() + 32.0, rect.center().y),
            Vec2::splat(34.0),
        ),
        icon,
    );
    p.text(
        Pos2::new(rect.left() + 62.0, rect.top() + 13.0),
        Align2::LEFT_TOP,
        title,
        FontId::proportional(14.0),
        TEXT,
    );
    p.text(
        Pos2::new(rect.left() + 62.0, rect.top() + 35.0),
        Align2::LEFT_TOP,
        desc,
        FontId::proportional(11.5),
        MUTED,
    );
    resp
}
