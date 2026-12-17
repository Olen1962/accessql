# PROJETO: AccesSQL

> Documento de contexto permanente do projeto. Colar no início de cada
> sessão. As tarefas, estados de conclusão, testes e pendências
> detalhadas pertencem ao `CHECKLIST.md`. No fim de cada sessão,
> atualizar apenas o estado resumido e o registo de sessões deste
> ficheiro, sem duplicar a checklist.

## 1. O que é

**AccesSQL** é uma aplicação desktop em Rust (egui/eframe) para criar e
gerir bases de dados SQLite locais, com tabelas, consultas, formulários,
relatórios e automatização, ao estilo dos gestores de bases de dados
desktop clássicos.

-   **Objetivo (desde 2026-12-02):** paridade **funcional** com o gestor
    de bases de dados de referência (o «Access»): tabelas com tipos e
    propriedades de campo, folha de dados, consultas (desenho e SQL),
    relações, formulários, relatórios, macros, dados externos e
    ferramentas. O roteiro completo está no `CHECKLIST.md`.
-   **Referência única, implementação própria.** O produto de referência
    é o gestor de bases de dados desktop clássico (Microsoft Access
    2007/2013). Serve de inspiração funcional e visual, para o utilizador
    se situar; o motor é SQLite, o código é Rust/egui, e ícones, imagens
    e textos são próprios. A marca é referida apenas neste documento e
    na nota de não afiliação do `README.md`. Não aparece na interface,
    em mensagens de erro, em mensagens de commit públicas nem em
    ficheiros de exemplo.
-   Aplicação local e offline: sem início de sessão, rede ou pesquisas
    online.
-   O nome do produto é **AccesSQL**.

## 2. Como trabalhar comigo

-   Responder em **português europeu**.
-   O assistente não consegue consultar o repositório GitHub (o acesso
    automatizado é bloqueado) nem o disco local do utilizador: o
    utilizador anexa os ficheiros relevantes.
-   O assistente não compila nem executa a aplicação. O utilizador corre
    `cargo check`, `cargo test`, `cargo run` ou `cargo build --release`
    e fornece os resultados.
-   Devolver **ficheiros completos** dos módulos alterados, com o
    respetivo caminho (por exemplo, `src/db.rs`), e não apenas excertos.
-   Se for necessário um ficheiro que ainda não foi fornecido, pedi-lo
    antes de propor alterações.
-   Manter o aspeto **GTK4 / Libadwaita** (claro) definido em `tema.rs`,
    `widgets.rs` e `icones.rs`. Novos ecrãs usam essas peças e as
    constantes de `tema.rs`; não se escrevem cores à mão nos módulos.
    O `libs.rs` é apenas referência (egui 0.31, incompatível com a 0.29
    em uso); não é um módulo do projeto.
-   Um botão sem função real deve ser removido, não mantido apenas como
    elemento decorativo.
-   No fim de cada sessão, indicar os ficheiros alterados e fornecer um
    resumo curto para o registo de sessões.
-   Ser prático e conciso: privilegiar alterações concretas e código em
    vez de explicações extensas.

## 3. Ambiente e stack

-   Sistema de desenvolvimento: **FreeBSD (X11)**.
-   Repositório: `https://github.com/Olen1962/accessql`, público, ramo
    `main`, acesso remoto por SSH através de `gh`. Cópia local em
    `/TB/1TB/git/accessql/`.
-   Rust edition 2021.
-   `eframe = 0.29`, com `default-features = false` e as features
    `default_fonts`, `glow`, `x11`.
-   `rfd = 0.15` para diálogos de ficheiros.
-   `rusqlite = { version = "0.32", features = ["bundled", "column_decltype"] }`
    (`column_decltype` dá o tipo declarado das colunas de uma consulta).
-   Pacote/binário: `accessql`.
-   Extensão dos ficheiros de bases de dados: `.accsql`.
-   API do egui 0.29: `Rounding` (não `CornerRadius`), `Margin` com
    `f32`, `Shadow` com `Vec2`/`f32`, `FontData` sem `Arc`.

### Particularidades de FreeBSD/X11

-   Para `sed` com edição no local, usar `sed -i ''`.
-   No fim de `update()`, manter `ctx.output_mut(|o| o.ime = None);`.
    Esta correção evita que o método de entrada XIM consuma Backspace e
    as setas nas caixas de texto. Depois de alterações relacionadas com
    teclado, testar também caracteres acentuados (`ç`, `ã`).
