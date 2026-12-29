# Comandos

Visão de cada comando. A saída exata de `--help` de cada um está em [Ajuda da CLI (gerada)](cli-help.md).

| comando | o que faz |
|---|---|
| `agsync init [<url>] [--ref R] [--profile P]... [--yes] [--silent-update]` | configura a máquina: `machine.toml`, acesso ao repo, agendamento, hook de shell e primeiro `apply`; pergunta a URL e os perfis que faltarem |
| `agsync status` | commit aplicado e remoto, mudanças pendentes, desvios, conflitos e itens pulados |
| `agsync diff` | o que o próximo `apply` muda, por agente |
| `agsync apply [--yes] [--adopt]` | mostra o diff e os builds, pede confirmação e aplica |
| `agsync rollback [--yes]` | reaplica o commit aplicado antes do atual, pelo mesmo fluxo de plano e apply |
| `agsync check` | só lê o remoto: grava `pending.json` e notifica uma vez por novidade; roda pelo agendador |
| `agsync hook` | imprime a linha de pendência, sem rede; roda pelo perfil do shell |
| `agsync hook install [--yes]` | põe o hook nos perfis de PowerShell, pwsh, bash, zsh e fish |
| `agsync hook remove` | tira o bloco do agsync de todos os perfis de shell |
| `agsync schedule install` | registra o `check` periódico a cada `check_interval_minutes` |
| `agsync schedule remove` | apaga o `check` periódico |
| `agsync schedule status` | diz se o `check` está registrado e roda este binário |
| `agsync secret set NOME [--yes]` | grava um valor no `secrets.env`, lido sem eco ou da stdin, e reaplica os MCPs que o usam (pergunta; `--yes` não pergunta) |
| `agsync secret list` | lista os nomes do `secrets.env`, nunca os valores |
| `agsync mcp-run NOME -- COMANDO [ARGS]...` | inicia um MCP stdio com o `env` que a entrada `NOME` declara no `agsync.yaml` aplicado, resolvendo `${VAR}` do ambiente e depois do `secrets.env`; sem rede |
| `agsync validate [<caminho>]` | confere um `agsync.yaml` com as regras do `apply`, sem aplicar; não precisa de `machine.toml`, `secrets.env`, agentes nem rede |
| `agsync doctor` | confere git, repo, agentes, `requires`, segredos, permissões, agendamento e repos de fonte |
| `agsync update [--yes]` | troca o binário pela última release, para a CLI instalada sozinha; instalado pelo Scoop ou com o app desktop, só diz como atualizar por lá (veja [Atualizar o agsync](../guias/atualizar.md)) |
| `agsync migrate-legacy [--yes]` | backup e remoção do sistema antigo (APM, 1MCP, agent-config) |
| `agsync uninstall [--yes] [--purge]` | tira dos agentes tudo o que está no state, remove agendamento e hooks e apaga `state.json` e `pending.json` |

`agsync --version` imprime a versão; `agsync help <comando>` e `agsync <comando> --help` imprimem a ajuda.

## Confirmação e terminal

`apply`, `rollback`, `migrate-legacy`, `uninstall`, `update` e `hook install` perguntam antes de mudar algo. Sem terminal (stdin que não é TTY), eles só rodam com `--yes`.

Responder não a confirmação encerra o comando sem mudar nada e com código `0`.

## Linha de pendência

Todo comando, menos `hook`, `check`, `apply`, `update`, `validate` e `mcp-run`, imprime antes na stderr a linha de pendência, se houver. O `hook` imprime a mesma linha na stdout.

## init

- `<url>`: URL git do repo de config. Perguntada quando omitida.
- `--ref <branch|tag|sha>`: o que seguir; padrão `main`. SHA precisa ser completo.
- `--profile P`: perfil ativo; repita para vários. Perguntado quando omitido.
- `--yes`: instala o hook e aplica sem perguntar.
- `--silent-update`: aplica sem perguntar, também sem terminal; o hook continua perguntando. Não vale para build de MCP importado.

Passos: `[1/5] machine.toml`, acesso ao repo, agendamento, hook, primeiro `apply`. Com o repo inacessível, o `apply` é pulado com um aviso. Veja [Primeiro uso](../primeiros-passos/primeiro-uso.md).

## apply

- `--yes`: aplica sem perguntar; obrigatório sem terminal.
- `--adopt`: substitui instalações manuais (MCP, skill, plugin) com mesmo nome, tipo e agente de um item do repo pela definição do repo, e passa a gerenciá-las. Veja [Assumir instalações manuais](../guias/adotar.md).

## rollback

Planeja e aplica o commit guardado em `previous` no `state.json`. Falha se não há commit anterior. Veja [Voltar para o commit anterior](../guias/rollback.md).

## validate

- `<caminho>`: arquivo a conferir, ou pasta com um `agsync.yaml`; padrão `./agsync.yaml`.

