# Arquivos e pastas

## Pastas do agsync

| | Windows | Linux | variável |
|---|---|---|---|
| config | `%APPDATA%\agsync` | `~/.config/agsync` | `AGSYNC_CONFIG_DIR` |
| dados | `%LOCALAPPDATA%\agsync` | `~/.local/share/agsync` | `AGSYNC_DATA_DIR` |
| binário (scripts) | `%LOCALAPPDATA%\agsync\bin\agsync.exe` | `~/.local/bin/agsync` | |

## Na pasta de config

| arquivo | conteúdo |
|---|---|
| `machine.toml` | repo, ref, perfis e intervalo do `check`; veja [machine.toml](machine-toml.md) |
| `secrets.env` | valores de `${VAR}`, uma linha `NOME=valor` por segredo; acessível só pelo usuário |
| `secrets.env.lock` | arquivo vazio; só uma gravação por vez altera o `secrets.env`. Se for um link, o comando falha e nada é criado: apague-o |
| `secrets.key` | chave aleatória desta máquina para as impressões HMAC dos segredos no `state.json`; criada no primeiro `apply` que grava um valor do `secrets.env`; acessível só pelo usuário |

Um `secrets.env` que é um link continua link: o `secret set` grava no arquivo de destino. No
Linux, o destino mantém o dono e a permissão; no Windows, ele passa a ser acessível só por quem
rodou o comando, como o `secrets.env` sem link. Um link que não leva a um arquivo é um erro e nada
é gravado. Se o destino pode ser lido por outros usuários, o `secret set` e o `doctor` mandam
rodar `chmod 600` nele.

`machine.toml` e `secrets.env` precisam ser arquivos comuns. Com FIFO ou pasta no lugar, o
comando que os lê falha citando o caminho, sem abrir; o `hook` fica calado. O `secrets.env`
também precisa ser um texto UTF-8 legível: sem isso o `apply` e o histórico falham citando o
arquivo, e o `check.log` recebe o motivo no lugar da mensagem, que não há como mascarar. O BOM do UTF-8, que alguns editores gravam no começo do arquivo, é
ignorado.

## Na pasta de dados

