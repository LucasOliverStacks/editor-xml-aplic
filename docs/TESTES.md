# Testes e homologação

## Procedimento e evidência
Usar dados sintéticos ou cópias autorizadas, nunca XML real original. Colocar fixtures temporárias em `_temp/`, sem distribuí-las. Testes de biblioteca rodam dentro de `sh build.sh` (Dockerfile executa `cargo test --lib` antes dos dois builds release). Teste de GUI requer Windows; compilação cruzada não comprova comportamento gráfico. Registrar versão, ambiente/arquitetura, DPI, comando, resultado, evidência e pendências no resumo da tarefa. Checklist abaixo é roteiro, não resultado já aprovado. No fluxo GitHub, o mantenedor baixa a branch temporária, registra o SHA (`git rev-parse HEAD`), roda `./build.sh` com Docker e homologa os EXEs no Windows. Registre resultado e pendências no mesmo Draft PR; correções geram novos commits na mesma branch e exigem revalidação pertinente. Somente após homologação e autorização marcar Ready for review; merge depende das revisões/checks exigidos e autorização. Tarefas exclusivamente documentais exigem revisão do diff e coerência, não homologação visual sem efeito funcional. CI e publicação automatizada ativos; consultar as evidências registradas em REG-034 a REG-049 e confirmar resultados de cada nova execução GitHub. ZIP não é a entrega habitual.

### Testes automatizados existentes
| Módulo | Cobertura |
|---|---|
| lib.rs | roundtrip sem alteração, escape e exclusão, pesquisa, prévia parseável, ciclo de ordenação, descarte de valores e registros |
| filters.rs | grupos E/OU, filtros por coluna, zeros à esquerda, comparações numéricas e ausência de mutação |
| syntax.rs | offsets UTF-16, aspas, Unicode/emoji, CDATA, escapes RTF e comandos de cor |
| hash.rs | enumeração, extensão, exclusão de subpastas/PDF, ordem e formato; teste Windows de MD5 conhecido, manifesto e preservação após mudança de pasta |
| history.rs | edição/exclusão múltipla, undo/redo, nova edição limpa redo, limite de operações e clear |

Não há suíte automatizada de GUI ou benchmark no pacote atual. Teste de orçamento em history.rs verifica bytes dentro do limite após ações pequenas; cenário de ação individual acima do orçamento é recomendado, não cobertura comprovada.

### Fixture mínima sugerida (criar em _temp/)
```xml
<?xml version="1.0" encoding="UTF-8"?>
<DATAPACKET><METADATA><FIELDS><FIELD attrname="ID"/><FIELD attrname="NOME"/><FIELD attrname="VALOR"/></FIELDS></METADATA><ROWDATA>
  <ROW ID='00001214' NOME="João &amp; Ana" VALOR="1500.00"/>
  <ROW ID="00001215" NOME="Cuiabá" VALOR="2300.00"/>
  <ROW ID="00001216" NOME=""/>
</ROWDATA></DATAPACKET>
```
Gerar variações com BOM, CRLF, entidades, atributos faltantes, valores longos, emoji, várias colunas e muitos registros; cópia com bytes CP1252 e declaração UTF-8 para testar reparo. Não usar dados pessoais reais. Comparar bytes com ferramenta adequada antes/depois, não apenas visualmente.

## Regressões de interface
| ID | Passos e resultado esperado |
|---|---|
| REG-001 | Selecionar célula, Delete sem marcas, Enter no aviso, usar setas sem mouse; repetir Record View e cancelar confirmação/ajuda. Foco volta ao cursor. |
| REG-002 | Digitar `00001214` continuamente na pesquisa, apagar, colar, obter zero resultados e limpar; foco permanece no input, inclusive Record View. |
| REG-003 | Segurar setas em grade grande, cruzar página, Home/End, rolar horizontalmente; evitar flashes de apagamento e destaque fantasma. |
| REG-004 | Abrir prévia XML de arquivo pequeno/grande; conferir cores, Unicode, alternar modos várias vezes, alterar valor e conferir prévia atualizada. Fallback simples é aceitável apenas em falha de RichEdit. |
| REG-005 | End, navegar à esquerda até # e checkbox; primeira coluna aparece sem arrastar scrollbar. Espaço marca, # copia e não edita. |
| REG-006 | Editar, verificar Cancelar/Salvar ativos sem hover; cancelar com Não, depois Sim; cores e botões atualizam. |
| REG-007 | Aplicar filtros avançados, conferir Remover filtro ativo sem hover, remover e verificar aparência desabilitada quando vazio. |
| REG-008 | Marcar linha, editar célula, mover cursor: amarelo sobre azul, demais células azuis; desmarcar e restaurar valor; repetir Record View. |
| REG-009 | Tab a partir de dados/#/checkbox, editar registro, navegar Ctrl+setas, voltar à tabela; filtros/ordem preservados; alvo oculto usa alternativa. Tab durante edição não alterna modo. |
| REG-010 | Modal avançado: grupos E/OU, aplicar/cancelar/Esc/X, validação, Tab e foco; owner bloqueado, sem Ctrl+S na janela principal. |
| REG-011 | Editar/colar, desfazer/refazer, excluir múltiplos e desfazer/refazer; nova edição limpa redo; alterações e título coerentes; testar filtro ativo e texto local. |
| REG-012 | Cancelar alterações restaura valores/exclusões sem releitura, mantém filtros, pesquisa, modo e reparo aceito; histórico limpo. |
| REG-013 | Estilo Clássico único, ícones, grade e estado visual em DPI 100%/125%/150%, alto contraste, janela mínima. |
| REG-014 | Duplo clique/Enter/F2, texto visível e alinhado, Esc, clique fora, rolagem e multiline; testar primeira/última coluna editável. |
| REG-015 | Iniciar sem argumento e com XML por argumento: janela principal maximizada; restaurar, minimizar e maximizar novamente; abrir outro XML na mesma instância e conferir que mantém o estado atual. |

