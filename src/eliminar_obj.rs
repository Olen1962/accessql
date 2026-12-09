//! Eliminar tabelas e consultas, com confirmação e proteção das relações.

use crate::{estado::*, tema::DESTRUCTIVE};
use eframe::egui::{self, Align2, Color32, RichText, Vec2};

/// Pedido de eliminação de uma tabela ou consulta, à espera de confirmação.
pub(crate) struct EliminarObj {
    pub(crate) kind: ObjKind,
    pub(crate) nome: String,
    pub(crate) registos: Option<i64>,
    /// Motivo pelo qual não se pode eliminar (a tabela é referida por outras).
    pub(crate) bloqueio: Option<String>,
    /// Consultas que mencionam o objeto e deixarão de funcionar.
    pub(crate) afetadas: Vec<String>,
}

/// Pedido de eliminação de vários objetos de uma vez, à espera de confirmação.
pub(crate) struct EliminarVarios {
    /// Tipo, nome e (nas tabelas) número de registos.
    pub(crate) objetos: Vec<(ObjKind, String, Option<i64>)>,
    /// Motivo pelo qual não se pode eliminar (alguma tabela de fora as refere).
    pub(crate) bloqueio: Option<String>,
    /// Consultas de fora da seleção que usam algum dos objetos.
    pub(crate) afetadas: Vec<String>,
}

impl AccessApp {
    /// Delete (ou «Eliminar» do menu) sobre os objetos selecionados no painel de navegação.
    pub(crate) fn pedir_eliminar_nav(&mut self) {
        let sel = self.nav_objetos_selecionados();
        match sel.len() {
            0 => {}
            1 => {
                let (kind, nome) = sel[0].clone();
                self.pedir_eliminar_objeto(kind, nome);
            }
            _ => self.pedir_eliminar_varios(sel),
        }
    }

    /// Prepara o diálogo para eliminar vários objetos de uma só vez.
    pub(crate) fn pedir_eliminar_varios(&mut self, objetos: Vec<(ObjKind, String)>) {
        let Some(db) = self.db.as_ref() else { return };
        let dados: Vec<(ObjKind, String, Option<i64>)> = objetos
            .iter()
            .map(|(k, n)| {
                let regs = if *k == ObjKind::Table {
                    db.contar_registos(n).ok()
                } else {
                    None
                };
                (*k, n.clone(), regs)
            })
            .collect();
        let tabelas: Vec<String> = objetos
            .iter()
            .filter(|(k, _)| *k == ObjKind::Table)
            .map(|(_, n)| n.clone())
            .collect();
        let bloqueio = match db.bloqueios_em_lote(&tabelas) {
            Ok(b) if !b.is_empty() => {
                let linhas: Vec<String> = b
                    .iter()
                    .map(|(pai, filha, campos)| {
                        format!("«{}» é referida por «{}» (campo {})", pai, filha, campos)
                    })
                    .collect();
                Some(format!(
                    "Não é possível eliminar a seleção: {}.\n\nElimine primeiro as tabelas que guardam as relações, ou inclua-as na seleção.",
                    linhas.join("; ")
                ))
            }
            _ => None,
        };
        let mut afetadas: Vec<String> = Vec::new();
        for (_, n) in &objetos {
            for q in db.consultas_que_mencionam(n).unwrap_or_default() {
                let na_selecao = objetos.iter().any(|(_, s)| s.eq_ignore_ascii_case(&q));
                if !na_selecao && !afetadas.contains(&q) {
                    afetadas.push(q);
                }
            }
        }
        self.eliminar_varios = Some(EliminarVarios {
            objetos: dados,
            bloqueio,
            afetadas,
        });
    }

