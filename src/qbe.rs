//! Construtor Visual de Consultas (Query By Example - QBE).
use crate::{
    db::Database,
    estado::{AccessApp, ObjKind},
    tema::*,
};
use eframe::egui::{self, Align2, Color32, FontId, Id, Pos2, Rect, Sense, Stroke, Ui, Vec2};

// ────────────────── MODELO DE DADOS ──────────────────

#[derive(Clone, Debug)]
pub(crate) struct QbeTable {
    pub name: String,
    pub alias: String,
    pub rect: Rect,
    pub fields: Vec<QbeField>,
    #[allow(dead_code)]
    pub expanded: bool,
}
#[derive(Clone, Debug)]
pub(crate) struct QbeField {
    pub name: String,
    pub tipo: String,
    #[allow(dead_code)]
    pub table_alias: String,
    pub grid_row: Option<usize>,
}
#[derive(Clone, Debug, Default)]
pub(crate) struct QbeJoin {
    pub left_table: String,
    pub left_field: String,
    pub right_table: String,
    pub right_field: String,
    pub join_type: JoinType,
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(crate) enum JoinType {
    #[default]
    Inner,
    Left,
    Right,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct GridRow {
    pub field: String,
    pub table: String,
    pub alias: String,
    pub sort: SortOrder,
    pub show: bool,
    pub criteria: String,
    pub or: Vec<String>,
    pub or_text: String,
    pub group_by: GroupBy,
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(crate) enum SortOrder {
    #[default]
    None,
    Asc,
    Desc,
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[allow(dead_code)]
pub(crate) enum GroupBy {
    #[default]
    None,
    GroupBy,
    Sum,
    Avg,
    Min,
    Max,
    Count,
    First,
    Last,
    Where,
}

// Pública para sql_parser.rs
#[derive(Default)]
pub(crate) struct ParsedQbe {
    pub tables: Vec<QbeTable>,
    pub joins: Vec<QbeJoin>,
    pub grid: Vec<GridRow>,
    pub next_alias_id: usize,
}

#[derive(Default, Clone)]
pub(crate) struct QueryDesign {
    pub tables: Vec<QbeTable>,
    pub joins: Vec<QbeJoin>,
    pub grid: Vec<GridRow>,
    pub sql_text: String,
    pub sql_error: String,
    pub drag: Option<DragState>,
    pub next_alias_id: usize,
    pub show_sql_preview: bool,
    pub area_origin: Pos2,
    pub join_props: Option<usize>,
    pub top_height: f32,
    pub modo_resultado: bool,
    pub erro_popup: Option<String>,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub(crate) enum DragState {
    MoveTable(usize, Vec2),
    ConnectField {
        from_table: usize,
        from_field: String,
        start_pos: Pos2,
        current_pos: Pos2,
    },
}
impl DragState {
    #[allow(dead_code)]
    fn as_connect(&self) -> Option<(Pos2, Pos2)> {
        match self {
            DragState::ConnectField {
                start_pos,
                current_pos,
                ..
            } => Some((*start_pos, *current_pos)),
            _ => None,
        }
    }
}

// ────────────────── IMPLEMENTAÇÃO ACCESSAPP ──────────────────

impl AccessApp {
    pub(crate) fn abrir_qbe(&mut self, nome_existente: Option<String>) {
        if self.db.is_none() {
            self.msg = "Abra ou crie uma base de dados primeiro".into();
            return;
        }
        // Reutilizar um separador QBE já aberto para a mesma consulta, em vez de
        // criar sempre um novo (evita duplicados).
        if let Some(ref nome) = nome_existente {
            if let Some(i) = self
                .docs
                .iter()
                .position(|d| d.kind == ObjKind::QueryDesign && d.vista.as_deref() == Some(nome))
            {
                self.active = i;
                return;
            }
        }
        let mut qbe = QueryDesign::default();
        qbe.next_alias_id = 1;
        qbe.top_height = 0.0;
        qbe.modo_resultado = false;
        qbe.erro_popup = None;
        if let Some(ref nome) = nome_existente {
            if let Some(db) = &self.db {
                match db.view_sql(nome) {
                    Ok(sql) => {
                        qbe.sql_text = sql.clone();
                        match crate::sql_parser::parse_sql_to_qbe(&sql, db) {
                            Ok(parsed) => {
                                qbe.tables = parsed.tables;
                                qbe.joins = parsed.joins;
                                qbe.grid = parsed.grid;
                                qbe.next_alias_id = parsed.next_alias_id;
                                for r in &mut qbe.grid { if r.or_text.is_empty() && !r.or.is_empty() { r.or_text = r.or.join("; "); } }
                                if qbe.tables.is_empty() {
                                    qbe.sql_error = "A consulta não contém tabelas reconhecíveis.".into();
                                }
                            }
                            Err(e) => {
                                qbe.sql_error = e;
                            }
                        }
                    }
                    Err(e) => {
                        qbe.sql_error = format!("Não foi possível ler a consulta «{}»: {}", nome, e);
                    }
                }
            }
        } else {
            qbe.sql_error = "Adicione tabelas com o botão «Adicionar Tabela» ou menu de contexto no painel superior.".into();
        }
        self.n_consulta += 1;
        let nome = format!("Consulta{}", self.n_consulta);
        let era_nova = nome_existente.is_none();
        self.novo_doc_qbe(qbe, nome, nome_existente);
        if era_nova {
            self.qbe_add_table_aberto = true;
        }
    }

    pub(crate) fn qbe_gerar_sql(&mut self, apenas_preview: bool) {
        let idx = self.active;
        // sincronizar or_text -> or
        if let Some(doc) = self.docs.get_mut(idx) {
            if let Some(qbe) = doc.qbe.as_mut() {
                for row in &mut qbe.grid {
                    if !row.or_text.trim().is_empty() {
                        row.or = row.or_text.split(';').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
                    } else {
                        row.or.clear();
                    }
                }
            }
        }
        self.msg = format!("active={} docs={} {}", idx, self.docs.len(), self.docs.get(idx).map(|d| d.qbe.is_some()).unwrap_or(false));
        let sql_res = match self.docs.get(idx).and_then(|d| d.qbe.as_ref()) {
            Some(qbe) => build_sql_from_qbe(qbe),
            None => { return; }
        };
        match sql_res {
            Ok(sql) => {
                if let Some(doc) = self.docs.get_mut(idx) {
                    if let Some(qbe) = doc.qbe.as_mut() {
                        qbe.sql_text = sql.clone();
                        qbe.sql_error = String::new();
                    }
                    doc.sql = sql.clone();
                }
                if !apenas_preview {
                    let kind_antigo = {
                        let doc = &mut self.docs[idx];
                        let k = doc.kind;
                        doc.kind = ObjKind::Sql;
                        k
                    };
                    self.executar_sql();
                    self.docs[idx].kind = kind_antigo;
                    let nrows = self.docs.get(idx).map(|d| d.data.rows.len()).unwrap_or(0);
                    self.msg = format!("Executado: {} linhas", nrows);
                    if let Some(doc) = self.docs.get_mut(idx) {
                        if let Some(q) = doc.qbe.as_mut() { q.modo_resultado = true; }
                    }
                } else {
                    self.msg = format!("SQL: {}", sql);
                }
            }
            Err(e) => {
                if let Some(doc) = self.docs.get_mut(idx) {
                    if let Some(qbe) = doc.qbe.as_mut() {
                        qbe.sql_error = e.clone();
                    }
                }
                let trad = if e.contains("no such column") { e.replace("no such column", "coluna inexistente") } else { e };
                self.msg = format!("Erro: {}", trad);
                if let Some(doc) = self.docs.get_mut(idx) {
                    if let Some(q) = doc.qbe.as_mut() { q.erro_popup = Some(trad.clone()); }
                }
            }
        }
    }

    pub(crate) fn qbe_guardar_como_view(&mut self) {
        self.qbe_gerar_sql(true);
        self.msg = format!("active={} docs={} qbe={}", self.active, self.docs.len(), self.docs.get(self.active).map(|d| d.qbe.is_some()).unwrap_or(false));
        let Some(doc) = self.docs.get(self.active) else { return; };
        let Some(qbe) = &doc.qbe else { return; };
        if qbe.sql_text.is_empty() || !qbe.sql_error.is_empty() { self.msg = format!("SQL vazio ou erro: {}", qbe.sql_error); return; }
        let sql = qbe.sql_text.clone();
        let vista = doc.vista.clone();
        let nome = vista.clone().unwrap_or_else(|| doc.name.clone());
        if let Some(d) = self.docs.get_mut(self.active) { d.sql = sql; }
        // Se já existe uma vista associada, grava diretamente (substitui) em vez
        // de pedir um nome novo e falhar com «objeto existente».
        if vista.is_some() {
            if self.gravar_vista(&nome, true) {
                self.msg = format!("Consulta «{}» atualizada", nome);
            }
            return;
        }
        self.pedir_nome = Some(nome);
        self.msg = format!("pedir_nome={:?}", self.pedir_nome);
    }

    pub(crate) fn qbe_dialogo_adicionar_tabela_inline(&mut self, ctx: &egui::Context) {
        let todos = {
            let Some(db) = self.db.as_ref() else {
                self.qbe_add_table_aberto = false;
                return;
            };
            let mut t = db.list_tables().unwrap_or_default();
            t.append(&mut db.list_views().unwrap_or_default());
            t.sort();
            t
        };
        let mut aberto = self.qbe_add_table_aberto;
        let mut escolhida: Option<String> = None;
        egui::Window::new("Adicionar Tabela")
            .open(&mut aberto)
            .collapsible(false)
            .resizable(true)
            .movable(true)
            .default_width(300.0)
            .show(ctx, |ui| {
                ui.label("Faça duplo clique para adicionar:");
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for t in &todos {
                            if ui.selectable_label(false, t).double_clicked() {
                                escolhida = Some(t.clone());
                            }
                        }
                    });
            });
        self.qbe_add_table_aberto = aberto;
        if let Some(nome) = escolhida {
            if let Some(db) = self.db.as_ref() {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    if let Some(qbe) = doc.qbe.as_mut() {
                        AccessApp::qbe_adicionar_tabela(qbe, db, &nome);
                    }
                }
            }
        }
    }

    pub(crate) fn qbe_dialogo_join_props(&mut self, ctx: &egui::Context) {
        let Some(ji) = self.docs.get(self.active).and_then(|d| d.qbe.as_ref()).and_then(|q| q.join_props) else { return; };
        let mut aberto = true;
        let mut fechar = false;
        let mut novo_tipo: Option<JoinType> = None;
        egui::Window::new("Propriedades do Join")
            .open(&mut aberto)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                if let Some(qbe) = self.docs.get(self.active).and_then(|d| d.qbe.as_ref()) {
                    if let Some(j) = qbe.joins.get(ji) {
                        ui.label(format!("{} . {}  →  {} . {}", j.left_table, j.left_field, j.right_table, j.right_field));
                        ui.separator();
                        ui.label("Tipo de join:");
                        let mut tipo = j.join_type;
                        ui.radio_value(&mut tipo, JoinType::Inner, "Interior (apenas registos com correspondência)");
                        ui.radio_value(&mut tipo, JoinType::Left, "Esquerda (todos os registos da tabela esquerda)");
                        ui.radio_value(&mut tipo, JoinType::Right, "Direita (todos os registos da tabela direita)");
                        if tipo != j.join_type { novo_tipo = Some(tipo); }
                    }
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() { fechar = true; }
                    if ui.button("Cancelar").clicked() { fechar = true; }
                });
            });
        if let Some(t) = novo_tipo {
            if let Some(doc) = self.docs.get_mut(self.active) {
                if let Some(qbe) = doc.qbe.as_mut() {
                    if let Some(j) = qbe.joins.get_mut(ji) { j.join_type = t; }
                }
            }
        }
        if fechar || !aberto {
            if let Some(doc) = self.docs.get_mut(self.active) {
                if let Some(qbe) = doc.qbe.as_mut() { qbe.join_props = None; }
            }
        }
    }

    fn qbe_adicionar_tabela(qbe: &mut QueryDesign, db: &Database, table_name: &str) {
        if let Ok((campos, _)) = db.info_tabela(table_name) {
            let alias = format!("t{}", qbe.next_alias_id);
            qbe.next_alias_id += 1;
            let fields: Vec<QbeField> = campos
                .into_iter()
                .map(|c| QbeField {
                    name: c.nome,
                    tipo: c.tipo,
                    table_alias: alias.clone(),
                    grid_row: None,
                })
                .collect();
            let col = qbe.tables.len() % 7;
            let row = qbe.tables.len() / 7;
            let x = qbe.area_origin.x + 20.0 + col as f32 * 230.0;
            let y = qbe.area_origin.y + 20.0 + row as f32 * 260.0;
            let h = 40.0 + fields.len() as f32 * 22.0;
            let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(200.0, h));
            let new_alias = alias.clone();
            qbe.tables.push(QbeTable {
                name: table_name.to_string(),
                alias: new_alias.clone(),
                rect,
                fields,
                expanded: true,
            });
            // Auto-criar joins com base nas relações (foreign keys) existentes
            if let Ok(rels) = db.lista_relacoes() {
                let aliases_existentes: Vec<(String, String)> = qbe.tables.iter().map(|t| (t.name.clone(), t.alias.clone())).collect();
                for r in rels {
                    // relação entre a nova tabela e uma já presente
                    let (_t1, a1, _t2, a2, campo_origem, campo_destino) = if r.tabela.eq_ignore_ascii_case(table_name) {
                        // nova é origem
                        let Some((_, a_dest)) = aliases_existentes.iter().find(|(n, _)| n.eq_ignore_ascii_case(&r.ref_tabela)) else { continue; };
                        (table_name.to_string(), new_alias.clone(), r.ref_tabela.clone(), a_dest.clone(), r.colunas.split(',').next().unwrap_or("").trim().to_string(), r.ref_colunas.split(',').next().unwrap_or("").trim().to_string())
                    } else if r.ref_tabela.eq_ignore_ascii_case(table_name) {
                        // nova é destino
                        let Some((_, a_orig)) = aliases_existentes.iter().find(|(n, _)| n.eq_ignore_ascii_case(&r.tabela)) else { continue; };
                        (r.tabela.clone(), a_orig.clone(), table_name.to_string(), new_alias.clone(), r.colunas.split(',').next().unwrap_or("").trim().to_string(), r.ref_colunas.split(',').next().unwrap_or("").trim().to_string())
                    } else {
                        continue;
                    };
                    // evitar duplicados
                    let ja_existe = qbe.joins.iter().any(|j| {
                        (j.left_table == a1 && j.right_table == a2 && j.left_field == campo_origem && j.right_field == campo_destino)
                        || (j.left_table == a2 && j.right_table == a1 && j.left_field == campo_destino && j.right_field == campo_origem)
                    });
                    if ja_existe { continue; }
                    if !campo_origem.is_empty() && !campo_destino.is_empty() {
                        qbe.joins.push(QbeJoin {
                            left_table: a1,
                            left_field: campo_origem,
                            right_table: a2,
                            right_field: campo_destino,
                            join_type: JoinType::Inner,
                        });
                    }
                }
            }
        }
    }

    fn qbe_adicionar_campo_na_grelha(
        &mut self,
        qbe: &mut QueryDesign,
        table_idx: usize,
        field_name: &str,
        table_alias: &str,
    ) {
        let row_idx = qbe.grid.len();
        qbe.grid.push(GridRow {
            field: field_name.to_string(),
            table: table_alias.to_string(),
            alias: String::new(),
            sort: SortOrder::None,
            show: true,
            criteria: String::new(),
            or: Vec::new(),
            or_text: String::new(),
            group_by: GroupBy::None,
        });
        if let Some(t) = qbe.tables.get_mut(table_idx) {
            if let Some(f) = t.fields.iter_mut().find(|f| f.name == field_name) {
                f.grid_row = Some(row_idx);
            }
        }
    }

    fn qbe_sync_grid_row(qbe: &mut QueryDesign, grid_idx: usize, field_full: &str) {
        for t in &mut qbe.tables {
            for f in &mut t.fields {
                if f.grid_row == Some(grid_idx) {
                    f.grid_row = None;
                }
            }
        }
        if let Some((t_alias, f_name)) = field_full.split_once('.') {
            if let Some(t) = qbe.tables.iter_mut().find(|t| t.alias == t_alias) {
                if let Some(f) = t.fields.iter_mut().find(|f| f.name == f_name) {
                    f.grid_row = Some(grid_idx);
                }
            }
        }
    }

    pub(crate) fn qbe_view(&mut self, ui: &mut Ui, qbe: &mut QueryDesign) {
        ui.horizontal(|ui| {
            if qbe.modo_resultado {
                if ui
                    .add(egui::Button::new("✏ Desenho").min_size(Vec2::new(90.0, 24.0)))
                    .clicked()
                {
                    // voltar ao design: limpar resultados
                    qbe.modo_resultado = false;
                    if let Some(doc) = self.docs.get_mut(self.active) {
                        doc.data = Default::default();
                        doc.info.clear();
                    }
                }
            } else {
                if ui
                    .add(egui::Button::new("▶ Executar").min_size(Vec2::new(90.0, 24.0)))
                    .clicked()
                {
                    self.qbe_executar_pendente = true;
                }
            }
            if ui
                .add(egui::Button::new("👁 Pré-visualizar SQL").min_size(Vec2::new(130.0, 24.0)))
                .clicked()
            {
                self.qbe_gerar_sql(true);
                qbe.show_sql_preview = true;
            }
            if ui
                .add(egui::Button::new("💾 Guardar como").min_size(Vec2::new(120.0, 24.0)))
                .clicked()
            {
                self.qbe_guardar_pendente = true;
            }
            ui.separator();
            if ui
                .add(egui::Button::new("➕ Adicionar Tabela").min_size(Vec2::new(130.0, 24.0)))
                .clicked()
            {
                self.qbe_add_table_aberto = true;
            }
            if ui
                .add(egui::Button::new("❌ Limpar Tudo").min_size(Vec2::new(100.0, 24.0)))
                .clicked()
            {
                qbe.tables.clear();
                qbe.joins.clear();
                qbe.grid.clear();
                qbe.sql_error.clear();
            }
        });

        if qbe.show_sql_preview && !qbe.sql_text.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(100.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut qbe.sql_text)
                            .font(egui::FontId::monospace(12.0))
                            .desired_width(f32::INFINITY)
                            .interactive(false),
                    );
                });
            ui.separator();
        }
        if !qbe.sql_error.is_empty() {
            ui.colored_label(Color32::from_rgb(0xB0, 0, 0x20), &qbe.sql_error);
            ui.separator();
        }
        let info = self.docs.get(self.active).map(|d| (d.info.clone(), d.info_erro)).unwrap_or_default();
        if !info.0.is_empty() {
            ui.horizontal_wrapped(|ui| { ui.label(egui::RichText::new(&info.0).color(if info.1 { Color32::from_rgb(0xB0,0,0x20) } else { Color32::from_rgb(0x2B,0x5A,0x9E) })); });
            ui.separator();
        }

        let available = ui.available_rect_before_wrap();
        qbe.area_origin = available.min;
        if qbe.top_height <= 0.0 { qbe.top_height = available.height() * 0.5; }
        // Posicionar tabelas que ainda não têm posição (ex.: carregadas do parser).
        let mut repositioned = false;
        for i in 0..qbe.tables.len() {
            if qbe.tables[i].rect.width() == 0.0 && qbe.tables[i].rect.height() == 0.0 {
                let col = i % 7;
                let row = i / 7;
                let x = qbe.area_origin.x + 20.0 + col as f32 * 230.0;
                let y = qbe.area_origin.y + 20.0 + row as f32 * 260.0;
                let h = 40.0 + qbe.tables[i].fields.len() as f32 * 22.0;
                qbe.tables[i].rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(200.0, h));
                repositioned = true;
            }
        }
        // Ajustar a altura do painel de tabelas para caber as tabelas carregadas.
        if repositioned {
            let max_bottom = qbe
                .tables
                .iter()
                .map(|t| t.rect.max.y - qbe.area_origin.y)
                .fold(0.0f32, f32::max);
            if max_bottom > 0.0 {
                qbe.top_height = (max_bottom + 30.0).max(120.0);
            }
        }
        // Altura da área de tabelas (ajustável pelo splitter)
        let mut top_height = qbe.top_height.clamp(120.0, (available.height() - 100.0).max(120.0));
        let table_rect = Rect::from_min_size(available.min, Vec2::new(available.width(), top_height));
        let (_tr, _) = ui.allocate_exact_size(Vec2::new(available.width(), top_height), Sense::hover());
        let painter = ui.painter().clone();
        painter.rect_filled(table_rect, 0.0, Color32::from_rgb(0xF8, 0xF8, 0xF8));
        painter.rect_stroke(table_rect, 0.0, Stroke::new(1.0_f32, GRID));

        // Joins
        for ji in 0..qbe.joins.len() {
            let join = &qbe.joins[ji];
            if let (Some(left_t), Some(right_t)) = (
                qbe.tables.iter().find(|t| t.alias == join.left_table),
                qbe.tables.iter().find(|t| t.alias == join.right_table),
            ) {
                let p1 = Pos2::new(left_t.rect.right(), left_t.rect.center().y);
                let p2 = Pos2::new(right_t.rect.left(), right_t.rect.center().y);
                let color = match join.join_type { JoinType::Inner => C_BLUE, JoinType::Left => C_ORANGE, JoinType::Right => C_GREEN };
                painter.line_segment([p1, p2], Stroke::new(2.0_f32, color));
                let mid = (p1 + p2.to_vec2()) * 0.5f32;
                let dir = (p2 - p1).normalized();
                let perp = Vec2::new(-dir.y, dir.x) * 5.0;
                painter.add(eframe::egui::Shape::convex_polygon(vec![mid + dir * 10.0, mid - dir * 5.0 + perp, mid - dir * 5.0 - perp], color, Stroke::NONE));
                painter.text(mid, Align2::CENTER_CENTER, match join.join_type { JoinType::Inner => "I", JoinType::Left => "L", JoinType::Right => "R" }, FontId::proportional(9.0), Color32::WHITE);
                let hit = Rect::from_center_size(mid, Vec2::new(28.0, 28.0));
                let resp = ui.interact(hit, Id::new(("qbe_join", ji)), Sense::click());
                if resp.double_clicked() { qbe.join_props = Some(ji); }
                if resp.clicked() {
                    let j = &mut qbe.joins[ji];
                    j.join_type = match j.join_type { JoinType::Inner => JoinType::Left, JoinType::Left => JoinType::Right, JoinType::Right => JoinType::Inner };
                }
            }
        }

        // Tabelas
        let mut table_to_remove: Option<usize> = None;
        for ti in 0..qbe.tables.len() {
            let rect = qbe.tables[ti].rect;
            let header = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, rect.min.y + 24.0));
            let body_resp = ui.interact(rect, Id::new(("qbe_table_body", ti)), Sense::click_and_drag());
            if body_resp.dragged() {
                let nr = rect.translate(body_resp.drag_delta());
                let dy = if nr.min.y < table_rect.min.y { table_rect.min.y - nr.min.y } else { 0.0f32 };
                qbe.tables[ti].rect = nr.translate(Vec2::new(0.0f32, dy));
            }
            let resp = ui.interact(header, Id::new(("qbe_table", ti)), Sense::click_and_drag());
            if resp.dragged() {
                let nr = rect.translate(resp.drag_delta());
                let dy = if nr.min.y < table_rect.min.y { table_rect.min.y - nr.min.y } else { 0.0f32 };
                qbe.tables[ti].rect = nr.translate(Vec2::new(0.0f32, dy));
            }
            painter.rect_filled(header, 0.0, RIBBON_BG);
            painter.text(Pos2::new(header.min.x + 8.0, header.center().y), Align2::LEFT_CENTER, "⠿", FontId::proportional(12.0), TEXT);
            painter.text(header.center(), Align2::CENTER_CENTER, qbe.tables[ti].name.clone(), FontId::proportional(12.0), TEXT);
            let close_r = Rect::from_min_size(Pos2::new(rect.max.x - 20.0, rect.min.y + 2.0), Vec2::splat(18.0));
            if ui.put(close_r, egui::Button::new("✕")).clicked() { table_to_remove = Some(ti); }
            let alias = qbe.tables[ti].alias.clone();
            let mut y = header.max.y + 4.0;
            for fi in 0..qbe.tables[ti].fields.len() {
                let field_name = qbe.tables[ti].fields[fi].name.clone();
                let field_tipo = qbe.tables[ti].fields[fi].tipo.clone();
                let in_grid = qbe.tables[ti].fields[fi].grid_row.is_some();
                let field_rect = Rect::from_min_size(Pos2::new(rect.min.x + 4.0, y), Vec2::new(rect.width() - 8.0, 20.0));
                let bg = if in_grid { Color32::from_rgb(0xCF,0xE0,0xF7) } else { Color32::TRANSPARENT };
                painter.rect_filled(field_rect, 0.0, bg);
                let pk = field_name.eq_ignore_ascii_case("id") || field_name.to_lowercase().ends_with("_id");
                if pk { painter.text(Pos2::new(field_rect.min.x + 4.0, field_rect.center().y), Align2::LEFT_CENTER, "🔑", FontId::proportional(10.0), C_RED); }
                let txt = format!("{} ({})", field_name, field_tipo);
                painter.text(Pos2::new(field_rect.min.x + (if pk {20.0} else {4.0}), field_rect.center().y), Align2::LEFT_CENTER, txt, FontId::proportional(11.0), TEXT);
                let field_resp = ui.interact(field_rect, Id::new(("qbe_field", ti, &field_name)), Sense::click_and_drag());
                if field_resp.double_clicked() { self.qbe_adicionar_campo_na_grelha(qbe, ti, &field_name, &alias); }
                if field_resp.drag_started() { qbe.drag = Some(DragState::ConnectField { from_table: ti, from_field: field_name.clone(), start_pos: field_resp.interact_pointer_pos().unwrap_or(field_rect.center()), current_pos: field_resp.interact_pointer_pos().unwrap_or(field_rect.center()) }); }
                if field_resp.dragged() { if let Some(DragState::ConnectField { current_pos, .. }) = &mut qbe.drag { *current_pos = field_resp.interact_pointer_pos().unwrap_or(*current_pos); } }
                if field_resp.drag_stopped() {
                    if let Some(DragState::ConnectField { from_table, from_field, current_pos, .. }) = qbe.drag.take() {
                        let from_alias = qbe.tables[from_table].alias.clone();
                        for ti2 in 0..qbe.tables.len() {
                            if ti2 == from_table { continue; }
                            let t2_alias = qbe.tables[ti2].alias.clone();
                            let t2_rect = qbe.tables[ti2].rect;
                            for fi2 in 0..qbe.tables[ti2].fields.len() {
                                let f2_name = qbe.tables[ti2].fields[fi2].name.clone();
                                let f2_rect = Rect::from_min_size(Pos2::new(t2_rect.min.x + 4.0, t2_rect.min.y + 28.0 + fi2 as f32 * 22.0), Vec2::new(t2_rect.width() - 8.0, 20.0));
                                if f2_rect.contains(current_pos) {
                                    qbe.joins.push(QbeJoin { left_table: from_alias.clone(), left_field: from_field.clone(), right_table: t2_alias.clone(), right_field: f2_name.clone(), join_type: JoinType::Inner });
                                    break;
                                }
                            }
                        }
                    }
                }
                y += 22.0;
            }
        }
        if let Some(i) = table_to_remove {
            let alias = qbe.tables[i].alias.clone();
            qbe.tables.remove(i);
            qbe.joins.retain(|j| j.left_table != alias && j.right_table != alias);
            qbe.grid.retain(|r| r.table != alias);
        }
        if let Some(DragState::ConnectField { start_pos, current_pos, .. }) = &qbe.drag {
            painter.line_segment([*start_pos, *current_pos], Stroke::new(2.0_f32, C_GREEN));
        }

        // Splitter (linha divisória arrastável)
        let splitter_rect = Rect::from_min_size(Pos2::new(available.min.x, available.min.y + top_height), Vec2::new(available.width(), 6.0));
        let splitter_resp = ui.interact(splitter_rect, Id::new("qbe_splitter"), Sense::drag());
        if splitter_resp.dragged() {
            qbe.top_height = (qbe.top_height + splitter_resp.drag_delta().y).clamp(120.0, (available.height() - 100.0).max(120.0));
            top_height = qbe.top_height;
        }
        painter.rect_filled(splitter_rect, 0.0, Color32::from_rgb(0xD0,0xD0,0xD0));
        painter.text(splitter_rect.center(), Align2::CENTER_CENTER, "⋮⋮⋮", FontId::proportional(10.0), TEXT);
        ui.output_mut(|o| { if splitter_resp.hovered() || splitter_resp.dragged() { o.cursor_icon = egui::CursorIcon::ResizeVertical; } });
        // Grelha de campos no espaço restante (painel inferior)
        let grid_rect = Rect::from_min_size(Pos2::new(available.min.x, available.min.y + top_height + 6.0), Vec2::new(available.width(), (available.height() - top_height - 10.0).max(100.0)));
        let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(grid_rect).layout(egui::Layout::top_down(egui::Align::LEFT)));
        child_ui.label(egui::RichText::new("Campos da consulta:").strong().size(15.0));
        egui::ScrollArea::both().auto_shrink([false, false]).show(&mut child_ui, |ui| {
            let field_options: Vec<String> = qbe.tables.iter().flat_map(|t| t.fields.iter().map(|f| format!("{}.{}", t.alias, f.name))).collect();
            egui::Grid::new("qbe_grid")
                .striped(true)
                .spacing([6.0, 4.0])
                .show(ui, |ui| {
                    ui.label("");
                    for ri in 0..qbe.grid.len() {
                        let nome_campo = if qbe.grid[ri].field.is_empty() { format!("Campo {}", ri + 1) } else { qbe.grid[ri].field.clone() };
                        ui.label(egui::RichText::new(nome_campo).strong().size(14.0));
                    }
                    ui.end_row();
                    ui.label(egui::RichText::new("Campo").strong().size(14.0));
                    for ri in 0..qbe.grid.len() {
                        egui::ComboBox::from_id_salt(("qbe_field_sel", ri))
                            .selected_text(if qbe.grid[ri].field.contains('.') { qbe.grid[ri].field.clone() } else { format!("{}.{}", qbe.grid[ri].table, qbe.grid[ri].field) })
                            .show_ui(ui, |ui| {
                                for opt in &field_options {
                                    if ui.selectable_label(qbe.grid[ri].field == opt.split('.').nth(1).unwrap_or(""), opt).clicked() {
                                        if let Some((t, f)) = opt.split_once('.') { qbe.grid[ri].table = t.to_string(); qbe.grid[ri].field = f.to_string(); Self::qbe_sync_grid_row(qbe, ri, opt); }
                                    }
                                }
                            });
                    }
                    ui.end_row();
                    ui.label(egui::RichText::new("Tabela").strong().size(14.0));
                    for ri in 0..qbe.grid.len() { ui.label(&qbe.grid[ri].table); }
                    ui.end_row();
                    ui.label(egui::RichText::new("Alias").strong().size(14.0));
                    for ri in 0..qbe.grid.len() { ui.add(egui::TextEdit::singleline(&mut qbe.grid[ri].alias).desired_width(100.0)); }
                    ui.end_row();
                    ui.label(egui::RichText::new("Ordenar").strong().size(14.0));
                    for ri in 0..qbe.grid.len() {
                        egui::ComboBox::from_id_salt(("qbe_sort", ri))
                            .selected_text(match qbe.grid[ri].sort { SortOrder::Asc => "Asc", SortOrder::Desc => "Desc", _ => "-" })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut qbe.grid[ri].sort, SortOrder::None, "-");
                                ui.selectable_value(&mut qbe.grid[ri].sort, SortOrder::Asc, "Asc");
                                ui.selectable_value(&mut qbe.grid[ri].sort, SortOrder::Desc, "Desc");
                            });
                    }
                    ui.end_row();
                    ui.label(egui::RichText::new("Mostrar").strong().size(14.0));
                    for ri in 0..qbe.grid.len() { ui.checkbox(&mut qbe.grid[ri].show, ""); }
                    ui.end_row();
                    ui.label(egui::RichText::new("Agrupar").strong().size(14.0));
                    for ri in 0..qbe.grid.len() {
                        egui::ComboBox::from_id_salt(("qbe_group", ri))
                            .selected_text(match qbe.grid[ri].group_by { GroupBy::GroupBy => "Agrupar", GroupBy::Sum => "Soma", GroupBy::Avg => "Média", GroupBy::Min => "Mín", GroupBy::Max => "Máx", GroupBy::Count => "Contar", GroupBy::First => "Primeiro", GroupBy::Last => "Último", GroupBy::Where => "Onde", _ => "-" })
                            .show_ui(ui, |ui| {
                                for (v, l) in [(GroupBy::GroupBy, "Agrupar"), (GroupBy::Sum, "Soma"), (GroupBy::Avg, "Média"), (GroupBy::Min, "Mín"), (GroupBy::Max, "Máx"), (GroupBy::Count, "Contar"), (GroupBy::Where, "Onde")] { ui.selectable_value(&mut qbe.grid[ri].group_by, v, l); }
                                ui.selectable_value(&mut qbe.grid[ri].group_by, GroupBy::None, "-");
                            });
                    }
                    ui.end_row();
                    ui.label(egui::RichText::new("Critério").strong().size(14.0));
                    for ri in 0..qbe.grid.len() {
                        ui.add(egui::TextEdit::singleline(&mut qbe.grid[ri].criteria).desired_width(120.0)).on_hover_text("Ex: >10, \"Lisboa\", Between 1 And 10, Is Null, Like \"A%\"");
                    }
                    ui.end_row();
                    ui.label(egui::RichText::new("Ou...").strong().size(14.0));
                    for ri in 0..qbe.grid.len() {
                        ui.add(egui::TextEdit::singleline(&mut qbe.grid[ri].or_text).desired_width(120.0)).on_hover_text("Critérios alternativos separados por ;");
                    }
                    ui.end_row();
                    ui.label("");
                    let mut to_remove: Option<usize> = None;
                    for ri in 0..qbe.grid.len() {
                        if ui.small_button("✕").clicked() { to_remove = Some(ri); }
                    }
                    ui.end_row();
                    if let Some(i) = to_remove { qbe.grid.remove(i); }
                });
        });
        // Resultados da última execução
        let tem_dados = self.docs.get(self.active).map_or(false, |d| !d.data.cols.is_empty());
        if tem_dados {
            ui.add_space(12.0);
            ui.separator();
            ui.label(egui::RichText::new("Resultados:").strong().size(13.0));
            self.datasheet(ui, "", self.active);
        }
    }
}