| REG-016 | Gerar Hash: pasta sintética com XMLs de extensões variadas, PDF, TXT e subpasta; conferir lista, nomes, MD5 por Get-FileHash, CRLF, último CRLF, ausência de BOM e ordenação. Testar Verificar com manifesto ausente, válido, alterado. Testar foco após fechar. |
| REG-018 | Duplicados: chave simples, composta e integral, ausente versus vazio, maiúsculas, espaços, zeros à esquerda; escopo global/visível, pesquisa de colunas, cancelar modal, filtro vazio, remover filtro, agrupamento e ordenação sem alterar XML. |
| REG-019 | Duplicados: editar chave, excluir, Undo/Redo, Cancelar e Salvar; recalcular grupos; marcação automática segura apenas em grupos integralmente iguais, preservar primeiro visível e confirmar substituição de marcações; testar foco, Record View e hash após salvar. |
| REG-020 | Marcar excedentes pelo critério: grupos com campos divergentes, chave simples/composta/integral, preservar primeiro visível em ordem original mesmo com ordenação, ignorar ocultos, nenhum excedente, cancelar confirmação, substituir marcações anteriores e não alterar XML/histórico. Conferir foco e exclusão explícita. |
| REG-022 | Marcar registros distantes, ativar checkbox/Ctrl+M/menu, conferir contador, marcas e ordem; desmarcar por clique/Espaço (inclusive último), alternar Record View, combinar pesquisa/filtros/duplicados sem alterar grupos, remover filtro e limpar filtros preservando marcas, testar exclusão/undo, salvar e recarregar reiniciando filtro. |
| REG-021 | Modal de duplicados: Selecionar todas marca todas as colunas; Desmarcar todas limpa todas; repetir com pesquisa de campos ativa, limpar pesquisa e conferir itens ocultos; marcar individualmente, pesquisar e retornar; reabrir filtro aplicado e conferir seleção; aplicar e verificar critério. |
| REG-017 | Hash com edição pendente: recusar, salvar, falhar ao salvar. Alterar lista após abrir modal, bloquear XML, retirar permissão, simular falha de gravação e verificar preservação do TXT anterior; testar UNC e homologar no pré-validador. |

## Integridade e persistência (homologação)
- [ ] Sem edições, render preserva bytes UTF-8 válidos (sem reparo); salvar mudança única altera somente intervalo previsto; exclusão remove ROW correto, ordem original mantida.
- [ ] Zeros à esquerda, entidades, aspas simples/duplas, acentos, BOM e quebras de linha sobrevivem; campo ausente não é criado; caracteres inválidos bloqueiam gravação.
- [ ] CP1252 inválido como UTF-8: recusar/aceitar conversão; conferir acentos e reparo pendente; rejeitar UTF-16 e declaração incompatível (exceto ISO-8859-1 suportado).
- [ ] Filtros avançados, pesquisa e ordenação não alteram disco; marcar linhas ocultas e excluir apenas marcadas visíveis.
- [ ] Simular arquivo alterado externamente antes de salvar: bloquear e manter edições; testar arquivo bloqueado, sem permissão, caminho UNC, erro de substituição. Não tratar esses testes como prova de ausência de corrida.
- [ ] Abrir/atualizar/fechar com alterações: testar Sim/Não/Cancelar e falha ao salvar. Salvar e cancelar limpam histórico nas condições documentadas.
- [ ] Validar XML resultante com parser e, separadamente, ferramenta oficial APLIC quando disponível.

## Desempenho e distribuição
- [ ] Medir abertura, pesquisa, navegação, alternância XML (primeira e cache), salvar e memória com fixture grande; registrar tamanho, quantidade de linhas/colunas e ambiente. Comparar com versão anterior sob mesmas condições; sem prometer tempos sem medição.
- [ ] Executar build Docker, confirmar testes de biblioteca, ambos os EXEs e versão exibida/metadados; verificar ausência de DLLs externas necessárias, testar Windows x64 e Windows 10 x86 quando disponível (WOW64 não substitui teste x86 nativo).
- [ ] Testar associação opcional/argumento, caminho com espaços e acentos, execução portátil e SmartScreen. Não distribuir fixtures reais, temporários ou credenciais.
- [ ] Conferir ZIP, documentação coerente, build.sh executável, ausência de mudanças fora do escopo.

