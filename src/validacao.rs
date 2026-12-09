//! Validação dos valores introduzidos na folha de dados, antes de gravar.
//!
//! As restrições que o próprio SQLite aplica (`UNIQUE`, `CHECK`, chaves estrangeiras)
//! continuam a ser tratadas por ele; aqui valida-se o que o Access validaria antes
//! de enviar o valor para a base de dados: tipo, obrigatoriedade, tamanho e formato.

/// `true` se o tipo declarado guarda texto (`TEXT`, `VARCHAR(50)`, `CLOB`, ...).
pub(crate) fn tipo_e_texto(tipo: &str) -> bool {
    let t = tipo.trim().to_ascii_uppercase();
    t == "TEXT" || t.contains("CHAR") || t.contains("TEXT") || t.contains("CLOB")
}

/// `true` se o tipo declarado é Sim/Não (`BOOLEAN`, `BOOL`, `YESNO`).
pub(crate) fn tipo_e_booleano(tipo: &str) -> bool {
    matches!(
        tipo.trim().to_ascii_uppercase().as_str(),
        "BOOLEAN" | "BOOL" | "YESNO"
    )
}

/// Interpreta um valor Sim/Não já gravado. Vazio, NULL e valores desconhecidos
/// contam como «Não».
pub(crate) fn valor_booleano(v: &str) -> bool {
    matches!(
        v.trim().to_lowercase().as_str(),
        "1" | "s" | "sim" | "y" | "yes" | "t" | "true" | "verdadeiro"
    )
}

/// Valor a gravar ao alternar uma caixa de verificação: `"1"` ou `"0"`.
pub(crate) fn alternar_booleano(v: &str) -> &'static str {
    if valor_booleano(v) {
        "0"
    } else {
        "1"
    }
}

/// `true` se o tipo declarado é Data ou Data/Hora.
pub(crate) fn tipo_e_data(tipo: &str) -> bool {
    matches!(
        tipo.trim().to_ascii_uppercase().as_str(),
        "DATE" | "DATETIME" | "TIMESTAMP"
    )
}

/// `true` se o tipo declarado é Hora (`TIME`).
pub(crate) fn tipo_e_hora(tipo: &str) -> bool {
    tipo.trim().eq_ignore_ascii_case("TIME")
}

/// `true` se `s` é uma hora válida: `HH:MM` ou `HH:MM:SS` (com fração de segundos).
fn hora_ok(s: &str) -> bool {
    let p: Vec<&str> = s.trim().split(':').collect();
    if p.len() < 2 || p.len() > 3 {
        return false;
    }
    let (Ok(hh), Ok(mm)) = (p[0].parse::<u32>(), p[1].parse::<u32>()) else {
        return false;
    };
    let ss = match p.get(2) {
        Some(x) => match x.parse::<f64>() {
            Ok(v) => v,
            Err(_) => return false,
        },
        None => 0.0,
    };
    hh <= 23 && mm <= 59 && (0.0..60.0).contains(&ss)
}

/// Lê a hora (hora, minuto, segundo) de um valor Hora ou Data/Hora; os segundos são
/// opcionais. Devolve `None` se não houver hora válida.
pub(crate) fn ler_hora(s: &str) -> Option<(u32, u32, u32)> {
    let s = s.trim();
    let h = match s.find(|c| c == ' ' || c == 'T') {
        Some(i) => &s[i + 1..],
        None if s.contains(':') => s,
        None => return None,
    };
    if !hora_ok(h) {
        return None;
    }
    let p: Vec<&str> = h.trim().split(':').collect();
    let ss = match p.get(2) {
        Some(x) => x.parse::<f64>().ok()?.floor() as u32,
        None => 0,
    };
    Some((p[0].parse().ok()?, p[1].parse().ok()?, ss))
}

/// Lê a data (ano, mês, dia) de um valor Data ou Data/Hora; ignora a parte da hora.
/// Aceita `AAAA-MM-DD` e `DD/MM/AAAA`.
pub(crate) fn ler_data(s: &str) -> Option<(i32, u32, u32)> {
    let s = s.trim();
    let parte = s.split(|c| c == ' ' || c == 'T').next().unwrap_or(s);
    data(parte)
}

