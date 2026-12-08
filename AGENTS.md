# AGENTS.md — Editor XML APLIC

## Contexto e objetivo
Aplicativo desktop especializado em arquivos DATAPACKET do APLIC/TCE-MT. Priorizar integridade dos dados, simplicidade, desempenho e portabilidade. A documentação consolidada em 0.6.1 é mantida a cada entrega e descreve o comportamento vigente. Não depende de conversas anteriores com IA.

## Leia antes de trabalhar
- [README](README.md): execução, compilação e escopo.
- [Funcionalidades](docs/FUNCIONALIDADES.md): contrato de comportamento, regras e atalhos.
- [Arquitetura](docs/ARQUITETURA.md): módulos, estado e pontos críticos.
- [Decisões](docs/DECISOES.md): restrições e justificativas vigentes.
- [Testes](docs/TESTES.md): validação e regressões relevantes.
- [Changelog](CHANGELOG.md): histórico de entregas, não especificação atual.
- [Roadmap](docs/ROADMAP.md): ideias não autorizadas para implementação automática.

Leia este arquivo e os trechos pertinentes dos documentos antes de alterar código. Confirme a implementação no código-fonte; divergências devem ser explicitadas e resolvidas conforme o escopo aprovado, não escondidas. Não presuma que documentação equivale a teste executado.

## Restrições obrigatórias
- Custo financeiro de infraestrutura: R$ 0,00. Manter repositório público e runner GitHub padrão gratuito; proibir larger runners, serviços pagos e consumo sujeito a cobrança. Antes de habilitar artefatos ou outro recurso sujeito a franquia, mantenedor confirma orçamento de bloqueio de gastos zero e condições gratuitas aplicáveis. Se políticas ou visibilidade mudarem, interromper uso afetado e revisar. Não habilitar cobrança, contratar recursos ou alterar orçamento/permissões por conta própria.
- Windows 10/11 Intel/AMD, executáveis x86 e x64; Linux é somente host de desenvolvimento/build. Rust, Win32 nativo, estilo Clássico único, alto contraste respeitado.
- Compilar pelo Docker/BuildKit; distribuir EXE portátil sem DLLs de terceiros ou instalação adicional. Não migrar para frameworks web, adicionar tema, Linux ou dependências sem autorização e justificativa.
- Manifesto APLIC: respeitar ADR-018; gerar MD5 dos bytes no disco de todos os XMLs da pasta, não substituir manifesto em falha, não usar MD5 para segurança. Verificar é somente leitura, informa situação por arquivo e mantém a comparação canônica global; nunca declarar manifesto inválido como conferido.
- Duplicidade: respeitar ADR-019; comparar valores atuais exatos, distinguir ausente/vazio, nunca excluir automaticamente; manter um sobrevivente visível na ordem lógica do XML ao marcar excedentes por qualquer critério; alertar sobre diferenças fora das chaves na opção por critério.
- Listas e marcação em massa: respeitar ADR-020; igualdade textual, extração sem inferir chaves oficiais, somente IDs filtrados, preservar marcas ocultas e não excluir automaticamente.
- Inserção e duplicação: respeitar ADR-021; incluir todos os atributos declarados (mesmo vazios), sem checkbox de presença; quatro posições, início por padrão; preservar IDs e ordem lógica, sem alterações nos originais nem gravação implícita.
- Não reformatar o XML salvo, alterar atributos não editados ou converter identificadores em números. Não mudar a política de encoding sem autorização. Não testar sobre arquivos reais do usuário: usar dados sintéticos ou cópias autorizadas.
- Não implementar roadmap, refatorações amplas ou mudanças não solicitadas. Preservar funcionalidades, atalhos, foco e desempenho existentes.
- Manter artefatos de trabalho dentro da raiz do projeto: `dist/` para builds e `_temp/` para temporários descartáveis. Remover apenas temporários próprios após a tarefa; não apagar dados, builds do usuário ou alterações alheias. Não publicar XMLs reais, logs sensíveis ou temporários no GitHub, artefatos ou pacotes.

