# AuzaCode — Registos de Desenvolvimento

Este ficheiro mantém um histórico factual. Acrescentar entradas cronológicas; não apagar falhas ou decisões antigas sem preservar o contexto.

## 2026-12-13 — Repositório e decisões de base

### Repositório
- Repositório público: `auzanojoaquim/auzacode`.
- Fork baseado em Microsoft VS Code / Code - OSS.
- Branch de desenvolvimento: `auzacode-dev`.
- A branch foi confirmada via GitHub e, no momento da verificação, aponta para o commit `b282b1ac7d9ade659e4789603d808dba7598f7d8`.
- A branch e a `main) apontavam para o mesmo commit upstream na verificação. Não foi feita alteração à `main`.

### Decisões confirmadas pelo responsável
- Migração para Rust gradual, não integral.
- Alvos multiplataforma: desktop, web e mobile.
- Compatibilidade com o Code - OSS como prioridade alta.
- Dart/Flutter excluídos do plano actual.
- Idiomas previstos: português, inglês, francês, espanhol, japonês e chinês.
- Desenvolvimento exclusivo na branch `auzacode-dev`.

### Documentação
- Foram definidos os documentos `plano.md`, `plano-dev.md), `instrucoes.md) e `registros.md`.
- A importação do fork já ocorreu; a fase inicial deve ser baseline e auditoria, não uma nova importação.
- O README upstream permanece por enquanto. A sua adaptação deve preservar as referências legais e distinguir AuzaCode da distribuição oficial Microsoft.

### Verificações desta sessão
- Consulta de metadados do repositório: sucesso.
- Consulta da branch `auzacode-dev`: sucesso.
- Leitura de `README.md` na branch: sucesso; contém README original Code - OSS.
- Consulta de `plano.md`, `plano-dev.md`, `instrucoes.md) e `registros.md`: 404; não estavam presentes na branch no momento da consulta.
- Head da branch verificado: `b282b1ac7d9ade659e4789603d808dba7598f7d8`.
- Permissões reportadas pelos metadados do repositório: push/admin true. Isto não garante que a integração conectada tenha permissão efectiva para escrever.
- Não foram executados builds, testes Rust, testes TypeScript, lint ou CI nesta sessão.
- Não foi feita qualquer alteração ao código-fonte nesta sessão.

### Backlog herdado ainda não validado
Filesystem facade, testes da facade, broker universal, instalador transaccional, rollback de extensões, WASM/WASI, assinaturas criptográficas, isolamento de extensões, Windows Job Objects pré-spawn, leitura cancelável de PTY e LSP/diagnósticos carecem de auditoria directa do código e execução dos testes. Os estados históricos não equivalem a validação actual.

## Próxima entrada obrigatória

Depois de obter acesso de escrita e publicar estes documentos:
1. Registar os SHAs dos commits criados.
2. Inspeccionar a estrutura do código e os workflows.
3. Registar versões de toolchains e comandos de baseline.
4. Actualizar o backlog com paths e resultados de testes reais.
