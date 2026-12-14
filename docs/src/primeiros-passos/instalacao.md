# Instalação

Requisito: `git` no PATH. O agsync usa o `git` do sistema para todo acesso a repos.

Há dois jeitos de instalar, para Windows x86_64 e Linux x86_64:

- **App desktop com a CLI** (prévia): o app de bandeja leva o `agsync` junto, na mesma versão, e os dois se atualizam juntos.
- **Só a CLI**: o binário `agsync` sozinho, pelos scripts ou baixado à mão, atualizado com `agsync update`.

| Onde | Como instalar | Como atualizar |
| --- | --- | --- |
| Windows | Scoop | `scoop update agsync` (o updater do app fica desligado) |
| Windows | instalador NSIS ou MSI da release | updater do app, pela bandeja |
| Linux | AppImage | updater do app, pela bandeja |
| Linux | deb | deb novo da release com `sudo apt install` |
| Windows e Linux | só a CLI: `install.ps1`, `install.sh` ou binário avulso | `agsync update` |

O pacote `Chamoouske.agsync` do WinGet ainda não foi publicado no catálogo do WinGet, então o `winget install` não acha o agsync.

Todos os arquivos estão na [release](https://github.com/Chamoouske/agsync/releases/latest), com o SHA256 de cada um no `SHA256SUMS`. Os binários e os instaladores não têm assinatura de código; veja [Microsoft Defender e SmartScreen](../solucao-de-problemas.md#microsoft-defender-e-smartscreen). Como atualizar cada instalação está em [Atualizar o agsync](../guias/atualizar.md).

## Windows: Scoop

Pelo manifest anexado à última release:

```powershell
scoop install https://github.com/Chamoouske/agsync/releases/latest/download/agsync.json
```

O manifest de `packaging/scoop` não está no formato de bucket, então o Scoop instala direto pela URL. O manifest de `master` (`https://raw.githubusercontent.com/Chamoouske/agsync/master/packaging/scoop/agsync.json`) também funciona, mas só aponta para a versão nova depois do merge do PR de manifests (veja [Releases](../contribuicao/releases.md)).

O Scoop instala o app desktop com a CLI, na mesma versão: tira o `agsync-desktop` e o `agsync` de dentro do MSI da release (`agsync-desktop-x86_64.msi`), põe o `agsync` no PATH e o app no menu Iniciar (pasta **Scoop Apps**). O MSI não roda: o Scoop só extrai os arquivos.

Instalado pelo Scoop, quem atualiza é o Scoop: `scoop update agsync`. O updater do app fica desligado, e a bandeja só mostra esse comando quando sai versão nova. O `agsync update` também só avisa isso. O Scoop não atualiza com o app aberto: feche o app em **Sair**, na bandeja, rode `scoop update agsync` e abra o app de novo pelo menu Iniciar. O **Iniciar com o sistema** aponta para a pasta `current` do Scoop e segue valendo depois da atualização. Quem instalou só a CLI pelo Scoop, antes do app entrar no pacote, recebe o app no próximo `scoop update agsync`. Se você já usa o app pelo instalador NSIS ou MSI e a CLI pelo Scoop, esse `scoop update` traz um segundo app: fique com um só, desinstalando o app pelo Windows ou rodando `scoop uninstall agsync`.

## Windows: instalador do app

Baixe da release o `agsync-desktop-x86_64-setup.exe` (NSIS) ou o `agsync-desktop-x86_64.msi` e confira o SHA256 com a linha do arquivo no `SHA256SUMS`:

```powershell
(Get-FileHash .\agsync-desktop-x86_64-setup.exe -Algorithm SHA256).Hash.ToLower()
```

- O NSIS instala para o usuário, sem admin, em `%LOCALAPPDATA%\Programs\agsync`, e põe a pasta no fim do PATH do usuário. Um `agsync` do Scoop continua na frente.
- O MSI instala para a máquina em `C:\Program Files\agsync` e põe a pasta no PATH da máquina, que o Windows lê antes do PATH do usuário. O `agsync` do MSI passa na frente de um do Scoop.

Os dois tiram a pasta do PATH ao desinstalar, sem mexer nos dados do agsync em `%LOCALAPPDATA%\agsync` nem numa CLI instalada pelo Scoop. Abra um terminal novo depois de instalar.

O SmartScreen mostra "O Windows protegeu o computador", porque o instalador não tem assinatura: depois de conferir o hash, clique em **Mais informações** > **Executar assim mesmo**.

Instalado assim, o app se atualiza pelo updater dele, na bandeja, e leva a CLI junto.

## Linux: AppImage

Baixe da release o `agsync-desktop-x86_64.AppImage`, confira o SHA256 com o `SHA256SUMS`, dê permissão de execução e abra:

```sh
sha256sum agsync-desktop-x86_64.AppImage
chmod +x agsync-desktop-x86_64.AppImage
./agsync-desktop-x86_64.AppImage
```

O AppImage leva a CLI dentro, mas não a põe no PATH. Para usá-la no terminal, instale o deb ou a CLI avulsa, ou extraia com `./agsync-desktop-x86_64.AppImage --appimage-extract` (fica em `squashfs-root/usr/bin/agsync`).

Instalado assim, o app se atualiza pelo updater dele, na bandeja.

## Linux: deb

Baixe da release o `agsync-desktop-amd64.deb`, confira o SHA256 com o `SHA256SUMS` e instale:

```sh
sha256sum agsync-desktop-amd64.deb
sudo apt install ./agsync-desktop-amd64.deb
```

O deb instala os comandos `agsync` e `agsync-desktop` em `/usr/bin`. Ele não se atualiza sozinho e a bandeja não avisa versão nova: para atualizar, baixe o deb novo da release e rode o mesmo `sudo apt install ./agsync-desktop-amd64.deb`.

## Só a CLI

Os scripts baixam o binário da CLI do GitHub Releases e conferem o SHA256 com o `SHA256SUMS` da release. Uma CLI instalada assim se atualiza com `agsync update`.

### Windows (PowerShell)

Sem admin. Instala em `%LOCALAPPDATA%\agsync\bin` e põe essa pasta no PATH do usuário:

```powershell
irm https://raw.githubusercontent.com/Chamoouske/agsync/master/install.ps1 | iex
```

Uma versão específica:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/Chamoouske/agsync/master/install.ps1))) -Version 0.14.2
```

Não use `-ExecutionPolicy Bypass`. O `irm ... | iex` roda sem mudar a política de execução, e o Defender costuma marcar justamente essa linha como suspeita.

Depois de copiar o binário, o script executa `agsync.exe --version`. Se o arquivo sumiu ou não executa, o script para com um erro que aponta o guia do Defender: veja [Microsoft Defender e SmartScreen](../solucao-de-problemas.md#microsoft-defender-e-smartscreen).

Se o PATH do usuário mudou, abra um terminal novo.

### Linux

x86_64. Instala em `~/.local/bin`. Se essa pasta não está no PATH, acrescenta `export PATH="$HOME/.local/bin:$PATH"` ao `~/.profile` e aos `~/.bashrc`/`~/.zshrc` que existirem:

```sh
curl -fsSL https://raw.githubusercontent.com/Chamoouske/agsync/master/install.sh | sh
```

Uma versão específica:

```sh
curl -fsSL https://raw.githubusercontent.com/Chamoouske/agsync/master/install.sh | sh -s -- --version 0.14.2
```

O script baixa com `curl` ou, sem ele, com `wget`. Em outra arquitetura ele para com erro.

### Binário avulso

Baixe da release o `agsync-x86_64-pc-windows-msvc.exe` (Windows) ou o `agsync-x86_64-unknown-linux-musl` (Linux, estático), confira o SHA256 com o `SHA256SUMS`, renomeie para `agsync` (`agsync.exe` no Windows), dê permissão de execução no Linux e ponha numa pasta do PATH.

### Cargo

Com Rust instalado, a partir de uma tag:

```sh
cargo install --git https://github.com/Chamoouske/agsync --tag v0.14.2
```

## Mirror das releases

Os dois scripts e o `agsync update` aceitam `AGSYNC_INSTALL_BASE_URL` no lugar de `https://github.com/Chamoouske/agsync/releases`. O servidor precisa servir `<base>/latest/download/<asset>` e `<base>/download/v<versao>/<asset>`, com o `SHA256SUMS` ao lado. Veja [Variáveis de ambiente](../referencia/variaveis-de-ambiente.md).

## Próximo passo

```sh
agsync init <url do repo de config> --profile <perfil>
```

Veja [Primeiro uso](primeiro-uso.md).
