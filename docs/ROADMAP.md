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
Fluxo integrado definido no ADR-027: issues, branches, Draft PRs e homologação por commit. Metadados de builds implementados (ADR-029); proteções configuradas pelo mantenedor, confirmação independente pendente. CI e artefatos opcionais integrados à develop (ADR-030, PR #8); execução 47927916310 concluída com sucesso. PR documental aprovado (Refs #9), checks obrigatórios salvos pelo mantenedor e bloqueio/liberação homologados na develop (Refs #11); disparo manual e validações na main pendentes. Release automatizada integrada (ADR-031, PR #14); disparo manual e publicação real pendentes. Inventário e auditoria de licenciamento integrados (ADR-032, PR #16); issue #15 encerrada por decisão do mantenedor, com avisos definitivos e obrigações runtime transferidos para #17. Preparação 0.11.0 em andamento (Refs #17); homologação funcional, promoção para main e publicação autorizada pendentes. Publicação permanece bloqueada por licenciamento incompleto. Aviso de atualização autorizado e em implementação/homologação (Refs #24); substituição automática do EXE permanece fora do escopo.