## Estado anterior (0.7.0)
Inspeção estática e verificação do pacote; testes de Rust, builds Windows e homologação REG-016/017 pendentes (ambiente sem Rust/Cargo, Docker ou Windows). O teste Windows do módulo hash deve ser executado com `cargo test --lib` em ambiente Windows com toolchain; a build Docker executa somente testes de biblioteca no Linux antes do cross-build. Conferir o manifesto contra o programa legado e o pré-validador com arquivos de teste autorizados. O MD5 de DIARIA.XML fornecido pelo usuário coincide com a entrada do manifesto legado; não é prova de homologação completa.

## Estado anterior (0.8.0)
Incluídos testes unitários em `duplicates.rs` para chave simples, composta, integral, ausente/vazio, escopo, exclusão, edição, descarte, colisão por concatenação e marcação segura. Executar `sh build.sh` para testes de biblioteca e builds Windows, depois homologar REG-018/019 e regressões pertinentes. Nesta entrega: inspeção estática e ZIP verificado; Rust/Cargo, Docker e Windows indisponíveis, portanto testes automatizados, compilação e homologação pendentes. Não usar XMLs reais em testes destrutivos.

## Estado desta entrega (0.8.2)
Correção estática do estado dos checkboxes após inserção, conforme documentação Win32. Executar REG-021 no Windows; compilação, testes Rust e homologação não executados neste ambiente.

## Estado da entrega anterior (0.8.1)
Adicionado teste unitário de marcação pelo critério com grupos mistos, ordem visual invertida e membros ocultos. Inspeção estática e ZIP verificado; Rust/Cargo, Docker e Windows indisponíveis. Executar build e homologar REG-020 e regressões pertinentes.

## Estado anterior (0.8.3)
Implementação e revisão estática; executar REG-022 no Windows. Compilação, testes Rust e homologação não executados neste ambiente.


## Regressões da versão 0.9.0
| ID | Cenário |
|---|---|
| REG-023 | Filtros de lista: linhas/CRLF/vírgulas, zeros à esquerda, comparação integral e sensível a caixa, vazios/ausentes, repetidos, lista vazia, vírgula interna, cancelar/reabrir, E/OU, edição e undo/redo, interação com pesquisa/duplicados/marcados/Record View e lista extensa. |
| REG-024 | Extração de relatório sintético com vários campos, nomes semelhantes, repetidos, campos vazios/ausentes, espaços, tabs/CRLF/barras verticais e fim de texto; validar contadores, cópia, transferência e troca de formato, confirmação Não, edição após extração, cancelar três níveis, Enter multilinha, Esc, Tab e restauração de foco. |
| REG-025 | Marcação em massa de todos os IDs filtrados além da área de rolagem, marcas ocultas preservadas, inversão, limpeza global, cabeçalho nenhum/parcial/todos/sem linhas, atalhos no grid/Record View e Ctrl+A no texto, Somente marcados, exclusão com confirmação, undo/redo, DPI e alto contraste. |

## Estado desta entrega (0.9.0)
Adicionados testes unitários de preparação/extração, pertinência e seleção filtrada. Revisão estática e verificação do pacote; Rust/Cargo, Docker e Windows indisponíveis neste ambiente. Executar build, testes e REG-023/024/025 em Windows x86/x64; não considerar homologado. Medir listas grandes e verificar símbolos do cabeçalho, foco e repaint de janelas encadeadas.


## Regressões da versão 0.10.0
| ID | Cenário |
|---|---|
| REG-026 | Inserção/duplicação: botões/menu/contexto e atalhos Ctrl+Insert/Ctrl+D; campos dinâmicos, tipo/WIDTH, pesquisa preserva valores; todos os campos vazios incluídos, duplicação de original com atributo ausente e com edição pendente, zeros/espaços/Unicode; confirmação padrão Não para limpar, registro vazio e avisos; cancelar rascunho, Inserir e continuar e fechar após confirmações; quatro posições, início padrão para ambos, antes/depois desabilitados sem registro atual. |
| REG-027 | Identidade e histórico: números estáveis ao inserir no início/meio, ordem de confirmações em cada posição, inserir antes/depois de outro novo, excluir referência, desfazer/refazer inserção/edição/exclusão, descartar todos, inserir e excluir sem sujeira residual; novo ramo elimina refazer; filtros global/avançados/listas/E/OU, somente marcados, marcação em massa, ordenação, duplicados seguros e por critério com sobrevivente em ordem lógica; marcas ocultas preservadas, aviso de novos ocultos, seleção do último se visível. |
| REG-028 | Render/salvamento: XML sintético compacto, indentado LF/CRLF, comentários, entidades e escapes, tab/CR/LF em atributo, caractere inválido bloqueado, ROWDATA vazio e autocontido; todos os campos na ordem, metadados e bytes não modificados preservados, múltiplas inserções no mesmo ponto combinadas com edição/exclusão; reabrir, conferir ordem, numeração consolidada e ausência de verde; testar falha de permissão, arquivo externo alterado, pasta local/rede, preservação de histórico/dados após falha; gerar/verificar hash somente após salvar, conferir pré-validador quando possível. |
| REG-029 | Interface: navegação por teclado, Enter/F2/duplo clique na lista do modal, Tab/Esc, atalhos de texto preservados, ausência de foco involuntário/fechamento por Enter multilinha, modal bloqueia proprietário, lista com muitas colunas e pesquisa sem perda, cores amarelo/azul/verde, alto contraste, escalas DPI e telas pequenas, Record View e prévia; medir arquivos sintéticos 100/1.000/10.000/100.000 linhas com 1/10/100/100 inserções, comparar responsividade e memória com 0.9.0, validar x86/x64 e execução portátil. |

