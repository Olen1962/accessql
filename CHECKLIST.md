# CHECKLIST — AccesSQL

> Fonte única de tarefas, estados e prioridades. O contexto permanente
> está em `PROJETO.md`. Atualizar no fim de cada sessão.

## Legenda

-   `[ ]` por fazer
-   `[w]` escrito, ainda **não compilado**
-   `[c]` compila (`cargo check` limpo), ainda **não testado**
-   `[x]` testado à mão ou por teste automático, e com commit
-   `(!)` bloqueado ou a precisar de decisão (ver «Decisões pendentes»)

Regras: uma tarefa só passa a `[x]` com commit feito. Um passo novo
começa num ramo próprio (`git checkout -b passo-NN`). Cada tarefa nova
inclui, quando possível, um teste unitário em `validacao.rs` ou num
módulo `tests`.

**Princípio do roteiro:** inspirar-se no que o produto de referência
*faz* e em como o utilizador se situa; motor, código, ícones e textos são
próprios. A marca não aparece na interface, em mensagens nem em exemplos.

---

## 0. Já concluído (passos 1–10)

-   [x] Camada SQLite, criar/abrir/fechar, recentes, guardar cópia,
        compactar e reparar
-   [x] Folha de dados: edição, registo `(Novo)`, eliminar, atualizar,
        copiar/colar/cortar, Ctrl+', zoom global
-   [x] Desfazer/refazer agrupado por operação (200 passos)
-   [x] Ordenação, filtros acumulados, menu da coluna, procura
-   [x] Validação de tipo e obrigatoriedade (edição, colagem, CSV)
-   [x] Importação e exportação CSV (deteção de separador e codificação)
-   [x] Vista Estrutura: criar tabelas, alterar/eliminar/renomear campos
        preservando restrições, UNIQUE/CHECK/AUTOINCREMENT
-   [x] Relações (consulta, ligar/desligar integridade), Índices, Totais
-   [x] Vista SQL, executar scripts, guardar como consulta (`VIEW`)
-   [x] Renomear, duplicar e eliminar tabelas e consultas
-   [x] Identidade, licença GPL-3.0-or-later, `README.md`

## 1. Em curso / por validar

-   [c] **Visual GTK4/Adwaita** em 10 ficheiros (`tema`, `widgets`,
        `icones`, `ribbon`, `area_trabalho`, `estado`, `backstage`,
        `consulta`, `eliminar_obj`, `estrutura`); falta commit
    -   [x] `cargo check --locked` sem erros nem avisos
    -   [x] `cargo run`: ribbon, separadores e folha de dados revistos
            (barra de registos corrigida)
    -   [ ] Rever backstage e diálogos
    -   [ ] Testar teclado no X11 (Backspace, setas, `ç`, `ã`)
    -   [ ] Adaptar `navegacao.rs` e `status.rs` (por receber)
    -   [ ] Decidir se se mantém a barra de título do sistema ou se se
            passa a decoração própria (requer `main.rs`)
-   [~] **Consulta por desenho (QBE)** existe em `qbe.rs`
    -   [ ] Inventariar o que faz e o que falta (fase 3)
    -   [ ] Documentar em `PROJETO.md` 5.13
-   [~] **Janelas flutuantes** (`destak.rs`): incompleto, não expor
    -   [ ] Terminar ou remover (ver UI-08)
-   [ ] Repetir `cargo test --locked` (16 testes) e `cargo build
        --release` depois do visual

---

## Fase 1 — Tabelas e campos

Alicerce de tudo o resto. Depende da decisão DEC-01 (metadados).

### 1.1 Tipos de dados

Tipo lógico mostrado ao utilizador → armazenamento SQLite proposto.

-   [c] TAB-01 Criar `_accsql_campos` e a camada de leitura/gravação
        (`meta.rs`, ligada a `db.rs`) — passo 11
    -   [x] `mod meta;` em `main.rs`
    -   [x] `cargo check --locked` sem erros nem avisos
    -   [x] `cargo test --locked`: 30/30 (10 testes novos em `meta.rs`)
    -   [ ] Teste manual do passo 11 (criar/renomear/duplicar/eliminar
            tabela e campo; recusar `_accsql_x`): feito em conjunto com
            o do passo 12, confirmar
    -   [ ] Teste manual: abrir uma base existente, criar/renomear/
            duplicar/eliminar tabela e campo, e confirmar que `_accsql_*`
            não aparece no painel de navegação
    -   [ ] Retirar `#![allow(dead_code)]` de `meta.rs` quando a Vista
            Estrutura usar `PropCampo` (TAB-20)
