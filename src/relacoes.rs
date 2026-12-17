//! Relações: diagrama gráfico das chaves estrangeiras, criação por arrastar,
//! ações referenciais e verificação de integridade.

use crate::{
    db::Relacao,
    estado::*,
    tema::*,
};
use eframe::egui::{
    self, Align2, FontId, Id, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2,
};

#[derive(Clone, Debug)]
pub(crate) struct CampoRel {
    pub nome: String,
    pub chave: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct CaixaRel {
    pub nome: String,
    pub ret: Rect,
    pub campos: Vec<CampoRel>,
}

#[derive(Clone, Debug)]
pub(crate) struct ArrastarRel {
    pub(crate) tabela: usize,
    pub(crate) campo: usize,
    pub(crate) inicio: Pos2,
    pub(crate) atual: Pos2,
}

/// Estado da janela «Relações».
pub(crate) struct EstRelacoes {
    pub(crate) lista: Vec<Relacao>,
    pub(crate) caixas: Vec<CaixaRel>,
    pub(crate) selecionada: Option<usize>,
    pub(crate) arrastar: Option<ArrastarRel>,
    pub(crate) area: Rect,
    pub(crate) criar_aberto: bool,
    pub(crate) impor: bool,
    pub(crate) violacoes: Option<Vec<String>>,
    pub(crate) info: String,
    pub(crate) info_erro: bool,
    // Criação e edição de relação
    pub(crate) tabelas: Vec<String>,
    pub(crate) origem_tabela: String,
    pub(crate) origem_campo: String,
    pub(crate) destino_tabela: String,
    pub(crate) destino_campo: String,
    pub(crate) on_delete: String,
    pub(crate) on_update: String,
}

impl Default for EstRelacoes {
    fn default() -> Self {
        Self {
            lista: Vec::new(),
            caixas: Vec::new(),
            selecionada: None,
            arrastar: None,
            area: Rect::ZERO,
            criar_aberto: false,
            impor: false,
            violacoes: None,
            info: String::new(),
            info_erro: false,
            tabelas: Vec::new(),
            origem_tabela: String::new(),
            origem_campo: String::new(),
            destino_tabela: String::new(),
            destino_campo: String::new(),
            on_delete: "NO ACTION".into(),
            on_update: "NO ACTION".into(),
        }
    }
}

enum AcR {
    Impor(bool),
    Verificar,
    Criar,
    Atualizar,
    Remover,
}

fn rect_campo(c: &CaixaRel, indice: usize) -> Rect {
    Rect::from_min_size(
        Pos2::new(c.ret.min.x + 4.0, c.ret.min.y + 24.0 + indice as f32 * 18.0),
        Vec2::new(c.ret.width() - 8.0, 18.0),
    )
}

fn indice_campo(c: &CaixaRel, nome: &str) -> Option<usize> {
    let alvo = nome.split(',').next().unwrap_or(nome).trim();
    c.campos.iter().position(|f| f.nome.eq_ignore_ascii_case(alvo))
}

fn primeiro(texto: &str) -> &str {
    texto.split(',').next().unwrap_or(texto).trim()
}

fn tipo_relacao(e: &EstRelacoes, ri: usize, filho: usize, ff: usize) -> (&'static str, bool, bool) {
    let r = &e.lista[ri];
    let unico = e.caixas[filho].campos[ff].chave;
    let junção = e
        .lista
        .iter()
        .filter(|x| x.tabela.eq_ignore_ascii_case(&r.tabela))
        .count()
        > 1
        && unico;
    let rotulo = if junção {
        "N:M"
    } else if unico {
        "1:1"
    } else {
        "1:N"
    };
    (rotulo, unico, junção)
}

fn resolver_arrasto(e: &mut EstRelacoes, origem: ArrastarRel, destino: Option<(usize, usize)>) {
    let Some((t2, f2)) = destino else {
        e.arrastar = None;
        return;
    };
    e.arrastar = None;
    if origem.tabela == t2 {
        return;
    }
    let (child, parent) = if e.caixas[origem.tabela].campos[origem.campo].chave
        && !e.caixas[t2].campos[f2].chave
    {
        ((t2, f2), (origem.tabela, origem.campo))
    } else if e.caixas[t2].campos[f2].chave
        && !e.caixas[origem.tabela].campos[origem.campo].chave
    {
        ((origem.tabela, origem.campo), (t2, f2))
    } else {
        ((origem.tabela, origem.campo), (t2, f2))
    };
    e.origem_tabela = e.caixas[child.0].nome.clone();
    e.origem_campo = e.caixas[child.0].campos[child.1].nome.clone();
    e.destino_tabela = e.caixas[parent.0].nome.clone();
    e.destino_campo = e.caixas[parent.0].campos[parent.1].nome.clone();
    e.selecionada = None;
    e.criar_aberto = true;
    e.info = "Confirme as ações «Ao eliminar» e «Ao atualizar» e crie a relação.".into();
    e.info_erro = false;
}

impl AccessApp {
    pub(crate) fn abrir_relacoes(&mut self) {
        let Some(db) = self.db.as_ref() else {
            self.msg = "Abra ou crie uma base de dados primeiro".into();
            return;
        };
        let mut tabelas = db.list_tables().unwrap_or_default();
        tabelas.sort();
        let mut caixas = Vec::new();
        for (i, nome) in tabelas.iter().enumerate() {
            let campos: Vec<CampoRel> = db
                .info_tabela(nome)
                .map(|(c, _)| {
                    c.into_iter()
                        .map(|f| CampoRel {
                            nome: f.nome,
                            chave: f.pk || f.unico,
                        })
                        .collect()
                })
                .unwrap_or_default();
            let altura = 28.0 + campos.len() as f32 * 18.0;
            let col = i % 4;
            let lin = i / 4;
            caixas.push(CaixaRel {
                nome: nome.clone(),
                ret: Rect::from_min_size(
                    Pos2::new(24.0 + col as f32 * 220.0, 20.0 + lin as f32 * 210.0),
                    Vec2::new(200.0, altura),
                ),
                campos,
            });
        }
        let mut e = EstRelacoes {
            impor: db.foreign_keys_ativas(),
            tabelas,
            caixas,
            on_delete: "NO ACTION".into(),
            on_update: "NO ACTION".into(),
            ..Default::default()
        };
        match db.lista_relacoes() {
            Ok(l) => e.lista = l,
            Err(err) => {
                e.info = err;
                e.info_erro = true;
            }
        }
        self.relacoes = Some(e);
    }