Testes unitários sintéticos acrescentados em `src/records_tests.rs`: quatro posições, byte preservation, IDs estáveis, metadados e extras, cópia dos valores atuais, atributos vazios, ROWDATA vazio/autocontido, âncora excluída, comentários/CRLF/LF/escape, rejeição de entrada inválida, avisos, histórico e ramos, filtros/listas e duplicidades na ordem lógica. Testes de histórico e duplicidades anteriores continuam incluídos. Não utilizar arquivos reais do usuário.

**Estado da entrega 0.10.0:** implementação e revisão estática do fonte, sem execução de Cargo, Docker ou Windows neste ambiente por decisão do responsável. Executar `./build.sh` na máquina do responsável para `cargo test --lib` e compilação de ambos os targets; executar REG-026 a REG-029 e regressões anteriores no Windows. Resultados de build, testes, compatibilidade, desempenho e homologação ainda pendentes; não afirmar que passaram até obter evidência.

## Regressão da versão 0.10.1
| ID | Cenários manuais |
|---|---|
| REG-030 | Inserção e duplicação: foco inicial no primeiro campo, setas, Enter/F2/duplo clique sobre Valor, digitação direta substitui, Enter confirma e avança, Tab/Shift+Tab navega e sai nos extremos, Esc cancela só a célula e depois fecha, Shift+Enter quebra linha, Ctrl+A/C/V/X/Z no EDIT, Ctrl+C/V na lista, Ctrl+F pesquisa e Enter retorna, Ctrl+Enter e Ctrl+Shift+Enter confirmam rascunho inclusive célula ativa, Enter comum nunca insere registro. Testar valores longos, Unicode/acentos, zeros, espaços, campos vazios, pesquisa sem resultados e preservação dos ocultos, scroll/clique fora, foco ao cancelar confirmação, inserções consecutivas, DPI/alto contraste e ambas arquiteturas. Repetir REG-026 a REG-029 e verificar que Enter/F2/Esc/Tab da tabela principal e Record View permanecem iguais. |

**Estado 0.10.1:** revisão estática e pacote de código-fonte; execução de testes, build e homologação no Windows no ambiente do responsável via `./build.sh`. Sem alegação de execução local.

## Regressão da versão 0.10.2
| ID | Cenários manuais |
|---|---|
| REG-031 | Conferir sete menus na ordem aprovada, separadores, ausência de Filtrar coluna selecionada; abrir menus via Alt+A/E/V/F/D/M/J; testar comandos e estados habilitados/desabilitados com e sem XML, prévia, duplicidades e marcas; conferir Ctrl+M, Ctrl+A e Ctrl+Shift+A, limpeza de filtros sem apagar marcas, confirmação de excedentes e marcas ocultas; verificar ajuda atualizada e repetir regressões de filtros e marcações. |

**Estado 0.10.2:** revisão estática e integridade do ZIP; build e homologação Windows pendentes no ambiente do responsável.

### REG-032 — Verificação individual de hash (0.10.3)

- Usar pasta sintética: gerar TXT, alterar um XML, acrescentar outro, remover um terceiro e manter um intacto. Verificar situações individuais, totais, linha ausente e que os bytes do TXT não mudaram. Gerar novamente; verificar que as linhas ausentes somem e todos os XMLs conferem.
- Testar TXT inexistente, vazio, inválido, nomes duplicados, digest inválido, somente diferenças de ordem/caixa/quebras de linha; testar pasta sem XMLs. Nunca apresentar resultado global Conferido para manifesto não canônico ou inválido.
- Alterar a pasta enquanto modal aberto, repetir Verificar/Gerar; testar alterações durante cálculo, acesso negado, arquivo bloqueado e falha de escrita, preservando o TXT anterior. Conferir destaques e leitura textual em alto contraste, seleção, navegação por teclado e foco após Fechar.
- Cinco testes portáveis novos em `src/hash.rs` e um teste de integração Windows adicionados. Execução dos testes, build x86/x64 e homologação GUI pendentes; revisão estática e conferência do ZIP nesta entrega.

### REG-033 — Cores do relatório de hash (0.10.4; correção 0.10.5)

