# Funcionalidades e regras de comportamento

Referência funcional da versão 0.10.1. Para mecanismos internos, consulte [ARQUITETURA](ARQUITETURA.md).

## Arquivos e integridade
- A janela principal inicia maximizada, inclusive ao abrir XML por argumento. Pode ser restaurada, redimensionada ou minimizada normalmente; abrir outro XML na mesma instância mantém o estado atual da janela. Não há persistência de tamanho/posição.
- Abre um XML por vez, por diálogo ou argumento. Mostra caminho absoluto em campo somente leitura, com ações de copiar caminho e abrir pasta. Título indica versão e asterisco quando há alterações ou reparo de encoding pendente.
- Aceita raiz DATAPACKET e filho ROWDATA com elementos ROW sem filhos elementos; atributos com namespace em ROW não são suportados. Colunas são obtidas de METADATA/FIELDS/FIELD attrname e atributos encontrados nas linhas. Campo ausente aparece vazio e não é criado por edição. A partir de 0.10.0 há inserção e duplicação de linhas; não há criação arbitrária de colunas nem alteração de metadados.
- Valores são strings: zeros à esquerda, espaços e representação textual de números são importantes. Não há validação de tipos, WIDTH, XSD ou regras oficiais APLIC. Caracteres XML especiais são escapados no salvamento; XML resultante é novamente analisado.
- UTF-8 e ISO-8859-1 declarado são suportados, preservando a codificação original ao salvar. ISO-8859-1 usa mapeamento Latin-1 estrito; caracteres não representáveis bloqueiam o salvamento sem alterar o disco. Para UTF-8 com bytes inválidos, oferece interpretação Windows-1252 e conversão a UTF-8 mediante confirmação, com aviso para conferir acentos. Não suporta UTF-16 nem outras declarações de encoding. Pode oferecer inclusão de encoding ou declaração ausente. Arquivos mistos podem ser interpretados incorretamente; conversão/reparo altera bytes além das edições.
- Para arquivo UTF-8 ou ISO-8859-1 sem reparo, preserva texto não alterado, declaração, metadados, espaços, ordem, aspas e entidades fora dos intervalos modificados. Exclusão remove o elemento ROW, não reordena os demais. A prévia formatada nunca é usada para salvar.

## Tabela, seleção e edição
- Interface clara Clássica única; ícones nos botões, menus textuais, grade com divisórias horizontais e verticais, alto contraste conforme sistema.
- Primeira coluna: checkbox; segunda: `#`, identificador numérico estável (originais numerados a partir de 1; novos recebem os próximos números, independentemente da posição de inserção). Ambas navegáveis por setas, não editáveis nem alvo de colagem. Ctrl+C copia o número (não o checkbox). Numeração permanece estável durante filtros, ordenação, inserções e exclusões pendentes; após salvar/reabrir pode mudar.
- Seleção lógica é de uma célula; marcação de registros é independente. Clique no checkbox alterna a marca e seleciona sua célula; Espaço marca/desmarca registro ativo; Shift+clique no checkbox opera sobre intervalo visível. Clicar em `#` não marca. Rolagem deve alcançar a primeira e última colunas automaticamente.
- Enter, F2 ou duplo clique em atributo existente abre editor sobre a célula. Enter confirma em memória; Esc cancela edição atual; clicar fora confirma; Shift+Enter insere quebra de linha. Ctrl+C/Ctrl+V copiam/colam um valor; durante edição são atalhos locais do texto. Tab/Shift+Tab durante edição confirmam e navegam para campo seguinte/anterior.
- Edições confirmadas podem causar reaplicação de pesquisa, filtros e ordenação; se o alvo deixar de estar visível, selecionar registro disponível. Navegação normal não deve piscar nem reconstruir toda a grade.

### Destaques
| Estado | Aparência normal (fora de alto contraste) |
|---|---|
| Registro novo ainda não salvo | Verde #D9F2D9, inclusive checkbox e número; marcação e alteração prevalecem |
| Registro marcado | Azul #B9D8FA, inclusive checkbox e número |
| Célula com valor diferente do original | Amarelo #FFEFBD, prevalece sobre marcação |
| Célula ativa sem outro destaque | Azul forte |
| Célula ativa já destacada ou checkbox | Contorno ativo, preservando fundo |