/// Valida `valor` para um campo com o tipo declarado `tipo`.
/// `tamanho` é o número máximo de caracteres (só conta nos campos de texto);
/// `nome` só entra nas mensagens de erro.
pub(crate) fn validar(
    tipo: &str,
    obrigatorio: bool,
    tamanho: Option<i64>,
    valor: &str,
    nome: &str,
) -> Result<(), String> {
    let erro = |m: String| format!("Campo «{}»: {}", nome, m);
    let v = valor.trim();
    if v.is_empty() {
        return if obrigatorio {
            Err(erro("é obrigatório e não pode ficar vazio".into()))
        } else {
            Ok(())
        };
    }
    if let Some(max) = tamanho {
        let n = valor.chars().count() as i64;
        if tipo_e_texto(tipo) && n > max {
            return Err(erro(format!(
                "o texto tem {} caracteres e o máximo permitido é {}",
                n, max
            )));
        }
    }
    match tipo.trim().to_ascii_uppercase().as_str() {
        "INTEGER" => v
            .parse::<i64>()
            .map(|_| ())
            .map_err(|_| erro(format!("«{}» não é um número inteiro válido", valor))),
        "REAL" | "FLOAT" | "DOUBLE" | "NUMERIC" | "DECIMAL" => v
            .replace(',', ".")
            .parse::<f64>()
            .map(|_| ())
            .map_err(|_| erro(format!("«{}» não é um número válido", valor))),
        "BOOLEAN" | "BOOL" | "YESNO" => {
            let b = v.to_lowercase();
            let aceites = [
                "0",
                "1",
                "s",
                "n",
                "sim",
                "não",
                "nao",
                "y",
                "yes",
                "no",
                "t",
                "true",
                "f",
                "false",
                "verdadeiro",
                "falso",
            ];
            if aceites.contains(&b.as_str()) {
                Ok(())
            } else {
                Err(erro(format!("«{}» não é um valor Sim/Não válido", valor)))
            }
        }
        "DATE" => data(v).map(|_| ()).ok_or_else(|| {
            erro(format!(
                "«{}» não é uma data válida (AAAA-MM-DD ou DD/MM/AAAA)",
                valor
            ))
        }),
        "TIME" => {
            if hora_ok(v) {
                Ok(())
            } else {
                Err(erro(format!(
                    "«{}» não é uma hora válida (HH:MM ou HH:MM:SS)",
                    valor
                )))
            }
        }
        "DATETIME" | "TIMESTAMP" => data_hora(v)
            .map(|_| ())
            .ok_or_else(|| erro(format!("«{}» não é uma data/hora válida", valor))),
        // TEXT, BLOB e tipos declarados personalizados: texto livre.
        _ => Ok(()),
    }
}

/// Aceita `AAAA-MM-DD` e `DD/MM/AAAA`. Devolve (ano, mês, dia).
fn data(s: &str) -> Option<(i32, u32, u32)> {
    let sep = if s.contains('-') {
        '-'
    } else if s.contains('/') {
        '/'
    } else {
        return None;
    };
    let p: Vec<&str> = s.split(sep).collect();
    if p.len() != 3 {
        return None;
    }
    let (a, m, d) = if sep == '-' {
        (
            p[0].parse::<i32>().ok()?,
            p[1].parse::<u32>().ok()?,
            p[2].parse::<u32>().ok()?,
        )
    } else {
        (
            p[2].parse::<i32>().ok()?,
            p[1].parse::<u32>().ok()?,
            p[0].parse::<u32>().ok()?,
        )
    };
    if a < 1 || !(1..=12).contains(&m) || d < 1 || d > dias_do_mes(a, m) {
        return None;
    }
    Some((a, m, d))
}