    pub(crate) fn dialogo_eliminar_varios(&mut self, ctx: &egui::Context) {
        let Some(e) = self.eliminar_varios.take() else {
            return;
        };
        let n_tab = e
            .objetos
            .iter()
            .filter(|(k, _, _)| *k == ObjKind::Table)
            .count();
        let n_con = e.objetos.len() - n_tab;
        let mut acao: Option<bool> = None;
        egui::Window::new(format!("Eliminar {} objetos", e.objetos.len()))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(460.0);
                if let Some(b) = &e.bloqueio {
                    ui.colored_label(DESTRUCTIVE, b.clone());
                    ui.add_space(8.0);
                    if ui.button("Fechar").clicked() {
                        acao = Some(false);
                    }
                } else {
                    ui.label(format!(
                        "Vai eliminar {} tabela(s) e {} consulta(s):",
                        n_tab, n_con
                    ));
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .max_height(180.0)
                        .auto_shrink([true, true])
                        .show(ui, |ui| {
                            for (k, nome, regs) in &e.objetos {
                                let tipo = if *k == ObjKind::Table {
                                    "tabela"
                                } else {
                                    "consulta"
                                };
                                let extra = match regs {
                                    Some(n) => format!(" — {} registo(s)", n),
                                    None => String::new(),
                                };
                                ui.label(format!("•  {} «{}»{}", tipo, nome, extra));
                            }
                        });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "Esta operação não pode ser anulada. Se alguma eliminação falhar, nenhuma é feita.",
                        )
                        .strong(),
                    );
                    if !e.afetadas.is_empty() {
                        ui.add_space(6.0);
                        ui.colored_label(
                            Color32::from_rgb(0xB4, 0x5F, 0x06),
                            format!(
                                "Estas consultas usam objetos da seleção e deixarão de funcionar: {}.",
                                e.afetadas.join(", ")
                            ),
                        );
                    }
                    ui.add_space(6.0);
                    ui.weak("Se quiser uma cópia de segurança, use Ficheiro → Guardar Cópia Como antes de eliminar.");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let b = egui::Button::new(RichText::new("Eliminar").color(Color32::WHITE))
                            .fill(DESTRUCTIVE);
                        if ui.add(b).clicked() {
                            acao = Some(true);
                        }
                        if ui.button("Cancelar").clicked() {
                            acao = Some(false);
                        }
                    });
                }
            });
        match acao {
            Some(true) => {
                let itens: Vec<(ObjKind, String)> =
                    e.objetos.iter().map(|(k, n, _)| (*k, n.clone())).collect();
                self.eliminar_varios_agora(&itens);
            }
            Some(false) => {}
            None => self.eliminar_varios = Some(e),
        }
    }

    fn eliminar_varios_agora(&mut self, itens: &[(ObjKind, String)]) {
        let lote: Vec<(bool, String)> = itens
            .iter()
            .map(|(k, n)| (*k == ObjKind::Table, n.clone()))
            .collect();
        let r = self.db.as_ref().map(|db| db.eliminar_objetos(&lote));
        match r {
            Some(Ok(())) => {
                for (_, nome) in itens {
                    while let Some(i) = self.procurar_objeto(nome) {
                        self.docs.remove(i);
                    }
                    if self
                        .indices
                        .as_ref()
                        .map_or(false, |e| e.tabela.eq_ignore_ascii_case(nome))
                    {
                        self.indices = None;
                    }
                }
                if self.active >= self.docs.len() {
                    self.active = self.docs.len().saturating_sub(1);
                }
                self.sel = (0, 0);
                self.scroll_sel = true;
                self.edit = None;
                self.row_sel = false;
                self.confirm_del = None;
                self.relacoes = None;
                self.limpar_historico();
                self.refresh_nav();
                self.msg = format!("{} objetos eliminados", itens.len());
            }
            Some(Err(e)) => self.msg = e,
            None => {}
        }
    }

    pub(crate) fn pedir_eliminar_objeto(&mut self, kind: ObjKind, nome: String) {
        let Some(db) = self.db.as_ref() else { return };
        let mut e = EliminarObj {
            kind,
            nome: nome.clone(),
            registos: None,
            bloqueio: None,
            afetadas: Vec::new(),
        };
        if kind == ObjKind::Table {
            e.registos = db.contar_registos(&nome).ok();
            if let Ok(rels) = db.lista_relacoes() {
                // tabelas que guardam uma chave estrangeira para esta (uma tabela que se refere a si própria não conta)
                let mut filhas: Vec<String> = Vec::new();
                let mut detalhes: Vec<String> = Vec::new();
                for r in rels.iter().filter(|r| {
                    r.ref_tabela.eq_ignore_ascii_case(&nome)
                        && !r.tabela.eq_ignore_ascii_case(&nome)
                }) {
                    let d = format!("«{}» (campo {})", r.tabela, r.colunas);
                    if !detalhes.contains(&d) {
                        detalhes.push(d);
                    }
                    if !filhas.contains(&r.tabela) {
                        filhas.push(r.tabela.clone());
                    }
                }
                if !detalhes.is_empty() {
                    let quais = filhas
                        .iter()
                        .map(|t| format!("«{}»", t))
                        .collect::<Vec<_>>()
                        .join(", ");
                    e.bloqueio = Some(format!(
                        "A tabela «{}» tem relações: é referida por {}.\n\nPara a eliminar, elimine primeiro {}, que guarda{} a relação.",
                        nome,
                        detalhes.join(", "),
                        quais,
                        if filhas.len() > 1 { "m" } else { "" }
                    ));
                }
            }
        }
        e.afetadas = db.consultas_que_mencionam(&nome).unwrap_or_default();
        self.eliminar_obj = Some(e);
    }

    pub(crate) fn dialogo_eliminar_obj(&mut self, ctx: &egui::Context) {
        let Some(e) = self.eliminar_obj.take() else {
            return;
        };
        let tipo = if e.kind == ObjKind::Table {
            "tabela"
        } else {
            "consulta"
        };
        let mut acao: Option<bool> = None;
        egui::Window::new(format!("Eliminar {}", tipo))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(440.0);
                if let Some(b) = &e.bloqueio {
                    ui.colored_label(DESTRUCTIVE, b.clone());
                    ui.add_space(8.0);
                    if ui.button("Fechar").clicked() {
                        acao = Some(false);
                    }
                } else {
                    let regs = match e.registos {
                        Some(n) => format!(" e os seus {} registo(s)", n),
                        None => String::new(),
                    };
                    ui.label(format!("Vai eliminar a {} «{}»{}.", tipo, e.nome, regs));
                    ui.label(RichText::new("Esta operação não pode ser anulada.").strong());
                    if !e.afetadas.is_empty() {
                        ui.add_space(6.0);
                        ui.colored_label(
                            Color32::from_rgb(0xB4, 0x5F, 0x06),
                            format!("Estas consultas usam «{}» e deixarão de funcionar: {}.", e.nome, e.afetadas.join(", ")),
                        );
                    }
                    ui.add_space(6.0);
                    ui.weak("Se quiser uma cópia de segurança, use Ficheiro → Guardar Cópia Como antes de eliminar.");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let b = egui::Button::new(RichText::new("Eliminar").color(Color32::WHITE)).fill(DESTRUCTIVE);
                        if ui.add(b).clicked() {
                            acao = Some(true);
                        }
                        if ui.button("Cancelar").clicked() {
                            acao = Some(false);
                        }
                    });
                }
            });
        match acao {
            Some(true) => {
                let (k, n) = (e.kind, e.nome.clone());
                self.eliminar_objeto_agora(k, &n);
            }
            Some(false) => {}
            None => self.eliminar_obj = Some(e),
        }
    }

    fn eliminar_objeto_agora(&mut self, kind: ObjKind, nome: &str) {
        let r = self
            .db
            .as_ref()
            .map(|db| db.eliminar_objeto(kind == ObjKind::Table, nome));
        match r {
            Some(Ok(())) => {
                // fecha os separadores do objeto, seja qual for o modo em que estejam
                while let Some(i) = self.procurar_objeto(nome) {
                    self.docs.remove(i);
                }
                if self.active >= self.docs.len() {
                    self.active = self.docs.len().saturating_sub(1);
                }
                self.sel = (0, 0);
                self.scroll_sel = true;
                self.edit = None;
                self.row_sel = false;
                self.confirm_del = None;
                if self
                    .indices
                    .as_ref()
                    .map_or(false, |e| e.tabela.eq_ignore_ascii_case(nome))
                {
                    self.indices = None;
                }
                self.relacoes = None;
                self.limpar_historico();
                self.refresh_nav();
                self.msg = format!(
                    "«{}» eliminad{}",
                    nome,
                    if kind == ObjKind::Table { "o" } else { "a" }
                );
            }
            Some(Err(e)) => self.msg = e,
            None => {}
        }
    }
}