Restaurar valor original elimina amarelo; cancelar edição em curso não altera conteúdo; salvar/cancelar alterações atualiza cores. Filtros/ordenação não eliminam destaques. Alto contraste pode substituir cores pela paleta do sistema.

## Pesquisa, filtros e ordenação
- Pesquisa global em tempo real, insensível a maiúsculas/minúsculas, por substring em todos os valores. Sintaxe especial `CAMPO='valor'` compara igualdade textual exata; não é SQL. Pesquisa deve manter foco e permitir digitação contínua, colagem, seleção e resultados vazios.
- Filtros avançados: janela modal separada. Rascunho de condições e grupos, E/OU dentro de grupos e entre grupos. Adicionar/alterar/remover condições, adicionar grupo, limpar avançados. Aplicar confirma; Cancelar, Esc ou X descartam rascunho. Grupos vazios são ignorados. Janela principal fica bloqueada; validação interna não rouba foco do modal.
- Operadores: igual, diferente (exatos, sensíveis a maiúsculas); contém, não contém, começa/termina com (insensíveis); maior/menor, maior/menor ou igual (números finitos com ponto ou vírgula decimal, sem agrupamento de milhares); vazio/não vazio. Ausência de atributo é tratada como vazio no filtro. Comparação numérica inválida não corresponde.
- Pesquisa global, filtros de coluna e avançados combinam por E. Seletor de filtros ativos permite remover um filtro de coluna ou conjunto avançado; Limpar filtros limpa todos e a pesquisa. Alterações de filtros não sujam XML.
- Clique no cabeçalho de dados alterna ordem textual crescente, decrescente e lógica do XML; mudar coluna inicia crescente. Filtros e ordenação só afetam visualização, nunca a ordem salva. Marcações de registros ocultos podem permanecer em memória.

- Somente marcados: checkbox junto à pesquisa, menu Filtros e Ctrl+M na tabela/registro. Intersecta o resultado dos demais filtros, inclusive duplicados; não restringe o cálculo dos grupos de duplicidade. Contador do checkbox indica total marcado; status indica visíveis/total marcados. Desmarcar retira o registro imediatamente, inclusive último; desativar ou limpar/remover filtro mantém as marcas restantes. Marcação em massa atualiza a exibição. Sem marcas, grade vazia. Salvar com sucesso, abrir/recarregar desativam o filtro pois reiniciam marcas e índices; cancelar alterações mantém o filtro. Prévia XML permanece completa.

## Exclusão, salvamento e cancelamento
- Delete ou Excluir linhas solicita confirmação e marca como excluídos somente os registros com checkbox marcado **e visíveis**. Sem marcas visíveis mostra aviso. A gravação ocorre apenas ao salvar. Exclusão múltipla é uma operação de histórico. Marcas dos excluídos são removidas; desfazer recupera registros, não necessariamente suas marcas.
- Salvar confirma edição em curso, renderiza alterações e valida XML, verifica se bytes do disco mudaram, grava em temporário no mesmo diretório, sincroniza e verifica novamente antes de substituir. Erros preservam alterações em memória; não há backup automático. Não há garantia contra corrida concorrente ou bloqueio distribuído.
- Após salvar com sucesso, nova base de comparação, histórico e marcações limpos; numeração recalculada, filtros/ordenação continuam. Botão Salvar habilitado para edições/inserções/exclusões ou reparo de encoding pendente.
- Cancelar alterações (botão/menu Arquivo) habilitado para edições/inserções/exclusões pendentes, pede confirmação com Não padrão. Restaura valores e registros originais e descarta inserções pendentes em memória sem ler/gravar disco; mantém reparo de encoding aceito, filtros, pesquisa, ordenação, modo e marcas restantes. Cursor preservado quando possível. Limpa histórico se descarte confirmado.
- Atualizar (F5) relê arquivo do disco, reinicia filtros, marcações, histórico, ordenação e volta à tabela. Abrir outro arquivo, atualizar ou fechar com pendências pede salvar, não salvar ou cancelar operação. Salvar com falha não deve permitir continuar a ação destrutiva.

