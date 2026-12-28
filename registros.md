# AuzaCode — Registos de Desenvolvimento

## 2026-12-28 — Backend Windows Job Object

- Criado `native/auzacode-core/src/process/windows.rs` com FFI Win32 sem dependência externa.
- O lançamento configura um Job Object com `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, cria o processo com `CREATE_SUSPENDED`, tenta `AssignProcessToJobObject` e só chama `ResumeThread` após atribuição bem-sucedida.
- Falhas de configuração, criação, atribuição ou retoma encerram o processo ainda suspenso (quando aplicável), aguardam a sua saída e fecham os handles adquiridos. A falha de atribuição não permite fallback para processo sem Job Object.
- Implementados polling/espera do processo, terminação do Job Object e cleanup RAII. O fecho do wrapper fecha o Job Object e aguarda o processo directo.
- Adicionados testes Windows para execução com exit code conhecido, terminação do Job Object e escaping de argumentos com espaços/barras finais.
- Limitações actuais: herda o ambiente do processo pai; não herda stdin/stdout/stderr; ainda não fornece sinal graceful por CTRL_BREAK, limites de CPU/memória/I/O, nem integração com a registry `ProcessSupervisor` ou PTY.
- A matriz de CI executa Rust em Ubuntu, Windows e macOS. Run `52205356438` teve o runner Ubuntu concluído com sucesso, mas foi cancelado quando a alteração seguinte foi enviada, antes de confirmar Windows/macOS.
- Run da revisão com o backend Windows e teste de grupo POSIX: `52205622243`; o runner Ubuntu falhou apenas em `cargo fmt --check` por duas quebras de linha em `windows.rs`. A formatação foi corrigida em `9ee9edc4ab15a8f430cae3a75336f3cf0e164f84`. Nova execução: `52205717299`, pendente/sem jobs listados na última consulta. Nenhuma aprovação multiplataforma deve ser declarada até os três runners concluírem.
- O backend POSIX e o backend Windows são implementações iniciais distintas; nenhum deles constitui sandbox completo nem substitui o isolamento de extensões.
- `main` continua no commit `b282b1ac7d9ade659e4789603d808dba7598f7d8`; alterações apenas em `auzacode-dev`.

## 2026-12-28 — Backend POSIX e matriz multiplataforma

- A execução `52095839046` terminou com sucesso: Rust formatting, Clippy, testes do workspace, typecheck do cliente, typecheck dos testes unitários, scripts de build e verificações mobile passaram.
- Criado `native/auzacode-core/src/process/unix.rs`: `UnixProcessGroup::spawn` coloca cada comando num novo grupo POSIX antes de executar; fornece SIGTERM/SIGKILL ao grupo, polling e wait/reap do filho directo.
- Testes adicionados para terminação do grupo, sinal graceful e saída normal. Estes testes ainda precisam de demonstrar explicitamente a limpeza de descendentes em Linux e macOS.
- O backend POSIX não é sandbox: descendentes podem criar nova sessão/grupo; não impõe limites de CPU/memória e não elimina automaticamente o grupo em Drop. O proprietário deve sinalizar e recolher o processo.
- Criado workflow `native-platform-matrix` com runners Ubuntu, Windows e macOS para format, Clippy e testes Rust. A primeira edição continha um erro de sintaxe na expressão `runs-on`, causando runs sem jobs (`52205289784`, `52205315764`, `52205328727`); corrigido em `b8431293d7d2f3993811f0b517072925bdb5be26`.
- Run após a correcção: `52205356438`; estava pendente na última consulta. Não declarar a matriz aprovada antes do resultado dos três runners.
- A CI anterior `52095839046` confirmou todos os passos do baseline TypeScript/mobile e os checks Rust no Linux.
- Documentação de arquitectura e plano actualizados. O estado do Windows Job Objects permanece pendente; o backend POSIX é uma primeira camada de gestão de processos, não isolamento de segurança.
- A branch `main` não foi modificada.

## 2026-12-27 — Supervisor nativo de processos e reforço da CI

- Criado `native/auzacode-core/src/process.rs` com `ProcessSupervisor`, identificadores locais estáveis e estados explícitos `Starting`, `Running`, `Terminating`, `Exited` e `Failed`.
- O contrato suporta pedido de terminação graceful, deadline monotónico fornecido pelo chamador, escalonamento para force-kill apenas uma vez e rejeição de transições inválidas. O módulo não cria nem termina processos do sistema operativo.
- Adicionados testes unitários para arranque/saída, escalonamento após deadline, falha de spawn, transições inválidas, handles desconhecidos e overflow do deadline.
- Criado `docs/architecture/process-supervision.md` com sequência obrigatória de Windows Job Objects (`CREATE_SUSPENDED` → atribuição ao Job Object → `ResumeThread`), diferenças Unix, invariantes de segurança e limitações de integração com PTY.
- A CI passou a executar `pnpm run typecheck-test-unit` além do typecheck do cliente.
- Primeira execução após a implementação (`52095565904`) falhou em `cargo fmt --check`: o código ainda não estava formatado. Correcção de formatação aplicada.
- Segunda execução (`52095696360`) passou `cargo fmt --check`, mas Clippy detectou `redundant_pattern_matching` num teste. Correcção aplicada com `.is_none()`.
- Execução actual: `52095839046`, commit `3c5dae6f2f3e1ba3f268fb40958b6cf077149562`; estado observado: em curso. Ainda não há confirmação de Rust tests, TypeScript, build scripts ou mobile nesta execução.
- O head de `main` foi verificado como `b282b1ac7d9ade659e4789603d808dba7598f7d8`; as alterações foram feitas exclusivamente em `auzacode-dev`.
- Limitação explícita: não existe ainda backend de processos Windows/Linux/macOS, Job Objects, grupos de processos Unix, limites de recursos ou integração Rust/PTY. A próxima etapa é validar o contrato na CI, adicionar execução de teste PTY e implementar backends reais com testes multiplataforma.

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


## 2026-12-13 — Primeira auditoria técnica do fork

### Baseline observada
- Código-base: Code - OSS `1.152.0`.
- `.nvmrc`: Node `24.22.3`; `package.json`: `pnpm@12.26.0`.
- Estrutura upstream confirmada: `src/`, `build/`, `extensions/`, `test/`, `scripts/`, `resources/` e `remote/`.
- O upstream já possui target mobile web isolado: `build/next/mobile.ts`, `build/next/mobilePolicy.json`, `build/next/MOBILE.md`, `build/next/mobileSmoke.ts` e scripts associados no `package.json`.
- O target mobile existente é Agents/Sessions mobile web; não equivale a uma IDE móvel completa com editor/workspace/terminal/debugger.
- Não foi encontrado `Cargo.toml` na raiz nem resultado para pesquisas por `Cargo.toml`, `JobObject` e `CreateJobObject`. `extensions/rust` é a extensão de linguagem Rust upstream, não implementação nativa AuzaCode.
- `product.json` ainda apresenta identidade Code - OSS/Microsoft, Copilot como agente de chat predefinido e endpoints Microsoft. A personalização requer auditoria de dependências e consumidores antes de alterações.
- `.github/workflows/pr.yml` atende pull requests para `main` e `release/*` e merge queue de `main`; não tem trigger de push para `auzacode-dev`.
- Consulta de Actions para `auzacode-dev`: zero execuções registadas.

### Limitações de execução
- Ambiente disponível: Node `22.16.0`, Git `2.47.3`.
- `pnpm`, `rustc` e `cargo` não estão instalados.
- `git ls-remote` falhou por erro DNS ao resolver `github.com`; clone integral e execução local não foram possíveis.
- Não foram executados builds, testes, typecheck ou lint. Nenhum resultado foi marcado como aprovado.

### Decisões de sequência
1. Auditar `product.json`, endpoints, telemetria, marketplace, autenticação, extensões embutidas e branding antes de rebranding.
2. Criar uma CI de desenvolvimento compatível com runners GitHub-hosted, sem depender dos runners privados do upstream, após definir os checks e custos de instalação.
3. Definir contratos TypeScript/Rust e workspace Cargo mínimo com CI antes de implementar serviços nativos.
4. Priorizar os serviços nativos do backlog por risco e dependências: processos/PTY/Job Objects, broker/capacidades, filesystem, instalação/rollback e isolamento.
5. Reutilizar o target mobile upstream como ponto de partida e planear separadamente a IDE mobile completa.

**Estado desta sessão:** apenas auditoria de leitura e actualização de documentação. Não houve alteração de código-fonte nem execução de testes.

## 2026-12-13 — CI inicial da branch de desenvolvimento

- Criado `.github/workflows/auzacode-dev.yml` na branch `auzacode-dev`.
- Trigger: push para `auzacode-dev`, pull request para `main` e execução manual (`workflow_dispatch`). Alterações exclusivamente documentais (`*.md`, licenças e avisos) são ignoradas para evitar reinstalação completa sem alteração de código.
- Runner: `ubuntu-latest` GitHub-hosted; permissões mínimas `contents: read`; concorrência por ref; checkout sem persistir credenciais.
- Node usa `.nvmrc`; pnpm usa a action local upstream que lê a versão fixada em `package.json`.
- Checks definidos: instalação frozen-lockfile, typecheck do cliente, testes dos scripts de build, testes do target mobile e verificação da fronteira de dependências mobile.
- A criação do workflow não significa que os checks passaram. A execução desencadeada pelo push ainda precisa de ser consultada.


### Resultado da primeira execução da CI
- Execução `49106457591` iniciou no runner GitHub-hosted e concluiu em falha na etapa `Setup Node.js`.
- Causa observada nos logs: `actions/setup-node` recebeu `cache: pnpm` antes da instalação do executável `pnpm`; erro: `Unable to locate executable file: pnpm`.
- Correcção aplicada em `.github/workflows/auzacode-dev.yml`: removida a opção de cache do `setup-node`, mantendo a instalação do pnpm na etapa seguinte através da action local upstream.
- Commit da correcção: `dbcef9edfb50d56cd0a8998878238e5f4d44c73a`.
- Ainda não há execução observada para o commit da correcção; a alteração via integração não originou uma nova execução visível nesta consulta. É necessário iniciar `workflow_dispatch` no separador Actions ou provocar um evento de PR/push permitido para validar os restantes passos.
- Estado: falha de bootstrap corrigida no ficheiro; correcção ainda não validada por uma segunda execução.


### Auditoria do terminal e correcção do backlog herdado
- `NodePtyHostStarter` cria o processo separado `ptyHost` através do IPC do VS Code.
- `ptyHostMain.ts` regista `PtyService` num canal IPC; `PtyHostService` acompanha heartbeat, falhas e reinícios.
- `TerminalProcess` importa `spawn` de `node-pty`, chama `spawn(...)`, consome `onData`, aplica flow control e regista `onExit`; os listeners são descartáveis, mas isto não equivale ao contrato de leitura cancelável pretendido para o núcleo Rust.
- `src/vs/base/node/processes.ts` termina árvores de processos com `taskkill /T` (e `/F` quando forçado) no Windows; não foi identificada associação prévia a Windows Job Objects no código inspeccionado.
- Consequência: o backlog de facade/testes Rust anteriormente descrito como implementado não está presente no estado do fork inspeccionado. Até localizar esses artefactos noutro ref, os itens devem ser tratados como não encontrados, não como implementados.


### Auditoria de configuração do produto
- `product.json` declara 46 chaves de configuração, incluindo identidade e identificadores de aplicação Code - OSS/Microsoft.
- `defaultChatAgent.extensionId` é `GitHub.copilot`; `voiceWsUrl` aponta para `falcon-caas.mai.microsoft.com`.
- `reportIssueUrl`, `licenseUrl` e `serverLicenseUrl` apontam para o repositório Microsoft VS Code.
- `builtInExtensions` inclui três extensões de depuração publicadas sob `ms-vscode`.
- `extensionsGallery` e `mcpGallery` não estão declaradas em `product.json`; o código `ExtensionGalleryManifestService` considera a galeria indisponível quando `extensionsGallery.serviceUrl` não existe. A integração Open VSX/registry AuzaCode continua por desenhar.
- `trustedExtensionAuthAccess` inclui autorizações específicas de extensões GitHub/Microsoft; requer revisão antes de alterar a identidade do produto.
- Não foi alterado `product.json`: rebranding seguro exige inventariar identificadores, caminhos de dados, autenticação, serviços remotos, URLs de licença e consumidores em todo o código.

### Segunda falha da CI e correcção aplicada
- Execução `49106532930` passou checkout, setup Node e setup pnpm; falhou durante `pnpm install --frozen-lockfile` ao compilar `kerberos@2.1.1`.
- Erro concreto: `fatal error: gssapi/gssapi.h: No such file or directory`.
- Correcção aplicada no workflow: instalar `libkrb5-dev` antes da instalação das dependências nativas.
- Commit da correcção: `600b7856554c2e1bafdcc06cd3b75e77542b8e6d`.
- A execução para este commit ainda não foi observada; instalação e testes continuam sem validação após esta correcção.


### Terceira execução da CI (em curso no momento do registo)
- Execução `49106740645`, disparada pelo commit `600b7856554c2e1bafdcc06cd3b75e77542b8e6d`.
- Checkout, Node `24.22.3`, instalação do pnpm e instalação de `libkrb5-dev` concluíram com sucesso.
- A instalação `pnpm install --frozen-lockfile` estava em execução; typecheck, testes de build e validações mobile ainda não tinham começado.
- Resultado final ainda não disponível; não classificar a baseline como aprovada.


### Quarta execução da CI — falha em dependência nativa
- Execução `49106740645` terminou com `failure`.
- Checkout, Node `24.22.3`, setup pnpm e instalação de `libkrb5-dev` concluíram.
- `pnpm install --frozen-lockfile` falhou no script de instalação de `native-keymap@3.5.0` (`node-gyp rebuild`).
- O log reporta falha de `pkg-config` ao resolver as bibliotecas `x11` e `xkbfile`; os restantes checks foram ignorados por dependerem da instalação.
- Correcção aplicada no workflow: adicionar `libx11-dev`, `libxkbfile-dev` e `pkg-config` à lista de pré-requisitos nativos, mantendo `libkrb5-dev`.
- Commit da correcção: `d01c42f5d4d0dd09bfab6a1c142f77ca0611f67e`.
- A correcção ainda precisa de ser validada por nova execução; não há checks aprovados nesta pipeline.


## 2026-12-13 — Primeira base nativa Rust

- Criado workspace Cargo na raiz (`Cargo.toml`) com membro `native/auzacode-core`; sem dependências externas nesta primeira camada.
- Criado crate `auzacode-core` com `WorkspaceFs`: abertura de raiz canónica, validação de caminhos relativos, rejeição de traversal/absolutos, confinamento de caminhos existentes, leitura, escrita, criação de directório, listagem e remoção de ficheiros.
- Adicionados testes unitários para operações básicas, traversal e symlink para fora do workspace. O alvo de symlink foi criado explicitamente para tornar o caso de teste determinístico.
- Limitação de segurança documentada no próprio crate: a facade não é sandbox e a verificação por caminhos não elimina TOCTOU contra processos concorrentes hostis; isolamento real exige handles de directório e controles do SO.
- Adicionadas etapas Rust ao workflow: instalação de stable + rustfmt/clippy, `cargo fmt --check`, `cargo clippy -D warnings` e `cargo test`.
- Os ficheiros foram publicados em `auzacode-dev`. A compilação e os testes Rust ainda não foram executados neste ambiente; a validação depende da próxima execução Actions.
- O workflow foi actualizado por commit da API de conteúdo. A consulta de execuções para o commit do workflow não devolveu run; é necessário confirmar no separador Actions ou executar manualmente `workflow_dispatch`. Não assumir que a pipeline foi disparada automaticamente.
- Commits: filesystem/testes `032305fcf8d9077e235905d6de8ffd418b785a76`; gates Rust `f15dc3ed6b72c0422446636e0f2dece7050a3937`.


### Revisão de formatação do núcleo Rust
- Ajustadas quebras de linha da facade para conformidade com o formato Rust padrão antes da primeira execução de `cargo fmt --check`.
- A formatação ainda não foi verificada pelo executável rustfmt local, indisponível no ambiente. A verificação está configurada na CI.
- Commit: `2fba532f47f590116949294c0c41fc6e1bd07180`.


### Extensão do núcleo nativo — cancelamento cooperativo
- O crate `auzacode-core` passou a expor `CancellationToken`, clonável entre tarefas, com cancelamento idempotente, consulta de estado, espera bloqueante e espera com timeout.
- O estado partilhado usa `Arc`, `AtomicBool`, `Mutex` e `Condvar`; o cancelamento acorda todos os waiters. A API documenta que as esperas bloqueiam a thread e não devem ser chamadas directamente numa thread de executor async.
- Adicionados testes para propagação entre clones, despertar de waiter, idempotência e timeout.
- A facade de filesystem foi reforçada para rejeitar componentes symlink em caminhos existentes e pais de escrita, incluindo symlinks que apontam para dentro do próprio workspace. Adicionados testes para symlink interno e externo.
- Isto ainda não implementa leitura cancelável do PTY: é apenas a primitiva de cancelamento necessária para o contrato posterior.
- Commit da primitiva: `12d60cb0f1715bcdab5416380703f05adfb5b610`; reforço de symlink: `ea44f2f912ddade442e19cca4db2616779338d64`.
- Nenhum teste Rust foi executado até ao momento; rustc/cargo/rustfmt não estão disponíveis no ambiente local. A CI contém os comandos de validação, mas a execução manual ainda é necessária devido à ausência de um novo run observado após commits feitos pela integração.


### Revisão estática adicional do núcleo Rust
- A resolução de caminhos foi endurecida para detectar e rejeitar symlinks em cada componente do caminho, tanto em leitura como nos directórios-pai de escrita. Isto evita aceitar symlinks internos e externos no caminho normal da facade.
- A primitiva de cancelamento usa sincronização partilhada para evitar perda de notificações entre a verificação do estado e a espera na condition variable.
- Ajustadas quebras de linha para aproximar o código do formato rustfmt. A confirmação final continua dependente de `cargo fmt --check` no runner.
- Commit de hardening: `ea44f2f912ddade442e19cca4db2616779338d64`; commits de formatação: `2fba532f47f590116949294c0c41fc6e1bd07180` e `c5de71513ea419da4c2e4fd548aa4fdd2d1bf39d`.
- Head verificado de `auzacode-dev`: `c5de71513ea419da4c2e4fd548aa4fdd2d1bf39d`.
- Head verificado de `main`: `b282b1ac7d9ade659e4789603d808dba7598f7d8`; não foi alterada.
- O workflow actual contém os checks Rust e dependências nativas Kerberos/X11/XKB. Não há nova execução Actions visível para os commits criados pela integração; a validação real continua pendente de `workflow_dispatch`.


## 2026-12-14 — Canal nativo com backpressure e leitura cancelável do PTY

- Núcleo Rust: criado `cancellable_channel(capacity)`, canal limitado com `SyncSender`, envio/recepção cooperativos e cancelamento; a capacidade mínima efectiva é 1 para evitar um canal rendezvous acidental.
- O envio verifica cancelamento e desconexão, mantendo o item quando a fila está cheia; a recepção distingue item, cancelamento e desconexão.
- Adicionados testes para transferência, desconexão, bloqueio de sender cancelado e cancelamento do receiver.
- CI da execução `49324033852` passou por `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace` para o commit `b77b7abce613038df839a503f735a63d884376b5`. As dependências do sistema também instalaram correctamente; instalação pnpm e checks TypeScript/mobile ainda estavam em curso no momento deste registo.
- O PTY upstream continua baseado em `node-pty`, eventos `onData` e flow control por high/low watermarks. Não se deve substituir este fluxo por uma fila Rust isolada sem desenhar o transporte IPC e a semântica de acknowledgements.
- Em `TerminalProcess`, implementado `readData(signal)` como AsyncGenerator: cada consumidor tem subscrições próprias; abortar termina apenas o leitor, não mata o processo; no exit normal, os dados já enfileirados são drenados; listeners são libertados no `finally`.
- A interface `ITerminalChildProcess` expõe o método como opcional para compatibilidade com implementações alternativas.
- Adicionado teste de integração que inicia um processo nativo, lê um marcador de stdout, aborta o reader e confirma que o PTY continua vivo antes do shutdown.
- Commits: canal Rust `3369550771ecf221435e0c947aa8af8ff024e150`; correcção rustfmt `470ecffaa2542a5398d4b4ff61944cf52bfd86865`; reader PTY `5983e6f73bc6cecd3e4c9fbf46f2358c5e3073b3`; interface `0cecb4ec7724333235e2ddf99e74c5cc66cf8c54`; teste `b77b7abce613038df839a503f735a63d884376b5`.
- Estado de validação: Rust passou em CI na execução 19. A validação do TypeScript, teste de integração do PTY e checks mobile ainda aguardam resultado final da mesma execução.
- Limitação: o canal Rust ainda não está ligado ao PTY por FFI/IPC; a leitura cancelável actual é uma API TypeScript de consumidor e o canal Rust é um primitivo nativo para futura ponte. Não declarar integração end-to-end Rust/PTy concluída.