    fn desenhar_diagrama(&self, ui: &mut Ui, e: &mut EstRelacoes) {
        let (area, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width().max(420.0), 320.0),
            Sense::hover(),
        );
        e.area = area;
        let p = ui.painter().clone();
        p.rect_filled(area, 0.0, VIEW_BG);
        p.rect_stroke(area, 0.0, Stroke::new(1.0_f32, BORDER));

        // Ligações
        for (ri, r) in e.lista.iter().enumerate() {
            let Some(pai) = e.caixas.iter().position(|c| c.nome.eq_ignore_ascii_case(&r.ref_tabela)) else { continue };
            let Some(filho) = e.caixas.iter().position(|c| c.nome.eq_ignore_ascii_case(&r.tabela)) else { continue };
            let (Some(fp), Some(ff)) = (
                indice_campo(&e.caixas[pai], &r.ref_colunas),
                indice_campo(&e.caixas[filho], &r.colunas),
            ) else { continue };
            let cp = rect_campo(&e.caixas[pai], fp).translate(area.min.to_vec2());
            let cf = rect_campo(&e.caixas[filho], ff).translate(area.min.to_vec2());
            let (a, b) = if cp.center().x <= cf.center().x {
                (Pos2::new(cp.max.x, cp.center().y), Pos2::new(cf.min.x, cf.center().y))
            } else {
                (Pos2::new(cp.min.x, cp.center().y), Pos2::new(cf.max.x, cf.center().y))
            };
            let cor = if e.selecionada == Some(ri) { ACCENT } else { C_GRAY };
            p.line_segment([a, b], Stroke::new(2.0_f32, cor));
            let meio = a + b.to_vec2() * 0.5f32;
            let (rotulo, unico, junção) = tipo_relacao(e, ri, filho, ff);
            p.text(
                meio + Vec2::new(0.0, -9.0),
                Align2::CENTER_CENTER,
                rotulo,
                FontId::proportional(9.0),
                MUTED,
            );
            p.text(
                Pos2::new(a.x + (b.x - a.x) * 0.18f32, a.y - 8.0),
                Align2::CENTER_CENTER,
                "1",
                FontId::proportional(11.0),
                C_BLUE,
            );
            p.text(
                Pos2::new(b.x - (b.x - a.x) * 0.18f32, b.y - 8.0),
                Align2::CENTER_CENTER,
                if junção || unico { "1" } else { "∞" },
                FontId::proportional(13.0),
                C_PURPLE,
            );
            let hit = Rect::from_center_size(meio, Vec2::splat(26.0));
            let resp = ui.interact(hit, Id::new(("rel_linha", ri)), Sense::click());
            if resp.clicked() || resp.double_clicked() {
                let r = &e.lista[ri];
                e.selecionada = Some(ri);
                e.origem_tabela = r.tabela.clone();
                e.origem_campo = primeiro(&r.colunas).to_string();
                e.destino_tabela = r.ref_tabela.clone();
                e.destino_campo = primeiro(&r.ref_colunas).to_string();
                e.on_delete = r.ao_apagar.clone();
                e.on_update = r.ao_atualizar.clone();
                if resp.double_clicked() {
                    e.criar_aberto = true;
                }
            }
        }

