//! Localizar e substituir na folha de dados (Ctrl+H).
//!
//! A procura corre nas linhas carregadas do separador ativo. «Substituir tudo» valida
//! todas as células antes de gravar (se uma falhar, nada é alterado) e fica num só
//! passo do histórico, por isso um Ctrl+Z desfaz tudo.
use crate::{estado::*, tema::*, validacao};
use eframe::egui::{self, Align2, RichText, Vec2};

/// Onde o texto tem de coincidir dentro do campo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Coincidir {
    QualquerParte,
    CampoInteiro,
    Inicio,
}

pub(crate) struct EstSubstituir {
    pub(crate) localizar: String,
    pub(crate) substituir: String,
    pub(crate) todos_campos: bool,
    pub(crate) coincidir: Coincidir,
    pub(crate) maiusculas: bool,
    pub(crate) info: String,
    pub(crate) info_erro: bool,
    pedir_foco: bool,
}

// ───────────────────────────── Lógica (testável) ─────────────────────────────

fn dobra(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn iguais(a: char, b: char, maiusculas: bool) -> bool {
    if maiusculas {
        a == b
    } else {
        dobra(a) == dobra(b)
    }
}

/// Posições (em caracteres) onde `padrao` ocorre em `texto`, sem sobreposição.
fn ocorrencias(texto: &[char], padrao: &[char], maiusculas: bool) -> Vec<usize> {
    let mut v = Vec::new();
    if padrao.is_empty() || texto.len() < padrao.len() {
        return v;
    }
    let mut i = 0;
    while i + padrao.len() <= texto.len() {
        if padrao
            .iter()
            .enumerate()
            .all(|(k, p)| iguais(texto[i + k], *p, maiusculas))
        {
            v.push(i);
            i += padrao.len();
        } else {
            i += 1;
        }
    }
    v
}

/// `true` se `texto` corresponde a `padrao`. Um padrão vazio nunca corresponde.
pub(crate) fn corresponde(texto: &str, padrao: &str, modo: Coincidir, maiusculas: bool) -> bool {
    let t: Vec<char> = texto.chars().collect();
    let p: Vec<char> = padrao.chars().collect();
    if p.is_empty() {
        return false;
    }
    match modo {
        Coincidir::CampoInteiro => {
            t.len() == p.len() && t.iter().zip(&p).all(|(a, b)| iguais(*a, *b, maiusculas))
        }
        Coincidir::Inicio => {
            t.len() >= p.len()
                && p.iter()
                    .enumerate()
                    .all(|(k, x)| iguais(t[k], *x, maiusculas))
        }
        Coincidir::QualquerParte => !ocorrencias(&t, &p, maiusculas).is_empty(),
    }
}

/// Texto depois da substituição, ou `None` se `texto` não corresponde.
/// - qualquer parte: substitui todas as ocorrências;
/// - campo inteiro: o campo passa a ser `novo`;
/// - início: substitui só o início do campo.
pub(crate) fn substituir_em(
    texto: &str,
    padrao: &str,
    novo: &str,
    modo: Coincidir,
    maiusculas: bool,
) -> Option<String> {
    if !corresponde(texto, padrao, modo, maiusculas) {
        return None;
    }
    let t: Vec<char> = texto.chars().collect();
    let p: Vec<char> = padrao.chars().collect();
    Some(match modo {
        Coincidir::CampoInteiro => novo.to_string(),
        Coincidir::Inicio => format!("{}{}", novo, t[p.len()..].iter().collect::<String>()),
        Coincidir::QualquerParte => {
            let mut out = String::new();
            let mut i = 0;
            for o in ocorrencias(&t, &p, maiusculas) {
                out.extend(&t[i..o]);
                out.push_str(novo);
                i = o + p.len();
            }
            out.extend(&t[i..]);
            out
        }
    })
}

/// Próxima célula que corresponde depois de `depois` (linha, coluna), linha a linha
/// e com volta ao início. `col`: só essa coluna; `None` = todas.
pub(crate) fn proxima(
    rows: &[Vec<String>],
    ncols: usize,
    depois: (usize, usize),
    padrao: &str,
    modo: Coincidir,
    maiusculas: bool,
    col: Option<usize>,
) -> Option<(usize, usize)> {
    let n = rows.len();
    let colunas: Vec<usize> = match col {
        Some(c) if c < ncols => vec![c],
        Some(_) => return None,
        None => (0..ncols).collect(),
    };
    if n == 0 || colunas.is_empty() {
        return None;
    }
    let total = n * colunas.len();
    let inicio = if depois.0 >= n {
        0
    } else {
        match colunas.iter().position(|x| *x == depois.1) {
            Some(pc) => depois.0 * colunas.len() + pc + 1,
            None => depois.0 * colunas.len(),
        }
    };
    for passo in 0..total {
        let k = (inicio + passo) % total;
        let (r, c) = (k / colunas.len(), colunas[k % colunas.len()]);
        if rows[r].get(c).map_or(false, |t| corresponde(t, padrao, modo, maiusculas)) {
            return Some((r, c));
        }
    }
    None
}

/// Todas as substituições a fazer: (linha, coluna, texto novo), só onde o texto muda.
pub(crate) fn planear(
    rows: &[Vec<String>],
    ncols: usize,
    padrao: &str,
    novo: &str,
    modo: Coincidir,
    maiusculas: bool,
    col: Option<usize>,
) -> Vec<(usize, usize, String)> {
    let mut v = Vec::new();
    for (r, linha) in rows.iter().enumerate() {
        for c in 0..ncols {
            if col.map_or(false, |x| x != c) {
                continue;
            }
            if let Some(t) = linha.get(c) {
                if let Some(n) = substituir_em(t, padrao, novo, modo, maiusculas) {
                    if n != *t {
                        v.push((r, c, n));
                    }
                }
            }
        }
    }
    v
}

// ───────────────────────────── Diálogo ─────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum Pedido {
    Seguinte,
    Substituir,
    Tudo,
    Fechar,
}

