//! Tema GTK4 / Libadwaita (claro) para o AccesSQL.
//! Paleta e métricas portadas de `libs.rs` para a API do egui 0.29.
#![allow(dead_code)]
use eframe::egui::{self, Color32, FontId, Margin, Rounding, Stroke, TextStyle, Vec2};

pub(crate) const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

// ───────────────────────────── Tokens semânticos (Adwaita Light) ─────────────────────────────
pub(crate) const WINDOW_BG: Color32 = rgb(0xFAFAFB);
pub(crate) const VIEW_BG: Color32 = rgb(0xFFFFFF);
pub(crate) const SIDEBAR_BG: Color32 = rgb(0xEBEBED);
pub(crate) const BORDER: Color32 = rgb(0xDADADF);
pub(crate) const DIVIDER: Color32 = rgb(0xE6E6EA);
pub(crate) const MUTED: Color32 = rgb(0x63626A);
pub(crate) const MUTED_LIGHT: Color32 = rgb(0x9A99A0);
pub(crate) const ICON_FG: Color32 = rgb(0x3D3D45);
pub(crate) const DESTRUCTIVE: Color32 = rgb(0xE0_1B_24);
pub(crate) const SUCCESS: Color32 = rgb(0x26A269);
pub(crate) const WARNING: Color32 = rgb(0xE5A50A);
pub(crate) const INPUT_BORDER: Color32 = rgb(0xC3C3CB); // contorno das caixas de entrada
pub(crate) const INPUT_BORDER_HOVER: Color32 = rgb(0xA3A3B0);
pub(crate) const ACCENT_TINT: Color32 = rgb(0xDDEBFB);
pub(crate) const ACCENT_TINT_HOVER: Color32 = rgb(0xCDE1FA);

// ───────────────────────────── Nomes antigos (mantidos por compatibilidade) ─────────────────────────────
pub(crate) const ACCENT: Color32 = rgb(0x3584E4); // accent_bg do Adwaita (azul)
pub(crate) const ACCENT_HOVER: Color32 = rgb(0x4990E7);
pub(crate) const ACCENT_DARK: Color32 = rgb(0x1C71D8); // accent_color (texto/ícones)
pub(crate) const TITLE_BG: Color32 = rgb(0xFFFFFF); // headerbar
pub(crate) const TITLE_TOP: Color32 = rgb(0xFFFFFF);
pub(crate) const TAB_BG: Color32 = rgb(0xFFFFFF); // linha do seletor de vistas
pub(crate) const TAB_TOP: Color32 = rgb(0xFFFFFF);
pub(crate) const RIBBON_BG: Color32 = rgb(0xEAF2FC); // ribbon com um toque de azul
pub(crate) const RIBBON_TOP: Color32 = rgb(0xEAF2FC);
pub(crate) const RIBBON_BOT: Color32 = rgb(0xEAF2FC);
pub(crate) const RIBBON_BORDER: Color32 = rgb(0xC3D5EC);
pub(crate) const RIBBON_LINE: Color32 = BORDER;
pub(crate) const GROUP_SEP: Color32 = rgb(0xC9D9EE);
pub(crate) const GROUP_BAND: Color32 = WINDOW_BG;
pub(crate) const GROUP_TXT: Color32 = rgb(0x4B77B0);
pub(crate) const TEXT: Color32 = rgb(0x2E2E34);
pub(crate) const BLUE_TITLE: Color32 = rgb(0x2E2E34); // títulos: cor de texto normal
pub(crate) const HOVER_FILL: Color32 = rgb(0xE8E8EC);
pub(crate) const HOVER_TOP: Color32 = rgb(0xE8E8EC);
pub(crate) const HOVER_LINE: Color32 = rgb(0xDADADF);
pub(crate) const PRESS_FILL: Color32 = rgb(0xDADAE0);
pub(crate) const PRESS_TOP: Color32 = rgb(0xDADAE0);
pub(crate) const NAV_BG: Color32 = SIDEBAR_BG;
pub(crate) const NAV_HEAD: Color32 = rgb(0xE1E1E5);
pub(crate) const NAV_GROUP: Color32 = rgb(0x77767B);
pub(crate) const WORK_BG: Color32 = SIDEBAR_BG;
pub(crate) const STATUS_BG: Color32 = WINDOW_BG;
pub(crate) const GRID: Color32 = rgb(0xE6E6EA);
pub(crate) const C_BLUE: Color32 = rgb(0x1C71D8);
pub(crate) const C_GREEN: Color32 = rgb(0x26A269);
pub(crate) const C_RED: Color32 = rgb(0xC01C28);
pub(crate) const C_ORANGE: Color32 = rgb(0xE66100);
pub(crate) const C_GRAY: Color32 = rgb(0x77767B);
pub(crate) const C_PURPLE: Color32 = rgb(0x813D9C);

// ── Folha de dados ──
pub(crate) const SHEET_ALT: Color32 = rgb(0xF8F8FA); // linhas alternadas
pub(crate) const SHEET_HEAD: Color32 = rgb(0xF6F6F8);
pub(crate) const SHEET_HEAD_LINE: Color32 = rgb(0xD0D0D7);
pub(crate) const SHEET_SELECTOR: Color32 = rgb(0xF1F1F4);
pub(crate) const SHEET_SEL: Color32 = ACCENT_TINT;
pub(crate) const SHEET_ROWSEL: Color32 = ACCENT;
pub(crate) const SHEET_ROWSEL_FILL: Color32 = rgb(0xE8F1FC);
pub(crate) const CELL_BORDER: Color32 = ACCENT;
pub(crate) const FILTER_TINT: Color32 = rgb(0xFCF0D0);