-   [w] TAB-02 Texto com tamanho máximo opcional → `TEXT` + limite de
        caracteres validado na edição, colagem e importação CSV (passo
        13). O limite é por campo e opcional, não fixo em 255
    -   [x] `cargo check --locked` sem erros nem avisos
    -   [x] `cargo test --locked`: 36/36 (4 testes novos)
    -   [x] Teste manual: edição, colagem e importação CSV com limite
            (a importação recusa e indica a linha); registos já
            existentes que excedem o limite não são afetados nem dão erro
    -   [ ] Teste manual: limite em campo com acentos («ção» conta 3)
    -   [ ] Teste manual: campo que não é de texto não mostra «Tamanho
            máximo»
-   [w] TAB-03 Texto longo → `TEXT` sem limite (é o texto sem tamanho
        máximo)
-   [w] TAB-14 Nomes dos tipos em português na Vista Estrutura (Texto,
        Número inteiro, Número decimal, Número exato, Data, Data/Hora,
        Sim/Não, Binário); o SQLite continua a guardar o tipo original
-   [ ] TAB-04 Número: Byte, Inteiro, Inteiro longo, Simples, Duplo,
        Decimal → `INTEGER`/`REAL`, com limites validados
-   [w] TAB-05 Data/Hora (data, hora, data e hora) → `TEXT` ISO 8601:
        tipos `DATE` («Data»), `TIME` («Hora», `HH:MM[:SS]`) e `DATETIME`
        («Data/Hora»), com validação e seletor (passo 16)
-   [ ] TAB-06 Moeda `(!)` DEC-02
-   [ ] TAB-07 Numeração automática (sequencial, aleatória) → já existe
        a sequencial (`INTEGER PRIMARY KEY AUTOINCREMENT`)
-   [ ] TAB-08 Sim/Não → `INTEGER` 0/1 com `CHECK`, apresentado como
        caixa de verificação na folha de dados
-   [ ] TAB-09 Hiperligação → `TEXT`; abrir no navegador com Ctrl+clique
-   [ ] TAB-10 Anexo (vários ficheiros por registo) → tabela auxiliar
        `_accsql_anexos` com `BLOB`
-   [ ] TAB-11 Objeto/imagem (um `BLOB`) com pré-visualização
-   [ ] TAB-12 Campo calculado → coluna gerada do SQLite
        (`GENERATED ALWAYS AS (...)`), só de leitura
-   [ ] TAB-13 Campo de pesquisa (lista de valores ou tabela/consulta)
        → relação + definição em `_accsql_campos`

### 1.2 Propriedades de campo (painel inferior da Vista Estrutura)

-   [c] TAB-20 Painel de propriedades do campo selecionado (passo 12:
        só mostra as propriedades que já têm efeito; as outras entram
        quando houver onde as aplicar); falta commit
    -   [x] `cargo check --locked` sem erros nem avisos
    -   [x] Teste manual: legenda, alinhamento e descrição (dica no
            cabeçalho) na Folha de Dados
    -   [x] `cargo test --locked`: 32/32 (2 testes novos em `meta.rs`)
    -   [x] Teste manual: renomear/eliminar o campo, legenda a
            acompanhar, fechar e reabrir a base de dados
-   [w] TAB-21 Tamanho / precisão / casas decimais: tamanho máximo do
        texto feito (passo 13); faltam precisão e casas decimais
-   [ ] TAB-22 Formato de apresentação (número, moeda, percentagem, data
        curta/longa/hora, Sim/Não, maiúsculas/minúsculas)