impl AccessApp {
    pub(crate) fn abrir_substituir(&mut self) {
        if self.db.is_none() || self.docs.is_empty() {
            self.msg = "Abra uma tabela ou consulta para localizar e substituir".into();
            return;
        }
        let ini = self.rec_search.trim().to_string();
        let mut e = self.substituir.take().unwrap_or(EstSubstituir {
            localizar: String::new(),
            substituir: String::new(),
            todos_campos: false,
            coincidir: Coincidir::QualquerParte,
            maiusculas: false,
            info: String::new(),
            info_erro: false,
            pedir_foco: true,
        });
        if !ini.is_empty() {
            e.localizar = ini;
        }
        e.pedir_foco = true;
        self.substituir = Some(e);
    }

    pub(crate) fn dialogo_substituir(&mut self, ctx: &egui::Context) {
        let Some(mut e) = self.substituir.take() else {
            return;
        };
        let (editavel, tem_dados) = self.docs.get(self.active).map_or((false, false), |d| {
            (
                d.data.editable && d.kind == ObjKind::Table,
                !d.data.rows.is_empty(),
            )
        });
        let pode_procurar = tem_dados && !e.localizar.is_empty();
        let mut pedido: Option<Pedido> = None;
        egui::Window::new("Localizar e Substituir")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::RIGHT_TOP, Vec2::new(-16.0, 150.0))
            .show(ctx, |ui| {
                egui::Grid::new("subst_grade")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Localizar:");
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut e.localizar)
                                .id(egui::Id::new("subst_localizar"))
                                .desired_width(250.0),
                        );
                        if e.pedir_foco {
                            r.request_focus();
                            e.pedir_foco = false;
                        }
                        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            pedido = Some(Pedido::Seguinte);
                            r.request_focus();
                        }
                        ui.end_row();
                        ui.label("Substituir por:");
                        ui.add(
                            egui::TextEdit::singleline(&mut e.substituir)
                                .id(egui::Id::new("subst_substituir"))
                                .desired_width(250.0),
                        );
                        ui.end_row();
                        ui.label("Procurar em:");
                        egui::ComboBox::from_id_salt("subst_em")
                            .selected_text(if e.todos_campos {
                                "Todos os campos"
                            } else {
                                "Campo atual"
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut e.todos_campos, false, "Campo atual");
                                ui.selectable_value(&mut e.todos_campos, true, "Todos os campos");
                            });
                        ui.end_row();
                        ui.label("Coincidir:");
                        egui::ComboBox::from_id_salt("subst_coincidir")
                            .selected_text(match e.coincidir {
                                Coincidir::QualquerParte => "Qualquer parte do campo",
                                Coincidir::CampoInteiro => "Campo inteiro",
                                Coincidir::Inicio => "Início do campo",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut e.coincidir,
                                    Coincidir::QualquerParte,
                                    "Qualquer parte do campo",
                                );
                                ui.selectable_value(
                                    &mut e.coincidir,
                                    Coincidir::CampoInteiro,
                                    "Campo inteiro",
                                );
                                ui.selectable_value(
                                    &mut e.coincidir,
                                    Coincidir::Inicio,
                                    "Início do campo",
                                );
                            });
                        ui.end_row();
                    });
                ui.add_space(4.0);
                ui.checkbox(&mut e.maiusculas, "Diferenciar maiúsculas de minúsculas");
                if !e.info.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(e.info.clone()).color(if e.info_erro {
                        DESTRUCTIVE
                    } else {
                        ACCENT_DARK
                    }));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(pode_procurar, egui::Button::new("Localizar seguinte"))
                        .clicked()
                    {
                        pedido = Some(Pedido::Seguinte);
                    }
                    if ui
                        .add_enabled(pode_procurar && editavel, egui::Button::new("Substituir"))
                        .clicked()
                    {
                        pedido = Some(Pedido::Substituir);
                    }
                    if ui
                        .add_enabled(
                            pode_procurar && editavel,
                            egui::Button::new("Substituir tudo"),
                        )
                        .clicked()
                    {
                        pedido = Some(Pedido::Tudo);
                    }
                    if ui.button("Fechar").clicked() {
                        pedido = Some(Pedido::Fechar);
                    }
                });
                if !editavel {
                    ui.add_space(2.0);
                    ui.weak("Só se pode substituir em tabelas; aqui só localizar.");
                }
            });
        match pedido {
            Some(Pedido::Fechar) => {}
            Some(Pedido::Seguinte) => {
                self.subst_seguinte(&mut e);
                self.substituir = Some(e);
            }
            Some(Pedido::Substituir) => {
                self.subst_um(&mut e);
                self.substituir = Some(e);
            }
            Some(Pedido::Tudo) => {
                self.subst_tudo(&mut e);
                self.substituir = Some(e);
            }
            None => self.substituir = Some(e),
        }
    }

    fn subst_coluna(&self, e: &EstSubstituir) -> Option<usize> {
        if e.todos_campos {
            None
        } else {
            Some(self.sel.1)
        }
    }

    fn subst_seguinte(&mut self, e: &mut EstSubstituir) {
        let col = self.subst_coluna(e);
        let Some(d) = self.docs.get(self.active) else {
            return;
        };
        match proxima(
            &d.data.rows,
            d.data.cols.len(),
            self.sel,
            &e.localizar,
            e.coincidir,
            e.maiusculas,
            col,
        ) {
            Some((r, c)) => {
                e.info = format!("Encontrado na linha {}, campo «{}»", r + 1, d.data.cols[c].0);
                e.info_erro = false;
                self.sel = (r, c);
                self.scroll_sel = true;
                self.row_sel = false;
                self.edit = None;
            }
            None => {
                e.info = format!("«{}» não foi encontrado", e.localizar);
                e.info_erro = false;
            }
        }
    }

    fn pode_gravar(&self) -> bool {
        self.docs
            .get(self.active)
            .map_or(false, |d| d.data.editable && d.kind == ObjKind::Table)
    }

    /// Substitui a célula selecionada, se corresponder, e passa à seguinte.
    fn subst_um(&mut self, e: &mut EstSubstituir) {
        if !self.pode_gravar() {
            return;
        }
        let (r, c) = self.sel;
        let novo = self.docs.get(self.active).and_then(|d| {
            d.data
                .rows
                .get(r)
                .and_then(|l| l.get(c))
                .and_then(|t| {
                    substituir_em(t, &e.localizar, &e.substituir, e.coincidir, e.maiusculas)
                })
        });
        if let Some(novo) = novo {
            let tabela = self.docs[self.active].name.clone();
            let mut data = std::mem::take(&mut self.docs[self.active].data);
            self.gravar_celula(&mut data, &tabela, r, c, novo.clone());
            let gravou = data.rows.get(r).and_then(|l| l.get(c)) == Some(&novo);
            self.docs[self.active].data = data;
            self.fechar_passo();
            if !gravou {
                e.info = self.msg.clone();
                e.info_erro = true;
                return;
            }
        }
        self.subst_seguinte(e);
    }

    fn subst_tudo(&mut self, e: &mut EstSubstituir) {
        if !self.pode_gravar() {
            return;
        }
        let col = self.subst_coluna(e);
        let tabela = self.docs[self.active].name.clone();
        let plano = {
            let d = &self.docs[self.active];
            let plano = planear(
                &d.data.rows,
                d.data.cols.len(),
                &e.localizar,
                &e.substituir,
                e.coincidir,
                e.maiusculas,
                col,
            );
            // validar tudo antes de gravar: se uma célula falhar, nada se altera
            for (r, c, novo) in &plano {
                let tipo = d.data.tipos.get(*c).map(String::as_str).unwrap_or("");
                let obrig = d.data.obrig.get(*c).copied().unwrap_or(false);
                let tam = d.data.tamanhos.get(*c).copied().flatten();
                if let Err(m) = validacao::validar(tipo, obrig, tam, novo, &d.data.cols[*c].0) {
                    e.info = format!("Linha {}: {}. Nada foi alterado.", r + 1, m);
                    e.info_erro = true;
                    return;
                }
            }
            plano
        };
        if plano.is_empty() {
            e.info = "Não há nada para substituir".into();
            e.info_erro = false;
            return;
        }
        let mut data = std::mem::take(&mut self.docs[self.active].data);
        // identifica as linhas pelo identificador, porque uma gravação pode reordenar a folha
        let alvos: Vec<(i64, usize, String)> = plano
            .into_iter()
            .map(|(r, c, n)| (data.rowids[r], c, n))
            .collect();
        let (mut feitas, mut ignoradas) = (0usize, 0usize);
        for (rid, c, novo) in alvos {
            match data.rowids.iter().position(|x| *x == rid) {
                Some(r) => {
                    self.gravar_celula(&mut data, &tabela, r, c, novo.clone());
                    let ok = data
                        .rowids
                        .iter()
                        .position(|x| *x == rid)
                        .and_then(|r| data.rows.get(r))
                        .and_then(|l| l.get(c))
                        == Some(&novo);
                    if ok {
                        feitas += 1;
                    } else {
                        ignoradas += 1;
                    }
                }
                None => ignoradas += 1,
            }
        }
        self.docs[self.active].data = data;
        self.fechar_passo();
        e.info = if ignoradas == 0 {
            format!("{} célula(s) substituída(s). Ctrl+Z desfaz.", feitas)
        } else {
            format!(
                "{} célula(s) substituída(s); {} não foram alteradas (deixaram de estar visíveis).",
                feitas, ignoradas
            )
        };
        e.info_erro = ignoradas > 0;
    }
}

