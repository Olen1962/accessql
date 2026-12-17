use crate::tema::*;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Rounding, Shape, Stroke, Vec2};
// ───────────────────────────── Ícones simbólicos desenhados em código ─────────────────────────────
// Traço fino e monocromático, como os ícones simbólicos do Adwaita.
#[derive(Clone, Copy)]
pub(crate) enum Icon {
    /// Símbolo próprio do AccesSQL: cilindro de base de dados azul.
    Logo,
    Table,
    Query,
    Filter,
    Undo,
    Redo,
    Plus,
    Cross,
    Refresh,
    Sigma,
    Search,
    SortAsc,
    SortDesc,
    Import,
    Export,
    Play,
    Cut,
    Copy,
    Compact,
    Index,
    Relations,
    Sql,
    Design,
    QueryDesign,
    Edit,
    Eye,
    Save,
    Replace,
    /// Compatibilidade: etiqueta de texto num mosaico suave.
    Badge(&'static str, Color32),
}
pub(crate) fn tri(p: &egui::Painter, pts: [Pos2; 3], col: Color32) {
    p.add(Shape::convex_polygon(pts.to_vec(), col, Stroke::NONE));
}
pub(crate) fn down_arrow(p: &egui::Painter, c: Pos2, col: Color32) {
    tri(
        p,
        [
            Pos2::new(c.x - 3.0, c.y - 1.5),
            Pos2::new(c.x + 3.0, c.y - 1.5),
            Pos2::new(c.x, c.y + 1.8),
        ],
        col,
    );
}

/// Esboço de tabela com cabeçalho colorido (estrutura de tabela / consulta).
fn tabela_esboco(p: &egui::Painter, r: Rect, hc: Color32) {
    let s = r.width();
    let u = s / 16.0;
    let at = |x: f32, y: f32| Pos2::new(r.left() + x * u, r.top() + y * u);
    let w = (1.5 * u).clamp(1.0, 2.2);
    let st = Stroke::new(w, ICON_FG);
    let caixa = Rect::from_min_max(at(2.0, 2.5), at(11.5, 13.5));
    p.rect_filled(caixa, 1.5 * u, Color32::WHITE);
    p.rect_filled(
        Rect::from_min_max(at(2.0, 2.5), at(11.5, 5.8)),
        Rounding {
            nw: 1.5 * u,
            ne: 1.5 * u,
            sw: 0.0,
            se: 0.0,
        },
        hc,
    );
    p.line_segment([at(2.0, 9.6), at(11.5, 9.6)], Stroke::new(1.0_f32, rgb(0xC9C9D0)));
    p.line_segment([at(6.8, 5.8), at(6.8, 13.5)], Stroke::new(1.0_f32, rgb(0xC9C9D0)));
    p.rect_stroke(caixa, 1.5 * u, st);
    // lápis
    p.line_segment([at(9.6, 14.2), at(14.6, 9.2)], Stroke::new(2.4 * u, hc));
    tri(
        p,
        [at(8.4, 15.4), at(9.0, 13.4), at(10.4, 14.8)],
        ICON_FG,
    );
}

pub(crate) fn draw_icon(p: &egui::Painter, r: Rect, icon: Icon) {
    let s = r.width();
    let u = s / 16.0;
    let at = |x: f32, y: f32| Pos2::new(r.left() + x * u, r.top() + y * u);
    let w = (1.6 * u).clamp(1.1, 2.4);
    // Cor de cada ícone (toque de cor no ribbon; o resto fica neutro)
    let col = match icon {
        Icon::Filter | Icon::Search | Icon::Undo | Icon::Redo | Icon::Save | Icon::Replace => {
            ACCENT_DARK
        }
        Icon::Sigma | Icon::Relations => C_PURPLE,
        Icon::Compact | Icon::Eye => C_GREEN,
        Icon::Index | Icon::Cut => C_ORANGE,
        Icon::Copy => C_BLUE,
        _ => ICON_FG,
    };
    let st = Stroke::new(w, col);
    match icon {
        Icon::Logo => {
            // Cilindro de base de dados, em tons do azul Adwaita.
            let c = r.center();
            let rx = s * 0.34;
            let ry = s * 0.11;
            let topo = Pos2::new(c.x, r.top() + s * 0.26);
            let fundo = Pos2::new(c.x, r.bottom() - s * 0.26);
            let corpo = rgb(0x1A5FB4);
            p.rect_filled(
                Rect::from_min_max(Pos2::new(c.x - rx, topo.y), Pos2::new(c.x + rx, fundo.y)),
                0.0,
                corpo,
            );
            for (y, cor) in [
                (fundo, corpo),
                (
                    Pos2::new(c.x, topo.y + (fundo.y - topo.y) * 0.55),
                    rgb(0x3584E4),
                ),
                (
                    Pos2::new(c.x, topo.y + (fundo.y - topo.y) * 0.28),
                    rgb(0x3584E4),
                ),
                (topo, rgb(0x99C1F1)),
            ] {
                p.add(Shape::ellipse_filled(y, Vec2::new(rx, ry), cor));
            }
        }
        Icon::Table | Icon::Query => {
            let b = r.shrink(s * 0.09);
            let rd = s * 0.1;
            let hc = if matches!(icon, Icon::Query) {
                C_GREEN
            } else {
                ACCENT
            };
            p.rect_filled(b, rd, Color32::WHITE);
            p.rect_filled(
                Rect::from_min_size(b.min, Vec2::new(b.width(), b.height() * 0.28)),
                Rounding {
                    nw: rd,
                    ne: rd,
                    sw: 0.0,
                    se: 0.0,
                },
                hc,
            );
            let fino = Stroke::new(1.0_f32, rgb(0xDADADF));
            for i in 1..3 {
                let y = b.top() + b.height() * (0.28 + 0.24 * i as f32);
                p.line_segment([Pos2::new(b.left(), y), Pos2::new(b.right(), y)], fino);
            }
            p.line_segment(
                [
                    Pos2::new(b.center().x, b.top() + b.height() * 0.28),
                    Pos2::new(b.center().x, b.bottom()),
                ],
                fino,
            );
            p.rect_stroke(b, rd, Stroke::new(1.0_f32, rgb(0xB5B5BC)));
            if matches!(icon, Icon::Query) {
                let c = Pos2::new(r.right() - s * 0.28, r.bottom() - s * 0.28);
                let rr = s * 0.17;
                p.circle_filled(c, rr, Color32::WHITE);
                p.circle_stroke(c, rr, Stroke::new((1.5 * u).max(1.0), darken(hc, 0.1)));
                p.line_segment(
                    [
                        c + Vec2::new(rr * 0.7, rr * 0.7),
                        c + Vec2::new(rr * 1.7, rr * 1.7),
                    ],
                    Stroke::new((1.8 * u).max(1.2), darken(hc, 0.1)),
                );
            }
        }
        Icon::Filter => {
            let pts = vec![
                at(2.5, 3.5),
                at(13.5, 3.5),
                at(9.0, 9.0),
                at(9.0, 13.2),
                at(7.0, 12.0),
                at(7.0, 9.0),
                at(2.5, 3.5),
            ];
            p.add(Shape::line(pts, st));
        }
        Icon::Undo | Icon::Redo => {
            let flip = if matches!(icon, Icon::Redo) { -1.0 } else { 1.0 };
            let c = r.center();
            let rad = s * 0.32;
            let pts: Vec<Pos2> = (0..=8)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.0 - i as f32 / 8.0);
                    Pos2::new(c.x + flip * rad * a.cos(), c.y + s * 0.1 - rad * a.sin())
                })
                .collect();
            p.add(Shape::line(pts, st));
            let h = Pos2::new(c.x - flip * rad, c.y + s * 0.1);
            tri(
                p,
                [
                    Pos2::new(h.x - 3.5 * u.max(0.8), h.y),
                    Pos2::new(h.x + 3.5 * u.max(0.8), h.y),
                    Pos2::new(h.x, h.y + 5.0 * u.max(0.8)),
                ],
                col,
            );
        }
        Icon::Plus => {
            let g = Stroke::new(w * 1.15, C_GREEN);
            p.line_segment([at(8.0, 3.0), at(8.0, 13.0)], g);
            p.line_segment([at(3.0, 8.0), at(13.0, 8.0)], g);
        }
        Icon::Cross => {
            let g = Stroke::new(w * 1.15, C_RED);
            p.line_segment([at(4.0, 4.0), at(12.0, 12.0)], g);
            p.line_segment([at(12.0, 4.0), at(4.0, 12.0)], g);
        }
        Icon::Refresh => {
            let pts: Vec<Pos2> = (0..=14)
                .map(|i| {
                    let a = (60.0_f32 + 270.0 * i as f32 / 14.0).to_radians();
                    at(8.0 + 5.0 * a.cos(), 8.0 - 5.0 * a.sin())
                })
                .collect();
            p.add(Shape::line(pts, st));
            tri(p, [at(9.0, 0.8), at(14.0, 3.0), at(9.8, 6.4)], col);
        }
        Icon::Sigma => {
            let pts = vec![
                at(11.5, 3.5),
                at(4.5, 3.5),
                at(8.5, 8.0),
                at(4.5, 12.5),
                at(11.5, 12.5),
            ];
            p.add(Shape::line(pts, st));
        }
        Icon::Search => {
            p.circle_stroke(at(7.0, 7.0), 4.5 * u, st);
            p.line_segment([at(10.4, 10.4), at(14.0, 14.0)], Stroke::new(w * 1.2, col));
        }
        Icon::SortAsc | Icon::SortDesc => {
            let asc = matches!(icon, Icon::SortAsc);
            let (a, b, c) = if asc {
                (10.0, 12.0, 15.0)
            } else {
                (15.0, 12.0, 10.0)
            };
            p.line_segment([at(7.0, 4.0), at(a, 4.0)], st);
            p.line_segment([at(7.0, 8.0), at(b, 8.0)], st);
            p.line_segment([at(7.0, 12.0), at(c, 12.0)], st);
            let az = Stroke::new(w, C_BLUE);
            if asc {
                p.line_segment([at(3.5, 13.0), at(3.5, 4.0)], az);
                tri(p, [at(1.0, 5.5), at(6.0, 5.5), at(3.5, 2.2)], C_BLUE);
            } else {
                p.line_segment([at(3.5, 3.0), at(3.5, 12.0)], az);
                tri(p, [at(1.0, 10.5), at(6.0, 10.5), at(3.5, 13.8)], C_BLUE);
            }
        }
        Icon::Import | Icon::Export => {
            let pts = vec![at(2.5, 10.0), at(2.5, 13.5), at(13.5, 13.5), at(13.5, 10.0)];
            p.add(Shape::line(pts, st));
            let az = Stroke::new(w, C_BLUE);
            if matches!(icon, Icon::Import) {
                p.line_segment([at(8.0, 2.0), at(8.0, 8.5)], az);
                tri(p, [at(4.8, 7.2), at(11.2, 7.2), at(8.0, 10.6)], C_BLUE);
            } else {
                p.line_segment([at(8.0, 10.0), at(8.0, 3.5)], az);
                tri(p, [at(4.8, 4.8), at(11.2, 4.8), at(8.0, 1.4)], C_BLUE);
            }
        }
        Icon::Play => {
            tri(p, [at(4.5, 2.5), at(4.5, 13.5), at(13.0, 8.0)], C_GREEN);
        }
        Icon::Cut => {
            p.circle_stroke(at(4.5, 12.0), 2.2 * u, st);
            p.circle_stroke(at(11.5, 12.0), 2.2 * u, st);
            p.line_segment([at(5.6, 10.2), at(11.0, 2.0)], st);
            p.line_segment([at(10.4, 10.2), at(5.0, 2.0)], st);
        }
        Icon::Copy => {
            p.rect_stroke(Rect::from_min_max(at(2.5, 2.5), at(10.0, 11.0)), 1.5 * u, st);
            let frente = Rect::from_min_max(at(6.0, 5.5), at(13.5, 14.0));
            p.rect_filled(frente, 1.5 * u, Color32::WHITE);
            p.rect_stroke(frente, 1.5 * u, st);
        }
        Icon::Compact => {
            p.add(Shape::ellipse_stroke(
                at(8.0, 4.5),
                Vec2::new(5.0 * u, 2.0 * u),
                st,
            ));
            p.line_segment([at(3.0, 4.5), at(3.0, 11.5)], st);
            p.line_segment([at(13.0, 4.5), at(13.0, 11.5)], st);
            let pts: Vec<Pos2> = (0..=8)
                .map(|i| {
                    let a = std::f32::consts::PI * i as f32 / 8.0;
                    at(8.0 + 5.0 * a.cos(), 11.5 + 2.0 * a.sin())
                })
                .collect();
            p.add(Shape::line(pts, st));
        }
        Icon::Index => {
            for y in [4.0_f32, 8.0, 12.0] {
                p.circle_filled(at(3.2, y), 1.2 * u, col);
            }
            p.line_segment([at(6.0, 4.0), at(14.0, 4.0)], st);
            p.line_segment([at(6.0, 8.0), at(14.0, 8.0)], st);
            p.line_segment([at(6.0, 12.0), at(11.0, 12.0)], st);
        }
        Icon::Relations => {
            let a = Rect::from_min_max(at(1.5, 2.0), at(7.0, 6.5));
            let b = Rect::from_min_max(at(9.0, 9.5), at(14.5, 14.0));
            p.rect_filled(a, 1.0 * u, Color32::WHITE);
            p.rect_filled(b, 1.0 * u, Color32::WHITE);
            p.rect_stroke(a, 1.0 * u, st);
            p.rect_stroke(b, 1.0 * u, st);
            p.line_segment([at(2.5, 4.2), at(6.0, 4.2)], Stroke::new(0.8_f32, col));
            p.line_segment([at(10.0, 11.8), at(13.5, 11.8)], Stroke::new(0.8_f32, col));
            p.add(Shape::line(vec![at(7.0, 4.2), at(8.0, 4.2), at(8.0, 11.8), at(9.0, 11.8)], st));
        }
        Icon::Sql => {
            let az = Stroke::new(w, C_BLUE);
            p.add(Shape::line(vec![at(6.0, 4.0), at(2.0, 8.0), at(6.0, 12.0)], az));
            p.add(Shape::line(vec![at(10.0, 4.0), at(14.0, 8.0), at(10.0, 12.0)], az));
            p.line_segment([at(9.0, 3.0), at(7.0, 13.0)], Stroke::new(w * 0.8, col));
        }
        Icon::Design => tabela_esboco(p, r, ACCENT),
        Icon::QueryDesign => tabela_esboco(p, r, C_PURPLE),
        Icon::Edit => {
            p.line_segment([at(4.5, 11.5), at(11.5, 4.5)], Stroke::new(w * 1.5, col));
            tri(p, [at(2.5, 13.5), at(3.2, 10.6), at(5.4, 12.8)], col);
            p.line_segment([at(11.5, 4.5), at(13.0, 3.0)], Stroke::new(w * 1.5, C_ORANGE));
        }
        Icon::Eye => {
            p.add(Shape::ellipse_stroke(
                at(8.0, 8.0),
                Vec2::new(6.5 * u, 3.8 * u),
                st,
            ));
            p.circle_filled(at(8.0, 8.0), 1.9 * u, col);
        }
        Icon::Save => {
            let corpo = Rect::from_min_max(at(2.5, 2.5), at(13.5, 13.5));
            p.rect_filled(corpo, 1.2 * u, ACCENT);
            p.rect_stroke(corpo, 1.2 * u, Stroke::new(w, darken(ACCENT, 0.15)));
            p.rect_filled(Rect::from_min_max(at(4.5, 2.8), at(11.5, 7.0)), 0.0, Color32::WHITE);
            p.rect_filled(Rect::from_min_max(at(4.8, 9.0), at(11.2, 13.2)), 0.8 * u, Color32::WHITE);
            p.rect_filled(Rect::from_min_max(at(8.8, 9.8), at(10.2, 12.4)), 0.3 * u, ACCENT);
        }
        Icon::Replace => {
            // duas setas em sentidos opostos
            p.line_segment([at(2.5, 5.0), at(11.5, 5.0)], st);
            tri(p, [at(10.0, 2.2), at(10.0, 7.8), at(14.0, 5.0)], col);
            p.line_segment([at(13.5, 11.0), at(4.5, 11.0)], st);
            tri(p, [at(6.0, 8.2), at(6.0, 13.8), at(2.0, 11.0)], col);
        }
        Icon::Badge(txt, col) => match txt {
            "E" => draw_icon(p, r, Icon::Design),
            "QD" => draw_icon(p, r, Icon::QueryDesign),
            "S" => draw_icon(p, r, Icon::Sql),
            _ => {
                let b = r.shrink(s * 0.06);
                p.rect_filled(b, s * 0.2, mix(col, Color32::WHITE, 0.82));
                p.text(
                    b.center(),
                    Align2::CENTER_CENTER,
                    txt,
                    FontId::proportional(s * 0.5),
                    darken(col, 0.15),
                );
            }
        },
    }
}