-   [ ] TAB-23 Máscara de entrada (ex.: `000-000-000`, `>L<LL`)
-   [c] TAB-24 Legenda (nome apresentado no cabeçalho)
-   [ ] TAB-25 Valor predefinido (com expressões: `Data()`, `Agora()`)
-   [ ] TAB-26 Regra de validação e texto de validação (`CHECK` + mensagem)
-   [ ] TAB-27 Necessário / permitir comprimento zero
-   [ ] TAB-28 Indexado: não / sim com duplicados / sim sem duplicados
-   [c] TAB-29 Descrição do campo (dica no cabeçalho da folha de dados)
-   [c] TAB-30 Alinhamento do texto (automático, esquerda, centro,
        direita)
-   [ ] TAB-31 Validação (5.7) a ler as propriedades novas

### 1.3 Estrutura da tabela

-   [ ] TAB-40 Chave primária: definir/remover a partir da estrutura em
        tabelas existentes (recriar tabela)
-   [ ] TAB-41 Chave composta pela interface em tabelas existentes
-   [ ] TAB-42 Reordenar campos (arrastar)
-   [ ] TAB-43 Inserir campo entre campos existentes
-   [ ] TAB-44 Índices múltiplos pela Vista Estrutura (hoje só na janela
        «Índices»)
-   [ ] TAB-45 Propriedades da tabela (descrição, filtro e ordem por
        omissão, validação ao nível da tabela)
-   [ ] TAB-46 Criar tabela a partir de modelos (contactos, tarefas,
        etc.)
-   [w] TAB-47 Tabelas de sistema (`_accsql_*`) escondidas do painel de
        navegação e nomes reservados recusados (feito em `db.rs`, passo 11)

---

## Fase 2 — Folha de dados

-   [c] FD-01 Caixas de verificação para Sim/Não (passo 14); falta commit
    -   [x] `cargo check --locked` e `cargo test --locked`: 54/54
    -   [x] Testes manuais confirmados pelo utilizador
    -   Nota: nas **consultas** o campo Sim/Não aparece como texto
        (`1`, `0`...), porque as colunas das consultas não têm tipo. Ligar
        o tipo da tabela de origem fica para a fase 3 (`CON-30`)
-   [c] FD-02 Seletor de data, hora e data/hora (passos 15 e 16,
        `calendario.rs`); falta commit
    -   [x] `mod calendario;` em `main.rs`
    -   [x] `Cargo.toml`: `rusqlite` com a feature `column_decltype`
            (para as consultas trazerem o tipo das colunas)
    -   [x] `cargo check --locked` e `cargo test --locked`: 69/69
    -   [x] Testes manuais confirmados pelo utilizador (Data, Hora,
            Data/Hora e consultas com Sim/Não)
-   [ ] FD-03 Lista pendente nos campos de pesquisa
-   [ ] FD-04 Imagens e anexos na célula
-   [ ] FD-05 Subfolhas de dados (expandir um registo para ver os
        registos relacionados)
-   [ ] FD-06 Ocultar / mostrar colunas
-   [ ] FD-07 Fixar (congelar) colunas
-   [ ] FD-08 Largura das colunas e altura das linhas ajustáveis e
        guardadas por objeto
-   [ ] FD-09 Ajuste automático da largura (duplo clique no limite)
-   [ ] FD-10 Mover colunas (arrastar cabeçalhos)
-   [ ] FD-11 Ordenação por vários campos
-   [ ] FD-12 Filtro por seleção (já), por formulário e filtro avançado
-   [c] FD-13 Localizar e substituir (campo atual/todos, parte do campo,
        maiúsculas) — passo 18, `substituir.rs`; falta commit
    -   [x] `mod substituir;` em `main.rs`
    -   [x] `cargo check --locked` e `cargo test --locked`: 81/81
    -   [x] Testes manuais confirmados pelo utilizador (localizar,
            substituir, substituir tudo com Ctrl+Z, validação sem
            alterações parciais, consultas só de leitura)
-   [c] FD-14 Linha de totais (contagem, soma, média, mínimo, máximo) no
        fim da folha, por coluna (passo 19, `totais_linha.rs`); falta commit
    -   [x] `mod totais_linha;` em `main.rs`
    -   [x] `cargo check --locked` e `cargo test --locked`: 87/87
    -   [x] Testes manuais confirmados pelo utilizador (alinhamento com as
            colunas, menu que abre para cima, filtros, consultas)
    -   Nota: a janela «Totais» (Σ) já existia; a linha é independente
        dela. Falta decidir se se fundem (`totais.rs` por rever)