## Usabilidade e navegação pelo teclado
- Priorizar fluxos de trabalho utilizáveis integralmente pelo teclado, sem exigir alternância constante entre mouse e teclado. Toda funcionalidade nova ou alterada deve oferecer acesso, navegação, edição, confirmação e cancelamento por teclado, com foco visível e ordem de navegação previsível.
- Em tabelas e formulários tabulares, privilegiar edição direta na célula quando viável; evitar deslocamentos de foco e etapas intermediárias desnecessárias. Preservar atalhos nativos de edição de texto e distinguir navegação entre registros/campos de movimentação do cursor dentro de um editor.
- Restaurar o foco ao controle apropriado após diálogos e operações; não confirmar registros ou descartar alterações involuntariamente. Manter suporte ao mouse, DPI e alto contraste.
- Incluir cenários de uso sem mouse nos critérios de aceitação e testes manuais de funcionalidades de interface; não declarar esses cenários homologados sem evidência.

- Antes de implementar edição tabular, consultar a seção **Padrão de edição inline** em `docs/ARQUITETURA.md` e `App::edit_cell`, `App::commit`, `App::cancel_edit`, `App::grid_key`, `App::next_edit_field` e o loop `win::run` em `src/main.rs`. A janela de inserção/duplicação (`src/win/insert_row_dialog.rs`, `Form::begin/finish/step`) é a referência para formulários com rascunho. Reaproveitar a técnica existente em vez de inventar outro fluxo; Enter/F2 inicia, Enter confirma, Esc cancela a célula, Tab confirma e navega. Não misturar o rascunho do modal com o histórico do documento.

- Organizar menus por responsabilidade, com separadores e mnemônicos únicos; manter ações de filtros, duplicidades e marcações em menus independentes. Não reintroduzir Filtrar coluna selecionada sem autorização.

## Fluxo para funcionalidades, bugs e issues
1. Identificar objetivo, escopo, critérios de aceitação e reprodução (quando houver bug). Inspecionar estado atual e diferenças locais; não sobrescrever trabalho alheio.
2. Consultar regras, ADRs e testes afetados. Localizar funções e módulos reais; evitar duplicação de estado.
3. Implementar incrementalmente. Em bugs, corrigir causa e acrescentar teste de regressão quando viável. Considerar ambos os modos de tabela, filtros, encoding, histórico e foco quando pertinentes.
4. Seguir o fluxo GitHub abaixo. Build local gera Cargo.lock automaticamente apenas se ausente; na CI a ausência é erro. Se desatualizado, executar ./generate-lockfile.sh intencionalmente; revisar, versionar e usar --locked. Registrar testes reais e pendências.
5. Atualizar somente documentos afetados e registrar mudança no CHANGELOG. Alterações funcionais: FUNCIONALIDADES e testes pertinentes; arquitetura: ARQUITETURA e decisão relevante; build: README; sugestões: ROADMAP. Correções que mudam comportamento também atualizam FUNCIONALIDADES.
6. SemVer: patch para correções, minor para funcionalidades significativas, major para incompatibilidades após 1.0; durante desenvolvimento manter a versão pretendida com sufixo de desenvolvimento; identificar tentativas pelo SHA do commit e, quando disponível, número da build, sem incrementar versão por tentativa. Cargo.toml é fonte da versão; manter Cargo.lock sincronizado. Registrar mudanças em Unreleased e fechar a seção somente ao preparar release oficial.
7. Entregar resumo, arquivos alterados, validações realmente executadas, pendências e instrução de build. Informar branch, SHA, links da issue e PR e comandos de atualização/compilação. GitHub é a fonte oficial; ZIP de código-fonte somente excepcionalmente, se solicitado explicitamente, sem .git, dados reais ou binários; verificar integridade e preservar permissões.