## Registro individual (Record View)
Tab fora da edição alterna tabela e registro individual; também disponível no menu Visualizar. Mostra Campo/Valor para apenas um registro, na ordem das colunas XML. Ao entrar pelo checkbox ou número, primeiro campo de dados fica ativo. Setas verticais navegam campos; Ctrl+Esquerda/Direita muda registro na ordem filtrada/ordenada. Clique/Enter/F2/duplo clique no valor permite edição de atributo existente. Usa os mesmos valores, marcação, cores, pesquisa, filtros, exclusão e histórico; sem cópia independente. Retornar à tabela seleciona campo correspondente. Sem registros visíveis, fica vazio.

## Código XML
Prévia somente leitura, do documento completo com alterações pendentes (não apenas linhas filtradas), indentada e colorida: tags azuis, atributos vermelhos, valores roxos, comentários verdes. RichEdit com RTF em lote e cache; se importação falhar, texto simples como fallback. Alterações invalidam cache. Não há edição direta do código; inserção, duplicação e exclusão pela visualização XML são bloqueadas. Ctrl+Z/Y podem operar sobre histórico do documento também nessa visualização.

## Histórico
Cada edição confirmada ou colagem que muda valor é uma ação; cada inserção/duplicação confirmada é uma ação independente; exclusão múltipla é uma ação única. Ctrl+Z desfaz, Ctrl+Y refaz. Nova alteração limpa refazer. Salvar, abrir/recarregar com sucesso ou cancelar alterações limpa histórico. Não registra pesquisa, filtros, ordenação, marcações ou navegação. Limite de 1.000 operações e orçamento aproximado de 16 MiB; ações antigas descartadas, ação individual superior ao orçamento limpa cadeia. Desfazer/refazer atualiza cores, estado dos botões, título, cache e seleção se visível; não escreve disco. Não confundir histórico com undo nativo dos campos de texto.

## Foco e botões
Após aviso/erro/confirmação/ajuda e fechamento de modal relacionado à tabela, devolver foco à visualização e cursor anteriores se disponíveis; não roubar foco de pesquisa ou janela modal ativa. Quando registro desaparece, selecionar alternativa válida. Pesquisa não deve perder foco a cada caractere. Botões Salvar, Cancelar, Remover filtro, Desfazer e Refazer devem refletir estado real sem depender de hover/clique. Menus podem encaminhar comandos que não têm efeito se indisponíveis.

## Atalhos por contexto
| Atalho | Contexto e ação |
|---|---|
| Ctrl+O / Ctrl+S / F5 | Abrir / salvar / atualizar |
| Alt+F4 / F1 | Sair / ajuda |
| Setas | Tabela: células; Record View: cima/baixo campos |
| Tab | Alternar tabela/registro fora da edição |
| Ctrl+Esquerda/Direita | Registro anterior/próximo no Record View |
| Home/End | Primeira/última coluna ou campo |
| Ctrl+Home/End | Extremos da tabela ou registros extremos no Record View |
| Page Up/Down | Navegação por página |
| Enter/F2 | Editar atributo selecionado |
| Enter / Esc | Confirmar / cancelar edição ativa |
| Shift+Enter | Quebra de linha no editor |
| Tab/Shift+Tab em edição | Confirmar e avançar/retroceder campo |
| Ctrl+C/V | Copiar/colar valor; # somente cópia |
| Ctrl+A/X | Selecionar/recortar texto no editor |
| Ctrl+Z/Y | Histórico na tabela, Record View e XML; texto local mantém atalhos nativos |
| Ctrl+Insert / Ctrl+D | Inserir / duplicar registro atual (tabela e Record View); texto mantém atalhos nativos |
| Shift+F10 ou tecla Menu | Menu de contexto da tabela/registro |
| Ctrl+M | Alternar somente marcados na tabela/registro |
| Espaço | Alternar marcação do registro ativo |
| Delete | Excluir registros marcados visíveis; em texto, edição local |
| Shift+clique checkbox | Marcação de intervalo |
| Esc no modal | Cancelar filtros avançados |

Atalhos globais da janela principal não devem operar durante modal. Não há Ctrl+H, Ctrl+G, seleção de múltiplas células ou outros atalhos do roadmap.

