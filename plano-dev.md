# AuzaCode — Plano de Desenvolvimento

Este plano parte do fork já existente do Code - OSS em `auzanojoaquim/auzacode`. A fase de importação do repositório está concluída; o trabalho inicial agora é estabelecer baseline, auditar e integrar as alterações AuzaCode. Desenvolver exclusivamente em `auzacode-dev`.

## Regras de execução

- Ler este ficheiro, `plano.md`, `instrucoes.md` e `registros.md) antes de cada ciclo.
- Inspeccionar o estado real do repositório antes de editar.
- Repetir: inspeccionar → planear → implementar → testar → corrigir → registar.
- Não interromper após uma tarefa isolada quando houver outras tarefas executáveis na mesma fase.
- Não inventar testes, resultados, commits, deploys ou funcionalidades.
- Se não houver ambiente para executar testes, fazer análise estática possível e registar claramente a limitação.
- Nunca escrever na `main`; confirmar branch antes de qualquer alteração.
- Preservar upstream, histórico e licenças do Code - OSS.

## Fase 0 — Baseline do fork e ambiente

**Estado:** fork criado; baseline técnico ainda por validar.

- Confirmar remotos: `origin=https://github.com/auzanojoaquim/auzacode.git`, `upstream=https://github.com/microsoft/vscode.git`.
- Confirmar branch activa e head; criar/usar `auzacode-dev`.
- Registar commit-base, versão upstream e estado limpo/sujo.
- Inspeccionar estrutura, scripts, toolchains, CI, workflows, dependências e documentação.
- Executar, quando disponível, instalação limpa, lint, typecheck, testes e build de produção conforme os scripts upstream.
- Registar SO, versões de Node/npm/Yarn, Rust/Cargo e requisitos de memória/disco.
- Não actualizar dependências em massa antes de baseline reproduzível.

**Aceitação:** relatório de baseline com comandos, versões, resultados e falhas reproduzíveis.

## Fase 1 — Identidade e integração AuzaCode

- Definir nome, ícones, assets, textos, identificadores e metadados próprios.
- Separar branding próprio de referências upstream legalmente necessárias.
- Auditar telemetria, endpoints, autenticação, serviços Microsoft e marketplace.
- Definir configuração de build e distribuição AuzaCode.
- Preservar atribuições, MIT, THIRD-PARTY NOTICES e licenças.
- Documentar decisões de compatibilidade e funcionalidades desactivadas/substituídas.

**Aceitação:** identidade própria sem remoção de avisos legais nem dependências proprietárias implícitas.

## Fase 2 — Arquitectura Rust e contratos

- Definir workspace Cargo e convenções de crates apenas após inspeccionar a estrutura existente.
- Definir IPC/API versionada, serialização, erros, cancelamento, timeouts e tracing.
- Definir matriz de suporte Windows/Linux/macOS e estratégia Web/mobile.
- Criar testes de contrato TypeScript ↔ Rust.
- Definir política de dependências, licenças, MSRV e builds por target.

**Aceitação:** contratos documentados, protótipo mínimo integrado e CI a compilar/testar o núcleo Rust.

## Fase 3 — Workspace e filesystem

- Auditar a facade de filesystem já referida no histórico e localizar a implementação real.
- Rever normalização de caminhos, traversal, symlinks, permissões, TOCTOU e limites.
- Rever operações concorrentes, watchers, rename, cópia, remoção e recuperação.
- Distinguir facade de filesystem de sandbox: a facade não constitui isolamento de segurança por si só.
- Executar e ampliar testes unitários, integração e testes específicos por SO.

**Aceitação:** operações de workspace com contratos, erros e limites testados; nenhuma alegação de sandbox sem isolamento efectivo.

## Fase 4 — Processos, tarefas e terminal

Contrato de arquitectura: [`docs/architecture/process-supervision.md`](docs/architecture/process-supervision.md). O crate já contém um registo de ciclo de vida multiplataforma (`ProcessSupervisor`), mas ainda não cria processos nem aplica isolamento no SO.

