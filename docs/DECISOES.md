# Decisões técnicas (ADRs compactos)

Decisões aceitas para a base atual, consolidadas retrospectivamente em 0.6.1. IDs estáveis; novas decisões relevantes entram neste arquivo, com contexto, decisão e consequências. Se substituída, marcar status e referenciar sucessora; não apagar histórico. Não são autorizações para alterações de escopo.

| ID | Decisão (status: aceita) | Contexto e consequências |
|---|---|---|
| ADR-001 | Rust | Aplicativo pequeno e rápido; núcleo com tipos seguros, fronteira Win32 unsafe exige cuidado. |
| ADR-002 | Win32 nativo | Evitar runtime web/toolkit externo e manter integração Windows; custo de FFI e UI manual. |
| ADR-003 | Somente Windows | Linux considerado e descartado para execução; manter foco na plataforma de uso, sem segunda UI. |
| ADR-004 | Docker/BuildKit | Host de desenvolvimento não precisa Rust/MinGW instalados; build depende de Docker e dependências baixadas. |
| ADR-005 | EXEs portáteis x86 e x64 | Compatibilidade Windows 10/11 Intel/AMD; sem instalador e sem distribuição de bibliotecas de terceiros. Testar ambos. |
| ADR-006 | Patches no XML original | Evitar reserialização e preservar campos textuais, metadados e formatação; intervalos estáveis e escaping corretos são essenciais. Conversão de encoding é exceção confirmada. |
| ADR-007 | Salvamento explícito | Alterações em memória até salvar; cancelar sem releitura, atualizar relê disco. Temporário sincronizado e comparação externa reduzem risco sem eliminar corrida. |
| ADR-008 | Cursor e marcações independentes | Evitar exclusão acidental e seleção visual ambígua; IDs estáveis durante filtros/sort, exclusão apenas de marcados visíveis. |
| ADR-009 | RichEdit somente leitura | Prévia nativa sem nova dependência; não é editor de código completo. |
| ADR-010 | RTF em lote e cache | Coloração trecho a trecho era lenta; usar EM_STREAMIN correto, fallback simples e invalidar cache nas mutações. Não adicionar Scintilla sem decisão explícita. |
| ADR-011 | Double buffering e invalidação parcial | Evitar cintilação ao navegar; repaint total reservado a reconstrução/rolagem quando necessário. |
| ADR-012 | Clássico único | Temas escuro/sistema removidos em 0.4.5 e Moderno/Compacto removidos em 0.5.5; reduzir combinações e manutenção. Alto contraste continua suportado. Preferências antigas não são apagadas. |
| ADR-013 | Ícones desenhados com GDI | Pictogramas incorporados ao código, sem fonte/arquivo externo, estado desabilitado visível; menus textuais. |
| ADR-014 | Modelo compartilhado entre visualizações | Record View e tabela trabalham sobre mesmo Xml; sem sincronização de cópias independentes. |
| ADR-015 | Histórico incremental | Guardar mudanças de célula e IDs de exclusão, não snapshots de XML; limpar ao salvar/recarregar/descarte. |
| ADR-016 | Histórico limitado | Até 1000 operações e ~16 MiB de ações; orçamento aproximado, não limite de memória do processo. Operação excessiva quebra cadeia. |
| ADR-017 | Documentação enxuta | Oito documentos com responsabilidades distintas; ADRs agrupados, histórico no CHANGELOG, regressões no TESTES, sem arquivos por pequena tarefa. |

| ADR-018 | Manifesto APLIC via MD5/BCrypt | Correspondência observada do DIARIA.XML entre HASH.exe e Get-FileHash MD5. Compatibilidade legada, não assinatura ou segurança criptográfica. Formato canônico ASCII/CRLF conforme amostra; todos os XMLs da pasta, geração explícita, leitura dos bytes no disco e publicação temporária. Sem dependência externa. Homologação no pré-validador pendente. |

## Alterações de decisão
O suporte Linux, estilos alternativos, modo escuro e migração para frameworks web estão fora do escopo atual. Reabrir uma decisão requer autorização explícita, avaliação de impacto, atualização deste registro e das referências pertinentes. Dependências diretas existentes são justificadas por parsing XML, encoding e salvamento temporário; nenhuma nova dependência sem avaliar tamanho, segurança, manutenção e distribuição.