-   [ ] FD-15 Formatação condicional
-   [ ] FD-16 Folha de dados virtualizada para tabelas grandes
        (> 100 000 linhas) sem carregar tudo em memória
-   [ ] FD-17 Selecionar vários registos/colunas, copiar e eliminar em
        bloco
-   [ ] FD-18 Navegação por registo (primeiro, anterior, seguinte,
        último, ir para n.º)
-   [ ] FD-19 Estilo: alternar linhas, cor de grelha, tamanho de letra
        por folha

---

## Fase 3 — Consultas

### 3.1 Consulta por desenho (QBE)

-   [c] CON-01 Inventário do que `qbe.rs` já faz: tabelas, junções,
        grelha, geração/execução de SQL, guardar como `VIEW` e voltar a
        ler a `VIEW` para o desenho
    -   [x] `cargo check --locked` sem erros nem avisos
    -   [x] `cargo test --locked`: 90/90 (3 testes novos em `qbe.rs`)
    -   [ ] Teste manual: adicionar tabelas, duplo clique nos campos,
        executar e guardar como consulta
-   [c] CON-02 Critérios por campo e linha «ou»: os critérios alternativos
        da mesma coluna são agrupados com OR e os grupos ligados por AND
-   [c] CON-03 Operadores: `Como`, `Entre … E …`, `Em (…)`, `É Nulo`,
        `Não …` (e equivalentes em inglês), com aspas e `NOT` corretos
-   [ ] CON-04 Campos calculados (`Nome: expressão`)
-   [c] CON-05 Mostrar/ocultar campo, ordenação por campo (já existia)
-   [ ] CON-06 Totais: agrupar por, soma, média, contagem, mín., máx.,
        primeiro, último, expressão, onde
-   [ ] CON-07 Parâmetros (`[Introduza a data]`) com diálogo
-   [ ] CON-08 Primeiros N / percentagem
-   [c] CON-09 Tipos de junção: interna, esquerda e direita (já existiam,
        incluindo criação por arrastar campo e propriedades no duplo clique)
-   [ ] CON-10 Consultas de ação: criação de tabela, acréscimo,
        atualização, eliminação (com confirmação e contagem)
-   [ ] CON-11 Referência cruzada
-   [ ] CON-12 União
-   [ ] CON-13 Assistentes: duplicados, registos sem correspondência
-   [ ] CON-14 Lista de campos de cada tabela, duplo clique para
        acrescentar
-   [c] CON-15 Alternar QBE ↔ folha de dados ↔ SQL no mesmo separador,
        preservando o desenho; alterações por guardar bloqueiam a mudança
        de vista
    -   [ ] Teste manual: desenhar, mudar para folha e para SQL e voltar,
        confirmando que as tabelas, junções e critérios continuam iguais

### 3.2 Linguagem de expressões e funções

SQLite não tem as funções habituais; registam-se como funções escalares
no `rusqlite` (`create_scalar_function`).

-   [ ] CON-20 Texto: `Esquerda`, `Direita`, `Meio`, `Comp`, `Maiusc`,
        `Minusc`, `Aparar`, `Substituir`, `Formatar`
-   [ ] CON-21 Data: `Data`, `Agora`, `Ano`, `Mes`, `Dia`, `DifData`,
        `SomaData`, `NomeDoMes`
-   [ ] CON-22 Lógicas: `SeImed` (IIf), `Nz`, `ÉNulo`
-   [ ] CON-23 Números: `Arred`, `Int`, `Abs`, `Aleatório`
-   [ ] CON-24 Agregações de domínio: `DContar`, `DSoma`, `DMédia`,
        `DPesquisar`
-   [ ] CON-25 Construtor de expressões (janela com campos e funções)
-   [ ] CON-26 Tradução da sintaxe das expressões para SQLite

### 3.3 Consultas guardadas

-   [ ] CON-30 Resultado editável quando a consulta é de uma só tabela
-   [ ] CON-31 Propriedades da consulta (ordem, filtro, nomes das
        colunas)
-   [ ] CON-32 Consultas de ação guardadas como objeto (não são `VIEW`:
        guardar em `_accsql_objetos`) `(!)` DEC-03