## Fluxo oficial integrado ao GitHub
- Antes de implementar, consultar a develop atualizada e documentação vigente; registrar escopo aprovado e critérios de aceite em issue real (reutilizar existente). Uma branch temporária por tarefa, a partir da develop; não criar outra branch para corrigir a mesma implementação.
- Para novas branches de tarefa, criar ou identificar a issue antes da branch. Nome obrigatório: `<numero-issue>/<tipo>/<descricao>`, com número decimal preenchido com zeros à esquerda até no mínimo quatro dígitos, tipo em inglês minúsculo (feat, fix, docs, build, ci, chore etc.) e descrição curta em português, minúscula, sem acentos, com palavras separadas por hífen. Exemplos: `0005/build/script-publicacao`, `0007/ci/integracao-continua`, `0011/feat/substituicao-em-massa` (ilustrativos). Usar o número real da issue, não o do PR nem contador próprio. A ordem lexicográfica acompanha a criação das issues enquanto os prefixos tiverem a mesma largura; números podem saltar porque issues e PRs compartilham a sequência. Exceções: `main`, `develop` e branches de preparação `release/<versao>` (ex.: `release/0.11.0`). Branches existentes antes da adoção não serão renomeadas; correções permanecem na mesma branch.
- Após autorização do fluxo completo, criar a issue/branch, implementar, atualizar documentação, executar validações disponíveis, commitar e enviar à branch remota. Abrir Draft PR para develop após os primeiros commits relevantes, referenciando a issue com Refs.
- Informar branch e SHA para o mantenedor baixar, compilar e homologar no Windows; quando o CI disponibilizar artefatos, informar também execução e SHA efetivamente compilado. Corrigir problemas solicitados na mesma branch e no mesmo Draft PR; registrar evidências e pendências. Se a base ou o código testado mudar de forma relevante, repetir validações pertinentes.
- Somente após homologação (ou revisão documental para tarefa sem efeito funcional) e autorização, marcar Ready for review. Merge na develop apenas com autorização e checks/revisões exigidos aprovados, por Squash and merge. Excluir branch temporária somente após merge confirmado e autorização. Registrar PR, SHA integrado e evidências na issue; fechá-la como concluída após confirmar o merge e atendimento integral dos critérios de aceite. A autorização do merge da tarefa homologada inclui esse encerramento. Manter abertas tarefas incompletas; não aguardar a release para fechar tarefas concluídas.
- Release é tarefa separada: preparar Cargo.toml, Cargo.lock e CHANGELOG, homologar o conjunto, abrir PR develop → main e integrar com Merge commit quando autorizado. Tags e publicação oficiais somente por autorização expressa; CI definida em `.github/workflows/ci.yml`; confirmar execução e check efetivo antes de afirmar sucesso. Release automatizada é tarefa separada (`.github/workflows/release.yml`, ADR-031). Na publicação automática, o merge commit develop → main pelo proprietário, com versão estável crescente e linhas exatas `PUBLICAR AUTOMATICAMENTE vX.Y.Z` e `LICENCIAMENTO E HOMOLOGACAO APROVADOS vX.Y.Z` no corpo do PR, constitui autorização específica da versão. Confirmar direitos/licenças e custo zero antes do merge. O modo manual publish continua exigindo RELEASE_PUBLISH_ENABLED e confirmação literal de tag/SHA; validate não publica.
- Sem acesso GitHub ou permissão suficiente, informar o bloqueio; não simular operações nem voltar ao ZIP como fluxo padrão.

