//! Vista SQL: editor, execução, resultados e consultas guardadas como VIEW.
use crate::{db::TableData, estado::*, tema::*};
use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, RichText, TextStyle, Ui, Vec2,
};
const SQL_KEYWORDS: &[&str] = &[
    "SELECT", "FROM", "WHERE", "AND", "OR", "NOT", "IN", "LIKE", "IS", "NULL",
    "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE", "CREATE", "TABLE",
    "VIEW", "DROP", "ALTER", "ADD", "COLUMN", "PRIMARY", "KEY", "FOREIGN",
    "REFERENCES", "CONSTRAINT", "UNIQUE", "CHECK", "DEFAULT", "AUTOINCREMENT",
    "INTEGER", "TEXT", "REAL", "NUMERIC", "DATE", "DATETIME", "BOOLEAN", "BLOB",
    "AS", "JOIN", "LEFT", "RIGHT", "INNER", "OUTER", "ON", "GROUP", "BY",
    "ORDER", "ASC", "DESC", "HAVING", "DISTINCT", "UNION", "ALL", "EXISTS",
    "BETWEEN", "CASE", "WHEN", "THEN", "ELSE", "END", "BEGIN", "COMMIT",
    "ROLLBACK", "TRANSACTION", "INDEX", "WITH",
];

/// Tokeniza SQL em segmentos (texto, cor) para realce de sintaxe.
fn sql_tokens(sql: &str) -> Vec<(String, Color32)> {
    let mut tokens: Vec<(String, Color32)> = Vec::new();
    let bytes = sql.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        // Comentário -- até fim de linha
        if c == '-' && i + 1 < bytes.len() && bytes[i + 1] == b'-' {
            let mut fim = i;
            while fim < bytes.len() && bytes[fim] != b'\n' {
                fim += 1;
            }
            tokens.push((sql[i..fim].to_string(), C_GRAY));
            i = fim;
            continue;
        }
        // String entre aspas simples '...'
        if c == '\'' {
            let mut fim = i + 1;
            while fim < bytes.len() {
                if bytes[fim] == b'\'' {
                    if fim + 1 < bytes.len() && bytes[fim + 1] == b'\'' {
                        fim += 2;
                        continue;
                    }
                    break;
                }
                fim += 1;
            }
            if fim < bytes.len() {
                fim += 1;
            }
            tokens.push((sql[i..fim].to_string(), C_GREEN));
            i = fim;
            continue;
        }
        // Identificador entre aspas duplas "..."
        if c == '"' {
            let mut fim = i + 1;
            while fim < bytes.len() && bytes[fim] != b'"' {
                fim += 1;
            }
            if fim < bytes.len() {
                fim += 1;
            }
            tokens.push((sql[i..fim].to_string(), C_PURPLE));
            i = fim;
            continue;
        }
        // Número (inteiro ou decimal)
        if c.is_ascii_digit() || (c == '.' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit()) {
            let mut fim = i;
            while fim < bytes.len() {
                let cc = bytes[fim] as char;
                if cc.is_ascii_digit() || cc == '.' {
                    fim += 1;
                } else {
                    break;
                }
            }
            tokens.push((sql[i..fim].to_string(), C_ORANGE));
            i = fim;
            continue;
        }
        // Palavra-chave ou identificador
        if c.is_ascii_alphabetic() || c == '_' {
            let mut fim = i;
            while fim < bytes.len() {
                let cc = bytes[fim] as char;
                if cc.is_ascii_alphanumeric() || cc == '_' {
                    fim += 1;
                } else {
                    break;
                }
            }
            let palavra = &sql[i..fim];
            let upper = palavra.to_ascii_uppercase();
            if SQL_KEYWORDS.iter().any(|&kw| kw == upper) {
                tokens.push((palavra.to_string(), C_BLUE));
            } else {
                tokens.push((palavra.to_string(), TEXT));
            }
            i = fim;
            continue;
        }
        // Espaço em branco (inclui quebras de linha)
        if c.is_whitespace() {
            tokens.push((c.to_string(), TEXT));
            i += 1;
            continue;
        }
        // Qualquer outro símbolo
        tokens.push((c.to_string(), TEXT));
        i += 1;
    }
    tokens
}

