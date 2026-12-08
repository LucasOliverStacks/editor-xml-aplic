# Changelog

Histórico consolidado do README anterior e das entregas do projeto. As entradas descrevem mudanças da época, não comportamento vigente; consulte docs/FUNCIONALIDADES.md. Não constituem evidência de homologação.

## [Unreleased]

- Consolidar evidências de homologação, integração contínua e autorização de publicação (Refs #5, #7, #21, #26, #31, #36, #43), distinguindo testes reais e simulados. Sem alteração funcional, de workflow ou versão.

## [0.13.0]

Publicada automaticamente em 08/12/2026 (Refs #36, PR #38, workflow 48069954608).

- Aceitar XML ISO-8859-1 declarado e preservar sua codificação ao salvar, bloqueando caracteres incompatíveis sem perda de dados (Refs #34).

## [0.12.1]

Publicada automaticamente em 08/12/2026 (Refs #31, PR #33, workflow 48062789970).

- Refinar a janela de atualização com cabeçalho, informações agrupadas, ações alinhadas com ícones vetoriais e escala DPI, mantendo a consulta e o download existentes (Refs #29).

## [0.12.0]

Publicada automaticamente em 08/12/2026 (Refs #26, PR #28, workflow 48055261924).

- Avisar sobre novas versões estáveis em segundo plano e abrir download oficial por arquitetura no navegador, sem atualização automática (Refs #24).

- Automatizar publicação de nova versão estável após merge autorizado develop → main; manter contingência manual (Refs #21).

## [0.11.0]

Publicada em 08/12/2026, com homologação e licenciamento aprovados pelo mantenedor (Refs #17).

- ZIPs portáteis por arquitetura com textos originais de terceiros, checksums internos e externos e verificação por extração (Refs #17).

- Inventário integral de dependências, procedência declarada de código/ícone e coleta de evidências de licenciamento (ADR-032, Refs #15); publicação continua bloqueada até revisão final.

- Workflow Release para preparação de distribuição, validação de versão/SHA, pacote com EXEs, licenças e checksums; publicação manual condicionada a autorização explícita (ADR-031, Refs #13). Sem release ou tag nesta entrega.

- CI GitHub Actions com runner padrão, build existente, validação PE e SHA256, artefatos opcionais por sete dias e política obrigatória de custo zero (ADR-030, Refs #7).

- Metadados de compilação local e GitHub Actions, SHA e estado Git, data UTC, compilador, janela Sobre organizada em grupos nativos com cópia completa e link oficial (Refs #5).

- Convenção de branches de tarefa com prefixo do número real da issue, tipo e descrição (`0005/build/script-publicacao`); exceções para branches permanentes e de release, sem renomear branches existentes (complemento ADR-027, Refs #3).

- Encerramento de issues concluídas após homologação e merge na develop, sem aguardar publicação; rastreabilidade por PR, commit e release (ADR-028, Refs #3). Sem alterações funcionais.

- Fluxo integrado ao GitHub: issue, branch por tarefa, Draft PR, homologação por commit, squash na develop e merge commit na main; ZIP excepcional, autorizações de integração e publicação preservadas (ADR-027, Refs #1). Sem alterações funcionais ou incremento de versão.

- 0.11.0-dev.3: adoção de Conventional Commits, regras de autorização Git para agentes, referências a issues e checklist de PR (ADR-026). Sem alterações funcionais.

- 0.11.0-dev.2: build local gera Cargo.lock se ausente; CI exige arquivo existente; build permanece --locked.
- Preparação 0.11.0-dev.1: licença proposta The Unlicense, arquivos comunitários, regras Git, geração do lockfile e build --locked.
- Recursos Windows aceitam versão SemVer de desenvolvimento. Sem mudança nas funcionalidades XML.
- CI e preparação de distribuição integradas e testadas; homologação funcional final, execução manual na main, avisos completos de terceiros e publicação ainda pendentes.

## [0.10.5]

- Corrige o desenho das cores do relatório de hash: a homologação de 0.10.4 mostrou linhas brancas apesar de situações corretas. Pintura explícita de cada célula via Theme::draw_cell e CDRF_SKIPDEFAULT, com seleção nativa e alto contraste preservados (REG-033). Nova homologação visual pendente.

## [0.10.4]

- Gerador de hash: fundos pastel em todas as colunas de cada linha, com paleta distinta por situação, texto preto e preservação de seleção, foco e alto contraste (REG-033). Sem alteração no cálculo ou manifesto.

## [0.10.3]

- Verificação de hash por XML: situações Conferido, Divergente, Não registrado, Arquivo ausente, Sem TXT e Não verificado; geração exibe Gerado. Destaques visuais respeitam alto contraste e seleção nativa.
- Resumo com contagens e distinção entre divergência de conteúdo e de formato/ordem do manifesto. Manifestos inválidos ou duplicados não são certificados.
- Atualização explícita da lista a cada operação, incluindo XMLs removidos/adicionados; preservadas as verificações de concorrência durante o cálculo, o formato APLIC e a publicação segura. Verificar permanece somente leitura (REG-032).

## [0.10.2]

- Menus independentes Filtros, Duplicidades e Marcações, com separadores e mnemônicos nativos.
- Removido o comando Filtrar coluna selecionada; filtros avançados e demais ações preservados. Ajuda e documentação atualizadas (ADR-023, REG-031).

## [0.10.1]

- Inserção e duplicação: edição inline na coluna Valor, sem caixa inferior; foco inicial na lista, navegação por setas, Enter/F2, Tab/Shift+Tab, Esc, digitação direta, cópia/colagem e atalhos de confirmação/pesquisa.
- Diretriz permanente keyboard-first e referência técnica à edição inline já existente na tabela principal e Record View. ADR-022 e REG-030. Sem alterações no modelo XML, histórico do documento ou build.

## [0.10.0]

- Adicionados Inserir linha e Duplicar linha na barra de ferramentas, menu Editar e menu de contexto; Ctrl+Insert e Ctrl+D na tabela/Record View.
- Formulário Win32 dinâmico, pesquisa de campos, tipo/tamanho dos metadados, valores textuais, avisos informativos, limpeza confirmada e inserção consecutiva. Todos os campos reconhecidos são incluídos, inclusive os não preenchidos com valor vazio; atributos declarados ausentes no registro duplicado são completados sem modificar o original.
- Quatro posições físicas de inserção: início (padrão para ambas as ações), antes, depois e final. Preservação da ordem de confirmação em uma sessão de inserções consecutivas; IDs estáveis e ordem lógica independente dos filtros/ordenação.
- Novos registros destacados em verde, contagem de inseridos, integração com histórico, filtros, marcação, duplicidades, prévia e salvamento seguro. Desfazer ou excluir nova linha elimina seu efeito efetivo no XML; descarte global restaura originais e remove inserções pendentes.
- Inserções pontuais preservam os bytes não modificados; suporte a ROWDATA vazio e autocontido, validação e escape antes de salvar. Nenhuma dependência adicional, mudança de build ou alteração automática de metadados.
- Documentação: ADR-021 e REG-026 a REG-029, testes unitários sintéticos e fluxo de entrega de fonte/compilação local. Compilação e execução dos testes pelo responsável via build.sh; homologação Windows pendente.

## [0.9.0]

- Adicionados operadores Está na lista e Não está na lista nos filtros avançados, com edição multilinha, formato por linha ou vírgula (também aceita quebras de linha), deduplicação e conjunto de consulta preparado.
- Extração de valores de texto pelo nome da coluna, contadores, cópia e transferência para a lista mediante confirmação de substituição; sem SQL.
- Marcação em massa dos registros filtrados, inversão, desmarcação visível/global, cabeçalho com símbolos de três estados e atalhos Ctrl+A / Ctrl+Shift+A na tabela e registro individual.
- Testes unitários acrescentados; REG-023/024/025 e compilação/homologação pendentes.

## [0.8.3]

- Adicionado: filtro Somente marcados na pesquisa e menu Filtros, Ctrl+M, contador total e remoção individual; integra tabela e registro individual.
- Marcações preservadas ao limpar filtros; desmarcar atualiza imediatamente a lista; salvar/reabrir desativa o filtro porque reinicia as marcas.
- Testes: REG-022 (homologação pendente).

## [0.8.2]

- Corrigido: Selecionar todas e restauração das marcações no modal de duplicados; aplicar estado dos checkboxes após inserir itens no ListView.
- Testes: REG-021 (homologação Windows pendente).

## [0.8.1]

- Adicionado: marcar excedentes pelo critério de duplicidade, com aviso de divergências e confirmação padrão Não; preservar o primeiro membro visível em ordem original.
- Mantido: marcação integral segura, exclusão explícita e histórico independente.
- Testes: REG-020 e teste unitário de grupos mistos e filtros.

## [0.8.0]

- Adicionado: Localizar duplicados, modal com pesquisa de campos, seleção simples/composta/integral e escopo global ou dos demais filtros.
- Adicionado: filtro removível, grupos contíguos na grade, contagem por escopo e marcação explícita de duplicados visíveis ou excedentes integralmente iguais.
- Segurança: nenhuma exclusão automática; preservar um registro visível em cada grupo seguro; exigir confirmação para substituir marcações.
- Documentação: ADR-019 e REG-018/019; compilação e homologação pendentes.

## [0.7.0]

- Adicionado: Gerar Hash no painel de caminho e menu Arquivo; modal lista todos os XMLs da pasta, tamanho, MD5 e situação; geração e verificação de `HASH_ARQUIVOS_XMLS.TXT`.
- Segurança de dados: exigir salvar pendências, leitura em blocos com BCrypt, impedir compartilhamento de escrita/exclusão durante leitura, verificar lista e metadados e publicar por temporário sincronizado.
- Adicionado: situação da última consulta na barra de status; invalidar após salvar ou abrir/recarregar.
- Documentação: ADR-018 e REG-016/017; homologação Windows/APLIC pendente.

## [0.6.2]

- Alterado: janela principal inicia maximizada, inclusive na abertura por argumento; abrir outro arquivo na mesma instância não altera o estado da janela.

## [0.6.1]

- Documentação: consolidação em oito Markdown; regras para IA, arquitetura, comportamento, decisões, testes e roadmap. Somente metadado de versão alterado fora dos documentos.

## [0.6.0]

- Adicionado: histórico incremental, Ctrl+Z/Y, botões e menu; exclusão múltipla reversível; limites de 1000 operações/~16 MiB; testes de biblioteca.

## [0.5.5]

- Removidos: estilos Moderno/Compacto e persistência de preferências. Clássico único; alto contraste mantido.

## [0.5.4]

- Adicionado: ícones GDI. Corrigido: repintura de Salvar/Cancelar/Remover filtro e estados habilitados.

## [0.5.3]

- Adicionado: Cancelar alterações em memória, preservando filtros e reparo de encoding; teste de descarte.

## [0.5.2]

- Corrigido: foco perdido a cada caractere da pesquisa global.

## [0.5.1]

- Corrigido: restauração do foco após avisos, diálogos e ajuda.

## [0.5.0]

- Adicionado: Record View com Tab, edição e navegação entre registros; modelo compartilhado.

## [0.4.13]

- Alterado: fundo de registro marcado para #B9D8FA.

## [0.4.12]

- Corrigido: navegação até checkbox e rolagem horizontal; Home retorna à primeira coluna.

## [0.4.11]

- Adicionado: destaques de registro marcado e célula modificada; prioridade da alteração e contorno ativo.

## [0.4.10]

- Alterado: divisórias nítidas; # selecionável, copiável e somente leitura.

## [0.4.9]

- Desempenho: double buffering, repintura parcial, rolagem e status otimizados para reduzir cintilação.

## [0.4.8]

- Alterado: filtros avançados transferidos para janela modal com rascunho.

## [0.4.7]

- Corrigido: EM_STREAMIN (WM_USER+73), modo RTF e verificação do carregamento colorido.

## [0.4.6]

- Desempenho: RTF em lote, cache da prévia e remoção do limite anterior de coloração; regressão de cores corrigida em 0.4.7.

## [0.4.5]

- Removidos temas escuro/sistema; padrão Compacto à época. Checkbox separado de #, seleção de célula e XML colorido.

## [0.4.4]

- Corrigido: repintura inicial após reabrir com tema escuro (posteriormente removido).

## [0.4.3]

- Corrigido: contraste de hover/seleção no estilo claro.

## [0.4.2]

- Adicionado: caminho somente leitura, copiar caminho, abrir pasta, placeholder e feedback de Salvar; manifesto.

## [0.4.1]

- Alterado: ordenação de três estados pelo cabeçalho; filtro por coluna no menu.

## [0.4.0]

- Adicionado: estilos Clássico, Moderno e Compacto e esquemas de cor experimentais (posteriormente removidos).

## [0.3.3]

- Adicionado: menus, ajuda, atalhos, Sobre, ícone e metadados de versão.

## [0.3.2]

- Corrigido: dimensões do editor sobre a célula.

## [0.3.1]

- Corrigido: destaque visual da célula ativa.

## [0.3.0]

- Adicionado: seleção e navegação por célula, teclado e copiar/colar.

## [0.2.0]

- Adicionado: filtros visuais por coluna e avançados com grupos E/OU.

## [0.1.2]

- Corrigido: visibilidade do texto no editor inline.

## [0.1.1]

- Alterado: edição diretamente sobre a célula.

## [0.1.0]

- Inicial: editor portátil DATAPACKET, leitura, edição, exclusão, pesquisa, prévia XML e salvamento explícito.

