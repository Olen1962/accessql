//! Linha de totais no fim da folha de dados: por coluna, o utilizador escolhe
//! Contar, Soma, Média, Mínimo ou Máximo (clique na célula da linha).
//!
//! Os valores calculam-se sobre as linhas apresentadas (por isso respeitam os filtros)
//! e a escolha fica guardada por objeto enquanto a base de dados estiver aberta.
use crate::{db::TableData, estado::*, icones::down_arrow, tema::*};
use eframe::egui::{self, Align2, Color32, FontId, Id, Pos2, Rect, Sense, Stroke, Ui, Vec2};

/// Acima deste número de linhas a linha de totais não calcula (evita travar a folha).
const MAX_LINHAS: usize = 300_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Funcao {
    #[default]
    Nenhuma,
    Contar,
    Soma,
    Media,
    Minimo,
    Maximo,
}

impl Funcao {
    pub(crate) const TODAS: [Funcao; 6] = [
        Funcao::Nenhuma,
        Funcao::Contar,
        Funcao::Soma,
        Funcao::Media,
        Funcao::Minimo,
        Funcao::Maximo,
    ];

    pub(crate) fn nome(self) -> &'static str {
        match self {
            Funcao::Nenhuma => "Nenhum",
            Funcao::Contar => "Contagem",
            Funcao::Soma => "Soma",
            Funcao::Media => "Média",
            Funcao::Minimo => "Mínimo",
            Funcao::Maximo => "Máximo",
        }
    }
}

/// Interpreta um valor como número (aceita vírgula ou ponto decimal).
pub(crate) fn numero(s: &str) -> Option<f64> {
    let t = s.trim().replace(',', ".");
    if t.is_empty() {
        return None;
    }
    t.parse::<f64>().ok().filter(|x| x.is_finite())
}

/// Número em português: sem casas se for inteiro, senão até 4 casas e vírgula decimal.
pub(crate) fn formatar_numero(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    if x.fract() == 0.0 && x.abs() < 1e15 {
        return format!("{:.0}", x);
    }
    format!("{:.4}", x)
        .trim_end_matches('0')
        .trim_end_matches('.')
        .replace('.', ",")
}

/// A coluna aceita Soma, Média, Mínimo e Máximo? Pelo tipo declarado; se não houver
/// tipo (colunas de consultas), quando todos os valores não vazios são números.
pub(crate) fn coluna_numerica(tipo: &str, rows: &[Vec<String>], c: usize) -> bool {
    match tipo.trim().to_ascii_uppercase().as_str() {
        "INTEGER" | "REAL" | "NUMERIC" | "FLOAT" | "DOUBLE" | "DECIMAL" => true,
        "" => {
            let mut algum = false;
            for t in rows.iter().filter_map(|r| r.get(c)) {
                if t.trim().is_empty() {
                    continue;
                }
                if numero(t).is_none() {
                    return false;
                }
                algum = true;
            }
            algum
        }
        _ => false,
    }
}

/// Valor da função sobre a coluna `c`. `None` = nada para mostrar.
pub(crate) fn calcular_coluna(f: Funcao, rows: &[Vec<String>], c: usize) -> Option<String> {
    let valores = rows.iter().filter_map(|r| r.get(c)).map(|s| s.as_str());
    match f {
        Funcao::Nenhuma => None,
        Funcao::Contar => Some(valores.filter(|s| !s.trim().is_empty()).count().to_string()),
        _ => {
            let nums: Vec<f64> = valores.filter_map(numero).collect();
            if nums.is_empty() {
                return if f == Funcao::Soma {
                    Some("0".into())
                } else {
                    None
                };
            }
            let soma: f64 = nums.iter().sum();
            let v = match f {
                Funcao::Soma => soma,
                Funcao::Media => soma / nums.len() as f64,
                Funcao::Minimo => nums.iter().cloned().fold(f64::INFINITY, f64::min),
                _ => nums.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            };
            Some(formatar_numero(v))
        }
    }
}

// ───────────────────────────── Menu da célula ─────────────────────────────

pub(crate) struct MenuTotais {
    pub(crate) tabela: String,
    pub(crate) col: usize,
    /// Ponto onde o menu se ancora (canto superior esquerdo da célula; abre para cima).
    pub(crate) ancora: Pos2,
    pub(crate) numerica: bool,
    recem_aberto: bool,
}

impl MenuTotais {
    pub(crate) fn novo(tabela: String, col: usize, ancora: Pos2, numerica: bool) -> Self {
        MenuTotais {
            tabela,
            col,
            ancora,
            numerica,
            recem_aberto: true,
        }
    }
}

pub(crate) enum MenuAcao {
    Escolher(Funcao),
    Fechar,
}

