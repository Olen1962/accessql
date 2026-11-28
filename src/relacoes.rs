//! Relações: ver as chaves estrangeiras, ligar ou desligar a integridade referencial
//! e verificar se há registos que referem valores inexistentes.

use crate::{db::Relacao, estado::*};
use eframe::egui::{self, Align2, Color32, RichText, Vec2};

/// Estado da janela «Relações».
#[derive(Default)]
pub(crate) struct EstRelacoes {
    pub(crate) lista: Vec<Relacao>,
    pub(crate) impor: bool,
    pub(crate) violacoes: Option<Vec<String>>,
    pub(crate) info: String,
    pub(crate) info_erro: bool,
    // Criação de relação
    pub(crate) tabelas: Vec<String>,
    pub(crate) origem_tabela: String,
    pub(crate) origem_campo: String,
    pub(crate) destino_tabela: String,
    pub(crate) destino_campo: String,
    pub(crate) on_delete: String,
    pub(crate) on_update: String,
}

enum AcR {
    Impor(bool),
    Verificar,
    Criar,
}

impl AccessApp {
    pub(crate) fn abrir_relacoes(&mut self) {
        let Some(db) = self.db.as_ref() else {
            self.msg = "Abra ou crie uma base de dados primeiro".into();
            return;
        };
        let mut tabelas = db.list_tables().unwrap_or_default();
        tabelas.sort();
        let mut e = EstRelacoes {
            impor: db.foreign_keys_ativas(),
            tabelas,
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
            .default_width(640.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                let antes = e.impor;
                ui.checkbox(&mut e.impor, "Impor a integridade referencial (não deixa eliminar nem criar registos que quebrem uma relação)");
                if e.impor != antes {
                    ac = Some(AcR::Impor(e.impor));
                }
                ui.separator();
                if e.lista.is_empty() {
                    ui.label("Não há relações definidas nesta base de dados.");
                    ui.weak("Crie-as ao desenhar uma tabela (Criar → Estrutura da Tabela) ou ao acrescentar um campo na Vista Estrutura: escolha o campo «Refere a».");
                } else {
                    egui::ScrollArea::both().id_salt("relacoes_scroll").max_height(240.0).show(ui, |ui| {
                        egui::Grid::new("relacoes_grid").striped(true).spacing([16.0, 5.0]).show(ui, |ui| {
                            for h in ["Tabela", "Campo", "Refere a", "Ao eliminar", "Ao atualizar", ""] {
                                ui.label(RichText::new(h).strong());
                            }
                            ui.end_row();
                            let mut a_eliminar: Option<(String, String)> = None;
                            for r in &e.lista {
                                ui.label(&r.tabela);
                                ui.label(&r.colunas);
                                ui.label(format!("{}({})", r.ref_tabela, r.ref_colunas));
                                ui.label(&r.ao_apagar);
                                ui.label(&r.ao_atualizar);
                                if ui.small_button("✕").clicked() {
                                    a_eliminar = Some((r.tabela.clone(), r.colunas.clone()));
                                }
                                ui.end_row();
                            }
                            if let Some((t, c)) = a_eliminar {
                                let r = self.db.as_ref().map(|db| db.remover_relacao(&t, &c.split(',').next().unwrap_or(&c).trim()));
                                match r {
                                    Some(Ok(())) => { e.info = format!("Relação removida de {}.{}", t, c); e.info_erro = false; if let Some(db) = self.db.as_ref() { if let Ok(l) = db.lista_relacoes() { e.lista = l; } } }
                                    Some(Err(err)) => { e.info = err; e.info_erro = true; }
                                    None => {}
                                }
                            }
                        });
                    });
                }
                ui.separator();
                egui::CollapsingHeader::new("Criar relação").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Tabela origem:");
                        egui::ComboBox::from_id_salt("rel_origem_t").selected_text(if e.origem_tabela.is_empty() { "(escolher)" } else { &e.origem_tabela }).show_ui(ui, |ui| {
                            for t in &e.tabelas { if ui.selectable_label(e.origem_tabela == *t, t).clicked() { e.origem_tabela = t.clone(); e.origem_campo.clear(); } }
                        });
                        ui.label("Campo:");
                        // campos da tabela origem
                        let campos_origem: Vec<String> = if !e.origem_tabela.is_empty() {
                            self.db.as_ref().and_then(|db| db.info_tabela(&e.origem_tabela).ok()).map(|(c,_)| c.iter().map(|f| f.nome.clone()).collect()).unwrap_or_default()
                        } else { Vec::new() };
                        egui::ComboBox::from_id_salt("rel_origem_c").selected_text(if e.origem_campo.is_empty() { "(escolher)" } else { &e.origem_campo }).show_ui(ui, |ui| {
                            for c in &campos_origem { if ui.selectable_label(e.origem_campo == *c, c).clicked() { e.origem_campo = c.clone(); } }
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label("Tabela destino:");
                        egui::ComboBox::from_id_salt("rel_destino_t").selected_text(if e.destino_tabela.is_empty() { "(escolher)" } else { &e.destino_tabela }).show_ui(ui, |ui| {
                            for t in &e.tabelas { if ui.selectable_label(e.destino_tabela == *t, t).clicked() { e.destino_tabela = t.clone(); e.destino_campo.clear(); } }
                        });
                        ui.label("Campo:");
                        let campos_destino: Vec<String> = if !e.destino_tabela.is_empty() {
                            self.db.as_ref().and_then(|db| db.info_tabela(&e.destino_tabela).ok()).map(|(c,_)| c.iter().filter(|f| f.pk).map(|f| f.nome.clone()).collect()).unwrap_or_default()
                        } else { Vec::new() };
                        // se não houver PK, mostrar todos
                        let campos_destino = if campos_destino.is_empty() {
                            self.db.as_ref().and_then(|db| db.info_tabela(&e.destino_tabela).ok()).map(|(c,_)| c.iter().map(|f| f.nome.clone()).collect()).unwrap_or_default()
                        } else { campos_destino };
                        egui::ComboBox::from_id_salt("rel_destino_c").selected_text(if e.destino_campo.is_empty() { "(escolher)" } else { &e.destino_campo }).show_ui(ui, |ui| {
                            for c in &campos_destino { if ui.selectable_label(e.destino_campo == *c, c).clicked() { e.destino_campo = c.clone(); } }
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label("Ao eliminar:");
                        egui::ComboBox::from_id_salt("rel_ondelete").selected_text(&e.on_delete).show_ui(ui, |ui| {
                            for v in ["NO ACTION", "CASCADE", "SET NULL", "RESTRICT", "SET DEFAULT"] { ui.selectable_value(&mut e.on_delete, v.to_string(), v); }
                        });
                        ui.label("Ao atualizar:");
                        egui::ComboBox::from_id_salt("rel_onupdate").selected_text(&e.on_update).show_ui(ui, |ui| {
                            for v in ["NO ACTION", "CASCADE", "SET NULL", "RESTRICT", "SET DEFAULT"] { ui.selectable_value(&mut e.on_update, v.to_string(), v); }
                        });
                    });
                    if ui.button("Criar relação").clicked() {
                        ac = Some(AcR::Criar);
                    }
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Verificar integridade").clicked() {
                        ac = Some(AcR::Verificar);
                    }
                    ui.weak("Procura registos que refiram valores que já não existem.");
                });
                if let Some(v) = &e.violacoes {
                    ui.add_space(4.0);
                    if v.is_empty() {
                        ui.label(RichText::new("Nenhum problema encontrado.").color(Color32::from_rgb(0x2B, 0x7A, 0x3D)));
                    } else {
                        ui.label(RichText::new(format!("{} problema(s):", v.len())).color(Color32::from_rgb(0xB0, 0x00, 0x20)));
                        egui::ScrollArea::vertical().id_salt("viol_scroll").max_height(120.0).show(ui, |ui| {
                            for l in v {
                                ui.label(l);
                            }
                        });
                    }
                }
                if !e.info.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(e.info.clone()).color(if e.info_erro {
                        Color32::from_rgb(0xB0, 0x00, 0x20)
                    } else {
                        Color32::from_rgb(0x2B, 0x5A, 0x9E)
                    }));
                }
            });
        if !aberto {
            return;
        }
        match ac {
            Some(AcR::Impor(on)) => {
                let r = self.db.as_ref().map(|db| db.definir_foreign_keys(on));
                match r {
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
                let r = self.db.as_ref().map(|db| db.verificar_relacoes());
                match r {
                    Some(Ok(v)) => e.violacoes = Some(v),
                    Some(Err(err)) => {
                        e.info = err;
                        e.info_erro = true;
                    }
                    None => {}
                }
            }
            Some(AcR::Criar) => {
                let r = self.db.as_ref().map(|db| db.adicionar_relacao(&e.origem_tabela, &e.origem_campo, &e.destino_tabela, &e.destino_campo, &e.on_delete, &e.on_update));
                match r {
                    Some(Ok(())) => {
                        e.info = format!("Relação criada: {}.{} → {}.{}", e.origem_tabela, e.origem_campo, e.destino_tabela, e.destino_campo);
                        e.info_erro = false;
                        // reload list
                        if let Some(db) = self.db.as_ref() { if let Ok(l) = db.lista_relacoes() { e.lista = l; } }
                    }
                    Some(Err(err)) => { e.info = err; e.info_erro = true; }
                    None => {}
                }
            }
            None => {}
        }
        self.relacoes = Some(e);
    }
}