-   O egui tinha atalhos de zoom por teclado que interferiam com Ctrl+'
    em teclados portugueses. Manter
    `ctx.options_mut(|o| o.zoom_with_keyboard = false)` e aceitar
    `Key::Quote` ou `Key::Minus` com Ctrl para copiar o valor da célula
    de cima.
-   O zoom global é feito com **Ctrl + roda do rato**. O fator está
    limitado a 0,5×--2,5×. O sentido atual é: roda para baixo =
    aumentar; roda para cima = diminuir.
-   A grelha e o ribbon são desenhados manualmente com `painter`; não
    introduzir `egui_extras` para os desenhar.
-   O `.gitignore` deve incluir `target/`, porque o executável de
    desenvolvimento ultrapassa o limite de tamanho aceite pelo GitHub.
-   Depois de aplicar um pacote ZIP ou copiar módulos Rust, executar
    `touch src/*.rs` antes de compilar, para evitar que diferenças entre
    relógios levem o Cargo a considerar os ficheiros atualizados.
    Confirmar que a saída mostra `Compiling accessql`.
-   Antes de aplicar pacotes, verificar `git status`, trabalhar num
    ramo próprio e evitar misturar ficheiros de passos diferentes.
-   A fonte Cantarell/Adwaita Sans é usada se `fc-match` a encontrar;
    `ACCESSQL_FONTE_PADRAO=1` força a fonte por omissão.

## 4. Estrutura do código (`src/`)

  -----------------------------------------------------------------------
  Ficheiro                            Responsabilidade
  ----------------------------------- -----------------------------------
  `main.rs`                           Janela eframe e declaração dos
                                      módulos

  `app.rs`                            Ciclo `update()`, zoom, atalhos
                                      globais, diálogos e composição da
                                      interface

  `estado.rs`                         Estado global `AccessApp`,
                                      `ObjKind`, `Doc`, edição, navegação
                                      e abertura de documentos; chama
                                      `aplicar_estilo` ao arrancar

  `ribbon.rs`                         Cabeçalho, seletor de vistas e
                                      grupos do ribbon

  `navegacao.rs`                      Painel de navegação e menus de
                                      contexto

  `area_trabalho.rs`                  Separadores de documentos e folha
                                      de dados: edição, registo `(Novo)`,
                                      eliminação, atualização, barra de
                                      registos

  `backstage.rs`                      Backstage «Ficheiro»: informações,
                                      recentes, novo e operações de
                                      ficheiro

  `meta.rs`                           Metadados dos campos
                                      (`_accsql_campos`, `PropCampo`)

  `db.rs`                             Camada SQLite: abertura/criação,
                                      catálogo, leitura, escrita,
                                      consultas, DDL, índices, gatilhos,
                                      relações e operações de estrutura

  `ficheiro.rs`                       Operações de ficheiro de
                                      `AccessApp`: novo, abrir, guardar
                                      cópia, fechar e compactar

  `recentes.rs`                       Lista de bases de dados recentes em
                                      `~/.config/accessql/recentes.txt`

  `consulta.rs`                       Vista SQL, execução de instruções,
                                      resultados e consultas guardadas
                                      como `VIEW`

  `qbe.rs`                            Consulta por desenho (tabelas,
                                      junções, grelha de critérios,
                                      geração de SQL)

  `estrutura.rs`                      Vista Estrutura: criação de tabelas
                                      e gestão de campos e restrições

  `csvio.rs`                          Importação e exportação de CSV

  `filtros.rs`                        Ordenação, filtros e procura na
                                      folha de dados

  `validacao.rs`                      Validação dos valores antes da
                                      gravação e testes unitários

  `desfazer.rs`                       Histórico de desfazer/refazer

  `calendario.rs`                     Seletor de data e cálculo de datas

  `substituir.rs`                     Localizar e substituir (Ctrl+H)

  `totais_linha.rs`                   Linha de totais no fim da folha

  `destak.rs`                         Destacar/ancorar documentos em
                                      janelas flutuantes (incompleto)

  `totais.rs`                         Janela «Totais»

  `indices.rs`                        Janela «Índices»

  `relacoes.rs`                       Janela «Relações» e integridade
                                      referencial

  `eliminar_obj.rs`                   Eliminação de tabelas e consultas

  `renomear.rs`                       Mudança do nome de tabelas e
                                      consultas

  `duplicar_obj.rs`                   Duplicação de tabelas e consultas

  `status.rs`                         Barra de estado

  `tema.rs`                           Paleta Adwaita, constantes de cor,
                                      estilo global e utilitários de cor

  `widgets.rs`                        Botões, grupos, separadores e
                                      cartões

  `icones.rs`                         Ícones simbólicos desenhados em
                                      código, incluindo `Icon::Logo`
  -----------------------------------------------------------------------

