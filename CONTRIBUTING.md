# Contribuindo
Leia AGENTS.md antes de modificar o projeto. Abra uma issue para discutir escopo e critérios de aceitação. Use somente dados sintéticos.

Faça fork, configure upstream e sincronize develop. Crie uma branch feat/*, fix/* ou docs/* a partir de upstream/develop. Commits pequenos e descritivos são bem-vindos mesmo antes da homologação. Abra PR para develop, não main. Não incremente a versão estável a cada correção.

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

Separar assunto, corpo e rodapés por linhas em branco. Usar corpo quando necessário para explicar motivação, impacto e limitações. Referenciar issues reais, por exemplo `Refs #25` (não inventar números). Em PRs para develop, usar referência sem fechamento automático; reservar `Closes #25` para integração na branch padrão main quando a issue estiver efetivamente resolvida. Títulos de PR seguem a mesma convenção. Commits não implicam nova versão oficial nem homologação.

Antes de commitar, revise status e diff staged, selecione apenas arquivos da tarefa e preserve trabalho alheio. Não faça push, merge ou publicação no repositório oficial sem permissão. Para agentes, as regras operacionais completas estão em AGENTS.md.