        // Caixas e campos
        for ti in 0..e.caixas.len() {
            let ret = e.caixas[ti].ret.translate(area.min.to_vec2());
            let cabecalho = Rect::from_min_max(ret.min, Pos2::new(ret.max.x, ret.min.y + 24.0));
            let movimento = ui.interact(cabecalho, Id::new(("rel_cabecalho", ti)), Sense::click_and_drag());
            if movimento.dragged() {
                e.caixas[ti].ret = e.caixas[ti].ret.translate(movimento.drag_delta());
            }
            p.rect_filled(ret, 0.0, VIEW_BG);
            p.rect_stroke(ret, 0.0, Stroke::new(1.0_f32, BORDER));
            p.rect_filled(cabecalho, 0.0, ACCENT_TINT);
            p.text(
                Pos2::new(cabecalho.min.x + 6.0, cabecalho.center().y),
                Align2::LEFT_CENTER,
                &e.caixas[ti].nome,
                FontId::proportional(12.0),
                TEXT,
            );
            let pega = Rect::from_min_size(Pos2::new(ret.max.x - 14.0, ret.max.y - 14.0), Vec2::splat(14.0));
            let resp_pega = ui.interact(pega, Id::new(("rel_resize", ti)), Sense::drag());
            if resp_pega.dragged() {
                let r = &mut e.caixas[ti].ret;
                r.max.x = (r.max.x + resp_pega.drag_delta().x).max(r.min.x + 120.0);
                r.max.y = (r.max.y + resp_pega.drag_delta().y).max(r.min.y + 50.0);
            }
            p.line_segment([Pos2::new(ret.max.x - 10.0, ret.max.y - 3.0), Pos2::new(ret.max.x - 3.0, ret.max.y - 10.0)], Stroke::new(1.0_f32, MUTED_LIGHT));
            p.line_segment([Pos2::new(ret.max.x - 6.0, ret.max.y - 3.0), Pos2::new(ret.max.x - 3.0, ret.max.y - 6.0)], Stroke::new(1.0_f32, MUTED_LIGHT));
            for fi in 0..e.caixas[ti].campos.len() {
                let campo = &e.caixas[ti].campos[fi];
                let cr = rect_campo(&e.caixas[ti], fi).translate(area.min.to_vec2());
                if campo.chave {
                    p.rect_filled(cr, 0.0, ACCENT_TINT);
                }
                p.text(
                    Pos2::new(cr.min.x + 4.0, cr.center().y),
                    Align2::LEFT_CENTER,
                    if campo.chave {
                        format!("🔑 {}", campo.nome)
                    } else {
                        campo.nome.clone()
                    },
                    FontId::proportional(11.0),
                    if campo.chave { C_BLUE } else { TEXT },
                );
                let resp = ui.interact(cr, Id::new(("rel_campo", ti, fi)), Sense::click_and_drag());
                if resp.drag_started() {
                    let pos = resp.interact_pointer_pos().unwrap_or(cr.center());
                    e.arrastar = Some(ArrastarRel {
                        tabela: ti,
                        campo: fi,
                        inicio: pos,
                        atual: pos,
                    });
                }
                if let Some(a) = e.arrastar.as_mut() {
                    if a.tabela == ti && a.campo == fi && resp.dragged() {
                        a.atual = resp.interact_pointer_pos().unwrap_or(a.atual);
                    }
                }
                if resp.drag_stopped() {
                    let alvo = resp.interact_pointer_pos();
                    if let Some(pos) = alvo {
                        let mut destino: Option<(usize, usize)> = None;
                        for ti2 in 0..e.caixas.len() {
                            for fi2 in 0..e.caixas[ti2].campos.len() {
                                if rect_campo(&e.caixas[ti2], fi2).translate(area.min.to_vec2()).contains(pos) {
                                    destino = Some((ti2, fi2));
                                    break;
                                }
                            }
                            if destino.is_some() {
                                break;
                            }
                        }
                        if let Some(origem) = e.arrastar.take() {
                            resolver_arrasto(&mut *e, origem, destino);
                        }
                    } else {
                        e.arrastar = None;
                    }
                }
            }
        }
        if let Some(a) = &e.arrastar {
            p.line_segment([a.inicio, a.atual], Stroke::new(2.0_f32, C_GREEN));
        }
    }

