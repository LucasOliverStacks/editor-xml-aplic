# Editor XML APLIC

Editor desktop nativo para visualizar, inserir, duplicar, editar e excluir registros de XMLs DATAPACKET/ROWDATA/ROW utilizados no APLIC. Desenvolvido em Rust e Win32 para ser pequeno, rápido e portátil. Não é editor XML genérico nem validador oficial do TCE-MT.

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

Trabalhe inicialmente em cópias e valide o resultado no APLIC. Arquivos com bytes UTF-8 inválidos podem exigir conversão confirmada; confira os caracteres. Não há backup automático ou Salvar como. Executáveis não assinados podem gerar aviso SmartScreen.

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
Projeto independente, sem vínculo oficial com o TCE-MT ou outra instituição. Código próprio sob [The Unlicense](LICENSE), sujeito à confirmação de titularidade; componentes de terceiros mantêm suas licenças. Consulte [inventário preliminar](THIRD_PARTY_NOTICES.txt). O mantenedor confirmou desenvolvimento próprio com IA, sem cópia de código de terceiros ou LeXML.exe, e ícone gerado por IA. O inventário e a auditoria foram integrados (ADR-032, PR #16); a revisão final de avisos e obrigações de runtime foi transferida para a preparação da versão (Refs #17). Software sem garantias ou compromisso de suporte. [Como contribuir](CONTRIBUTING.md) e [segurança](SECURITY.md).

CI definido em `.github/workflows/ci.yml`: runner Ubuntu 24.04 padrão, `build.sh`, testes Rust e compilação x86/x64, validação PE e checksums. Push/PR e execução manual (disponível quando o workflow estiver na branch padrão); alterações exclusivamente documentais dispensam compilação após análise. A execução de PR compila o checkout de integração, que pode ter SHA diferente da branch de origem. Artefatos temporários por sete dias somente quando a variável de repositório `CI_ARTIFACTS_ENABLED=true` for habilitada pelo mantenedor após confirmar condições gratuitas e bloqueio de gastos zero. Sem essa variável, compile localmente. A distribuição oficial será feita por GitHub Releases, com download público sem login. A versão 0.11.0 está em preparação para homologação; a tag e a publicação oficial ainda não foram realizadas.

## Publicação oficial (ADR-031)
O workflow `.github/workflows/release.yml` prepara e valida dois ZIPs portáteis, um por arquitetura, cada um com EXE, SHA256SUMS.txt, BUILD-INFO.txt, LICENSE e THIRD_PARTY_NOTICES.txt coletado no mesmo ambiente de build. DOWNLOAD-SHA256SUMS.txt verifica os ZIPs. A coleta não substitui a revisão de obrigações específicas do runtime; o bloqueio de publicação permanece até conclusão dessa revisão. PRs que afetam a distribuição exercitam a preparação sem publicação. Artefatos temporários dependem de CI_ARTIFACTS_ENABLED=true e expiram em sete dias. Após integração à main, executar Release > Run workflow, branch main, modo validate (padrão). Nenhuma tag é criada nesse modo.

Somente após homologação do SHA da main, revisão completa de licenças/direitos, versão e CHANGELOG preparados, confirmação de custo zero e autorização explícita, o mantenedor pode habilitar temporariamente RELEASE_PUBLISH_ENABLED=true e executar modo publish, informando tag igual à versão Cargo e confirmação literal `PUBLICAR <tag> <SHA completo>`. Desabilitar a variável após publicação. Tags estáveis vX.Y.Z e pré-releases alpha.N/beta.N/rc.N são suportadas; dev não é publicável. Pré-releases não são marcadas latest. O job de publicação usa token de escrita apenas nessa etapa, verifica pacote e SHA, rejeita tags/releases existentes e não força atualização. Caso a publicação falhe após criar tag ou draft, interromper e inspecionar; recuperação exige autorização separada, sem apagar ou mover tag protegida. Revisão de licenças e primeira publicação ainda pendentes; o inventário preliminar bloqueia publish.
