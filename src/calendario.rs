//! Seletor de data e de hora para os campos Data, Hora e Data/Hora da folha de dados.
//!
//! O cálculo de datas é feito aqui, sem bibliotecas externas. A data e a hora atuais
//! vêm do comando `date` do sistema (hora local); se falhar, usa-se a hora UTC.
use crate::{tema::*, validacao};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};

pub(crate) const MESES: [&str; 12] = [
    "Janeiro",
    "Fevereiro",
    "Março",
    "Abril",
    "Maio",
    "Junho",
    "Julho",
    "Agosto",
    "Setembro",
    "Outubro",
    "Novembro",
    "Dezembro",
];
pub(crate) const DIAS: [&str; 7] = ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"];

const LARG_DIA: f32 = 28.0;
const ALT_DIA: f32 = 26.0;

/// O que o seletor edita, conforme o tipo do campo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Modo {
    /// `DATE`: só a data (escolher um dia grava logo).
    Data,
    /// `DATETIME` / `TIMESTAMP`: data e hora (confirma-se com «OK»).
    DataHora,
    /// `TIME`: só a hora (confirma-se com «OK»).
    Hora,
}

/// Modo do seletor para um tipo declarado (`None` = o tipo não tem seletor).
pub(crate) fn modo_do_tipo(tipo: &str) -> Option<Modo> {
    if validacao::tipo_e_hora(tipo) {
        Some(Modo::Hora)
    } else if validacao::tipo_e_data(tipo) {
        if tipo.trim().eq_ignore_ascii_case("DATE") {
            Some(Modo::Data)
        } else {
            Some(Modo::DataHora)
        }
    } else {
        None
    }
}

/// Ano, mês, dia, hora, minuto e segundo.
pub(crate) type DataHora = (i32, u32, u32, u32, u32, u32);

/// Estado do seletor aberto sobre uma célula.
pub(crate) struct Calendario {
    /// Separador (documento) e célula a que pertence.
    pub(crate) doc: usize,
    pub(crate) row: usize,
    pub(crate) col: usize,
    pub(crate) modo: Modo,
    /// Canto inferior esquerdo da célula (onde a janela abre).
    pub(crate) ancora: Pos2,
    /// Mês apresentado.
    pub(crate) ano: i32,
    pub(crate) mes: u32,
    /// Dia escolhido (o da célula ao abrir, se for válido).
    pub(crate) sel: Option<(i32, u32, u32)>,
    pub(crate) hora: u32,
    pub(crate) minuto: u32,
    pub(crate) segundo: u32,
    /// Grava os segundos só se o valor original os tinha.
    com_segundos: bool,
    /// Data e hora atuais, lidas uma vez ao abrir.
    agora: DataHora,
    /// Evita fechar no mesmo clique que abriu a janela.
    recem_aberto: bool,
}

pub(crate) enum Acao {
    /// Texto a gravar na célula.
    Gravar(String),
    Limpar,
    Fechar,
}

impl Calendario {
    pub(crate) fn novo(
        doc: usize,
        row: usize,
        col: usize,
        ancora: Pos2,
        valor: &str,
        modo: Modo,
    ) -> Self {
        let agora = agora_local();
        let sel = if modo == Modo::Hora {
            None
        } else {
            validacao::ler_data(valor)
        };
        let (ano, mes) = match sel {
            Some((a, m, _)) => (a, m),
            None => (agora.0, agora.1),
        };
        let (hora, minuto, segundo) = validacao::ler_hora(valor).unwrap_or((0, 0, 0));
        let com_segundos = segundo != 0 || valor.matches(':').count() >= 2;
        Calendario {
            doc,
            row,
            col,
            modo,
            ancora,
            ano,
            mes,
            sel,
            hora,
            minuto,
            segundo,
            com_segundos,
            agora,
            recem_aberto: true,
        }
    }

    /// Texto a gravar com o que está escolhido (`None` se falta o dia).
    pub(crate) fn texto(&self) -> Option<String> {
        montar_texto(
            self.modo,
            self.sel,
            (self.hora, self.minuto, self.segundo),
            self.com_segundos,
        )
    }
}

/// Monta o texto a gravar: `AAAA-MM-DD`, `AAAA-MM-DD HH:MM[:SS]` ou `HH:MM[:SS]`.
pub(crate) fn montar_texto(
    modo: Modo,
    dia: Option<(i32, u32, u32)>,
    hora: (u32, u32, u32),
    com_segundos: bool,
) -> Option<String> {
    let h = if com_segundos {
        format!("{:02}:{:02}:{:02}", hora.0, hora.1, hora.2)
    } else {
        format!("{:02}:{:02}", hora.0, hora.1)
    };
    match modo {
        Modo::Data => dia.map(|(a, m, d)| formatar(a, m, d)),
        Modo::DataHora => dia.map(|(a, m, d)| format!("{} {}", formatar(a, m, d), h)),
        Modo::Hora => Some(h),
    }
}

