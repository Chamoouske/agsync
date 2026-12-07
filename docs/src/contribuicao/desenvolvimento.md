# Desenvolvimento

## Requisitos

- Rust estável (edition 2024), com `rustfmt` e `clippy`.
- `git` no PATH.
- Windows ou Linux. No Windows, o `build.rs` embute no `agsync.exe` os metadados de versão e o manifest de `assets/agsync.manifest`.

## Compilar

```sh
cargo build
cargo build --release
```

O binário de desenvolvimento fica em `target/debug/agsync` (`agsync.exe` no Windows). O release usa LTO thin e uma unidade de codegen.

A versão em `Cargo.toml` fica em `0.1.0` no repo: o workflow de release grava a versão calculada antes de compilar. Por isso `agsync --version` de um build local mostra `0.1.0`.

## Rodar sem mexer na sua máquina

Aponte as pastas do agsync para um lugar temporário:

```sh
export AGSYNC_CONFIG_DIR=/tmp/agsync-dev/config
export AGSYNC_DATA_DIR=/tmp/agsync-dev/data
cargo run -- doctor
```

Os agentes reais da máquina ainda são detectados pelo PATH; `status` e `diff` não escrevem nada.

## App desktop

O app desktop fica em `crates/agsync-desktop`: Tauri v2 sobre o `agsync-core`, com um frontend Vite em `ui/`. A crate tem workspace e `Cargo.lock` próprios, fora do workspace da CLI, então `cargo build` e o CI da CLI não dependem do WebView.

Requisitos além dos da CLI: Node.js com npm, o `tauri-cli` (`cargo install tauri-cli --version "^2" --locked`) e, no Linux, as [dependências de sistema do Tauri](https://v2.tauri.app/start/prerequisites/#linux) (WebKitGTK 4.1 e, para o ícone da bandeja, `libayatana-appindicator3`).

O app leva a CLI como sidecar do Tauri (`bundle.externalBin` em `tauri.conf.json`): o instalador põe o `agsync` ao lado do `agsync-desktop`. O build da crate (inclusive `cargo check` e `cargo clippy`) falha sem o arquivo `bin/agsync-<triple>` (`.exe` no Windows), que não vai para o git. Compile a CLI e ponha-a no lugar antes:

```sh
cargo build --release
scripts/place-sidecar.sh target/release/agsync      # target/release/agsync.exe no Windows
cd crates/agsync-desktop
npm --prefix ui install
cargo tauri dev
```

O `scripts/place-sidecar.sh` copia o binário para `crates/agsync-desktop/bin/agsync-<triple do rustc>` com permissão de execução; o deb herda essa permissão.

No Windows, `crates/agsync-desktop/windows/` tem o que os instaladores fazem além do Tauri: `installer-hooks.nsh` (hooks do NSIS: troca a pasta de instalação `%LOCALAPPDATA%\agsync`, que é a pasta de dados, por `%LOCALAPPDATA%\Programs\agsync`, e põe e tira a pasta do PATH do usuário), `user-path.ps1` (a edição do `HKCU\Environment\Path`, em PowerShell porque as strings do NSIS param em 1024 caracteres) e `path.wxs` (fragmento WiX do MSI com `Environment` no PATH da máquina).

Os comandos IPC devolvem as structs `Serialize` do `agsync-core` (por exemplo `StatusView`); o frontend não redefine esses tipos.

## Testar

Os mesmos três passos do CI:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
```

- Testes de unidade ficam nos módulos (`#[cfg(test)]`); testes de integração, em `tests/`, com utilitários em `tests/common/`.
- `examples/fake_agent.rs` faz o papel dos CLIs `codex`, `hermes` e `agy`: os testes copiam o binário com esses nomes para uma pasta temporária no início do PATH, e cada chamada é registrada em `$FAKE_AGENT_LOG`.
- Agendador, notificações, shells e o sistema legado são isolados por variáveis `AGSYNC_TEST_*`, então os testes não criam tarefas nem tocam perfis reais.
- Os repositórios git dos testes não leem o gitconfig do sistema nem o do usuário. Se o `git` de um teste falhar por erro do SO (arquivo preso por antivírus, falta de memória), o teste tenta mais uma vez e registra no log.
- Numa máquina com pouca memória, limite o paralelismo: `cargo test --workspace --no-fail-fast -j 2 -- --test-threads=2`.
- Alguns testes só rodam em um SO (por exemplo `tests/linux_*.rs`, `tests/wsl.rs`, `tests/windows_cmd.rs`); o CI roda em Windows e Linux.

Os scripts de packaging têm testes próprios, em bash:

```sh
scripts/test-manifests.sh
scripts/test-merge-pr.sh
scripts/test-next-version.sh
scripts/test-check-conventional.sh
scripts/test-place-sidecar.sh
scripts/test-check-sidecar.sh
scripts/test-patchelf-keep-sidecar.sh
```

No Windows, `scripts/test-user-path.ps1` testa o `user-path.ps1` numa chave de registro descartável, sem tocar no PATH real:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/test-user-path.ps1
```

O `scripts/test-windows-installer.ps1` instala e desinstala o NSIS e o MSI de verdade e confere a pasta, o PATH e que os dados em `%LOCALAPPDATA%\agsync` sobrevivem. Ele muda o PATH e o `%LOCALAPPDATA%` reais: rode só no runner do CI (o workflow `desktop` e a release o rodam), nunca na sua máquina. Com `-RunCli` (o workflow `desktop` compila a CLI e a põe como sidecar; a release usa a da release) ele também roda `agsync --version` num shell novo e o `scripts/test-installed-cli.ps1` com o `agsync` instalado: agendamento e hook de shell funcionando sem abrir janela, provado pelo `scripts/watch-windows.ps1`. O `test-installed-cli.ps1` sem `-RealScheduler` e o `scripts/test-watch-windows.ps1` rodam na sua máquina: tudo fica numa pasta temporária, menos a tarefa `agsync-test-installer` do Agendador, que sai no fim.

## Convenções

- Mensagens para o usuário em português, sem acentos; o texto de `--help` da CLI e os doc comments em inglês.
- Documentação de código só com doc comments (`//!` e `///`).
- Commits seguem Conventional Commits: o tipo decide a próxima versão (veja [Releases](releases.md)).
- O `CHANGELOG.md` é gerado na release a partir dos commits; não edite à mão. A descrição do commit vira a linha do changelog (veja [Changelog](releases.md#changelog)).

O [`CONTRIBUTING.md`](https://github.com/Chamoouske/agsync/blob/master/CONTRIBUTING.md) na raiz do repo resume esta seção para quem chega pelo GitHub.