## Convenções de commits (obrigatórias)
Adotar [Conventional Commits 1.0.0](https://www.conventionalcommits.org/pt-br/v1.0.0/): `tipo(escopo): descrição` ou `tipo: descrição`. Tipos e escopos em inglês, minúsculos; descrição em português, concisa, no infinitivo, sem ponto final. Escopo opcional, preferível quando identifica o módulo. Usar `!` e/ou rodapé `BREAKING CHANGE:` para mudanças incompatíveis, explicando impacto e migração.

Tipos: `feat` (funcionalidade), `fix` (bug), `docs` (documentação), `style` (formatação sem mudança de comportamento), `refactor` (reestruturação sem mudança funcional), `perf` (desempenho), `test` (testes), `build` (compilação/dependências), `ci` (automação), `chore` (manutenção), `revert` (reversão). Escopos preferenciais, não exaustivos: `xml`, `editor`, `grid`, `filters`, `duplicates`, `hash`, `history`, `records`, `ui`, `keyboard`, `build`, `deps`, `release`, `github`, `agents`, `updater`.

Exemplos:
```text
feat(hash): adicionar cores por situação dos arquivos
fix(hash): corrigir pintura das células da tabela
feat(records): permitir inserção de registros XML
fix(keyboard): restaurar foco após fechar diálogo
perf(xml): otimizar abertura de arquivos grandes
docs(agents): documentar regras de versionamento
build(deps): gerar Cargo.lock automaticamente
ci(release): automatizar publicação dos executáveis
chore(release): preparar versão 0.11.0
```

Separar assunto, corpo e rodapés por linhas em branco. Usar corpo quando necessário para explicar motivação, impacto e limitações. Referenciar issues reais, por exemplo `Refs #25` (não inventar números). Em PRs para develop, usar `Refs #25`, sem depender de fechamento automático. Após homologação e merge confirmado, registrar PR, SHA integrado e validação na issue e fechá-la como concluída se todos os critérios de aceite estiverem atendidos; manter abertas tarefas incompletas. A publicação é rastreada pelo CHANGELOG, PR de release e tag, sem reabrir issues concluídas apenas por falta de publicação. Títulos de PR seguem a mesma convenção. Commits não implicam nova versão oficial nem homologação.

## Operações Git por agentes de IA
- Antes de operar, conferir branch, `git status --short`, `git diff` e `git diff --cached`; identificar alterações preexistentes e staged. Não sobrescrever nem incluir trabalho do usuário ou de outra tarefa sem autorização; se não for possível separar com segurança, parar e informar.
- Criar commits pequenos e coerentes, incluindo código, testes e documentação necessários à mesma mudança. Selecionar caminhos/hunks explicitamente; revisar o diff staged antes do commit. Não usar `git add .` indiscriminadamente. Não incluir XMLs reais, dados pessoais, segredos, binários ou temporários; versionar Cargo.lock quando pertinente.
- Realizar commit apenas quando solicitado ou autorizado. Aprovação explícita de implementação pelo fluxo oficial completo inclui issue, branch temporária, commits, push e Draft PR; pedido de análise, discussão ou alteração sem essa autorização não implica escrita remota. Trabalhar em branch temporária a partir de develop; não commitar diretamente em main/develop sem autorização excepcional (incluindo importação inicial). Não criar commits vazios ou atribuir autoria falsa.
- Não realizar push fora do escopo autorizado; merge, exclusão de branch, tags e publicação de releases exigem autorização específica. Não alterar permissões ou proteções. Nunca usar force push, reset destrutivo, clean destrutivo, amend/rebase que reescreva histórico ou descartar alterações alheias sem autorização explícita. Não contornar hooks ou checks.
- Registrar testes realmente executados, falhas e pendências, sem declarar sucesso inexistente. Após commit, conferir hash, mensagem e status; informar arquivos incluídos, alterações restantes e se houve push. Não incrementar versão estável a cada commit. Se não houver acesso ao repositório, informar a limitação e não simular commits.

## Manutenção documental
Manter os oito Markdown técnicos originais e os documentos comunitários autorizados. Não criar PRD, ADR avulso ou história para cada bug. Usar ADRs compactos no DECISOES e IDs de regressão no TESTES. Remover instruções obsoletas das referências atuais, preservando mudanças históricas no CHANGELOG. Só criar outro documento quando houver necessidade concreta e autorização. Não registrar planos como funcionalidades prontas.

## Critério de conclusão
Escopo atendido, código e documentação coerentes, regressões pertinentes verificadas ou explicitamente pendentes, nenhuma alteração não autorizada, versão e estado da branch consistentes. Nunca afirmar compilação, teste ou homologação sem evidência.