-   [ ] CON-33 Dependências: avisar ao renomear/eliminar tabelas e
        campos usados (já avisa na eliminação)
    -   [c] Eliminar um campo usado por consultas guardadas: o SQLite
            recusa (já protege); a mensagem passa a dizer quais as
            consultas, e há mensagens em português para chave primária,
            UNIQUE, índice, gatilho e restrição (passo 17); falta commit
    -   [x] `cargo test --locked`: 73 testes
    -   [x] Testes manuais confirmados: campo usado por consulta, chave
            primária, campo livre; a proteção prevalece sobre a
            restrição UNIQUE
    -   [ ] Decisão (DEC-08): eliminar uma **tabela** usada por consultas
            deve passar a bloquear, ou continuar só a avisar?

---

## Fase 4 — Relações e integridade

-   [c] REL-01 Janela de relações **gráfica**: tabelas como caixas
        arrastáveis, campos com marca de chave e linhas entre campos
    -   [x] `cargo check --locked` sem erros nem avisos
    -   [x] `cargo test --locked`: 92/92 (2 testes novos em `relacoes.rs`)
    -   [ ] Teste manual: abrir relações, arrastar caixas, ver as linhas
-   [c] REL-02 Criar relação arrastando campo para campo; o lado da chave
        é reconhecido e a tabela «filha» é recriada num só passo
        (`Database::adicionar_relacao`)
-   [c] REL-03 Editar/remover a relação selecionada com `ON DELETE` e
        `ON UPDATE`; manter o formulário de criação e a verificação de
        integridade
-   [c] REL-04 Indicação visual `1`/`∞` e rótulo `1:1`, `1:N` ou `N:M`
        quando a tabela filha tem várias chaves estrangeiras (junção)
-   [ ] REL-05 Tipo de junção por omissão guardado na relação
-   [ ] REL-06 Guardar a disposição do diagrama em `_accsql_objetos`
-   [ ] REL-07 Relatório de relações
-   [ ] REL-08 Tabelas relacionadas: criar registos «filho» a partir da
        subfolha

---

## Fase 5 — Formulários

Novo `ObjKind::Form`; definição em JSON em `_accsql_objetos`.

-   [ ] FRM-01 Grupo «Formulários» no painel de navegação
-   [ ] FRM-02 Criar formulário a partir de uma tabela/consulta
        (assistente: campos, disposição, título)
-   [ ] FRM-03 Vista Formulário (introduzir/editar dados)
-   [ ] FRM-04 Vista Estrutura (arrastar controlos, alinhar, ajustar
        ao grelha, estender/encolher, ordem de tabulação)
-   [ ] FRM-05 Vista Disposição (ajustar mantendo dados visíveis)
-   [ ] FRM-06 Controlos: etiqueta, caixa de texto, caixa de verificação,
        botão, caixa de combinação, caixa de listagem, grupo de opções,
        imagem, linha/retângulo, separador de páginas
-   [ ] FRM-07 Subformulário/subfolha ligado por campos mestre/filho
-   [ ] FRM-08 Tipos: coluna única, tabular, contínuo, folha de dados,
        dividido
-   [ ] FRM-09 Painel de propriedades (formato, dados, eventos, outras)
-   [ ] FRM-10 Origem do registo, filtro e ordem do formulário
-   [ ] FRM-11 Navegação entre registos, novo, eliminar, localizar
-   [ ] FRM-12 Controlos calculados (`=[Preco]*[Qtd]`)
-   [ ] FRM-13 Cabeçalho/rodapé do formulário
-   [ ] FRM-14 Formulário de navegação (separadores) e formulário de
        arranque da base de dados
-   [ ] FRM-15 Validação com as propriedades do campo (TAB-26)

---

## Fase 6 — Relatórios

Novo `ObjKind::Report`.

-   [ ] RPT-01 Grupo «Relatórios» no painel de navegação
-   [ ] RPT-02 Assistente de relatório (campos, agrupamento, ordenação,
        totais, disposição)
-   [ ] RPT-03 Vista Relatório e **Pré-visualização de impressão**
-   [ ] RPT-04 Vista Estrutura com secções: cabeçalho/rodapé do
        relatório, da página, de grupo, detalhe
-   [ ] RPT-05 Agrupamento e ordenação (até 10 níveis)
-   [ ] RPT-06 Totais por grupo e totais gerais (soma, média, contagem,
        percentagem do total)