## Geração e verificação do hash APLIC
- Com XML aberto, Gerar Hash (ao lado de Abrir pasta ou no menu Arquivo) abre modal da pasta do arquivo, sem seleção parcial. Se houver edição ou reparo de encoding pendente, exige confirmação e salvamento bem-sucedido antes de abrir; recusa/falha interrompe.
- Lista arquivos regulares `.xml` (extensão sem distinção de caixa), tamanho em bytes e, após cálculo, MD5 e situação. PDFs, RTFs e subpastas não entram. Nenhum XML: Gerar Hash desabilitado; Verificar permanece disponível para identificar entradas ausentes no TXT.
- Gerar Hash calcula todos os XMLs diretamente no disco e substitui `HASH_ARQUIVOS_XMLS.TXT` somente após sucesso. Formato: nome ASCII em maiúsculas, `;`, MD5 hexadecimal maiúsculo de 32 dígitos, CRLF inclusive na última linha, ordenado por nome, sem BOM/cabeçalho. Nomes não ASCII, com controles ou ponto e vírgula, duplicados após normalização e XMLs não regulares são rejeitados explicitamente (compatibilidade além do exemplo não comprovada).
- Verificar não escreve: compara o MD5 atual de cada XML com sua entrada no manifesto. Situações: Conferido (igual), Divergente (MD5 diferente), Não registrado (XML sem entrada), Arquivo ausente (entrada sem XML; linha adicional com tamanho e MD5 atual indisponíveis (—)), Sem TXT (manifesto inexistente), Pendente (antes do cálculo), Gerado (após geração bem-sucedida) e Não verificado (falha). A linha inteira recebe fundo pastel e texto preto: Conferido/Gerado verde (#D9F2D9), Divergente vermelho (#FCE1E1), Arquivo ausente amarelo (#FFF5C5), Não registrado azul (#D9E8FA), Não verificado laranja (#FFE6D6), Sem TXT cinza (#EEEEEE) e Pendente branco (#FFFFFF). Seleção e alto contraste nativos prevalecem; foco sem seleção mantém contorno visível. A situação textual independe de cor.
- Totais por situação são exibidos no resumo. O resultado global só é Conferido quando o TXT coincide byte a byte com a representação canônica e há XMLs. Variações válidas de caixa, ordem e LF/CRLF são diagnosticadas por arquivo sem aceitar formato divergente. Linha inválida, nome duplicado após normalização ou codificação incompatível interrompem a verificação, sem declarar sucesso. Não equivale à validação oficial.
- Falhas de leitura, acesso, mudanças detectadas na pasta ou escrita interrompem; manifesto anterior não é substituído antes do sucesso. A lista é atualizada antes de cada operação explícita; se mudar durante o cálculo, a operação falha e pode ser repetida. Arquivos são lidos sem interpretação do XML e nunca modificados pelo gerador.
- Barra de status: não verificado, alterações pendentes ou resultado da última consulta; salvar/abrir/recarregar invalida a consulta. Não há monitoramento contínuo de alterações externas. Revalidar antes de enviar.
- Esc, X e Fechar encerram o modal e devolvem foco à visualização ativa quando disponível. Durante cálculo síncrono, aguardar conclusão; não há progresso granular ou cancelamento em execução. Pastas UNC são suportadas por caminho nativo, sujeitas à homologação e às permissões do servidor.

## Localizar duplicados

- Botão junto à pesquisa global e menu Duplicidades > Localizar duplicados. Modal nativo: pesquisar nomes de campos, marcar uma ou várias colunas, selecionar/desmarcar todas ou escolher comparação integral; pré-seleciona a coluna ativa quando for um campo de dados. Cancelar/Esc/X preservam o filtro anterior. Selecionar todas e Desmarcar todas atuam sobre todas as colunas, inclusive ocultas pela pesquisa de campos; pesquisar preserva as marcações anteriores.
- A chave composta exige igualdade simultânea de todos os campos escolhidos. Comparação textual exata dos valores XML decodificados em memória, incluindo alterações pendentes; sem normalização, conversão numérica ou comparação aproximada. Atributo ausente é diferente de atributo presente vazio. Checkbox e # não são campos XML. Registros excluídos são ignorados. Não identifica automaticamente chaves oficiais APLIC.
- Escopo padrão: todos os registros não excluídos; os demais filtros e a pesquisa continuam restringindo a exibição. Escopo opcional: calcular duplicidades apenas nos registros que satisfazem os demais filtros e pesquisa, antes de aplicar o próprio filtro de duplicidade. O escopo é dinâmico.
- Aplicar abre a tabela horizontal; apenas registros duplicados que também atendem aos demais filtros aparecem. Grupos ordenados pela primeira posição lógica no XML; ordenação de cabeçalho opera dentro dos grupos. # permanece estável até salvar/reabrir conforme regra existente. Contagem de grupos, envolvidos e excedentes (envolvidos menos grupos) refere-se ao escopo calculado, não necessariamente a todos os registros visíveis. Nenhum resultado: mensagem e filtro ativo com grade vazia.
- O filtro é listado nos filtros ativos, removível individualmente e por Limpar filtros. Recalcular após edições confirmadas, exclusões, desfazer/refazer, cancelamento, salvamento e alterações de pesquisa/filtros. Abrir/recarregar limpa a configuração. Record View permanece disponível.
- Menu Duplicidades: Marcar todos os duplicados visíveis; Marcar excedentes integralmente iguais; Marcar excedentes pelo critério de duplicidade. Desmarcar todos os registros está no menu Marcações. As três marcações automáticas solicitam confirmação e substituem todas as marcações anteriores, inclusive ocultas; não modificam XML nem histórico. A opção segura só marca grupos em que todos os atributos e valores de todos os membros do escopo são iguais, mantendo o primeiro registro visível em ordem lógica desmarcado. Grupos com divergências exigem revisão manual antes da exclusão. A opção por critério marca os demais membros visíveis de cada grupo, mesmo com divergências fora da chave, preservando o primeiro visível em ordem lógica (independente da ordenação visual). Exige confirmação com aviso explícito e opção Não por padrão. Sem excedentes ou ao cancelar, mantém as marcações anteriores. Se não houver excedentes seguros, nenhuma marcação é alterada. Excluir continua sendo operação explícita e confirmada, com Undo/Redo.
- Nenhuma geração de hash ou gravação é disparada apenas pela localização/marcação. Após salvar alterações, use o fluxo de hash existente.


## Listas nos filtros avançados (0.9.0)
- Está na lista / Não está na lista comparam o valor completo, exato e sensível a maiúsculas, acentos e zeros à esquerda, conforme igualdade existente. Ausente/vazio não está em lista não vazia; pode combinar Não está na lista com Não está vazio.
- Escolha coluna e operador e use `...`. Entrada por linha (padrão) ou vírgula (aceita também quebras de linha); remove entradas vazias, espaços externos e duplicatas, mantém a primeira ordem. Trocar para vírgula é recusado quando há vírgula interna. Sem sintaxe SQL. Lista vazia não pode confirmar nem criar condição. Após confirmar a lista, clique + Condição ou Alterar condição e depois Aplicar. Selecionar uma condição restaura seus dados. Alterar a coluna limpa o rascunho de lista para evitar reutilização indevida. Cancelar preserva a condição/filtros anteriormente confirmados.
- Extrair valores de texto recebe o nome da coluna atual; reconhece nome completo seguido de dois-pontos, espaços antes/depois e termina em ponto e vírgula, CR/LF, tabulação, barra vertical ou fim do texto. Ignora vazios e remove repetidos. Exibe ocorrências válidas, únicos e repetidos. Copiar respeita o formato (se incompatível, informa e usa linhas); Utilizar valores transfere para a lista, com confirmação de substituição (Não por padrão); se vírgula interna, muda para linhas. Editar o texto após extrair invalida o resultado anterior. Não consulta a base TCE nem interpreta chaves compostas como tuplas.
- Os filtros em lista mantêm E/OU, pesquisa, demais filtros, edição, histórico, ordenação e Record View. Não marcam nem removem dados automaticamente. Resumos apresentam quantidade de valores, não a lista inteira.

## Marcação em massa (0.9.0)
- Menu Marcações: marcar, desmarcar ou inverter registros visíveis pelos filtros; Desmarcar todos os registros limpa inclusive marcas ocultas e independe da duplicidade. Atalhos Ctrl+A e Ctrl+Shift+A somente na tabela/Record View; edição de texto não é interceptada.
- Cabeçalho da primeira coluna usa símbolos de checkbox para nenhum, parcial e todos; traço quando não há resultados. Clique alterna entre marcar todos os visíveis e desmarcar todos os visíveis. A marcação considera todo o conjunto filtrado, não só o trecho na tela; preserva ocultos.
- Atualiza checkboxes em lote; quando Somente marcados está ativo, recalcula a visibilidade depois da operação. Marcas não alteram XML ou histórico. Delete continua excluindo somente marcados visíveis, mediante confirmação. Revisar CDP antes da exclusão: o editor não confirma se a informação deve ser reenviada ao TCE.


## Inserir e duplicar registros (0.10.0)
- Botões Inserir linha e Duplicar linha junto à exclusão, menu Editar, menu de contexto na tabela/Record View, Ctrl+Insert e Ctrl+D quando a visualização de registros tem foco. Inserir requer XML com campos reconhecidos válidos (inclusive sem ROWs); Duplicar requer também registro atual visível. Duplicar copia valores atuais do registro em foco, não os checkboxes. Não altera o original. Na prévia XML as ações ficam desabilitadas.
- Modal Win32 com nome do arquivo, total de campos, pesquisa por nome e tabela Campo/Tipo e tamanho/Valor. A edição ocorre diretamente na coluna Valor, por um único EDIT sobre a célula; Campo e Tipo são somente leitura. Não existe mais campo inferior separado. Ao abrir, o primeiro campo recebe foco. Pesquisa preserva valores inclusive de campos ocultos. Não converte números, normaliza, trunca ou remove espaços/zeros.
- Teclado no formulário: setas para navegar na lista; Enter/F2 ou duplo clique inicia edição mantendo valor; digitação direta inicia substituição; Enter confirma e seleciona o próximo campo (no último permanece); Tab/Shift+Tab confirma e navega, saindo para os controles seguintes/anteriores nos limites da lista; Esc cancela somente a edição atual, e fora dela fecha com confirmação se o rascunho foi alterado. Durante edição, setas movem cursor textual, Shift+Enter insere quebra de linha e Ctrl+A/C/V/X/Z mantêm edição nativa. Ctrl+C/V na lista copia/cola o valor completo. Clicar fora ou rolar a lista confirma a célula. Ctrl+F foca pesquisa; Enter na pesquisa retorna à lista. Ctrl+Enter insere e fecha; Ctrl+Shift+Enter insere e continua, ambos confirmam a célula antes de validar o formulário. Enter comum na tabela nunca insere o registro completo.
- **Todos os atributos declarados em METADATA/FIELDS são obrigatoriamente serializados nos registros novos, inclusive vazios.** Atributos adicionais já reconhecidos nas colunas do documento são incluídos após os declarados; nenhum campo arbitrário é criado. Não há checkbox de presença. Campos não preenchidos são `Campo=""`; duplicação completa atributos ausentes do original com vazio apenas na cópia. Registros originais com atributos ausentes continuam intactos; não se altera sua política de edição. Sem campos reconhecidos válidos a inserção é desabilitada. XML com ROWDATA ausente/incompatível segue política de abertura atual.
- Quatro opções nesta ordem: Início do XML (padrão, inclusive duplicação), Antes do registro atual, Depois do registro atual, Final do XML. Todas referem-se à ordem lógica dos ROWs, não ao sort visual. Sem registro atual válido, Antes/Depois ficam desabilitados; em XML sem linhas início/final são equivalentes. A nova linha recebe ID estável maior que os anteriores, ainda que apareça no início/meio. A numeração é consolidada ao salvar/reabrir.
- Limpar campos pede confirmação padrão Não quando existem valores e deixa todos vazios, preservando a posição. Inserir confirma registro e fecha; Inserir e continuar confirma, limpa formulário/pesquisa, seleciona primeiro campo e preserva posição. Enquanto a posição não muda, novos registros consecutivos mantêm ordem de confirmação. Cada confirmação gera uma operação independente no histórico. Fechar/Esc descarta somente rascunho atual, pede confirmação se modificado e preserva confirmações anteriores.
- Registro totalmente vazio exige confirmação padrão Não, mas gera ROW com **todos** os atributos vazios. Avisos de tipo numérico conhecido e quantidade de caracteres acima de WIDTH são informativos, exigem confirmação e não modificam dados. Caracteres inválidos no XML bloqueiam confirmação. Não presume obrigatoriedade de valor, unicidade, formato de identificadores ou validação TCE.
- Todos os registros novos ativos participam de pesquisa, filtros avançados (incluindo listas/E/OU), duplicidades, marcações, ordenação e Record View. Excedentes preservam o primeiro visível na ordem lógica, não o menor ID. Novos registros iniciam desmarcados; filtro Somente marcados pode ocultá-los. Ao fechar o modal, seleciona a última inserção se visível, avisa quantos novos registros ficaram ocultos e mantém filtros/ordenação/marcas. A barra de status conta novos registros ativos não salvos.
- Verde para novos registros, amarelo em campos individualmente alterados desde a confirmação, azul quando marcados (amarelo > azul > verde > normal). Cursor ativo com contorno sobre os destaques; alto contraste usa cores do sistema. Inserção, duplicação, edição posterior e exclusão são em memória. Desfazer inserção oculta o registro, refazer restaura ID/posição/valores, sem marcar automaticamente. Inserir e excluir a mesma linha sem outras alterações não deixa o XML sujo; desfazer exclusão pode restaurá-la. Descarte global remove todas as novas linhas e suas marcas.
- Visualizador XML inclui novos ROWs ativos na ordem lógica. Renderização pontual preserva bytes dos elementos não alterados, metadados, comentários e formatação original; atributos novos em ordem de colunas com escape e validação. ROWDATA vazio/autocontido é suportado. Salvar consolida novas linhas, limpa destaque/histórico/marcas e invalida hash. Em falha, alterações ficam em memória. Hash exige salvar pendências antes de operar sobre bytes no disco.

## Organização dos menus (0.10.2)

- Filtros: Filtros avançados; Somente marcados (Ctrl+M); Limpar filtros. O comando Filtrar coluna selecionada foi retirado; use condições por campo nos filtros avançados.
- Duplicidades: Localizar duplicados; Marcar todos os duplicados visíveis; Marcar excedentes integralmente iguais; Marcar excedentes pelo critério de duplicidade.
- Marcações: Marcar todos os registros visíveis (Ctrl+A); Desmarcar todos os registros visíveis (Ctrl+Shift+A); Inverter marcação dos registros visíveis; Desmarcar todos os registros.
- Acesso nativo por Alt+A/E/V/F/D/M/J, respectivamente Arquivo, Editar, Visualizar, Filtros, Duplicidades, Marcações e Ajuda. Separadores agrupam operações afins.

## Informações de compilação (Ajuda > Sobre)
Cabeçalho com ícone, nome e versão; grupos Aplicação, Compilação e Projeto, campos em duas colunas e botões no rodapé, sem caixa de texto gigante. Exibe versão, arquitetura, SHA curto, estado Git, número/tentativa, data UTC, origem, workflow, ID da execução e compilador, além de licença do código próprio, compatibilidade e repositório. Copiar informações envia o SHA completo e os dados técnicos à área de transferência; Repositório oficial abre o navegador mediante ação do usuário. Campos não disponíveis são explicitados. Tab/Shift+Tab percorrem controles, Enter/Espaço acionam botões, Esc fecha; foco retorna à visualização anterior. Nenhum dado do XML ou identificação do computador é copiado.


## Atualizações disponíveis (Refs #24)
No menu Ajuda, Verificar atualizações consulta a última release estável oficial; Verificação automática de atualizações liga/desliga a consulta. Com a opção ativa, a primeira consulta ocorre após 10 segundos e as seguintes a cada 60 minutos enquanto o programa estiver aberto. A rede é consultada em segundo plano e falhas automáticas são silenciosas; consulta manual informa resultado ou falha. Aviso não modal é adiado durante edição, diálogo, minimização ou quando a janela principal não está em primeiro plano. Exibe versão atual, nova e arquitetura do EXE; Consultar novidades abre a release, Baixar nova versão abre o ZIP oficial no navegador, Mais tarde dispensa nesta sessão e Não avisar novamente grava a versão ignorada. Consulta manual permite rever uma versão ignorada. Preferências em %LOCALAPPDATA%/EditorXMLAPLIC/updates.txt; nenhuma informação do XML é enviada. Não instala, substitui, grava ou reinicia EXE; usuário decide quando atualizar. Homologação do verificador confirmada pelo mantenedor (18/18 cenários, Refs #24); recorrência testada com intervalo acelerado.

A apresentação refinada da notificação (Refs #29) usa cabeçalho com ícone, informações de versão instalada/nova/arquitetura agrupadas, explicação do download e três ações principais alinhadas com pictogramas GDI, destaque no download e botão de ignorar com ícone de silenciar. Em alto contraste, utiliza botões nativos sem desenho personalizado. Ignorar versão permanece botão explícito separado, sem alteração das preferências ou do fluxo de download. Janela continua não modal e sem ativação inicial.
