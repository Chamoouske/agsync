# Releases

Cada push em `master` (fora `*.md`, `docs/`, `LICENSE*`, `packaging/` e o workflow `docs`) roda o workflow `release`. Esses pushes vêm da promoção de `stage`, diária ou disparada na mão para um hotfix (veja [Branches e CI](branches-e-ci.md)).

## Versão

A versão sai dos Conventional Commits desde a última tag `v*` (`scripts/next-version.sh`):

- `tipo!:` no título ou `BREAKING CHANGE:` no corpo: major;
- algum `feat:`: minor;
- qualquer outro caso: patch.

Sem tag nenhuma, vale a versão do `Cargo.toml`.

## Passos

1. `ci` e os builds de Windows (`x86_64-pc-windows-msvc`) e Linux (`x86_64-unknown-linux-musl`), com a versão gravada no `Cargo.toml` antes de compilar. O job `desktop` espera o `build`, baixa o binário da CLI da mesma plataforma (o `musl` no Linux) e o põe como sidecar do app com `scripts/place-sidecar.sh` (no Linux, com o nome `agsync-x86_64-unknown-linux-gnu`, o triple do app). Depois gera, na mesma versão, os instaladores do app com o Tauri CLI: NSIS e MSI no Windows, AppImage e deb no Ubuntu 22.04, renomeados para `agsync-desktop-*` e sem assinatura. Os instaladores levam o `agsync` ao lado do `agsync-desktop`, e o `scripts/check-sidecar.sh` confere que o SHA256 do sidecar é o do binário da CLI publicado (o de dentro de cada instalador: NSIS, MSI, deb e AppImage). O linuxdeploy, que monta o AppImage, grava um rpath em todo ELF com `PT_DYNAMIC` de `usr/bin`, e a CLI `musl` é static-pie, então o `agsync` de dentro deixaria de ser o binário publicado. O build dos instaladores aponta `PATCHELF` para `scripts/patchelf-keep-sidecar.sh`, que pula só o `--set-rpath` do `usr/bin/agsync` (estático, o rpath não serve para nada) e repassa o resto ao patchelf do próprio linuxdeploy (sem achá-lo, falha em vez de usar outro). O check `desktop (ubuntu-latest)` dos PRs roda no Ubuntu 22.04, como a release, e faz o mesmo com a CLI `musl` compilada em release, para pegar essa diferença antes da release. No Windows, o `scripts/test-windows-installer.ps1` instala e desinstala o NSIS e o MSI no runner, roda o `agsync --version` pelo PATH novo e confere que desinstalar tira a pasta do PATH sem apagar os dados em `%LOCALAPPDATA%\agsync`. O deb instala `/usr/bin/agsync` e `/usr/bin/agsync-desktop`; o AppImage leva a CLI dentro, fora do PATH. A CLI avulsa continua na release como antes. Enquanto o app for prévia, uma falha do `desktop` fica vermelha no run mas não bloqueia a release: ela sai só com os binários da CLI e o `SHA256SUMS` deles, o `CHANGELOG.md` segue normalmente, e o Scoop e o WinGet, que instalam o app, ficam na última versão que tem o instalador (o job `winget` não envia nada nessa release).
2. O job `publish` gera o `SHA256SUMS` dos binários e dos instaladores, escreve as notas da release com o git-cliff (a mesma seção que entra no `CHANGELOG.md`, veja [Changelog](#changelog)) e publica a release `v<versao>` como `latest` (`make_latest`), com os binários, os instaladores e o `SHA256SUMS`, e confere que `releases/latest` é essa tag. A release não depende dos manifests.
3. O job `manifests` baixa o `SHA256SUMS` da release e roda `scripts/update-manifests.sh <versao> dist/SHA256SUMS`. O script reescreve versão, URL e hash nos três arquivos de `packaging/winget`, que apontam para o instalador NSIS do app (`agsync-desktop-x86_64-setup.exe`, com o hash em maiúsculas), e gera de novo `packaging/scoop/agsync.json` com `scripts/scoop-manifest.sh`.
   - O Scoop instala o app com a CLI pelo MSI (`agsync-desktop-x86_64.msi`, extraído com `extract_dir` `PFiles\agsync`).
   - O manifest do Scoop tem `bin` para o `agsync`, atalho do `agsync-desktop` no menu Iniciar, `checkver`, `autoupdate` (com o hash lido do `SHA256SUMS`) e um `pre_uninstall` que tira o **Iniciar com o sistema** só quando ele aponta para a pasta do Scoop.
   - Sem a linha da CLI no `SHA256SUMS`, o script falha.
   - Sem a linha do MSI, o Scoop fica na última versão que tem o app; sem a do setup, o WinGet também fica. Nos dois casos o script avisa (o `desktop` falhou).

   No mesmo passo de commit, o git-cliff acrescenta a seção `## [<versao>]` no topo do `CHANGELOG.md`.
4. Antes de publicar qualquer manifest, `scripts/check-manifests.sh dist/SHA256SUMS` confere:
   - que os três arquivos do WinGet têm a mesma versão e o `PackageIdentifier` `Chamoouske.agsync`;
   - que as URLs apontam para a tag da versão de cada manifest: o MSI no Scoop e o setup no WinGet;
   - que os hashes batem com o `SHA256SUMS`, e que Scoop e WinGet estão na mesma versão quando a release tem os dois instaladores.

   Depois, `scripts/check-manifests.sh --remote` baixa o MSI e o setup publicados e compara os hashes, e `scripts/validate-manifest-schemas.sh` valida contra o schema do Scoop e os schemas 1.6.0 do WinGet.
5. Validados, o `agsync.json` do Scoop é anexado à release (`gh release upload --clobber`), e o `CHANGELOG.md` e os manifests vão, num commit `chore(release): changelog and manifests for v<versao>`, para a branch `release/manifests-v<versao>` com um PR para `master`, com auto-merge (squash, apagando a branch): o GitHub faz o merge quando os checks obrigatórios passarem. Se não conseguir ligar o auto-merge, o job deixa um aviso e o PR fica aberto para merge na mão. O merge desse PR não dispara outra release, porque `packaging/` e `**/*.md` estão no `paths-ignore`, mas dispara o `sync-stage`, que leva o `CHANGELOG.md` e os manifests novos para `stage`. A promoção seguinte não vê diferença entre `stage` e `master` por causa disso, então não há laço.
6. O job `winget` está desligado: o agsync não é distribuído pelo WinGet. Ele só roda com a variável de repositório `WINGET_SUBMIT` igual a `true` (Settings > Secrets and variables > Actions > Variables) e, nesse caso, envia os arquivos de `packaging/winget` para `microsoft/winget-pkgs` com `wingetcreate submit`; se a versão já existe lá, não faz nada. Os arquivos de `packaging/winget` continuam sendo atualizados e validados a cada release, para o job poder ser religado sem retrabalho. O pacote `Chamoouske.agsync` é o app desktop com a CLI: `InstallerType: nullsoft` com o setup do NSIS, `Scope: user` (instala em `%LOCALAPPDATA%\Programs\agsync` e põe a pasta no PATH do usuário) e `ProductCode: agsync`, a chave do app em Aplicativos, que o WinGet usa para achar a versão instalada mesmo depois de o updater do app atualizá-la. O `winget upgrade` roda o setup novo com `/S` por cima do antigo; o `scripts/test-windows-installer.ps1` cobre esse caminho no check `desktop (windows-latest)`, ao lado da atualização do updater (`/S /UPDATE`). Nenhuma versão chegou ao `microsoft/winget-pkgs` enquanto o manifest apontava para a CLI portable, então não há instalação do WinGet a migrar. Se alguém tiver instalado essa CLI com `winget install --manifest`, o `winget upgrade` pode recusar a troca de tipo de instalador (de portable para nullsoft): nesse caso rode `winget uninstall Chamoouske.agsync` e depois `winget install Chamoouske.agsync`.

## Changelog

O [`CHANGELOG.md`](../changelog.md), na raiz do repo, segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e é gerado pelo [git-cliff](https://git-cliff.org/) (versão fixada em `GIT_CLIFF_VERSION` no workflow `release`) a partir dos Conventional Commits, com a configuração em `cliff.toml`. Não edite o arquivo à mão: o que vale é a mensagem do commit.

- Na release, o git-cliff gera a seção da versão nova com os commits desde a tag anterior e a acrescenta no topo (`--prepend`), sem mexer nas seções antigas. O link de comparação da versão fica logo abaixo da seção.
- O tipo do commit decide a seção: `feat` em Adicionado, `perf` e `refactor` em Alterado, `fix` em Corrigido, `docs` em Documentação, `ci` e `build` em CI, `chore` em Manutenção. Commits com `!` ou `BREAKING CHANGE:` aparecem com **Incompatível:** na frente. Ficam de fora os merges, `test`, `style`, `chore(packaging)` e `chore(release)`.
- A linha do changelog é a descrição do commit, com a primeira letra maiúscula: escreva a descrição pensando em quem lê o changelog.
- As notas da release no GitHub são a mesma seção, gerada pelo mesmo comando.
- O check `conventional commits` (workflow `conventional-commits`, só em PR) recusa PR cujo título ou algum commit (fora merges) não siga Conventional Commits (`scripts/check-conventional.sh`).

Para ver o que entraria na próxima versão, sem criar tag:

```bash
git cliff --unreleased --tag v<proxima-versao> --strip all
```

## Falhas nos manifests

Os jobs `manifests` e `winget` rodam depois da release, então uma falha neles não desfaz nem bloqueia a release. O job que falhou fica vermelho no run e deixa um erro `release v<versao> is published, but ...` dizendo o que não foi atualizado. Corrija a causa e use "Re-run failed jobs" no run; os dois jobs podem rodar de novo (o anexo usa `--clobber`, a branch é reenviada e o PR existente é reaproveitado). Até isso, `releases/latest/download/agsync.json` não existe na release nova.

O workflow `ci` também tem o job `manifests`: passa o `actionlint` nos workflows, roda `scripts/test-manifests.sh` (manifest desatualizado, URL de outra versão, hash divergente do `SHA256SUMS`, do outro manifest ou do artefato publicado), confere os manifests de `master` contra o binário publicado e valida os schemas.

## Configuração externa

- Secret `RELEASE_PR_TOKEN`, no environment `release-pr`: token (fine-grained, com Contents e Pull requests de escrita neste repo) usado para abrir o PR de manifests e os PRs dos workflows `promote` e `sync-stage`. O `promote` falha sem ele, porque um merge feito com o `GITHUB_TOKEN` não dispara o workflow `release`. Sem ele, o job `manifests` e o `sync-stage` usam o `GITHUB_TOKEN`, e o GitHub não roda o `ci` em PR aberto por esse token, então os checks obrigatórios ficam pendentes; feche e reabra o PR ou faça um push nele para rodar o CI, senão o auto-merge nunca acontece. Sem o secret, abrir o PR também exige Settings > Actions > General > "Allow GitHub Actions to create and approve pull requests"; se nem isso estiver ligado, o job deixa um aviso com o link para abrir o PR na mão.
- Settings > General > "Allow auto-merge" ligado. Sem isso os PRs de manifests, `promote` e `sync-stage` são abertos, mas o merge fica manual, e os jobs `promote` e `sync-stage` falham para avisar.
- Branch padrão do repo: `stage`, para os PRs já abrirem com o alvo certo. O agendamento do `promote` roda a partir do arquivo de workflow da branch padrão.
- Secret `WINGET_TOKEN`, no environment `winget` (só usado com `WINGET_SUBMIT=true`): token classic com o escopo `public_repo` de uma conta que pode fazer fork de `microsoft/winget-pkgs`; o `wingetcreate` abre o PR a partir desse fork. Sem o secret, o job `winget` deixa um aviso e não envia nada; envie `packaging/winget` na mão com `wingetcreate submit`. O PR em `microsoft/winget-pkgs` ainda passa pela validação e revisão de lá; `winget install` só encontra a versão nova depois do merge.
- GitHub Pages com a fonte "GitHub Actions" (Settings > Pages), para o workflow `docs` publicar esta documentação. O environment `github-pages` (Settings > Environments) precisa aceitar deploy da branch `master`.
- Environment `release` (Settings > Environments) com deployment branches restrito a `master` (regra personalizada) e os secrets `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` da chave do updater. Só o job `sign` do `release` usa esse environment. Sem o environment, o GitHub cria um vazio no primeiro run, sem a regra de branch; sem os secrets nele, o `sign` falha e a release sai com o `latest.json` da anterior.
- Environment `winget` (Settings > Environments) com deployment branches restrito a `master` (regra personalizada) e o secret `WINGET_TOKEN`. Só o job `winget` do `release` usa esse environment; fica separado do `release` para o `wingetcreate` baixado no job não rodar ao lado da chave do updater.
- Environment `release-pr` (Settings > Environments) com deployment branches restrito a `stage` e `master` (regras personalizadas) e o secret `RELEASE_PR_TOKEN`. Usam esse environment o job `manifests` do `release`, o `promote` (o schedule roda na branch padrão, `stage`) e o `sync-stage`. Um `workflow_dispatch` do `promote` ou do `sync-stage` a partir de outra branch é recusado pela regra. Como o `stage` está na regra, quem consegue mergear em `stage` consegue um workflow que lê o token; a proteção do `stage` é o que guarda o `RELEASE_PR_TOKEN`. Crie o environment com a regra antes de pôr `environment: release-pr` num job: sem ele, o GitHub cria um vazio, sem regra de branch. Grave os tokens com `gh secret set RELEASE_PR_TOKEN --env release-pr` e `gh secret set WINGET_TOKEN --env winget`; não os deixe como secrets de repositório, que qualquer workflow de qualquer branch lê.
