# Smoke test do app desktop

Checklist manual para provar o ciclo completo do app numa máquina sem nada instalado: instalar, primeiro uso, aplicar, rollback, atualizar pelo updater do app para a versão seguinte e desinstalar. Roda à mão numa VM limpa, uma vez no Windows e uma no Linux. Uma falha vira issue, com o print e o passo.

Cada passo tem a ação, o resultado esperado, o campo do print e o resultado. Copie esta página para a issue ou para um arquivo da rodada e preencha:

- **Print:** o nome do arquivo ou o link do print.
- **Resultado:** marque `passou` ou `falhou` e, se falhou, o que aconteceu.

## Antes de começar

### As duas versões

O passo do updater precisa de duas releases publicadas: a VM instala a **anterior** (`N-1`) e o app atualiza para a **última** (`N`), a de `releases/latest`.

- Releases: <https://github.com/Chamoouske/agsync/releases>.
- Anterior: a página `https://github.com/Chamoouske/agsync/releases/tag/v<N-1>`.
- A última precisa ter o `latest.json` e os `.sig` dos instaladores. Abra `https://github.com/Chamoouske/agsync/releases/latest/download/latest.json` e confira que o `version` é `N` e que há as entradas `windows-x86_64-nsis`, `windows-x86_64-msi` e `linux-x86_64-appimage`. Se a assinatura falhou, a release leva o `latest.json` da anterior, e o app não acha a versão nova (veja [Releases](releases.md)).
- `vN` precisa ser a maior tag `vX.Y.Z` do repo: a bandeja e a notificação leem a versão nova das tags (`git ls-remote`), não da release. Uma tag mais nova sem release faz a bandeja oferecer uma versão que o updater não instala.

Anote as versões:

| | versão |
|---|---|
| anterior (`N-1`), instalada | |
| última (`N`), alvo do updater | |

### Instaladores

Baixe da release `N-1`, na VM:

| SO | arquivo | tipo |
|---|---|---|
| Windows | `agsync-desktop-x86_64-setup.exe` | NSIS, por usuário, sem admin |
| Windows | `agsync-desktop-x86_64.msi` | MSI, por máquina, pede admin |
| Linux | `agsync-desktop-amd64.deb` | deb, `/usr/bin` |
| Linux | `agsync-desktop-x86_64.AppImage` | AppImage, sem instalação |

Baixe também o `SHA256SUMS` da mesma release. O NSIS e o AppImage são os caminhos principais, porque o updater os troca sozinho. O MSI (pede admin) e o deb (não se atualiza pelo app) entram numa segunda rodada, num snapshot limpo; os passos que mudam para eles estão marcados.

