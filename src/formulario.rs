//! Vista Formulário: edição de um registo de cada vez.
use crate::estado::*;
use eframe::egui::{self, RichText, Ui};

impl AccessApp {
    pub(crate) fn abrir_formulario(&mut self, nome: String) {
        if self.db.is_none() {
            self.msg = "Abra ou crie uma base de dados primeiro".into();
            return;
        }
        let existente = self.docs.iter().position(|d| d.kind == ObjKind::Form && d.name == nome);
        if let Some(i) = existente {
            self.active = i;
            return;
        }
        let data = match self.db.as_ref().map(|d| d.load(&nome, true)) {
            Some(Ok(d)) => d,
            Some(Err(_)) => match self.db.as_ref().map(|d| d.load(&nome, false)) {
                Some(Ok(d)) => d,
                Some(Err(e)) => { self.msg = format!("Erro ao abrir «{}»: {}", nome, e); return; }
                None => return,
            },
            None => return,
        };
        self.docs.push(Doc {
            kind: ObjKind::Form,
            name: nome,
            data,
            sql: String::new(),
            info: String::new(),
            info_erro: false,
            vista: None,
            sql_orig: String::new(),
            ordem: None,
            filtros: Vec::new(),
            filtro_ativo: true,
            estr: None,
            qbe: None,
            window: DocWindow::default(),
        });
        self.active = self.docs.len() - 1;
        self.sel = (0, 0);
        self.edit = None;
    }

    pub(crate) fn formulario_view(&mut self, ui: &mut Ui, idx: usize) {
        let Some(doc) = self.docs.get(idx) else { return; };
        let n = doc.data.rows.len();
        let mut reg = if n == 0 { 0 } else { self.sel.0.min(n - 1) };
        let cols = doc.data.cols.clone();
        let row = doc.data.rows.get(reg).cloned().unwrap_or_default();
        let nome = doc.name.clone();
        let tipos = doc.data.tipos.clone();

        ui.horizontal(|ui| {
            if ui.button("|<").clicked() { reg = 0; }
            if ui.button("<").clicked() { reg = reg.saturating_sub(1); }
            ui.label(format!("Registo {} de {}", if n == 0 { 0 } else { reg + 1 }, n));
            if ui.button(">").clicked() && n > 0 { reg = (reg + 1).min(n - 1); }
            if ui.button(">|").clicked() && n > 0 { reg = n - 1; }
            if ui.button("Novo").clicked() {
                let total = self.docs.get(idx).map_or(0, |d| d.data.rows.len());
                self.active = idx;
                self.sel = (total, 0);
                self.novo_registo();
                return;
            }
            if ui.button("Eliminar").clicked() {
                self.eliminar_registo_form(idx, reg);
                return;
            }
        });
        ui.separator();

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new(("form_grid", idx)).striped(true).show(ui, |ui| {
                for (c, (col, _)) in cols.iter().enumerate() {
                    ui.label(RichText::new(col).strong());
                    let val = row.get(c).cloned().unwrap_or_default();
                    let mut texto = val.clone();
                    let resp = ui.add(egui::TextEdit::singleline(&mut texto).desired_width(320.0));
                    if resp.changed() {
                        self.editar_celula_form(idx, reg, c, &texto, &tipos);
                    }
                    ui.end_row();
                }
            });
        });

        self.sel.0 = reg;
        if n == 0 {
            ui.label("Sem registos.");
        }
        ui.separator();
        ui.label(format!("Formulário: {}", nome));
    }

    fn editar_celula_form(&mut self, idx: usize, row: usize, col: usize, texto: &str, _tipos: &[String]) {
        let Some(doc) = self.docs.get(idx) else { return; };
        let Some(_r) = doc.data.rows.get(row) else { return; };
        let rowid = doc.data.rowids.get(row).copied();
        let col_name = doc.data.cols.get(col).map(|(n, _)| n.clone()).unwrap_or_default();
        let tabela = doc.name.clone();
        let valor = texto.to_string();
        let nulo = valor.trim().is_empty();
        if let Some(rid) = rowid {
            if let Some(db) = self.db.as_ref() {
                let sql = if nulo {
                    format!("UPDATE \"{}\" SET \"{}\" = NULL WHERE rowid = {}", tabela.replace('"', "\"\""), col_name.replace('"', "\"\""), rid)
                } else {
                    format!("UPDATE \"{}\" SET \"{}\" = '{}' WHERE rowid = {}", tabela.replace('"', "\"\""), col_name.replace('"', "\"\""), valor.replace('\'', "''"), rid)
                };
                match db.executar(&sql) {
                    Ok(_) => {
                        if let Some(doc) = self.docs.get_mut(idx) {
                            if let Some(r) = doc.data.rows.get_mut(row) {
                                if let Some(cell) = r.get_mut(col) { *cell = valor; }
                            }
                        }
                        self.msg.clear();
                    }
                    Err(e) => self.msg = e,
                }
            }
        } else if let Some(doc) = self.docs.get_mut(idx) {
            if let Some(r) = doc.data.rows.get_mut(row) {
                if let Some(cell) = r.get_mut(col) { *cell = valor; }
            }
        }
    }

    fn eliminar_registo_form(&mut self, idx: usize, row: usize) {
        let Some(doc) = self.docs.get(idx) else { return; };
        let rowid = doc.data.rowids.get(row).copied();
        let tabela = doc.name.clone();
        if let Some(rid) = rowid {
            if let Some(db) = self.db.as_ref() {
                let sql = format!("DELETE FROM \"{}\" WHERE rowid = {}", tabela.replace('"', "\"\""), rid);
                if let Err(e) = db.executar(&sql) { self.msg = e; return; }
            }
        }
        if let Some(doc) = self.docs.get_mut(idx) {
            if row < doc.data.rows.len() { doc.data.rows.remove(row); }
            if row < doc.data.rowids.len() { doc.data.rowids.remove(row); }
        }
        if self.sel.0 > 0 { self.sel.0 -= 1; }
    }
}