#[cfg(test)]
mod testes {
    use crate::db::{lista_pt, traduz_erro_eliminar_campo, Database};
    use crate::meta::PropCampo;

    fn bd() -> Database {
        let db = Database::em_memoria().unwrap();
        db.conn
            .execute_batch(
                "CREATE TABLE a (id INTEGER PRIMARY KEY);
                 CREATE TABLE b (id INTEGER PRIMARY KEY);
                 CREATE VIEW v AS SELECT * FROM a;",
            )
            .unwrap();
        db
    }

    fn bd_pai_filha() -> Database {
        let db = Database::em_memoria().unwrap();
        db.conn
            .execute_batch(
                "CREATE TABLE pai (id INTEGER PRIMARY KEY);
                 CREATE TABLE filha (id INTEGER PRIMARY KEY, pai_id INTEGER REFERENCES pai(id));
                 INSERT INTO pai (id) VALUES (1), (2);
                 INSERT INTO filha (id, pai_id) VALUES (10, 1), (11, 2);",
            )
            .unwrap();
        db
    }

    fn fk_ligado(db: &Database) -> bool {
        db.conn
            .query_row("PRAGMA foreign_keys", [], |r| r.get::<_, i64>(0))
            .unwrap()
            != 0
    }

    #[test]
    fn elimina_varias_tabelas_e_consultas_de_uma_vez() {
        let db = bd();
        db.eliminar_objetos(&[
            (true, "a".into()),
            (true, "b".into()),
            (false, "v".into()),
        ])
        .unwrap();
        assert!(db.list_tables().unwrap().is_empty());
        assert!(db.list_views().unwrap().is_empty());
    }