// ───────────────────────────── Utilitários de cor ─────────────────────────────
pub(crate) fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}
pub(crate) fn lighten(c: Color32, t: f32) -> Color32 {
    mix(c, Color32::WHITE, t)
}
pub(crate) fn darken(c: Color32, t: f32) -> Color32 {
    mix(c, Color32::BLACK, t)
}

// ───────────────────────────── Estilo global ─────────────────────────────
/// Aplica o estilo Adwaita ao contexto (chamar uma vez, em `AccessApp::new`).
pub(crate) fn aplicar_estilo(ctx: &egui::Context) {
    instalar_fonte(ctx);

    let mut style = (*ctx.style()).clone();
    style.visuals = visuais_adwaita();

    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(13.0));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(13.0));
    style
        .text_styles
        .insert(TextStyle::Small, FontId::proportional(11.5));
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::proportional(17.0));

    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(11.0, 4.0);
    style.spacing.interact_size = Vec2::new(30.0, 24.0);
    style.spacing.icon_width = 16.0; // caixas de seleção e botões de rádio
    style.spacing.icon_width_inner = 10.0;
    style.spacing.icon_spacing = 6.0;
    style.spacing.window_margin = Margin::same(14.0);
    style.spacing.menu_margin = Margin::same(6.0);
    style.animation_time = 0.12;

    ctx.set_style(style);
}

fn visuais_adwaita() -> egui::Visuals {
    let mut v = egui::Visuals::light();
    // 5 px: cantos arredondados nos botões sem transformar as caixas de seleção em círculos
    let r_w = Rounding::same(5.0);

    v.window_fill = WINDOW_BG;
    v.panel_fill = WINDOW_BG;
    v.faint_bg_color = SHEET_ALT;
    v.extreme_bg_color = rgb(0xEFEFF2); // fundo das caixas de texto
    v.code_bg_color = rgb(0xEFEFF2);

    v.window_rounding = Rounding::same(12.0);
    v.menu_rounding = Rounding::same(9.0);
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.window_shadow = egui::epaint::Shadow {
        offset: Vec2::new(0.0, 8.0),
        blur: 24.0,
        spread: 0.0,
        color: Color32::from_black_alpha(40),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: Vec2::new(0.0, 4.0),
        blur: 16.0,
        spread: 0.0,
        color: Color32::from_black_alpha(32),
    };

    v.selection.bg_fill = ACCENT_TINT;
    v.selection.stroke = Stroke::new(1.5_f32, ACCENT_DARK);
    v.hyperlink_color = ACCENT_DARK;
    v.warn_fg_color = C_ORANGE;
    v.error_fg_color = DESTRUCTIVE;

    v.widgets.noninteractive.bg_fill = WINDOW_BG;
    v.widgets.noninteractive.weak_bg_fill = WINDOW_BG;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, DIVIDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.noninteractive.rounding = r_w;

    // Botões cinzentos (`weak_bg_fill`); as caixas de seleção, de rádio e de combinação
    // usam `bg_fill` e `bg_stroke`, por isso têm fundo branco e contorno definido.
    v.widgets.inactive.bg_fill = VIEW_BG;
    v.widgets.inactive.weak_bg_fill = rgb(0xEBEBED);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, INPUT_BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.rounding = r_w;

    v.widgets.hovered.bg_fill = rgb(0xF3F7FE);
    v.widgets.hovered.weak_bg_fill = rgb(0xE1E1E5);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, INPUT_BORDER_HOVER);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.hovered.rounding = r_w;
    v.widgets.hovered.expansion = 0.0;

    v.widgets.active.bg_fill = ACCENT_TINT;
    v.widgets.active.weak_bg_fill = rgb(0xD5D5DC);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.active.rounding = r_w;
    v.widgets.active.expansion = 0.0;

    v.widgets.open.bg_fill = VIEW_BG;
    v.widgets.open.weak_bg_fill = rgb(0xE1E1E5);
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, INPUT_BORDER_HOVER);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.open.rounding = r_w;

    v
}

/// Usa a fonte Cantarell/Adwaita Sans se estiver instalada (via `fc-match`).
/// Se não existir, mantém a fonte por omissão. `ACCESSQL_FONTE_PADRAO=1` desativa.
fn instalar_fonte(ctx: &egui::Context) {
    if std::env::var_os("ACCESSQL_FONTE_PADRAO").is_some() {
        return;
    }
    let Ok(out) = std::process::Command::new("fc-match")
        .args(["-f", "%{family}|%{file}", "Cantarell"])
        .output()
    else {
        return;
    };
    if !out.status.success() {
        return;
    }
    let txt = String::from_utf8_lossy(&out.stdout).to_string();
    let Some((familia, ficheiro)) = txt.split_once('|') else {
        return;
    };
    let fam = familia.to_lowercase();
    if !(fam.contains("cantarell") || fam.contains("adwaita")) {
        return;
    }
    let ficheiro = ficheiro.trim();
    let f = ficheiro.to_lowercase();
    if !(f.ends_with(".ttf") || f.ends_with(".otf")) {
        return;
    }
    let Ok(bytes) = std::fs::read(ficheiro) else {
        return;
    };
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert("adw_sans".to_string(), egui::FontData::from_owned(bytes));
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "adw_sans".to_string());
    ctx.set_fonts(fonts);
}