- Repetir REG-032 com XMLs sintéticos e conferir a cor em todas as quatro colunas: verde para Conferido/Gerado, vermelho para Divergente, amarelo para Arquivo ausente, azul para Não registrado, laranja para Não verificado, cinza para Sem TXT e branco para Pendente.
- Conferir texto preto, seleção nativa e foco visível, navegação por teclado, rolagem, repintura após Verificar/Gerar e alto contraste (sem paleta personalizada). Verificar especificamente cinco conferidos e um divergente com foco no botão Verificar; todas as linhas não selecionadas devem apresentar seus fundos. Selecionar uma linha e depois outra, e confirmar que as anteriores recuperam suas cores. Testar DPI e x86/x64. Confirmar que Verificar não escreve e Gerar mantém o formato canônico.
- Estado: captura da homologação 0.10.4 confirmou as situações textuais, mas mostrou ausência das cores. 0.10.5 substitui a pintura padrão pela técnica da tabela principal. Revisão estática e integridade do ZIP; nova compilação e homologação visual pendentes no ambiente do responsável.

## REG-039 — Preparação GitHub
Executar ./build.sh sem Cargo.lock; conferir geração automática, ambos EXEs e versão textual correspondente ao Cargo.toml (atualmente 0.11.0-dev.3), versão numérica 0.11.0.0 e regressão REG-033. Repetir com lockfile existente e conferir que não muda. Validar CI=true sem lockfile (falha), falha de geração (não compila) e lockfile desatualizado (falha --locked). Conferir avisos e dados antes do push. Cargo/Docker e homologação Windows pendentes nesta entrega.

### Revisão documental — ADR-026
Conferir consistência da convenção em AGENTS.md, CONTRIBUTING.md e template de PR; verificar autorização e revisão de staging antes de operações Git. Validação automática de mensagens não implementada.

## Metadados de compilação (Refs #5)
- REG-034: em checkout limpo, executar ./build.sh e comparar SHA completo copiado com git rev-parse HEAD; conferir Clean, Local, número/tentativa indisponíveis, data UTC atual, rustc real, versão e x86/x64. Repetir com mudança staged, unstaged e arquivo não rastreado não ignorado (Dirty), restaurando apenas arquivos sintéticos próprios. Sem Git (cópia limpa sem .git), esperar unknown/Unknown. Testar build repetida com intervalo superior a um segundo, verificando data atualizada.
- REG-035: simular GITHUB_ACTIONS=true GITHUB_RUN_NUMBER=15 GITHUB_RUN_ATTEMPT=2 GITHUB_RUN_ID=123 GITHUB_WORKFLOW=CI ./build.sh; conferir origem, 15.2, workflow e ID, e SHA real do checkout. Simulação não equivale a execução real de CI. Testar campos ausentes e preservar versão/recursos Windows.
- REG-036: abrir Sobre em ambos EXEs; conferir cabeçalho, ícone, alinhamento dos grupos e campos, ausência de sobreposição ou cortes, legibilidade, DPI/alto contraste, Tab/Shift+Tab, Enter/Espaço, Esc/X, botão de cópia (SHA completo), link oficial e retorno do foco; testar falha de clipboard. Não declarar homologação antes de executar no Windows.

**Evidências e aceite (08/12/2026):** PR #6 integrado em `e94d529b520733671aaa98c1a80f4caa9c756eb6`. Mantenedor confirmou janela Sobre em x86/x64, checkout fe519e2 em estado Clean, e metadados reais de CI x64 na execução [47922055859](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/47922055859), tentativa 2 (checkout 519de39, build 10.2, origem GitHub Actions, workflow e ID). Issue #5 encerrada por homologação geral expressa do mantenedor; não há comprovação individual de todos os casos Dirty/Unknown, cópia integral, atualização da data, DPI, teclado e alto contraste de REG-034 a REG-036. Esses cenários continuam disponíveis como roteiro de regressão.

## Integração contínua (Refs #7)
- REG-037: conferir execução CI em PR com alteração de código/workflow, testes Cargo, ambos EXEs, verificação PE e SHA256; conferir SHA real de checkout e metadados GitHub Actions no Sobre (REG-035). Se artefatos habilitados sob custo zero, baixar e validar checksums e BUILD-INFO; caso contrário, upload deve ficar desabilitado.
- REG-038: testar alteração exclusivamente documental, alteração mista, push sem PR, push com PR aberto, atualização concorrente, merge e execução manual após workflow na branch padrão. Check estável deve concluir mesmo sem build; falhas não devem ser mascaradas. Conferir logs, permissões, retenção e proteção financeira. Não ativar checks obrigatórios até confirmar comportamento real. Homologação de GUI continua manual.

### Evidências iniciais de CI
- PR #8, execução [47922055859](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/47922055859), tentativa 2: 36 testes Rust aprovados, ambos PE validados, SHA256 conferidos e artefato enviado. Mantenedor confirmou download e metadados x64 (checkout 519de39, build 10.2, origem GitHub Actions). Orçamento Actions zero com bloqueio confirmado pelo mantenedor.
- Execuções anteriores de push canceladas por commits mais novos; validação documental isolada: conferir esta atualização no push e manter build completa no PR enquanto seu diff incluir o workflow. Verificar também que o resumo mostra o SHA sem erro de shell. Na etapa inicial, o PR exclusivamente documental e o disparo manual ainda não estavam validados; ver evidências posteriores abaixo.