- Integrar o gestor no ciclo existente: `NodePtyHostStarter` inicia o processo separado `ptyHostMain`; `PtyHostService` gere IPC, heartbeat e reinício; `TerminalProcess` cria o PTY através de `node-pty`.
- Definir gestor de processos e tarefas com cancelamento e timeouts sem quebrar a persistência/reconexão do terminal upstream.
- Implementar leitura cancelável de PTY sem bloquear o runtime; o upstream actual expõe eventos `onData` e subscrições descartáveis, não um contrato de leitura Rust cancelável.
- Tratar backpressure, buffers limitados, encoding, resize, EOF, sinais e encerramento.
- No Windows, associar processos a Job Objects antes de permitir execução efectiva, evitando a janela de corrida pré-spawn.
- Aplicar limites de CPU/memória/tempo quando suportados e documentar diferenças entre SO.
- Cobrir cancelamento, processos filhos órfãos, falhas de spawn e encerramento.

**Aceitação:** testes reproduzíveis de cancelamento e limpeza de processos em cada plataforma suportada.

## Fase 5 — Broker universal e política de capacidades

- Implementar broker único para encaminhar operações entre UI, serviços nativos e extensões.
- Definir identidade do chamador, capacidades, autorização, quotas, auditoria e revogação.
- Negar por defeito; evitar autorizações booleanas genéricas sem contexto.
- Validar argumentos e resultados em fronteiras de confiança.
- Implementar timeout, cancelamento, isolamento de falhas e versionamento de mensagens.

**Aceitação:** testes de autorização positiva/negativa, revogação, abuso de quotas e mensagens inválidas.

## Fase 6 — Extensões, instalação e isolamento

- Inventariar mecanismo de extensões upstream e pontos de integração.
- Implementar instalação transaccional com staging, validação, commit atómico e journal.
- Implementar rollback após falha/crash e recuperação no arranque.
- Verificar hashes, assinaturas, origem, metadados e compatibilidade.
- Avaliar WASM/WASI como uma opção de runtime, sem o tratar como sandbox completo.
- Isolar extensões por capacidades e processo/runtime quando necessário.
- Definir política de confiança, permissões, revogação e actualizações.
- Avaliar Open VSX e/ou registry próprio; validar licenças e termos antes de integração.

**Aceitação:** testes de instalação interrompida, pacote adulterado, assinatura inválida, rollback e extensão sem permissões.

## Fase 7 — Linguagens, LSP, diagnósticos e DAP

- Integrar gestão de language servers e ciclo de vida.
- Suportar LSP: initialize, capabilities, documentos, diagnósticos, cancelamento e shutdown.
- Gerir versões, ambientes e descoberta de servidores.
- Integrar DAP e depuradores sem executar binários não confiáveis fora de política.
- Testar concorrência, desconexão, mensagens inválidas e recuperação.

**Aceitação:** pelo menos um fluxo LSP e um fluxo DAP end-to-end documentados e testados.

## Fase 8 — Git, builds e dependências

- Auditar integração Git existente antes de substituir componentes.
- Validar status, diff, staging, commit, branches, merge, rebase e conflitos.
- Criar adaptadores para toolchains e gestores de dependências por linguagem.
- Executar builds e tarefas em ambientes controlados com logs e cancelamento.
- Implementar cache com chaves determinísticas e invalidação segura.
- Não executar hooks/scripts de dependências sem consentimento e política apropriada.

**Aceitação:** fluxos Git e build de amostra testados em CI, com logs e erros reproduzíveis.

## Fase 9 — Configuração, internacionalização e IA

- Criar sistema de configuração com defaults, escopos, validação e migração.
- Implementar os idiomas: PT, EN, FR, ES, JA e ZH.
- Rever acessibilidade, navegação por teclado, leitores de ecrã e contraste.
- Arquitectar provedores de IA substituíveis, com opt-in, limites, privacidade e gestão de chaves.
- Implementar contexto de projecto com exclusões, permissões e transparência sobre conteúdo enviado.
- Adicionar ferramentas de IA de forma auditável e com confirmação para acções destrutivas.