/// Converte o texto SQL num `Arc<Galley>` com segmentos coloridos.
fn sql_layout_job(_ctx: &egui::Context, sql: &str, _estilo: TextStyle) -> eframe::egui::text::LayoutJob {
    let mut job = eframe::egui::text::LayoutJob::default();
    for (texto, cor) in &sql_tokens(sql) {
        job.append(
            texto,
            0.0,
            eframe::egui::text::TextFormat {
                font_id: FontId::monospace(13.0),
                color: *cor,
                ..Default::default()
            },
        );
    }
    job
}

impl AccessApp {
    pub(crate) fn nova_consulta_sql(&mut self, sql: &str) {
        if self.db.is_none() {
            self.msg = "Abra ou crie uma base de dados primeiro".into();
            return;
        }
        self.n_consulta += 1;
        let nome = format!("Consulta{}", self.n_consulta);
        self.docs.push(Doc {
            kind: ObjKind::Sql,
            name: nome,
            data: TableData::default(),
            sql: sql.to_string(),
            info: String::new(),
            info_erro: false,
            vista: None,
            sql_orig: String::new(),
            ordem: Vec::new(),
            filtros: Vec::new(),
            filtro_ativo: true,
            estr: None,
            qbe: None,
            window: DocWindow::default(),
        });
        self.active = self.docs.len() - 1;
        self.sel = (0, 1);
        self.edit = None;
        self.row_sel = false;
    }

    pub(crate) fn abrir_vista_sql(&mut self, nome: &str) {
        let existente = self.procurar_objeto(nome);
        if let Some(i) = existente {
            match self.docs[i].kind {
                ObjKind::Sql => {
                    self.active = i;
                    return;
                }
                ObjKind::Query => {}
                _ => {
                    self.msg = "Só as consultas têm Vista SQL".into();
                    return;
                }
            }
        }
        let sql = match self.db.as_ref().map(|d| d.view_sql(nome)) {
            Some(Ok(s)) => s,
            Some(Err(e)) => {
                self.msg = format!("Não foi possível ler a consulta «{}»: {}", nome, e);
                return;
            }
            None => return,
        };
        let doc = Doc {
            kind: ObjKind::Sql,
            name: nome.to_string(),
            data: TableData::default(),
            sql: sql.clone(),
            info: String::new(),
            info_erro: false,
            vista: Some(nome.to_string()),
            sql_orig: sql,
            ordem: Vec::new(),
            filtros: Vec::new(),
            filtro_ativo: true,
            estr: None,
            qbe: None,
            window: DocWindow::default(),
        };
        match existente {
            Some(i) => {
                self.docs[i] = doc;
                self.active = i;
            }
            None => {
                self.docs.push(doc);
                self.active = self.docs.len() - 1;
            }
        }
        self.sel = (0, 1);
        self.edit = None;
        self.row_sel = false;
    }

