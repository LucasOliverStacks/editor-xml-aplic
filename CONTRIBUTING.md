# Contribuindo
Leia AGENTS.md antes de modificar o projeto. Abra uma issue para discutir escopo e critérios de aceitação. Use somente dados sintéticos.

## Fluxo colaborativo
GitHub é a fonte oficial. Colaboradores externos fazem fork e sincronizam upstream/develop; colaboradores autorizados podem trabalhar no repositório oficial. Crie uma branch por tarefa aprovada, a partir de develop atualizada.

Para novas branches de tarefa, criar ou identificar a issue antes da branch. Nome obrigatório: `<numero-issue>/<tipo>/<descricao>`, com número decimal preenchido com zeros à esquerda até no mínimo quatro dígitos, tipo em inglês minúsculo (feat, fix, docs, build, ci, chore etc.) e descrição curta em português, minúscula, sem acentos, com palavras separadas por hífen. Exemplos: `0005/build/script-publicacao`, `0007/ci/integracao-continua`, `0011/feat/substituicao-em-massa` (ilustrativos). Usar o número real da issue, não o do PR nem contador próprio. A ordem lexicográfica acompanha a criação das issues enquanto os prefixos tiverem a mesma largura; números podem saltar porque issues e PRs compartilham a sequência. Exceções: `main`, `develop` e branches de preparação `release/<versao>` (ex.: `release/0.11.0`). Branches existentes antes da adoção não serão renomeadas; correções permanecem na mesma branch.

1. Implemente, documente, faça commits incrementais e push na sua branch. Abra Draft PR para develop após os primeiros commits relevantes; referencie a issue.
2. Registre testes, build e limitações. O mantenedor baixa a branch e homologa no Windows (ou revisa a documentação em tarefas sem efeito funcional).
3. Corrija problemas na mesma branch e no mesmo Draft PR. Identifique a build pelo SHA e número de execução, quando disponível; não incremente versão a cada tentativa.
4. Após homologação e autorização, marque Ready for review. Com checks e revisões exigidos aprovados, o mantenedor autoriza Squash and merge na develop; exclusão de branch após confirmação do merge e autorização. Após a integração e atendimento dos critérios de aceite, o mantenedor registra PR, commit e validação na issue e a encerra como concluída; não é necessário aguardar release.
5. Releases são separadas: PR develop → main com Merge commit, após preparação e homologação final; tags e publicação exigem autorização.

Não use ZIP de código-fonte como entrega habitual; obtenha alterações via Git. ZIP excepcional somente sob solicitação.

Execute ./build.sh (gera o lockfile localmente se ausente); se desatualizado, execute ./generate-lockfile.sh e repita a build; revise Cargo.lock e informe resultados reais, incluindo limitações dos testes. Teste a interface no Windows. Nunca envie XMLs reais, credenciais, executáveis ou logs sensíveis. Alterações devem ser compatíveis com The Unlicense e respeitar licenças de terceiros.

O mantenedor decide integração e releases; contribuições não implicam obrigação de suporte.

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

Antes de commitar, revise status e diff staged, selecione apenas arquivos da tarefa e preserve trabalho alheio. Não faça push, merge ou publicação no repositório oficial sem permissão. Para agentes, as regras operacionais completas estão em AGENTS.md.
