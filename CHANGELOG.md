# Changelog

Todas as mudanças relevantes do agsync ficam neste arquivo.

O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e as versões seguem o [Versionamento Semântico](https://semver.org/lang/pt-BR/). As seções novas são geradas na release pelo [git-cliff](https://git-cliff.org/) a partir dos Conventional Commits: veja [Releases](https://chamoouske.github.io/agsync/contribuicao/releases.html#changelog).

## [0.26.8] - 2027-01-02

### Corrigido

- FIFO em secrets.key, lock, imported-mcps.json, .shim e script do cron falha citando o arquivo (#357)
- Secrets.env que não é UTF-8 não desliga a máscara (#358)
- Ler secrets.env com BOM como sem BOM (#359)
- Erro de TOML mostra a linha do arquivo lido com sudo (#360)
- Erro de YAML do Hermes cita a posição sem mostrar a linha (#361)
- Settings.json vazio não é inválido e FIFO em config de agente não trava (#362)
- Secret set troca o link de secrets.env por arquivo comum (#363)
- Recusa link nos arquivos de trava para o sudo não criar o destino (PER-241) (#364)
- Logs e aviso não seguem link para o sudo não criar o destino (PER-243) (#365)
- Como root, não segue pasta que é link para a de outro dono (PER-245) (#366)

[0.26.8]: https://github.com/Chamoouske/agsync/compare/v0.26.7...v0.26.8

## [0.26.7] - 2027-01-01

### Corrigido

- Apply não segue link em sources/ nem apaga o conteúdo da pasta ligada (#341)
- Vfat montado para outro usuário não trava o secret set e o apply diz o que fazer (#346)
- Agsync.yaml que não é arquivo comum falha citando o arquivo, sem travar (#347)
- Sudo não entrega ao usuário o conteúdo de arquivo de um terceiro (#349)
- .agsync-built como link no repo do MCP é trocado, sem escrever no destino (#350)
- Sudo não leva para a config o ${VAR} de um secrets.env de terceiro (#351)
- Atualizar zbus para 5.19.3 (RUSTSEC-2026-0752) (#353)

[0.26.7]: https://github.com/Chamoouske/agsync/compare/v0.26.6...v0.26.7

## [0.26.6] - 2026-12-31

### Corrigido

- Doctor avisa checagem parcial, ignora caminho como segredo e não trava em FIFO (#335)
- Com sudo -E, o que o agsync cria fica com o usuário (#336)
- Em disco que recusa chmod, o backup sai completo e o doctor não sugere chmod (#337)
- FIFO em secrets.env ou machine.toml não trava o agsync (#338)
- Doctor avisa config especial ou malformada sem rebaixar problema (#339)
- Casos de borda do dono dos arquivos com sudo -E (#340)

[0.26.6]: https://github.com/Chamoouske/agsync/compare/v0.26.5...v0.26.6

## [0.26.5] - 2026-12-30

### Corrigido

- Atualizar o app com MCP rodando no Windows (#317)
- Gravação mantém o symlink e a permissão do arquivo do usuário (#322)
- Secrets.env com sync, temporário único e lock na gravação (#323)
- Agsync update desiste de servidor que não responde (#324)
- Config nova nasce 0600 e a gravação mantém dono e grupo (#326)
- Doctor avisa config com segredo legível por outros usuários (#327)
- Arquivo novo criado pelo root fica com o dono da pasta (#328)
- Atualiza zbus e zvariant por alertas de segurança (#330)
- Disco que recusa chmod não aborta a gravação (#329)

### CI

- Fixar actions de terceiros por SHA e recusar tag no check-standards (#325)

[0.26.5]: https://github.com/Chamoouske/agsync/compare/v0.26.4...v0.26.5

## [0.26.4] - 2026-12-29

### Corrigido

- Bump zbus to 5.19.1 in the desktop app (#312)
- Mcp-run lê o commit de onde cada MCP foi gravado após apply parcial (#311)
- Check não apaga o cache dos commits e imports em uso (#314)
- Ref main não resolve mais para feature/main (#315)
- Atualizar o app não interrompe um apply ou rollback (#316)

### CI

- Bump the actions-minor-patch group across 1 directory with 2 updates (#309)

### Manutenção

- Remover o graphify do repositório (#313)
- Bump vite (#310)
- Bump rpassword from 7.5.5 to 8.0.0 (#308)

[0.26.4]: https://github.com/Chamoouske/agsync/compare/v0.26.3...v0.26.4

## [0.26.3] - 2026-12-24

### CI

- Bump the actions-minor-patch group with 2 updates (#286)

### Manutenção

- Bump the cargo-minor-patch group with 2 updates (#285)
- Bump vite (#287)
- Sync desktop Cargo.lock with workspace and watch it in dependabot (#301)
- Bump the desktop-cargo-minor-patch group (#302)
- Versionar hooks git em .githooks para atualizar o índice do spannercg (#303)

[0.26.3]: https://github.com/Chamoouske/agsync/compare/v0.26.2...v0.26.3

## [0.26.2] - 2026-12-22

### Documentação

- SAFETY nos blocos unsafe do Windows (#293)

### CI

- Job quality com clippy estendido e contagem-base de warnings (#288)
- Cargo-deny com deny.toml e baseline do clippy mais estrita (#289)
- Check-standards.sh com as regras mecanicas do TECHNICAL_STANDARDS (#290)
- Cargo-machete e gitleaks no job quality (#291)
- Resumo automatico do PR e allowlist do gitleaks so com o token inteiro (#292)
- Lints de qualidade em deny e fim da contagem-base do clippy (#294)
- Resumo do PR marca mcp, background, wsl, which, compose, validate e build do desktop (#295)
- Cargo-deny no app desktop e legacy no resumo do PR (#296)

[0.26.2]: https://github.com/Chamoouske/agsync/compare/v0.26.1...v0.26.2

## [0.26.1] - 2026-12-21

### Alterado

- Não regrava state.json por item sem mudança no apply (#262)
- Which::find preguiçoso e git resolvido uma vez por processo (#263)
- Lê o git config de ssh uma vez por processo antes das chamadas de rede (#264)
- Cache da config parseada do agente até a próxima escrita (#265)
- Hash de skill uma vez por pasta e só das skills planejadas (#266)
- Git::Resolver, cada url e ref resolvidos uma vez por execução (fase 1) (#267)
- Resolve as fontes git em paralelo, até 8 por vez (fase 2) (#268)
- Log de build com redator único, buffer e dedup correto (#271)
- Helper único para os comandos que bloqueiam (#273)
- Check lê a Key uma vez (#274)
- Plugin update só quando o install não acabou de instalar (#275)
- Um checkout por repo de skill em sources/_skills (PER-144) (#276)

### Corrigido

- Prazo nos CLIs dos agentes e nos builds (#269)
- Fsync do arquivo temporário antes do rename (#270)
- Bandeja reconhece a CLI atualizada sem reiniciar (PER-147) (#272)
- Config ssh do git lida do sistema e do usuário, sem guardar falha (PER-151) (#277)
- Encerrar o grupo de processos do build no prazo, no Unix (PER-152) (#278)
- Git de rede roda numa pasta neutra, sem ler a config do repo do cwd (#279)

[0.26.1]: https://github.com/Chamoouske/agsync/compare/v0.26.0...v0.26.1

## [0.26.0] - 2026-12-19

### Adicionado

- MCP importado com segredo também usa o mcp-run (#250)
- Troca de secret não gera pendência para MCP via wrapper (#252)
- Doctor confere o caminho do agsync gravado no wrapper dos MCP (#253)

### Corrigido

- Wrapper com TMPDIR fora de /tmp no AppImage e MCP com nome iniciado em - (#251)
- MCP importado não sai cedo por MCP de mesmo nome fora dos perfis (#254)
- Mcp-run só adiciona o importado se a entrada do import vale para a máquina (#255)
- Descarte por drop_checkout_clashes remove o registro em imported_mcps (#257)

[0.26.0]: https://github.com/Chamoouske/agsync/compare/v0.25.0...v0.26.0

## [0.25.0] - 2026-12-18

### Adicionado

- Agsync mcp-run injeta secrets do secrets.env no MCP stdio (PER-123) (#243)
- MCP stdio com segredo do secrets.env vai aos agentes via mcp-run (PER-124)

### Corrigido

- Duas instalações do agsync não alternam o caminho gravado no wrapper (PER-132)
- O plano lê o agsync gravado no wrapper em vez de executá-lo (PER-132)

### Documentação

- Atualiza a ajuda gerada do mcp-run (PER-132)

[0.25.0]: https://github.com/Chamoouske/agsync/compare/v0.24.1...v0.25.0

## [0.24.1] - 2026-12-14

### Corrigido

- Atualizar o Cargo.lock do app desktop para serde-saphyr 3.0.0 (#237)

[0.24.1]: https://github.com/Chamoouske/agsync/compare/v0.24.0...v0.24.1

## [0.24.0] - 2026-12-14

### Adicionado

- Canal só CLI mantido; agsync update aponta WinGet e app (PER-121) (#226)
- Agsync validate confere um agsync.yaml sem aplicar (PER-126) (#228)

### Alterado

- Bandeja só atualiza pelo updater do app e pelo Scoop (PER-120) (#227)

### Corrigido

- Sair durante um apply pergunta e espera a escrita terminar (PER-82) (#223)
- Mensagens do core e da CLI com acento (PER-83) (#230)

### Documentação

- Instalar e atualizar pelo Scoop, instaladores do app, deb e só a CLI (PER-119) (#229)

### CI

- WinGet instala o app desktop com a CLI (PER-117) (#224)
- Scoop instala o app desktop com a CLI (PER-118) (#225)

### Manutenção

- Bump the cargo-minor-patch group with 4 updates (#231)
- Bump serde-saphyr from 2.2.0 to 3.0.0 (#232)
- Bump the npm-minor-patch group (#233)

[0.24.0]: https://github.com/Chamoouske/agsync/compare/v0.23.0...v0.24.0

## [0.23.0] - 2026-12-13

### Adicionado

- Instalador do Windows testado com a CLI na versão do app e atualizada pelo updater (PER-78) (#215)
- Contrato do pending.json com versão de formato (PER-77) (#216)
- Versão nova pelo updater do app, sem update.json (PER-77) (#217)

### Documentação

- Checklist do smoke test de release em VM limpa (PER-79) (#218)

[0.23.0]: https://github.com/Chamoouske/agsync/compare/v0.22.0...v0.23.0

## [0.22.0] - 2026-12-12

### Adicionado

- Instância única e início com o login (PER-75) (#200)
- Retenção de backups/ e logs/build-*.log (PER-103) (#203)

### Alterado

- Zerar println/eprintln no core e travar no CI (PER-67) (#206)

### Corrigido

- Painel mostra a última tentativa de check mesmo quando falhou (PER-88) (#199)
- Write_atomic não deixa .tmp órfão quando falha (PER-104) (#201)
- Textos da recusa do apply e ajustes visuais da revisão (PER-85) (#202)
- Rótulo "aplicado em" na hora do último apply no Painel (PER-89) (#204)
- Textos do Painel sem repetição e nota do check até a próxima recarga (PER-90) (#205)
- Barra de título e repo do Painel com title mascarado e "dados ocultos" no leitor de tela (PER-91) (#207)
- Borda dos campos com contraste 3:1 no token --field-line (PER-116) (#208)
- Acessibilidade do Primeiro uso e da Saúde e um nome para seguir com erro (PER-92) (#209)
- Saúde traduz a falha do Reinstalar, lista agendamento não verificado e diz Rodado agora (PER-93) (#210)

[0.22.0]: https://github.com/Chamoouske/agsync/compare/v0.21.1...v0.22.0

## [0.21.1] - 2026-12-10

### Corrigido

- Timeout nas chamadas de rede do git (#189)
- Trava de revisão também fixa os comandos do build (#193)
- Revisão não esconde shell na máscara de credencial e escapa caracteres ocultos (#194)

### CI

- Sign job reads the updater key from the release environment (#188)
- Refuse workflow_dispatch from any branch but master (#190)
- Sign job downloads installers by name and runs the signer from an empty folder (#191)
- Read WINGET_TOKEN and RELEASE_PR_TOKEN only from branch-restricted environments (#192)

[0.21.1]: https://github.com/Chamoouske/agsync/compare/v0.21.0...v0.21.1

## [0.21.0] - 2026-12-08

### Adicionado

- Atualizar o app em um clique pela bandeja com tauri-plugin-updater (#182)

### CI

- Assina as atualizações do desktop e publica latest.json (#181)
- Only accept pull requests from stage and release/manifests (#183)

[0.21.0]: https://github.com/Chamoouske/agsync/compare/v0.20.3...v0.21.0

## [0.20.3] - 2026-12-07

[0.20.3]: https://github.com/Chamoouske/agsync/compare/v0.20.2...v0.20.3

## [0.20.2] - 2026-12-07

### Corrigido

- Hash_dir e copy_dir recusam symlinks dentro de skills (#171)
- AppImage leva a CLI publicada sem o rpath do linuxdeploy (#172)

[0.20.2]: https://github.com/Chamoouske/agsync/compare/v0.20.1...v0.20.2

## [0.20.1] - 2026-12-07

### Corrigido

- Desktop installers in the release (PER-105) (#166)

### CI

- Bump the actions-minor-patch group with 2 updates (#162)

### Manutenção

- Bump sha2 (#160)
- Bump windows-sys from 0.61.2 to 0.101.0 (#161)
- Bump getrandom from 0.3.4 to 0.4.3 (#163)
- Bump vite (#165)
- Bump windows from 0.62.2 to 0.101.0 (#164)

[0.20.1]: https://github.com/Chamoouske/agsync/compare/v0.20.0...v0.20.1

## [0.20.0] - 2026-12-07

### Adicionado

- Reapply only the MCPs whose secret value changed (PER-95)
- Secret set lists and reapplies the MCPs that use it (PER-95)
- Tell whether Scoop installed a given agsync binary (PER-51)
- Tray icon with four states and its menu, closing the window keeps the app (PER-51)
- Bandeja screen with the tray state and the agsync update question (PER-51)
- Judge a recorded release against a given version (PER-51)
- Ship the release CLI as the app's sidecar in every installer (PER-97)
- Script that adds or removes the install folder in the user Path (PER-98)
- Windows installers put agsync on the PATH outside the data folder (PER-98)
- Leave the CLI installed with the desktop app to the app's installer (PER-99)
- Warn when more than one agsync is in PATH, naming the active one and how to remove the other (PER-99)
- The tray points the CLI shipped with the app to the app's new installer instead of running agsync update (PER-99)
- Browser mode scenarios for the app's installer update and two agsync in PATH (PER-99)
- Tell where machine.toml and the backups were kept (PER-76)
- NSIS uninstall runs agsync uninstall and goes on if it fails (PER-76)
- MSI entry tells to run agsync uninstall before removing (PER-76)
- Deb prerm warns that each user runs agsync uninstall first (PER-76)

### Corrigido

- Tray review findings: CLI version, one update at a time, single instance, no crash without appindicator (PER-51)
- Open one update question at a time (PER-51)
- Mask secrets.env values in what agsync update printed (PER-51)
- Spawn every child with CREATE_NO_WINDOW on Windows (PER-87)
- Hide child consoles only when agsync has no console window (PER-87)
- Ask for TARGET_TRIPLE when place-sidecar.sh finds no rustc (PER-97)
- Never register the CLI from inside an AppImage mount (PER-97)
- MSI installs under Program Files even when HKCU has the NSIS folder (PER-98)
- NSIS also moves folders inside the data folder out of it (PER-98)
- Uninstall restores a user Path that ended with a separator (PER-98)
- NSIS upgrade cleans the old folder from the Path and the data folder, and warns when the Path edit fails (PER-98)
- Count one agsync once however PATH reaches it, and ignore a wrapper next to it (PER-99)
- Name Scoop and WinGet only on Windows when two agsync are in PATH (PER-99)
- Judge the installer flag on the CLI next to the app, not on the app (PER-99)
- Point the installer update to the releases list, which also has releases without installers (PER-99)
- Installer test lets the scheduled check read a valid state before writing the data marker (PER-100)
- Installed CLI test removes env vars instead of emptying them, so pwsh 7 uses the real scheduler (PER-100)
- Two copies with the same label in the same millisecond keep both (PER-76)
- NSIS uninstall closes the app first and keeps a schedule another agsync owns (PER-76)

### Documentação

- Document the reapply after secret set (PER-95)
- Document the tray and its update item (PER-51)
- Tray without a tray host, single instance and the CLI version (PER-51)
- CLI sidecar, deb commands and the AppImage limitation (PER-97)
- Windows install folders, PATH and the installer tests (PER-98)
- The MSI agsync comes before user-level installs on the PATH (PER-98)
- Update and doctor with the CLI shipped by the desktop app (PER-99)
- Install, update and remove the app with its CLI (PER-100)
- What the window probe counts and how it fails on CI (PER-100)
- Clean uninstall per installer (PER-76)

### CI

- Install libayatana-appindicator for the tray on Linux (PER-51)
- Scripts to place the CLI sidecar and check its SHA256 (PER-97)
- Check the CLI inside the NSIS and MSI installers too (PER-97)
- Drop the checkout token before the desktop job runs third-party code (PER-97)
- Install and uninstall the Windows installers on the runner (PER-98)
- Installer test runs only on Actions and covers the HKCU leftover (PER-98)
- Installer test covers an upgrade over an old install (PER-98)
- Installer test installs the real CLI as the sidecar (PER-100)
- Pass -RunCli so the installer test runs the installed CLI checks (PER-100)

### Manutenção

- Configure graphify integrations and ignore graphify-out (#154)

[0.20.0]: https://github.com/Chamoouske/agsync/compare/v0.19.1...v0.20.0

## [0.19.1] - 2026-12-05

### Corrigido

- Detect secrets.env values changed since the last apply (PER-94)
- Name the private temp file after its target (PER-94)
- Keep secret news accurate and apply going without the key (PER-94)
- Show a changed secret apart from manual drift and reapply it (PER-94)
- Label the secret_changed action in the plan (PER-94)
- Call it secret_changed only when a secrets.env print moved (PER-94)
- Map secret_changed in the mock panel (PER-94)

### Documentação

- Document secret prints and changed-secret news (PER-94)
- Fix list formatting and mention the key check in doctor (PER-94)
- Document the secret alterado action (PER-94)

[0.19.1]: https://github.com/Chamoouske/agsync/compare/v0.19.0...v0.19.1

## [0.19.0] - 2026-12-02

### Adicionado

- Tela Histórico mostra commits, backups e check.log (PER-49 A)
- Revisão em modo rollback e botão Voltar para o anterior (PER-49 B)

### Corrigido

- Apply parcial nao avanca o commit aplicado (PER-81)
- Rollback apos apply parcial volta ao ultimo commit sem falhas
- Apply ou rollback com falhas no mesmo commit preserva o alvo do rollback
- Datas depois do ano 9999 ficam sem texto (PER-49 A)

### Manutenção

- Bump sha2

[0.19.0]: https://github.com/Chamoouske/agsync/compare/v0.18.0...v0.19.0

## [0.18.0] - 2026-12-01

### Adicionado

- Painel de estado lido de arquivos locais e check com resultado
- Tela Painel
- Redacao central de segredos (check.log, logs de build, CLI e app)
- Probe e save_new do init e comandos init_test/init_save (PER-46)
- Tela Primeiro uso, passos 1 e 2 do assistente (PER-46)
- Textos e passos da tela Primeiro uso conforme o UX (PER-46)
- Agendamento e hook do init para a CLI ao lado do app (PER-46)
- Passos 3 a 5 da tela Primeiro uso: agendamento, hook de shell e primeiro apply (PER-46)
- Tela Saúde mostra o doctor e reinstala o agendamento
- Tela Saúde lista e define segredos (PER-50 B)

### Corrigido

- Textos do painel confirmados pelo UX e recarga silenciosa
- Mascara o userinfo da URL do repo no painel e no status
- Erro de campo com cor e motivo visivel do botao desabilitado no Primeiro uso (PER-46)
- Passo 5 do Primeiro uso diz o motivo certo quando o agsync.yaml e invalido (PER-46)
- Textos da tela Saúde conforme o UX e foco na linha corrigida
- Sem a CLI ao lado do app o doctor não julga o agendamento
- Campo Valor de segredo limpo ao trocar de segredo e ao sair da tela

[0.18.0]: https://github.com/Chamoouske/agsync/compare/v0.17.0...v0.18.0

## [0.17.0] - 2026-11-30

### Adicionado

- App shell with window, grouped navigation and visual standard (PER-61)
- Plano com --adopt e trava de revisão para front ends
- Tela Revisão e aplicação
- Log do app com rotação e sem segredos
- Tratamento global de falhas da tela

### Alterado

- Move report and apply terminal output into the CLI crate (PER-65)

### Corrigido

- Ajustes de UX da casca (review do #103)
- Aplica o devCsp no modo dev e ajusta o banner de erro
- DevCsp libera o worker blob: do cliente do Vite
- A trava de revisão confere também os builds
- Builds revisados no apply e ajustes de UX da revisão
- O log mascara todo segredo que o core usou e o userinfo de URL
- Ajustes de UX e robustez do tratamento global de falhas

### CI

- Publish the desktop installers with each release (PER-59)
- Keep the CLI release going when the desktop build fails (PER-59)
- Temporary job that runs tests/snapshots 50 times on Windows and Linux (PER-69)
- Drop the temporary tests/snapshots repeat job (PER-69)
- Temporary job that runs tests/snapshots 200 times on Windows and Linux (PER-69)
- Drop the temporary tests/snapshots 200x job (PER-69)
- One desktop platform failing no longer cancels the other (PER-72)
- Corrige a condição do passo de testes do frontend

### Manutenção

- Bump the cargo-minor-patch group across 1 directory with 4 updates

[0.17.0]: https://github.com/Chamoouske/agsync/compare/v0.16.1...v0.17.0

## [0.16.1] - 2026-11-29

[0.16.1]: https://github.com/Chamoouske/agsync/compare/v0.16.0...v0.16.1

## [0.16.0] - 2026-11-29

### Adicionado

- Tauri v2 window that shows agsync status over IPC (PER-44)
- The frontend runs in a plain browser with a mock IPC (PER-58)

### Alterado

- Move the terminal prompt from agsync-core to the CLI (PER-64)

### CI

- Open npm dependabot updates for the desktop UI as chore(deps) (PER-60)
- Build, lint and test the desktop app on Windows and Linux (PER-45)
- Resolve desktop deps in CI instead of requiring its own lock (PER-45)

[0.16.0]: https://github.com/Chamoouske/agsync/compare/v0.15.1...v0.16.0

## [0.15.1] - 2026-11-28

### Alterado

- Status and diff return serializable data (PER-41)
- Secret list returns serializable data (PER-54)
- Doctor returns serializable data (PER-52)
- Confirmation arrives as a parameter (PER-42)
- Pending and new version return serializable data (PER-53)
- Apply returns serializable result and reports progress by event (PER-55)
- Schedule registers without printing (PER-57)
- Shell hook offer returns each outcome (PER-57)
- Init steps take options and return results (PER-57)
- Rollback returns the apply result and takes confirmation as a parameter (PER-56)
- Move the library into the agsync-core crate of a Cargo workspace (PER-43)
- Move the init and rollback terminal code into the CLI crate (PER-66)

### Corrigido

- Rollback forgets watch.json right after yes, also when the run fails (PER-56)
- Ssh runs in batch mode and points to ssh-agent on auth failure (PER-62)
- Keep plink and non-ssh variants out of BatchMode; isolate ssh test from env (PER-62)
- Ssh auth hint also points to an unregistered public key (PER-63)

[0.15.1]: https://github.com/Chamoouske/agsync/compare/v0.15.0...v0.15.1

## [0.15.0] - 2026-11-26

### Adicionado

- Install plugins from agsync.yaml with the codex CLI (PER-40)

### Documentação

- Document Codex plugin support (PER-40)
- Describe the Dependabot schedule, grouping and commit prefixes
- Document that dependency-only stage changes are not promoted

### CI

- Open weekly grouped update PRs to stage for cargo and actions
- Skip the promotion when stage only has dependency updates
- Bump softprops/action-gh-release from 2.2.2 to 3.0.4
- Bump Swatinem/rust-cache
- Bump actions/download-artifact from 4.3.0 to 8.0.2
- Bump actions/upload-artifact from 4.6.2 to 7.0.2
- Bump actions/checkout from 4.2.2 to 7.0.1

### Manutenção

- Bump the cargo-minor-patch group with 4 updates
- Bump windows from 0.61.3 to 0.62.2

[0.15.0]: https://github.com/Chamoouske/agsync/compare/v0.14.4...v0.15.0

## [0.14.4] - 2026-11-25

### Documentação

- Use Portuguese accents in the section names and header
- Fix Portuguese accents in the book, README, CONTRIBUTING and templates

[0.14.4]: https://github.com/Chamoouske/agsync/compare/v0.14.3...v0.14.4

## [0.14.3] - 2026-11-24

### Corrigido

- Log each step of the promotion merge

### Documentação

- Add structured mdBook documentation
- Trim the README and link the full documentation
- State that the Defender false positive still happens
- Add a Keep a Changelog CHANGELOG built from the published tags
- Add CONTRIBUTING.md pointing at the contribution docs
- Describe the changelog generated by git-cliff

### CI

- Build, link-check and publish the book to GitHub Pages
- Deploy the book to GitHub Pages from master
- Generate the changelog and release notes with git-cliff
- Check that pull request titles and commits follow Conventional Commits
- Run the Conventional Commits check only on pull requests, in its own workflow
- Require the conventional commits check on stage and master

### Manutenção

- License agsync under MIT
- Add bug and feature issue forms and a pull request template

[0.14.3]: https://github.com/Chamoouske/agsync/compare/v0.14.2...v0.14.3

## [0.14.2] - 2026-11-24

### Corrigido

- `promote` tenta ligar o auto-merge de novo quando os checks do PR de promocao acabaram de entrar na fila.

## [0.14.1] - 2026-11-24

### Corrigido

- `promote` e `sync-stage` fazem o merge direto de PRs que ja nascem prontos para merge.

## [0.14.0] - 2026-11-24

### Adicionado

- `agsync init` pergunta a URL do repo e os perfis quando nao sao passados.

## [0.13.0] - 2026-11-23

### Adicionado

- Suporte ao Antigravity CLI (`agy`) para MCPs, skills e plugins.
- Config de MCP em JSON que preserva comentarios e URLs de clone de plugins.

## [0.12.2] - 2026-11-18

### Corrigido

- Instalacoes pelo Scoop sao orientadas a rodar `scoop update` em vez de o agsync rodar.

## [0.12.1] - 2026-11-17

### Alterado

- Fluxo de branches com `stage`: promocao diaria de `stage` para `master` e volta automatica de `master` para `stage`.

## [0.12.0] - 2026-11-17

### Adicionado

- `agsync update`, que instala a release mais nova.
- Aviso quando existe uma release mais nova do agsync.

### Corrigido

- `agsync update` restaura a versao anterior no Linux quando a nova nao roda.
- `agsync update` so baixa por https, mantem o download em memoria e recusa plataformas sem binario publicado.
- Deteccao de instalacoes pelo Scoop em `SCOOP` e `SCOOP_GLOBAL`.
- Aceita so versoes `X.Y.Z` em ASCII, sem zeros a esquerda.

## [0.11.1] - 2026-11-17

### Alterado

- O envio ao `winget-pkgs` so roda com `WINGET_SUBMIT=true`; a instalacao pelo WinGet saiu da documentacao.

## [0.11.0] - 2026-11-17

### Adicionado

- Auto-merge do PR de manifests aberto pela release.

## [0.10.0] - 2026-11-17

### Alterado

- Os manifests sao atualizados depois da release, entao uma falha neles nao bloqueia a release.

## [0.9.0] - 2026-11-17

### Adicionado

- Cache em disco dos checkouts do repo de config por URL e commit: um commit sem mudanca nao e baixado de novo.

## [0.8.0] - 2026-11-17

### Adicionado

- Cache em disco dos `agsync.yaml` importados por URL e commit.

## [0.7.0] - 2026-11-17

### Adicionado

- `imports`: MCPs, skills e plugins vindos de outros repos de config, por perfil.
- MCPs importados so leem os segredos listados em `imports.mcps[].secrets`.
- Os relatorios mostram de qual import vem cada item.

### Corrigido

- Builds importados pedem confirmacao mesmo com `silentUpdate`.
- URLs e refs git que parecem opcoes, ou com credenciais, sao recusadas; o transporte `ext` fica desligado.

## [0.6.0] - 2026-11-15

### Adicionado

- Release publicada como `latest`, com PR de manifests do Scoop e do WinGet atualizados.

## [0.5.0] - 2026-11-14

### Adicionado

- `paths` em skills git, para listar varias skills de uma mesma fonte.

## [0.4.1] - 2026-11-14

### Alterado

- Ruleset de `master` versionado no repo, exigindo os checks do CI.

## [0.4.0] - 2026-11-14

### Adicionado

- `agsync apply --adopt` substitui instalacoes manuais com o mesmo nome; `diff`, `status`, `check` e a notificacao listam essas instalacoes.

## [0.3.0] - 2026-11-14

### Adicionado

- `agsync init --silent-update` e `silentUpdate` no `agsync.yaml`, para aplicar sem perguntar.

## [0.2.0] - 2026-11-14

### Adicionado

- Plugins vindos de um marketplace git, pelos CLIs dos agentes.
- Manifests do Scoop e do WinGet.
- Metadados de versao e manifest `asInvoker` no `agsync.exe`.

### Alterado

- Release publicada a cada push de codigo em `master`, com a versao calculada dos Conventional Commits.

### Corrigido

- Troca de ref de um marketplace do Claude restaura a ref antiga se falhar e preserva os escopos dos plugins.
- URLs de marketplace no formato scp com credenciais sao recusadas.
- `install.ps1` explica quando o `agsync.exe` falta ou foi bloqueado.

## [0.1.0] - 2026-11-14

### Adicionado

- Primeira versao: `init`, `status`, `diff`, `apply`, `check`, `hook`, `schedule`, `secret`, `doctor`, `rollback`, `uninstall` e `migrate-legacy`.
- Adaptadores para Claude Code, Codex, OpenCode e Hermes.
- MCPs e skills de fontes git, com build e cache por commit.
- Segredos em `secrets.env`, fora do `state.json`.
- `check` periodico pelo Agendador de Tarefas, timer do systemd ou cron, com notificacao do sistema.
- Instaladores `install.ps1` e `install.sh`.

[0.14.2]: https://github.com/Chamoouske/agsync/compare/v0.14.1...v0.14.2
[0.14.1]: https://github.com/Chamoouske/agsync/compare/v0.14.0...v0.14.1
[0.14.0]: https://github.com/Chamoouske/agsync/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/Chamoouske/agsync/compare/v0.12.2...v0.13.0
[0.12.2]: https://github.com/Chamoouske/agsync/compare/v0.12.1...v0.12.2
[0.12.1]: https://github.com/Chamoouske/agsync/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/Chamoouske/agsync/compare/v0.11.1...v0.12.0
[0.11.1]: https://github.com/Chamoouske/agsync/compare/v0.11.0...v0.11.1
[0.11.0]: https://github.com/Chamoouske/agsync/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/Chamoouske/agsync/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/Chamoouske/agsync/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/Chamoouske/agsync/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/Chamoouske/agsync/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/Chamoouske/agsync/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/Chamoouske/agsync/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/Chamoouske/agsync/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/Chamoouske/agsync/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Chamoouske/agsync/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Chamoouske/agsync/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Chamoouske/agsync/releases/tag/v0.1.0