## ADR-019 — Duplicidade por chave configurável
**Status:** Aceita (0.8.0). **Contexto:** erros de chave duplicada do APLIC variam conforme o leiaute. **Decisão:** oferecer comparação exata de uma, várias ou todas as colunas via agrupamento em memória, sem inferir chaves oficiais, sem normalizar valores ou alterar XML. Separar filtro de exclusão; oferecer marcação segura em grupos integralmente iguais e, desde 0.8.1, marcação pelo critério selecionado com aviso explícito de possíveis divergências; preservar o primeiro membro visível em ordem original (ordem lógica do XML a partir de ADR-021/0.10.0) e confirmar substituição das marcações. **Consequências:** funciona genericamente e sem dependências; usuário deve escolher a chave e decidir exclusões divergentes. Agrupamento altera apenas a apresentação, não a ordem gravada. A homologação oficial permanece necessária.


## ADR-020 — Filtros por lista, extração textual e marcação em massa
**Status:** Aceita (0.9.0). **Contexto:** erros CDP retornam múltiplos identificadores que podem já existir na base do TCE; localizar e marcar centenas manualmente é ineficiente. **Decisão:** operadores de pertinência exata com HashSet, entradas por linha/vírgula, extração genérica pelo nome da coluna, sem SQL nem consulta externa. Transferência explícita após conferência; marcação em massa apenas no conjunto filtrado, com cabeçalho de três estados e atalhos; não excluir automaticamente. **Consequências:** reduz trabalho externo, preserva identificadores e integridade; usuário confirma a pertinência e eventual exclusão. Homologação GUI e desempenho pendentes.


### ADR-021 — Inserção de registros com preservação da estrutura XML
**Status:** Aceita (0.10.0). **Contexto:** APLIC exige todos os atributos declarados em cada registro novo, inclusive vazios; edição deve continuar pontual. **Decisão:** formulário dinâmico textual, inclusão integral de campos declarados e extras já reconhecidos, sem presença opcional, sem alteração automática de originais/metadados. Duplicar copia valores atuais e completa atributos ausentes na cópia. Quatro posições, início por padrão; inserções consecutivas na mesma posição conservam ordem de confirmação. IDs estáveis independentes da ordem lógica e visual, origens/intervalos opcionais explícitos. Inserções e exclusões reversíveis, filtros e duplicidades operam sobre novos ativos; sobrevivente de duplicidades pela ordem lógica. Gravação por patches, tratando ROWDATA vazio/autocontido, sem reserialização total. **Consequências:** mantém arquitetura Rust/Win32, dependências e build atuais; nenhum valor ou identificador de negócio é criado automaticamente; validação APLIC continua externa. Testes e builds executados no ambiente Docker do responsável, homologação Windows pendente nesta entrega.

### ADR-022 — Usabilidade keyboard-first e edição inline
**Status:** Aceita (0.10.1). **Contexto:** formulário de inserção exigia alternância entre lista e EDIT inferior, embora a grade principal já possua edição inline. **Decisão:** priorizar operações completas pelo teclado, preservar suporte a mouse e atalhos nativos, reutilizar a técnica de EDIT sobre subitem do ListView; separar confirmação de célula de confirmação de registro. Referências técnicas em ARQUITETURA, seção Padrão de edição inline. **Consequências:** menos deslocamentos de foco e controles; testes manuais devem cobrir teclado, pesquisa, rolagem, DPI e alto contraste. Nenhuma alteração no modelo XML ou dependências.

### ADR-023 — Menus por responsabilidade
**Status:** Aceita (0.10.2). **Decisão:** separar Filtros, Duplicidades e Marcações em menus independentes com mnemônicos distintos e separadores; retirar o comando Filtrar coluna selecionada por solicitação do responsável. Preservar IDs e regras das demais operações; não refatorar o núcleo de filtros.

### Complemento ADR-018 — diagnóstico individual (0.10.3)

Verificar permanece somente leitura e mantém a exigência global de igualdade byte a byte com o manifesto canônico. O relatório individual associa nomes normalizados e distingue conteúdo divergente, XML não registrado, arquivo ausente e falta de TXT. Manifestos ambíguos ou inválidos são rejeitados explicitamente. Não interpretar nomes do manifesto como caminhos. Renovar o snapshot antes de cada ação explícita, sem reduzir as proteções durante o cálculo e a geração. MD5 permanece apenas para interoperabilidade APLIC.

## ADR-024 — Desenvolvimento público e lockfile
Fluxo main/develop, branches temporárias e PRs; identificação de tentativas -dev.N adotada inicialmente, substituída pelo ADR-027 no fluxo integrado; tags apenas para entregas aprovadas. Lockfile real versionado, Docker com --locked. The Unlicense para código próprio autorizado; conferir direitos e avisos antes de publicar. CI/CD será configurado posteriormente.