**Aceitação:** strings externas ao código, testes de locale, controlos de privacidade e testes de acessibilidade.

## Fase 10 — Cloud e colaboração

- Definir arquitectura opcional para workspace remoto, sincronização e colaboração.
- Autenticação segura, autorização por recurso e gestão de sessões.
- Encriptação em trânsito e repouso; política de retenção e eliminação.
- Resolver conflitos de sincronização e desconexões.
- Não tornar cloud requisito para edição local.

**Aceitação:** protótipo remoto isolado, testes de autorização, reconexão e conflitos.

## Fase 11 — Web e clientes móveis

- Auditar e aproveitar o target mobile já existente no upstream: `build/next/mobile.ts`, `mobilePolicy.json`, `MOBILE.md`, `mobileSmoke.ts` e os scripts `bundle-mobile`, `test-mobile`, `smoketest-mobile` e `check-mobile-boundary`.
- Distinguir o target actual (web mobile dedicado à experiência Agents/Sessions) de uma aplicação móvel completa com editor, workspace, terminal e depuração; não declarar que o segundo já existe.
- Preservar os limites de dependências, a lista de contribuições revistas, os orçamentos experimentais e a segurança do output mobile.
- Definir UX mobile AuzaCode progressivamente: navegação, árvore de ficheiros, teclado, comandos, terminal, edição e adaptação a toque/ecrãs pequenos.
- Identificar serviços nativos indisponíveis em browser/mobile e definir capacidades alternativas ou execução remota opcional.
- Não introduzir Flutter/Dart; seleccionar tecnologia de cliente apenas após protótipo e análise de compatibilidade.
- Validar em browsers e dispositivos/emuladores reais; smoke test headless não substitui validação em dispositivo.

**Aceitação:** matriz de funcionalidades por plataforma; target upstream mobile preservado; fluxos mobile adicionais implementados e validados separadamente.

## Fase 12 — Distribuição, actualização e maturidade

- Builds reproduzíveis por plataforma e arquitectura.
- Assinatura de binários, verificação de artefactos e SBOM.
- Instaladores, canais stable/preview e actualização com rollback.
- CI com testes, análise estática, auditoria de dependências e licenças.
- Documentação de instalação, contribuição, arquitectura, segurança e troubleshooting.
- Plano de suporte, releases e sincronização upstream.

**Aceitação:** release candidata com artefactos verificáveis, matriz de testes e documentação completa.

## Backlog técnico herdado a verificar

Os itens abaixo vêm de registos anteriores e não devem ser considerados implementados sem localizar código e executar testes:

| Item | Estado de referência | Próxima acção |
|---|---|---|
| Filesystem facade | Implementada inicialmente; `fmt`, `clippy` e testes unitários passaram em CI Linux (execução 19) | Ampliar testes Windows/macOS; substituir resolução por caminhos por APIs de handles/atómicas para mitigar TOCTOU |
| Testes da facade | Testes unitários executados e aprovados em CI Linux (execução 19) | Adicionar matriz multiplataforma e casos concorrentes/TOCTOU |
| Broker universal | Pendente | Implementar na Fase 5 |
| Instalador transaccional | Pendente | Implementar na Fase 6 |
| Rollback de extensões | Pendente | Implementar na Fase 6 |
| WASM/WASI | Parcial/por auditar | Avaliar e integrar com threat model |
| Assinaturas criptográficas | Parcial/por auditar | Definir cadeia de confiança e testes |
| Isolamento de extensões | Pendente | Implementar na Fase 6 |
| Supervisor nativo — ciclo de vida | Implementado em `native/auzacode-core/src/process.rs`: handles estáveis, estados, saída, falha de spawn e escalonamento graceful/force; Rust checks passaram na CI | Ligar o registo de estado aos backends e validar transições com processos reais |\n| Backend POSIX | Implementação inicial em `native/auzacode-core/src/process/unix.rs`: grupo próprio antes da execução, SIGTERM/SIGKILL ao grupo e wait/reap do filho directo; testes adicionados; validação Linux inicial passou | Testar limpeza de descendentes, corridas de saída e limites da API em Linux/macOS |
| Windows Job Objects pré-spawn | Implementação inicial em `native/auzacode-core/src/process/windows.rs`: `CREATE_SUSPENDED`, configuração `KILL_ON_JOB_CLOSE`, `AssignProcessToJobObject`, `ResumeThread`, cleanup em falhas e testes Windows adicionados; CI multiplataforma ainda em execução | Validar em runner Windows, testar nested-job/host policies e acrescentar limites de recursos/integração com terminal |
| Leitura cancelável do PTY | API TypeScript e teste de integração escritos; `typecheck-client` e `typecheck-test-unit` passaram na execução `52095839046`; o teste de integração específico ainda não foi executado | Executar o teste específico em runner, rever limites de buffer/ack e integrar com IPC/broker sem quebrar consumidores |
| LSP e diagnósticos | Pendente | Implementar na Fase 7 |