pub(crate) fn mostrar_menu(
    ctx: &egui::Context,
    m: &mut MenuTotais,
    atual: Funcao,
) -> Option<MenuAcao> {
    let mut acao: Option<MenuAcao> = None;
    let opcoes: &[Funcao] = if m.numerica {
        &Funcao::TODAS
    } else {
        &[Funcao::Nenhuma, Funcao::Contar]
    };
    let area = egui::Area::new(Id::new("totais_linha_menu"))
        .order(egui::Order::Foreground)
        .pivot(Align2::LEFT_BOTTOM)
        .fixed_pos(m.ancora)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_min_width(130.0);
                for f in opcoes {
                    if ui.selectable_label(*f == atual, f.nome()).clicked() {
                        acao = Some(MenuAcao::Escolher(*f));
                    }
                }
            });
        });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        acao = Some(MenuAcao::Fechar);
    }
    if !m.recem_aberto && ctx.input(|i| i.pointer.any_pressed()) {
        if let Some(p) = ctx.input(|i| i.pointer.interact_pos()) {
            if !area.response.rect.contains(p) {
                acao = Some(MenuAcao::Fechar);
            }
        }
    }
    m.recem_aberto = false;
    acao
}

// ───────────────────────────── Desenho da linha ─────────────────────────────

/// Altura da linha de totais.
pub(crate) const ALTURA: f32 = 21.0;

/// Desenha a linha de totais por baixo da folha. `grade_x` é o x (no ecrã) onde começa a
/// grelha, já deslocado pelo scroll horizontal; `sw` a largura do seletor de registo.
/// Devolve a coluna e a célula (no ecrã) em que o utilizador clicou.
pub(crate) fn desenhar(
    ui: &mut Ui,
    data: &TableData,
    funcoes: &[Funcao],
    grade_x: f32,
    sw: f32,
) -> Option<(usize, Rect)> {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ALTURA), Sense::hover());
    let p = ui.painter().with_clip_rect(r);
    p.rect_filled(r, 0.0, SHEET_HEAD);
    p.line_segment(
        [r.left_top(), r.right_top()],
        Stroke::new(1.0_f32, SHEET_HEAD_LINE),
    );
    let seletor = Rect::from_min_size(r.min, Vec2::new(sw, ALTURA));
    p.rect_filled(seletor, 0.0, SHEET_SELECTOR);
    p.text(
        seletor.center(),
        Align2::CENTER_CENTER,
        "Σ",
        FontId::proportional(13.0),
        MUTED,
    );
    let area_celulas = Rect::from_min_max(Pos2::new(r.left() + sw, r.top()), r.right_bottom());
    let muitas = data.rows.len() > MAX_LINHAS;
    let mut clicada = None;
    let mut x = grade_x + sw;
    for (c, (_nome, w)) in data.cols.iter().enumerate() {
        let cel = Rect::from_min_size(Pos2::new(x, r.top()), Vec2::new(*w, ALTURA));
        x += *w;
        let visivel = cel.intersect(area_celulas);
        if visivel.width() <= 0.0 {
            continue;
        }
        let f = funcoes.get(c).copied().unwrap_or_default();
        let resp = ui.interact(visivel, Id::new(("totais_linha_cel", c)), Sense::click());
        let pc = p.with_clip_rect(visivel);
        if resp.hovered() {
            pc.rect_filled(visivel, 0.0, Color32::from_black_alpha(0x0C));
        }
        let cy = cel.center().y;
        if f == Funcao::Nenhuma {
            if resp.hovered() {
                down_arrow(&pc, Pos2::new(cel.right() - 10.0, cy), MUTED_LIGHT);
            }
        } else {
            let valor = if muitas {
                Some("…".to_string())
            } else {
                calcular_coluna(f, &data.rows, c)
            };
            if cel.width() > 110.0 {
                pc.text(
                    Pos2::new(cel.left() + 6.0, cy),
                    Align2::LEFT_CENTER,
                    f.nome(),
                    FontId::proportional(10.5),
                    MUTED,
                );
            }
            if let Some(v) = valor {
                pc.text(
                    Pos2::new(cel.right() - 6.0, cy),
                    Align2::RIGHT_CENTER,
                    v,
                    FontId::proportional(12.5),
                    TEXT,
                );
            }
        }
        pc.line_segment(
            [cel.right_top(), cel.right_bottom()],
            Stroke::new(1.0_f32, GRID),
        );
        if resp.clicked() || resp.secondary_clicked() {
            clicada = Some((c, cel));
        }
    }
    clicada
}

