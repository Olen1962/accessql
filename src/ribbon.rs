use crate::{db::Op, estado::*, icones::*, tema::*, widgets::*};
use eframe::egui::{self, Align2, FontId, Frame, Margin, Pos2, Sense, Stroke, Ui, Vec2};

impl AccessApp {
    pub(crate) fn qat(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("qat")
            .exact_height(40.0)
            .frame(Frame::none().fill(TITLE_BG))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                ui.painter().text(
                    full.center(),
                    Align2::CENTER_CENTER,
                    if self.db.is_some() {
                        format!("{} : Base de Dados SQLite - AccesSQL", self.db_path)
                    } else {
                        "AccesSQL".to_string()
                    },
                    FontId::proportional(13.5),
                    TEXT,
                );
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                    ui.add_space(10.0);
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    draw_icon(ui.painter(), r, Icon::Logo);
                    ui.add_space(8.0);
                    for (ic, tip) in [
                        (Icon::Undo, "Desfazer (Ctrl+Z)"),
                        (Icon::Redo, "Refazer (Ctrl+Y)"),
                    ] {
                        let r = small_btn(ui, ic, "", false).on_hover_text(tip);
                        if r.clicked() {
                            match ic {
                                Icon::Undo => self.desfazer(),
                                Icon::Redo => self.refazer(),
                                _ => {}
                            }
                        }
                    }
                });
            });
    }

    pub(crate) fn tab_strip(&mut self, ctx: &egui::Context) {
        let is_table = self
            .docs
            .get(self.active)
            .map_or(false, |d| d.kind == ObjKind::Table);
        let is_qbe = self
            .docs
            .get(self.active)
            .map_or(false, |d| d.kind == ObjKind::QueryDesign);
        if self.tab == 4 && !is_table && !is_qbe {
            self.tab = 0;
        }
        egui::TopBottomPanel::top("tabs")
            .exact_height(38.0)
            .frame(Frame::none().fill(TAB_BG).inner_margin(Margin {
                left: 8.0,
                right: 8.0,
                top: 5.0,
                bottom: 5.0,
            }))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                    if ribbon_tab(ui, "Ficheiro", self.backstage, TabStyle::File).clicked() {
                        self.backstage = !self.backstage;
                    }
                    ui.add_space(6.0);
                    let names = [
                        "Base",
                        "Criar",
                        "Dados Externos",
                        "Ferramentas de Bases de Dados",
                        "Folha de Dados",
                    ];
                    for (i, n) in names.iter().enumerate() {
                        if i == 4 && !is_table && !is_qbe {
                            continue;
                        }
                        let sel = !self.backstage && self.tab == i;
                        let r = ribbon_tab(
                            ui,
                            n,
                            sel,
                            if i == 4 {
                                TabStyle::Context
                            } else {
                                TabStyle::Normal
                            },
                        );
                        if sel {
                            self.tab_x = (r.rect.left(), r.rect.right());
                        }
                        if r.clicked() {
                            self.tab = i;
                            self.backstage = false;
                        }
                    }
                });
            });
    }

    pub(crate) fn ribbon(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("ribbon")
            .exact_height(96.0)
            .frame(Frame::none().fill(RIBBON_BG).inner_margin(Margin {
                left: 8.0,
                right: 8.0,
                top: 6.0,
                bottom: 2.0,
            }))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let sr = ctx.screen_rect();
                let st = Stroke::new(1.0_f32, RIBBON_BORDER);
                let y_top = full.top() - 6.0 + 0.5;
                ui.painter().line_segment(
                    [Pos2::new(sr.left(), y_top), Pos2::new(sr.right(), y_top)],
                    st,
                );
                ui.painter().line_segment(
                    [
                        Pos2::new(sr.left(), full.bottom() + 2.0 - 0.5),
                        Pos2::new(sr.right(), full.bottom() + 2.0 - 0.5),
                    ],
                    st,
                );
                // Indicador do separador ativo
                let (a, b) = self.tab_x;
                if b > a {
                    ui.painter().line_segment(
                        [Pos2::new(a + 10.0, y_top + 0.5), Pos2::new(b - 10.0, y_top + 0.5)],
                        Stroke::new(2.0_f32, ACCENT),
                    );
                }
                ui.horizontal_top(|ui| match self.tab {
                    0 => self.ribbon_base(ui),
                    1 => self.ribbon_criar(ui),
                    2 => self.ribbon_externos(ui),
                    3 => self.ribbon_ferramentas(ui),
                    _ => self.ribbon_folha(ui),
                });
            });
    }

    pub(crate) fn ribbon_base(&mut self, ui: &mut Ui) {
        self.grupo_vistas(ui);
        group(ui, "Área de Transferência", |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                if small_btn(ui, Icon::Cut, "Cortar (Ctrl+X)", false).clicked() {
                    self.clip_acao = Some(1);
                }
                if small_btn(ui, Icon::Copy, "Copiar (Ctrl+C)", false).clicked() {
                    self.clip_acao = Some(0);
                }
            });
        });
        group(ui, "Ordenar e Filtrar", |ui| {
            if big_btn(ui, Icon::Filter, "Filtro", false).clicked() {
                let pos = ui
                    .ctx()
                    .pointer_latest_pos()
                    .unwrap_or(Pos2::new(300.0, 200.0));
                self.abrir_menu_coluna(self.sel.1, pos);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                if small_btn(ui, Icon::SortAsc, "Ascendente", false).clicked() {
                    self.ordenar(self.sel.1, true);
                }
                if small_btn(ui, Icon::SortDesc, "Descendente", false).clicked() {
                    self.ordenar(self.sel.1, false);
                }
                if small_btn(ui, Icon::Cross, "Remover Ordenação", false).clicked() {
                    self.limpar_ordem();
                }
            });
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                if small_btn(ui, Icon::Filter, "Seleção", false).clicked() {
                    self.filtrar_selecao(Op::Igual);
                }
                if small_btn(ui, Icon::Cross, "Remover Filtros", false).clicked() {
                    self.remover_todos_filtros();
                }
                if small_btn(ui, Icon::Filter, "Alternar Filtro", false).clicked() {
                    self.alternar_filtro();
                }
            });
        });
        group(ui, "Registos", |ui| {
            if big_btn(ui, Icon::Refresh, "Atualizar\nTudo", false).clicked() {
                self.carregar_doc(self.active);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                if small_btn(ui, Icon::Plus, "Novo", false).clicked() {
                    self.novo_registo();
                }
                if small_btn(ui, Icon::Cross, "Eliminar", false).clicked() {
                    self.pedir_eliminar();
                }
            });
            if big_btn(ui, Icon::Sigma, "Totais", false).clicked() {
                self.totais_aberto = true;
            }
            if big_btn(ui, Icon::Sigma, "Linha de\nTotais", false).clicked() {
                self.alternar_linha_totais();
            }
        });
        group(ui, "Localizar", |ui| {
            if big_btn(ui, Icon::Search, "Localizar", false).clicked() {
                self.focar_busca = true;
            }
            if big_btn(ui, Icon::Replace, "Substituir\n(Ctrl+H)", false).clicked() {
                self.abrir_substituir();
            }
        });
    }

    pub(crate) fn ribbon_criar(&mut self, ui: &mut Ui) {
        group(ui, "Tabelas", |ui| {
            if big_btn(ui, Icon::Design, "Estrutura\nda Tabela", false).clicked() {
                self.nova_tabela_design();
            }
            if big_btn(ui, Icon::Sql, "Tabela\n(SQL)", false).clicked() {
                self.nova_consulta_sql(
                    "CREATE TABLE nova_tabela (\n    id INTEGER PRIMARY KEY,\n    nome TEXT\n);",
                );
            }
        });
        group(ui, "Consultas", |ui| {
            if big_btn(ui, Icon::Sql, "Consulta\nSQL", false).clicked() {
                self.nova_consulta_sql("SELECT * FROM ");
            }
            if big_btn(
                ui,
                Icon::QueryDesign,
                "Estrutura da\nConsulta",
                false,
            )
            .clicked()
            {
                self.abrir_qbe(None);
            }
        });
        group(ui, "Formulários", |ui| {
            if big_btn(ui, Icon::Table, "Formulário", false).clicked() {
                if let Some(doc) = self.docs.get(self.active) {
                    let nome = doc.name.clone();
                    if matches!(doc.kind, ObjKind::Table | ObjKind::Query | ObjKind::Form) {
                        self.abrir_formulario(nome);
                    } else {
                        self.msg = "Abra uma tabela ou consulta para criar um formulário".into();
                    }
                } else {
                    self.msg = "Abra uma tabela ou consulta para criar um formulário".into();
                }
            }
        });
    }

    pub(crate) fn ribbon_externos(&mut self, ui: &mut Ui) {
        group(ui, "Importar", |ui| {
            if big_btn(ui, Icon::Import, "Ficheiro\nCSV", false).clicked() {
                self.pedir_importar_csv();
            }
        });
        group(ui, "Exportar", |ui| {
            if big_btn(ui, Icon::Export, "Ficheiro\nCSV", false).clicked() {
                self.pedir_exportar_csv();
            }
        });
    }

    pub(crate) fn ribbon_ferramentas(&mut self, ui: &mut Ui) {
        group(ui, "Ferramentas", |ui| {
            if big_btn(ui, Icon::Compact, "Compactar e\nReparar", false).clicked() {
                self.compactar_bd();
            }
            if big_btn(ui, Icon::Index, "Índices", false).clicked() {
                self.abrir_indices();
            }
            if big_btn(ui, Icon::Relations, "Relações", false).clicked() {
                self.abrir_relacoes();
            }
        });
    }

    pub(crate) fn ribbon_folha(&mut self, ui: &mut Ui) {
        let is_qbe = self
            .docs
            .get(self.active)
            .map_or(false, |d| d.kind == ObjKind::QueryDesign);
        if is_qbe {
            self.ribbon_qbe(ui);
            return;
        }
        self.grupo_vistas(ui);
        group(ui, "Campos e Colunas", |ui| {
            if big_btn(ui, Icon::Plus, "Novo\nCampo", false).clicked() {
                self.campo_na_estrutura(0);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                if small_btn(ui, Icon::Edit, "Renomear Campo", false).clicked() {
                    self.campo_na_estrutura(1);
                }
                if small_btn(ui, Icon::Cross, "Eliminar Campo", false).clicked() {
                    self.campo_na_estrutura(2);
                }
            });
        });
    }

    pub(crate) fn ribbon_qbe(&mut self, ui: &mut Ui) {
        let (modo_resultado, tipo) = self
            .docs
            .get(self.active)
            .and_then(|d| d.qbe.as_ref())
            .map(|q| (q.modo_resultado, q.query_type))
            .unwrap_or((false, crate::qbe::QueryType::Select));
        group(ui, "Tipo de consulta", |ui| {
            ui.vertical(|ui| {
                let mut t = tipo;
                if ui.selectable_value(&mut t, crate::qbe::QueryType::Select, "Seleção").changed()
                    || ui.selectable_value(&mut t, crate::qbe::QueryType::Update, "Atualização").changed()
                {
                    if let Some(doc) = self.docs.get_mut(self.active) {
                        if let Some(q) = doc.qbe.as_mut() {
                            q.query_type = t;
                            q.alterado = true;
                        }
                    }
                }
            });
        });
        group(ui, "Execução", |ui| {
            if modo_resultado {
                if big_btn(ui, Icon::Design, "Desenho", false).clicked() {
                    if let Some(doc) = self.docs.get_mut(self.active) {
                        if let Some(q) = doc.qbe.as_mut() {
                            q.modo_resultado = false;
                        }
                        doc.data = Default::default();
                        doc.info.clear();
                    }
                }
            } else {
                if big_btn(ui, Icon::Play, "Executar", false).clicked() {
                    self.qbe_executar_pendente = true;
                }
            }
            if big_btn(ui, Icon::Eye, "Pré-visualizar\nSQL", false).clicked() {
                self.qbe_gerar_sql(true);
                if let Some(doc) = self.docs.get_mut(self.active) {
                    if let Some(q) = doc.qbe.as_mut() {
                        q.show_sql_preview = true;
                    }
                }
            }
            if big_btn(ui, Icon::Save, "Guardar\ncomo", false).clicked() {
                self.qbe_guardar_pendente = true;
            }
        });
        group(ui, "Tabelas", |ui| {
            if big_btn(ui, Icon::Plus, "Adicionar\nTabela", false).clicked() {
                self.qbe_add_table_aberto = true;
            }
            if big_btn(ui, Icon::Cross, "Limpar\nTudo", false).clicked() {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    if let Some(q) = doc.qbe.as_mut() {
                        q.tables.clear();
                        q.joins.clear();
                        q.grid.clear();
                        q.sql_error.clear();
                    }
                }
            }
        });
    }
}
