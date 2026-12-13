# Atualizar o agsync

A CLI não avisa versão nova: o `check`, o `hook` e o `doctor` não procuram nem mostram. Para saber e atualizar, rode `agsync update`, que lê as tags `vX.Y.Z` do repo do agsync com `git ls-remote`.

O app desktop instalado pelo NSIS, pelo MSI, pelo AppImage ou pelo Scoop pergunta ao `latest.json` da release ao abrir e a cada 6 horas. Achando versão mais nova, a bandeja troca o ícone e mostra **Atualizar agsync para X…**. Instalado pelo Scoop, a bandeja mostra o `scoop update agsync` em vez de atualizar. Instalado de outro jeito (deb, ou o app montado à mão), a bandeja não avisa versão nova. A bandeja só vê a versão que o `latest.json` da release anuncia: uma release sem o app desktop deixa a bandeja na versão anterior. Se a consulta falha (sem rede ao abrir, por exemplo), o app tenta de novo em 15 minutos.

## Atualizar

```sh
agsync update
```

O `update` baixa o binário da última release, confere o SHA256 com o `SHA256SUMS` e troca o executável. Sem terminal, rode com `--yes`.

- Instalado pelo Scoop: o `update` só diz para rodar `scoop update agsync`, que atualiza o app e a CLI juntos. O Scoop não atualiza com o app aberto: feche o app em **Sair**, na bandeja, antes, e abra de novo pelo menu Iniciar depois.
- Instalado com o app desktop (o `agsync-desktop` ao lado do `agsync`): o `update` não troca o binário e diz para atualizar pelo app, que atualiza o app e a CLI juntos, na mesma versão. No app, **Atualizar agsync para X…** no menu da bandeja pergunta antes e, confirmado, baixa o app novo da release, confere a assinatura, instala e reabre o app na versão nova (instalação NSIS, MSI ou AppImage). Sem o `latest.json` na release ou com a assinatura errada, mostra o erro e não troca nada. Instalado pelo deb, o app não se atualiza sozinho nem avisa versão nova: baixe o deb novo da página de releases e rode `sudo apt install ./agsync-desktop-amd64.deb`. Instalado pelo Scoop, o app não roda o instalador (seria uma segunda instalação, fora do Scoop): só mostra o `scoop update agsync` e pede para fechar o app antes.
- Com mais de um `agsync` no PATH (o do app e um do Scoop ou do WinGet, por exemplo), o `agsync doctor` e a tela Saúde do app avisam qual é o ativo e mostram o comando para remover o outro: `scoop uninstall agsync` ou `winget uninstall Chamoouske.agsync`. Nada é removido sozinho.
- No Windows, o binário anterior fica como `agsync.exe.old` até o próximo `update`. Se o novo não executar, o anterior volta; nesse caso o Defender ou o SmartScreen provavelmente bloqueou o binário novo. Veja [Microsoft Defender e SmartScreen](../solucao-de-problemas.md#microsoft-defender-e-smartscreen).
- Sem rede, o `check` só registra a falha no log.

Depois de atualizar, confira se o agendamento ainda aponta para este binário:

```sh
agsync schedule status
```
