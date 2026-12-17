//! Fixtures partilhadas pelos testes funcionais.

use crate::{
    db::{Campo, Database},
    estado::AccessApp,
};

fn campo(nome: &str, tipo: &str, pk: bool) -> Campo {
    Campo {
        nome: nome.into(),
        tipo: tipo.into(),
        pk,
        ..Default::default()
    }
}

pub(crate) fn bd_teste() -> Database {
    let db = Database::em_memoria().expect("base de dados de teste");
    db.criar_tabela(
        "pessoas",
        &[
            campo("id", "INTEGER", true),
            campo("nome", "TEXT", false),
            campo("idade", "INTEGER", false),
            campo("cidade", "TEXT", false),
        ],
    )
    .expect("criar pessoas");
    db.criar_tabela(
        "produtos",
        &[campo("id", "INTEGER", true), campo("nome", "TEXT", false)],
    )
    .expect("criar produtos");
    db.criar_tabela(
        "encomendas",
        &[
            campo("id", "INTEGER", true),
            campo("pessoa_id", "INTEGER", false),
            campo("valor", "REAL", false),
        ],
    )
    .expect("criar encomendas");
    db.criar_tabela(
        "pessoas_produtos",
        &[
            campo("pessoa_id", "INTEGER", true),
            campo("produto_id", "INTEGER", true),
        ],
    )
    .expect("criar pessoas_produtos");
    db.executar("INSERT INTO pessoas (id, nome, idade, cidade) VALUES (1, 'Ana', 30, 'Lisboa'), (2, 'Rui', 5, 'Porto'), (3, 'Mia', 42, 'Lisboa')")
        .expect("inserir pessoas");
    db.executar("INSERT INTO produtos (id, nome) VALUES (1, 'A'), (2, 'B')")
        .expect("inserir produtos");
    db.executar("INSERT INTO encomendas (id, pessoa_id, valor) VALUES (1, 1, 10.5), (2, 2, 20.0)")
        .expect("inserir encomendas");
    db
}

pub(crate) fn app_teste() -> AccessApp {
    AccessApp {
        tab: 0,
        tab_x: (0.0, 0.0),
        backstage: false,
        bs_page: 1,
        nav_filter: String::new(),
        db: None,
        db_file: None,
        recentes: Vec::new(),
        new_db_dir: String::new(),
        nav: Vec::new(),
        nav_open: [true; 2],
        nav_sel: None,
        nav_multi: Vec::new(),
        docs: Vec::new(),
        active: 0,
        sel: (0, 1),
        rec_search: String::new(),
        new_db_name: String::new(),
        db_path: String::new(),
        msg: String::new(),
        edit: None,
        scroll_sel: false,
        confirm_del: None,
        row_sel: false,
        pedir_nome: None,
        n_consulta: 0,
        n_tabela: 0,
        foco_nav: false,
        nav_rect: None,
        renomear_obj: None,
        duplicar_obj: None,
        menu_col: None,
        menu_texto: String::new(),
        focar_busca: false,
        importar: None,
        exportar_csv: None,
        undo: Vec::new(),
        redo: Vec::new(),
        hist_pend: Vec::new(),
        clip_acao: None,
        totais_aberto: false,
        mostrar_linhas: true,
        qbe_add_table_aberto: false,
        qbe_executar_pendente: false,
        qbe_guardar_pendente: false,
        maximizado_inicial: false,
        indices: None,
        relacoes: None,
        eliminar_obj: None,
        eliminar_varios: None,
        calendario: None,
        substituir: None,
        totais_linha: Default::default(),
        totais_menu: None,
    }
}