#[cfg(test)]
mod testes {
    use super::Coincidir::*;
    use super::*;

    fn linhas(v: &[&[&str]]) -> Vec<Vec<String>> {
        v.iter()
            .map(|l| l.iter().map(|s| s.to_string()).collect())
            .collect()
    }

    #[test]
    fn corresponde_nos_tres_modos() {
        assert!(corresponde("Maria José", "josé", QualquerParte, false));
        assert!(!corresponde("Maria José", "josé", QualquerParte, true));
        assert!(corresponde("Maria José", "José", QualquerParte, true));
        assert!(corresponde("Ana", "ana", CampoInteiro, false));
        assert!(!corresponde("Ana Maria", "ana", CampoInteiro, false));
        assert!(corresponde("Ana Maria", "ANA", Inicio, false));
        assert!(!corresponde("Maria Ana", "ana", Inicio, false));
        // padrão vazio nunca corresponde
        assert!(!corresponde("abc", "", QualquerParte, false));
        assert!(!corresponde("", "", CampoInteiro, false));
        // padrão maior que o texto
        assert!(!corresponde("ab", "abc", Inicio, false));
    }

    #[test]
    fn substitui_todas_as_ocorrencias_sem_sobreposicao() {
        let s = |t: &str, p: &str, n: &str, m, c| substituir_em(t, p, n, m, c);
        assert_eq!(s("a casa e a casinha", "casa", "toca", QualquerParte, false), Some("a toca e a casinha".into()));
        assert_eq!(s("aaa", "aa", "b", QualquerParte, false), Some("ba".into()));
        assert_eq!(s("Rua RUA rua", "rua", "Av.", QualquerParte, false), Some("Av. Av. Av.".into()));
        assert_eq!(s("Rua RUA rua", "rua", "Av.", QualquerParte, true), Some("Rua RUA Av.".into()));
        assert_eq!(s("sem", "xyz", "b", QualquerParte, false), None);
        // substituir por vazio apaga o texto
        assert_eq!(s("a-b-c", "-", "", QualquerParte, false), Some("abc".into()));
    }