Se a estrutura real mudar, atualizar esta secção com base nos ficheiros
fornecidos pelo utilizador. Os módulos novos (formulários, relatórios,
macros) seguem o padrão `impl AccessApp` num ficheiro por responsabilidade.

## 5. Decisões de arquitetura e comportamento

### 5.1. Base de dados e objetos

-   Motor: **SQLite**, através de `rusqlite`. Cada base de dados é um
    ficheiro SQLite normal.
-   Extensão: **`.accsql`**. O conteúdo é SQLite; não usar `.accdb`.
-   O painel de navegação apresenta **Tabelas** e **Consultas**. Quando
    forem implementados, acrescentam-se **Formulários**, **Relatórios** e
    **Macros** (ver `CHECKLIST.md`).
-   As consultas guardadas são `VIEW`s do SQLite.
-   **Decisão de 2026-12-02:** Formulários, Relatórios e Macros passam a
    estar no âmbito. Ficam fora do esquema SQLite «de utilizador»:
    guardam-se em tabelas de sistema com prefixo `_accsql_` (ver 5.14),
    para que cada `.accsql` continue a ser um ficheiro autónomo.
    `ObjKind` ganha `Form`, `Report` e `Macro` apenas quando o respetivo
    passo começar.
-   Vistas atuais: Folha de Dados, Estrutura, SQL e Estrutura da
    Consulta (QBE).

### 5.2. Ficheiros, arranque e gravação

-   Ao arrancar, não há base de dados aberta. O backstage abre em
    «Recente» ou em «Novo», se não houver bases recentes.
-   Os recentes ficam em `~/.config/accessql/recentes.txt`, com um
    máximo de 10 entradas.
-   A abertura recusa ficheiros que não sejam bases SQLite.
-   Não existe botão «Guardar»: o SQLite grava cada alteração
    imediatamente.
-   «Guardar Cópia Como» usa `VACUUM INTO`, gravando primeiro num
    ficheiro temporário.
-   «Compactar e Reparar» combina `VACUUM` com `integrity_check`.

### 5.3. Separadores e mudança de vista

-   Cada objeto (tabela ou consulta) tem **um único separador**.
-   O botão «Vista» e o menu de contexto mudam o modo no mesmo
    separador:
    -   tabela: Folha de Dados ↔ Estrutura;
    -   consulta guardada: dados ↔ SQL ↔ Estrutura da Consulta.
-   Abrir uma tabela já aberta ativa o separador existente e apresenta a
    Folha de Dados.
-   Se uma consulta tiver alterações SQL por guardar, não se muda de
    vista sem tratar primeiro essas alterações.
-   As consultas e os resultados SQL são só de leitura e não têm linha
    `(Novo)`.

### 5.4. Folha de dados e teclado

-   O seletor à esquerda seleciona o registo. Delete elimina o registo
    após confirmação.
-   Com uma célula selecionada, Delete limpa a célula; Backspace, F2,
    Enter ou escrever inicia a edição.
-   Ctrl+setas navega para o primeiro/último registo ou campo.
-   Ctrl+C copia uma célula ou, se o seletor de registo estiver
    selecionado, o registo inteiro em texto separado por tabulações.
-   Ctrl+X copia e limpa.
-   Ctrl+V cola. Na linha `(Novo)`, cada linha de texto pode criar um
    registo; ao colar um registo copiado da própria grelha, o
    identificador INTEGER PRIMARY KEY é gerado de novo. Nos registos
    existentes, os valores são colocados a partir da célula selecionada;
    linhas excedentes são ignoradas.
-   Ctrl+' copia o valor da mesma coluna no registo imediatamente acima.
    Em teclados portugueses, o código também considera Ctrl+Minus.
-   Delete na célula significa limpar o valor (NULL), não eliminar o
    registo. Para eliminar um registo, usar o seletor de registo.