    pub(crate) fn dialogo_relacoes(&mut self, ctx: &egui::Context) {
        let Some(mut e) = self.relacoes.take() else {
            return;
        };
        let mut aberto = true;
        let mut ac: Option<AcR> = None;
        egui::Window::new("Relações")
            .open(&mut aberto)
            .collapsible(false)
            .resizable(true)
            .default_width(900.0)
            .default_height(680.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let antes = e.impor;
                    ui.checkbox(&mut e.impor, "Impor integridade referencial");
                    if e.impor != antes {
                        ac = Some(AcR::Impor(e.impor));
                    }
                    if ui.button("Verificar integridade").clicked() {
                        ac = Some(AcR::Verificar);
                    }
                    ui.weak("Arraste um campo para outro para criar uma relação; clique numa linha para a editar.");
                });
                ui.separator();
                self.desenhar_diagrama(ui, &mut e);

                if let Some(i) = e.selecionada {
                    if let Some(r) = e.lista.get(i).cloned() {
                        ui.add_space(6.0);
                        ui.label(RichText::new(format!(
                            "{}.{} → {}.{}",
                            r.tabela,
                            primeiro(&r.colunas),
                            r.ref_tabela,
                            primeiro(&r.ref_colunas)
                        )).strong());
                        ui.horizontal(|ui| {
                            ui.label("Ao eliminar:");
                            egui::ComboBox::from_id_salt("rel_sel_delete")
                                .selected_text(&e.on_delete)
                                .show_ui(ui, |ui| {
                                    for v in ["NO ACTION", "CASCADE", "SET NULL", "RESTRICT", "SET DEFAULT"] {
                                        ui.selectable_value(&mut e.on_delete, v.to_string(), v);
                                    }
                                });
                            ui.label("Ao atualizar:");
                            egui::ComboBox::from_id_salt("rel_sel_update")
                                .selected_text(&e.on_update)
                                .show_ui(ui, |ui| {
                                    for v in ["NO ACTION", "CASCADE", "SET NULL", "RESTRICT", "SET DEFAULT"] {
                                        ui.selectable_value(&mut e.on_update, v.to_string(), v);
                                    }
                                });
                            if ui.button("Atualizar relação").clicked() {
                                ac = Some(AcR::Atualizar);
                            }
                            if ui.button("Remover").clicked() {
                                ac = Some(AcR::Remover);
                            }
                            if ui.button("X").on_hover_text("Fechar seleção").clicked() {
                                e.selecionada = None;
                            }
                        });
                    }
                }