    #[test]
    fn substitui_no_inicio_e_no_campo_inteiro() {
        assert_eq!(substituir_em("Sr. Silva", "sr.", "Dr.", Inicio, false), Some("Dr. Silva".into()));
        assert_eq!(substituir_em("Silva Sr.", "sr.", "Dr.", Inicio, false), None);
        assert_eq!(substituir_em("lisboa", "LISBOA", "Lisboa", CampoInteiro, false), Some("Lisboa".into()));
        assert_eq!(substituir_em("lisboa norte", "lisboa", "Lisboa", CampoInteiro, false), None);
    }

    #[test]
    fn acentos_e_unicode() {
        assert_eq!(substituir_em("Ação e AÇÃO", "ação", "x", QualquerParte, false), Some("x e x".into()));
        assert_eq!(substituir_em("Ação", "acao", "x", QualquerParte, false), None);
        assert_eq!(substituir_em("coração", "ção", "ções", QualquerParte, true), Some("corações".into()));
    }

    #[test]
    fn procura_a_seguinte_com_volta_ao_inicio() {
        let r = linhas(&[&["ana", "x"], &["bia", "ana"], &["ana", "y"]]);
        let p = |depois, col| proxima(&r, 2, depois, "ana", QualquerParte, false, col);
        // todas as colunas, por linhas
        assert_eq!(p((0, 0), None), Some((1, 1)));
        assert_eq!(p((1, 1), None), Some((2, 0)));
        assert_eq!(p((2, 0), None), Some((0, 0))); // volta ao início
        // só a coluna 0
        assert_eq!(p((0, 0), Some(0)), Some((2, 0)));
        assert_eq!(p((2, 0), Some(0)), Some((0, 0)));
        // única ocorrência: devolve a própria célula
        let u = linhas(&[&["x"], &["ana"]]);
        assert_eq!(proxima(&u, 1, (1, 0), "ana", QualquerParte, false, None), Some((1, 0)));
        // a partir da linha de «novo registo» começa no topo
        assert_eq!(p((3, 0), None), Some((0, 0)));
    }