    #[test]
    fn lote_vazio_nao_faz_nada() {
        let db = bd();
        db.eliminar_objetos(&[]).unwrap();
        assert_eq!(db.list_tables().unwrap().len(), 2);
    }

    #[test]
    fn pai_e_filha_eliminadas_juntas_passam_seja_qual_for_a_ordem() {
        for ordem in [["pai", "filha"], ["filha", "pai"]] {
            let db = bd_pai_filha();
            let lote: Vec<(bool, String)> = ordem.iter().map(|n| (true, n.to_string())).collect();
            db.eliminar_objetos(&lote).unwrap();
            assert!(db.list_tables().unwrap().is_empty(), "ordem {:?}", ordem);
            assert!(fk_ligado(&db), "a integridade deve ficar ligada");
        }
    }

    #[test]
    fn pai_sem_a_filha_na_selecao_e_bloqueada_e_nada_se_elimina() {
        let db = bd_pai_filha();
        let r = db.eliminar_objetos(&[(true, "pai".into())]);
        let e = r.unwrap_err();
        assert!(e.contains("pai") && e.contains("filha"), "{}", e);
        assert_eq!(db.list_tables().unwrap().len(), 2);
        // com uma tabela livre no lote, o bloqueio continua a impedir tudo
        db.conn.execute_batch("CREATE TABLE livre (id INTEGER)").unwrap();
        assert!(db
            .eliminar_objetos(&[(true, "livre".into()), (true, "pai".into())])
            .is_err());
        assert_eq!(db.list_tables().unwrap().len(), 3);
    }

    #[test]
    fn bloqueios_listam_so_as_filhas_de_fora() {
        let db = bd_pai_filha();
        let b = db.bloqueios_em_lote(&["pai".to_string()]).unwrap();
        assert_eq!(b.len(), 1);
        assert_eq!((b[0].0.as_str(), b[0].1.as_str()), ("pai", "filha"));
        assert!(db
            .bloqueios_em_lote(&["pai".to_string(), "FILHA".to_string()])
            .unwrap()
            .is_empty());
        assert!(db.bloqueios_em_lote(&["filha".to_string()]).unwrap().is_empty());
    }

    #[test]
    fn falha_a_meio_nao_elimina_nada_e_repoe_a_integridade() {
        let db = bd_pai_filha();
        let r = db.eliminar_objetos(&[
            (true, "filha".into()),
            (true, "nao_existe".into()),
        ]);
        assert!(r.is_err());
        assert_eq!(db.list_tables().unwrap().len(), 2);
        assert_eq!(db.contar_registos("filha").unwrap(), 2);
        assert!(fk_ligado(&db));
    }