                if ui
                    .button(if e.criar_aberto { "Ocultar criação" } else { "Criar relação" })
                    .clicked()
                {
                    e.criar_aberto = !e.criar_aberto;
                }
                if e.criar_aberto {
                        ui.horizontal(|ui| {
                            ui.label("Tabela origem:");
                            egui::ComboBox::from_id_salt("rel_origem_t")
                                .selected_text(if e.origem_tabela.is_empty() { "(escolher)" } else { &e.origem_tabela })
                                .show_ui(ui, |ui| {
                                    for t in &e.tabelas {
                                        if ui.selectable_label(e.origem_tabela == *t, t).clicked() {
                                            e.origem_tabela = t.clone();
                                            e.origem_campo.clear();
                                        }
                                    }
                                });
                            ui.label("Campo:");
                            let campos_origem: Vec<String> = if !e.origem_tabela.is_empty() {
                                self.db.as_ref().and_then(|db| db.info_tabela(&e.origem_tabela).ok())
                                    .map(|(c, _)| c.into_iter().map(|f| f.nome).collect())
                                    .unwrap_or_default()
                            } else {
                                Vec::new()
                            };
                            egui::ComboBox::from_id_salt("rel_origem_c")
                                .selected_text(if e.origem_campo.is_empty() { "(escolher)" } else { &e.origem_campo })
                                .show_ui(ui, |ui| {
                                    for c in &campos_origem {
                                        if ui.selectable_label(e.origem_campo == *c, c).clicked() {
                                            e.origem_campo = c.clone();
                                        }
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label("Tabela destino:");
                            egui::ComboBox::from_id_salt("rel_destino_t")
                                .selected_text(if e.destino_tabela.is_empty() { "(escolher)" } else { &e.destino_tabela })
                                .show_ui(ui, |ui| {
                                    for t in &e.tabelas {
                                        if ui.selectable_label(e.destino_tabela == *t, t).clicked() {
                                            e.destino_tabela = t.clone();
                                            e.destino_campo.clear();
                                        }
                                    }
                                });
                            ui.label("Campo:");
                            let campos_destino: Vec<String> = if !e.destino_tabela.is_empty() {
                                self.db.as_ref().and_then(|db| db.info_tabela(&e.destino_tabela).ok())
                                    .map(|(c, _)| {
                                        let pk: Vec<String> = c.iter().filter(|f| f.pk).map(|f| f.nome.clone()).collect();
                                        if pk.is_empty() { c.into_iter().map(|f| f.nome).collect() } else { pk }
                                    })
                                    .unwrap_or_default()
                            } else {
                                Vec::new()
                            };
                            egui::ComboBox::from_id_salt("rel_destino_c")
                                .selected_text(if e.destino_campo.is_empty() { "(escolher)" } else { &e.destino_campo })
                                .show_ui(ui, |ui| {
                                    for c in &campos_destino {
                                        if ui.selectable_label(e.destino_campo == *c, c).clicked() {
                                            e.destino_campo = c.clone();
                                        }
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label("Ao eliminar:");
                            egui::ComboBox::from_id_salt("rel_ondelete")
                                .selected_text(&e.on_delete)
                                .show_ui(ui, |ui| {
                                    for v in ["NO ACTION", "CASCADE", "SET NULL", "RESTRICT", "SET DEFAULT"] {
                                        ui.selectable_value(&mut e.on_delete, v.to_string(), v);
                                    }
                                });
                            ui.label("Ao atualizar:");
                            egui::ComboBox::from_id_salt("rel_onupdate")
                                .selected_text(&e.on_update)
                                .show_ui(ui, |ui| {
                                    for v in ["NO ACTION", "CASCADE", "SET NULL", "RESTRICT", "SET DEFAULT"] {
                                        ui.selectable_value(&mut e.on_update, v.to_string(), v);
                                    }
                                });
                        });
                        if ui.button("Criar relação").clicked() {
                            ac = Some(AcR::Criar);
                        }
                }
                ui.separator();
                if let Some(v) = &e.violacoes {
                    if v.is_empty() {
                        ui.label(RichText::new("Nenhum problema encontrado.").color(SUCCESS));
                    } else {
                        ui.label(RichText::new(format!("{} problema(s):", v.len())).color(DESTRUCTIVE));
                        egui::ScrollArea::vertical().id_salt("viol_scroll").max_height(90.0).show(ui, |ui| {
                            for l in v {
                                ui.label(l);
                            }
                        });
                    }
                }
                if !e.info.is_empty() {
                    ui.label(RichText::new(e.info.clone()).color(if e.info_erro { DESTRUCTIVE } else { ACCENT_DARK }));
                }
            });
        if !aberto {
            return;
        }
        self.aplicar_acao(e, ac);
    }

    fn aplicar_acao(&mut self, mut e: EstRelacoes, ac: Option<AcR>) {
        let actualizar_lista = |e: &mut EstRelacoes, app: &AccessApp| {
            if let Some(db) = app.db.as_ref() {
                if let Ok(l) = db.lista_relacoes() {
                    e.lista = l;
                }
            }
        };
        match ac {
            Some(AcR::Impor(on)) => {
                match self.db.as_ref().map(|db| db.definir_foreign_keys(on)) {
                    Some(Ok(())) => {
                        e.info = if on {
                            "Integridade referencial ligada".into()
                        } else {
                            "Integridade referencial desligada".into()
                        };
                        e.info_erro = false;
                    }
                    Some(Err(err)) => {
                        e.info = err;
                        e.info_erro = true;
                        e.impor = !on;
                    }
                    None => {}
                }
            }
            Some(AcR::Verificar) => {
                match self.db.as_ref().map(|db| db.verificar_relacoes()) {
                    Some(Ok(v)) => e.violacoes = Some(v),
                    Some(Err(err)) => {
                        e.info = err;
                        e.info_erro = true;
                    }
                    None => {}
                }
            }
            Some(AcR::Criar) => {
                let r = self.db.as_ref().map(|db| db.adicionar_relacao(
                    &e.origem_tabela,
                    &e.origem_campo,
                    &e.destino_tabela,
                    &e.destino_campo,
                    &e.on_delete,
                    &e.on_update,
                ));
                match r {
                    Some(Ok(())) => {
                        e.info = format!(
                            "Relação criada: {}.{} → {}.{}",
                            e.origem_tabela, e.origem_campo, e.destino_tabela, e.destino_campo
                        );
                        e.info_erro = false;
                        e.selecionada = None;
                        actualizar_lista(&mut e, self);
                    }
                    Some(Err(err)) => {
                        e.info = err;
                        e.info_erro = true;
                    }
                    None => {}
                }
            }
            Some(AcR::Atualizar) => {
                let Some(i) = e.selecionada else { return { self.relacoes = Some(e); }; };
                let Some(r) = e.lista.get(i).cloned() else { return { self.relacoes = Some(e); }; };
                let resultado = self.db.as_ref().map(|db| db.adicionar_relacao(
                    &r.tabela,
                    primeiro(&r.colunas),
                    &r.ref_tabela,
                    primeiro(&r.ref_colunas),
                    &e.on_delete,
                    &e.on_update,
                ));
                match resultado {
                    Some(Ok(())) => {
                        e.info = "Relação atualizada".into();
                        e.info_erro = false;
                        actualizar_lista(&mut e, self);
                    }
                    Some(Err(err)) => {
                        e.info = err;
                        e.info_erro = true;
                    }
                    None => {}
                }
            }
            Some(AcR::Remover) => {
                let Some(i) = e.selecionada else { return { self.relacoes = Some(e); }; };
                let Some(r) = e.lista.get(i).cloned() else { return { self.relacoes = Some(e); }; };
                let resultado = self
                    .db
                    .as_ref()
                    .map(|db| db.remover_relacao(&r.tabela, primeiro(&r.colunas)));
                match resultado {
                    Some(Ok(())) => {
                        e.info = format!("Relação removida de {}.{}", r.tabela, primeiro(&r.colunas));
                        e.info_erro = false;
                        e.selecionada = None;
                        actualizar_lista(&mut e, self);
                    }
                    Some(Err(err)) => {
                        e.info = err;
                        e.info_erro = true;
                    }
                    None => {}
                }
            }
            None => {}
        }
        self.relacoes = Some(e);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn primeiro_campo_de_uma_chave_composta() {
        assert_eq!(primeiro(" id , nome "), "id");
        assert_eq!(primeiro("codigo"), "codigo");
    }

    #[test]
    fn localiza_campo_ignorando_maiusculas() {
        let caixa = CaixaRel {
            nome: "clientes".into(),
            ret: Rect::ZERO,
            campos: vec![
                CampoRel { nome: "Id".into(), chave: true },
                CampoRel { nome: "nome".into(), chave: false },
            ],
        };
        assert_eq!(indice_campo(&caixa, "ID, nome"), Some(0));
        assert_eq!(indice_campo(&caixa, "nome"), Some(1));
        assert_eq!(indice_campo(&caixa, "morada"), None);
    }

    fn app_rel() -> AccessApp {
        let db = crate::testes_comuns::bd_teste();
        let mut app = crate::testes_comuns::app_teste();
        app.db = Some(db);
        app
    }

    #[test]
    fn fluxo_relacoes_abrir_criar_atualizar_remover() {
        let mut app = app_rel();
        app.abrir_relacoes();
        let e = app.relacoes.as_ref().unwrap();
        assert!(e.caixas.iter().any(|c| c.nome == "encomendas"));
        assert!(e.lista.is_empty());

        // criar por "arrasto" (resolução de lógica)
        let mut est = app.relacoes.take().unwrap();
        let ti_enc = est.caixas.iter().position(|c| c.nome == "encomendas").unwrap();
        let fi_fk = est.caixas[ti_enc].campos.iter().position(|c| c.nome == "pessoa_id").unwrap();
        let ti_pes = est.caixas.iter().position(|c| c.nome == "pessoas").unwrap();
        let fi_pk = est.caixas[ti_pes].campos.iter().position(|c| c.nome == "id").unwrap();
        let pos_destino = rect_campo(&est.caixas[ti_pes], fi_pk).center();
        resolver_arrasto(
            &mut est,
            ArrastarRel { tabela: ti_enc, campo: fi_fk, inicio: Pos2::ZERO, atual: pos_destino },
            Some((ti_pes, fi_pk)),
        );
        assert_eq!(est.origem_tabela, "encomendas");
        assert_eq!(est.origem_campo, "pessoa_id");
        assert_eq!(est.destino_tabela, "pessoas");
        assert_eq!(est.destino_campo, "id");
        assert!(est.criar_aberto);

        app.relacoes = Some(est);
        let mut est = app.relacoes.take().unwrap();
        est.on_delete = "CASCADE".into();
        app.aplicar_acao(est, Some(AcR::Criar));
        let est = app.relacoes.as_ref().unwrap();
        assert!(!est.info_erro, "{}", est.info);
        assert_eq!(est.lista.len(), 1);
        assert_eq!(est.lista[0].ao_apagar, "CASCADE");

        // atualizar
        let mut est = app.relacoes.take().unwrap();
        est.selecionada = Some(0);
        est.on_delete = "RESTRICT".into();
        app.aplicar_acao(est, Some(AcR::Atualizar));
        let est = app.relacoes.as_ref().unwrap();
        assert!(!est.info_erro, "{}", est.info);
        assert_eq!(est.lista[0].ao_apagar, "RESTRICT", "info={}", est.info);

        // remover
        let mut est = app.relacoes.take().unwrap();
        est.selecionada = Some(0);
        app.aplicar_acao(est, Some(AcR::Remover));
        let est = app.relacoes.as_ref().unwrap();
        assert!(!est.info_erro, "{}", est.info);
        assert!(est.lista.is_empty());
    }

    #[test]
    fn fluxo_relacoes_integridade_e_n_para_m() {
        let mut app = app_rel();
        let db = app.db.as_ref().unwrap();
        db.adicionar_relacao("encomendas", "pessoa_id", "pessoas", "id", "NO ACTION", "NO ACTION").unwrap();
        db.adicionar_relacao("pessoas_produtos", "pessoa_id", "pessoas", "id", "NO ACTION", "NO ACTION").unwrap();
        db.adicionar_relacao("pessoas_produtos", "produto_id", "produtos", "id", "NO ACTION", "NO ACTION").unwrap();

        // Verificar integridade OK
        app.abrir_relacoes();
        let est = app.relacoes.take().unwrap();
        app.aplicar_acao(est, Some(AcR::Verificar));
        let est = app.relacoes.as_ref().unwrap();
        assert_eq!(est.violacoes.as_ref().unwrap().len(), 0);

        // rótulo N:M na tabela de junção
        let filho = est.caixas.iter().position(|c| c.nome == "pessoas_produtos").unwrap();
        let ff = est.caixas[filho].campos.iter().position(|c| c.nome == "pessoa_id").unwrap();
        let ri = est.lista.iter().position(|r| r.tabela == "pessoas_produtos" && primeiro(&r.colunas) == "pessoa_id").unwrap();
        let (rotulo, _, _) = tipo_relacao(est, ri, filho, ff);
        assert_eq!(rotulo, "N:M");

        // órfão bloqueado com FK ativa
        let err = match app
            .db
            .as_ref()
            .unwrap()
            .executar("INSERT INTO encomendas (id, pessoa_id, valor) VALUES (99, 999, 1.0)")
        {
            Ok(_) => panic!("esperava erro de chave estrangeira"),
            Err(e) => e,
        };
        let e = err.to_lowercase();
        assert!(e.contains("foreign key") || e.contains("chave") || e.contains("relação"), "err={}", err);

        // relação simples 1:N
        let filho_e = est.caixas.iter().position(|c| c.nome == "encomendas").unwrap();
        let ff_e = est.caixas[filho_e].campos.iter().position(|c| c.nome == "pessoa_id").unwrap();
        let ri_e = est.lista.iter().position(|r| r.tabela == "encomendas").unwrap();
        let (rotulo_e, _, _) = tipo_relacao(est, ri_e, filho_e, ff_e);
        assert_eq!(rotulo_e, "1:N");
    }
}