| caminho | conteúdo |
|---|---|
| `state.json` | o que o agsync escreveu em cada agente (MCPs, skills, plugins, com hash e, para fontes git, commit), mais o commit aplicado e o anterior |
| `imported-mcps.json` | de qual import (repo, ref e commit) veio cada MCP importado, para o `mcp-run` achá-lo sem rede; fica fora do `state.json` para uma versão antiga do agsync ignorá-lo |
| `pending.json` | o que o último `check` achou que o `apply` mudaria, ou que o `agsync.yaml` remoto é inválido; inclui as instalações manuais em conflito; veja [pending.json](pending-json.md) |
| `watch.json` | o último commit planejado e as fontes móveis que ele usou; deixa o `check` parar depois do `ls-remote` quando nada mudou |
| `last-check` | o mtime marca o último `check` que alcançou o remoto |
| `hook-started-check` | o mtime marca o último `check` disparado pelo `hook` |
| `agsync.lock` | só uma execução por vez escreve state e pendências. Se for um link, o comando falha e nada é criado: apague-o |
| `logs/check.log` | uma linha por evento do `check`, sem segredos; renomeado para `check.log.1` acima de 1 MB. Se for um link, pasta ou FIFO, nada é gravado e o aviso cita o arquivo: apague-o (vale também para `app.log`) |
| `logs/app.log` | log do app desktop: uma linha por evento (início, falhas, apply); renomeado para `app.log.1` acima de 1 MB; sem segredos. Detalhes em [`crates/agsync-desktop/README.md`](https://github.com/Chamoouske/agsync/blob/stage/crates/agsync-desktop/README.md) |
| `logs/build-<nome>-<sha>-<ms>.log` | saída de cada build de MCP com `source`, sem segredos (valores resolvidos e usuário:token de URL viram `***`). O arquivo é sempre novo: se já houver algo com o nome, o build falha |
| `backups/` | cópias com timestamp dos arquivos de config dos agentes e dos perfis de shell, feitas antes de cada mudança; `legacy-<data>/` do `migrate-legacy`; acessível só pelo usuário |
| `skills/` | cache das pastas de skill, por conteúdo; os agentes recebem links para cá |
| `sources/<nome>/<sha>/` | checkouts das fontes git dos MCPs com `source` |
| `sources/_skills/<repo>/<sha>/` | um checkout por repo e commit das skills com `git`; todas as skills do repo saem dele (`<repo>` é um hash da url) |
| `snapshots/` | arquivos do repo de config (sem `.git`) por url e commit |
| `imports/` | `agsync.yaml` validados dos repos importados, por url e commit |
| `agsync-check.sh` | só no Linux com cron: script que o crontab roda, com o PATH congelado |

Entradas de `snapshots/` e `imports/` sem uso há mais de 30 dias são removidas, menos as dos commits e imports aplicados (e o commit anterior, do `rollback`); em `imports/`, outros arquivos ficam. Entradas de `skills/` e `sources/` que nenhum item do state usa são removidas depois do `apply`. Um link (ou junction) dentro delas não é seguido: no máximo o próprio link sai, nunca o que está no destino.

Depois de um `apply` sem falhas, o agsync guarda só as 10 cópias mais recentes de cada rótulo:

- em `backups/`, o rótulo é o nome antes do timestamp: `claude.json`, `settings.json`, `skill-<nome>`, `cache-<nome>` etc.; um arquivo e uma pasta de mesmo nome contam separados;
- em `logs/`, cada `build-<nome>-<sha>-<ms>.log` conta pelo `<nome>`, então os builds de um MCP em commits diferentes dividem as 10 vagas.

O `migrate-legacy` sempre cria a pasta `legacy-<data>/`: se o nome já existir, o comando para antes de remover qualquer item.

Nomes sem timestamp, como `legacy-<data>/`, e os outros logs (`check.log`, `app.log`) não entram na poda. Um `apply` com falha não apaga nada.

A própria pasta de dados e, dentro dela, `backups/`, `logs/`, `snapshots/`, `skills/`, `sources/` e `imports/` podem ser links para outra pasta sua. Quando o agsync roda como root (`sudo`), um link dessas pastas só é seguido se o destino existir e for do mesmo dono da pasta onde o link está; se não, o comando falha ou avisa citando a pasta, e nada é criado, apagado nem tem dono ou modo alterados no destino. Sem root, nada muda. No macOS essa checagem não é feita.

O `uninstall` apaga `state.json` e `pending.json`; com `--purge`, apaga as duas pastas inteiras.

## Nos agentes

Os arquivos de cada agente que o agsync lê ou escreve estão em [Agentes](agentes.md).

## Fora das pastas

Ao gravar um arquivo seu (config de agente ou perfil de shell), um symlink continua symlink: o agsync grava no destino do link. No Linux, um arquivo novo só pode ser lido pelo dono (`0600`). Se quem roda é o root (`sudo -E`), as pastas e os arquivos que o agsync cria (configs, segredos, estado, backups, skills, caches e logs) ficam com o dono e o grupo da pasta onde são criados, desde que ela seja do dono do `HOME` ou do `SUDO_UID`; na pasta de outra pessoa continuam do root. Não entram o que a CLI de um agente grava por conta própria fora dos arquivos de config que o agsync conhece, os caches que um build grava fora da própria pasta (como `~/.npm`) nem o que já era do root antes (conserto: `sudo chown -R "$USER" <pasta>`). Quando o conteúdo vem de um arquivo do root (por exemplo atrás de um link), o backup continua do root; o `secrets.env` regravado também, quando só o root podia ler a origem. Conteúdo de um arquivo de um terceiro (nem você nem o root) não vai para você: o backup dele fica do root; o `secret set` para, sem gravar; e um `secrets.env` assim não é lido com `sudo`: o `apply`, o `status` e os demais comandos que o usam param, citando o arquivo, para os valores não irem para as suas configs. Se uma execução com `sudo` morre no meio de um build, a pasta que ficou do root é movida para um nome `.sobra-*` ao lado na próxima execução do usuário, com um aviso; apague com `sudo rm -r`. Um arquivo que já existe mantém a permissão e, quando o sistema deixa, o dono e o grupo. Sem essa permissão a gravação segue, e o arquivo passa a ser de quem rodou o agsync (só o root troca o dono; os demais só trocam para um grupo do qual participam). Em disco que recusa mudar permissão (vfat ou CIFS montado em nome de outro usuário), a gravação segue e quem pode ler o arquivo é decidido pelas opções da montagem (`uid`, `fmask`, `file_mode`): o `0600` não vale ali. O mesmo acontece com o `secrets.env` e a pasta de backups; o `secret set` avisa quando o arquivo fica legível por outros. Já o `git` não cria repositório num disco que recusa qualquer mudança de permissão (vfat ou CIFS montado em nome de outro usuário): com os dados do agsync nele, o `init` e o `apply` que precisam baixar um repo param e dizem isso. Monte o disco com o `uid` do seu usuário ou ponha os dados em outro disco (`AGSYNC_DATA_DIR`). O backup continua sendo uma cópia completa do arquivo, com a permissão que o disco der; num disco comum ele nunca fica mais aberto que o original. Para saber se o disco é desses, o `doctor` cria e apaga um arquivo vazio na pasta do arquivo exposto. Um link que não leva a um arquivo é um erro e nada é gravado. Um perfil atrás de um link que fique vazio ao remover o hook não é apagado.

> **Dotfiles com link:** o que é reescrito é o destino do link, ou seja, o arquivo dentro do seu repositório de dotfiles. A config do Antigravity guarda o segredo em texto puro: antes de fazer commit, confira se ele não vai junto.

| caminho | quem escreve |
|---|---|
| perfis de shell (`~/.bashrc`, `~/.zshrc`, `~/.config/fish/conf.d/agsync.fish`, perfis do PowerShell) | `hook install`, bloco entre `# >>> agsync hook >>>` e `# <<< agsync hook <<<` |
| tarefa `agsync-check` (Windows), `agsync-check.service`/`.timer` no diretório de usuário do systemd, ou linha do crontab (Linux) | `schedule install` |
| PATH do usuário, `~/.profile`, `~/.bashrc`, `~/.zshrc` | scripts de instalação |
| `agsync.exe.old` ao lado do binário (Windows) | `update` |