// ────────────────── GERAÇÃO DE SQL ──────────────────

#[cfg(test)]
mod build_sql_tests {
    use super::*;
    #[test]
    fn cross_join_for_unjoined() {
        let mut qbe = QueryDesign::default();
        qbe.next_alias_id = 1;
        // two tables, no join
        let fields = vec![QbeField { name: "Nome".into(), tipo: "TEXT".into(), table_alias: "t1".into(), grid_row: None }];
        qbe.tables.push(QbeTable { name: "Clientes".into(), alias: "t1".into(), rect: Rect::from_min_size(Pos2::ZERO, Vec2::ZERO), fields: fields.clone(), expanded: true });
        let fields2 = vec![QbeField { name: "Nome".into(), tipo: "TEXT".into(), table_alias: "t2".into(), grid_row: None }];
        qbe.tables.push(QbeTable { name: "Clientes".into(), alias: "t2".into(), rect: Rect::from_min_size(Pos2::ZERO, Vec2::ZERO), fields: fields2, expanded: true });
        qbe.grid.push(GridRow { field: "Nome".into(), table: "t1".into(), alias: String::new(), sort: SortOrder::None, show: true, criteria: String::new(), or: vec![], or_text: String::new(), group_by: GroupBy::None });
        qbe.grid.push(GridRow { field: "Nome".into(), table: "t2".into(), alias: String::new(), sort: SortOrder::None, show: true, criteria: String::new(), or: vec![], or_text: String::new(), group_by: GroupBy::None });
        let sql = build_sql_from_qbe(&qbe).unwrap();
        assert!(sql.contains("CROSS JOIN"), "sql: {}", sql);
        println!("SQL: {}", sql);
    }
}

