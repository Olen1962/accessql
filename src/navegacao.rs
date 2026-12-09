use crate::{estado::*, icones::*, tema::*};
use eframe::egui::{
    self, Align2, Color32, FontId, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};

impl AccessApp {
    pub(crate) fn nav_pane(&mut self, ctx: &egui::Context) {
        let mut to_open: Option<(ObjKind, String)> = None;
        let mut to_sql: Option<String> = None;
        let mut to_estr: Option<String> = None;
        let mut to_ren: Option<(ObjKind, String)> = None;
        let mut to_dup: Option<(ObjKind, String)> = None;
        let mut to_del: Option<(ObjKind, String)> = None;
        let mut to_qbe: Option<String> = None;
        let mut to_del_multi = false;
        let visiveis = self.nav_visiveis();

        let nav_resp = egui::SidePanel::left("nav")
            .resizable(true)
            .default_width(230.0)
            .width_range(170.0..=420.0)
            .frame(Frame::none().fill(NAV_BG))
            .show(ctx, |ui| {
                let (r, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 27.0), Sense::hover());
                let p = ui.painter().clone();
                p.rect_filled(r, 0.0, NAV_HEAD);
                p.text(
                    Pos2::new(r.left() + 8.0, r.center().y),
                    Align2::LEFT_CENTER,
                    "Todos os Objetos",
                    FontId::proportional(13.0),
                    TEXT,
                );
                Frame::none()
                    .inner_margin(Margin::same(4.0))
                    .show(ui, |ui| {
                        let w = ui.available_width();
                        ui.add(
                            egui::TextEdit::singleline(&mut self.nav_filter)
                                .id(egui::Id::new("nav_filter"))
                                .hint_text("Procurar...")
                                .desired_width(w),
                        );
                    });
                let nav = self.nav.clone();
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        if self.db.is_none() {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new("  Nenhuma base de dados aberta")
                                    .size(12.0)
                                    .color(MUTED),
                            );
                        }
                        for (gi, grp) in nav.iter().enumerate() {
                            let (gname, kind, items) = (grp.name, grp.kind, &grp.items);
                            let (hr, hresp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 22.0),
                                Sense::click(),
                            );
                            let p = ui.painter().clone();
                            p.rect_filled(
                                hr,
                                0.0,
                                if hresp.hovered() {
                                    rgb(0x8FADD8)
                                } else {
                                    NAV_GROUP
                                },
                            );
                            let c = Pos2::new(hr.left() + 12.0, hr.center().y);
                            if self.nav_open[gi] {
                                tri(
                                    &p,
                                    [
                                        Pos2::new(c.x - 4.0, c.y - 2.0),
                                        Pos2::new(c.x + 4.0, c.y - 2.0),
                                        Pos2::new(c.x, c.y + 3.0),
                                    ],
                                    Color32::WHITE,
                                );
                            } else {
                                tri(
                                    &p,
                                    [
                                        Pos2::new(c.x - 2.0, c.y - 4.0),
                                        Pos2::new(c.x - 2.0, c.y + 4.0),
                                        Pos2::new(c.x + 3.0, c.y),
                                    ],
                                    Color32::WHITE,
                                );
                            }
                            p.text(
                                Pos2::new(hr.left() + 24.0, hr.center().y),
                                Align2::LEFT_CENTER,
                                gname,
                                FontId::proportional(13.0),
                                Color32::WHITE,
                            );
                            if hresp.clicked() {
                                self.nav_open[gi] = !self.nav_open[gi];
                            }
                            if !self.nav_open[gi] {
                                continue;
                            }
                            for (ii, name) in items.iter().enumerate() {
                                let f = self.nav_filter.to_lowercase();
                                if !f.is_empty() && !name.to_lowercase().contains(&f) {
                                    continue;
                                }
                                let (rr, rresp) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 21.0),
                                    Sense::click(),
                                );
                                let p = ui.painter().clone();
                                if self.nav_esta_selecionado(gi, ii) {
                                    p.rect_filled(
                                        rr.shrink2(Vec2::new(4.0, 1.0)),
                                        5.0,
                                        ACCENT_TINT,
                                    );
                                } else if rresp.hovered() {
                                    p.rect_filled(
                                        rr.shrink2(Vec2::new(4.0, 1.0)),
                                        5.0,
                                        Color32::from_black_alpha(0x12),
                                    );
                                }
                                draw_icon(
                                    &p,
                                    Rect::from_center_size(
                                        Pos2::new(rr.left() + 18.0, rr.center().y),
                                        Vec2::splat(16.0),
                                    ),
                                    kind.icon(),
                                );
                                p.text(
                                    Pos2::new(rr.left() + 32.0, rr.center().y),
                                    Align2::LEFT_CENTER,
                                    name,
                                    FontId::proportional(13.0),
                                    TEXT,
                                );
                                if rresp.clicked() {
                                    let m = ui.input(|i| i.modifiers);
                                    self.nav_clique((gi, ii), m.command, m.shift, &visiveis);
                                }
                                // botão direito num objeto fora da seleção: passa a ser a seleção
                                if rresp.secondary_clicked() && !self.nav_esta_selecionado(gi, ii)
                                {
                                    self.nav_multi = vec![(gi, ii)];
                                    self.nav_sel = Some((gi, ii));
                                }
                                let n_sel = if self.nav_esta_selecionado(gi, ii) {
                                    self.nav_num_selecionados()
                                } else {
                                    1
                                };
                                if rresp.double_clicked() {
                                    to_open = Some((kind, name.to_string()));
                                }
                                rresp.context_menu(|ui| {
                                    if n_sel > 1 {
                                        if ui
                                            .button(format!("Eliminar {} objetos (Delete)", n_sel))
                                            .clicked()
                                        {
                                            to_del_multi = true;
                                            ui.close_menu();
                                        }
                                        return;
                                    }
                                    if ui.button("Abrir").clicked() {
                                        to_open = Some((kind, name.to_string()));
                                        ui.close_menu();
                                    }
                                    if ui.button("Mudar o Nome (F2)").clicked() {
                                        to_ren = Some((kind, name.to_string()));
                                        ui.close_menu();
                                    }
                                    if ui.button("Duplicar (Ctrl+D)").clicked() {
                                        to_dup = Some((kind, name.to_string()));
                                        ui.close_menu();
                                    }
                                    if ui.button("Eliminar (Delete)").clicked() {
                                        to_del = Some((kind, name.to_string()));
                                        ui.close_menu();
                                    }
                                    if kind == ObjKind::Table
                                        && ui.button("Vista Estrutura").clicked()
                                    {
                                        to_estr = Some(name.to_string());
                                        ui.close_menu();
                                    }
                                    if kind == ObjKind::Query && ui.button("Vista SQL").clicked() {
                                        to_sql = Some(name.to_string());
                                        ui.close_menu();
                                    }
                                    if kind == ObjKind::Query
                                        && ui.button("Vista Estrutura (QBE)").clicked()
                                    {
                                        to_qbe = Some(name.to_string());
                                        ui.close_menu();
                                    }
                                });
                            }
                        }
                    });
                let full = ui.max_rect();
                ui.painter().line_segment(
                    [full.right_top(), full.right_bottom()],
                    Stroke::new(1.0_f32, RIBBON_LINE),
                );
            });
        self.nav_rect = Some(nav_resp.response.rect);

        if to_del_multi {
            self.pedir_eliminar_nav();
        }
        if let Some((k, n)) = to_open {
            self.open_doc(k, n);
            self.foco_nav = false;
        }
        if let Some(n) = to_sql {
            self.abrir_vista_sql(&n);
            self.foco_nav = false;
        }
        if let Some(n) = to_estr {
            self.abrir_estrutura(&n);
            self.foco_nav = false;
        }
        if let Some(n) = to_qbe {
            self.abrir_qbe(Some(n));
            self.foco_nav = false;
        }
        if let Some((k, n)) = to_ren {
            self.renomear_obj = Some((k, n.clone(), n));
        }
        if let Some((k, n)) = to_dup {
            self.pedir_duplicar_objeto(k, &n);
        }
        if let Some((k, n)) = to_del {
            self.pedir_eliminar_objeto(k, n);
        }
    }
}