    pub(crate) fn executar_sql(&mut self) {
        let Some(doc) = self.docs.get(self.active) else {
            return;
        };
        let sql = doc.sql.clone();
        if !sql.trim().is_empty() {
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs().to_string())
                .unwrap_or_default();
            self.sql_historico.push((sql.clone(), ts));
            while self.sql_historico.len() > 50 {
                self.sql_historico.remove(0);
            }
        }
        let res = match self.db.as_ref() {
            Some(db) => db.executar(&sql),
            None => {
                self.msg = "Nenhuma base de dados aberta".into();
                return;
            }
        };
        let alterou = match &res {
            Ok(r) => r.afetadas > 0 || r.dados.is_none(),
            Err(_) => false,
        };
        let doc = &mut self.docs[self.active];
        match res {
            Ok(r) => {
                let mut partes = Vec::new();
                if let Some(d) = &r.dados {
                    let lim = if d.truncado {
                        " (limitado às primeiras 100000)"
                    } else {
                        ""
                    };
                    partes.push(format!("{} linha(s){}", d.rows.len(), lim));
                }
                if r.afetadas > 0 {
                    partes.push(format!("{} linha(s) afetada(s)", r.afetadas));
                }
                doc.info = if partes.is_empty() {
                    format!("{} instrução(ões) executada(s)", r.instrucoes)
                } else {
                    partes.join(" · ")
                };
                doc.info_erro = false;
                doc.data = r.dados.unwrap_or_default();
            }
            Err(e) => {
                doc.info = e;
                doc.info_erro = true;
            }
        }
        self.sel = (0, 1);
        self.row_sel = false;
        self.refresh_nav();
        if alterou {
            self.limpar_historico();
        }
    }

    pub(crate) fn dialogo_historico_sql(&mut self, ctx: &egui::Context) {
        let mut fechar = false;
        let mut executar: Option<String> = None;
        let mut remover_todos = false;

        egui::Window::new("Histórico SQL")
            .open(&mut self.sql_historico_aberto)
            .collapsible(false)
            .resizable(true)
            .default_size([500.0, 300.0])
            .show(ctx, |ui| {
                if self.sql_historico.is_empty() {
                    ui.label("Não há consultas no histórico.");
                } else {
                    let mut remover_indices: Vec<usize> = Vec::new();
                    let mut executar_opcao: Option<String> = None;
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for (i, (sql, ts)) in self.sql_historico.iter().enumerate().rev() {
                            ui.horizontal(|ui| {
                                let abreviado = if sql.len() > 60 {
                                    format!("{}…", &sql[..60])
                                } else {
                                    sql.clone()
                                };
                                if ui.button(abreviado).clicked() {
                                    executar_opcao = Some(sql.clone());
                                }
                                ui.label(ts.as_str());
                                if ui.small_button("✕").clicked() {
                                    remover_indices.push(i);
                                }
                            });
                        }
                    });
                    for i in remover_indices {
                        self.sql_historico.remove(i);
                    }
                    if let Some(sql) = executar_opcao {
                        executar = Some(sql);
                    }
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Fechar").clicked() {
                        fechar = true;
                    }
                    if ui.button("Limpar tudo").clicked() {
                        remover_todos = true;
                    }
                });
            });

        if fechar || !self.sql_historico_aberto {
            self.sql_historico_aberto = false;
        }
        if remover_todos {
            self.sql_historico.clear();
        }
        if let Some(sql) = executar {
            let Some(doc) = self.docs.get_mut(self.active) else {
                return;
            };
            doc.sql = sql;
            self.executar_sql();
        }
    }

    pub(crate) fn guardar_consulta(&mut self) {
        let Some(doc) = self.docs.get(self.active) else {
            return;
        };
        match doc.vista.clone() {
            Some(nome) => {
                self.gravar_vista(&nome, true);
            }
            None => self.pedir_nome = Some(String::new()),
        }
    }

    pub(crate) fn gravar_vista(&mut self, nome: &str, substituir: bool) -> bool {
        let sql = self.docs[self.active].sql.clone();
        let r = match self.db.as_ref() {
            Some(db) => db.guardar_vista(nome, &sql, substituir),
            None => return false,
        };
        match r {
            Ok(()) => {
                let nome = nome.trim().to_string();
                let doc = &mut self.docs[self.active];
                doc.vista = Some(nome.clone());
                doc.name = nome.clone();
                doc.sql_orig = doc.sql.clone();
                doc.info = format!("Consulta «{}» guardada", nome);
                doc.info_erro = false;
                self.msg = doc.info.clone();
                self.refresh_nav();
                true
            }
            Err(e) => {
                let doc = &mut self.docs[self.active];
                doc.info = e.clone();
                doc.info_erro = true;
                self.msg = e;
                false
            }
        }
    }

    pub(crate) fn dialogo_guardar_consulta(&mut self, ctx: &egui::Context) {
        let Some(mut nome) = self.pedir_nome.clone() else {
            return;
        };
        let mut acao: Option<bool> = None;
        egui::Window::new("Guardar como")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label("Nome da consulta:");
                let r = ui.add(
                    egui::TextEdit::singleline(&mut nome)
                        .id(egui::Id::new("nome_consulta"))
                        .desired_width(260.0),
                );
                r.request_focus();
                if r.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    acao = Some(true);
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        acao = Some(true);
                    }
                    if ui.button("Cancelar").clicked() {
                        acao = Some(false);
                    }
                });
            });
        self.pedir_nome = Some(nome.clone());
        match acao {
            Some(true) => {
                if self.gravar_vista(&nome, false) {
                    self.pedir_nome = None;
                }
            }
            Some(false) => self.pedir_nome = None,
            None => {}
        }
    }

    pub(crate) fn sql_view(&mut self, ui: &mut Ui) {
        let correr = ui.input_mut(|i| {
            i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter)
                || i.consume_key(egui::Modifiers::NONE, egui::Key::F5)
        });
        let mut executar = correr;
        let mut guardar = false;
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            if ui
                .add(egui::Button::new("▶ Executar").min_size(Vec2::new(90.0, 24.0)))
                .on_hover_text("F5 ou Ctrl+Enter")
                .clicked()
            {
                executar = true;
            }
            if ui
                .add(egui::Button::new("Guardar como Consulta").min_size(Vec2::new(150.0, 24.0)))
                .clicked()
            {
                guardar = true;
            }
        });
        ui.add_space(4.0);
        let altura = (ui.available_height() * 0.38).clamp(90.0, 320.0);
        let mut sql = std::mem::take(&mut self.docs[self.active].sql);
        let tamanho_linha = 16.5;

        egui::ScrollArea::vertical()
            .id_salt("sql_scroll")
            .max_height(altura)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let ctx = ui.ctx();
                // Desenha o realce de sintaxe por baixo do editor
                let linhas: Vec<&str> = sql.split('\n').collect();
                let mut y = 0.0;
                for linha in &linhas {
                    if linha.is_empty() {
                        y += tamanho_linha;
                        continue;
                    }
                    let job = sql_layout_job(ctx, linha, TextStyle::Monospace);
                    let galley = ctx.fonts(|f| f.layout_job(job));
                    ui.painter().galley(
                        Pos2::new(6.0, y),
                        galley,
                        Color32::WHITE,
                    );
                    y += tamanho_linha;
                }

                // Editor transparente sobre o realce (apenas captura input)
                ui.add(
                    egui::TextEdit::multiline(&mut sql)
                        .id(egui::Id::new("sql_editor"))
                        .font(FontId::monospace(13.0))
                        .desired_width(f32::INFINITY)
                        .desired_rows(((altura / 16.0) as usize).max(4))
                        .lock_focus(true)
                        .hint_text("Escreva aqui a consulta SQL (F5 ou Ctrl+Enter para executar)")
                        .text_color(Color32::TRANSPARENT),
                );
            });
        self.docs[self.active].sql = sql;
        if executar {
            self.executar_sql();
        }
        if guardar {
            self.guardar_consulta();
        }
        let (info, erro) = {
            let d = &self.docs[self.active];
            (d.info.clone(), d.info_erro)
        };
        ui.add_space(4.0);
        if !info.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(8.0);
                ui.label(RichText::new(info).color(if erro {
                    rgb(0xB00020)
                } else {
                    rgb(0x2B5A9E)
                }));
            });
            ui.add_space(2.0);
        }
        self.datasheet(ui, "", self.active);
    }
}
