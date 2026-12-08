# Roadmap — ideias não autorizadas para implementação automática

A base atual já atende às funcionalidades principais, incluindo geração e verificação do manifesto de hashes APLIC (0.7.0); e localização de duplicados por chave configurável (0.8.0); filtros de lista, extração de texto e marcação em massa (0.9.0); inserção e duplicação de registros (0.10.0); não tratar essas funções como pendentes. O usuário decidiu adiar as sugestões abaixo. Não há prazo ou versão comprometida; só implementar mediante solicitação explícita. Antes de iniciar, verificar código e documentação atuais.

| Área | Ideias futuras |
|---|---|
| Produtividade | Localizar/substituir (Ctrl+H), edição em massa de marcados, ampliar menu de contexto além das ações atuais de registro, seleção de múltiplas células |
| Integração | Copiar registros com cabeçalhos, colar intervalos TSV do Excel, exportar CSV de todos/filtrados/marcados |
| Navegação | Fixar checkbox e #, ocultar colunas, ir para linha (Ctrl+G), autoajuste, Ctrl+F, tooltips |
| Conveniência | Arquivos recentes, abrir por arrastar/soltar, contador de células alteradas |
| Visualizador | Numeração de linhas, pesquisa, zoom, quebra de linha, copiar código completo, tamanho/encoding |
| Integridade | Backup automático opcional com retenção, aprofundar garantias de substituição e concorrência, validação de campos se requisitos oficiais disponíveis |
| Qualidade | Ampliar testes de encoding, histórico, arquivos grandes, regressões GUI, métricas de desempenho e DPI |

Salvamento com temporário sincronizado e duas verificações de alteração externa **já existe**; não tratar essas proteções como funcionalidades ausentes. Backup automático, locking distribuído e garantias adicionais não estão implementados. Operações futuras em massa devem considerar histórico agrupado e preservar integridade.

Fora do escopo: suporte Linux/macOS, múltiplos estilos, modo escuro, frameworks web e editor XML genérico. Não reintroduzir sem decisão explícita. O objetivo continua ser estabilidade e produtividade, não quantidade de recursos.

## Infraestrutura
Fluxo integrado e CI ativos (ADR-027 a ADR-031). Releases estáveis 0.11.0, 0.12.0, 0.12.1 e 0.13.0 publicadas em 08/12/2026; versão vigente 0.13.0 (PR #38). Publicação automática comprovada nas três últimas versões; dispatch validate e 32/32 cenários isolados de autorização aprovados (REG-043, #21; encerramento formal após revisão documental). CI manual e checks obrigatórios em develop/main homologados (#7 encerrada). Metadados de compilação aceitos pelo mantenedor (#5 encerrada), com limitações de evidência individual em REG-034 a REG-036. Aviso de atualização publicado em 0.12.0 (#24), refinamento visual em 0.12.1 (#29) e ISO-8859-1 em 0.13.0 (#34); issues de preparação #26, #31 e #36 encerradas. Substituição automática do EXE fora do escopo. README oficial com botão de download permanente e captura de tela (#39 concluída). Testes permanentes de autorização podem ser considerados melhoria futura, sem implementação automática. Consultar TESTES.md e issues para evidências e limitações.