## ADR-025 — Geração inicial automática do lockfile
Build local gera Cargo.lock apenas quando ausente, pelo script Cargo existente. CI=true ou CI=1 exige lockfile versionado; Docker mantém --locked. Falhas de geração interrompem a build; atualizações de resolução são intencionais.

## ADR-026 — Conventional Commits e operações Git por agentes
**Status:** Aceita (0.11.0-dev.3). **Contexto:** histórico público precisa ser legível e contribuições humanas e de IA precisam seguir o mesmo padrão. **Decisão:** Conventional Commits 1.0.0, tipos e escopos em inglês, descrição em português; commits pequenos, revisão de status/diff/staging, referências reais a issues e títulos de PR no mesmo padrão. AGENTS.md define limites de autorização para commit, push, merge, tags e operações destrutivas; CONTRIBUTING.md documenta a convenção para colaboradores. **Consequências:** nenhuma ferramenta ou dependência nova; validação automatizada de mensagens poderá ser avaliada posteriormente, sem alterar o versionamento por entregas oficiais.

## ADR-027 — Desenvolvimento integrado ao GitHub
**Status:** Aceita e integrada na develop (PR #2, Refs #1); complementada pelo ADR-028 quanto ao encerramento de issues. **Contexto:** entregas ZIP deixaram de ser necessárias com acesso autorizado ao repositório. **Decisão:** GitHub é fonte oficial; issue e uma branch por tarefa a partir de develop, commits/push autorizados e Draft PR após primeiros commits relevantes. Homologação pelo mantenedor, correções na mesma branch e PR; Ready for review somente após homologação e autorização. Squash and merge na develop; Merge commit de develop para main em release separada. Merge, exclusão de branch, tags e publicação exigem autorização específica. Identificar tentativas por SHA e número de build quando disponível, sem incremento de versão por correção. ZIP excepcional somente se solicitado. **Consequências:** substitui a parte de entregas e identificação de tentativas do ADR-024, preserva ADR-026 e segurança Git; CI/CD e proteções ainda pendentes. Nenhuma alteração funcional ou de dependência.

### Complemento ADR-027 — Nomenclatura de branches (Refs #3)
Para novas branches de tarefa, criar ou identificar a issue antes da branch. Nome obrigatório: `<numero-issue>/<tipo>/<descricao>`, com número decimal preenchido com zeros à esquerda até no mínimo quatro dígitos, tipo em inglês minúsculo (feat, fix, docs, build, ci, chore etc.) e descrição curta em português, minúscula, sem acentos, com palavras separadas por hífen. Exemplos: `0005/build/script-publicacao`, `0007/ci/integracao-continua`, `0011/feat/substituicao-em-massa` (ilustrativos). Usar o número real da issue, não o do PR nem contador próprio. A ordem lexicográfica acompanha a criação das issues enquanto os prefixos tiverem a mesma largura; números podem saltar porque issues e PRs compartilham a sequência. Exceções: `main`, `develop` e branches de preparação `release/<versao>` (ex.: `release/0.11.0`). Branches existentes antes da adoção não serão renomeadas; correções permanecem na mesma branch. A convenção facilita rastreabilidade e ordenação por nome, não garante a ordem de criação efetiva das branches nem altera a ordenação escolhida pela interface do GitHub.

## ADR-028 — Encerramento de issues após integração
**Status:** Aceita para o fluxo aprovado (Refs #3). **Contexto:** manter tarefas homologadas abertas até publicação acumula issues que já estão concluídas. **Decisão:** PRs para develop referenciam issues com Refs; após merge autorizado e confirmado, registrar PR, SHA integrado e evidências de validação, fechar manualmente como completed quando todos os critérios de aceite forem atendidos. Tarefas incompletas permanecem abertas. A autorização do merge da tarefa homologada inclui o encerramento da issue concluída. A publicação é rastreada por CHANGELOG, PR de release e tag; não reabrir issues apenas porque a versão ainda não foi publicada. **Consequências:** complementa ADR-026 e ADR-027, substitui a regra anterior de aguardar integração na main; não altera SemVer, código ou processo de release.

## ADR-029 — Metadados de compilação (Refs #5)
**Status:** Aceita para implementação; homologação pendente. **Decisão:** manter SemVer em Cargo.toml; capturar SHA e estado Git no host, dados reais de execução quando disponíveis, UTC e compilador no build. Não inventar identificadores locais, não transportar .git nem dados pessoais. Janela Sobre nativa com SHA curto e cópia completa. Releases futuras devem exigir checkout limpo e SHA conhecido. Sem novas dependências ou alteração de versão; CI/release em tarefas separadas.
