# AuzaCode — Plano do Produto

> Documento de visão e arquitectura. O plano técnico executável está em [plano-dev.md](plano-dev.md).

## 1. Visão

AuzaCode é um ambiente de desenvolvimento multiplataforma, configurável e extensível, baseado no Code - OSS. Pretende oferecer uma experiência de editor/IDE moderna, simples e produtiva, com ferramentas integradas para editar, compreender, executar, depurar, testar e distribuir software.

O projecto parte do fork existente de `auzanojoaquim/auzacode`. Não é uma reimplementação integral do VS Code nem uma migração total do Workbench para Rust.

## 2. Decisões fixas

- Repositório público: `auzanojoaquim/auzacode`.
- Branch de trabalho: `auzacode-dev`; nunca desenvolver directamente em `main`.
- Base: Microsoft VS Code — Code - OSS, preservando histórico, avisos, licenças e atribuições.
- Migração gradual para Rust, sem reescrever componentes TypeScript/JavaScript estáveis sem justificação técnica.
- Plataformas-alvo: Windows, Linux, macOS, Web, Android e iOS. A experiência mobile requer desenho adaptado, não apenas redução da interface desktop.
- Não usar Dart/Flutter no plano actual.
- Idiomas da interface e documentação: português, inglês, francês, espanhol, japonês e chinês.
- Extensões: avaliar Open VSX e/ou registry próprio; não pressupor acesso ao Marketplace ou serviços exclusivos da distribuição Microsoft.

## 3. Princípios de engenharia

1. Preservar a compatibilidade com a arquitectura upstream sempre que possível.
2. Isolar funcionalidades AuzaCode em módulos, serviços e extensões próprias.
3. Definir contratos estáveis entre TypeScript e Rust antes de expandir a implementação nativa.
4. Priorizar segurança por desenho: menor privilégio, validação de entradas, isolamento, auditoria e recuperação.
5. Evitar duplicação de funcionalidades já fornecidas pelo Code - OSS.
6. Medir desempenho e fiabilidade com benchmarks e testes reproduzíveis.
7. Cada alteração deve ter testes adequados, documentação e evidência verificável.
8. Não declarar uma funcionalidade concluída com base apenas em código escrito.

## 4. Arquitectura-alvo

### 4.1 Camada de experiência
- Workbench baseado no upstream Code - OSS.
- Editor, explorador de ficheiros, pesquisa, terminal, tarefas, depuração e controlo de versões.
- Interface AuzaCode consistente, acessível, personalizável e internacionalizada.
- Layout adaptável para desktop, tablet e telemóvel.

### 4.2 Camada de serviços
- Serviços TypeScript existentes enquanto forem adequados.
- Serviços nativos em Rust para filesystem, processos, PTY, tarefas, broker, segurança e operações de alto desempenho.
- API/IPC versionada, tipada, validada e com cancelamento.
- Adaptadores específicos por sistema operativo.

### 4.3 Extensibilidade
- API de extensões compatível sempre que legal e tecnicamente viável.
- Instalação transaccional, verificação de integridade, assinatura, rollback e gestão de permissões.
- Suporte a WASM/WASI quando adequado, sem tratar WASM isoladamente como garantia suficiente de segurança.
- Catálogo Open VSX ou registry próprio, sujeito a validação de licenças e proveniência.

### 4.4 Inteligência e colaboração
- Assistência de código configurável, com provedores substituíveis e consentimento explícito.
- Contexto de projecto, pesquisa semântica, explicação, geração e refactor assistidos.
- Integração Cloud e colaboração como serviços opcionais, sem dependência obrigatória de um fornecedor.
- Privacidade, gestão de chaves e transparência sobre dados enviados.

## 5. Domínios funcionais

1. Editor e Workbench: edição, navegação, pesquisa, multi-root, perfis, temas e acessibilidade.
2. Projectos e filesystem: workspace, operações seguras, watchers, pesquisa e recuperação.
3. Terminal e processos: PTY, tarefas, cancelamento, sinais, limites e isolamento.
4. Broker universal: despacho de operações e políticas comuns entre extensões e serviços.
5. Extensões: catálogo, instalação transaccional, actualização, assinatura, sandbox e rollback.
6. Linguagens: LSP, diagnósticos, formatação, análise estática e depuração DAP.
7. Git: histórico, diff, branches, conflitos, staging e integração com provedores.
8. Builds e dependências: tarefas, toolchains, gestores de pacotes, ambientes e cache.
9. Configuração: settings, perfis, sincronização opcional e políticas.
10. IA: provedores, contexto, ferramentas, limites, auditoria e controlo do utilizador.
11. Cloud e colaboração: workspaces remotos, partilha e sincronização.
12. Clientes multiplataforma: desktop, web e experiência mobile.
13. Distribuição: instaladores, actualizações, assinatura de binários e canais de release.

## 6. Estratégia Rust

Rust será aplicado progressivamente em componentes com fronteiras claras:
- filesystem facade e operações de workspace;
- gestão de processos, PTY e tarefas;
- broker e política de capacidades;
- instalador transaccional e rollback de extensões;
- verificação criptográfica e validação de artefactos;
- runtimes e isolamento quando tecnicamente justificados;
- serviços auxiliares multiplataforma.

Não migrar automaticamente UI, extensões upstream ou código TypeScript estável. Para cada migração, comparar manutenção, interoperabilidade, latência, consumo, segurança e custo de integração.

## 7. Segurança e confiança

- Modelo de capacidades explícitas e negação por defeito.
- Separação entre código confiável, extensões e projectos abertos.
- Caminhos normalizados e protecção contra traversal, symlinks e TOCTOU.
- Processos confinados com limites e encerramento fiável.
- Verificação de assinaturas e cadeia de proveniência.
- Operações de instalação e actualização atómicas, com journal e recuperação.
- Segredos fora do repositório e dos logs.
- Threat model e revisão de segurança por fase.

## 8. Licenciamento e identidade

Manter a licença MIT do Code - OSS e todos os avisos de copyright, THIRD-PARTY NOTICES e licenças de dependências. Auditar cada dependência e recurso importado. Não reutilizar branding, ícones, nomes, endpoints ou serviços proprietários de forma que sugira ser a distribuição oficial Microsoft. A identidade AuzaCode deve ser própria.

## 9. Critérios de sucesso

- Builds reproduzíveis nas plataformas suportadas.
- Testes unitários, integração, segurança e regressão executados em CI.
- Compatibilidade upstream documentada.
- Interfaces TypeScript/Rust versionadas e testadas.
- Instalação/actualização/rollback de extensões demonstravelmente seguros.
- Experiência mobile utilizável com fluxos e controlos próprios.
- Documentação de instalação, desenvolvimento, segurança, contribuição e releases.
- Relatórios baseados em evidência, com pendências e limitações explícitas.

## 10. Fora do escopo actual

- Migração integral do VS Code para Rust.
- Flutter/Dart.
- Dependência obrigatória de serviços Microsoft proprietários.
- Promessas de compatibilidade total com todas as extensões sem testes.
- Distribuição pública de binários antes de existir pipeline de build, assinatura e validação.

## 11. Documentos de governação

- [plano-dev.md](plano-dev.md): fases, tarefas, critérios e validação.
- [instrucoes.md](instrucoes.md): ciclo obrigatório de execução.
- [registros.md](registros.md): histórico factual de decisões, alterações, testes e bloqueios.