### Evidências do CI integrado à develop
- PR #8 integrado no commit `45f76d15b694603a315b2e68d9b87abd29c361c6`. Execução [47927916310](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/47927916310), build 15.1: 36 testes Rust aprovados, ambos executáveis PE e SHA256 validados, artefato 16108049053 enviado. Push documental [47927290310](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/47927290310) aprovado sem compilação; PR exclusivamente documental #10 validado na execução [47928621850](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/47928621850), com build/upload dispensados; integração `e321ed1d9c616eb15ed19ea5ec1991b748e479a4`, issue #9 encerrada.
- Proteções main/develop e tags v* configuradas pelo mantenedor, conforme confirmação de 07/12/2026; configuração não consultada independentemente. Orçamento zero com bloqueio e variável CI_ARTIFACTS_ENABLED=true confirmados pelo mantenedor. Bloqueio e liberação do check obrigatório na develop homologados no PR #12 (issue #11), fechado sem merge.

### Evidências finais de CI (08/12/2026)
- Dispatch manual na main: [48091243876](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48091243876), build 205.1, checkout `8aa5b8706e1a084e1c90951b1df19271d11739a7`; testes, builds x86/x64, PE, checksums e upload aprovados, artefato 16180818134.
- PR #42, teste isolado na main: commit `336b3488bb2f906dfcbe1a423e0677d76fc74757`; push [48091990697](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48091990697) e PR [48092009404](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48092009404) falharam intencionalmente em git diff --check (trailing whitespace, exit 2), API mergeable_state=blocked. Após correção `16dae6e9443d290e078b457dbc35466430f769aa`, push [48092521853](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48092521853) e PR [48092534005](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48092534005) aprovados, build documental dispensada e mergeable_state=clean. PR fechado sem merge; main/develop e proteções preservadas. Issue #7 encerrada com autorização do mantenedor. Não confundir teste de check obrigatório com auditoria integral de configuração dos rulesets.

## REG-040 — Distribuição automatizada (Refs #13)
Validar PR relevante com job Preparar distribuição bem-sucedido, publish ignorado, ambos PE, checksums e pacote com avisos/BUILD-INFO; verificar que não cria tags/releases. Após integração à main, testar dispatch validate e bloqueios: branch incorreta, tag divergente, versão dev, confirmação ausente/inválida, variável desabilitada, inventário preliminar, versão divergente do lockfile e tag/release existente. Homologar SHA e licenças antes de habilitar publish. Primeira publicação somente autorização explícita: conferir SHA da tag, arquivos públicos, checksums e download anônimo; pré-release não deve virar latest. Se falhar após criar tag/draft, não repetir cegamente nem apagar tag. Publicação real confirmada desde v0.11.0; modo manual validate aprovado em [48093878148](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48093878148) na main, com pacote temporário 16182913330 e publicação ignorada. Ver REG-043 para cobertura isolada da autorização; não houve publicação manual de uma nova versão durante essa validação.

## REG-041 — Auditoria de licenças (Refs #15)
Conferir checkout e hashes Cargo.lock/Dockerfile; grafo por target, metadados, licença declarada e texto original de cada pacote pertinente; versões efetivas Rust/GCC/MinGW, avisos runtime, mapas de ligação e imports PE. Mapas são de builds diagnósticas recompiladas e não provam identidade binária com a release final. Revisar fontes e exceções aplicáveis e registrar lacunas; conferir integridade EVIDENCE-SHA256.txt. Após consolidar avisos, validar pacote da Release e todos os textos de licença; manter bloqueio de publicação até revisão concluída. Auditorias reais [47983138573](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/47983138573), [47984302856](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/47984302856) e [47985244230](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/47985244230) aprovadas; última gerou 175 arquivos, 68 textos originais selecionados, 11 pacotes Windows e checksums conferidos nos logs. PR #16 integrado em 2b62d0eadf86d9a931069db42306e5c00bfe775e; revisão final e avisos completos transferidos para #17, sem declaração de conformidade integral.

## REG-042 — Preparação da versão 0.11.0 (Refs #17)
Validar Cargo.toml/Cargo.lock sincronizados em 0.11.0 (somente versão do pacote próprio alterada), CHANGELOG e build --locked. Conferir CI/Release de PR e checksums; executar ambos EXEs em Windows, verificar Sobre (versão 0.11.0, SHA e origem corretos), abertura de XML sintético, edição, filtros, duplicidade, inserção/exclusão, desfazer/refazer, salvamento e reabertura, manifesto hash e navegação por teclado. Confirmar ausência de perda de dados e regressões relevantes; não testar arquivos reais sem autorização. Antes de publicar, concluir avisos aplicáveis e obrigações runtime, homologar SHA final na main, validar dispatch validate e proteções, confirmar custo zero e autorização explícita de tag/release. Nenhuma publicação nesta etapa.


