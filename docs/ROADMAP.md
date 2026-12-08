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
Fluxo integrado e CI ativos (ADR-027 a ADR-031). Release 0.11.0 publicada em 08/12/2026 após aprovação do licenciamento (Refs #17). Publicação automática integrada (Refs #21); primeira publicação por esse caminho concluída na v0.12.0 (PR #28, workflow 48055261924); cenários negativos restantes em #21 e validações manuais em #7. Aviso de atualização publicado na v0.12.0 (Refs #24); refinamento visual publicado em 0.12.1 (Refs #29, #31, PR #33). ISO-8859-1 integrado e homologado (Refs #34, PR #35); candidato 0.13.0 em preparação (Refs #36). Substituição automática do EXE fora do escopo. Metadados: pendências específicas na issue #5.