impl AccessApp {
    /// Liga ou desliga a linha de totais do separador ativo.
    pub(crate) fn alternar_linha_totais(&mut self) {
        let Some(d) = self.docs.get(self.active) else {
            self.msg = "Abra uma tabela ou consulta para usar a linha de totais".into();
            return;
        };
        if !matches!(d.kind, ObjKind::Table | ObjKind::Query | ObjKind::Sql) {
            self.msg = "A linha de totais só existe na folha de dados".into();
            return;
        }
        let nome = d.name.clone();
        if self.totais_linha.remove(&nome).is_none() {
            self.totais_linha.insert(nome, Vec::new());
        }
        self.totais_menu = None;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn r(v: &[&[&str]]) -> Vec<Vec<String>> {
        v.iter()
            .map(|l| l.iter().map(|s| s.to_string()).collect())
            .collect()
    }

    #[test]
    fn numeros_com_virgula_ou_ponto() {
        assert_eq!(numero("12"), Some(12.0));
        assert_eq!(numero(" 1,5 "), Some(1.5));
        assert_eq!(numero("-2.25"), Some(-2.25));
        assert_eq!(numero(""), None);
        assert_eq!(numero("abc"), None);
        assert_eq!(numero("inf"), None);
        assert_eq!(numero("NaN"), None);
    }

    #[test]
    fn formato_dos_resultados() {
        assert_eq!(formatar_numero(6.0), "6");
        assert_eq!(formatar_numero(0.0), "0");
        assert_eq!(formatar_numero(-0.0), "0");
        assert_eq!(formatar_numero(2.5), "2,5");
        assert_eq!(formatar_numero(0.1 + 0.2), "0,3");
        assert_eq!(formatar_numero(1234.5678), "1234,5678");
        assert_eq!(formatar_numero(1.0 / 3.0), "0,3333");
        assert_eq!(formatar_numero(-7.25), "-7,25");
    }

    #[test]
    fn calculos_basicos_ignoram_o_que_nao_e_numero() {
        let d = r(&[&["1", "a"], &["2,5", ""], &["x", "b"], &["", "c"], &["-3", ""]]);
        assert_eq!(calcular_coluna(Funcao::Contar, &d, 0).unwrap(), "4"); // 1, 2,5, x, -3
        assert_eq!(calcular_coluna(Funcao::Soma, &d, 0).unwrap(), "0,5");
        assert_eq!(calcular_coluna(Funcao::Media, &d, 0).unwrap(), "0,1667");
        assert_eq!(calcular_coluna(Funcao::Minimo, &d, 0).unwrap(), "-3");
        assert_eq!(calcular_coluna(Funcao::Maximo, &d, 0).unwrap(), "2,5");
        assert_eq!(calcular_coluna(Funcao::Nenhuma, &d, 0), None);
        // coluna de texto: só contar
        assert_eq!(calcular_coluna(Funcao::Contar, &d, 1).unwrap(), "3");
    }

    #[test]
    fn colunas_sem_numeros_e_tabelas_vazias() {
        let d = r(&[&["a"], &[""]]);
        assert_eq!(calcular_coluna(Funcao::Soma, &d, 0).unwrap(), "0");
        assert_eq!(calcular_coluna(Funcao::Media, &d, 0), None);
        assert_eq!(calcular_coluna(Funcao::Minimo, &d, 0), None);
        assert_eq!(calcular_coluna(Funcao::Contar, &[], 0).unwrap(), "0");
        assert_eq!(calcular_coluna(Funcao::Soma, &[], 0).unwrap(), "0");
        // coluna fora do intervalo
        assert_eq!(calcular_coluna(Funcao::Contar, &d, 7).unwrap(), "0");
    }

    #[test]
    fn que_colunas_aceitam_soma_e_media() {
        let d = r(&[&["1", "a", "2,5", ""], &["2", "b", "", ""]]);
        for t in ["INTEGER", "real", " NUMERIC ", "DECIMAL"] {
            assert!(coluna_numerica(t, &d, 1), "{}", t); // o tipo manda, mesmo com texto
        }
        for t in ["TEXT", "DATE", "BOOLEAN", "TIME", "DATETIME", "BLOB"] {
            assert!(!coluna_numerica(t, &d, 0), "{}", t);
        }
        // sem tipo (consultas): decide pelos valores
        assert!(coluna_numerica("", &d, 0));
        assert!(!coluna_numerica("", &d, 1));
        assert!(coluna_numerica("", &d, 2)); // vazios ignoram-se
        assert!(!coluna_numerica("", &d, 3)); // só vazios
        assert!(!coluna_numerica("", &[], 0));
    }

    #[test]
    fn nomes_das_funcoes() {
        let nomes: Vec<&str> = Funcao::TODAS.iter().map(|f| f.nome()).collect();
        assert_eq!(nomes, vec!["Nenhum", "Contagem", "Soma", "Média", "Mínimo", "Máximo"]);
        assert_eq!(Funcao::default(), Funcao::Nenhuma);
    }
}