-   Campos Sim/Não (`BOOLEAN`, `BOOL`, `YESNO`) mostram uma caixa de
    verificação: clique na caixa ou Espaço alternam entre `1` e `0` pela
    gravação normal (validação e desfazer). Valores antigos como «sim»,
    «true» ou «falso» também são reconhecidos; vazio conta como «Não».
    O duplo clique não abre o editor nestes campos (usar F2). Nas
    consultas o valor aparece como texto (as colunas das consultas não
    têm tipo); em tabelas só de leitura a caixa fica esbatida.
-   Campos Data (`DATE`), Hora (`TIME`) e Data/Hora (`DATETIME`,
    `TIMESTAMP`): a célula selecionada mostra um ícone (calendário ou
    relógio) ou F4 abre o seletor. Data: escolher um dia grava
    `AAAA-MM-DD`. Data/Hora: calendário com horas e minutos; «OK» grava
    `AAAA-MM-DD HH:MM` (os segundos só se o valor original os tinha).
    Hora: só horas e minutos; «OK» grava `HH:MM`. «Hoje»/«Agora» usam a
    hora local (comando `date`; UTC se falhar). «Limpar» grava vazio.
    Validação do tipo Hora: `HH:MM` ou `HH:MM:SS`. O cálculo de datas
    está em `calendario.rs`, sem bibliotecas externas.
-   Nas **consultas**, o tipo de cada coluna é o tipo declarado da coluna
    de origem (vazio nas expressões), por isso os campos Sim/Não mostram
    a caixa (esbatida, só de leitura).

### 5.5. Desfazer e refazer

-   Cada gravação é registada em `hist_pend`; `fechar_passo` agrupa as
    alterações de uma operação num único passo (por exemplo, uma colagem
    extensa).
-   Guardam-se os valores brutos do SQLite, incluindo BLOB e NULL.
-   O histórico tem um máximo de 200 passos.
-   O histórico é limpo ao fechar/abrir a base de dados, executar SQL
    que altere dados, alterar a estrutura, mudar o nome de objetos ou
    importar CSV.
-   Não existe botão «Colar» no ribbon: a aplicação recebe o texto da
    área de transferência através de Ctrl+V.

### 5.6. Ordenação, filtros e procura

-   Ordenação e filtros pertencem a cada separador (`Doc.ordem`,
    `Doc.filtros`, `filtro_ativo`).
-   A ordenação usa `ORDER BY` e `COLLATE NOCASE`.
-   Os filtros acumulam-se com AND e incluem igual, diferente, contém e
    não contém. O filtro vazio corresponde a NULL ou cadeia vazia.
-   O menu da coluna abre pela seta do cabeçalho, pelo botão direito no
    cabeçalho ou pelo botão «Filtro» do ribbon.
-   O cabeçalho assinala a coluna ordenada com ▲/▼ e as colunas
    filtradas com realce.
-   «Procurar» pesquisa em memória nas linhas carregadas, realça os
    resultados e usa Enter para avançar para a ocorrência seguinte.
-   **Linha de totais** (Base → Registos → «Linha de Totais»): linha por
    baixo da folha, alinhada com as colunas. Clicar numa célula escolhe
    Contagem, Soma, Média, Mínimo ou Máximo (as quatro últimas só em
    colunas numéricas). Calcula sobre as linhas apresentadas, por isso
    respeita os filtros. A escolha guarda-se por objeto enquanto a base
    de dados está aberta.
-   **Localizar e Substituir (Ctrl+H ou botão «Substituir»):** janela não
    modal, sobre o separador ativo. Procura no campo atual ou em todos,
    com coincidência em qualquer parte, campo inteiro ou início, e com ou
    sem distinção de maiúsculas (acentos contam como letras diferentes).
    «Substituir» troca a célula atual e passa à seguinte. «Substituir
    tudo» valida todas as células antes de gravar (se uma falhar, nada
    muda) e fica num só passo do histórico. Em consultas só se localiza.

### 5.7. Validação

-   Antes de `UPDATE` ou `INSERT`, a aplicação valida o tipo declarado e
    a obrigatoriedade da coluna, com base em `PRAGMA table_info` e nos
    metadados `TableData.tipos`/`obrig`.
-   Inteiros, reais (ponto ou vírgula decimal), Sim/Não e datas
    (`AAAA-MM-DD` ou `DD/MM/AAAA`) exigem formato válido. As datas são
    verificadas, incluindo anos bissextos.
-   `TEXT`, `BLOB` e tipos personalizados aceitam texto livre.
-   A validação aplica-se à edição de células, colagem e importação CSV.
    Uma colagem ou importação inválida não grava parcialmente os dados.
