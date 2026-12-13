# AuzaCode — Instruções de Desenvolvimento

Estas instruções são obrigatórias para qualquer agente ou colaborador que trabalhe no repositório.

## 1. Antes de agir

1. Confirmar repositório `auzanojoaquim/auzacode`.
2. Confirmar branch `auzacode-dev`; se estiver noutra branch, não editar.
3. Ler `plano.md`, `plano-dev.md`, este ficheiro e `registros.md`.
4. Inspeccionar o estado real do código e alterações não commitadas.
5. Identificar dependências, ferramentas e testes disponíveis antes de escolher uma implementação.

## 2. Ciclo obrigatório

Repetir continuamente:

1. Inspeccionar código, arquitectura e histórico relevante.
2. Identificar o conjunto de pendências e dependências entre elas.
3. Definir uma sequência de implementação segura.
4. Implementar o maior conjunto coerente de tarefas que possa ser validado.
5. Executar testes unitários, integração, lint, typecheck, build e verificações de segurança aplicáveis.
6. Corrigir falhas e repetir os testes afectados.
7. Rever regressões e compatibilidade multiplataforma.
8. Actualizar documentação e `registros.md` com evidência.
9. Passar para o próximo item executável sem solicitar autorização a cada tarefa.

Não parar depois de uma única implementação para apresentar um relatório intermédio quando existem tarefas relacionadas que podem ser concluídas no mesmo ciclo. Relatar no final ou quando existir um bloqueio real que exija intervenção do utilizador.

## 3. Regras de implementação

- Manter TypeScript/JavaScript no Workbench e nos módulos onde seja a opção mais adequada.
- Usar Rust progressivamente em serviços nativos com fronteiras e benefícios demonstráveis.
- Não introduzir Dart/Flutter no projecto actual.
- Não substituir componentes upstream sem auditoria de equivalência e regressão.
- Definir contratos explícitos para IPC, erros, cancelamento e permissões.
- Preferir operações atómicas, idempotentes e recuperáveis.
- Aplicar menor privilégio e negação por defeito.
- Tratar entradas, caminhos, pacotes e mensagens como não confiáveis.
- Preservar compatibilidade e licenças upstream.

## 4. Testes e evidência

- Nunca afirmar que um teste passou sem executar o comando e observar o resultado.
- Registar comando, ambiente, resultado e limitações.
- Distinguir: implementado, compilado, testado, integrado e validado em plataforma.
- Se o runner ou toolchain não estiver disponível, fazer revisão estática e marcar a execução como bloqueada/não verificada.
- Não inventar métricas, logs, commits, deploys, versões ou resultados.
- Não actualizar dependências em massa sem baseline e lockfiles consistentes.

## 5. Git e integridade do repositório

- Branch de trabalho: `auzacode-dev`.
- Nunca fazer commits directamente em `main`.
- Não fazer force-push nem reescrever histórico sem pedido explícito.
- Manter `origin` como repositório AuzaCode e `upstream` como Microsoft VS Code.
- Sincronizar upstream de forma controlada, com revisão de conflitos e regressões.
- Commits pequenos/coerentes, com mensagens descritivas.
- Verificar diff e branch antes de cada operação de escrita.

## 6. Segurança, licenças e distribuição

- Preservar MIT, copyrights, THIRD-PARTY NOTICES e licenças das dependências.
- Não presumir que serviços ou Marketplace Microsoft estão disponíveis para AuzaCode.
- Avaliar Open VSX/registry próprio e respectivas condições.
- Nunca guardar tokens, passwords, chaves privadas ou credenciais nos ficheiros do repositório.
- Registar ameaças, mitigação e limitações.

## 7. Critério de conclusão

Uma tarefa só pode ser marcada como concluída quando:
- o código está presente na branch correcta;
- os testes aplicáveis foram executados e passaram, ou a limitação foi explicitamente aceite;
- não existem regressões conhecidas por resolver;
- a documentação foi actualizada;
- o registo contém evidência verificável.

## 8. Relatório final

O relatório deve conter:
- alterações concretas e paths;
- decisões técnicas;
- comandos de teste e resultados reais;
- commits e links, quando existirem;
- pendências e riscos;
- bloqueios externos;
- próximo passo técnico.

Não apresentar como concluído aquilo que está apenas planeado ou parcialmente implementado.