// ───────────────────────────── Seleção múltipla ─────────────────────────────

/// Posição de um objeto no painel: (grupo, índice dentro do grupo).
pub(crate) type PosNav = (usize, usize);

/// Objetos visíveis, pela ordem em que aparecem: só os grupos abertos e os
/// nomes que contêm o filtro.
pub(crate) fn objetos_visiveis(grupos: &[NavGroup], abertos: &[bool], filtro: &str) -> Vec<PosNav> {
    let f = filtro.to_lowercase();
    let mut v = Vec::new();
    for (gi, g) in grupos.iter().enumerate() {
        if !abertos.get(gi).copied().unwrap_or(true) {
            continue;
        }
        for (ii, n) in g.items.iter().enumerate() {
            if f.is_empty() || n.to_lowercase().contains(&f) {
                v.push((gi, ii));
            }
        }
    }
    v
}

/// Aplica um clique à seleção.
/// - sem modificadores: seleciona só o objeto;
/// - Ctrl: acrescenta ou retira o objeto;
/// - Shift: seleciona o intervalo desde a âncora (o último objeto clicado);
/// - Ctrl+Shift: acrescenta o intervalo à seleção.
///
/// `multi` guarda todos os selecionados e `sel` é a âncora. Com `multi` vazio, a
/// seleção é só `sel`.
pub(crate) fn aplicar_clique(
    multi: &mut Vec<PosNav>,
    sel: &mut Option<PosNav>,
    alvo: PosNav,
    ctrl: bool,
    shift: bool,
    visiveis: &[PosNav],
) {
    if shift {
        if let Some(ancora) = *sel {
            let a = visiveis.iter().position(|v| *v == ancora);
            let b = visiveis.iter().position(|v| *v == alvo);
            if let (Some(a), Some(b)) = (a, b) {
                let faixa = visiveis[a.min(b)..=a.max(b)].to_vec();
                if ctrl {
                    if multi.is_empty() {
                        multi.push(ancora);
                    }
                    for v in faixa {
                        if !multi.contains(&v) {
                            multi.push(v);
                        }
                    }
                } else {
                    *multi = faixa;
                }
                return; // a âncora mantém-se
            }
        }
    }
    if ctrl {
        if multi.is_empty() {
            if let Some(s) = *sel {
                multi.push(s);
            }
        }
        if let Some(pos) = multi.iter().position(|v| *v == alvo) {
            multi.remove(pos);
            *sel = multi.last().copied();
        } else {
            multi.push(alvo);
            *sel = Some(alvo);
        }
        return;
    }
    *multi = vec![alvo];
    *sel = Some(alvo);
}