Os instaladores não têm assinatura de código: o SmartScreen mostra "O Windows protegeu o computador". Use **Mais informações** > **Executar assim mesmo** (veja [Microsoft Defender e SmartScreen](../solucao-de-problemas.md#microsoft-defender-e-smartscreen)).

### Repo de config de teste

Um repo git que a VM consiga ler sem senha (público, ou com chave SSH na VM), com dois commits:

1. commit **A**: `agsync.yaml` com uma skill local;
2. commit **B**: o mesmo, com uma segunda skill.

```yaml
version: 1
profiles: [smoke]

skills:
  - path: skills/smoke-a
  - path: skills/smoke-b
```

No commit A, só a linha `smoke-a`. Cada skill é uma pasta com um `SKILL.md`. Faça push só do commit A antes de começar; o B entra no passo de aplicar.

### VM Windows

1. Windows 11 x64 recém-instalado (Hyper-V "Criação rápida", VirtualBox ou outra), com rede e uma conta de usuário comum que seja administradora (para o MSI).
2. Instale o Git for Windows (`winget install --id Git.Git -e`) e um agente, por exemplo o Claude Code. O agente é detectado pelo executável no PATH (veja [Agentes](../referencia/agentes.md)); sem nenhum, o apply pula tudo.
3. Abra um terminal novo e confira `git --version` e o executável do agente.
4. Confira que não há agsync: `where.exe agsync` não acha nada, e `%APPDATA%\agsync` e `%LOCALAPPDATA%\agsync` não existem.
5. Tire um snapshot **limpa**. Cada rodada começa dele.

### VM Linux

1. Ubuntu 22.04 ou 24.04 desktop x64 (GNOME do Ubuntu, que mostra o ícone da bandeja), recém-instalado, com rede.
2. `sudo apt update && sudo apt install -y git curl`, e um agente (por exemplo o Claude Code). Para o AppImage, instale também o FUSE 2: `libfuse2` no 22.04, `libfuse2t64` no 24.04. Sem ele o AppImage não abre ("AppImages require FUSE to run").
3. Num terminal novo, confira `git --version` e o executável do agente.
4. Confira que não há agsync: `command -v agsync` não acha nada, e `~/.config/agsync` e `~/.local/share/agsync` não existem.
5. Tire um snapshot **limpa**.

## Windows

### W1. Conferir os instaladores

- **Ação:** no PowerShell, na pasta dos downloads, rode `Get-FileHash -Algorithm SHA256 agsync-desktop-x86_64-setup.exe` (e o `.msi`) e compare com a linha do arquivo no `SHA256SUMS`.
- **Esperado:** os hashes batem (o `Get-FileHash` mostra em maiúsculas, o `SHA256SUMS` em minúsculas).
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W2. Instalar

- **Ação:** rode o `agsync-desktop-x86_64-setup.exe` e siga o instalador. Na rodada do MSI: `agsync-desktop-x86_64.msi`, aceitando o pedido de admin.
- **Esperado:** o instalador termina sem erro. NSIS: os arquivos ficam em `%LOCALAPPDATA%\Programs\agsync`, com o `agsync-desktop.exe` e o `agsync.exe`. MSI: em `C:\Program Files\agsync`. O app aparece em Configurações > Aplicativos com a versão `N-1`.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W3. CLI no PATH

- **Ação:** abra um terminal **novo** e rode `where.exe agsync` e `agsync --version`.
- **Esperado:** `where.exe` mostra só o `agsync.exe` da pasta do app; a versão é `N-1`.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W4. Abrir o app

- **Ação:** abra o agsync pelo menu Iniciar.
- **Esperado:** o ícone aparece na bandeja e a janela abre na tela **Primeiro uso**. O menu da bandeja tem **Configurar esta máquina…**, **Abrir painel** e **Sair**, com o título "Máquina não configurada".
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W5. Primeiro uso: repositório e acesso

- **Ação:** no passo **Repositório**, informe a URL do repo de teste, ref `main` e o perfil `smoke`; use **Testar acesso**. No passo **Acesso ao repo**, use **Salvar e continuar**.
- **Esperado:** o teste lê o repo e o `agsync.yaml` sem problema. Depois de salvar existe `%APPDATA%\agsync\machine.toml`, com a URL, o ref e o perfil.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W6. Primeiro uso: agendamento e hook

- **Ação:** no passo **Agendamento**, use **Agendar check**. No passo **Hook de shell**, marque o PowerShell e use **Instalar hook**.
- **Esperado:** os dois passos dizem que deu certo. `schtasks /query /tn agsync-check /v /fo list` mostra a tarefa com a ação `C:\Windows\System32\conhost.exe --headless "<pasta do app>\agsync.exe" check`. O perfil do PowerShell (`$PROFILE`) tem o bloco `# >>> agsync hook >>>`, e o backup do perfil fica em `%LOCALAPPDATA%\agsync\backups`. Num terminal novo, `agsync doctor` não acusa problema no agendamento.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W7. Primeiro apply

- **Ação:** no passo **Primeiro apply**, use **Revisar e aplicar**. Na tela **Revisão e aplicação**, confira o plano, use **Aplicar 1 mudança** e confirme no diálogo.
- **Esperado:** o plano mostra a skill `smoke-a` no commit A. O apply termina sem item com falha, e a skill aparece na pasta de skills do agente (para o Claude Code, `%USERPROFILE%\.claude\skills\smoke-a`). `%LOCALAPPDATA%\agsync\state.json` existe, e `agsync status` mostra o commit A aplicado e nada pendente.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W8. Aplicar uma mudança do repo

- **Ação:** faça push do commit B no repo de teste. No app, abra o **Painel** e use **Verificar agora**. Use **Revisar 1 mudança**, depois **Aplicar 1 mudança** e confirme.
- **Esperado:** depois do **Verificar agora**, o painel e a bandeja mostram "1 mudança pendente" com o commit B. O plano mostra a skill `smoke-b` a instalar. Depois do apply, a pasta `smoke-b` existe ao lado da `smoke-a`, o painel diz "Em dia. Nada a revisar." e `agsync status` mostra o commit B aplicado.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W9. Rollback

- **Ação:** abra **Histórico e rollback**. Use **Voltar para `<sha de A>`**; na Revisão em modo rollback, confira o banner e o plano e confirme **Voltar para `<sha de A>`**.
- **Esperado:** o histórico mostra o commit B aplicado e o A como anterior, e os backups do apply. O plano remove a skill `smoke-b`. Depois do rollback, a pasta `smoke-b` sumiu, a `smoke-a` continua, `agsync status` mostra o commit A aplicado e o B como pendente (esperado depois de um rollback).
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W10. Voltar ao commit B

- **Ação:** no **Painel**, use **Verificar agora**; depois **Revisar 1 mudança**, **Aplicar 1 mudança** e confirme.
- **Esperado:** logo depois do rollback o painel ainda diz "Em dia. Nada a revisar." (o `pending.json` só volta no próximo check). Depois do **Verificar agora**, o painel e a bandeja mostram 1 mudança pendente com o commit B. Depois do apply, a skill `smoke-b` volta e o painel diz "Em dia. Nada a revisar.".
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W11. Ver a versão nova

- **Ação:** no **Painel**, use **Verificar agora** (ou rode `agsync check` num terminal) e espere até 15 s.
- **Esperado:** o ícone da bandeja passa para o de versão nova, com o título "agsync `N` disponível (atual `N-1`)", e o menu ganha **Atualizar agsync para `N`…**.
- **Nota:** a notificação da versão `N` sai uma vez por versão, no primeiro check que a viu (o **Verificar agora** do W8 ou o agendado), não aqui. Ela manda rodar `agsync update`; com a CLI do app, o `agsync update` recusa e manda atualizar pelo app. Isso é esperado.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W12. Atualizar pelo updater do app

- **Ação:** na bandeja, use **Atualizar agsync para `N`…**. Na tela "Atualizar agsync de `N-1` para `N`?", use **Atualizar**. Na rodada do MSI, aceite o pedido de admin.
- **Esperado:** a tela mostra o download ("Baixando o app novo: …") e "Instalando: o app fecha e reabre na versão nova". O app fecha, instala sem perguntar mais nada e reabre sozinho. A bandeja volta ao ícone de em dia, sem o item **Atualizar agsync para `N`…**.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W13. Conferir a versão nova

- **Ação:** num terminal novo, rode `agsync --version`, `agsync schedule status` e `agsync status`. Abra Configurações > Aplicativos.
- **Esperado:** a CLI está na versão `N`, na mesma pasta de antes. O agendamento continua apontando para o `agsync.exe` da pasta do app. O commit B continua aplicado. Configurações > Aplicativos mostra a versão `N`.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### W14. (Opcional, pendente) Instalar pelo WinGet ou pelo Scoop

O manifest do WinGet já instala o app (PER-117), mas o pacote só chega ao `winget install` depois que o job `winget` da release estiver ligado e o PR no `microsoft/winget-pkgs` for aceito. O Scoop já instala o app com a CLI (PER-118): numa rodada à parte, troque o W2 por `scoop install https://github.com/Chamoouske/agsync/releases/latest/download/agsync.json` e repita a partir do W3. Com o pacote do WinGet publicado, troque o W2 por `winget install Chamoouske.agsync` numa rodada à parte e repita a partir do W3.

- **Ação:** —
- **Esperado:** —
- **Print:**
- **Resultado:** [ ] não rodado (pendente)

### W15. Desinstalar

- **Ação:** NSIS: Configurações > Aplicativos > agsync > **Desinstalar**. MSI: antes, rode `agsync uninstall` num terminal e confirme; depois desinstale em Configurações > Aplicativos.
- **Esperado:** o desinstalador fecha o app e termina sem erro. No NSIS, ele roda o `agsync uninstall` sozinho. Nos dois casos, depois:
  - a pasta do app não existe mais;
  - num terminal novo, `where.exe agsync` não acha nada (a pasta saiu do PATH);
  - `schtasks /query /tn agsync-check` diz que a tarefa não existe;
  - o bloco `# >>> agsync hook >>>` saiu do `$PROFILE`;
  - as skills `smoke-a` e `smoke-b` saíram da pasta do agente;
  - `%APPDATA%\agsync\machine.toml` e `%LOCALAPPDATA%\agsync\backups` continuam lá, e `state.json` e `pending.json` não.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

## Linux

Os passos usam o AppImage. Na rodada do deb, os passos que mudam dizem o que fazer.

### L1. Conferir os instaladores

- **Ação:** na pasta dos downloads, rode `sha256sum agsync-desktop-x86_64.AppImage agsync-desktop-amd64.deb` e compare com o `SHA256SUMS`.
- **Esperado:** os hashes batem.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L2. Instalar

- **Ação:** AppImage: `chmod +x agsync-desktop-x86_64.AppImage`. O AppImage não põe a CLI no PATH, e o app não a usa para o agendamento nem para o hook; instale a CLI da mesma versão `N-1` à parte: `curl -fsSL https://raw.githubusercontent.com/Chamoouske/agsync/master/install.sh | sh -s -- --version <N-1>`. Na rodada do deb: `sudo apt install ./agsync-desktop-amd64.deb`, sem a CLI à parte.
- **Esperado:** AppImage: o arquivo fica executável e a CLI vai para `~/.local/bin/agsync`. deb: o pacote instala `/usr/bin/agsync-desktop` e `/usr/bin/agsync`.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L3. CLI no PATH

- **Ação:** abra um terminal novo e rode `command -v agsync` e `agsync --version`.
- **Esperado:** acha um só `agsync` (`~/.local/bin/agsync` com o AppImage, `/usr/bin/agsync` com o deb), na versão `N-1`.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L4. Abrir o app

- **Ação:** AppImage: `./agsync-desktop-x86_64.AppImage`. deb: abra o agsync pelo menu de aplicativos.
- **Esperado:** o ícone aparece na barra do GNOME e a janela abre na tela **Primeiro uso**. O menu do ícone tem **Configurar esta máquina…**, **Abrir painel** e **Sair**.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L5. Primeiro uso: repositório e acesso

- **Ação:** como no W5.
- **Esperado:** o teste lê o repo e o `agsync.yaml`; depois de salvar existe `~/.config/agsync/machine.toml`.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L6. Agendamento e hook

- **Ação:** AppImage: no passo **Agendamento**, use **Agendar check** e depois **Continuar**; no **Hook de shell**, use **Pular**. Num terminal, rode `agsync schedule install` e `agsync hook install`. deb: use **Agendar check** e, com o bash marcado, **Instalar hook**.
- **Esperado:** AppImage: o **Agendar check** falha com "o AppImage leva a CLI agsync só para dentro dele; instale o deb ou o binário avulso e rode agsync init no terminal", e o assistente segue. Nos dois: `agsync schedule status` mostra o agendamento com o `agsync` do PATH (`systemctl --user list-timers` lista o `agsync-check.timer`, ou `crontab -l` tem a linha do agsync). O `~/.bashrc` tem o bloco `# >>> agsync hook >>>`, com backup em `~/.local/share/agsync/backups`. `agsync doctor` não acusa problema no agendamento.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L7. Primeiro apply

- **Ação:** como no W7.
- **Esperado:** a skill `smoke-a` aparece na pasta do agente (para o Claude Code, `~/.claude/skills/smoke-a`), `~/.local/share/agsync/state.json` existe e `agsync status` mostra o commit A aplicado.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L8. Aplicar uma mudança do repo

- **Ação:** como no W8.
- **Esperado:** como no W8.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L9. Rollback

- **Ação:** como no W9.
- **Esperado:** como no W9.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L10. Voltar ao commit B

- **Ação:** como no W10.
- **Esperado:** como no W10.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L11. Ver a versão nova

- **Ação:** como no W11.
- **Esperado:** como no W11.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L12. Atualizar pelo updater do app

- **Ação:** AppImage: como no W12. deb: confira que a bandeja não oferece **Atualizar agsync**; baixe o `agsync-desktop-amd64.deb` da release `N` e rode `sudo apt install ./agsync-desktop-amd64.deb`.
- **Esperado:** AppImage: o app baixa, troca o próprio arquivo `.AppImage` e reabre na versão `N`. deb: a bandeja não avisa versão nova nem oferece atualizar, e o `apt` instala a versão `N` por cima.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L13. Conferir a versão nova

- **Ação:** num terminal novo, rode `agsync --version` e `agsync status`. deb: também `dpkg -s agsync | grep Version` (ou o pacote que `dpkg -S /usr/bin/agsync-desktop` mostrar).
- **Esperado:** deb: a CLI e o pacote estão na versão `N`. AppImage: o app reaberto é o `N`; a CLI à parte continua `N-1` (ela não vem com o AppImage) e `agsync update` a leva para `N`. O commit B continua aplicado.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

### L14. Desinstalar

- **Ação:** rode `agsync uninstall` e confirme. AppImage: apague o arquivo `.AppImage` e o `~/.local/bin/agsync`. deb: `sudo apt remove` do pacote que `dpkg -S /usr/bin/agsync-desktop` mostrar.
- **Esperado:** o `agsync uninstall` tira as skills `smoke-a` e `smoke-b`, remove o agendamento (`systemctl --user list-timers` sem `agsync-check`, ou `crontab -l` sem a linha) e o bloco do hook do `~/.bashrc`. deb: o `apt remove` avisa que agendamento e hook ficam (já foram removidos) e tira `/usr/bin/agsync` e `/usr/bin/agsync-desktop`. Num terminal novo, `command -v agsync` não acha nada. `~/.config/agsync/machine.toml` e `~/.local/share/agsync/backups` continuam lá.
- **Print:**
- **Resultado:** [ ] passou [ ] falhou

## Fechar a rodada

| SO | instalador | versões (`N-1` → `N`) | passou | falhou | issues abertas |
|---|---|---|---|---|---|
| Windows | NSIS | | | | |
| Windows | MSI | | | | |
| Linux | AppImage | | | | |
| Linux | deb | | | | |

Volte a VM ao snapshot **limpa** entre uma rodada e outra.