fn data_hora(s: &str) -> Option<()> {
    let (d, h) = if let Some(i) = s.find('T') {
        (&s[..i], &s[i + 1..])
    } else if let Some(i) = s.find(' ') {
        (&s[..i], &s[i + 1..])
    } else {
        return data(s).map(|_| ());
    };
    data(d)?;
    let p: Vec<&str> = h.split(':').collect();
    if p.is_empty() || p.len() > 3 {
        return None;
    }
    let hh = p[0].parse::<u32>().ok()?;
    let mm = match p.get(1) {
        Some(x) => x.parse::<u32>().ok()?,
        None => 0,
    };
    let ss = match p.get(2) {
        Some(x) => x.parse::<f64>().ok()?,
        None => 0.0,
    };
    if hh > 23 || mm > 59 || ss >= 60.0 {
        return None;
    }
    Some(())
}

fn dias_do_mes(a: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if a % 4 == 0 && (a % 100 != 0 || a % 400 == 0) => 29,
        2 => 28,
        _ => 0,
    }
}

#[cfg(test)]
mod testes {
    use super::{tipo_e_texto, validar as validar_com_tamanho};

    fn validar(tipo: &str, obrigatorio: bool, valor: &str, nome: &str) -> Result<(), String> {
        validar_com_tamanho(tipo, obrigatorio, None, valor, nome)
    }

    #[test]
    fn tamanho_maximo_do_texto() {
        let v = |t: &str, tam: Option<i64>, s: &str| validar_com_tamanho(t, false, tam, s, "Nome");
        assert!(v("TEXT", Some(5), "12345").is_ok());
        assert!(v("TEXT", Some(5), "123456").is_err());
        assert!(v("TEXT", None, "um texto muito comprido").is_ok());
        assert!(v("VARCHAR(50)", Some(3), "abcd").is_err());
        // conta caracteres e não bytes
        assert!(v("TEXT", Some(3), "ção").is_ok());
        assert!(v("TEXT", Some(2), "ção").is_err());
        // o limite não se aplica a campos que não são de texto
        assert!(v("INTEGER", Some(2), "12345").is_ok());
        // vazio continua a depender só da obrigatoriedade
        assert!(v("TEXT", Some(1), "").is_ok());
        let msg = v("TEXT", Some(2), "abc").unwrap_err();
        assert!(msg.contains("«Nome»") && msg.contains("3") && msg.contains("2"));
    }

    #[test]
    fn sim_nao_como_caixa_de_verificacao() {
        use super::{alternar_booleano, tipo_e_booleano, valor_booleano};
        for t in ["BOOLEAN", "bool", " YesNo "] {
            assert!(tipo_e_booleano(t), "{}", t);
        }
        for t in ["INTEGER", "TEXT", "BOOLEANO"] {
            assert!(!tipo_e_booleano(t), "{}", t);
        }
        for v in ["1", "S", "sim", "Sim", "y", "YES", "t", "true", "Verdadeiro", " 1 "] {
            assert!(valor_booleano(v), "{}", v);
        }
        for v in ["", "0", "n", "não", "nao", "no", "f", "false", "falso", "talvez", "2"] {
            assert!(!valor_booleano(v), "{}", v);
        }
        assert_eq!(alternar_booleano(""), "1");
        assert_eq!(alternar_booleano("0"), "1");
        assert_eq!(alternar_booleano("sim"), "0");
        assert_eq!(alternar_booleano("1"), "0");
        // o que se grava ao alternar passa sempre na validação do tipo Sim/Não
        for v in ["", "0", "1", "sim", "falso"] {
            assert!(validar_com_tamanho("BOOLEAN", true, None, alternar_booleano(v), "Ativo").is_ok());
        }
    }

    #[test]
    fn le_datas_com_ou_sem_hora() {
        use super::{ler_data, tipo_e_data};
        assert_eq!(ler_data("2026-11-19"), Some((2026, 11, 19)));
        assert_eq!(ler_data("19/11/2026"), Some((2026, 11, 19)));
        assert_eq!(ler_data("2026-11-19 14:30"), Some((2026, 11, 19)));
        assert_eq!(ler_data(" 2026-11-19T08:00 "), Some((2026, 11, 19)));
        assert_eq!(ler_data("2026-02-29"), None);
        assert_eq!(ler_data(""), None);
        assert_eq!(ler_data("abc"), None);
        for t in ["DATE", "datetime", " TIMESTAMP "] {
            assert!(tipo_e_data(t), "{}", t);
        }
        for t in ["TEXT", "INTEGER", "DATA"] {
            assert!(!tipo_e_data(t), "{}", t);
        }
    }