-   [ ] RPT-07 Numeração de página e data/hora (`Pagina`, `Paginas`)
-   [ ] RPT-08 Etiquetas (várias colunas por página)
-   [ ] RPT-09 Sub-relatórios
-   [ ] RPT-10 Imprimir (CUPS no FreeBSD) e exportar para **PDF**
-   [ ] RPT-11 Tamanho de papel, margens, orientação, colunas
-   [ ] RPT-12 Gráficos simples (barras, linhas, circular)

---

## Fase 7 — Macros e automação

-   [ ] MAC-01 Decidir o modelo de automação `(!)` DEC-04
-   [ ] MAC-02 Objeto «Macro»: lista de ações com argumentos e condições
-   [ ] MAC-03 Ações base: abrir/fechar objeto, ir para registo, definir
        valor, executar consulta, mostrar mensagem, importar/exportar,
        imprimir
-   [ ] MAC-04 Eventos de formulário e controlo: ao abrir, ao fechar, ao
        clicar, antes/depois de atualizar, ao mudar de registo
-   [ ] MAC-05 Macro de arranque (executa ao abrir a base de dados)
-   [ ] MAC-06 Macros de dados (disparadores) → gatilhos SQLite
-   [ ] MAC-07 Depuração: passo a passo e registo de erros
-   [ ] MAC-08 Módulos de código (linguagem do utilizador) `(!)` DEC-04

---

## Fase 8 — Interface e navegação

-   [ ] UI-01 Painel de navegação: agrupar por tipo, por data de
        criação/alteração, por tabela, categorias personalizadas
-   [w] UI-17 Seleção múltipla de objetos no painel de navegação e
        eliminação em lote (tabelas e/ou consultas)
    -   [ ] `cargo check --locked` sem erros nem avisos
    -   [ ] `cargo test --locked` (14 testes novos: 7 em `eliminar_obj`,
            7 em `navegacao`)
    -   [ ] Teste manual: Ctrl+clique acrescenta/retira; Shift+clique
            seleciona o intervalo (também de tabelas para consultas);
            Ctrl+A seleciona tudo (com o painel em foco)
    -   [ ] Teste manual: Delete e «Eliminar N objetos» no menu de
            contexto abrem um só diálogo com a lista e o n.º de registos
    -   [ ] Teste manual: tabela referida por outra de fora da seleção
            → bloqueado, com a explicação; pai e filha juntas → passa
    -   [ ] Teste manual: separadores abertos dos objetos eliminados
            fecham; F2 e Ctrl+D com vários mostram a mensagem
    -   [ ] Teste manual: botão direito num objeto fora da seleção
            passa a ser a seleção
-   [ ] UI-02 Pesquisa no painel de navegação (já existe `nav_filter`;
        rever)
-   [ ] UI-03 Mostrar/ocultar objetos de sistema e escondidos
-   [ ] UI-04 Barra de acesso rápido personalizável
-   [ ] UI-05 Ribbon contextual por tipo de objeto (formulário,
        relatório, consulta)
-   [ ] UI-06 Janela de propriedades reutilizável (formulários,
        relatórios, tabelas)
-   [ ] UI-07 Lista de campos reutilizável (arrastar campos)
-   [ ] UI-08 Documentos em separadores **ou** janelas sobrepostas
        (opção do utilizador); terminar `destak.rs` ou removê-lo
-   [ ] UI-09 Atalhos de teclado documentados (ecrã de ajuda)
-   [ ] UI-10 Opções da aplicação (tema claro/escuro, fonte, idioma,
        pasta por omissão, abrir último ficheiro)
-   [ ] UI-11 Tema escuro (as cores de `tema.rs` passam de `const` a
        valores por tema) `(!)` DEC-05
-   [ ] UI-12 Barra de estado: vista ativa, n.º de registos, filtro,
        zoom
-   [ ] UI-13 Estado vazio com texto de ajuda e ações rápidas
-   [ ] UI-14 Mensagens de erro e confirmação uniformes e em português
-   [ ] UI-15 Acessibilidade: tamanho de letra, contraste, navegação
        completa por teclado