-   `UNIQUE`, `CHECK` e chaves estrangeiras continuam a ser validados
    pelo SQLite; as mensagens relevantes são traduzidas para português.
-   O tamanho máximo (propriedade do campo, 5.14) limita o número de
    caracteres dos campos de texto na edição, colagem e importação CSV.
    Conta caracteres, não bytes, e não altera registos já gravados.
-   Regra e texto de validação (propriedades do campo) ainda por ligar
    a esta validação.

### 5.8. CSV

-   Na importação, detetam-se separadores `;`, `,`, tabulação ou `|` e
    codificação UTF-8 ou Windows-1252.
-   Ao criar uma tabela nova, inferem-se INTEGER, REAL ou TEXT por
    coluna. Valores com zeros à esquerda são tratados como texto; é
    aceite vírgula decimal.
-   Ao acrescentar dados a uma tabela existente, as colunas são
    associadas pelo nome do cabeçalho ou pela posição, se não houver
    cabeçalho.
-   A importação é uma única transação: se uma linha falhar, nada é
    gravado.
-   A exportação usa os dados apresentados no separador, incluindo
    ordenação e filtros; grava UTF-8, com BOM opcional e linhas CRLF.

### 5.9. Estrutura das tabelas e restrições

-   A Vista Estrutura permite criar tabelas com nome, tipo,
    obrigatoriedade, valor por omissão, chave primária, UNIQUE, CHECK e
    AUTOINCREMENT.
-   Uma chave primária INTEGER simples com «Auto» gera
    `INTEGER PRIMARY KEY AUTOINCREMENT`; chaves múltiplas geram
    `PRIMARY KEY (a, b)`.
-   Há um painel «Restrições de tabela» para definir restrições
    `UNIQUE (...)` e `CHECK (...)` na criação de tabelas.
-   Em tabelas existentes, é possível renomear, alterar e eliminar
    campos, bem como acrescentar campos.
-   Ao acrescentar um campo, um campo obrigatório exige valor por
    omissão. A operação aceita CHECK, mas não permite acrescentar chave
    primária, UNIQUE ou AUTOINCREMENT através de
    `ALTER TABLE ADD COLUMN`; para criar um índice único existe a janela
    «Índices».
-   Alterar um campo recria a tabela dentro de uma transação. A operação
    preserva dados, índices, gatilhos, relações e ações
    `ON DELETE`/`ON UPDATE`, nome da tabela, vistas, restrições inline e
    restrições de tabela UNIQUE/CHECK. Se algo falhar, a alteração é
    revertida.
-   O texto original do `CREATE TABLE` é analisado para recuperar
    restrições que o catálogo SQLite não devolve integralmente.
-   As restrições de tabela existentes são apresentadas para consulta,
    não para edição direta.
-   Eliminar um campo é recusado pelo próprio SQLite se o campo for a
    chave primária, tiver `UNIQUE`, estiver num índice, gatilho,
    restrição ou **consulta guardada**; a operação falha por inteiro. A
    aplicação traduz o erro e, no caso das consultas, diz quais usam o
    campo (critério textual). Consultas ainda não guardadas (separador SQL
    ou QBE) não estão protegidas. Eliminar uma **tabela** só avisa (5.12).

### 5.10. Chaves estrangeiras e relações

-   `PRAGMA foreign_keys = ON` é ativado ao abrir ou criar uma base de
    dados.
-   A janela «Relações» mostra um diagrama: cada tabela é uma caixa
    arrastável, os campos de chave assinalados e as chaves estrangeiras
    são linhas entre campos. Clicar numa linha seleciona a relação; o
    duplo clique abre a edição.
-   Arrastar um campo para outro cria a relação: o campo de chave é o
    lado «pai» e o outro é o lado «filho». O formulário de criação
    continua disponível para escolher tabelas e campos explicitamente.
-   A relação selecionada pode ter as ações `ON DELETE`/`ON UPDATE`
    alteradas ou ser removida. As duas operações recriam a tabela filha
    dentro de uma transação (`Database::adicionar_relacao` /
    `remover_relacao`).
-   Cada linha mostra `1`, `∞` e o rótulo `1:1`, `1:N` ou `N:M` (este
    último quando a tabela filha tem várias relações e os campos são
    chave, ou seja, uma tabela de junção).
-   A janela permite também ligar/desligar a integridade referencial na
    sessão e executar `PRAGMA foreign_key_check`.