impl AccessApp {
    pub(crate) fn nav_visiveis(&self) -> Vec<PosNav> {
        objetos_visiveis(&self.nav, &self.nav_open, &self.nav_filter)
    }

    pub(crate) fn nav_clique(&mut self, alvo: PosNav, ctrl: bool, shift: bool, visiveis: &[PosNav]) {
        aplicar_clique(&mut self.nav_multi, &mut self.nav_sel, alvo, ctrl, shift, visiveis);
    }

    pub(crate) fn nav_esta_selecionado(&self, gi: usize, ii: usize) -> bool {
        if self.nav_multi.is_empty() {
            self.nav_sel == Some((gi, ii))
        } else {
            self.nav_multi.contains(&(gi, ii))
        }
    }

    pub(crate) fn nav_num_selecionados(&self) -> usize {
        if self.nav_multi.is_empty() {
            usize::from(self.nav_sel.is_some())
        } else {
            self.nav_multi.len()
        }
    }

    /// Tipo e nome dos objetos selecionados, pela ordem do painel.
    pub(crate) fn nav_objetos_selecionados(&self) -> Vec<(ObjKind, String)> {
        let mut v = Vec::new();
        for (gi, g) in self.nav.iter().enumerate() {
            for (ii, n) in g.items.iter().enumerate() {
                if self.nav_esta_selecionado(gi, ii) {
                    v.push((g.kind, n.clone()));
                }
            }
        }
        v
    }

