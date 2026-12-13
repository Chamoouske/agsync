# agsync

O agsync aplica MCP servers, skills e plugins de um repositório git de configuração (o `agsync.yaml`) na configuração de usuário dos agentes de código da máquina: Claude Code, Codex, OpenCode, Hermes e Antigravity CLI.

- Só mexe no que ele mesmo escreveu; entradas manuais com o mesmo nome ficam como estão, a não ser com `--adopt`.
- Escreve pelo CLI do agente quando dá; senão, edita o arquivo preservando comentários.
- Faz backup antes de cada mudança.
- Um `agsync check` periódico só lê o remoto e avisa. Nada é aplicado sem `agsync apply`.

**Documentação completa: <https://chamoouske.github.io/agsync/>** (fonte em [`docs/`](docs/src/SUMMARY.md)).

## Instalação

Requisito: `git` no PATH. Há o app desktop (prévia), que leva a CLI junto, e a CLI sozinha, para Windows x86_64 e Linux x86_64. Os arquivos estão na [release](https://github.com/Chamoouske/agsync/releases/latest); confira o SHA256 de cada um com o `SHA256SUMS`.

| Onde | Como instalar | Como atualizar |
| --- | --- | --- |
| Windows | Scoop | `scoop update agsync` (o updater do app fica desligado) |
| Windows | instalador NSIS (`agsync-desktop-x86_64-setup.exe`) ou MSI (`agsync-desktop-x86_64.msi`) | updater do app, pela bandeja |
| Linux | AppImage (`agsync-desktop-x86_64.AppImage`) | updater do app, pela bandeja |
| Linux | deb (`agsync-desktop-amd64.deb`) | deb novo da release com `sudo apt install ./agsync-desktop-amd64.deb` |
| Windows e Linux | só a CLI: `install.ps1`, `install.sh` ou binário avulso | `agsync update` |

O pacote `Chamoouske.agsync` do WinGet ainda não foi publicado no catálogo do WinGet, então o `winget install` não acha o agsync.

Scoop (app com a CLI; feche o app em **Sair**, na bandeja, antes do `scoop update agsync`):

```powershell
scoop install https://github.com/Chamoouske/agsync/releases/latest/download/agsync.json
```

Só a CLI no Windows (PowerShell, sem admin; instala em `%LOCALAPPDATA%\agsync\bin`):

```powershell
irm https://raw.githubusercontent.com/Chamoouske/agsync/master/install.ps1 | iex
```

Só a CLI no Linux x86_64 (instala em `~/.local/bin`):

```sh
curl -fsSL https://raw.githubusercontent.com/Chamoouske/agsync/master/install.sh | sh
```

O NSIS instala para o usuário e o MSI para a máquina; os dois põem a pasta do app no PATH. O deb instala os comandos `agsync` e `agsync-desktop`. O AppImage leva a CLI dentro, mas não a põe no PATH. O `agsync update` não troca a CLI que veio com o app: só diz para atualizar pelo app (ou pelo deb novo); instalado pelo Scoop, diz para rodar `scoop update agsync`. Uma CLI avulsa que vem antes no PATH continua se atualizando pelo `agsync update`. Os scripts conferem o SHA256 com o `SHA256SUMS` da release.

Detalhes, versão específica, Cargo e mirror em [Instalação](docs/src/primeiros-passos/instalacao.md); cada caminho de atualização em [Atualizar o agsync](docs/src/guias/atualizar.md).

## Exemplo mínimo

No repo de config, `agsync.yaml`:

```yaml
version: 1
profiles: [work]

mcps:
  context7:
    url: https://mcp.context7.com/mcp
    headers:
      CONTEXT7_API_KEY: ${CONTEXT7_API_KEY}

skills:
  - path: skills/grug-brain-code
```

Em cada máquina:

```sh
agsync secret set CONTEXT7_API_KEY
agsync init https://github.com/<org>/agent-config --profile work
agsync status
```

O `init` grava o `machine.toml`, registra o `check` periódico, oferece o hook de shell e roda o primeiro `apply`. Depois, `agsync diff` mostra o que mudou no repo e `agsync apply` aplica.

## Microsoft Defender e SmartScreen

O binário do Windows não tem assinatura de código, e o Microsoft Defender pode por o `agsync.exe` em quarentena (por exemplo, como `Trojan:Win32/Bearfoos.A!ml`) ou o SmartScreen pode avisar sobre um aplicativo desconhecido. É um falso positivo conhecido e ainda acontece nas versões atuais, mas confira antes de liberar:

1. Compare o SHA256 com a linha de `agsync-x86_64-pc-windows-msvc.exe` no `SHA256SUMS` da [release](https://github.com/Chamoouske/agsync/releases):

   ```powershell
   (Get-FileHash "$env:LOCALAPPDATA\agsync\bin\agsync.exe" -Algorithm SHA256).Hash.ToLower()
   ```

   Os instaladores do app desktop também não têm assinatura: o SmartScreen mostra "O Windows protegeu o computador". Confira o hash do `agsync-desktop-x86_64-setup.exe` ou do `.msi` da mesma forma e clique em **Mais informações** > **Executar assim mesmo**.

2. Restaure da quarentena em Segurança do Windows > Proteção contra vírus e ameaças > Histórico de proteção, ou rode o instalador de novo.
3. Se voltar a bloquear, exclua só o arquivo, em um PowerShell como administrador: `Add-MpPreference -ExclusionPath "$env:LOCALAPPDATA\agsync\bin\agsync.exe"`.
4. Envie o arquivo como falso positivo em <https://www.microsoft.com/wdsi/filesubmission>.

Detalhes e riscos em [Solução de problemas](docs/src/solucao-de-problemas.md#microsoft-defender-e-smartscreen).

## Contribuindo

PRs vão para `stage`, inclusive hotfixes; `master` só recebe a promoção de `stage` e os manifests da release. Resumo em [CONTRIBUTING.md](CONTRIBUTING.md); compilar, testar, CI e releases em [Contribuição](docs/src/contribuicao/desenvolvimento.md). Mudanças por versão no [CHANGELOG.md](CHANGELOG.md).

## Licença

[MIT](LICENSE).