-   Ao desenhar uma tabela ou acrescentar um campo, «Refere a» permite
    escolher uma chave primária simples e gera
    `REFERENCES tabela(campo)`.
-   A eliminação de uma tabela é bloqueada apenas quando essa tabela é
    referida por chaves estrangeiras de outras tabelas, mesmo que a
    integridade esteja desligada. A tabela que contém a relação pode ser
    eliminada.
-   A mensagem `FOREIGN KEY constraint failed` é traduzida.

### 5.11. Consultas SQL

-   Cada consulta SQL aberta tem o seu próprio separador («Consulta1»,
    etc.).
-   Scripts com várias instruções são executados em sequência, sem
    transação própria.
-   É apresentado o resultado da última instrução que devolva linhas,
    limitado a 100 000 linhas.
-   «Guardar como Consulta» cria uma `VIEW` e aceita apenas `SELECT`
    (incluindo formas válidas com `WITH`).
-   Se o separador já corresponder a uma consulta guardada, a gravação
    substitui a `VIEW` correspondente.
-   Consultas e resultados SQL não têm linha `(Novo)` e não são
    editáveis.

### 5.12. Renomear, duplicar e eliminar objetos

-   F2 no painel de navegação muda o nome da tabela ou consulta
    selecionada; na folha de dados edita a célula; na Vista Estrutura
    muda o nome do campo selecionado. O foco e o estado de edição
    determinam a ação.
-   Ctrl+D no painel de navegação, ou «Duplicar» no menu de contexto,
    abre um diálogo com o nome proposto `original_copia`.
-   A duplicação de uma tabela reescreve o DDL original, copia os dados,
    índices e gatilhos e mantém as restrições. É feita numa transação,
    com gestão temporária de `foreign_keys`; os nomes dos índices e
    gatilhos copiados são tornados únicos.
-   A duplicação de uma consulta copia o SQL da `VIEW`.
-   Se o nome escolhido já existir, nada é criado. A cópia fica
    selecionada e é aberta; o histórico de desfazer é limpo.
-   A eliminação pede confirmação com o nome e número de registos,
    informa que não pode ser anulada, fecha separadores do objeto e
    limpa o histórico.
-   A eliminação avisa sobre consultas que mencionam o objeto, mas não
    bloqueia por esse motivo.
-   **Seleção múltipla (2026-12-03):** no painel de navegação, Ctrl+clique
    acrescenta/retira, Shift+clique seleciona o intervalo (tabelas e
    consultas, pela ordem do painel) e Ctrl+A seleciona tudo. Delete ou
    «Eliminar N objetos» abrem um só diálogo com a lista. A eliminação em
    lote é tudo ou nada, numa transação (`Database::eliminar_objetos`).
    Uma tabela só é bloqueada se for referida por uma tabela de fora da
    seleção (`bloqueios_em_lote`); pai e filha juntas passam. Renomear
    (F2) e duplicar (Ctrl+D) exigem um só objeto selecionado.

### 5.13. Consulta por desenho (QBE)

-   Existe em código (`qbe.rs`, `ObjKind::QueryDesign`): adicionar
    tabelas, junções (com propriedades e criação por arrastar), grelha de
    campos com alias, ordenação, mostrar/ocultar e agrupamento,
    pré-visualizar o SQL gerado, executar, guardar como `VIEW` e voltar a
    ler a `VIEW` para o desenho.
-   Critérios aceitam os operadores em português e em inglês (incluindo
    `Não`, `É Nulo`, `Entre … E …`, `Em (…)` e `Como`). A linha «Ou» de
    cada coluna agrupa alternativas com OR; os grupos de colunas diferentes
    são ligados por AND.
-   As vistas QBE, folha de dados e SQL alternam no mesmo separador sem
    perder o desenho. Qualquer alteração ao desenho fica assinalada como
    «por guardar» e bloqueia a mudança de vista até a consulta ser
    guardada (`QueryDesign.alterado`).
-   A cobertura detalhada e o que falta estão no `CHECKLIST.md`, fase 3.

### 5.14. Metadados e objetos de sistema (decisão de 2026-12-02)

Para a paridade funcional, o SQLite sozinho não chega (tipos soltos, sem
formato, legenda, regra de validação, controlos de formulário, etc.).
Decisões:

-   Os metadados guardam-se **dentro do próprio `.accsql`**, em tabelas
    com prefixo `_accsql_`, escondidas do painel de navegação e
    protegidas contra eliminação pela interface.
