//! Metadados dos campos: propriedades que o SQLite não guarda (legenda, formato,
//! regra de validação, máscara, ...). Ficam na tabela de sistema `_accsql_campos`,
//! dentro do próprio ficheiro `.accsql`, e só são criadas quando fazem falta.
//!
//! Uma base de dados sem esta tabela continua a funcionar: ler propriedades
//! devolve um mapa vazio e não cria nada.
//!
//! Remover o `allow(dead_code)` quando a Vista Estrutura passar a usar `PropCampo`.
#![allow(dead_code)]

use crate::db::{traduz, Database};
use rusqlite::params;
use std::collections::HashMap;

/// Tabela de sistema com as propriedades dos campos.
pub(crate) const TABELA_CAMPOS: &str = "_accsql_campos";
/// Prefixo reservado aos objetos de sistema (escondidos e protegidos).
pub(crate) const PREFIXO_SISTEMA: &str = "_accsql_";

const CRIAR_CAMPOS: &str = r#"
CREATE TABLE IF NOT EXISTS _accsql_campos (
    tabela          TEXT NOT NULL COLLATE NOCASE,
    campo           TEXT NOT NULL COLLATE NOCASE,
    tipo_logico     TEXT NOT NULL DEFAULT '',
    tamanho         INTEGER,
    formato         TEXT NOT NULL DEFAULT '',
    casas           INTEGER,
    mascara         TEXT NOT NULL DEFAULT '',
    legenda         TEXT NOT NULL DEFAULT '',
    descricao       TEXT NOT NULL DEFAULT '',
    regra           TEXT NOT NULL DEFAULT '',
    texto_regra     TEXT NOT NULL DEFAULT '',
    comprimento_zero INTEGER NOT NULL DEFAULT 0,
    alinhamento     TEXT NOT NULL DEFAULT '',
    pesquisa        TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (tabela, campo)
)"#;

/// `true` se o nome começa pelo prefixo reservado (não se pode usar em tabelas do utilizador).
pub(crate) fn nome_reservado(nome: &str) -> bool {
    nome.trim().to_lowercase().starts_with(PREFIXO_SISTEMA)
}

/// Propriedades de um campo que não existem no SQLite.
/// Obrigatório, valor por omissão, chave e índices continuam no próprio esquema.
#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct PropCampo {
    /// Tipo mostrado ao utilizador («Texto curto», «Moeda», ...); vazio = inferido do SQLite.
    pub(crate) tipo_logico: String,
    /// Número máximo de caracteres (texto) ou tamanho do número.
    pub(crate) tamanho: Option<i64>,
    /// Formato de apresentação (data longa, percentagem, maiúsculas, ...).
    pub(crate) formato: String,
    /// Casas decimais (vazio = automático).
    pub(crate) casas: Option<i64>,
    /// Máscara de entrada (por exemplo `000-000-000`).
    pub(crate) mascara: String,
    /// Nome apresentado no cabeçalho (vazio = nome do campo).
    pub(crate) legenda: String,
    pub(crate) descricao: String,
    /// Regra de validação (expressão) e mensagem a mostrar quando falha.
    pub(crate) regra: String,
    pub(crate) texto_regra: String,
    /// Aceita cadeia vazia em vez de NULL.
    pub(crate) comprimento_zero: bool,
    /// `""` (automático), `esquerda`, `centro` ou `direita`.
    pub(crate) alinhamento: String,
    /// Definição do campo de pesquisa (JSON); vazio = sem pesquisa.
    pub(crate) pesquisa: String,
}

/// Nome em português do tipo declarado no SQLite (para mostrar ao utilizador).
/// Tipos desconhecidos mostram-se tal como estão.
pub(crate) fn nome_do_tipo(tipo: &str) -> String {
    match tipo.trim().to_ascii_uppercase().as_str() {
        "TEXT" => "Texto".into(),
        "INTEGER" => "Número inteiro".into(),
        "REAL" => "Número decimal".into(),
        "NUMERIC" => "Número exato".into(),
        "DATE" => "Data".into(),
        "TIME" => "Hora".into(),
        "DATETIME" => "Data/Hora".into(),
        "BOOLEAN" => "Sim/Não".into(),
        "BLOB" => "Binário".into(),
        _ => tipo.trim().to_string(),
    }
}

/// Alinhamentos oferecidos: (valor guardado, texto mostrado).
pub(crate) const ALINHAMENTOS: [(&str, &str); 4] = [
    ("", "Automático"),
    ("esquerda", "Esquerda"),
    ("centro", "Centro"),
    ("direita", "Direita"),
];