// ───────────────────────────── Cálculo de datas ─────────────────────────────

pub(crate) fn bissexto(a: i32) -> bool {
    a % 4 == 0 && (a % 100 != 0 || a % 400 == 0)
}

pub(crate) fn dias_no_mes(a: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bissexto(a) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Dias desde 1970-01-01 (algoritmo de Howard Hinnant).
fn dias_de_civil(a: i32, m: u32, d: u32) -> i64 {
    let y = a as i64 - if m <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (m as i64 + 9) % 12; // março = 0
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_de_dias(dias: i64) -> (i32, u32, u32) {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    ((y + if m <= 2 { 1 } else { 0 }) as i32, m as u32, d as u32)
}

/// Dia da semana: 0 = segunda-feira ... 6 = domingo.
pub(crate) fn dia_da_semana(a: i32, m: u32, d: u32) -> u32 {
    (dias_de_civil(a, m, d) + 3).rem_euclid(7) as u32
}

/// Data e hora UTC do sistema.
pub(crate) fn agora_utc() -> DataHora {
    let s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (a, m, d) = civil_de_dias(s.div_euclid(86_400));
    let t = s.rem_euclid(86_400) as u32;
    (a, m, d, t / 3600, (t % 3600) / 60, t % 60)
}

/// Interpreta a saída de `date '+%Y-%m-%d %H:%M:%S'`.
pub(crate) fn interpretar_data_local(s: &str) -> Option<DataHora> {
    let (d, h) = s.trim().split_once(' ')?;
    let (a, m, dia) = validacao::ler_data(d)?;
    let (hh, mm, ss) = validacao::ler_hora(&format!("{} {}", d, h))?;
    Some((a, m, dia, hh, mm, ss))
}

/// Data e hora locais (pelo comando `date`); em caso de falha, UTC.
pub(crate) fn agora_local() -> DataHora {
    std::process::Command::new("date")
        .arg("+%Y-%m-%d %H:%M:%S")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| interpretar_data_local(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_else(agora_utc)
}

pub(crate) fn mes_anterior(a: i32, m: u32) -> (i32, u32) {
    if m <= 1 {
        (a - 1, 12)
    } else {
        (a, m - 1)
    }
}

pub(crate) fn mes_seguinte(a: i32, m: u32) -> (i32, u32) {
    if m >= 12 {
        (a + 1, 1)
    } else {
        (a, m + 1)
    }
}

/// `AAAA-MM-DD`.
pub(crate) fn formatar(a: i32, m: u32, d: u32) -> String {
    format!("{:04}-{:02}-{:02}", a, m, d)
}

/// 6 semanas × 7 dias a partir da segunda-feira; `None` fora do mês.
pub(crate) fn grelha_do_mes(a: i32, m: u32) -> Vec<Option<u32>> {
    let inicio = dia_da_semana(a, m, 1) as usize;
    let n = dias_no_mes(a, m) as usize;
    (0..42)
        .map(|i| {
            if i >= inicio && i < inicio + n {
                Some((i - inicio + 1) as u32)
            } else {
                None
            }
        })
        .collect()
}

// ───────────────────────────── Desenho ─────────────────────────────

/// Zona clicável do ícone, à direita da célula selecionada.
pub(crate) fn icone_rect(cell: Rect) -> Rect {
    let lado = (cell.height() - 4.0).max(10.0);
    Rect::from_min_size(
        Pos2::new(cell.right() - lado - 2.0, cell.top() + 2.0),
        Vec2::splat(lado),
    )
}

/// Ícone do seletor: calendário (Data, Data/Hora) ou relógio (Hora).
pub(crate) fn desenhar_icone(p: &egui::Painter, r: Rect, modo: Modo) {
    p.rect_filled(r, 4.0, VIEW_BG);
    p.rect_stroke(r, 4.0, Stroke::new(1.0_f32, INPUT_BORDER_HOVER));
    let c = r.shrink(r.width() * 0.22);
    if modo == Modo::Hora {
        let centro = c.center();
        let raio = c.width() / 2.0;
        p.circle_stroke(centro, raio, Stroke::new(1.2_f32, ICON_FG));
        p.line_segment(
            [centro, Pos2::new(centro.x, centro.y - raio * 0.65)],
            Stroke::new(1.2_f32, ACCENT_DARK),
        );
        p.line_segment(
            [centro, Pos2::new(centro.x + raio * 0.5, centro.y)],
            Stroke::new(1.2_f32, ACCENT_DARK),
        );
    } else {
        p.rect_stroke(c, 1.5, Stroke::new(1.2_f32, ICON_FG));
        p.rect_filled(
            Rect::from_min_size(c.min, Vec2::new(c.width(), c.height() * 0.3)),
            1.5,
            ACCENT,
        );
    }
}

/// Mostra o seletor e devolve o que o utilizador decidiu, se decidiu.
pub(crate) fn mostrar(ctx: &egui::Context, cal: &mut Calendario) -> Option<Acao> {
    let mut acao: Option<Acao> = None;
    let agora = cal.agora;
    let modo = cal.modo;
    let area = egui::Area::new(egui::Id::new("calendario_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(cal.ancora)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(7.0 * LARG_DIA);
                if modo != Modo::Hora {
                    ui.horizontal(|ui| {
                        if ui.small_button("◀").clicked() {
                            (cal.ano, cal.mes) = mes_anterior(cal.ano, cal.mes);
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                MESES[(cal.mes - 1) as usize],
                                cal.ano
                            ))
                            .strong(),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("▶").clicked() {
                                (cal.ano, cal.mes) = mes_seguinte(cal.ano, cal.mes);
                            }
                        });
                    });
                    ui.add_space(2.0);
                    let (cab, _) =
                        ui.allocate_exact_size(Vec2::new(7.0 * LARG_DIA, 18.0), Sense::hover());
                    for (i, nome) in DIAS.iter().enumerate() {
                        ui.painter().text(
                            Pos2::new(cab.left() + LARG_DIA * (i as f32 + 0.5), cab.center().y),
                            Align2::CENTER_CENTER,
                            *nome,
                            FontId::proportional(11.0),
                            GROUP_TXT,
                        );
                    }
                    let grelha = grelha_do_mes(cal.ano, cal.mes);
                    for semana in 0..6 {
                        let (linha, _) = ui.allocate_exact_size(
                            Vec2::new(7.0 * LARG_DIA, ALT_DIA),
                            Sense::hover(),
                        );
                        for dsem in 0..7 {
                            let Some(dia) = grelha[semana * 7 + dsem] else {
                                continue;
                            };
                            let r = Rect::from_min_size(
                                linha.min + Vec2::new(LARG_DIA * dsem as f32, 0.0),
                                Vec2::new(LARG_DIA, ALT_DIA),
                            )
                            .shrink(1.0);
                            let resp =
                                ui.interact(r, egui::Id::new(("cal_dia", dia)), Sense::click());
                            let escolhido = cal.sel == Some((cal.ano, cal.mes, dia));
                            let e_hoje = (agora.0, agora.1, agora.2) == (cal.ano, cal.mes, dia);
                            let p = ui.painter();
                            if escolhido {
                                p.rect_filled(r, 5.0, ACCENT);
                            } else if resp.hovered() {
                                p.rect_filled(r, 5.0, Color32::from_black_alpha(0x14));
                            }
                            if e_hoje && !escolhido {
                                p.rect_stroke(r, 5.0, Stroke::new(1.0_f32, ACCENT));
                            }
                            p.text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                dia.to_string(),
                                FontId::proportional(12.5),
                                if escolhido { Color32::WHITE } else { TEXT },
                            );
                            if resp.clicked() {
                                cal.sel = Some((cal.ano, cal.mes, dia));
                                if modo == Modo::Data {
                                    acao = cal.texto().map(Acao::Gravar);
                                }
                            }
                        }
                    }
                    ui.add_space(4.0);
                }
                if modo != Modo::Data {
                    ui.horizontal(|ui| {
                        ui.label("Hora:");
                        ui.add(
                            egui::DragValue::new(&mut cal.hora)
                                .range(0..=23)
                                .speed(0.15),
                        );
                        ui.label(":");
                        ui.add(
                            egui::DragValue::new(&mut cal.minuto)
                                .range(0..=59)
                                .speed(0.15),
                        );
                        if cal.com_segundos {
                            ui.label(format!(":{:02}", cal.segundo));
                        }
                    });
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    let rotulo = if modo == Modo::Data { "Hoje" } else { "Agora" };
                    if ui.small_button(rotulo).clicked() {
                        match modo {
                            Modo::Data => {
                                acao = montar_texto(modo, Some((agora.0, agora.1, agora.2)), (0, 0, 0), false)
                                    .map(Acao::Gravar);
                            }
                            _ => {
                                cal.hora = agora.3;
                                cal.minuto = agora.4;
                                if modo == Modo::DataHora {
                                    cal.sel = Some((agora.0, agora.1, agora.2));
                                    (cal.ano, cal.mes) = (agora.0, agora.1);
                                }
                            }
                        }
                    }
                    if ui.small_button("Limpar").clicked() {
                        acao = Some(Acao::Limpar);
                    }
                    if ui.small_button("Fechar").clicked() {
                        acao = Some(Acao::Fechar);
                    }
                    if modo != Modo::Data {
                        let pode = cal.texto().is_some();
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.add_enabled(pode, egui::Button::new("OK")).clicked() {
                                acao = cal.texto().map(Acao::Gravar);
                            }
                        });
                    }
                });
            });
        });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        acao = Some(Acao::Fechar);
    }
    if !cal.recem_aberto && ctx.input(|i| i.pointer.any_pressed()) {
        if let Some(p) = ctx.input(|i| i.pointer.interact_pos()) {
            if !area.response.rect.contains(p) {
                acao = Some(Acao::Fechar);
            }
        }
    }
    cal.recem_aberto = false;
    acao
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn dias_do_mes_e_anos_bissextos() {
        assert_eq!(dias_no_mes(2026, 1), 31);
        assert_eq!(dias_no_mes(2026, 4), 30);
        assert_eq!(dias_no_mes(2026, 2), 28);
        assert_eq!(dias_no_mes(2024, 2), 29);
        assert_eq!(dias_no_mes(1900, 2), 28);
        assert_eq!(dias_no_mes(2000, 2), 29);
        assert_eq!(dias_no_mes(2026, 13), 0);
    }

    #[test]
    fn conversoes_de_dias_e_datas() {
        assert_eq!(dias_de_civil(1970, 1, 1), 0);
        assert_eq!(dias_de_civil(2000, 1, 1), 10_957);
        assert_eq!(dias_de_civil(2024, 2, 29), 19_782);
        assert_eq!(dias_de_civil(2026, 12, 6), 20_793);
        assert_eq!(civil_de_dias(0), (1970, 1, 1));
        for (a, m, d) in [(2024, 2, 29), (1999, 12, 31), (2026, 12, 6), (1969, 7, 20), (2100, 3, 1)] {
            assert_eq!(civil_de_dias(dias_de_civil(a, m, d)), (a, m, d));
        }
    }

    #[test]
    fn dia_da_semana_comeca_na_segunda() {
        assert_eq!(dia_da_semana(1970, 1, 1), 3); // quinta
        assert_eq!(dia_da_semana(2000, 1, 1), 5); // sábado
        assert_eq!(dia_da_semana(2024, 2, 29), 3); // quinta
        assert_eq!(dia_da_semana(2026, 12, 6), 6); // domingo
        assert_eq!(dia_da_semana(2025, 3, 31), 0); // segunda
    }

    #[test]
    fn grelha_alinha_o_primeiro_dia_e_tem_todos_os_dias() {
        // 1 de dezembro de 2026 é terça-feira
        let g = grelha_do_mes(2026, 12);
        assert_eq!(g.len(), 42);
        assert_eq!(g[0], None);
        assert_eq!(g[1], Some(1));
        assert_eq!(g.iter().flatten().count(), 31);
        assert_eq!(g.iter().flatten().last(), Some(&31));
        // fevereiro de 2026 começa num domingo (última coluna)
        let f = grelha_do_mes(2026, 2);
        assert_eq!(f[6], Some(1));
        assert_eq!(f.iter().flatten().count(), 28);
    }

    #[test]
    fn meses_vizinhos_mudam_de_ano() {
        assert_eq!(mes_anterior(2026, 1), (2025, 12));
        assert_eq!(mes_anterior(2026, 5), (2026, 4));
        assert_eq!(mes_seguinte(2026, 12), (2027, 1));
        assert_eq!(mes_seguinte(2026, 5), (2026, 6));
    }

    #[test]
    fn cada_tipo_tem_o_seu_modo() {
        assert_eq!(modo_do_tipo("DATE"), Some(Modo::Data));
        assert_eq!(modo_do_tipo(" datetime "), Some(Modo::DataHora));
        assert_eq!(modo_do_tipo("TIMESTAMP"), Some(Modo::DataHora));
        assert_eq!(modo_do_tipo("TIME"), Some(Modo::Hora));
        for t in ["TEXT", "INTEGER", "BOOLEAN", "REAL", "BLOB", ""] {
            assert_eq!(modo_do_tipo(t), None, "{}", t);
        }
    }

    #[test]
    fn texto_a_gravar_por_modo() {
        let dia = Some((2026, 3, 7));
        assert_eq!(formatar(2026, 3, 7), "2026-03-07");
        assert_eq!(montar_texto(Modo::Data, dia, (9, 5, 0), false).unwrap(), "2026-03-07");
        assert_eq!(
            montar_texto(Modo::DataHora, dia, (9, 5, 0), false).unwrap(),
            "2026-03-07 09:05"
        );
        assert_eq!(
            montar_texto(Modo::DataHora, dia, (9, 5, 7), true).unwrap(),
            "2026-03-07 09:05:07"
        );
        assert_eq!(montar_texto(Modo::Hora, None, (14, 30, 0), false).unwrap(), "14:30");
        assert_eq!(montar_texto(Modo::Hora, None, (14, 30, 15), true).unwrap(), "14:30:15");
        // sem dia escolhido não há o que gravar (exceto na Hora)
        assert_eq!(montar_texto(Modo::Data, None, (0, 0, 0), false), None);
        assert_eq!(montar_texto(Modo::DataHora, None, (0, 0, 0), false), None);
        // o que se grava passa sempre na validação do tipo
        for (modo, tipo) in [(Modo::Data, "DATE"), (Modo::DataHora, "DATETIME"), (Modo::Hora, "TIME")] {
            let t = montar_texto(modo, Some((2024, 2, 29)), (23, 59, 58), true).unwrap();
            assert!(validacao::validar(tipo, false, None, &t, "X").is_ok(), "{} {}", tipo, t);
        }
    }

    #[test]
    fn seletor_abre_com_o_valor_da_celula() {
        let c = Calendario::novo(0, 1, 2, Pos2::ZERO, "2026-03-07", Modo::Data);
        assert_eq!((c.ano, c.mes, c.sel), (2026, 3, Some((2026, 3, 7))));
        // Data/Hora: mês e hora vêm do valor
        let c = Calendario::novo(0, 1, 2, Pos2::ZERO, "19/11/2025 10:45", Modo::DataHora);
        assert_eq!((c.ano, c.mes, c.sel), (2025, 11, Some((2025, 11, 19))));
        assert_eq!((c.hora, c.minuto), (10, 45));
        assert_eq!(c.texto().unwrap(), "2025-11-19 10:45");
        // segundos só se o original os tinha
        let c = Calendario::novo(0, 1, 2, Pos2::ZERO, "2025-11-19 10:45:30", Modo::DataHora);
        assert_eq!(c.texto().unwrap(), "2025-11-19 10:45:30");
        // Hora: ignora datas
        let c = Calendario::novo(0, 1, 2, Pos2::ZERO, "08:15", Modo::Hora);
        assert_eq!((c.hora, c.minuto, c.sel), (8, 15, None));
        assert_eq!(c.texto().unwrap(), "08:15");
        // valor inválido: mês atual, sem dia, hora 00:00
        let c = Calendario::novo(0, 1, 2, Pos2::ZERO, "lixo", Modo::DataHora);
        assert_eq!((c.sel, c.hora, c.minuto), (None, 0, 0));
        assert_eq!((c.ano, c.mes), (c.agora.0, c.agora.1));
        assert!(c.texto().is_none());
    }

    #[test]
    fn data_e_hora_atuais_sao_validas() {
        let u = agora_utc();
        assert!(u.0 >= 2024 && (1..=12).contains(&u.1));
        assert!(u.2 >= 1 && u.2 <= dias_no_mes(u.0, u.1));
        assert!(u.3 < 24 && u.4 < 60 && u.5 < 60);
        let l = agora_local();
        assert!(l.0 >= 2024 && l.3 < 24 && l.4 < 60 && l.5 < 60);
    }

    #[test]
    fn interpreta_a_saida_do_comando_date() {
        assert_eq!(
            interpretar_data_local("2026-12-06 15:04:05\n"),
            Some((2026, 12, 6, 15, 4, 5))
        );
        assert_eq!(interpretar_data_local("2026-12-06"), None);
        assert_eq!(interpretar_data_local("lixo"), None);
        assert_eq!(interpretar_data_local("2026-13-06 10:00:00"), None);
    }

    #[test]
    fn icone_cabe_na_celula() {
        let cell = Rect::from_min_size(Pos2::new(100.0, 50.0), Vec2::new(90.0, 21.0));
        let i = icone_rect(cell);
        assert!(cell.contains_rect(i));
        assert!(i.right() <= cell.right());
    }
}