-   `_accsql_campos`: propriedades de campo por tabela/campo (tipo
    lógico, tamanho, formato, casas decimais, máscara, legenda,
    descrição, valor por omissão, regra e texto de validação,
    obrigatório, comprimento zero, indexado, alinhamento, definição de
    pesquisa).
-   `_accsql_objetos`: formulários, relatórios e macros
    (`tipo`, `nome`, `definicao` em JSON, datas de criação e alteração).
-   Uma base de dados sem estas tabelas continua a abrir: os metadados
    são criados sob pedido e a aplicação infere tipos a partir do
    catálogo SQLite (comportamento atual).
-   A serialização usa `serde`/`serde_json` (dependências novas em
    `Cargo.toml`, a acrescentar no primeiro passo que as use).

## 6. Âmbito do ribbon

Manter apenas comandos com função real. O ribbon cresce com cada fase do
`CHECKLIST.md`; um grupo só aparece quando os seus comandos existem.

-   **Ficheiro:** Novo, Abrir, Guardar Cópia Como, Recentes, Fechar e
    Sair.
-   **Base:** Vistas, Cortar/Copiar, Ordenar e Filtrar, Registos (Novo,
    Eliminar, Atualizar e Totais) e Localizar.
-   **Criar:** Tabela, Estrutura da Tabela, Tabela (SQL), Consulta SQL e
    Estrutura da Consulta. Formulários, relatórios e macros entram nas
    fases 5 a 7.
-   **Dados Externos:** Importar CSV e Exportar CSV.
-   **Ferramentas de Bases de Dados:** Relações, Índices e Compactar e
    Reparar.
-   **Folha de Dados** (separador contextual): Novo campo, Eliminar
    campo e Renomear.

## 7. Identidade e distribuição

-   Título da janela: **AccesSQL**; identificador da aplicação:
    `with_app_id("accessql")`.
-   Barra de título: «Base1 : Base de Dados SQLite - AccesSQL».
-   Ícone próprio: cilindro de base de dados azul, desenhado em código
    como `Icon::Logo` em `icones.rs`. Não usar imagens ou marcas de
    terceiros.
-   Visual: GTK4/Libadwaita claro, com um toque de azul no ribbon.
-   O nome **AccesSQL** está consolidado no repositório, no binário e em
    `~/.config/accessql`. Não o alterar sem pedido explícito.
-   O `README.md` descreve a aplicação e a compilação em FreeBSD; a
    referência ao produto de origem aparece só como inspiração e nota de
    não afiliação.
-   Licença: **GPL-3.0-or-later**, com o texto oficial em `LICENSE`.

## 8. Problemas conhecidos e critérios

-   Abertura dos diálogos `rfd` em FreeBSD deve continuar a ser
    verificada no ambiente real. Se falhar, considerar um campo de
    caminho no backstage.
-   Depois de alterações ao tratamento de texto/teclado, testar
    Backspace, setas e acentos no X11.
-   `destak.rs` e `datasheet_float` (janelas flutuantes) estão
    incompletos: não expor ao utilizador até estarem terminados.
-   Não considerar uma alteração concluída só porque o código foi
    escrito: distinguir sempre «escrito», «compilado», «testado» e
    «commit/push».
-   Os problemas resolvidos e as tarefas ainda pendentes estão
    registados no `CHECKLIST.md`; não manter aqui uma segunda lista de
    estados.

## 9. Orientação para a próxima fase

Os passos 1--10 (núcleo funcional) estão concluídos. A continuação
parte do `CHECKLIST.md`, que é a fonte única para tarefas por fazer,
testes, estado de cada passo, prioridades e sequência de trabalho.

Antes de propor uma nova funcionalidade, confirmar a checklist e os
ficheiros atuais envolvidos. Não reabrir decisões já fechadas sem uma
razão técnica concreta ou pedido do utilizador.

## 10. Estado atual --- 2026-12-02

-   **Projeto:** AccesSQL, aplicação desktop Rust/egui para gestão local
    de bases SQLite.
-   **Último estado de repositório conhecido:** commit
    `a5ca12f82132ee4e56925f39f6abb45a1df84a20` (passos 1--10 e tag
    `passo10`). Desde então há alterações locais não registadas aqui
    (QBE, janelas destacáveis, novo visual).