impl PropCampo {
    /// `true` se nenhuma propriedade foi definida (não vale a pena guardar uma linha).
    pub(crate) fn vazio(&self) -> bool {
        *self == PropCampo::default()
    }

    /// Alinhamento como código para a folha de dados: 0 automático, 1 esquerda,
    /// 2 centro, 3 direita.
    pub(crate) fn alinhamento_codigo(&self) -> u8 {
        match self.alinhamento.as_str() {
            "esquerda" => 1,
            "centro" => 2,
            "direita" => 3,
            _ => 0,
        }
    }
}

impl Database {
    pub(crate) fn meta_existe(&self) -> Result<bool, String> {
        let n: i64 = self
            .conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [TABELA_CAMPOS],
                |r| r.get(0),
            )
            .map_err(traduz)?;
        Ok(n > 0)
    }

    /// Cria a tabela de metadados se ainda não existir.
    pub(crate) fn garantir_meta(&self) -> Result<(), String> {
        self.conn.execute_batch(CRIAR_CAMPOS).map_err(traduz)
    }

    /// Propriedades de todos os campos de uma tabela, indexadas pelo nome do campo
    /// em minúsculas. Não cria nada: sem metadados devolve um mapa vazio.
    pub(crate) fn props_tabela(&self, tabela: &str) -> Result<HashMap<String, PropCampo>, String> {
        let mut mapa = HashMap::new();
        if !self.meta_existe()? {
            return Ok(mapa);
        }
        let mut stmt = self
            .conn
            .prepare(
                "SELECT campo, tipo_logico, tamanho, formato, casas, mascara, legenda, \
                 descricao, regra, texto_regra, comprimento_zero, alinhamento, pesquisa \
                 FROM _accsql_campos WHERE tabela = ?1",
            )
            .map_err(traduz)?;
        let it = stmt
            .query_map([tabela], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    PropCampo {
                        tipo_logico: r.get(1)?,
                        tamanho: r.get(2)?,
                        formato: r.get(3)?,
                        casas: r.get(4)?,
                        mascara: r.get(5)?,
                        legenda: r.get(6)?,
                        descricao: r.get(7)?,
                        regra: r.get(8)?,
                        texto_regra: r.get(9)?,
                        comprimento_zero: r.get::<_, i64>(10)? != 0,
                        alinhamento: r.get(11)?,
                        pesquisa: r.get(12)?,
                    },
                ))
            })
            .map_err(traduz)?;
        for item in it {
            let (campo, p) = item.map_err(traduz)?;
            mapa.insert(campo.to_lowercase(), p);
        }
        Ok(mapa)
    }

    /// Propriedades de um só campo (as por omissão se não houver nenhuma guardada).
    pub(crate) fn props_campo(&self, tabela: &str, campo: &str) -> Result<PropCampo, String> {
        Ok(self
            .props_tabela(tabela)?
            .remove(&campo.to_lowercase())
            .unwrap_or_default())
    }

    /// Grava as propriedades de um campo. Propriedades todas vazias apagam a linha.
    pub(crate) fn gravar_props(
        &self,
        tabela: &str,
        campo: &str,
        p: &PropCampo,
    ) -> Result<(), String> {
        if p.vazio() {
            return self.meta_apagar_campo(tabela, campo);
        }
        self.garantir_meta()?;
        self.conn
            .execute(
                "INSERT OR REPLACE INTO _accsql_campos \
                 (tabela, campo, tipo_logico, tamanho, formato, casas, mascara, legenda, \
                  descricao, regra, texto_regra, comprimento_zero, alinhamento, pesquisa) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                params![
                    tabela,
                    campo,
                    p.tipo_logico,
                    p.tamanho,
                    p.formato,
                    p.casas,
                    p.mascara,
                    p.legenda,
                    p.descricao,
                    p.regra,
                    p.texto_regra,
                    p.comprimento_zero as i64,
                    p.alinhamento,
                    p.pesquisa
                ],
            )
            .map(|_| ())
            .map_err(traduz)
    }

    // ───────── Manutenção: acompanhar alterações à estrutura ─────────
    // São chamadas por `db.rs` depois de a operação principal ter corrido bem.
    // Sem tabela de metadados não fazem nada.

    pub(crate) fn meta_renomear_campo(
        &self,
        tabela: &str,
        de: &str,
        para: &str,
    ) -> Result<(), String> {
        if !self.meta_existe()? {
            return Ok(());
        }
        self.conn
            .execute(
                "UPDATE _accsql_campos SET campo = ?3 WHERE tabela = ?1 AND campo = ?2",
                params![tabela, de, para],
            )
            .map(|_| ())
            .map_err(traduz)
    }

    pub(crate) fn meta_apagar_campo(&self, tabela: &str, campo: &str) -> Result<(), String> {
        if !self.meta_existe()? {
            return Ok(());
        }
        self.conn
            .execute(
                "DELETE FROM _accsql_campos WHERE tabela = ?1 AND campo = ?2",
                params![tabela, campo],
            )
            .map(|_| ())
            .map_err(traduz)
    }

    pub(crate) fn meta_renomear_tabela(&self, de: &str, para: &str) -> Result<(), String> {
        if !self.meta_existe()? {
            return Ok(());
        }
        self.conn
            .execute(
                "UPDATE _accsql_campos SET tabela = ?2 WHERE tabela = ?1",
                params![de, para],
            )
            .map(|_| ())
            .map_err(traduz)
    }

    pub(crate) fn meta_apagar_tabela(&self, nome: &str) -> Result<(), String> {
        if !self.meta_existe()? {
            return Ok(());
        }
        self.conn
            .execute("DELETE FROM _accsql_campos WHERE tabela = ?1", [nome])
            .map(|_| ())
            .map_err(traduz)
    }

    pub(crate) fn meta_duplicar_tabela(&self, de: &str, para: &str) -> Result<(), String> {
        if !self.meta_existe()? {
            return Ok(());
        }
        self.conn
            .execute(
                "INSERT OR REPLACE INTO _accsql_campos \
                 (tabela, campo, tipo_logico, tamanho, formato, casas, mascara, legenda, \
                  descricao, regra, texto_regra, comprimento_zero, alinhamento, pesquisa) \
                 SELECT ?2, campo, tipo_logico, tamanho, formato, casas, mascara, legenda, \
                  descricao, regra, texto_regra, comprimento_zero, alinhamento, pesquisa \
                 FROM _accsql_campos WHERE tabela = ?1",
                params![de, para],
            )
            .map(|_| ())
            .map_err(traduz)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::db::Campo;

    fn bd() -> Database {
        let db = Database::em_memoria().unwrap();
        db.criar_tabela(
            "Clientes",
            &[
                Campo {
                    nome: "ID".into(),
                    tipo: "INTEGER".into(),
                    pk: true,
                    ..Default::default()
                },
                Campo {
                    nome: "Nome".into(),
                    tipo: "TEXT".into(),
                    ..Default::default()
                },
            ],
        )
        .unwrap();
        db
    }

    fn com_legenda(l: &str) -> PropCampo {
        PropCampo {
            legenda: l.into(),
            ..Default::default()
        }
    }

    #[test]
    fn ler_propriedades_nao_cria_a_tabela_de_sistema() {
        let db = bd();
        assert!(db.props_tabela("Clientes").unwrap().is_empty());
        assert!(db.props_campo("Clientes", "Nome").unwrap().vazio());
        assert!(!db.meta_existe().unwrap());
    }

    #[test]
    fn gravar_e_ler_propriedades() {
        let db = bd();
        let p = PropCampo {
            tipo_logico: "Texto curto".into(),
            tamanho: Some(50),
            formato: ">".into(),
            casas: Some(2),
            mascara: "000-000".into(),
            legenda: "Nome completo".into(),
            descricao: "Nome do cliente".into(),
            regra: "Len([Nome]) > 2".into(),
            texto_regra: "Nome demasiado curto".into(),
            comprimento_zero: true,
            alinhamento: "centro".into(),
            pesquisa: "{\"tipo\":\"lista\"}".into(),
        };
        db.gravar_props("Clientes", "Nome", &p).unwrap();
        assert_eq!(db.props_campo("Clientes", "Nome").unwrap(), p);
        // a pesquisa por nome ignora maiúsculas
        assert_eq!(db.props_campo("clientes", "NOME").unwrap(), p);
        // outros campos não são afetados
        assert!(db.props_campo("Clientes", "ID").unwrap().vazio());
    }

    #[test]
    fn gravar_substitui_e_propriedades_vazias_apagam() {
        let db = bd();
        db.gravar_props("Clientes", "Nome", &com_legenda("A")).unwrap();
        db.gravar_props("Clientes", "NOME", &com_legenda("B")).unwrap();
        let mapa = db.props_tabela("Clientes").unwrap();
        assert_eq!(mapa.len(), 1);
        assert_eq!(mapa["nome"].legenda, "B");
        db.gravar_props("Clientes", "Nome", &PropCampo::default())
            .unwrap();
        assert!(db.props_tabela("Clientes").unwrap().is_empty());
    }

    #[test]
    fn tabela_de_sistema_nao_aparece_na_lista_de_tabelas() {
        let db = bd();
        db.gravar_props("Clientes", "Nome", &com_legenda("X")).unwrap();
        assert!(db.meta_existe().unwrap());
        assert_eq!(db.list_tables().unwrap(), vec!["Clientes".to_string()]);
    }

    #[test]
    fn renomear_campo_acompanha_os_metadados() {
        let db = bd();
        db.gravar_props("Clientes", "Nome", &com_legenda("X")).unwrap();
        db.renomear_campo("Clientes", "Nome", "Designacao").unwrap();
        assert!(db.props_campo("Clientes", "Nome").unwrap().vazio());
        assert_eq!(db.props_campo("Clientes", "Designacao").unwrap().legenda, "X");
    }

    #[test]
    fn eliminar_campo_apaga_os_metadados() {
        let db = bd();
        db.gravar_props("Clientes", "Nome", &com_legenda("X")).unwrap();
        db.eliminar_campo("Clientes", "Nome").unwrap();
        assert!(db.props_tabela("Clientes").unwrap().is_empty());
    }

    #[test]
    fn renomear_tabela_acompanha_os_metadados() {
        let db = bd();
        db.gravar_props("Clientes", "Nome", &com_legenda("X")).unwrap();
        db.renomear_objeto(true, "Clientes", "Utentes").unwrap();
        assert!(db.props_tabela("Clientes").unwrap().is_empty());
        assert_eq!(db.props_campo("Utentes", "Nome").unwrap().legenda, "X");
    }

    #[test]
    fn eliminar_tabela_apaga_os_metadados() {
        let db = bd();
        db.gravar_props("Clientes", "Nome", &com_legenda("X")).unwrap();
        db.eliminar_objeto(true, "Clientes").unwrap();
        assert!(db.props_tabela("Clientes").unwrap().is_empty());

        let db = bd();
        db.gravar_props("Clientes", "Nome", &com_legenda("X")).unwrap();
        db.eliminar_tabela("Clientes").unwrap();
        assert!(db.props_tabela("Clientes").unwrap().is_empty());
    }

    #[test]
    fn duplicar_tabela_copia_os_metadados() {
        let db = bd();
        db.gravar_props("Clientes", "Nome", &com_legenda("X")).unwrap();
        db.duplicar_tabela("Clientes", "Clientes_copia").unwrap();
        assert_eq!(db.props_campo("Clientes", "Nome").unwrap().legenda, "X");
        assert_eq!(
            db.props_campo("Clientes_copia", "Nome").unwrap().legenda,
            "X"
        );
    }

    #[test]
    fn alterar_campo_mantem_os_metadados() {
        let db = bd();
        db.gravar_props("Clientes", "Nome", &com_legenda("X")).unwrap();
        let novo = Campo {
            nome: "Nome".into(),
            tipo: "TEXT".into(),
            obrigatorio: false,
            ..Default::default()
        };
        db.alterar_campo("Clientes", "Nome", &novo).unwrap();
        assert_eq!(db.props_campo("Clientes", "Nome").unwrap().legenda, "X");
    }

    #[test]
    fn alinhamento_tem_codigo_para_a_folha_de_dados() {
        let mut p = PropCampo::default();
        assert_eq!(p.alinhamento_codigo(), 0);
        for (valor, codigo) in [("esquerda", 1), ("centro", 2), ("direita", 3), ("xpto", 0)] {
            p.alinhamento = valor.into();
            assert_eq!(p.alinhamento_codigo(), codigo);
        }
        assert_eq!(ALINHAMENTOS[0].0, "");
    }

    #[test]
    fn dados_da_tabela_trazem_legenda_descricao_e_alinhamento() {
        let db = bd();
        db.gravar_props(
            "Clientes",
            "Nome",
            &PropCampo {
                legenda: "Nome completo".into(),
                descricao: "Como no cartão".into(),
                alinhamento: "direita".into(),
                ..Default::default()
            },
        )
        .unwrap();
        let d = db.load("Clientes", true).unwrap();
        let i = d.cols.iter().position(|c| c.0 == "Nome").unwrap();
        assert_eq!(d.legendas[i], "Nome completo");
        assert_eq!(d.descricoes[i], "Como no cartão");
        assert_eq!(d.alinhamentos[i], 3);
        let j = d.cols.iter().position(|c| c.0 == "ID").unwrap();
        assert_eq!(d.legendas[j], "");
        assert_eq!(d.alinhamentos[j], 0);
    }

    #[test]
    fn nomes_dos_tipos_em_portugues() {
        assert_eq!(nome_do_tipo("TEXT"), "Texto");
        assert_eq!(nome_do_tipo("boolean"), "Sim/Não");
        assert_eq!(nome_do_tipo(" DATETIME "), "Data/Hora");
        assert_eq!(nome_do_tipo("VARCHAR(50)"), "VARCHAR(50)");
        for t in crate::db::TIPOS {
            assert_ne!(nome_do_tipo(t), t, "{} sem nome em português", t);
        }
    }

    #[test]
    fn tamanho_maximo_chega_aos_dados_e_bloqueia_texto_longo() {
        let db = bd();
        db.gravar_props(
            "Clientes",
            "Nome",
            &PropCampo {
                tamanho: Some(4),
                ..Default::default()
            },
        )
        .unwrap();
        let d = db.load("Clientes", true).unwrap();
        let i = d.cols.iter().position(|c| c.0 == "Nome").unwrap();
        let j = d.cols.iter().position(|c| c.0 == "ID").unwrap();
        assert_eq!(d.tamanhos[i], Some(4));
        assert_eq!(d.tamanhos[j], None);
        let tipo = &d.tipos[i];
        assert!(crate::validacao::validar(tipo, false, d.tamanhos[i], "Ana", "Nome").is_ok());
        assert!(crate::validacao::validar(tipo, false, d.tamanhos[i], "Ana Maria", "Nome").is_err());
    }

    #[test]
    fn consultas_trazem_o_tipo_das_colunas_de_origem() {
        let db = bd();
        db.conn
            .execute_batch(
                "CREATE TABLE t (id INTEGER PRIMARY KEY, ok BOOLEAN, h TIME, nome TEXT);
                 CREATE VIEW v AS SELECT ok, h, nome FROM t;
                 INSERT INTO t (ok, h, nome) VALUES (1, '14:30', 'x');",
            )
            .unwrap();
        // consulta guardada
        let d = db.load("v", false).unwrap();
        assert_eq!(d.tipos, vec!["BOOLEAN", "TIME", "TEXT"]);
        // resultado de SQL: colunas diretas têm tipo, expressões não
        let r = db.executar("SELECT ok, h FROM t").unwrap();
        assert_eq!(r.dados.unwrap().tipos, vec!["BOOLEAN", "TIME"]);
        let r = db.executar("SELECT ok + 1 AS x FROM t").unwrap();
        assert_eq!(r.dados.unwrap().tipos, vec![""]);
    }

    #[test]
    fn tipo_hora_e_aceite_ao_criar_tabelas() {
        let db = Database::em_memoria().unwrap();
        db.criar_tabela(
            "Horarios",
            &[
                Campo {
                    nome: "ID".into(),
                    tipo: "INTEGER".into(),
                    pk: true,
                    ..Default::default()
                },
                Campo {
                    nome: "Entrada".into(),
                    tipo: "TIME".into(),
                    ..Default::default()
                },
            ],
        )
        .unwrap();
        let (campos, _) = db.info_tabela("Horarios").unwrap();
        assert!(campos.iter().any(|c| c.nome == "Entrada" && c.tipo == "TIME"));
    }

    #[test]
    fn nomes_reservados_sao_recusados() {
        assert!(nome_reservado("_accsql_campos"));
        assert!(nome_reservado("  _ACCSQL_x"));
        assert!(!nome_reservado("Clientes"));
        assert!(!nome_reservado("accsql"));
        let db = bd();
        let campo = Campo {
            nome: "a".into(),
            tipo: "TEXT".into(),
            ..Default::default()
        };
        assert!(db.criar_tabela("_accsql_teste", &[campo]).is_err());
        assert!(db.renomear_objeto(true, "Clientes", "_ACCSQL_x").is_err());
        assert!(db.duplicar_tabela("Clientes", "_accsql_copia").is_err());
    }
}