    #[test]
    fn horas() {
        use super::{ler_hora, tipo_e_hora};
        for v in ["14:30", "09:05", "0:00", "23:59:59", "12:00:30.5"] {
            assert!(validar("TIME", false, v, "Entrada").is_ok(), "{}", v);
        }
        for v in ["24:00", "12:60", "abc", "12", "14:30:60", "14:", ":30", "2026-11-19 14:30", "-1:00"] {
            assert!(validar("TIME", false, v, "Entrada").is_err(), "{}", v);
        }
        assert!(validar("TIME", false, "", "Entrada").is_ok());
        assert!(validar("TIME", true, "", "Entrada").is_err());
        assert!(tipo_e_hora(" time "));
        assert!(!tipo_e_hora("DATETIME"));
        // leitura da hora de um valor
        assert_eq!(ler_hora("14:30"), Some((14, 30, 0)));
        assert_eq!(ler_hora("2026-11-19 14:30:15"), Some((14, 30, 15)));
        assert_eq!(ler_hora("2026-11-19T08:05"), Some((8, 5, 0)));
        assert_eq!(ler_hora("14:30:15.7"), Some((14, 30, 15)));
        assert_eq!(ler_hora("2026-11-19"), None);
        assert_eq!(ler_hora("25:00"), None);
        assert_eq!(ler_hora(""), None);
        assert_eq!(ler_hora("lixo"), None);
    }

    #[test]
    fn reconhece_tipos_de_texto() {
        for t in ["TEXT", "text", "VARCHAR(20)", "NVARCHAR", "CLOB", " TEXT "] {
            assert!(tipo_e_texto(t), "{}", t);
        }
        for t in ["INTEGER", "REAL", "DATE", "BOOLEAN", "BLOB"] {
            assert!(!tipo_e_texto(t), "{}", t);
        }
    }

    #[test]
    fn texto_e_obrigatoriedade() {
        assert!(validar("TEXT", false, "", "Nome").is_ok());
        assert!(validar("TEXT", true, "", "Nome").is_err());
        assert!(validar("TEXT", false, "   ", "Nome").is_ok());
        assert!(validar("TEXT", true, "   ", "Nome").is_err());
        assert!(validar("TEXT", false, "Hugo", "Nome").is_ok());
    }

    #[test]
    fn numeros() {
        assert!(validar("INTEGER", false, "42", "ID").is_ok());
        assert!(validar("INTEGER", false, "-7", "ID").is_ok());
        assert!(validar("INTEGER", false, "1,5", "ID").is_err());
        assert!(validar("REAL", false, "1.5", "Preço").is_ok());
        assert!(validar("REAL", false, "1,5", "Preço").is_ok());
        assert!(validar("NUMERIC", false, "abc", "Preço").is_err());
    }

    #[test]
    fn sim_nao() {
        for v in ["0", "1", "sim", "NÃO", "true", "falso", "y"] {
            assert!(
                validar("BOOLEAN", false, v, "Ativo").is_ok(),
                "valor: {}",
                v
            );
        }
        assert!(validar("BOOLEAN", false, "talvez", "Ativo").is_err());
    }

    #[test]
    fn datas() {
        assert!(validar("DATE", false, "2026-11-19", "Nascimento").is_ok());
        assert!(validar("DATE", false, "19/11/2026", "Nascimento").is_ok());
        assert!(validar("DATE", false, "2024-02-29", "Nascimento").is_ok());
        assert!(validar("DATE", false, "2026-02-29", "Nascimento").is_err());
        assert!(validar("DATE", false, "31/04/2026", "Nascimento").is_err());
        assert!(validar("DATE", false, "19-11", "Nascimento").is_err());
        assert!(validar("DATETIME", false, "2026-11-19 14:30", "Quando").is_ok());
        assert!(validar("DATETIME", false, "2026-11-19T25:00", "Quando").is_err());
    }

    #[test]
    fn tipos_personalizados_aceitam_texto() {
        assert!(validar("VARCHAR(50)", false, "abc", "Código").is_ok());
        assert!(validar("BLOB", false, "abc", "Ficheiro").is_ok());
    }
}