-   **Visual:** novo tema GTK4/Adwaita **escrito mas não compilado nem
    testado** (`tema.rs`, `widgets.rs`, `icones.rs`, `ribbon.rs`,
    `area_trabalho.rs`, `estado.rs`, `backstage.rs`, `consulta.rs`,
    `eliminar_obj.rs`, `estrutura.rs`). `navegacao.rs` e `status.rs`
    ainda não foram adaptados.
-   **Âmbito:** alargado à paridade funcional (secção 1). Roteiro em
    `CHECKLIST.md`.
-   **Validação conhecida:** `cargo check --locked` sem avisos;
    `cargo test --locked` com 16/16 testes; build release concluído.
    Estes resultados pertencem ao estado do commit acima e têm de ser
    repetidos depois do novo visual.

## 11. Registo de sessões

Este registo resume marcos do projeto. A descrição detalhada das
tarefas, testes, ficheiros e pendências deve ficar no `CHECKLIST.md`.

-   **2026-11-05:** análise do mock, definição do âmbito e início da
    implementação SQLite.
-   **2026-11-05 a 2026-11-06:** camada SQLite, folha de dados,
    operações de ficheiro, Vista SQL, correção do teclado XIM e Vista
    Estrutura.
-   **2026-11-06 a 2026-11-07:** separadores por objeto, F2, ordenação,
    filtros, procura, CSV, copiar/colar e desfazer/refazer.
-   **2026-11-07:** ribbon e menus simplificados; Totais, Índices,
    Relações e eliminação de objetos.
-   **2026-11-19:** auditoria e limpeza geral; validação de dados;
    identidade e licença; alteração de campos preservando restrições;
    zoom global; UNIQUE/CHECK/AUTOINCREMENT; duplicação de tabelas e
    consultas. Testes, build release, commit/push e tags na checklist.
-   **2026-11-25:** separação entre `PROJETO.md` e `CHECKLIST.md`.
-   **2026-12-02:** mudança de visual para GTK4/Adwaita (10 ficheiros,
    por compilar); toque de cor no ribbon; âmbito alargado à paridade
    funcional; criação do roteiro por fases e decisão dos metadados
    `_accsql_*` (5.14).
-   **2026-12-02 (passo 11):** camada de metadados dos campos
    (`meta.rs` + ligações em `db.rs`); 30/30 testes.
-   **2026-12-03:** seleção múltipla de objetos e eliminação em lote.
-   **2026-12-03 (passo 14):** caixas de verificação Sim/Não na folha de
    dados; 54/54 testes e testes manuais confirmados.
-   **2026-12-03 (passo 15):** seletor de data nos campos Data e
    Data/Hora; 63/63 testes.
-   **2026-12-03 (passo 16):** tipo Hora, seletor de hora e de
    data/hora, tipos nas consultas; 69/69 testes e testes manuais
    confirmados.
-   **2026-12-03 (passo 18):** localizar e substituir; 81/81 testes e
    testes manuais confirmados.
-   **2026-12-03 (passo 19):** linha de totais; 87/87 testes e testes
    manuais confirmados.
-   **2026-12-03 (passo 17):** mensagens claras ao eliminar campos
    protegidos pelo esquema (consultas, chave primária, UNIQUE,
    índices); 73/73 testes e testes manuais confirmados.
-   **2026-12-03 (passo 13):** tamanho máximo do texto na validação e
    nomes dos tipos em português; por compilar e testar.
-   **2026-12-03 (passo 12):** painel de propriedades do campo (legenda,
    descrição, alinhamento) na Vista Estrutura, com efeito na folha de
    dados; validado à mão (a dica do cabeçalho é desenhada à mão).
-   **2026-12-17:** alinhada a documentação: referência única ao produto
    de origem como inspiração funcional/visual; código, motor, ícones e
    textos próprios.
-   **2026-12-17 (QBE):** primeira fatia vertical concluída (critérios e
    linha «Ou», operadores em português, SQL corrigido, alternância de
    vistas sem perder o desenho). Alterados: `qbe.rs`, `estado.rs`,
    `consulta.rs`, `estrutura.rs`, `CHECKLIST.md`. 90/90 testes; por
    testar à mão.
-   **2026-12-17 (relações):** janela gráfica com caixas arrastáveis,
    criação por arrastar de campo, edição de ações e indicação 1/∞.
    Alterados: `relacoes.rs`, `db.rs`, `CHECKLIST.md`. 92/92 testes;
    por testar à mão.