    #[test]
    fn procura_sem_resultados_ou_sem_dados() {
        let r = linhas(&[&["a"], &["b"]]);
        assert_eq!(proxima(&r, 1, (0, 0), "z", QualquerParte, false, None), None);
        assert_eq!(proxima(&[], 1, (0, 0), "a", QualquerParte, false, None), None);
        assert_eq!(proxima(&r, 0, (0, 0), "a", QualquerParte, false, None), None);
        assert_eq!(proxima(&r, 1, (0, 0), "a", QualquerParte, false, Some(5)), None);
        assert_eq!(proxima(&r, 1, (0, 0), "", QualquerParte, false, None), None);
    }

    #[test]
    fn planear_so_inclui_o_que_muda_e_respeita_a_coluna() {
        let r = linhas(&[&["Rua A", "Rua B"], &["Av. C", "Rua"], &["Rua", "Rua"]]);
        let todas = planear(&r, 2, "rua", "Av.", QualquerParte, false, None);
        assert_eq!(todas.len(), 5);
        assert_eq!(todas[0], (0, 0, "Av. A".to_string()));
        let so_col1 = planear(&r, 2, "rua", "Av.", QualquerParte, false, Some(1));
        assert_eq!(so_col1.len(), 3);
        assert!(so_col1.iter().all(|(_, c, _)| *c == 1));
        // substituir por texto igual não muda nada
        assert!(planear(&r, 2, "rua", "rua", QualquerParte, true, None).is_empty());
        assert!(planear(&r, 2, "zzz", "x", QualquerParte, false, None).is_empty());
    }

    #[test]
    fn o_plano_pode_ser_validado_antes_de_gravar() {
        // texto com limite de 4 caracteres: a substituição por algo mais comprido falha
        let r = linhas(&[&["rua"], &["rua"]]);
        let plano = planear(&r, 1, "rua", "avenida", QualquerParte, false, None);
        assert_eq!(plano.len(), 2);
        assert!(validacao::validar("TEXT", false, Some(4), &plano[0].2, "Morada").is_err());
        assert!(validacao::validar("TEXT", false, Some(20), &plano[0].2, "Morada").is_ok());
    }
}