fn build_sql_from_qbe(qbe: &QueryDesign) -> Result<String, String> {
    if qbe.tables.is_empty() {
        return Err("Nenhuma tabela adicionada".into());
    }
    if qbe.grid.iter().filter(|r| r.show).count() == 0 {
        return Err("Nenhum campo marcado «Mostrar»".into());
    }
    let mut select = Vec::new();
    let mut from_table = None;
    let mut joins_sql = Vec::new();
    let mut where_clauses = Vec::new();
    let mut group_by_fields = Vec::new();
    let mut order_by_fields = Vec::new();
    let mut has_aggregate = false;
    for row in &qbe.grid {
        if !row.show {
            continue;
        }
        let field_ref = if row.table.is_empty() {
            row.field.clone()
        } else {
            format!("\"{}\".\"{}\"", row.table, row.field)
        };
        let expr = match row.group_by {
            GroupBy::None => field_ref,
            GroupBy::Sum => {
                has_aggregate = true;
                format!("SUM({})", field_ref)
            }
            GroupBy::Avg => {
                has_aggregate = true;
                format!("AVG({})", field_ref)
            }
            GroupBy::Min => {
                has_aggregate = true;
                format!("MIN({})", field_ref)
            }
            GroupBy::Max => {
                has_aggregate = true;
                format!("MAX({})", field_ref)
            }
            GroupBy::Count => {
                has_aggregate = true;
                format!("COUNT({})", field_ref)
            }
            GroupBy::First => {
                has_aggregate = true;
                format!("MIN({})", field_ref)
            }
            GroupBy::Last => {
                has_aggregate = true;
                format!("MAX({})", field_ref)
            }
            GroupBy::GroupBy => {
                group_by_fields.push(field_ref.clone());
                field_ref
            }
            GroupBy::Where => continue,
        };
        let alias = if row.alias.is_empty() {
            String::new()
        } else {
            format!(" AS \"{}\"", row.alias)
        };
        select.push(format!("{}{}", expr, alias));
    }
    let mut is_right = std::collections::HashSet::new();
    for j in &qbe.joins {
        is_right.insert(j.right_table.clone());
    }
    let root = qbe
        .tables
        .iter()
        .find(|t| !is_right.contains(&t.alias))
        .map(|t| t.alias.clone());
    if let Some(r) = root {
        let t = qbe.tables.iter().find(|x| x.alias == r).unwrap();
        from_table = Some(format!("\"{}\" \"{}\"", t.name, t.alias));
    } else if let Some(t) = qbe.tables.first() {
        from_table = Some(format!("\"{}\" \"{}\"", t.name, t.alias));
    }
    for j in &qbe.joins {
        let jtype = match j.join_type {
            JoinType::Inner => "INNER JOIN",
            JoinType::Left => "LEFT JOIN",
            JoinType::Right => "RIGHT JOIN",
        };
        let left = format!("\"{}\".\"{}\"", j.left_table, j.left_field);
        let right = format!("\"{}\".\"{}\"", j.right_table, j.right_field);
        let right_table_name = qbe
            .tables
            .iter()
            .find(|t| t.alias == j.right_table)
            .map(|t| t.name.as_str())
            .unwrap_or("");
        joins_sql.push(format!(
            "{} \"{}\" \"{}\" ON {} = {}",
            jtype, right_table_name, j.right_table, left, right
        ));
    }
    for row in &qbe.grid {
        if row.group_by == GroupBy::Where || row.group_by == GroupBy::None {
            let field_ref = if row.table.is_empty() {
                row.field.clone()
            } else {
                format!("\"{}\".\"{}\"", row.table, row.field)
            };
            let crit = parse_criteria(&row.criteria, &field_ref);
            if !crit.is_empty() {
                where_clauses.push(crit);
            }
            for or_val in &row.or {
                let or_crit = parse_criteria(or_val, &field_ref);
                if !or_crit.is_empty() {
                    where_clauses.push(format!("OR {}", or_crit));
                }
            }
        }
    }
    if has_aggregate {
        for row in &qbe.grid {
            if row.group_by == GroupBy::GroupBy {
                let field_ref = if row.table.is_empty() {
                    row.field.clone()
                } else {
                    format!("\"{}\".\"{}\"", row.table, row.field)
                };
                group_by_fields.push(field_ref);
            }
        }
    }
    for row in &qbe.grid {
        if row.sort != SortOrder::None {
            let field_ref = if row.table.is_empty() {
                row.field.clone()
            } else {
                format!("\"{}\".\"{}\"", row.table, row.field)
            };
            order_by_fields.push(format!(
                "{} {}",
                field_ref,
                if row.sort == SortOrder::Asc {
                    "ASC"
                } else {
                    "DESC"
                }
            ));
        }
    }
    // Tabelas sem relação explícita entram como CROSS JOIN, para que a consulta
    // não falhe por referenciar uma tabela ausente do FROM.
    let mut included: std::collections::HashSet<String> = std::collections::HashSet::new();
    if let Some(r) = qbe.tables.iter().find(|t| !is_right.contains(&t.alias)).map(|t| t.alias.clone()) {
        included.insert(r);
    } else if let Some(t) = qbe.tables.first() {
        included.insert(t.alias.clone());
    }
    for j in &qbe.joins {
        included.insert(j.left_table.clone());
        included.insert(j.right_table.clone());
    }
    let mut sql = String::new();
    sql.push_str("SELECT ");
    sql.push_str(&select.join(", "));
    sql.push_str(" FROM ");
    sql.push_str(&from_table.unwrap());
    for j in joins_sql {
        sql.push_str(" ");
        sql.push_str(&j);
    }
    for t in &qbe.tables {
        if !included.contains(&t.alias) {
            sql.push_str(&format!(" CROSS JOIN \"{}\" \"{}\"", t.name, t.alias));
        }
    }
    if !where_clauses.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&where_clauses.join(" AND "));
    }
    if !group_by_fields.is_empty() {
        sql.push_str(" GROUP BY ");
        sql.push_str(&group_by_fields.join(", "));
    }
    if !order_by_fields.is_empty() {
        sql.push_str(" ORDER BY ");
        sql.push_str(&order_by_fields.join(", "));
    }
    sql.push(';');
    Ok(sql)
}