## Ordem operacional imediata

1. Confirmar acesso de escrita à branch e publicar os documentos de governação.
2. Inspeccionar árvore, workflows, scripts, toolchains e estado actual do fork.
3. Executar baseline possível e registar falhas reais.
4. Auditar o backlog Rust herdado e actualizar os estados com evidência.
5. Implementar pendências em ciclos completos, começando por processos/PTY e Job Objects, broker, instalador/rollback e isolamento.
6. Avançar para LSP, Git/builds, configuração/IA, Cloud, web/mobile e distribuição.
7. No fim de cada fase, actualizar `registros.md` e critérios de aceitação.

A prioridade é concluir trabalho verificável, não apenas produzir commits ou marcar tarefas como concluídas.

### Baseline detectada no fork (2026-12-13)

- Código-base observado: Code - OSS `1.152.0`; Node indicado por `.nvmrc`: `24.22.3`; package manager declarado: `pnpm@12.26.0`.
- O repositório contém `build/next/mobile.ts`, `mobilePolicy.json`, `MOBILE.md`, `mobileSmoke.ts` e testes/scripts de mobile upstream. O target é um pacote web mobile dedicado à experiência Agents/Sessions, não prova de uma IDE móvel completa.
- No momento da auditoria inicial, `package.json` não declarava scripts Rust e não existia `Cargo.toml` na raiz; a pesquisa por `JobObject` não encontrou resultados. Posteriormente foi criado um workspace Cargo mínimo em `Cargo.toml`. A existência de `extensions/rust` refere-se à extensão de linguagem Rust, não a um runtime nativo AuzaCode.
- `.github/workflows/pr.yml` é activado para pull requests dirigidos a `main` e `release/*`, e merge queue de `main`; não existe trigger `push` para `auzacode-dev`. A consulta de Actions para a branch devolveu zero execuções.
- `product.json` ainda contém identidade Code - OSS/Microsoft, `defaultChatAgent` definido como `GitHub.copilot`, `voiceWsUrl` apontado para um endpoint Microsoft e URLs de licença/issues da Microsoft. Não declara `extensionsGallery` nem `mcpGallery`, pelo que o serviço de galeria de extensões não fica configurado por este ficheiro. Não alterar estes valores isoladamente antes de mapear consumidores, licenças, serviços, autenticação, telemetria e requisitos de distribuição.
- Ambiente de execução desta sessão: Node `22.16.0`; `pnpm`, `rustc` e `cargo` não instalados. A ligação directa a `github.com` por Git falhou por resolução DNS. Portanto, não foi possível clonar o monorepo nem executar builds/testes localmente.

**Conclusão da baseline:** a branch contém essencialmente o upstream Code - OSS acrescido dos documentos de governação. Não foi encontrada implementação nativa Rust AuzaCode no código inspeccionado. O próximo trabalho técnico deve começar pela auditoria de identidade/serviços e desenho dos contratos Rust, sem marcar os itens herdados como implementados.