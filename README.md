# Editor XML APLIC

Editor desktop nativo para visualizar, inserir, duplicar, editar e excluir registros de XMLs DATAPACKET/ROWDATA/ROW utilizados no APLIC. Desenvolvido em Rust e Win32 para ser pequeno, rápido e portátil. Não é editor XML genérico nem validador oficial do TCE-MT.

[![Última versão](https://img.shields.io/github/v/release/LucasOliverStacks/editor-xml-aplic)](https://github.com/LucasOliverStacks/editor-xml-aplic/releases/latest) [![CI](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/LucasOliverStacks/editor-xml-aplic/actions/workflows/ci.yml) [![Downloads](https://img.shields.io/github/downloads/LucasOliverStacks/editor-xml-aplic/total)](https://github.com/LucasOliverStacks/editor-xml-aplic/releases) [![Licença](https://img.shields.io/github/license/LucasOliverStacks/editor-xml-aplic)](LICENSE)

<a href="https://github.com/LucasOliverStacks/editor-xml-aplic/releases/latest"><img src="https://img.shields.io/badge/Baixar_%C3%BAltima_vers%C3%A3o-Windows_x86%2Fx64-0078D4?style=for-the-badge&amp;logo=windows&amp;logoColor=white" alt="Baixar última versão — Windows x86/x64" height="40"></a>

**Gratuito e portátil.** Não requer instalação nem DLLs de terceiros. Escolha o ZIP x64 ou x86 na página de download.

## Capturas de tela

![Editor XML APLIC com tabela de registros fictícios e gerador de manifesto MD5](docs/images/gerador-hash.webp)

*Editor XML APLIC v0.13.0 — edição de registros e geração de manifesto MD5 com dados fictícios.*

## Utilização
Windows 10 ou 11 em Intel/AMD. Execute `EditorXML-x64.exe` (preferencial em Windows x64) ou `EditorXML-x86.exe` (Windows 10 x86 ou WOW64 em Windows x64). Não requer instalador. Windows 11 não possui edição x86. Abra pelo botão Abrir, Ctrl+O, ou passe o caminho do XML como primeiro argumento. Para associação opcional: botão direito no XML > Abrir com > Escolher outro aplicativo > selecionar EXE; escolher Sempre afeta a associação de XMLs do usuário.

- Selecione células com mouse/setas, edite com Enter/F2/duplo clique e confirme com Enter. Esc cancela a edição em curso.
- **Inserir linha** (Ctrl+Insert) e **Duplicar linha** (Ctrl+D) abrem formulário dinâmico com os campos do XML. Edite diretamente a coluna Valor com Enter/F2; Enter confirma e avança, Tab/Shift+Tab navega, Esc cancela a célula. Ctrl+F pesquisa, Ctrl+Enter insere e Ctrl+Shift+Enter insere e continua. Preencha os valores, pesquise campos, escolha início (padrão), antes/depois do registro atual ou final; use Inserir e continuar para vários registros. Todos os atributos declarados são gravados nos novos registros, inclusive vazios. Novas linhas ficam verdes até salvar.
- Tab alterna tabela e registro individual. Pesquisa, filtros avançados e ordenação ajudam a localizar registros.
- **Duplicidades > Localizar duplicados** compara uma, várias ou todas as colunas, filtra e agrupa registros repetidos. A marcação opcional de excedentes pode considerar grupos integralmente iguais ou o critério escolhido, com confirmação e preservação de um membro visível.
- **Filtros avançados:** Está na lista / Não está na lista; botão `...` edita valores por linha ou vírgula e permite extrair automaticamente a coluna de texto copiado do TCE. Confirme a lista e adicione/altere a condição antes de aplicar.
- **Marcação em massa:** clique no cabeçalho da primeira coluna ou use Ctrl+A / Ctrl+Shift+A na tabela ou registro individual. Menu Marcações permite também inverter marcas visíveis e limpar marcas globais.
- **Somente marcados** (Ctrl+M) exibe apenas os registros marcados que atendem aos demais filtros, sem alterar o XML.
- Marque checkboxes e pressione Delete para excluir registros visíveis, com confirmação.
- Ctrl+Z/Ctrl+Y desfaz/refaz operações confirmadas. Ctrl+S salva; Cancelar descarta edições, inserções e exclusões pendentes; F5 relê o disco.
- **Gerar Hash** lista todos os XMLs da pasta atual e gera `HASH_ARQUIVOS_XMLS.TXT` (MD5); **Verificar** compara o manifesto com os bytes no disco, identifica XMLs conferidos, divergentes, não registrados e ausentes, e apresenta totais sem alterar o TXT. A tabela identifica situações com texto e fundos pastel por linha. Valide o resultado no pré-validador APLIC.
- A visualização XML é colorida, formatada e somente leitura. O arquivo não é reformatado no salvamento.

Trabalhe inicialmente em cópias e valide o resultado no APLIC. O editor aceita UTF-8 e, desde a versão 0.13.0, ISO-8859-1 declarado, preservando a codificação original no salvamento. Caracteres incompatíveis com ISO-8859-1 bloqueiam a gravação. Arquivos com bytes UTF-8 inválidos podem exigir conversão confirmada; confira os caracteres. Não há backup automático ou Salvar como. Executáveis não assinados podem gerar aviso SmartScreen.

Menus: Arquivo | Editar | Visualizar | Filtros | Duplicidades | Marcações | Ajuda. O comando Filtrar coluna selecionada foi removido; use filtros avançados para condições por campo.

## Compilação
No Ubuntu/Linux amd64 com Docker, BuildKit e acesso à internet para baixar imagens e dependências:

```sh
chmod +x build.sh generate-lockfile.sh
./build.sh
```

Alternativa: `sh build.sh`. O script executa Docker BuildKit com argumentos de metadados e exporta os executáveis em `dist/`. O Dockerfile usa Rust 1.85 slim Bookworm e MinGW, executa `cargo test --locked --lib` e compila os dois targets Windows. Não é necessário instalar Rust, Node ou Wine no host.

```text
dist/
  EditorXML-x64.exe
  EditorXML-x86.exe
  THIRD_PARTY_NOTICES.txt
```

O Cargo.lock deve ser versionado. A primeira build local gera-o automaticamente se ausente; se existente, usa --locked sem renová-lo. Se desatualizado, execute ./generate-lockfile.sh e revise o diff. Na CI (CI=true ou CI=1), a ausência do lockfile impede a build. A build não gera aplicativo Linux. O GitHub é a fonte oficial do código. Para homologar uma tarefa, baixe a branch indicada com Git, execute `./build.sh` no ambiente Docker e registre o SHA e os resultados no Draft PR. Correções são enviadas à mesma branch; ZIP de código-fonte é excepcional, somente quando solicitado. Consulte [CONTRIBUTING](CONTRIBUTING.md) para o fluxo completo. Consulte [TESTES](docs/TESTES.md) para homologação Windows. A versão vem de `Cargo.toml`; `build.rs` gera recursos, versão, data UTC, compilador real e metadados enviados pelo script. `./build.sh` captura SHA completo do checkout, estado Clean/Dirty/Unknown (inclui staged e arquivos não rastreados não ignorados), origem e, no GitHub Actions, workflow, número, tentativa e ID da execução. Sem Git, SHA/estado desconhecidos; sem CI, número/tentativa indisponíveis. Use o script para identificação correta; a chamada direta do Docker sem argumentos não identifica o checkout. A data UTC enviada ao Docker invalida a camada de compilação quando muda. Em Ajuda > Sobre, use Copiar informações para obter o SHA completo; o painel exibe SHA curto. Não editar fontes durante a compilação.

## Organização e documentação
- `src/`: núcleo XML, filtros, histórico, sintaxe e interface Win32.
- `assets/`: ícone e manifesto do executável.
- `Dockerfile`, `build.sh`, `build.rs`: compilação e recursos.
- [AGENTS.md](AGENTS.md): instruções de manutenção e desenvolvimento com IA.
- [CHANGELOG.md](CHANGELOG.md): histórico de versões.
- [FUNCIONALIDADES](docs/FUNCIONALIDADES.md): comportamento e atalhos.
- [ARQUITETURA](docs/ARQUITETURA.md): implementação e invariantes.
- [DECISOES](docs/DECISOES.md): escolhas técnicas.
- [TESTES](docs/TESTES.md): critérios e regressões.
- [ROADMAP](docs/ROADMAP.md): ideias futuras, sem autorização automática.

A versão atual inicia com a janela maximizada, inclusive ao abrir um XML por argumento. Consulte o CHANGELOG para o histórico e TESTES para homologação.

## Licenciamento e contribuição
Projeto independente, sem vínculo oficial com o TCE-MT ou outra instituição. Código próprio sob [The Unlicense](LICENSE), sujeito à confirmação de titularidade; componentes de terceiros mantêm suas licenças. Consulte [inventário de referência](THIRD_PARTY_NOTICES.txt). O mantenedor confirmou desenvolvimento próprio com IA, sem cópia de código de terceiros ou LeXML.exe, e ícone gerado por IA. O inventário e a auditoria foram integrados (ADR-032, PR #16); a revisão final de avisos e obrigações de runtime foi transferida para a preparação da versão (Refs #17). Software sem garantias ou compromisso de suporte. [Como contribuir](CONTRIBUTING.md) e [segurança](SECURITY.md).

CI definido em `.github/workflows/ci.yml`: runner Ubuntu 24.04 padrão, `build.sh`, testes Rust e compilação x86/x64, validação PE e checksums. Push/PR e execução manual (disponível quando o workflow estiver na branch padrão); alterações exclusivamente documentais dispensam compilação após análise. A execução de PR compila o checkout de integração, que pode ter SHA diferente da branch de origem. Artefatos temporários por sete dias somente quando a variável de repositório `CI_ARTIFACTS_ENABLED=true` for habilitada pelo mantenedor após confirmar condições gratuitas e bloqueio de gastos zero. Sem essa variável, compile localmente. A distribuição oficial é feita por GitHub Releases, com download público sem login. Consulte a [última versão estável](https://github.com/LucasOliverStacks/editor-xml-aplic/releases/latest). A versão 0.13.0 foi publicada automaticamente em 08/12/2026.

## Publicação oficial (ADR-031)

O workflow Release monta ZIPs x86/x64 com executável, licença própria, avisos originais coletados na build, metadados e checksums internos e externos. PRs validam sem publicar.

Para novas versões estáveis, preparar Cargo.toml, Cargo.lock e CHANGELOG, homologar e revisar licenciamento. No PR develop → main, incluir as linhas exatas PUBLICAR AUTOMATICAMENTE vX.Y.Z e LICENCIAMENTO E HOMOLOGACAO APROVADOS vX.Y.Z com a tag real. O proprietário deve aprovar e executar o merge commit; esse merge autoriza a publicação automática. Não é necessário disparar workflow nem copiar SHA. CI_ARTIFACTS_ENABLED=true permanece exigido sob custo zero. Versão inalterada ou de desenvolvimento não publica; tags/releases existentes são rejeitadas. Pré-releases continuam manuais.

Contingência: Release > Run workflow em main, validate (não publica) ou publish com RELEASE_PUBLISH_ENABLED=true, tag e confirmação PUBLICAR <tag> <SHA completo>. Desabilitar a variável após uso. O job de publicação verifica SHA atual, pacote e checksums e não sobrescreve tags. Se falhar após criar tag, interromper e avaliar recuperação autorizada.


## Atualizações
O verificador de novas versões estáveis consulta o GitHub em segundo plano, inicialmente após 10 segundos e depois a cada hora enquanto o editor estiver aberto. A opção pode ser desativada em Ajuda; a consulta manual continua disponível. O aviso oferece download do ZIP x86/x64 oficial pelo navegador, sem atualizar ou reiniciar o executável. Preferências locais em %LOCALAPPDATA%/EditorXMLAPLIC/updates.txt; não há envio de XML ou telemetria. Funcionalidade disponível desde 0.12.0 (Refs #24); refinamento visual e ícones publicados em 0.12.1 (Refs #29).