Usa o mesmo parse e as mesmas regras do `apply`: campos, `version`, perfis, nomes repetidos, `command` ou `url`, refs e a pasta com `SKILL.md` de cada skill local, procurada ao lado do arquivo. Também confere a forma das referências em `command`, `url`, `args`, `env` e `headers` dos MCPs, sem ler o valor: recusa `${` sem `}`, `${}` e nomes com caractere inválido, como `${DB-TOKEN}`. Expansões de shell, como `${HOME:-/tmp}` e `${1}`, passam, porque o `apply` as entrega como estão. Os `imports` são conferidos só pela estrutura; nada é baixado.

Válido, imprime `<caminho> valido` e sai com `0`. Inválido, imprime o primeiro erro, com o campo e a linha quando dá, e sai com `1`; num arquivo com outro nome, o erro começa pelo caminho. Feito para CI: roda sem `machine.toml`, `secrets.env`, agentes instalados e rede, e não imprime a linha de pendência.

## mcp-run

- `NOME`: o MCP, como está no `agsync.yaml`.
- `COMANDO [ARGS]...`: o servidor e seus argumentos, depois de `--`. Um nome sem caminho é procurado no `PATH` (no Windows, também `.cmd` e os demais do `PATHEXT`).

Lê o `agsync.yaml` do commit aplicado no cache local, sem rede, e põe no ambiente do filho só as entradas de `env` que o MCP `NOME` declara, com cada `${VAR}` resolvido do ambiente do processo e depois do `secrets.env`, e `{dir}` trocado pela pasta da fonte git aplicada. O resto do `secrets.env` não vai para o filho, e o servidor é o que vem depois de `--`. Um `$agsync{VAR}` em `COMANDO [ARGS]...` é resolvido do mesmo jeito, só para as variáveis que o `command` e os `args` da entrada citam.

O filho usa a stdin, a stdout e a stderr do `mcp-run`, sem cópia nem buffer, e o código de saída dele é o do `mcp-run`. No Linux e no macOS o `mcp-run` dá lugar ao filho (`exec`). No Windows o filho fica num Job Object e morre junto quando o `mcp-run` é encerrado; ele não abre janela de console, e o Ctrl+C fica com ele.

MCP desconhecido, de outro perfil ou http, variável ausente, fonte git ainda não aplicada, nada aplicado ou commit fora do cache: sai com `1` antes de iniciar o filho, com o erro na stderr, que só nomeia as variáveis. Não imprime a linha de pendência. MCPs que vêm de `imports` ainda não são aceitos.

## check

Não pergunta nada e nunca aplica. Se outra execução segura o lock, sai na hora, em silêncio. Remoto inacessível vai para o log e não é erro. Cada evento vira uma linha em `<dados>/logs/check.log`. Veja [Ciclo check, hook e apply](../explicacao/ciclo.md).

## hook

Sem subcomando: imprime a linha de pendência e, se nenhum `check` teve sucesso há mais que o dobro do intervalo, dispara um `check` em segundo plano. Nunca acessa a rede.

O bloco instalado nos perfis fica entre as linhas `# >>> agsync hook >>>` e `# <<< agsync hook <<<` e só chama o `agsync hook` se o binário existir. Perfis:

- PowerShell 5.1 e PowerShell 7: `$PROFILE.CurrentUserAllHosts` de cada um;
- bash: `~/.bashrc`;
- zsh: `$ZDOTDIR/.zshrc`, senão `~/.zshrc`;
- fish: `~/.config/fish/conf.d/agsync.fish`.

## schedule

- Windows: tarefa `agsync-check` do Agendador de Tarefas do usuário, sem admin, rodando `conhost.exe --headless "<agsync.exe>" check` para não abrir janela.
- Linux: timer `agsync-check` do systemd de usuário quando `systemctl --user` funciona; senão, uma linha no crontab que roda um script em `<dados>` com o PATH congelado.
- `status` sai com código `1` quando o agendamento falta ou aponta para outro binário.

## doctor

Confere, nesta ordem: ambiente (WSL), `git`, versão do agsync (e se há mais de um `agsync` no PATH: aviso com o ativo e o comando para remover o outro), agentes detectados, permissão do `secrets.env` e da pasta de backups, agendamento, `machine.toml`, acesso ao repo de config e, para cada item ativo, `requires`, segredos e repos de fonte. Por último, no Linux, avisa a config de agente que tem um segredo em texto e pode ser lida por outros usuários, com o `chmod 600` que corrige; não muda a permissão sozinho. Ele só reconhece os segredos do `secrets.env` e os que o `agsync.yaml` pede e estão no ambiente: um token escrito à mão ou um valor já trocado passa sem aviso. Termina com `tudo certo` ou `N problema(s)` e sai com `1` se houver problema.

## uninstall

- `--yes`: desinstala sem perguntar; obrigatório sem terminal.
- `--purge`: apaga também as pastas de config e de dados: `secrets.env`, cache e todos os backups.

Veja [Desinstalar](../guias/desinstalar.md).