-   [w] UI-16 Contornos definidos nas caixas de texto, de combinação,
        de seleção e botões de rádio (`tema.rs`, 2026-12-03); os botões
        passam a ter contorno fino

---

## Fase 9 — Dados externos e ferramentas

-   [ ] EXT-01 Importar/exportar Excel (`.xlsx`) `(!)` DEC-06
-   [ ] EXT-02 Importar texto de largura fixa; exportar para texto
-   [ ] EXT-03 Importar/exportar XML e JSON
-   [ ] EXT-04 Importar objetos de outra `.accsql` (tabelas, consultas,
        formulários, relatórios)
-   [ ] EXT-05 Tabelas ligadas (outra base SQLite via `ATTACH`),
        atualizar ligações
-   [ ] EXT-06 Importar de outras bases (SQLite genérico, dump SQL)
-   [ ] EXT-07 Exportar para PDF (tabelas, consultas, relatórios)
-   [ ] EXT-08 Copiar de segurança com data no nome
-   [ ] EXT-09 Analisador de tabelas (sugestão de normalização)
-   [ ] EXT-10 Documentador (relatório da estrutura da base de dados)
-   [ ] EXT-11 Dependências de objetos
-   [ ] EXT-12 Palavra-passe / cifra da base de dados `(!)` DEC-07
-   [ ] EXT-13 Dividir base de dados (dados / interface)
-   [ ] EXT-14 Verificar e reparar com relatório detalhado

---

## Fase 10 — Qualidade e distribuição

-   [ ] QA-01 Testes unitários por módulo (alvo: ≥ 80 testes)
-   [ ] QA-02 Testes de integração com bases `.accsql` de exemplo
-   [ ] QA-03 Bases de exemplo (sem referências a produtos de terceiros)
-   [ ] QA-04 Desempenho: abrir tabela com 1 milhão de linhas
-   [ ] QA-05 Integração contínua local (`cargo fmt`, `clippy`, `test`)
-   [ ] QA-06 Pacote FreeBSD (`pkg`) e ficheiro `.desktop`
-   [ ] QA-07 Build para Linux (AppImage ou pacote)
-   [ ] QA-08 Manual do utilizador em português
-   [ ] QA-09 Revisão final: a referência ao produto de origem existe só
        em `PROJETO.md` e na nota de não afiliação do `README.md`; nada
        na interface, em mensagens ou em exemplos
-   [ ] QA-10 Versão 1.0 e tag

---

## Decisões pendentes

-   **DEC-01 Metadados.** Proposta em `PROJETO.md` 5.14: tabelas
    `_accsql_campos` e `_accsql_objetos` dentro do `.accsql`. Falta
    confirmar o esquema e a política de migração.
-   **DEC-02 Moeda.** `INTEGER` em unidades de 1/10 000 (sem erros de
    arredondamento) ou `REAL`? Proposta: `INTEGER`.
-   **DEC-03 Consultas de ação.** Não são `VIEW`; guardar o SQL em
    `_accsql_objetos` com um tipo próprio.
-   **DEC-04 Automação.** Macros por ações (sem código) são o mínimo.
    Para módulos de código escolher uma linguagem embebida
    (por exemplo Rhai, em Rust puro) ou ficar só com macros.
-   **DEC-05 Tema escuro.** Fazer agora (refatorar `tema.rs`) ou depois
    das fases 1–3?
-   **DEC-06 Excel.** Dependência nova (`calamine` para ler,
    `rust_xlsxwriter` para escrever) ou ficar só com CSV?
-   **DEC-07 Cifra.** SQLCipher exige outro build do SQLite; avaliar se
    compensa.

## Ordem de trabalho sugerida

Cortes verticais: cada passo entrega uma funcionalidade utilizável de
ponta a ponta antes de passar à seguinte.

1.  **QBE:** CON-01 a CON-03, CON-05, CON-09 e CON-15 (desenho → SQL →
    guardar → folha de dados).
2.  **Relações gráficas:** REL-01 a REL-04 (base dos subformulários).
3.  **Formulário mínimo:** FRM-01/02/03/11 (origem, navegar, editar,
    gravar), sem designer de controlos.
4.  **PDF:** EXT-07 para tabelas e consultas, antes do designer completo
    de relatórios.