fn parse_criteria(txt: &str, field: &str) -> String {
    let t = txt.trim();
    if t.is_empty() {
        return String::new();
    }
    if t.eq_ignore_ascii_case("Is Null") {
        return format!("{} IS NULL", field);
    }
    if t.eq_ignore_ascii_case("Is Not Null") {
        return format!("{} IS NOT NULL", field);
    }
    if let Some(rest) = t.strip_prefix("Between ") {
        if let Some((a, b)) = rest.split_once(" And ") {
            return format!("{} BETWEEN {} AND {}", field, a.trim(), b.trim());
        }
    }
    if t.starts_with("In(") && t.ends_with(')') {
        return format!("{} IN ({})", field, &t[3..t.len() - 1]);
    }
    for op in [">=", "<=", "<>", ">", "<", "=", "Like "] {
        if let Some(val) = t.strip_prefix(op) {
            let val = val.trim();
            let sql_val =
                if val.starts_with('"') || val.starts_with('\'') || val.parse::<f64>().is_ok() {
                    val.to_string()
                } else {
                    format!("'{}'", val)
                };
            return format!(
                "{} {} {}",
                field,
                if op == "Like " { "LIKE" } else { op },
                sql_val
            );
        }
    }
    let sql_val = if t.parse::<f64>().is_ok() {
        t.to_string()
    } else {
        format!("'{}'", t)
    };
    format!("{} = {}", field, sql_val)
}
