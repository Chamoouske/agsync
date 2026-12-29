# Atualizar o agsync

Como atualizar depende de como o agsync foi instalado (veja [Instalação](../primeiros-passos/instalacao.md)):

| Instalação | Como atualizar | Updater do app |
| --- | --- | --- |
| Scoop (Windows) | `scoop update agsync` | desligado; a bandeja mostra o comando |
| NSIS ou MSI (Windows) | **Atualizar agsync para X…** na bandeja | ligado |
| AppImage (Linux) | **Atualizar agsync para X…** na bandeja | ligado |
| deb (Linux) | deb novo da release com `sudo apt install ./agsync-desktop-amd64.deb` | não roda e não avisa |
| Só a CLI (`install.ps1`, `install.sh`, binário avulso) | `agsync update` | não há app |

O pacote `Chamoouske.agsync` do WinGet ainda não foi publicado no catálogo do WinGet; por isso este guia não traz o `winget upgrade`.

Com o app instalado, o app e a CLI andam juntos, na mesma versão, e se atualizam pelo caminho do app. Por isso o `agsync update` não troca a CLI que veio com o app.

## Aviso de versão nova

A CLI não avisa versão nova: o `check`, o `hook` e o `doctor` não procuram nem mostram. Para saber, rode `agsync update`, que lê as tags `vX.Y.Z` do repo do agsync com `git ls-remote` e diz se há versão mais nova.

O app desktop pergunta ao `latest.json` da release ao abrir e a cada 6 horas. Achando versão mais nova, a bandeja troca o ícone e mostra **Atualizar agsync para X…**; instalado pelo Scoop, mostra o `scoop update agsync` no lugar. Instalado pelo deb, ou com o app montado à mão, a bandeja não avisa versão nova. A bandeja só vê a versão que o `latest.json` da release anuncia: uma release sem o app desktop deixa a bandeja na versão anterior. Se a consulta falha (sem rede ao abrir, por exemplo), o app tenta de novo em 15 minutos. Sem o ícone na bandeja, o app não procura versão nova.

## Scoop

```powershell
scoop update agsync
```

Atualiza o app e a CLI juntos. O Scoop não atualiza com o app aberto: feche o app em **Sair**, na bandeja, antes, e abra de novo pelo menu Iniciar depois. O updater do app fica desligado: o app não roda o instalador, que seria uma segunda instalação, fora do Scoop.

## NSIS, MSI e AppImage: updater do app

No app, **Atualizar agsync para X…** no menu da bandeja pergunta antes e, confirmado, baixa o app novo da release, confere a assinatura, instala e reabre o app na versão nova, com a CLI junto. Instalado pelo MSI, o Windows pede permissão de administrador; negada, nada é trocado e o app precisa ser aberto de novo. Com um apply ou rollback rodando no app, a atualização é adiada e nada é trocado; enquanto ela instala, o app recusa apply e rollback novos. A trava é do app: um `agsync apply` no terminal não a vê. No Windows, um MCP em uso (`agsync mcp-run`, com o agente aberto) não precisa ser fechado: o instalador tira a CLI antiga do caminho, instala a nova e o MCP segue na antiga até o agente reiniciar. No NSIS, a antiga vira `agsync.exe.old-…`, apagada numa instalação ou desinstalação depois que o MCP fechar. No MSI, a primeira atualização a partir de uma versão anterior a essa correção ainda encerra o MCP em uso: quem remove a versão antiga segue as regras dela. O agente o inicia de novo ao reiniciar. Sem o `latest.json` na release ou com a assinatura errada, mostra o erro e não troca nada. No Linux, sem o ícone da bandeja (falta a `libayatana-appindicator3`), o app não procura versão nova: atualize baixando o AppImage novo da release.

## deb

O deb não se atualiza sozinho. Baixe o `agsync-desktop-amd64.deb` novo da [release](https://github.com/Chamoouske/agsync/releases/latest), confira o SHA256 com o `SHA256SUMS` e rode:

```sh
sudo apt install ./agsync-desktop-amd64.deb
```

## Só a CLI: `agsync update`

```sh
agsync update
```

Numa CLI instalada pelo `install.ps1`, pelo `install.sh` ou baixada à mão, o `update` baixa o binário da última release, confere o SHA256 com o `SHA256SUMS` e troca o executável. Ele pergunta antes; sem terminal, rode com `--yes`.

- No Windows, o binário anterior fica como `agsync.exe.old` até o próximo `update`. Se o novo não executar, o anterior volta; nesse caso o Defender ou o SmartScreen provavelmente bloqueou o binário novo. Veja [Microsoft Defender e SmartScreen](../solucao-de-problemas.md#microsoft-defender-e-smartscreen).
- Se o servidor não responder, o `update` desiste e não troca nada: são 30 s para conectar e 60 s abaixo de 1 KB/s durante o download. Não há limite para o download inteiro, então um link lento termina.
- O `AGSYNC_INSTALL_BASE_URL` troca o endereço das releases por um mirror; veja [Mirror das releases](../primeiros-passos/instalacao.md#mirror-das-releases).

Em qualquer outra instalação, o `update` não troca nada e só diz o caminho certo:

- Instalado pelo Scoop: diz para rodar `scoop update agsync`.
- Instalado com o app desktop (o `agsync-desktop` ao lado do `agsync`): diz para atualizar pelo app, na bandeja, ou, no deb, pelo deb novo da release.

## Mais de um `agsync` no PATH

Com mais de um `agsync` no PATH (o do app e um do Scoop, por exemplo), o `agsync doctor` e a tela Saúde do app avisam qual é o ativo e mostram o comando para remover o outro. Nada é removido sozinho. Uma CLI do `install.ps1` ou do `install.sh` se remove apagando o binário em `%LOCALAPPDATA%\agsync\bin` ou em `~/.local/bin`.

## Depois de atualizar

Confira se o agendamento ainda aponta para este binário:

```sh
agsync schedule status
```