5.  **Macros/módulos:** só depois de existirem formulários (DEC-04;
    começar por ações, Rhai apenas com procura real).
6.  Restantes tarefas das fases 1 a 4 e fase 10, por prioridade.

## Registo de sessões (resumo)

-   **2026-12-02:** roteiro criado a partir do âmbito de paridade
    funcional; visual Adwaita escrito (por compilar); toque de cor no
    ribbon.
-   **2026-12-02 (passo 11):** `meta.rs` novo (tabela `_accsql_campos`,
    `PropCampo`, manutenção ao renomear/eliminar/duplicar); `db.rs`
    alterado (campo `conn` visível ao crate, tabelas de sistema
    escondidas, nomes reservados). 30/30 testes, a validar à mão.
-   **2026-12-03:** contornos nas caixas de entrada (`tema.rs`).
-   **2026-12-03 (passo 19):** linha de totais no fim da folha
    (`totais_linha.rs`, novo; `area_trabalho.rs`, `estado.rs`,
    `ficheiro.rs`, `ribbon.rs`). Por compilar e testar.
-   **2026-12-03 (passo 18):** localizar e substituir (`substituir.rs`,
    novo; `area_trabalho.rs`, `icones.rs`, `ribbon.rs`, `estado.rs`,
    `ficheiro.rs`, `app.rs`). Por compilar e testar.
-   **2026-12-03 (passo 17):** mensagens ao eliminar campos usados por
    consultas, chave primária, UNIQUE, índices (`db.rs`,
    `eliminar_obj.rs`). Por compilar e testar.
-   **2026-12-03 (passo 16):** tipo «Hora» (`TIME`), seletor de hora e
    de data/hora, e tipo das colunas nas consultas (caixas Sim/Não).
    Alterados: `calendario.rs`, `validacao.rs`, `db.rs`, `meta.rs`,
    `area_trabalho.rs`; `Cargo.toml` (feature `column_decltype`).
    Por compilar e testar.
-   **2026-12-03 (passo 15):** seletor de data (`calendario.rs`, novo;
    `validacao.rs`, `area_trabalho.rs`, `estado.rs`, `ficheiro.rs`).
    Por compilar e testar.
-   **2026-12-03 (passo 14):** caixas de verificação nos campos Sim/Não
    (`validacao.rs`, `area_trabalho.rs`). Por compilar e testar.
-   **2026-12-03 (UI-17):** seleção múltipla no painel de navegação e
    eliminação em lote numa só transação. Alterados: `navegacao.rs`,
    `eliminar_obj.rs`, `estado.rs`, `app.rs`, `ficheiro.rs`, `db.rs`.
    Por compilar e testar.
-   **2026-12-03 (passo 13):** tamanho máximo do texto imposto em
    `validacao.rs` (edição, colagem, CSV), nomes dos tipos em
    português, `TableData.tamanhos`. Alterados: `validacao.rs`,
    `meta.rs`, `db.rs`, `area_trabalho.rs`, `csvio.rs`, `estrutura.rs`.
    Por compilar e testar.
-   **2026-12-03 (passo 12):** painel «Propriedades do campo» na Vista
    Estrutura (legenda, descrição, alinhamento) e efeito na folha de
    dados; `TableData` ganha `legendas`, `descricoes`, `alinhamentos`.
    Alterados: `meta.rs`, `db.rs`, `area_trabalho.rs`, `estrutura.rs`.
    Validado à mão. Corrigidos: dica da descrição (deteção do rato) e
    altura da barra de registos.
-   **2026-12-17 (QBE):** critérios com linha «Ou», operadores em
    português, correção de aspas/NOT e GROUP BY duplicado, alternância
    de vistas sem perder o desenho e marcação de alterações por guardar.
    Alterados: `qbe.rs`, `estado.rs`, `consulta.rs`, `estrutura.rs`.
    `cargo check --locked` limpo; `cargo test --locked`: 90/90.
    Por testar à mão.
-   **2026-12-17 (relações):** diagrama na janela «Relações», criação
    por arrastar, edição/remoção da relação selecionada e rótulos 1:1,
    1:N e N:M. Alterados: `relacoes.rs`, `db.rs` (`Relacao: Clone`).
    `cargo check --locked` limpo; `cargo test --locked`: 92/92.
    Por testar à mão.