### REG-042 — Complemento de distribuição (Refs #17)
Conferir que a build exporta THIRD_PARTY_NOTICES.txt com grafo Windows e textos originais Cargo, Rust e Debian/MinGW/GCC; verificar ausência de arquivos faltantes, ambos ZIPs, conteúdo por arquitetura, checksums internos após extração e DOWNLOAD-SHA256SUMS.txt. O inventário versionado continua preliminar até conclusão da revisão de runtime. Mantenedor confirmou homologação funcional em 08/12/2026; SHA exato da homologação não informado. Validar pacote alterado na CI antes da promoção.


## REG-043 — Publicação automática (Refs #21)
Validar PR sem publicação, push main sem incremento (sem build de release), versão dev/RC (sem publicação automática), incremento estável em merge develop → main pelo proprietário com autorização e licenciamento no corpo do PR. Bloquear downgrade, push direto, merge por terceiro, ausência das linhas, tag/release existente, aviso preliminar, lock divergente, SHA obsoleto e artefatos desabilitados. Confirmar que dispatch validate/publish mantém regras anteriores. Não criar tag fictícia para teste. Publicação automática real somente mediante nova versão autorizada.

**Evidências finais de autorização (08/12/2026):** PRs #22 e #23 integrados; publicações automáticas reais v0.12.0, v0.12.1 e v0.13.0 aprovadas (REG-045, REG-047 e REG-049). Promoção sem incremento: Release [47994733009](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/47994733009) e [48076993333](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48076993333), publicação ignorada. Dispatch validate [48093878148](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48093878148) aprovado, artefato 16182913330; publicação ignorada, release v0.13.0 (ID 473775832) inalterada.

- Teste isolado [48095254902](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48095254902), commit `f440a7f43bdf410e84f36be072fd50518cb8759e`, branch `0021/test/bloqueios-publicacao`: 32/32 cenários aprovados (24 rejeições, 5 decisões sem publicação e 3 autorizações simuladas). SHA256 do bloco real extraído de release.yml: `2b781957d72ed44a2c90d44a7b50fe2ecd8febf6d1311e64c8572ffbabe2c8fc`.
- Cenários: promoção autorizada; versão igual, dev e RC; PR comum; downgrade; push sem merge, primeiro pai incorreto, PR ausente/múltiplo; terceiro, autorização de publicação/licenciamento ausente ou versão divergente; tag/release existente; aviso preliminar, lock divergente, main obsoleta, artefatos desabilitados, CHANGELOG ausente, checkout sujo/SHA divergente; dispatch validate, branch/tag incorreta, publish desabilitado, confirmação ausente/incorreta, tag existente e autorizações estável/pré-release simuladas.
- CI paralela [48095254727](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48095254727) aprovada, inclusive compilação x86/x64, binários, checksums e artefatos (etapas finais reconferidas). Git e gh simulados, sem token, workflow somente leitura; não executou job final de publicação nem verificou semântica real da API GitHub nos cenários simulados. Não afirmar publicação real dos três casos simulados. Nenhuma tag ou release fictícia criada. Infraestrutura temporária não integra branches permanentes. Evidências registradas na issue #21; encerramento formal após revisão da documentação.


## REG-044 — Notificação de atualização (Refs #24)
Testes unitários: comparação numérica, versão igual/anterior, pré-release atual, tag inválida/overflow, URL de terceiro rejeitada, arquitetura x86/x64. Homologar Windows em ambos EXEs: consulta manual sem atualização e sem internet; atraso inicial 10s e recorrência 60min; nenhuma interrupção de edição XML ou foco; aviso adiado em modal/minimização; teclado Tab/Esc e mnemônicos; fechar aviso, ignorar versão e persistir opção ao reabrir, reconsultar manualmente versão ignorada; abrir novidades/ZIP correto no navegador sem substituir EXE; alto contraste e DPI; encerrar sem serviço restante. Exercitar atualização disponível usando versão de teste anterior ou simulação controlada, sem publicar tag fictícia. Registrar evidências reais; não presumir homologação pelo CI.


Evidência REG-044: mantenedor confirmou 8/8 na build 105.1 (98d5101) e 10/10 na build 107.1 (ae0387f), incluindo consulta real, download correto, preferências, falha offline, edição e teclado. Recorrência acelerada 30s; não houve espera integral de 60min. Simulação removida; CI e Release aprovadas no head 863b748, integração 1562972 e CI pós-merge 48002922441 aprovada. Não extrapolar para cenários DPI/alto contraste ou arquiteturas não explicitamente informadas.

## REG-045 — Candidato 0.12.0 (Refs #26)
Conferir Cargo/lock 0.12.0, sem alteração de dependências, CI/Release, pacote por arquitetura, checksums, licenças e metadados Sobre. Homologar inicialização, edição e salvamento de XML sintético, consulta manual à release 0.11.0 (sem atualização), opções do menu e preferências. Confirmar direitos/licenças, custo zero e autorização específica antes da promoção automática. Após publicação verificar tag, ZIPs, hashes, download público e resultado da automação. Candidato 0.12.0 homologado pelo mantenedor; PR #28 integrado em e8ee45948af1adb99f0eb67fbc47434f949fc989. Publicação automática e CI aprovadas (48055261924 e 48055261733); release pública v0.12.0 e três arquivos confirmados. Issue #26 encerrada em 08/12/2026. PR #27 integrado em `019377eb17c2cacec82b0cf7a44fde9e82a3f00d`; release ID 473671628, publicada às 12:02:12 UTC. Download independente não executado nesta auditoria; cenários negativos de autorização tratados em REG-043.