    /// Ctrl+A no painel: seleciona todos os objetos visíveis.
    pub(crate) fn nav_selecionar_tudo(&mut self) {
        let v = self.nav_visiveis();
        if v.is_empty() {
            return;
        }
        self.nav_sel = v.last().copied();
        self.nav_multi = v;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn grupos() -> Vec<NavGroup> {
        vec![
            NavGroup {
                name: "Tabelas",
                kind: ObjKind::Table,
                items: vec!["Clientes".into(), "Encomendas".into(), "Produtos".into()],
            },
            NavGroup {
                name: "Consultas",
                kind: ObjKind::Query,
                items: vec!["Em Falta".into(), "Por Cliente".into()],
            },
        ]
    }

    fn vis() -> Vec<PosNav> {
        objetos_visiveis(&grupos(), &[true, true], "")
    }

    #[test]
    fn visiveis_respeitam_grupos_abertos_e_filtro() {
        assert_eq!(vis().len(), 5);
        assert_eq!(objetos_visiveis(&grupos(), &[true, false], "").len(), 3);
        assert_eq!(
            objetos_visiveis(&grupos(), &[true, true], "CLIENTE"),
            vec![(0, 0), (1, 1)]
        );
        assert!(objetos_visiveis(&grupos(), &[true, true], "xyz").is_empty());
    }

    #[test]
    fn clique_simples_seleciona_so_um() {
        let (mut m, mut s) = (Vec::new(), None);
        aplicar_clique(&mut m, &mut s, (0, 1), false, false, &vis());
        aplicar_clique(&mut m, &mut s, (0, 2), false, false, &vis());
        assert_eq!(m, vec![(0, 2)]);
        assert_eq!(s, Some((0, 2)));
    }

    #[test]
    fn ctrl_acrescenta_e_retira() {
        let (mut m, mut s) = (Vec::new(), None);
        aplicar_clique(&mut m, &mut s, (0, 0), false, false, &vis());
        aplicar_clique(&mut m, &mut s, (0, 2), true, false, &vis());
        aplicar_clique(&mut m, &mut s, (1, 0), true, false, &vis());
        assert_eq!(m, vec![(0, 0), (0, 2), (1, 0)]);
        assert_eq!(s, Some((1, 0)));
        // retirar um objeto
        aplicar_clique(&mut m, &mut s, (0, 2), true, false, &vis());
        assert_eq!(m, vec![(0, 0), (1, 0)]);
        // retirar até ficar vazio
        aplicar_clique(&mut m, &mut s, (0, 0), true, false, &vis());
        aplicar_clique(&mut m, &mut s, (1, 0), true, false, &vis());
        assert!(m.is_empty());
        assert_eq!(s, None);
    }

    #[test]
    fn ctrl_sem_multiplos_parte_da_selecao_simples() {
        // seleção simples antiga (só `sel`, `multi` vazio) passa a contar ao usar Ctrl
        let (mut m, mut s) = (Vec::new(), Some((0, 1)));
        aplicar_clique(&mut m, &mut s, (1, 1), true, false, &vis());
        assert_eq!(m, vec![(0, 1), (1, 1)]);
    }

    #[test]
    fn shift_seleciona_o_intervalo_atravessando_grupos() {
        let (mut m, mut s) = (Vec::new(), None);
        aplicar_clique(&mut m, &mut s, (0, 1), false, false, &vis());
        aplicar_clique(&mut m, &mut s, (1, 0), false, true, &vis());
        assert_eq!(m, vec![(0, 1), (0, 2), (1, 0)]);
        assert_eq!(s, Some((0, 1)), "a âncora não muda");
        // outro Shift recalcula desde a mesma âncora (também para trás)
        aplicar_clique(&mut m, &mut s, (0, 0), false, true, &vis());
        assert_eq!(m, vec![(0, 0), (0, 1)]);
    }

    #[test]
    fn ctrl_shift_acrescenta_o_intervalo() {
        let (mut m, mut s) = (Vec::new(), None);
        aplicar_clique(&mut m, &mut s, (0, 0), false, false, &vis());
        aplicar_clique(&mut m, &mut s, (1, 1), true, false, &vis());
        // âncora passou a (1,1); intervalo até (1,0)
        aplicar_clique(&mut m, &mut s, (1, 0), true, true, &vis());
        assert_eq!(m, vec![(0, 0), (1, 1), (1, 0)]);
    }

    #[test]
    fn shift_sem_ancora_visivel_comporta_se_como_clique_simples() {
        let (mut m, mut s) = (Vec::new(), None);
        aplicar_clique(&mut m, &mut s, (0, 2), false, true, &vis());
        assert_eq!(m, vec![(0, 2)]);
        assert_eq!(s, Some((0, 2)));
    }
}
