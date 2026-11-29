//! Parser SQL -> QBE. Converte uma instrução SELECT (no dialecto gerado pelo QBE)
//! numa estrutura `ParsedQbe`, para que uma consulta guardada possa ser aberta
//! na Vista Estrutura (QBE). Apenas SELECT é suportado; outras instruções
//! devolvem erro. A conversão é feita por melhor esforço: tabelas, joins,
//! campos mostrados, aliases, ordenação, agrupamento e critérios simples.

use crate::db::Database;
use crate::qbe::{
    GridRow, GroupBy, JoinType, ParsedQbe, QbeField, QbeJoin, QbeTable, SortOrder,
};
use eframe::egui::{Pos2, Rect, Vec2};

#[derive(Debug, Clone)]
enum Tok {
    Word(String),
    Quoted(String),
    Str(String),
    Num(String),
    Op(String),
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<Tok> {
        if self.pos < self.toks.len() {
            let t = self.toks[self.pos].clone();
            self.pos += 1;
            Some(t)
        } else {
            None
        }
    }
    fn is_kw(&self, kw: &str) -> bool {
        match self.peek() {
            Some(Tok::Word(w)) => w.eq_ignore_ascii_case(kw),
            _ => false,
        }
    }
    fn consume_kw(&mut self, kw: &str) -> bool {
        if self.is_kw(kw) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn expect_kw(&mut self, kw: &str) -> Result<(), String> {
        if self.consume_kw(kw) {
            Ok(())
        } else {
            Err(format!("Esperado «{}»", kw))
        }
    }
    fn is_op(&self, op: &str) -> bool {
        match self.peek() {
            Some(Tok::Op(o)) => o == op,
            _ => false,
        }
    }
    fn consume_op(&mut self, op: &str) -> bool {
        if self.is_op(op) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn expect_op(&mut self, op: &str) -> Result<(), String> {
        if self.consume_op(op) {
            Ok(())
        } else {
            Err(format!("Esperado «{}»", op))
        }
    }
    fn tok_text(&self) -> Option<String> {
        match self.peek() {
            Some(Tok::Word(w)) => Some(w.clone()),
            Some(Tok::Quoted(q)) => Some(q.clone()),
            Some(Tok::Str(s)) => Some(s.clone()),
            Some(Tok::Num(n)) => Some(n.clone()),
            Some(Tok::Op(o)) => Some(o.clone()),
            None => None,
        }
    }
}

fn tokenize(sql: &str) -> Result<Vec<Tok>, String> {
    let mut toks = Vec::new();
    let bytes = sql.as_bytes();
    let mut i = 0;
    let n = bytes.len();
    while i < n {
        let c = bytes[i] as char;
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '"' {
            // quoted identifier
            i += 1;
            let mut s = String::new();
            while i < n {
                let ch = bytes[i] as char;
                if ch == '"' {
                    if i + 1 < n && bytes[i + 1] as char == '"' {
                        s.push('"');
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                s.push(ch);
                i += 1;
            }
            toks.push(Tok::Quoted(s));
        } else if c == '\'' {
            i += 1;
            let mut s = String::new();
            s.push('\'');
            while i < n {
                let ch = bytes[i] as char;
                s.push(ch);
                i += 1;
                if ch == '\'' {
                    if i < n && bytes[i] as char == '\'' {
                        s.push('\'');
                        i += 1;
                        continue;
                    }
                    break;
                }
            }
            toks.push(Tok::Str(s));
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < n {
                let ch = bytes[i] as char;
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    i += 1;
                } else {
                    break;
                }
            }
            toks.push(Tok::Word(sql[start..i].to_string()));
        } else if c.is_ascii_digit() || c == '.' {
            if c == '.' && !(i + 1 < n && (bytes[i + 1] as char).is_ascii_digit())
                && (i == 0 || !(bytes[i - 1] as char).is_ascii_digit())
            {
                toks.push(Tok::Op(".".to_string()));
                i += 1;
            } else {
                let start = i;
                let mut has_dot = false;
                while i < n {
                    let ch = bytes[i] as char;
                    if ch.is_ascii_digit() {
                        i += 1;
                    } else if ch == '.' && !has_dot {
                        has_dot = true;
                        i += 1;
                    } else {
                        break;
                    }
                }
                toks.push(Tok::Num(sql[start..i].to_string()));
            }
        } else {
            // operators
            let two = if i + 1 < n { &sql[i..i + 2] } else { "" };
            if two == ">=" || two == "<=" || two == "<>" || two == "!=" {
                toks.push(Tok::Op(two.to_string()));
                i += 2;
            } else if c == '=' || c == '>' || c == '<' {
                toks.push(Tok::Op(c.to_string()));
                i += 1;
            } else if c == '(' || c == ')' || c == ',' || c == ';' || c == '*' {
                toks.push(Tok::Op(c.to_string()));
                i += 1;
            } else {
                return Err(format!("Carácter inesperado: {}", c));
            }
        }
    }
    Ok(toks)
}

#[derive(Debug, Clone)]
struct SelItem {
    agg: Option<String>, // SUM, AVG, MIN, MAX, COUNT
    table: String,       // alias (pode ser vazio)
    field: String,
    alias: String,
}

fn parse_field_ref(p: &mut Parser) -> Result<(String, String), String> {
    // returns (table_alias, field)
    let first = match p.next() {
        Some(Tok::Quoted(s)) => s,
        Some(Tok::Word(w)) => w,
        Some(Tok::Op(o)) if o == "*" => "*".to_string(),
        _ => return Err("Esperado nome de campo".into()),
    };
    if p.is_op(".") {
        p.pos += 1;
        let second = match p.next() {
            Some(Tok::Quoted(s)) => s,
            Some(Tok::Word(w)) => w,
            _ => return Err("Esperado nome de campo após «.»".into()),
        };
        Ok((first, second))
    } else {
        Ok((String::new(), first))
    }
}

fn parse_value(p: &mut Parser) -> Result<String, String> {
    match p.peek().cloned() {
        Some(Tok::Str(s)) => { p.pos += 1; Ok(s) }
        Some(Tok::Num(n)) => { p.pos += 1; Ok(n) }
        Some(Tok::Quoted(q)) => { p.pos += 1; Ok(format!("\"{}\"", q)) }
        Some(Tok::Word(w)) => { p.pos += 1; Ok(w) }
        Some(Tok::Op(o)) if o == "(" => {
            let mut depth = 0i32;
            let mut parts: Vec<String> = Vec::new();
            while let Some(t) = p.peek().cloned() {
                p.pos += 1;
                match t {
                    Tok::Op(o) if o == "(" => { depth += 1; parts.push("(".to_string()); }
                    Tok::Op(o) if o == ")" => {
                        depth -= 1;
                        parts.push(")".to_string());
                        if depth == 0 { break; }
                    }
                    Tok::Str(s) => parts.push(s),
                    Tok::Num(n) => parts.push(n),
                    Tok::Quoted(q) => parts.push(format!("\"{}\"", q)),
                    Tok::Word(w) => parts.push(w),
                    Tok::Op(o) => parts.push(o),
                }
            }
            Ok(parts.join(" "))
        }
        _ => Err("Esperado valor".into()),
    }
}

fn parse_table_ref(p: &mut Parser) -> Result<(String, String), String> {
    // returns (table_name, alias)
    let name = match p.next() {
        Some(Tok::Quoted(s)) => s,
        Some(Tok::Word(w)) => w,
        _ => return Err("Esperado nome de tabela".into()),
    };
    // optional alias
    let alias = if p.is_kw("AS") {
        p.pos += 1;
        match p.next() {
            Some(Tok::Quoted(s)) => s,
            Some(Tok::Word(w)) => w,
            _ => return Err("Alias inválido".into()),
        }
    } else if matches!(p.peek(), Some(Tok::Quoted(_)) | Some(Tok::Word(_))) && !p.is_kw("ON") && !p.is_kw("INNER") && !p.is_kw("LEFT") && !p.is_kw("RIGHT") && !p.is_kw("JOIN") && !p.is_kw("WHERE") && !p.is_kw("GROUP") && !p.is_kw("ORDER") && !p.is_op(",") && !p.is_op(";") {
        // implicit alias
        match p.next() {
            Some(Tok::Quoted(s)) => s,
            Some(Tok::Word(w)) => w,
            _ => name.clone(),
        }
    } else {
        name.clone()
    };
    Ok((name, alias))
}

fn parse_condition(p: &mut Parser) -> Result<(String, String, String), String> {
    let (t, f) = parse_field_ref(p)?;
    // IS [NOT] NULL
    if p.consume_kw("IS") {
        if p.consume_kw("NOT") {
            p.expect_kw("NULL")?;
            return Ok((t, f, "Is Not Null".to_string()));
        }
        p.expect_kw("NULL")?;
        return Ok((t, f, "Is Null".to_string()));
    }
    if p.consume_kw("BETWEEN") {
        let a = parse_value(p)?;
        p.expect_kw("AND")?;
        let b = parse_value(p)?;
        return Ok((t, f, format!("Between {} And {}", a, b)));
    }
    if p.consume_kw("IN") {
        p.expect_op("(")?;
        // read until matching close paren
        let mut depth = 1;
        let mut parts = Vec::new();
        while depth > 0 {
            match p.next() {
                Some(Tok::Op(o)) if o == "(" => { depth += 1; parts.push("(".to_string()); }
                Some(Tok::Op(o)) if o == ")" => {
                    depth -= 1;
                    if depth == 0 { break; }
                    parts.push(")".to_string());
                }
                Some(Tok::Str(s)) => parts.push(s),
                Some(Tok::Num(n)) => parts.push(n),
                Some(Tok::Quoted(q)) => parts.push(format!("\"{}\"", q)),
                Some(Tok::Word(w)) => parts.push(w),
                Some(Tok::Op(o)) => parts.push(o),
                None => return Err("Fim inesperado em IN(...)".into()),
            }
        }
        let inner = parts.join(" ");
        let inner = inner.replace(" , ", ",").replace(", ", ",").replace(" ,", ",");
        return Ok((t, f, format!("In({})", inner.trim())));
    }
    if p.consume_kw("LIKE") {
        let v = parse_value(p)?;
        return Ok((t, f, format!("Like {}", v)));
    }
    // comparison op
    let op = if p.is_op(">=") || p.is_op("<=") || p.is_op("<>") || p.is_op("!=") || p.is_op("=") || p.is_op(">") || p.is_op("<") {
        let o = p.tok_text().unwrap();
        p.pos += 1;
        if o == "!=" { "<>".to_string() } else { o }
    } else {
        return Err("Operador de comparação esperado".into());
    };
    let v = parse_value(p)?;
    Ok((t, f, format!("{} {}", op, v)))
}

pub(crate) fn parse_sql_to_qbe(sql: &str, db: &Database) -> Result<ParsedQbe, String> {
    let toks = tokenize(sql)?;
    let mut p = Parser { toks, pos: 0 };

    // SELECT
    if !p.consume_kw("SELECT") {
        return Err("Apenas instruções SELECT são suportadas".into());
    }
    // select list
    let mut select_items: Vec<SelItem> = Vec::new();
    loop {
        if p.is_kw("FROM") { break; }
        // optional aggregate
        let mut agg: Option<String> = None;
        let upper_peek = match p.peek() {
            Some(Tok::Word(w)) => w.to_uppercase(),
            _ => String::new(),
        };
        if upper_peek == "SUM" || upper_peek == "AVG" || upper_peek == "MIN"
            || upper_peek == "MAX" || upper_peek == "COUNT" {
            agg = Some(upper_peek);
            p.pos += 1;
            p.expect_op("(")?;
        }
        let (table, field) = parse_field_ref(&mut p)?;
        if agg.is_some() {
            p.expect_op(")")?;
        }
        // optional alias
        let mut alias = String::new();
        if p.consume_kw("AS") {
            match p.next() {
                Some(Tok::Quoted(s)) | Some(Tok::Word(s)) => alias = s,
                _ => return Err("Alias inválido".into()),
            }
        }
        select_items.push(SelItem { agg, table, field, alias });
        if p.consume_op(",") {
            continue;
        } else {
            break;
        }
    }

    p.expect_kw("FROM")?;
    let (first_name, first_alias) = parse_table_ref(&mut p)?;
    let mut tables: Vec<(String, String)> = vec![(first_name, first_alias)];

    let mut joins: Vec<QbeJoin> = Vec::new();
    loop {
        let mut jtype = JoinType::Inner;
        let mut found = false;
        if p.consume_kw("INNER") { jtype = JoinType::Inner; found = true; }
        else if p.consume_kw("LEFT") { jtype = JoinType::Left; p.consume_kw("OUTER"); found = true; }
        else if p.consume_kw("RIGHT") { jtype = JoinType::Right; p.consume_kw("OUTER"); found = true; }
        if p.consume_kw("JOIN") { found = true; }
        if !found { break; }
        let (jtname, jalias) = parse_table_ref(&mut p)?;
        tables.push((jtname, jalias));
        p.expect_kw("ON")?;
        let (lt, lf) = parse_field_ref(&mut p)?;
        p.expect_op("=")?;
        let (rt, rf) = parse_field_ref(&mut p)?;
        joins.push(QbeJoin {
            left_table: lt,
            left_field: lf,
            right_table: rt,
            right_field: rf,
            join_type: jtype,
        });
    }

    // WHERE
    let mut where_conditions: Vec<(String, String, String, bool)> = Vec::new();
    if p.consume_kw("WHERE") {
        let first = parse_condition(&mut p)?;
        where_conditions.push((first.0, first.1, first.2, false));
        loop {
            if p.consume_kw("AND") {
                let c = parse_condition(&mut p)?;
                where_conditions.push((c.0, c.1, c.2, false));
            } else if p.consume_kw("OR") {
                let c = parse_condition(&mut p)?;
                where_conditions.push((c.0, c.1, c.2, true));
            } else {
                break;
            }
        }
    }

    // GROUP BY
    let mut group_fields: Vec<(String, String)> = Vec::new();
    if p.consume_kw("GROUP") {
        p.expect_kw("BY")?;
        loop {
            let (t, f) = parse_field_ref(&mut p)?;
            group_fields.push((t, f));
            if p.consume_op(",") { continue; } else { break; }
        }
    }

    // ORDER BY
    let mut order_items: Vec<(String, String, SortOrder)> = Vec::new();
    if p.consume_kw("ORDER") {
        p.expect_kw("BY")?;
        loop {
            let (t, f) = parse_field_ref(&mut p)?;
            let mut dir = SortOrder::Asc;
            if p.consume_kw("ASC") { dir = SortOrder::Asc; }
            else if p.consume_kw("DESC") { dir = SortOrder::Desc; }
            order_items.push((t, f, dir));
            if p.consume_op(",") { continue; } else { break; }
        }
    }
    let _ = p.consume_op(";");

    // Build tables (with fields from db)
    let mut qtables = Vec::new();
    for (_i, (tname, talias)) in tables.iter().enumerate() {
        let (campos, _) = db.info_tabela(tname).map_err(|e| e)?;
        let fields: Vec<QbeField> = campos
            .into_iter()
            .map(|c| QbeField {
                name: c.nome,
                tipo: c.tipo,
                table_alias: talias.clone(),
                grid_row: None,
            })
            .collect();
        // Rect provisório (posição zero): será posicionado na vista com base em area_origin.
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::ZERO);
        qtables.push(QbeTable {
            name: tname.clone(),
            alias: talias.clone(),
            rect,
            fields,
            expanded: true,
        });
    }

    let mut max_id = 0usize;
    for (_, a) in &tables {
        if let Some(n) = a.strip_prefix('t').and_then(|s| s.parse::<usize>().ok()) {
            if n > max_id { max_id = n; }
        }
    }
    let next_alias_id = if max_id == 0 { tables.len() + 1 } else { max_id + 1 };

    let has_agg = select_items.iter().any(|s| s.agg.is_some());

    // Build grid rows from select list
    let mut grid: Vec<GridRow> = Vec::new();
    for item in &select_items {
        let group_by = match item.agg.as_deref() {
            Some("SUM") => GroupBy::Sum,
            Some("AVG") => GroupBy::Avg,
            Some("MIN") => GroupBy::Min,
            Some("MAX") => GroupBy::Max,
            Some("COUNT") => GroupBy::Count,
            _ => GroupBy::None,
        };
        let mut gb = group_by;
        // if this field appears in GROUP BY list and there's an aggregate, mark GroupBy
        if gb == GroupBy::None
            && has_agg
            && group_fields.iter().any(|(t, f)| {
                (t.is_empty() || t == &item.table) && f == &item.field
            })
        {
            gb = GroupBy::GroupBy;
        }
        let sort = order_items
            .iter()
            .find(|(t, f, _)| (t.is_empty() || t == &item.table) && f == &item.field)
            .map(|x| x.2)
            .unwrap_or(SortOrder::None);
        grid.push(GridRow {
            field: item.field.clone(),
            table: item.table.clone(),
            alias: item.alias.clone(),
            sort,
            show: true,
            criteria: String::new(),
            or: Vec::new(),
            or_text: String::new(),
            group_by: gb,
        });
    }

    // WHERE conditions -> grid rows
    for (t, f, crit, is_or) in &where_conditions {
        if let Some(row) = grid.iter_mut().find(|r| r.table == *t && r.field == *f) {
            if row.criteria.is_empty() {
                row.criteria = crit.clone();
            } else if *is_or {
                row.or.push(crit.clone());
            } else {
                grid.push(GridRow {
                    field: f.clone(),
                    table: t.clone(),
                    alias: String::new(),
                    sort: SortOrder::None,
                    show: false,
                    criteria: crit.clone(),
                    or: Vec::new(),
                    or_text: String::new(),
                    group_by: GroupBy::Where,
                });
            }
        } else {
            grid.push(GridRow {
                field: f.clone(),
                table: t.clone(),
                alias: String::new(),
                sort: SortOrder::None,
                show: false,
                criteria: crit.clone(),
                or: Vec::new(),
                or_text: String::new(),
                group_by: GroupBy::Where,
            });
        }
    }
    for r in &mut grid {
        if r.or_text.is_empty() && !r.or.is_empty() {
            r.or_text = r.or.join("; ");
        }
    }

    Ok(ParsedQbe {
        tables: qtables,
        joins,
        grid,
        next_alias_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    fn db_teste() -> Database {
        let db = Database::em_memoria().unwrap();
        db.criar_tabela("Clientes", &[
            crate::db::Campo { nome: "ID".into(), tipo: "INTEGER".into(), pk: true, ..Default::default() },
            crate::db::Campo { nome: "Nome".into(), tipo: "TEXT".into(), ..Default::default() },
        ]).unwrap();
        db.criar_tabela("Encomendas", &[
            crate::db::Campo { nome: "ID".into(), tipo: "INTEGER".into(), pk: true, ..Default::default() },
            crate::db::Campo { nome: "ClienteID".into(), tipo: "INTEGER".into(), ..Default::default() },
            crate::db::Campo { nome: "Total".into(), tipo: "REAL".into(), ..Default::default() },
        ]).unwrap();
        db
    }

    #[test]
    fn parse_user1() {
        let db = Database::em_memoria().unwrap();
        db.criar_tabela("Clientes", &[crate::db::Campo{nome:"ID".into(),tipo:"INTEGER".into(),pk:true,..Default::default()},crate::db::Campo{nome:"Nome".into(),tipo:"TEXT".into(),..Default::default()}]).unwrap();
        db.criar_tabela("ItensEncomenda", &[crate::db::Campo{nome:"EncomendaID".into(),tipo:"INTEGER".into(),..Default::default()},crate::db::Campo{nome:"ProdutoID".into(),tipo:"INTEGER".into(),..Default::default()},crate::db::Campo{nome:"Quantidade".into(),tipo:"REAL".into(),..Default::default()}]).unwrap();
        db.criar_tabela("Encomendas", &[crate::db::Campo{nome:"ID".into(),tipo:"INTEGER".into(),pk:true,..Default::default()},crate::db::Campo{nome:"Data".into(),tipo:"TEXT".into(),..Default::default()},crate::db::Campo{nome:"ClienteID".into(),tipo:"INTEGER".into(),..Default::default()}]).unwrap();
        db.criar_tabela("Produtos", &[crate::db::Campo{nome:"ID".into(),tipo:"INTEGER".into(),pk:true,..Default::default()},crate::db::Campo{nome:"Nome".into(),tipo:"TEXT".into(),..Default::default()}]).unwrap();
        let sql = r#"SELECT "t1"."Nome", "t2"."Data", "t3"."ProdutoID", "t3"."Quantidade", "t4"."Nome" FROM "ItensEncomenda" "t3" INNER JOIN "Clientes" "t1" ON "t2"."ClienteID" = "t1"."ID" INNER JOIN "Encomendas" "t2" ON "t3"."EncomendaID" = "t2"."ID" INNER JOIN "Produtos" "t4" ON "t3"."ProdutoID" = "t4"."ID""#;
        let r = parse_sql_to_qbe(sql, &db);
        match &r { Ok(p) => println!("OK tables={} joins={} grid={}", p.tables.len(), p.joins.len(), p.grid.len()), Err(e) => println!("ERR: {}", e) }
        assert!(r.is_ok());

        // Teste
        let sql2 = r#"SELECT "t3"."Nome", "t4"."Data" FROM "Encomendas" "t4" INNER JOIN "Clientes" "t3" ON "t4"."ClienteID" = "t3"."ID""#;
        let r2 = parse_sql_to_qbe(sql2, &db);
        match &r2 { Ok(p) => println!("OK2 tables={} joins={} grid={}", p.tables.len(), p.joins.len(), p.grid.len()), Err(e) => println!("ERR2: {}", e) }
        assert!(r2.is_ok());
    }

    #[test]
    fn parse_basico() {
        let db = db_teste();
        let sql = "SELECT \"t1\".\"Nome\", \"t2\".\"Total\" FROM \"Clientes\" \"t1\" INNER JOIN \"Encomendas\" \"t2\" ON \"t1\".\"ID\" = \"t2\".\"ClienteID\" WHERE \"t2\".\"Total\" > 10 ORDER BY \"t2\".\"Total\" DESC;";
        let parsed = parse_sql_to_qbe(sql, &db).unwrap();
        assert_eq!(parsed.tables.len(), 2);
        assert_eq!(parsed.tables[0].name, "Clientes");
        assert_eq!(parsed.tables[0].alias, "t1");
        assert_eq!(parsed.tables[1].name, "Encomendas");
        assert_eq!(parsed.joins.len(), 1);
        assert_eq!(parsed.joins[0].left_table, "t1");
        assert_eq!(parsed.joins[0].left_field, "ID");
        assert_eq!(parsed.joins[0].right_table, "t2");
        assert_eq!(parsed.joins[0].right_field, "ClienteID");
        assert_eq!(parsed.grid.len(), 2); // Total row absorbs the WHERE criterion
        let shown: Vec<&GridRow> = parsed.grid.iter().filter(|r| r.show).collect();
        assert_eq!(shown.len(), 2);
        assert_eq!(shown[0].field, "Nome");
        assert_eq!(shown[0].table, "t1");
        assert_eq!(shown[1].field, "Total");
        assert_eq!(shown[1].table, "t2");
        assert_eq!(shown[1].criteria, "> 10");
        // order by
        assert_eq!(shown[1].sort, SortOrder::Desc);
    }

    #[test]
    fn parse_agregados() {
        let db = db_teste();
        let sql = "SELECT \"t1\".\"Nome\", SUM(\"t2\".\"Total\") AS \"Soma\" FROM \"Clientes\" \"t1\" INNER JOIN \"Encomendas\" \"t2\" ON \"t1\".\"ID\" = \"t2\".\"ClienteID\" GROUP BY \"t1\".\"Nome\" ORDER BY \"Soma\" ASC;";
        let parsed = parse_sql_to_qbe(sql, &db).unwrap();
        assert_eq!(parsed.grid.len(), 2);
        let soma = parsed.grid.iter().find(|r| r.field == "Total").unwrap();
        assert_eq!(soma.group_by, GroupBy::Sum);
        assert_eq!(soma.alias, "Soma");
        let nome = parsed.grid.iter().find(|r| r.field == "Nome").unwrap();
        assert_eq!(nome.group_by, GroupBy::GroupBy);
    }

    #[test]
    fn parse_is_null_between_in_like() {
        let db = db_teste();
        let sql = "SELECT \"t1\".\"Nome\" FROM \"Clientes\" \"t1\" WHERE \"t1\".\"Nome\" IS NULL AND \"t1\".\"ID\" BETWEEN 1 And 5 AND \"t1\".\"Nome\" IN ('a', 'b') AND \"t1\".\"Nome\" LIKE 'Jo%';";
        let parsed = parse_sql_to_qbe(sql, &db).unwrap();
        // 4 conditions, but Nome appears 3 times -> shown? Actually only shown field Nome one row with criteria first; others new rows
        let nome_rows: Vec<&GridRow> = parsed.grid.iter().filter(|r| r.field == "Nome").collect();
        assert!(nome_rows.len() >= 1);
        // criteria contains Is Null somewhere
        let crits: Vec<&str> = parsed.grid.iter().map(|r| r.criteria.as_str()).collect();
        assert!(crits.iter().any(|c| *c == "Is Null"), "{:?}", crits);
    }
}