## REG-046 — Refinamento visual de atualização (Refs #29)
Homologar aviso em Windows com nova versão simulada de modo controlado, sem publicar tag fictícia. Conferir título, ícone, versões, arquitetura, texto completo, espaçamento, alinhamento, pictogramas dos quatro botões, destaque do download, botão padrão e ação de ignorar separada; DPI 100/125/150%, alto contraste e monitor secundário. Confirmar Tab/Shift+Tab, Enter/Espaço, Esc/X, foco não roubado, download e novidades no navegador, Mais tarde e ignorar com persistência. Reabrir várias vezes e verificar ausência de cortes ou problemas de recursos GDI. Preservar REG-044. Mantenedor aprovou 6/6 itens da homologação visual em 08/12/2026 na build 144.1 (checkout de integração 76e96f56c3d4811fc91c46c35a9d224628c7a903, CI 48059661943): quatro pictogramas, destaque, alinhamento e funcionamento dos botões/teclado. Simulação removida no commit 31e4082. Não extrapolar a aprovação para DPI, alto contraste ou múltiplos monitores não explicitamente testados.


## REG-047 — Candidato 0.12.1 (Refs #31)
Conferir Cargo/lock sincronizados, dependências inalteradas, CI/Release e auditoria de licenças. Executar candidato no Windows, conferir Sobre (0.12.1), edição/salvamento de XML sintético, consulta manual sem atualização e barra de ferramentas (ícones, foco, teclado). Refinamento visual homologado em REG-046; confirmar ausência de regressões. Homologar candidato, aprovar licenças e custo zero antes de promoção autorizada; conferir publicação e arquivos. Candidato 0.12.1 homologado e aceito pelo mantenedor; release pública confirmada em 08/12/2026, PR #33, main 33b122dd53f570a3a1f7891e745f9d5214eee097, com ZIPs x86/x64 e DOWNLOAD-SHA256SUMS.txt. PR #32 integrado em `3f1bb923364052a86bbfc19e3e46eb4278130aa0`; CI [48062789928](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48062789928) e Release [48062789970](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48062789970) aprovadas. Release ID 473724202, publicada às 12:46:08 UTC. Issue #31 encerrada em 08/12/2026 por aceite do mantenedor. Download independente não executado nesta auditoria.


## REG-048 — ISO-8859-1 (Refs #34)
Testes unitários sintéticos em xml_encoding: declaração, Latin-1 verdadeiro, roundtrip byte a byte, edição com acentos e bloqueio de caracteres incompatíveis. Homologar Windows: abrir ISO ASCII e com acentos; editar, inserir, duplicar, excluir, desfazer/refazer, salvar e reabrir; conferir declaração, bytes Latin-1, CRLF, metadados e atributos não editados. Inserir euro/emoji e confirmar erro sem alteração do arquivo, histórico preservado; corrigir e salvar. Alternar UTF-8 e ISO, atualizar e cancelar, verificar hash de bytes em disco e regressão do reparo CP1252. Usar dados sintéticos; conferir pré-validador quando possível. CI push/PR e Release aprovados no head ed26f38 (48065793831, 48065803490, 48065803474). Mantenedor confirmou homologação geral da build 172.1, checkout 844d5c818d99fc9059bc8626ee79d631e3b18930, em 08/12/2026, após checklist de 15 itens; não foram anexadas evidências individuais. PR #35 integrado em f065881fdeb68981b7748cfa13ba29b69fc9766a; issue #34 encerrada.


## REG-049 — Candidato 0.13.0 (Refs #36)
Validar Cargo/lock, dependências inalteradas, CI/Release e auditoria de licenças. No Windows, conferir Sobre 0.13.0, abertura/edição/salvamento/reabertura de XMLs sintéticos UTF-8 e ISO-8859-1, preservação da declaração e dos bytes Latin-1, bloqueio de caracteres incompatíveis e integridade do arquivo, hash e regressões da interface. **Evidências finais (08/12/2026):** candidato homologado de forma geral pelo mantenedor, com licenciamento, custo zero e publicação autorizados; não há evidências individuais de todos os cenários GUI. PR #37 integrado na develop em `7451eb6cc50d7d0e846cacf505abc95aa540011a`; PR #38 integrado na main em `6c41adbe91464aadbfff337df2baa4217939eb5d`. CI [48069954715](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48069954715) e Release [48069954608](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/runs/48069954608) aprovadas. Release estável v0.13.0 (ID 473775832), publicada às 13:27:05 UTC, ZIPs x86/x64 e DOWNLOAD-SHA256SUMS.txt confirmados pela API. Issue #36 encerrada em 08/12/2026. Download independente não executado nesta auditoria.