    #[test]
    fn eliminar_em_lote_apaga_os_metadados_das_tabelas() {
        let db = bd();
        let p = PropCampo {
            legenda: "X".into(),
            ..Default::default()
        };
        db.gravar_props("a", "id", &p).unwrap();
        db.gravar_props("b", "id", &p).unwrap();
        db.eliminar_objetos(&[(true, "a".into())]).unwrap();
        assert!(db.props_tabela("a").unwrap().is_empty());
        assert_eq!(db.props_tabela("b").unwrap().len(), 1);
    }

    // ───────── Eliminar campos: explicar o que os impede ─────────

    #[test]
    fn lista_em_portugues() {
        let l = |v: &[&str]| lista_pt(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(l(&[]), "");
        assert_eq!(l(&["A"]), "«A»");
        assert_eq!(l(&["A", "B"]), "«A» e «B»");
        assert_eq!(l(&["A", "B", "C"]), "«A», «B» e «C»");
    }

    #[test]
    fn traducao_dos_erros_conhecidos_ao_eliminar_campo() {
        let t = |bruto: &str, v: &[&str]| {
            let v: Vec<String> = v.iter().map(|s| s.to_string()).collect();
            traduz_erro_eliminar_campo(bruto, "x", &v)
        };
        assert!(t("cannot drop PRIMARY KEY column: \"x\"", &[]).unwrap().contains("chave primária"));
        assert!(t("cannot drop UNIQUE column: \"x\"", &[]).unwrap().contains("unicidade"));
        assert!(t("error in index i after drop column: no such column: x", &[]).unwrap().contains("índice"));
        assert!(t("error in trigger g after drop column: no such column: x", &[]).unwrap().contains("gatilho"));
        assert!(t("error in table t after drop column: no such column: x", &[]).unwrap().contains("restrição"));
        let um = t("error in view q after drop column: no such column: x", &["q"]).unwrap();
        assert!(um.contains("pela consulta «q»"), "{}", um);
        let dois = t("error in view q after drop column: no such column: x", &["q", "r"]).unwrap();
        assert!(dois.contains("pelas consultas «q» e «r»"), "{}", dois);
        let nenhuma = t("error in view q after drop column: no such column: x", &[]).unwrap();
        assert!(nenhuma.contains("consulta guardada"), "{}", nenhuma);
        assert_eq!(t("disk I/O error", &[]), None);
    }

    #[test]
    fn eliminar_campo_usado_por_consultas_diz_quais() {
        let db = Database::em_memoria().unwrap();
        db.conn
            .execute_batch(
                "CREATE TABLE c (id INTEGER PRIMARY KEY, nome TEXT, falecido BOOLEAN, extra TEXT);
                 CREATE VIEW q1 AS SELECT nome, falecido FROM c;
                 CREATE VIEW q2 AS SELECT falecido FROM c;
                 CREATE VIEW q3 AS SELECT nome FROM c;",
            )
            .unwrap();
        let e = db.eliminar_campo("c", "falecido").unwrap_err();
        assert!(e.contains("«falecido»"), "{}", e);
        assert!(e.contains("«q1» e «q2»"), "{}", e);
        assert!(!e.contains("q3"), "{}", e);
        // a operação falhou por inteiro: o campo continua lá
        let (campos, _) = db.info_tabela("c").unwrap();
        assert!(campos.iter().any(|c| c.nome == "falecido"));
        // um campo que nenhuma consulta usa elimina-se sem problemas
        db.eliminar_campo("c", "extra").unwrap();
        // depois de eliminar as consultas, já se pode eliminar o outro
        db.eliminar_objetos(&[(false, "q1".into()), (false, "q2".into())]).unwrap();
        db.eliminar_campo("c", "falecido").unwrap();
    }

    #[test]
    fn eliminar_chave_primaria_ou_campo_unico_explica_porque_nao() {
        let db = Database::em_memoria().unwrap();
        db.conn
            .execute_batch("CREATE TABLE d (id INTEGER PRIMARY KEY, u TEXT UNIQUE, i TEXT);")
            .unwrap();
        let e = db.eliminar_campo("d", "id").unwrap_err();
        assert!(e.contains("chave primária"), "{}", e);
        let e = db.eliminar_campo("d", "u").unwrap_err();
        assert!(e.contains("unicidade"), "{}", e);
    }
}
